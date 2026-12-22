# The Part Opener Is Promoted on the Contents Page

**Priority:** 00318
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. PENDING — 2026-12-16,
  opened from `00315` step 3, whose key was measured and is not there.
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** structure
**Created:** 2026-12-16
**Owner:** Agent

## Goal

A part opener's list of the part's sections becomes **headings** in the aggregated edition, deterministically —
no model call, and no name the book does not print.

## Context

Measured 2026-12-16 on *Science of Everyday Things* (357 chunks, 365 pages):

- Page **8** is a part opener and prints **one section name per line** — `GENERAL CONCEPTS GENERAL CONCEPTS`,
  `FRAME OF REFERENCE`, `KINEMATICS AND DYNAMICS`, `DENSITY AND VOLUME`, `CONSERVATION LAWS` — with **0**
  fragments, which is why `prose::join_lines` fused them into one block.
- Four such pages are in the book (`00001`, `00033`, `00089`, `00124` carry the residue; `markers.py` counts
  **11** all-capital head strings across 357 chunks, of which these are the part openers and the rest are
  `SCIENCE OF EVERYDAY THINGS` running heads and glossary heads).
- `headings::classify` cannot take them: `head_run_in` requires a `.`/`:` terminator and a part opener prints
  none.
- **`runin::sections` cannot see them either** — measured, **16** of **829** all-capital lines with no
  terminator match one of the **694** de-spaced run-in titles, and the part openers' own names are not in the
  set, because those section names are never printed as a run-in title anywhere in the book.
- **The key that does exist is the book's own contents page** — p4, folio `iii`, prints `GENERAL CONCEPTS`,
  `Frame of Reference..... 3`, … — and `analysis.json` measures `outline: 0` and `page_headings: 0` on this
  book, so nothing reads p4 structurally today.

## Approach

1. Read the contents page's entries and their folios — the book's own outline, which `00288`'s plan already
   identifies as **the routing source** (`p4 lists `Introduction....v` and p5 prints `v``, three of five
   verifying exactly).
2. Match a part opener's capitals-only line, **de-spaced**, against that set. The de-spaced form is only the
   key: the output is the book's own plain-capitals text.
3. Promote a match to a heading and leave a non-match as prose, so a wrapped caption half
   (`KINEMATICS AND PARTICLE` / `DYNAMICS`) is not turned into a heading.

## Verification

- The four part openers' section names become headings on *Science of Everyday Things*, and **no** wrapped
  caption half does.
- `markers.py`'s head-string count falls by the part openers' share, counted over every chunk, not sampled.
- The `00312` figures hold: 357 chunks, 147 plates, forbidden strings **0**, `## D` **0**, front matter **1**.
- `cargo test --workspace` and clippy at both roots.

## Notes

- Related: `00315` (step 3, whose measurement opens this file), `00293` (the assembly, where the aggregated
  edition levels headings), `00288_meaningful_chunks…` (the contents page as the routing source).
