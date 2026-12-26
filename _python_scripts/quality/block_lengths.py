"""Measure the shape of the blocks a cut wrote (task `00387`).

A **block** is a run of non-blank lines between two blank lines, which is what the reader sees as one
paragraph in the rendered book. The counter reports how many there are, how many run past a length, the
longest, and the median — because the paragraph join that closes a sentence cut across a page (`00387`) buys
its break count by merging blocks, and the merge has a cost that only shows up here.

Read-only. It reads the files a cut wrote and counts them; it writes nothing.

    python3 -I _python_scripts/quality/block_lengths.py data/archive/<entry>/chunks_adoc/*.adoc

**This is not the instrument `paragraph_breaks.py` uses.** That script counts **lines** — every non-blank line
is a block — because a break is read between two lines. This script counts **paragraphs**, because a length is
read over a block and not over a line, and the two counts disagree on the same tree: the encyclopedia's first
hundred pages read **817** lines and **715** paragraphs before the join, and **443** and **342** after it.

**Measured 2026-12-24, over the six live entries, before and after the page-level join** (task `00387`):

| | blocks | over 2 000 | longest | median |
| --- | --- | --- | --- | --- |
| Before | **4 034** | **277** | **18 733** | **154** |
| After | **3 544** | **241** | **33 784** | **121** |

**The longest block grew and the count of long blocks fell**, and both figures are carried here rather than
one of them: the join merged running text that the column seam had cut, so the worst block is a merger of
paragraphs the page printed apart, while the number of blocks over the length fell. The threshold is
**2 000** because that is the floor the fallback chunking leg is stated against
(`DATA_CRUNCHER_PDF_FALLBACK_CHARS`, `AGENTS.md` → *Chunking Strategy*), and not a number fitted to a book.
"""

from __future__ import annotations

import sys
from pathlib import Path

# The floor the fallback chunking leg is stated against. Not fitted to a book.
LONG = 2000


def blocks(paths: list[Path]) -> list[int]:
    """The length of every paragraph block in the files given, in characters."""
    lengths: list[int] = []

    for path in paths:
        run: list[str] = []

        for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
            if line.strip():
                run.append(line)
                continue

            if run:
                lengths.append(len("\n".join(run)))
                run = []

        if run:
            lengths.append(len("\n".join(run)))

    return lengths


def main(argv: list[str]) -> int:
    paths = [Path(argument) for argument in argv[1:]]
    if not paths:
        print("usage: block_lengths.py <file>…", file=sys.stderr)
        return 2

    lengths = blocks(paths)
    if not lengths:
        print("  blocks 0   over 2000 0   longest 0   median 0   over 0 files")
        return 0

    ordered = sorted(lengths)
    print(
        f"  blocks {len(lengths)}   over {LONG} {sum(1 for length in lengths if length > LONG)}   "
        f"longest {ordered[-1]}   median {ordered[len(ordered) // 2]}   over {len(paths)} files"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))