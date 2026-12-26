"""Count the paragraph breaks that land inside a sentence (task `00387`).

A **break** is a blank line between two paragraphs where the paragraph above does not close on a
sentence mark and the paragraph below opens in lower case. That is the break the reader sees: a gap in
the middle of a sentence. Headings, items, figures, anchors and line-block rows are left out, because a
break beside one of them is the page's own layout and not a sentence cut in two.

Read-only. It reads the files a cut wrote and counts them; it writes nothing.

    python3 -I _python_scripts/quality/paragraph_breaks.py data/archive/<entry>/chunks_adoc/*.adoc

**Measured 2026-12-24, over the six live entries, before and after the page-level join** (task `00387`): Rumi
**7 → 7**, Britannica first 100 **410 → 40**, Britannica no text layer **4 → 4**, Britannica pages 46–65
**113 → 7**, *Who Really Rules the World* **26 → 20**, *Science of Everyday Things* **34 → 31** — **594 → 109** in
all. **The figure this file first carried, 595, is stale by one**: it counted the physics book at **35** where the
same script reads **34** over the same tree.

**`blocks` below is a count of lines and not of paragraphs**, which is why it disagrees with
`block_lengths.py` on the same tree: the encyclopedia's first hundred pages read **817** lines and **715**
paragraphs before the join and **443** and **342** after it. A break is read between two lines, so this script
counts lines.

**The table's 550 is not reproducible with this script and the reason is written here.** The task file states the
definition but not the instrument, so the older figure cannot be re-taken with it. Two readings were taken against
it: with the table's four exclusions and strict adjacency the same six books read **709**. So the gap is the
instrument's and not the books', and this script is the count a later session can run.
"""

from __future__ import annotations

import sys
from pathlib import Path

# The marks a paragraph can close on. The same list the measurement in the task file names.
TERMINALS = ".!?:;\"”)"

# The lines a break beside is the page's own layout and not a sentence cut in two.
NOT_PROSE = ("=", "-", "|", "[[", "image::", ".", "#")


def opens_lowcase(line: str) -> bool:
    """Whether the line's first letter is lower case."""
    for character in line:
        if character.isalpha():
            return character.islower()
    return False


def closes_on_a_terminal(line: str) -> bool:
    stripped = line.rstrip()
    return bool(stripped) and stripped[-1] in TERMINALS


def is_prose(line: str) -> bool:
    stripped = line.lstrip()
    return bool(stripped) and not stripped.startswith(NOT_PROSE)


def count(paths: list[Path]) -> tuple[int, int, int]:
    """Breaks, blocks and anchors over the files given."""
    breaks = blocks = anchors = 0

    for path in paths:
        lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
        blocks += sum(1 for line in lines if line.strip())
        anchors += sum(1 for line in lines if line.lstrip().startswith("[["))

        for index in range(len(lines) - 1):
            if lines[index].strip():
                continue
            # A blank line only counts between two paragraphs, so the line above it and the line
            # below it are both read past any further blank lines.
            above = next((lines[position] for position in range(index, -1, -1) if lines[position].strip()), "")
            below = next((lines[position] for position in range(index + 1, len(lines)) if lines[position].strip()), "")

            if is_prose(above) and is_prose(below) and not closes_on_a_terminal(above) and opens_lowcase(below):
                breaks += 1

    return breaks, blocks, anchors


def main(argv: list[str]) -> int:
    paths = [Path(argument) for argument in argv[1:]]
    if not paths:
        print("usage: paragraph_breaks.py <file>…", file=sys.stderr)
        return 2

    breaks, blocks, anchors = count(paths)
    print(f"  breaks {breaks}   blocks {blocks}   anchors {anchors}   over {len(paths)} files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))