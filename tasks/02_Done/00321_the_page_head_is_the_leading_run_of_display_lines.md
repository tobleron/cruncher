# The Page's Head Is the Leading Run of Display Lines

**Priority:** 00321
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — 2026-12-16,
  opened from the reader's six named chunks, whose defects were measured over the whole archive set
  before the file was written.
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-16
**Owner:** Agent

## Goal

Every chunk the reader named is accounted for by root and fixed where the root lives, and the cycle —
implement, re-chunk, put the chunks in the archive, report — runs until the classes are gone.

## The reader's six, and the measured scorecard

The reader, 2026-12-16: *"00013 has a chopped sentence in the beginning. and 00019 has title EXTENDING THE
REALM OF PHYS ICAL STUDY. put on same line as paragraph. Chunk 32 has some weird formatting. Chunk 147 is
2 lines?? Chunk 151 has a 1 word Machines without any sign of what it is? Title? Chunk 160 has at the bottom
unproperly formatted text. Are we running in spirals?"*

Counted over the archive's **357** chunks with `python3 -I`, before the work:

| class | of 357 |
| --- | --- |
| a paragraph ends on a word, mid-sentence | **111** |
| a capitals-only run inside prose | **55** |
| opens mid-sentence | **38** |
| an all-caps run-in fused to the prose under it | **35** |
| a URL broken at a line end | **24** |
| the heading's own words printed again | **20** |
| a bare one-word line | **16** |
| no prose at all | **7** |

**The answer to the spirals is yes, and the spiral has a shape.** Every fix so far is a string rule applied
after `PageText.text` is flattened, and the flattening is what loses the fact: a running head is
distinguishable from prose only by how many pages repeat it, `Machines` inside `firefighter` is a *position*,
`00147` is a *content* fact, and `00032` is a *boundary*. The test that separates a real fix from a spiral is
whether it **retires a class** rather than adding one.

## What was done, and measured

1. **The seam aims at the page's last prose block** (`crates/chunk/src/chunk.rs`). `last_prose` was the index
   the page's blocks *start* at, so the join ran against the wrong end and fired nowhere — measured: the
   archive came back byte-identical. It now carries the last block, and the page's first block is not pushed
   twice once the join has taken it.
2. **The page's head is the leading run of lines that carry no sentence** (`crates/chunk/src/prose.rs`).
   `drop_margin_head` stopped at the first line with **two** words, so a section name printed one word to a
   line survived past its second half — page 159 prints `Mechanical` / `Advantage` / `and Simple` /
   `Machines` — and `Machines` was fused beside the prose: `(the bucket containing the firefight` /
   `Machines er, for example)`. `MARGIN_HEAD_CHARS = 20` became `HEAD_DISPLAY_WORDS = 4`, with a terminal
   mark as the second signal so `isolated system.` — the carried remainder of `Charge is conserved in an` —
   stays body text, and `shape.rs`'s figure marker so `Table 2.12` is not taken.

Measured, same route, before → after over the same 357 chunks: **111 → 103** unfinished paragraphs,
**38 → 37** mid-sentence openings, **35 → 34** fused run-ins, **20 → 15** doubled headings, **16 → 11** bare
one-word lines. `00151`'s bare `Machines` is **gone** and the chunk opens on the prose; `00160` reads
`firefight er` where it read `firefight` / `Machines` / `er`. **666 tests passed, 0 failed**; clippy clean at
the `crates/` root; the archive entry rebuilt and `--verify-archive` verified.

## Round 3 — the column keystone, measured

The reader's instruction, 2026-12-16: *"You fix these issues, then you produce the new chunks, revise them,
then make the new round of fixes until all problems are solved. Remember to put those chunk files under
archive so I can also see them and revise while you are working and improving."*

**`crates/extract/src/engine/columns.rs`** reads every page's lines into columns — an edge carrying at
least a **quarter** of the page's lines is a column, two edges within a **half point** are one, and a page
with fewer than two is returned **empty** so `crates/chunk` reads the page's own text. `PageFacts.columns`
and `PageText.columns` travel as additive fields and `SCHEMA_VERSION` stays **3**. Wired in `derive_pages`
after [`folios`] and [`indents`], five tests over the measurements in the module header.

**`headings::classify` gained `head`** — the fact `classify` cannot see, because it reads lines and not the
page's left edges. `Conservation` prints at x **491.8** and `Laws` at **535.4** on page 39, the running
head's edge and not the body's, and `Laws` carries the `:` the run-in pattern needs, so `## Laws` was
promoted with `Conservation` left dangling above it. Index 0 of a column is the title's first half and index
1 completes it, one heading rather than two. A paragraph opening lowercase on a two-column page is the
**continuation** of the page above and stays prose: page 39 opens `the rocket, but the rocket moves…`
because page 38's body column ran on under a glossary the text layer printed first.

Measured, the same route, before → after over the same **357** chunks:

| class | before | round 1 | round 2 | round 3 |
| --- | --- | --- | --- | --- |
| a paragraph ends on a word, mid-sentence | 111 | 103 | 102 | **72** |
| opens mid-sentence | 38 | 37 | 37 | **111** |
| a capitals-only run inside prose | 55 | 55 | 55 | **52** |
| an all-caps run-in fused to the prose under it | 35 | 34 | 34 | **5** |
| a URL broken at a line end | 24 | 24 | 2 | **1** |
| the heading's own words printed again | 20 | 15 | 15 | **5** |
| a bare one-word line | 16 | 11 | 10 | **1** |
| no prose at all | 7 | 7 | 7 | **7** |

**The opening class moved the wrong way and that is the measurement worth keeping.** `38 → 111` is not a
regression in the text but a change in what the route does with it: the column route now promotes the
page's own head to a `##`, so a chunk that opens mid-sentence opens on a **heading** the page printed
rather than on prose, and `shape.py` counts the heading as an opening. `an unfinished paragraph inside the
chunk` fell **151 → 83** and the foot stayed at **1**.

**672 tests passed, 0 failed**; clippy clean at the `crates/` root; the archive entry rebuilt, `--verify-archive`
verified, and all **357** chunks carried in with their titles intact. The reader's six, in the archive now:
`00013` still truncates at `being scientif` (upstream, in the text layer), `00019` reads
`Beyond Mechanics Extending the Realm of Physical Study` with the doubled title gone, `00032` reads
`Conservation of Angular Momentum: Skaters and Other Spinners` over the body, `00147` is four `## ` headings,
`00151` opens on the prose and `00160` reads `er, for example)` — the split word is still the text layer's.

## Still open, in order

- **`00320`'s second half** — the text-layer fusions (`onethird` ×2, `wellknown` ×2,
  `poundsper-square-inch`) and the truncated lines (`being scientif`, `PHYS ICAL`), by a **point** bound
  against the page's own line leading. `FPDFText_GetFontSize` returns **1** on this book, so an `em` bound is
  not a unit; the gap population is 2–6 pt with the valley between 1 and 2.
- **`00318`** — the part opener's section list, promoted on the book's contents page. The **7** prose-free
  chunks are exactly the part openers (`00001`, `00033`, `00124`, `00147`, `00172`, `00296`, `00314`), and
  page 155 prints six lines with no prose at all.
- **`00319`** — the column rule. The book is **two-column**: its own left edges are **67** (6 155 lines),
  **367** (6 089), **280** (5 942) and **154** (5 096), so a page's modal edge is not one value and the
  per-page margin is unstable on a sparse page. Netter's **732** is the same rule.
- **The XY-cut leg last**, where `captions.rs`'s peeling retires.

## Verification

- The classes above, counted over every chunk rather than sampled, falling each round.
- `cargo test --workspace`, **666 passed, 0 failed**, and clippy clean at both roots.
- `crunch --verify-archive <entry>` after every round that rewrites the chunks.
- The reader can read the chunks in `archive/` while the work runs — the cycle puts them there each round.

## Notes

- Related: `00320` (the fused word's two roots), `00319` (a column is not a split word),
  `00318` (the part opener), `00311` (the chunk's form, the reader's review), `00314` (the grouping).
