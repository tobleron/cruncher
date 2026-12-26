"""Archive store: the archive lifecycle, split out of crunch.py (task 00212).

What an entry **is** lives here — cksum, the integrity manifest, verification,
lookup, listing and reporting. The other two concerns have their own modules
(task 00248): ``compressed_store.py`` owns the payload format and the member
list that feeds it, ``supersession.py`` owns the ``_superseded`` rollback
store. ``_python_scripts/processing/crunch.py`` keeps the document run (checksum ->
extract -> map -> chunk -> archive -> summarise -> index) and delegates to all
three through thin ``DataCruncher`` methods, so the CLI contract is unchanged.

The format decision lives in ``docs/adr/lzma-compressed-archive-design.md``;
the vocabulary in ``docs/GLOSSARY.md``.
"""

from __future__ import annotations

import json
import os
import re
from pathlib import Path
from typing import Optional

try:
    import yaml
    HAS_YAML = True
except ImportError:  # pragma: no cover - the venv always ships PyYAML
    yaml = None
    HAS_YAML = False

from archive.compressed_store import (
    ArchiveError, collect_archive_members, is_compressed, remove_loose_archive_files,
    resolve_archive,
)
from utils import NON_LIVE_ARCHIVE_DIRS, build_bm25_index, compute_sha256

# A cksum manifest line holds a SHA-256 digest followed by the archived file
# name. The digest is validated defensively: one empty/binary manifest must
# never abort a whole --process-dir batch.
_CKSUM_LINE_RE = re.compile(r"^([0-9a-fA-F]{64})[ \t]+[ *]?(.+?)\s*$")
_BARE_DIGEST_RE = re.compile(r"^[0-9a-fA-F]{64}$")

# Archive files derived from other files, so their absence is not corruption. The
# integrity manifest tolerates a recorded-but-missing entry for these; anything
# else listed and absent is a real gap.
REBUILDABLE_ARCHIVE_FILES = {"search_index.json", "confidence.tsv"}

# Directory prefixes rather than names: `figures/` is task 00287's figures, derived from the
# archived original exactly as `search_index.json` is derived from the chunks, so an entry
# whose figures were pruned still verifies. Kept beside the set above rather than folded
# into it, because the two are matched differently and `crunch.py` re-exports the set.
REBUILDABLE_ARCHIVE_PREFIXES = ("figures/",)

def is_rebuildable(relative: str) -> bool:
    """Whether a manifest entry may be absent without the entry being corrupt."""
    return relative in REBUILDABLE_ARCHIVE_FILES or relative.startswith(REBUILDABLE_ARCHIVE_PREFIXES)

def is_live_archive_dir(entry) -> bool:
    """True only for directory entries that belong to the live library."""
    entry = Path(entry)
    return entry.is_dir() and entry.name not in NON_LIVE_ARCHIVE_DIRS

def is_superseded_path(path) -> bool:
    """True when a path lives under the ``data/archive/_superseded`` tree."""
    return "_superseded" in Path(path).parts

def parse_cksum(path) -> Optional[tuple]:
    """Return ``(digest, filename)`` from a cksum file, or None if unusable.

    Never raises: callers treat ``None`` as 'this entry cannot be trusted'.
    Both the modern format (``<hash>  original.pdf``) and the legacy format
    (``<hash>  <original input name>``) are understood.
    """
    try:
        text = Path(path).read_text(encoding="utf-8")
    except (OSError, UnicodeError, ValueError):
        return None
    for line in text.splitlines():
        match = _CKSUM_LINE_RE.match(line.strip())
        if match:
            name = match.group(2).strip()
            if name and "/" not in name and name not in (".", ".."):
                return match.group(1).lower(), name
    return None

def _bare_digest(path) -> tuple:
    """Return ``(digest, "")`` when a cksum file holds only the bare digest.

    task 0106: `parse_cksum` needs a filename to be trustworthy, so a manifest
    with just the 64-hex digest reads as unusable. This recognises that shape
    separately; the caller still verifies the digest against the entry's own
    `original.*` before rewriting anything.
    """
    try:
        text = Path(path).read_text(encoding="utf-8").strip()
    except (OSError, UnicodeError, ValueError):
        return None, ""
    if _BARE_DIGEST_RE.match(text):
        return text.lower(), ""
    return None, ""

def archive_core_files(archive_path: Path) -> list[Path]:
    """Return immutable source, map, chunk and figure artifacts covered by the manifest.

    ``figures/`` takes every file rather than only the ``.png`` ones: there is no second
    implementation to agree with, and an artefact the entry carries under ``figures/``
    is an artefact whose digest should be recorded whatever it is (task 00287).
    """
    files = [
        archive_path / "cksum",
        *archive_path.glob("original.*"),
        archive_path / "map.yaml",
        *((archive_path / "chunks_adoc").glob("*.md") if (archive_path / "chunks_adoc").is_dir() else []),
        *(list((archive_path / "figures").iterdir()) if (archive_path / "figures").is_dir() else []),
    ]
    if (archive_path / "search_index.json").is_file():
        files.append(archive_path / "search_index.json")
    if (archive_path / "confidence.tsv").is_file():
        files.append(archive_path / "confidence.tsv")
    return sorted([p for p in files if p.is_file()], key=lambda path: path.relative_to(archive_path).as_posix())

def write_integrity_manifest(archive_path: Path) -> Path:
    """Write hashes for immutable archive artifacts (summaries remain refreshable)."""
    files = archive_core_files(archive_path)
    manifest = {
        "algorithm": "sha256",
        "scope": "cksum, original source, map.yaml, chunks_adoc/*.md, and figures/*.png",
        "files": {path.relative_to(archive_path).as_posix(): compute_sha256(path)
                  for path in files if path.is_file()},
    }
    destination = archive_path / "integrity.json"
    destination.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return destination

def integrity_manifest_errors(archive_path: Path) -> list[str]:
    """Return checksum/coverage errors; an absent manifest is a legacy archive."""
    manifest_path = archive_path / "integrity.json"
    if not manifest_path.exists():
        return []
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        expected = manifest.get("files")
        if manifest.get("algorithm") != "sha256" or not isinstance(expected, dict):
            return ["Invalid integrity manifest format"]
        actual_paths = {path.relative_to(archive_path).as_posix() for path in archive_core_files(archive_path)}
        # A rebuildable artefact recorded in the manifest but absent from disk is
        # not an error: search_index.json is derived from the chunks and comes
        # back byte-identical from --build-index, and it is gitignored, so a fresh
        # clone legitimately has none (task 108). Present-but-unlisted stays an
        # error, and a present file is still hash-checked below.
        tolerated = {rel for rel in set(expected) - actual_paths if is_rebuildable(rel)}
        if set(expected) - tolerated != actual_paths:
            return ["Integrity manifest file list does not match archive source/map/chunk files"]
        errors = []
        for relative, digest in expected.items():
            rel_path = Path(relative)
            if rel_path.is_absolute() or ".." in rel_path.parts:
                errors.append(f"Unsafe path in integrity manifest: {relative}")
                continue
            target = archive_path / rel_path
            if not target.is_file():
                if relative in tolerated:
                    continue        # rebuildable and absent: see above
                errors.append(f"Integrity manifest file is missing: {relative}")
            elif compute_sha256(target) != digest:
                errors.append(f"Checksum mismatch: {relative}")
        return errors
    except Exception as exc:
        return [f"Could not read integrity manifest: {exc}"]

def verify_archive_contents(contents_dir: Path, stored_checksum: str,
                                 recorded_name: str = None) -> bool:
    """Verify required archive artifacts (original, chunks, map) are present and consistent.

    ``recorded_name`` is the file name from ``cksum``. Modern manifests name
    the archived ``original.<ext>``; a renamed/replaced original must fail
    verification even when the bytes are identical. Legacy manifests name
    the original input file instead and are tolerated until migrated with
    ``--migrate-cksum``.
    """
    contents_dir = Path(contents_dir)
    originals = list(contents_dir.glob("original.*"))
    chunks = list((contents_dir / "chunks_adoc").glob("*.md")) if (contents_dir / "chunks_adoc").is_dir() else []
    map_path = contents_dir / "map.yaml"
    if len(originals) != 1 or not chunks or not map_path.is_file():
        return False
    try:
        if compute_sha256(originals[0]) != stored_checksum:
            return False
        if recorded_name and originals[0].name != recorded_name:
            if recorded_name.startswith("original."):
                return False
            # Legacy manifest: the recorded input name differs from the
            # archived copy's name. Still valid, but should be migrated.
        if HAS_YAML:
            data = yaml.safe_load(map_path.read_text(encoding="utf-8")) or {}
        else:
            data = json.loads(map_path.read_text(encoding="utf-8"))
        structurally_valid = (bool(data.get("entries")) and len(chunks) == len(data["entries"])
                              and all(path.stat().st_size > 0 for path in chunks))
        if not structurally_valid:
            return False
        integrity_path = contents_dir / "integrity.json"
        if integrity_path.exists():
            return not integrity_manifest_errors(contents_dir)
        return True
    except Exception:
        return False

def archive_entry_valid(archive_path: Path, expected_checksum: str = None) -> bool:
    """Check source checksum and required archive artifacts before cache reuse."""
    if is_superseded_path(archive_path) or not Path(archive_path).is_dir():
        return False
    parsed = parse_cksum(archive_path / "cksum")
    if not parsed:
        return False
    stored, recorded_name = parsed
    if expected_checksum and stored != expected_checksum:
        return False

    # Compressed archives store their contents in payload.lzma; resolve to a
    # readable directory (unpacked on demand, cached for the session).
    if is_compressed(archive_path):
        try:
            contents_dir = resolve_archive(archive_path)
        except ArchiveError:
            return False
    else:
        contents_dir = archive_path
    return verify_archive_contents(contents_dir, stored, recorded_name)

def find_archive_entry(archive_dir, checksum: str) -> Optional[Path]:
    """Find if a document with this checksum already exists in archive."""
    if not archive_dir.exists():
        return None
    for entry in archive_dir.iterdir():
        if is_live_archive_dir(entry):
            stored = parse_cksum(entry / "cksum")
            if stored and stored[0] == checksum:
                if archive_entry_valid(entry, checksum):
                    return entry
                print(f"  Warning: matching archive is incomplete or corrupt; rebuilding: {entry}")
    return None

def build_archive_search_index(archive_path, dry_run: bool = False) -> dict:
    """Build and atomically write ``search_index.json`` for an archive (task 069).

    Reads every chunk (resolving compressed payloads), produces a
    deterministic BM25 index identical to the one written at ingest time,
    and writes it with a temp-file + replace. Idempotent for unchanged
    chunk sets. Returns a status dict.
    """
    archive_path = Path(archive_path)
    try:
        contents_dir = resolve_archive(archive_path)
    except ArchiveError as exc:
        return {"status": "error", "message": f"corrupt archive: {exc}", "archive": archive_path.name}
    chunks_dir = contents_dir / "chunks_adoc"
    if not chunks_dir.is_dir():
        return {"status": "error", "message": "no chunks directory", "archive": archive_path.name}
    documents = [(chunk.name, chunk.read_text(encoding="utf-8", errors="ignore"))
                 for chunk in sorted(chunks_dir.glob("*.md"))]
    if not documents:
        return {"status": "skipped", "message": "no chunks", "archive": archive_path.name}
    index = build_bm25_index(documents)
    serialized = json.dumps(index, indent=2, sort_keys=True)
    destination = archive_path / "search_index.json"
    if destination.is_file():
        try:
            existing = destination.read_text(encoding="utf-8")
        except OSError:
            existing = None
        if existing == serialized or existing == serialized + "\n":
            return {"status": "unchanged", "archive": archive_path.name, "num_docs": index["num_docs"]}
    if dry_run:
        return {"status": "planned", "archive": archive_path.name, "num_docs": index["num_docs"]}
    import tempfile
    fd, tmp_name = tempfile.mkstemp(dir=archive_path, prefix=".search_index.", suffix=".tmp")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            handle.write(serialized)
            handle.write("\n")
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(tmp_name, destination)
    except OSError as exc:
        try:
            Path(tmp_name).unlink(missing_ok=True)
        except OSError:
            pass
        return {"status": "error", "message": str(exc), "archive": archive_path.name}
    # Keep integrity coverage consistent now that search_index.json exists.
    if not is_compressed(archive_path) and (archive_path / "integrity.json").is_file():
        try:
            write_integrity_manifest(archive_path)
        except OSError:
            pass
    return {"status": "built", "archive": archive_path.name, "num_docs": index["num_docs"]}

def compress_archive(archive_path: Path) -> None:
    """Pack an archive's artifacts into ``payload.lzma`` + ``manifest.json``.

    Keeps ``cksum`` plain (the identity key) and moves every other artifact
    (original source, map.yaml, chunks, polished document, summaries) into a
    single LZMA-compressed payload. This makes the archive use the compressed
    format designed in ``docs/adr/lzma-compressed-archive-design.md``.
    """
    from archive.compressed_store import pack

    members, original_tuple = collect_archive_members(archive_path)
    pack(archive_path, members, original=original_tuple)
    # Task 096: verify before deleting loose originals (never lose data on a
    # bad pack); roll back the payload on any verification failure.
    try:
        valid = archive_entry_valid(archive_path)
    except Exception:
        valid = False
    if not valid:
        (archive_path / "payload.lzma").unlink(missing_ok=True)
        (archive_path / "manifest.json").unlink(missing_ok=True)
        raise ArchiveError("compressed pack failed verification; loose originals kept")
    remove_loose_archive_files(archive_path)

def migrate_archive_to_compressed(archive_path: Path, dry_run: bool = False) -> dict:
    """Migrate an uncompressed archive to the compressed format (task 033).

    Packs the artifacts into ``payload.lzma`` + ``manifest.json``, verifies the
    result (unpack + checksums + consistency), and only then removes the loose
    files so the original is kept until verified. On verification failure the
    payload is discarded and the original archive is left intact (rollback).

    Returns a status dict.
    """
    from archive.compressed_store import pack

    archive_path = Path(archive_path)
    if not archive_path.is_dir():
        return {"status": "error", "message": f"archive not found: {archive_path}"}
    if is_compressed(archive_path):
        return {"status": "skipped", "message": "already compressed"}
    if not archive_entry_valid(archive_path):
        return {"status": "error", "message": "archive invalid before migration"}

    members, original_tuple = collect_archive_members(archive_path)
    try:
        pack(archive_path, members, original=original_tuple)
    except Exception as exc:
        return {"status": "error", "message": f"could not pack archive: {exc}"}

    # Verify the compressed archive before dropping the loose files.
    try:
        valid = archive_entry_valid(archive_path)
    except Exception as exc:
        valid = False
        message = f"verification error: {exc}"
    else:
        message = None

    if not valid:
        if message is None:
            message = "compressed archive failed verification"
        # Roll back: discard the payload, keep the original loose files.
        (archive_path / "payload.lzma").unlink(missing_ok=True)
        (archive_path / "manifest.json").unlink(missing_ok=True)
        return {"status": "error", "message": message}

    if dry_run:
        (archive_path / "payload.lzma").unlink(missing_ok=True)
        (archive_path / "manifest.json").unlink(missing_ok=True)
        return {"status": "ok", "message": "dry-run: archive would be compressed"}

    remove_loose_archive_files(archive_path)
    return {"status": "ok", "message": "archive compressed", "archive": str(archive_path)}

def list_archives(archive_dir):
    """List all archived documents."""
    print(f"\n{'='*60}")
    print(f"Archived Documents")
    print(f"{'='*60}\n")

    if not archive_dir.exists():
        print("  No archives found.")
        return

    count = 0
    for entry in sorted(archive_dir.iterdir()):
        if is_live_archive_dir(entry):
            parsed = parse_cksum(entry / "cksum")
            if parsed:
                checksum, recorded_name = parsed
                # Task 096: resolve compressed payloads; tolerate corruption.
                try:
                    contents_dir = resolve_archive(entry)
                except ArchiveError:
                    contents_dir = entry
                map_file = contents_dir / "map.yaml"
                chunks_dir = contents_dir / "chunks_adoc"
                chunk_count = len(list(chunks_dir.glob("*.md"))) if chunks_dir.exists() else 0

                print(f"  {entry.name}")
                print(f"    Checksum: {checksum[:16]}...")
                print(f"    Chunks: {chunk_count}")
                if map_file.exists():
                    print(f"    Map: {map_file.name}")
                if not recorded_name.startswith("original."):
                    print("    Note: legacy cksum (run --migrate-cksum to fix)")
                print()
                count += 1
            elif (entry / "cksum").exists():
                print(f"  {entry.name}")
                print("    Checksum: invalid manifest (run --migrate-cksum after repairing)")
                print()
                count += 1

    print(f"Total: {count} archived document(s)")

def verify_archive(archive_dir, doc_name: str):
    """Verify integrity of an archive entry."""
    archive_path = archive_dir / doc_name
    if not archive_path.exists():
        print(f"  ✗ Archive not found: {doc_name}")
        return False

    parsed = parse_cksum(archive_path / "cksum")
    if archive_entry_valid(archive_path) and parsed:
        checksum, recorded_name = parsed
        print(f"  ✓ Archive integrity verified: {doc_name}")
        if not recorded_name.startswith("original."):
            print("    Note: legacy cksum names the input file; run --migrate-cksum to fix")
        print(f"    Original checksum matches: {checksum[:16]}...")
        if is_compressed(archive_path):
            # Compressed entries carry manifest.json, not integrity.json,
            # by design (task 00205) — naming them "legacy" was wrong.
            print("    Compressed entry: source, map, and chunk checksums verified against payload.lzma.")
        elif (archive_path / "integrity.json").is_file():
            print("    Source, map, and chunk SHA-256 checksums match integrity.json.")
        else:
            print("    Map and chunk counts are consistent; legacy archive has no per-artifact integrity manifest.")
        return True
    print(f"  ✗ Archive is incomplete or corrupt: {doc_name}")
    return False

def verify_checksum(archive_dir, doc_name: str) -> bool:
    """Check an entry's ``cksum`` digest against its archived original.

    This is the ``sha256sum -c cksum`` check for entries where the named
    file is not a plain file on disk — above all compressed entries,
    whose ``original.*`` lives inside ``payload.lzma`` (task 00205). The
    archive is resolved first (``resolve_archive()`` unpacks compressed
    entries on demand), then the recorded digest is compared with the
    archived original's digest, in ``sha256sum -c`` output shape.
    """
    archive_path = archive_dir / doc_name
    if not archive_path.is_dir():
        print(f"  ✗ Archive not found: {doc_name}")
        return False
    parsed = parse_cksum(archive_path / "cksum")
    if not parsed:
        print(f"  ✗ Invalid or unreadable cksum manifest: {doc_name}")
        return False
    checksum, recorded_name = parsed
    compressed = is_compressed(archive_path)
    try:
        contents_dir = resolve_archive(archive_path) if compressed else archive_path
    except ArchiveError as exc:
        print(f"  ✗ Could not resolve archive contents: {exc}")
        return False
    originals = sorted(Path(contents_dir).glob("original.*"))
    if len(originals) != 1:
        print(f"  ✗ Expected exactly one archived original, found {len(originals)}: {doc_name}")
        return False
    original = originals[0]
    if recorded_name.startswith("original.") and original.name != recorded_name:
        print(f"{recorded_name}: FAILED (archived copy is named {original.name})")
        return False
    ok = compute_sha256(original) == checksum.lower()
    label = recorded_name if recorded_name.startswith("original.") else original.name
    print(f"{label}: {'OK' if ok else 'FAILED'}")
    if compressed:
        print("    (compressed entry: checked against the resolved payload.lzma contents)")
    if ok and not recorded_name.startswith("original."):
        print("    Note: legacy cksum names the input file; run --migrate-cksum to fix")
    return ok

def migrate_cksum(archive_dir, doc_name: str, dry_run: bool = False) -> dict:
    """Rewrite a legacy ``cksum`` so it names the archived ``original.<ext>``.

    Non-destructive by default: pass ``dry_run=True`` to preview. The real
    write uses a temp file + ``os.replace`` so an interrupted migration can
    never leave a half-written manifest. The integrity manifest, when
    present, is refreshed in the same pass.
    """
    import tempfile

    archive_path = archive_dir / doc_name
    if not archive_path.is_dir():
        return {"status": "error", "message": f"archive not found: {doc_name}"}
    parsed = parse_cksum(archive_path / "cksum")
    if parsed:
        digest, recorded = parsed
    else:
        # task 0106: a manifest holding only the bare digest is repairable —
        # the archived original is discoverable from the entry itself, so it
        # must not be a permanent "invalid" entry. Anything else stays an error.
        digest, recorded = _bare_digest(archive_path / "cksum")
        if not digest:
            return {"status": "error", "message": "invalid or missing cksum manifest"}
    try:
        contents_dir = resolve_archive(archive_path) if is_compressed(archive_path) else archive_path
    except ArchiveError as exc:
        return {"status": "error", "message": f"corrupt archive: {exc}"}
    originals = sorted(contents_dir.glob("original.*"))
    if len(originals) != 1:
        return {"status": "error", "message": "expected exactly one original.* file"}
    if compute_sha256(originals[0]) != digest:
        return {"status": "error", "message": "original checksum does not match cksum"}
    new_line = f"{digest}  {originals[0].name}\n"
    current = (archive_path / "cksum").read_text(encoding="utf-8")
    if current == new_line:
        return {"status": "skipped", "message": "cksum already names the archived original"}
    if dry_run:
        return {"status": "planned", "from": recorded, "to": originals[0].name,
                "message": f"{recorded or '<bare digest>'!r} -> {originals[0].name!r}"}

    cksum_path = archive_path / "cksum"
    fd, tmp_name = tempfile.mkstemp(dir=archive_path, prefix=".cksum.", suffix=".tmp")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            handle.write(new_line)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(tmp_name, cksum_path)
    except OSError as exc:
        try:
            Path(tmp_name).unlink(missing_ok=True)
        except OSError:
            pass
        return {"status": "error", "message": f"could not update cksum: {exc}"}

    manifest_path = archive_path / "integrity.json"
    if manifest_path.is_file():
        try:
            manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
            if isinstance(manifest.get("files"), dict) and "cksum" in manifest["files"]:
                manifest["files"]["cksum"] = compute_sha256(cksum_path)
                fd2, tmp2 = tempfile.mkstemp(dir=archive_path, prefix=".integrity.", suffix=".tmp")
                with os.fdopen(fd2, "w", encoding="utf-8") as handle:
                    json.dump(manifest, handle, indent=2)
                    handle.write("\n")
                    handle.flush()
                    os.fsync(handle.fileno())
                os.replace(tmp2, manifest_path)
        except (OSError, ValueError) as exc:
            return {"status": "ok", "message": f"cksum updated; integrity manifest refresh failed: {exc}",
                    "from": recorded, "to": originals[0].name}
    return {"status": "ok", "from": recorded, "to": originals[0].name,
            "message": f"cksum now names {originals[0].name}"}

def inspect_archive(archive_dir, doc_name: str) -> bool:
    """Print structure, extraction quality, and warnings for an archive entry."""
    archive_path = archive_dir / doc_name
    if not archive_path.exists():
        print(f"  ✗ Archive not found: {doc_name}")
        return False

    valid = archive_entry_valid(archive_path)
    contents_dir = resolve_archive(archive_path)
    map_path = contents_dir / "map.yaml"
    map_data = {}
    if map_path.is_file():
        try:
            map_data = yaml.safe_load(map_path.read_text(encoding="utf-8")) or {}
        except Exception as exc:
            print(f"  ✗ Failed to parse map.yaml: {exc}")
            return False

    parsed = parse_cksum(archive_path / "cksum")
    checksum = parsed[0] if parsed else "missing/invalid"
    print(f"\n{'='*60}")
    print(f"Archive Inspection: {doc_name}")
    print(f"{'='*60}")
    print(f"  Valid: {'yes' if valid else 'no'}")
    print(f"  Document: {map_data.get('document', doc_name)}")
    print(f"  Checksum: {checksum}")
    print(f"  Integrity manifest: {'yes' if (archive_path / 'integrity.json').is_file() else 'no (legacy)'}")
    sd = map_data.get("structure_detection") or {}
    if sd:
        print(f"  Structure method: {sd.get('method', 'unknown')}")
        if sd.get("confidence"):
            print(f"  Confidence: {sd.get('confidence')}")
    eq = map_data.get("extraction_quality") or {}
    if eq:
        print(f"  Checked pages: {eq.get('checked_pages', 0)}, OCR pages: {len(eq.get('ocr_pages', []))}, Remaining image-only: {len(eq.get('remaining_image_only_pages', eq.get('image_only_pages', [])))}")
    warnings = map_data.get("warnings") or []
    if warnings:
        print("  Warnings:")
        for w in warnings:
            print(f"    - {w}")
    entries = map_data.get("entries") or []
    print(f"  Sections ({len(entries)}):")
    for idx, entry in enumerate(entries, 1):
        loc = entry.get("page_range") or entry.get("source_range") or "?"
        print(f"    {idx:03d}. {entry.get('title', 'Untitled')} ({loc})")
    return valid
