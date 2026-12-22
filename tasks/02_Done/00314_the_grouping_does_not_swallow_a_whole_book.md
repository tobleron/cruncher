# The Grouping Does Not Swallow a Whole Book

**Priority:** 00314
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — 2026-12-19,
  mid-way. The outline-usability test is in and re-measured on the book (**2 entries → 1 001**);
  **remaining:** step 4's whole-library count re-measure.
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** structure
**Created:** 2026-12-16
**Owner:** Agent

## Goal

The fallback leg groups a book into its own structure — measured on *Encyclopedia Britannica, Volume 7*
(1 008 pages) it produced **two chunks**: `00000_Front matter` over pages **1-612** (5 116 648 bytes) and
`00001_References` over **613-1008** (3 465 161 bytes). A thousand-page book came out as two parts, and the
front matter is 61 % of it.

## Context

Found while measuring figure anchors (task `00288_figures_stay_where_the_original_put_them.md`), 2026-12-16:
the scratch run `crunch --chunk "input/Encyclopedia Britannica, Volume 7.pdf"` wrote no `figures/` directory
and two chunks. The text layer is present — the chunks carry the book's prose — so this is the grouping, not
the read:

- `structure_for`'s front-matter merge (`front_matter::ending`, `crates/chunk/src/lib.rs:57-69`) took the
  ending as **page 612** of a 1 008-page book, so "front matter" became 612 pages kept whole;
- `structure::page_groups` then merged the remaining **396 pages into one entry** against the 2 000-character
  budget (`DATA_CRUNCHER_PDF_FALLBACK_CHARS`).

Both legs are the ones a book **without an embedded outline** takes, and Britannica's outline leg is why it
matters: the reference books in the library are exactly the books this leg serves.

## Steps

1. **Measure `front_matter::ending` on the Britannica volumes** — what the book's own numbering says, and why
   it returned 612 on a book whose front matter is a handful of pages.
2. **Measure `page_groups` over the same book** — why 396 pages merged into one entry against the budget: the
   merge-while-short rule, the boundary signal, or the text the leg reads.
3. **Fix the leg** so a book comes out as its own structure, and the front matter stays front matter.
4. **Re-measure over the library** — every book the fallback leg serves, chunk counts before and after.

## Verification

- *Encyclopedia Britannica, Volume 7* produces more than two chunks, and the front-matter chunk is the book's
  own front matter, not 61 % of the book.
- The figure leg's answer is recorded beside it: the catalogue **is** read — *Encyclopedia Britannica,
  Volume 7* carries **2 016 plate(s), 0 traveling** (2026-12-16 re-run), so the empty `figures/` directory is
  the classes, not a failed catalogue: every plate on the book is a page scan or a rule, and none travels.
- `cargo test --workspace` and clippy at both roots.

## Notes

- Related: `00288_figures_stay_where_the_original_put_them.md` (the measurement that found it), `00278`
  (the context-boundary re-cut this leg belongs to), `00249` (the fallback leg's parity).

## Progress, 2026-12-17 (opencode, worktree `../Cruncher-opencode-batches`)

**Steps 1–2 measured on the current code: the defect still reproduces, and the cause is narrowed.**
`crunch --chunk` over *Encyclopedia Britannica, Volume 7* (Pdfium bound, layout off, no OCR, no
summaries) still wrote **2 chunks** into `Encyclopedia_Britannica,_Volume_7_d92c0610293cb251`:
`00000_Front matter.md` over pages **1-612** (5 066 026 B) and `00001_References.md` over
613-1008. So the later 20-page bound on `front_matter::ending` does not save this book, and the
reason is the book's own numbering: its first arabic folio is `'9'` printed on physical page
**612** (`end_printed_page: '9'` in the entry's map), so the run before it is 611 pages long and
`ending` answers `None` past the bound.

`None` then falls to `structure_for`'s last arm, `structure::page_groups(&pages, target)` over all
1 008 pages, and that is where the 612-page group has to come from — the entry named `Front
matter` over 612 pages is not `front_entries`' (it runs only on the `Some(last)` arm). The next
diagnostic is to print `ending` and the `page_groups` output for this book directly (a throwaway
example) and read why 612 mostly-blank pages land in one entry. No fix is committed until that
answer exists; the task's step 4 library re-measure follows it.

**The diagnostic answered it, and the cause was not `page_groups`.** Through Pdfium the book
carries an embedded outline of **2 entries** (`Front matter` → p1, `References.—` → p613), which
PyMuPDF's TOC measurement had reported as none, so `structure_for` took the outline leg and trusted
it. `ending` is `None` (the first arabic folio, `'9'`, is printed on p612), so the fallback never ran.

**The fix (`outline_is_usable`, `crates/chunk/src/structure.rs`):** an outline that opens at page 1,
runs past the measured `MAX_FRONT_MATTER_PAGES` bound, and carries fewer than four entries for the
whole book is not a structure, and `structure_for` takes the fallback leg instead. Re-measured on
the book through the same diagnostic: **2 entries → 1 001** (target 2 000), the front opening as
small text groups instead of one 612-page "Front matter". `cargo test -p chunk` **262 passed**,
clippy clean. Step 4's whole-library count re-measure remains, and `ending` staying `None` on this
book is recorded: its front is not short by the book's own numbering, so no front-matter group is
made and the page groups carry it.
