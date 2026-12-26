#!/usr/bin/env python3
"""Chunk format validation helper (task 063: inspect sample chunks for formatting consistency).

Checks that generated chunk markdown files keep a consistent structure before any
later layer (e.g. DocLang image/caption extraction, task 064) integrates into chunks:

1. First line is a markdown heading: ``# <title>``.
2. A source metadata line exists: ``*Source: <file>, pages <start>-<end>*`` (or an
   EPUB/logical-section variant).
3. Body content after the metadata line is present and non-empty.

Usage:
    python chunk_format.py <chunk_file_or_dir> [--sample N]
"""

import argparse
import re
import sys
from pathlib import Path

HEADING_RE = re.compile(r"^#+\s+(.+)$")
SOURCE_RE = re.compile(r"^\*Source:.*\*$", re.IGNORECASE)
SOURCE_WITH_PAGES_RE = re.compile(r"pages?\s+\d+\s*[-–]\s*\d+", re.IGNORECASE)
EPUB_SOURCE_RE = re.compile(r"EPUB source pages\s+\d+\s*[-–]\s*\d+", re.IGNORECASE)
# Non-paginated sources (TXT/HTML/DOCX/EPUB logical sections) are valid location metadata.
LOGICAL_SECTION_RE = re.compile(r"logical section(?: \d+)? \(no PDF page numbers\)", re.IGNORECASE)
# The one owner of the non-live archive directory set (task 00210); the
# pipeline's listing loops read the same constant from ``utils``.
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from utils import NON_LIVE_ARCHIVE_DIRS  # noqa: E402
NON_LIVE_DIRS = NON_LIVE_ARCHIVE_DIRS


def check_chunk_content(content: str) -> list:
    """Return a list of formatting issue strings for one chunk's text."""
    issues = []
    if not content or not content.strip():
        return ["empty chunk content"]
    lines = [line.strip() for line in content.split("\n") if line.strip()]
    if not lines:
        return ["empty chunk content"]
    heading_match = HEADING_RE.match(lines[0])
    if not heading_match or not heading_match.group(1).strip():
        issues.append(f"missing or empty '# <title>' heading on first line: {lines[0][:60]!r}")
    source = next((line for line in lines if SOURCE_RE.match(line)), None)
    if source is None:
        issues.append("missing '*Source: ...*' metadata line")
    elif not (SOURCE_WITH_PAGES_RE.search(source) or EPUB_SOURCE_RE.search(source)
                  or LOGICAL_SECTION_RE.search(source)):
        issues.append(f"source line lacks page range or logical-section marker: {source[:60]!r}")
    body_lines = lines[1:]
    body = "\n".join(body_lines)
    if source and source in body:
        body = body.replace(source, "")
    if not body.strip():
        issues.append("no body content after source metadata line")
    return issues


def check_chunk_file(path: Path) -> list:
    """Return formatting issues for a single chunk file."""
    try:
        content = path.read_text(encoding="utf-8", errors="ignore")
    except OSError as exc:
        return [f"unreadable: {exc}"]
    return check_chunk_content(content)


def iter_chunks(target: Path):
    """Yield chunk files from a chunk file, a directory of ``*.md``, or an archive.

    Accepts a single chunk file, a directory of chunk markdown files, an
    archive-entry root (``<entry>/chunks``), or an archive collection root.
    Missing or irrelevant directories yield nothing (callers warn).
    """
    target = Path(target)
    if target.is_file():
        if target.suffix.lower() == ".md":
            yield target
        return
    if not target.is_dir():
        return
    chunks_dir = target / "chunks_adoc"
    if chunks_dir.is_dir():
        yield from sorted(chunks_dir.glob("*.md"))
        return
    direct = sorted(target.glob("*.md"))
    if direct:
        yield from direct
        return
    # An archive collection root: each live entry's `chunks_adoc/` directory, and nothing else.
    # The walk used to fall through to `target.glob("*.md")` and then into every subdirectory
    # when an entry had no chunks, which reaches `summaries/summary.md` and applies the
    # *chunk* rules to a summary — measured on the mirror's CI, run 49305478183:
    # `checked=4 issues=4`, four "missing '*Source: ...*' metadata line" lines reading
    # `summary.md`, because the published snapshot carries no chunk trees (`data/archive/*/chunks`
    # is excluded by `_python_scripts/publish_github.py`). An entry with no chunks yields nothing.
    for entry in sorted(target.iterdir()):
        if entry.is_dir() and entry.name not in NON_LIVE_DIRS:
            yield from iter_chunks(entry / "chunks_adoc")


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Validate chunk markdown formatting (task 063).")
    parser.add_argument("paths", nargs="*", help="Chunk file or directory of chunk files")
    parser.add_argument("--sample", type=int, default=None, help="Limit directory scan to the first N chunks")
    args = parser.parse_args(argv)

    bad = 0
    checked = 0
    paths = list(args.paths) if args.paths else []
    if not paths:
        # Default to the archive root; iter_chunks walks each live entry.
        paths = [Path(__file__).resolve().parent.parent.parent / "data" / "archive"]
    for target in paths:
        directory = Path(target)
        if not directory.exists():
            print(f"WARNING skipping missing path: {directory}", file=sys.stderr)
            continue
        if directory.is_dir():
            chunks = list(iter_chunks(directory))
            if args.sample:
                chunks = chunks[:args.sample]
            targets = chunks
        else:
            targets = [directory]
        for chunk in targets:
            checked += 1
            issues = check_chunk_file(chunk)
            if issues:
                bad += 1
                for issue in issues:
                    print(f"ISSUE {chunk}: {issue}")
    if not checked:
        # Nothing to check is not the same as nothing wrong, so the step says which it was
        # rather than exiting 0 silently (the vacuity task 00109 removed from CI).
        print("WARNING no chunk markdown under the given paths — nothing was checked",
              file=sys.stderr)
    print(f"checked={checked} issues={bad}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
