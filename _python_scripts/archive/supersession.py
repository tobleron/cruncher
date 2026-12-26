"""The superseded store: moving a replaced entry out of the live library (task 00248).

``archive_store.py`` owns what an entry *is* (cksum, integrity, verification,
listing); this module owns what happens when a version is **replaced** — a
forced reprocess or a duplicate-checksum cleanup moves the old entry under
``data/archive/_superseded/<checksum>/<timestamp>/<entry>/`` with a
``supersession.json``, and the store is pruned rather than versioned in git
(task 00114). Split out of ``archive_store.py`` so the rollback store is one
concern in one module, reached from ``crunch.py`` the same way as before.

The layout is described in ``README.md`` → *Superseded archive entries* and
``AGENTS.md`` → *Archive Structure*; nothing here changes it.
"""

from __future__ import annotations

import json
import os
import shutil
from datetime import datetime
from pathlib import Path

from archive.archive_store import is_live_archive_dir, parse_cksum


def supersede_archive(archive_dir, entry: Path, checksum: str, replaced_by: str,
                      reason: str = "forced reprocess") -> Path:
    """Move a live archive entry out of the library, recording who replaced it.

    Superseded entries remain available for recovery under
    ``data/archive/_superseded/<checksum>/<timestamp>/`` but are invisible to
    listing, reuse and retrieval.
    """
    entry = Path(entry)
    stamp = datetime.now().strftime("%Y%m%d%H%M%S%f")
    destination = archive_dir / "_superseded" / checksum / stamp / entry.name
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.move(str(entry), str(destination))
    (destination / "supersession.json").write_text(
        json.dumps({
            "checksum": checksum,
            "superseded_at": datetime.now().isoformat(),
            "superseded_by": replaced_by,
            "reason": reason,
            "previous_name": entry.name,
        }, indent=2) + "\n", encoding="utf-8"
    )
    return destination


def cleanup_superseded(archive_dir, dry_run: bool = True) -> dict:
    """Report (and optionally apply) supersession of legacy duplicate entries.

    For each checksum group in the live library the entry with the most
    chunks (ties broken by name) is kept canonical; the rest are moved
    under ``_superseded``. Never destructive without ``dry_run=False``.
    """
    groups = {}
    for entry in sorted(archive_dir.iterdir()) if archive_dir.exists() else []:
        if not is_live_archive_dir(entry):
            continue
        parsed = parse_cksum(entry / "cksum")
        if not parsed:
            continue
        groups.setdefault(parsed[0], []).append(entry)
    planned = []
    for checksum, entries in groups.items():
        if len(entries) < 2:
            continue
        canonical = min(entries, key=lambda p: (
            -len(list((p / "chunks_adoc").glob("*.md"))), p.name))
        for entry in entries:
            if entry != canonical:
                planned.append((checksum, entry, canonical.name))
    result = {
        "dry_run": dry_run,
        # `groups` counts every checksum group; `duplicate_groups` counts only
        # the ones with two or more live entries, i.e. the ones that can move.
        "groups": len(groups),
        "duplicate_groups": sum(1 for entries in groups.values() if len(entries) >= 2),
        "planned": [], "moved": [], "errors": [],
    }
    for checksum, entry, canonical in planned:
        result["planned"].append(f"{entry.name} -> superseded by {canonical}")
        if not dry_run:
            try:
                supersede_archive(archive_dir, entry, checksum, canonical, "duplicate checksum cleanup")
                result["moved"].append(entry.name)
            except OSError as exc:
                result["errors"].append(f"{entry.name}: {exc}")
    return result


def _tree_size(path) -> int:
    """Total bytes under ``path`` (0 for a missing or unreadable file)."""
    total = 0
    for root, _dirs, files in os.walk(path):
        for name in files:
            try:
                total += os.path.getsize(os.path.join(root, name))
            except OSError:
                continue
    return total


def prune_superseded(archive_dir, dry_run: bool = True) -> dict:
    """Report (and optionally apply) pruning of the ``_superseded`` store.

    Each checksum bucket whose checksum still has a live entry is a
    secondary copy of a document the library keeps, so it can go. A bucket
    with **no** live counterpart is the only case where pruning could lose
    a document: those are reported and kept, never silently dropped.
    Never destructive without ``dry_run=False`` (task 00114).
    """
    archive_dir = Path(archive_dir)
    store = archive_dir / "_superseded"
    live_checksums = set()
    if archive_dir.exists():
        for entry in sorted(archive_dir.iterdir()):
            if not is_live_archive_dir(entry):
                continue
            parsed = parse_cksum(entry / "cksum")
            if parsed:
                live_checksums.add(parsed[0])
    result = {
        "dry_run": dry_run,
        "checksums": [],     # per-bucket rows: checksum/entries/bytes/has_live/pruned
        "pruned": [],        # checksum buckets removed (or removable, on a preview)
        "kept_no_live": [],  # buckets kept because no live entry carries the checksum
        "errors": [],
        "total_bytes": 0,
        "pruned_bytes": 0,
    }
    if not store.is_dir():
        return result
    for bucket in sorted(p for p in store.iterdir() if p.is_dir()):
        checksum = bucket.name
        entries = sorted(
            p.name for stamp in bucket.iterdir() if stamp.is_dir()
            for p in stamp.iterdir() if p.is_dir())
        size = _tree_size(bucket)
        has_live = checksum.lower() in live_checksums
        row = {"checksum": checksum, "entries": entries, "bytes": size,
               "has_live": has_live, "pruned": False}
        result["checksums"].append(row)
        result["total_bytes"] += size
        if not has_live:
            result["kept_no_live"].append(checksum)
            continue
        result["pruned"].append(checksum)
        result["pruned_bytes"] += size
        if not dry_run:
            try:
                shutil.rmtree(bucket)
                row["pruned"] = True
            except OSError as exc:
                result["errors"].append(f"{checksum}: {exc}")
    return result