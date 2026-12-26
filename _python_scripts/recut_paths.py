#!/usr/bin/env python3
"""Repoint every citation after the 2026-12-23 re-cut.

The tree took three kinds of move, and this script is the one pass that carries all
of them so no citation is rewritten twice with two different results:

- **The produced folders moved under one folder** — ``archive/``, ``input/``,
  ``output/``, ``assets/``, ``sample-chunks/`` and ``dictionary/`` are now under
  ``data/``, so every citation gains a ``data/`` segment.
- **Every Python file has one home** — the reference implementation's files and the
  operational folder's both live under ``_python_scripts/``, so ``legacy/scripts/``
  and ``scripts/`` collapse onto it, and the import prefix ``scripts.`` goes away
  with them.
- **The assembled books moved into their own entry**, which is a per-book move and is
  not done here.

Two guards carry the whole thing. A folder name only takes the new prefix when the
character before it is not a letter, a digit, ``_``, ``.``, ``/`` or ``-`` — so a path
already under another folder is left alone, and ``subscripts.`` is not an import. And
the reference's own ``archive/`` subfolder is reached only through the ``legacy/scripts``
rule, which runs before the ``archive/`` rule, so it never picks up a ``data/`` segment.

Records are not rewritten: the caller restores ``sessions/`` and the closed task folders
afterwards, because a session note describes the tree as it was on its day.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

# The folders that now sit under `data/`. Each takes one extra segment.
DATA_FOLDERS = ("archive", "input", "output", "assets", "sample-chunks", "dictionary")

# The records: dated snapshots and closed task files. They keep the paths they were
# written against, so the pass runs over them and the caller puts them back.
RECORD_FOLDERS = ("sessions", "tasks/02_Done", "tasks/03_Postponed")

# Before any text rule: the Python `sys.path` forms, where the folder names are
# separate string segments rather than one path.
PYTHON_PATH_RULES = (
    ('"legacy" / "scripts"', '"_python_scripts"'),
    ('"legacy" / "scripts" / ', '"_python_scripts" / '),
    ('/ "legacy")', '/ "_python_scripts")'),
    ('"scripts" / ', '"_python_scripts" / '),
    ('/ "scripts")', '/ "_python_scripts")'),
)

# The path-join forms, in Rust and in the Python test support.
# The join form takes the same guard the segment form takes: an already-prefixed call
# ends in `.join("archive")` preceded by `).`, and a real one is preceded by an identifier.
JOIN_RULES = tuple(
    (rf'(?<!\)\.)join\("{folder}"', rf'join("data").join("{folder}")')
    for folder in DATA_FOLDERS
) + tuple(
    (f'root / "{folder}"', f'root / "data" / "{folder}"') for folder in DATA_FOLDERS
)

# The documents that moved under the documents folder, by name. A bare filename carries
# no slash, so it needs its own rule and the same guard as the folders.
MOVED_DOCUMENTS = ("Objectives.md", "GLOSSARY.md", "CHANGELOG.md")

# The text rules, in the order they must run: the reference's own path first, so its
# subfolders are already under the new name before the folder rules see them.
TEXT_RULES = (
    ("legacy/scripts", "_python_scripts"),
    (r"(^|[^A-Za-z0-9_./-])scripts/", r"\1_python_scripts/"),
    (r"(^|[^A-Za-z0-9_])scripts\.", r"\1"),
) + tuple(
    # A folder name written as a separate path segment, which is how the Python side and
    # the tests name it: `PROJECT_ROOT / "archive"` rather than `archive/`. The lookbehind
    # is what keeps a second run from taking an already-prefixed segment and prefixing it
    # again: `X / "data" / "archive"` already ends in ` / "archive"`.
    (rf'(?<!data") / "{folder}"', rf' / "data" / "{folder}"') for folder in DATA_FOLDERS
) + tuple(
    (rf"(^|[^A-Za-z0-9_./-]){folder}/", rf"\1data/{folder}/") for folder in DATA_FOLDERS
) + tuple(
    (rf"(^|[^A-Za-z0-9_./-]){re.escape(document)}", rf"\1docs/{document}")
    for document in MOVED_DOCUMENTS
)


def tracked_files(root: Path) -> list[Path]:
    """Every tracked file, resolved against the project root."""
    listing = subprocess.run(
        ["git", "ls-files", "-z"], cwd=root, capture_output=True, check=True
    ).stdout.decode()
    return [root / entry for entry in listing.split("\0") if entry]


def is_record(path: Path, root: Path) -> bool:
    """Whether a file is a dated record rather than a live citation."""
    relative = path.relative_to(root).as_posix()
    return any(relative.startswith(folder + "/") for folder in RECORD_FOLDERS)


def rewrite(text: str) -> tuple[str, int]:
    """Apply every rule, returning the new text and how many rules fired."""
    fired = 0
    for old, new in (*PYTHON_PATH_RULES, *JOIN_RULES, *TEXT_RULES):
        # A literal carries parentheses and slashes that mean themselves, so it is
        # escaped before it reaches the pattern compiler; the guard rules are patterns,
        # and every one of them opens with a parenthesis of its own.
        pattern = old if old.startswith("(") else re.escape(old)
        replaced, count = re.subn(pattern, new, text)
        if count:
            fired += count
            text = replaced
    return text, fired


def main() -> int:
    root = Path(sys.argv[1] or ".").resolve()
    touched: list[tuple[str, int]] = []
    records = 0

    for path in tracked_files(root):
        if not path.is_file():
            continue
        original = path.read_text(encoding="utf-8", errors="replace")
        rewritten, fired = rewrite(original)
        if not fired:
            continue
        if is_record(path, root):
            records += 1
            continue
        path.write_text(rewritten, encoding="utf-8")
        touched.append((path.relative_to(root).as_posix(), fired))

    for relative, fired in sorted(touched, key=lambda item: -item[1])[:15]:
        print(f"{fired:>4}  {relative}")
    print(f"files rewritten: {len(touched)}   rules fired: {sum(n for _, n in touched)}")
    print(f"records left as written: {records}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())