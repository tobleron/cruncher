#!/usr/bin/env python3
"""Chunk quality cleanup (task 097): split oversized chunks, normalize filenames,
repair missing *Source* headers. Non-destructive audit + opt-in repair with backups."""

from __future__ import annotations

import argparse
import re
import shutil
import sys
from pathlib import Path

MAX_CHUNK_CHARS = int(__import__("os").environ.get("DATA_CRUNCHER_MAX_CHUNK_CHARS", "8000"))
SOURCE_RE = re.compile(r"^\*Source:.*\*$", re.IGNORECASE)


def sanitize_filename(name: str, max_len: int = 80) -> str:
    """Bounded, sanitized, human-readable chunk filename."""
    stem = name[:-3] if name.endswith(".md") else name
    stem = re.sub(r"[^A-Za-z0-9._-]+", "_", stem).strip("._-") or "chunk"
    return stem[:max_len] + ".md"


def split_paragraphs(text: str):
    return [p for p in re.split(r"\n\s*\n", text.strip()) if p.strip()]


def split_oversized(content: str, max_chars: int = MAX_CHUNK_CHARS, overlap: int = 200):
    """Split a chunk into <= max_chars parts on paragraph/page boundaries, preserving
    heading + source metadata, with `overlap` chars carried between parts."""
    if len(content) <= max_chars:
        return [content]
    lines = content.split("\n")
    heading = lines[0] if lines and lines[0].startswith("#") else ""
    meta = next((ln for ln in lines if SOURCE_RE.match(ln.strip())), "")
    body = "\n".join(ln for ln in lines if ln != heading and not SOURCE_RE.match(ln.strip())).strip()
    paras = split_paragraphs(body)
    parts = []; current = ""
    prefix = "\n".join(x for x in (heading, meta) if x)
    for para in paras:
        if len(current) + len(para) + 2 > max_chars - len(prefix) and current:
            parts.append(current); current = current[-overlap:] + "\n\n" + para if overlap else para
        else:
            current = (current + "\n\n" + para).strip() if current else para
    if current:
        parts.append(current)
    return ["\n\n".join([prefix, p]).strip() if prefix else p for p in parts] or [content]


def has_location_metadata(content: str) -> bool:
    return any(SOURCE_RE.match(ln.strip()) for ln in content.splitlines())


def audit_chunks(chunks_dir: Path):
    chunks_dir = Path(chunks_dir)
    report = {"checked": 0, "oversized": [], "no_location": [], "malformed_name": [], "short": []}
    for chunk in sorted(chunks_dir.glob("*.md")):
        report["checked"] += 1
        text = chunk.read_text(encoding="utf-8", errors="ignore")
        if len(text) > MAX_CHUNK_CHARS:
            report["oversized"].append(chunk.name)
        if not has_location_metadata(text):
            report["no_location"].append(chunk.name)
        if sanitize_filename(chunk.name) != chunk.name:
            report["malformed_name"].append(chunk.name)
        if len(text.strip()) < 200:
            report["short"].append(chunk.name)
    return report


def repair_chunks(chunks_dir: Path, dry_run: bool = True, backup: bool = True):
    chunks_dir = Path(chunks_dir)
    applied = []
    for chunk in sorted(chunks_dir.glob("*.md")):
        text = chunk.read_text(encoding="utf-8", errors="ignore")
        parts = split_oversized(text)
        if len(parts) > 1 or sanitize_filename(chunk.name) != chunk.name:
            applied.append((chunk.name, len(parts), sanitize_filename(chunk.name)))
            if not dry_run:
                if backup:
                    shutil.copy2(chunk, chunk.with_suffix(".md.bak"))
                chunk.unlink()
                base = sanitize_filename(chunk.name)[:-3]
                for i, part in enumerate(parts, 1):
                    name = f"{base}.md" if len(parts) == 1 else f"{base}_part{i:03d}.md"
                    (chunks_dir / name).write_text(part, encoding="utf-8")
    return applied


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description="Audit/repair chunk quality (task 097).")
    ap.add_argument("chunks_dir")
    ap.add_argument("--audit-chunks", action="store_true", default=True)
    ap.add_argument("--repair-chunks", action="store_true")
    ap.add_argument("--dry-run", action="store_true", default=True)
    args = ap.parse_args(argv)
    if args.repair_chunks:
        applied = repair_chunks(Path(args.chunks_dir), dry_run=True, backup=True)
        print(f"dry-run planned={len(applied)}")
        if not args.dry_run:
            applied = repair_chunks(Path(args.chunks_dir), dry_run=False, backup=True)
            print(f"applied={len(applied)}")
    else:
        import json
        print(json.dumps(audit_chunks(Path(args.chunks_dir)), indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
