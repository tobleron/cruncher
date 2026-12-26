#!/usr/bin/env python3
"""Rename the two chunk folders of an archive entry, in the code and in the documents.

**Task `00406`, the reader, 2026-12-24:** *"we need to do some folder renames to be more accurate / chunks folder
will be asciidoc_chunks_ebook / and the llm folder will be markdown_chunks_llm"* — narrowed the same day: *"sorry make
it chunks_adoc chunks_md more compact this way"*.

`chunks_adoc/` did not say AsciiDoc and `chunks_md/` did not say markdown — it said who reads the file, which is a second fact
about it and not what it is. **The pair names the mark and nothing else**, so the two folders read alike in a listing
and differ only in what they carry.

**The pass is repeatable**, which is why it is a script and not a `sed` line: the same two names are written in the
Rust crates, in `ui/`, in the reference implementation the parity jobs compare against, in the ignore rules and in
the documents, and a second rename would run over all of them the same way.

**Three things are deliberately left alone**, and the guards below are what keeps them:

- **A JSON key or an index** — `"chunks": files.len()` is a count and `document["llm"]` reads a field, and neither
  names a folder.
- **A book level** — `"source": "chunks"` is the level an open is at (`ui/frontend/src/lib/conversation.js` →
  `BOOK_LEVEL`), not a directory.
- **A crate path** — `crates/llm/` is the workspace member and not the folder.

Run it with the venv interpreter and `-I`, and pass the roots as arguments:

    portable_tools/venv_data_cruncher/bin/python -I _python_scripts/rename_chunk_folders.py \\
        crates ui/src _python_scripts tests README.md AGENTS.md docs .gitignore
"""

from __future__ import annotations

import os
import re
import sys

RENAMES = {"chunks": "chunks_adoc", "llm": "chunks_md"}

QUOTED = re.compile(r'"(chunks|llm)"')
PATHED = re.compile(r'"(chunks|llm)/')
BARE = re.compile(r"(chunks|llm)/")

SUFFIXES = (".rs", ".py", ".md", ".txt")


def keeps_quoted(before: str, after: str) -> bool:
    """**Whether a quoted name is a JSON key, an index, a level or a header** rather than a folder."""
    return (
        before.endswith("[")  # an index: document["llm"]
        or after.startswith(":")  # an object key: "chunks": listings
        or before.endswith('"source":')  # the book level, not a directory
        or (before.endswith(",") and after.startswith(")"))  # a printed column header
    )


def keeps_bare(before: str) -> bool:
    """**Whether a bare path is part of a longer word or a crate** rather than the folder.

    **A backslash is a boundary and not a letter**, and the measurement is why: a Rust fixture written as
    `"…excerpt\\nchunks_adoc/a.adoc"` puts the folder after an escape, so the character before it is the `n` of `\\n` and an
    alnum test reads it as the tail of a longer word. The first pass did exactly that and left **two** tests in
    `crates/cli/src/commands/trace.rs` failing — the fixture kept `chunks_adoc/a.adoc` while the key it looked up became
    `chunks_adoc/a.adoc`. **The character before the backslash decides it.**
    """
    last = before[-1:]

    if last in {"-", "_"}:
        return True
    if last.isalnum() and (len(before) < 2 or before[-2] != "\\"):
        return True

    return before.endswith("crates/")


def rewrite(line: str) -> str:
    out: list[str] = []
    position = 0

    for match in PATHED.finditer(line):
        out.append(line[position : match.start()])
        out.append('"{}/'.format(RENAMES[match.group(1)]))
        position = match.end()
    # The quoted form runs after the pathed one, so `"chunks_adoc/…` is already rewritten and cannot be matched twice.
    position = _quoted(line, position, out)
    position = _bare(line, position, out)
    out.append(line[position:])

    return "".join(out)


def _quoted(line: str, position: int, out: list[str]) -> int:
    for match in QUOTED.finditer(line, position):
        out.append(line[position : match.start()])
        if not keeps_quoted(line[: match.start()].rstrip(), line[match.end() :].lstrip()):
            out.append('"{}"'.format(RENAMES[match.group(1)]))
        else:
            out.append(match.group(0))
        position = match.end()
    return position


def _bare(line: str, position: int, out: list[str]) -> int:
    for match in BARE.finditer(line, position):
        out.append(line[position : match.start()])
        before = line[: match.start()]
        if keeps_bare(before):
            out.append(match.group(0))
        else:
            out.append("{}​/".format(RENAMES[match.group(1)]).replace("​", ""))
        position = match.end()
    return position


def files_under(root: str) -> list[str]:
    if os.path.isfile(root):
        return [root]
    if root == ".gitignore":
        return [root]

    found: list[str] = []
    for directory, folders, names in os.walk(root):
        folders[:] = [folder for folder in folders if folder not in {"target", "node_modules", ".git", "static"}]
        for name in names:
            if name.endswith(SUFFIXES) or name == ".gitignore":
                found.append(os.path.join(directory, name))
    return sorted(found)


def main() -> int:
    roots = sys.argv[1:] or ["crates", "ui/src", "_python_scripts", "tests", "README.md", "AGENTS.md", "docs", ".gitignore"]

    changed = 0
    for root in roots:
        for path in files_under(root):
            original = open(path, encoding="utf-8").read()
            rewritten = "".join(rewrite(line) for line in original.splitlines(keepends=True))
            if rewritten != original:
                open(path, "w", encoding="utf-8").write(rewritten)
                changed += 1
                print("  {}".format(path))

    print("  {} files rewritten".format(changed))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())