"""LZMA-compressed archive store helpers (task 030).

Implements the format designed in ``docs/adr/lzma-compressed-archive-design.md``:

- ``cksum`` and ``manifest.json`` are kept plain (uncompressed) so identity
  lookup and safe unpacking do not require decompression.
- All other archive artifacts (original source, ``map.yaml``, ``chunks_adoc/``,
  polished document, summaries, metadata) are stored in a single
  ``payload.lzma`` (an LZMA-compressed tar) and decompressed on demand into a
  temp directory.

Only the standard library is used (``lzma``, ``tarfile``, ``hashlib``).
"""

from __future__ import annotations

import hashlib
import io
import json
import lzma
import shutil
import tarfile
import tempfile
from contextlib import contextmanager
from datetime import datetime
from pathlib import Path
from typing import Optional, Tuple

FORMAT_VERSION = 1
COMPRESS_FORMAT = "lzma"
DEFAULT_PRESET = 6

# Process-wide cache of extracted compressed archives: archive path -> (fingerprint, tempdir).
# The fingerprint (mtime + size of payload/manifest) invalidates the cache if the
# archive changes, so a session never reads stale decompressed content.
_ARCHIVE_CACHE: dict = {}
_ARCHIVE_CACHE_MAX = int(__import__("os").environ.get("DATA_CRUNCHER_ARCHIVE_CACHE_MAX", "32"))


def _fingerprint(archive_dir: Path) -> str:
    """Fingerprint of compressed payload + manifest for cache invalidation.

    Task 074: resistant to same-size/same-mtime rewrites — includes ns mtime,
    inode, ctime AND a content hash of both files.
    """
    import hashlib
    try:
        parts = []
        for name in ("payload.lzma", "manifest.json"):
            p = archive_dir / name
            if p.is_file():
                st = p.stat()
                digest = hashlib.sha256(p.read_bytes()).hexdigest()
                parts.append(f"{name}:{st.st_mtime_ns}:{st.st_size}:{st.st_ino}:{st.st_ctime_ns}:{digest}")
        return "\x00".join(parts)
    except OSError:
        return ""


def resolve_archive(archive_dir: Path) -> Path:
    """Return the directory whose files represent an archive's contents.

    - Uncompressed (legacy) archive: returns ``archive_dir`` itself.
    - Compressed archive: unpacks ``payload.lzma`` into a temp dir (cached for the
      process/session) and returns that temp dir. The cache is invalidated when the
      payload/manifest change.

    Raises:
        ArchiveError: if a compressed archive is corrupt or missing.
    """
    archive_dir = Path(archive_dir)
    if not is_compressed(archive_dir):
        return archive_dir
    fingerprint = _fingerprint(archive_dir)
    cached = _ARCHIVE_CACHE.get(str(archive_dir))
    if cached is not None and cached[0] == fingerprint:
        return cached[1]
    extracted = unpack(archive_dir)
    if cached is not None:
        shutil.rmtree(cached[1], ignore_errors=True)
    _ARCHIVE_CACHE[str(archive_dir)] = (fingerprint, extracted)
    # Bounded LRU eviction (task 074): drop oldest extracted temp dirs.
    while len(_ARCHIVE_CACHE) > _ARCHIVE_CACHE_MAX:
        oldest_key = next(iter(_ARCHIVE_CACHE))
        _fp, old_extracted = _ARCHIVE_CACHE.pop(oldest_key)
        shutil.rmtree(old_extracted, ignore_errors=True)
    return extracted


def clear_archive_cache() -> None:
    """Drop all cached extracted archives (used by tests / on exit)."""
    for _fp, extracted in _ARCHIVE_CACHE.values():
        shutil.rmtree(extracted, ignore_errors=True)
    _ARCHIVE_CACHE.clear()


class ArchiveError(Exception):
    """Raised when a compressed archive cannot be packed or unpacked."""


def _sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _write_atomic(path: Path, data: bytes) -> None:
    """Write ``data`` to ``path`` atomically (temp file + rename)."""
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_bytes(data)
    tmp.replace(path)


def _read_manifest(archive_dir: Path) -> dict:
    manifest_path = archive_dir / "manifest.json"
    if not manifest_path.is_file():
        raise ArchiveError(
            f"missing manifest.json in {archive_dir}"
        )
    try:
        with open(manifest_path, "r", encoding="utf-8") as f:
            manifest = json.load(f)
    except (json.JSONDecodeError, OSError) as exc:
        raise ArchiveError(f"could not read manifest.json: {exc}") from exc
    if not isinstance(manifest, dict):
        raise ArchiveError("manifest.json is not an object")
    return manifest


def is_compressed(archive_dir: Path) -> bool:
    """Return True if the archive uses the compressed (payload.lzma) format."""
    archive_dir = Path(archive_dir)
    return (archive_dir / "payload.lzma").is_file() and (archive_dir / "manifest.json").is_file()


def collect_archive_members(archive_path: Path) -> tuple:
    """Gather every archive artifact to pack into a compressed payload.

    Returns ``(members, original_tuple)`` where ``members`` maps relative path
    -> bytes and ``original_tuple`` is ``(name, bytes)`` or ``None``.

    Task 00248: this and ``remove_loose_archive_files`` lived in
    ``archive_store.py`` beside the verification that reads them, so the two
    halves of one concern — what goes into the payload, and what leaves the
    entry directory — sat in different modules. They now sit next to
    ``pack``/``unpack``, which are the only other readers of that list.
    """
    archive_path = Path(archive_path)
    members: dict = {}

    original_name = None
    for original in archive_path.glob("original.*"):
        original_name = original.name
        members[original.name] = original.read_bytes()

    map_path = archive_path / "map.yaml"
    if map_path.is_file():
        members["map.yaml"] = map_path.read_bytes()

    chunks_dir = archive_path / "chunks_adoc"
    if chunks_dir.is_dir():
        for chunk in chunks_dir.glob("*.md"):
            members[f"chunks_adoc/{chunk.name}"] = chunk.read_bytes()

    search_index_path = archive_path / "search_index.json"
    if search_index_path.is_file():
        members["search_index.json"] = search_index_path.read_bytes()

    confidence_path = archive_path / "confidence.tsv"
    if confidence_path.is_file():
        members["confidence.tsv"] = confidence_path.read_bytes()

    # task 0104: the top-level summary is what chat reads first, so a
    # compressed archive must carry it — dropping it left chat with an empty
    # summary while the uncompressed layout still had one.
    summary = archive_path / "_Summary.md"
    if summary.is_file():
        members["_Summary.md"] = summary.read_bytes()

    polished = archive_path / "_Polished.md"
    if polished.is_file():
        members["_Polished.md"] = polished.read_bytes()

    polished_chapters = archive_path / "polished_chapters"
    if polished_chapters.is_dir():
        for pc in polished_chapters.glob("*.md"):
            members[f"polished_chapters/{pc.name}"] = pc.read_bytes()

    summaries_dir = archive_path / "summaries"
    if summaries_dir.is_dir():
        for s in summaries_dir.glob("*"):
            if s.is_file():
                members[f"summaries/{s.name}"] = s.read_bytes()

    # Pass the original separately so it is recorded in the manifest.
    original_tuple = None
    if original_name is not None:
        original_tuple = (original_name, members.pop(original_name))
    return members, original_tuple


def remove_loose_archive_files(archive_path: Path) -> None:
    """Remove the loose archive artifacts that are now held in the payload."""
    archive_path = Path(archive_path)
    for original in archive_path.glob("original.*"):
        original.unlink()
    map_path = archive_path / "map.yaml"
    if map_path.is_file():
        map_path.unlink()
    chunks_dir = archive_path / "chunks_adoc"
    if chunks_dir.is_dir():
        shutil.rmtree(chunks_dir)
    summary = archive_path / "_Summary.md"
    if summary.is_file():
        summary.unlink()
    polished = archive_path / "_Polished.md"
    if polished.is_file():
        polished.unlink()
    polished_chapters = archive_path / "polished_chapters"
    if polished_chapters.is_dir():
        shutil.rmtree(polished_chapters)
    summaries_dir = archive_path / "summaries"
    if summaries_dir.is_dir():
        shutil.rmtree(summaries_dir)
    # integrity.json is covered by manifest.json for compressed archives.
    integrity = archive_path / "integrity.json"
    if integrity.is_file():
        integrity.unlink()
    search_index = archive_path / "search_index.json"
    if search_index.is_file():
        search_index.unlink()
    confidence = archive_path / "confidence.tsv"
    if confidence.is_file():
        confidence.unlink()


def pack(
    archive_dir: Path,
    members: dict,
    original: Optional[Tuple[str, bytes]] = None,
    preset: int = DEFAULT_PRESET,
) -> Path:
    """Pack ``members`` into ``<archive_dir>/payload.lzma`` and write ``manifest.json``.

    Args:
        archive_dir: directory that will hold ``payload.lzma`` and ``manifest.json``.
        members: mapping of relative path (str) -> bytes. These become the
            payload members (e.g. ``map.yaml``, ``chunks_adoc/chunk_001.md``).
        original: optional ``(name, bytes)`` for the original source file. It is
            stored inside the payload (under its given name) and recorded in the
            manifest's ``original`` field.
        preset: LZMA preset (1-9). Higher = more compression, slower.

    Returns:
        Path to the written ``payload.lzma``.
    """
    archive_dir = Path(archive_dir)
    archive_dir.mkdir(parents=True, exist_ok=True)

    all_members = dict(members)
    original_name = None
    if original is not None:
        original_name, original_bytes = original
        if not original_name or not original_bytes:
            raise ArchiveError("original must be a (name, bytes) pair")
        all_members[original_name] = original_bytes

    # Build tar in memory.
    buf = io.BytesIO()
    try:
        with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tar:
            for rel_path in sorted(all_members):
                data = all_members[rel_path]
                if not isinstance(rel_path, str) or not rel_path:
                    raise ArchiveError(f"invalid member path: {rel_path!r}")
                info = tarfile.TarInfo(rel_path)
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))
    except (OSError, tarfile.TarError) as exc:
        raise ArchiveError(f"could not build payload tar: {exc}") from exc

    tar_bytes = buf.getvalue()
    try:
        payload = lzma.compress(tar_bytes, preset=preset)
    except (ValueError, lzma.LZMAError) as exc:
        raise ArchiveError(f"could not compress payload: {exc}") from exc

    _write_atomic(archive_dir / "payload.lzma", payload)

    manifest = {
        "version": FORMAT_VERSION,
        "algorithm": "sha256",
        "compression": {"format": COMPRESS_FORMAT, "preset": preset},
        "original": None,
        "members": [
            {"path": rel_path, "sha256": _sha256(all_members[rel_path]), "size": len(all_members[rel_path])}
            for rel_path in sorted(all_members)
        ],
        "created_at": datetime.now().isoformat(),
    }
    if original_name is not None:
        manifest["original"] = {
            "name": original_name,
            "sha256": _sha256(all_members[original_name]),
            "size": len(all_members[original_name]),
        }

    _write_atomic(
        archive_dir / "manifest.json",
        json.dumps(manifest, indent=2, ensure_ascii=False).encode("utf-8"),
    )
    return archive_dir / "payload.lzma"


def unpack(archive_dir: Path) -> Path:
    """Unpack ``payload.lzma`` into a temp directory and verify member checksums.

    Returns the temp directory path. The caller owns cleanup (or use
    :func:`open_archive`).

    Raises:
        ArchiveError: if the payload is corrupt, a member is missing, or a
            member checksum does not match the manifest.
    """
    archive_dir = Path(archive_dir)
    manifest = _read_manifest(archive_dir)

    payload_path = archive_dir / "payload.lzma"
    if not payload_path.is_file():
        raise ArchiveError(f"missing payload.lzma in {archive_dir}")
    try:
        payload = payload_path.read_bytes()
        tar_bytes = lzma.decompress(payload)
    except (OSError, lzma.LZMAError) as exc:
        raise ArchiveError(f"payload.lzma: corrupt or truncated: {exc}") from exc

    tmpdir = Path(tempfile.mkdtemp(prefix="dc-archive-"))
    try:
        with tarfile.open(fileobj=io.BytesIO(tar_bytes), mode="r") as tar:
            tar.extractall(path=tmpdir, filter="data")
    except (tarfile.TarError, OSError) as exc:
        shutil.rmtree(tmpdir, ignore_errors=True)
        raise ArchiveError(f"payload.lzma: could not extract tar: {exc}") from exc

    try:
        for member in manifest.get("members", []):
            path = tmpdir / member["path"]
            if not path.is_file():
                raise ArchiveError(f"member missing: {member['path']}")
            data = path.read_bytes()
            if _sha256(data) != member["sha256"]:
                raise ArchiveError(f"member sha256 mismatch: {member['path']}")
    except ArchiveError:
        shutil.rmtree(tmpdir, ignore_errors=True)
        raise
    return tmpdir


@contextmanager
def open_archive(archive_dir: Path):
    """Context manager: unpack an archive, yield the temp dir, then clean up.

    Usage::

        with open_archive(archive_dir) as extracted:
            map_text = (extracted / "map.yaml").read_text(encoding="utf-8")
    """
    extracted = unpack(archive_dir)
    try:
        yield extracted
    finally:
        shutil.rmtree(extracted, ignore_errors=True)


import atexit  # noqa: E402
atexit.register(clear_archive_cache)
