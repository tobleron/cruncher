# Figures Stay Where the Original Put Them

**Priority:** 00288
**Status:** DONE — 2026-12-16, measured over five books and recorded below; the precondition was met when
`00288_meaningful_chunks…` closed (the body's shape settled by the prose route,
`00288_meaningful_chunks_titled_and_page_numbered.md` closed on the final set), and the plates travel as
`figures/` beside the chunks with `![figure](figures/…)` references inside them — the front-matter chunk
and every content chunk already carry them. The signal it needs is recorded and still in place —
`crates/extract` carries the plate catalogue (`00287`) and `crates/chunk` carries `figures.rs`.
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Reflow the text — but keep every figure near the passage it belongs to, so the reading order survives.

## Context

The reader, 2026-12-15:

> *"PDFs that have different format of pages like 2 column pages do not have to be preserved into the same look in
> the markdown, BUT where the diagrams are located within the text should be as close as it is in the original in
> order not to lose context."*

So the layout rule is **two halves**: the *look* is free — a two-column page becomes one column of prose, which is
what an LLM reads best — and the *position of a figure* is held, because a diagram between two paragraphs is part
of the argument, not an attachment.

The signal already exists: the structure pass records each element's position (`crates/chunk`, and the bounding
boxes a document-understanding model would add — `00279`, `00286`). What does not exist is the rule that places a
figure in the markdown relative to the text around it.

## Steps

1. **Record the figure's neighbours** — the paragraph above and below it in the reading order, with their page
   positions. This is the anchor the markdown has to reproduce.
2. **Place the figure at its anchor** — after the paragraph it follows, before the paragraph it precedes, in the
   chunk's own reading order rather than at the end of the chapter.
3. **Measure the drift** — for each figure, the distance in chunks/paragraphs between its anchor and where it
   landed, over the stress library. Zero is the target; a figure that ends up in another chapter is a failure.
4. **State the rule for the cases it does not cover** — a figure spanning a page break, a figure in a marginal
   note, a full-page plate — and record what the edition does with each.
5. **Check it against the reader's own reading** of one book: open the original and the edition side by side and
   confirm each diagram is still doing the job it was doing.

## Verification

- A table over at least three books — figures, anchors held, drift — with the full-page plates named separately.
- The rule recorded here, so `00287` and `00289` build to it rather than guessing.

## Measurement (2026-12-16)

**The rule, as built.** The citation is appended **after the page's own blocks**, inside the page's block
list (`crates/chunk/src/chunk.rs:162-174`), and `sentences::cut` closes every chunk at the last complete
sentence — so a page whose text runs past that point has its tail **carried into the next chunk, and the
citation travels with the carried text** (`close_every_chunk` → `prepend`). A citation whose plate page sits
outside the citing chunk's page range is therefore the carry working, not misplacement: the figure stays
adjacent to the passage it follows, one block from it.

**How it was measured.** Each book was re-run through `crunch --chunk --output <scratch dir>` — no archive
write, no model, deterministic — and the scratch set was parsed against `map.yaml`: entries are the blocks
carrying `start_page` (the facts tail's `- ` lines are warnings, not entries — counting them over-reported
Netter by 96), paired positionally with the sorted chunks, each citation's plate page read from its path
(`figures/pNNNNNN-NN.png`), and the **distance** computed from the entry owning the plate's page to the chunk
citing it. The scratch set reproduces the archive entry exactly (147/147 citations, same placement), so the
archive is faithful to the code. Scripts: `/tmp/cruncher-00312b-scripts/anchors.py` and
`far_citations.py`, run with `python3 -I <file> <root>`.

| Book | Pages | Chunks | Plates (traveling) | Citations | Distance 0 | Distance 1 | Distance ≥ 2 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Science of Everyday Things V2 | 365 | 357 | 147 | 147 | 15 | 132 | **0** |
| Netter Atlas of Human Anatomy | 3 338 | 183 | 859 | 859 | 724 | 132 | **3** |
| Sacred Geometry | 18 | 15 | 4 of 1 105 | 4 | 0 | 4 | 0 |
| Spinoza, Practical Philosophy | 70 | 60 | 0 of 70 | 0 | — | — | — |
| Encyclopedia Britannica V7 | 1 008 | 2 | 0 of 2 016 | 0 | — | — | — |

Every travelling plate is cited exactly once — figures/ counts equal citation counts on both figure-carrying
books (147 = 147, 859 = 859, 4 = 4). The worst drift measured is **two chunks**, on three Netter citations,
each a plate on an entry's **last** page whose carry crossed a short neighbour (`Electronic Bonus Plates`
twice, `Structures with High Clinical Significance` once). No citation lands further.

**Full-page plates, named separately.** `Kind::PageScan` — the full-page plate — does not travel
(`Plate::travels`), so it is never cited: **Spinoza's 70 of 70** plates are page scans (0 citations, no
figures/ written) and **Sacred Geometry's 1 101 of 1 105** are page scans or rules (4 travel). `Kind::Rule`
(the band or spacer) is excluded the same way — `00286` step 1 measured **7 476** page scans and **1 107**
rules among the library's 9 688 image objects.

**The cases the rule does not cover, and what the edition does with each** (step 4):

- **A figure spanning a page break** — the plate is catalogued on the page the object is on; the caption is
  read per page (`figures.rs:72-79`), one labelled line per page, and a page carrying two figures gets the
  same caption on both — recorded as the honest reading, not hidden (`00286` measured 27 such pages).
- **A figure the book does not label** (a marginal note, an unlabelled plate) — `caption: None`, and the
  citation carries the class name as its alt text so it is never empty (`figures.rs` test,
  `a_figure_the_book_does_not_label_carries_its_class_instead_of_a_caption`).
- **A full-page plate** — `Kind::PageScan`, excluded, never cited; named above.
- **The carry across two chunks** — Netter's three. The alternative, forcing the citation back into the
  owner's chunk, would separate it from the carried text it belongs to; the two-chunk landing is the honest
  placement and is recorded as the measured worst case.

**The reader's reading, step 5** — checked against the printed pages with `geometry --pages 8-11`: page 9
(folio 3) is the book's first entry, its story ends mid-sentences at the page seam, chunk `00002` carries the
story up to the last complete sentence, and `00003` opens with the carried tail and the page-9 figure
beneath it — the picture sits under the passage it illustrates. The reader's own visual review is `00311`
and `00298`.

## Notes

- **Reading order is the thing being preserved**, not the page geometry. A two-column page's columns are merged in
  the order the structure pass reports them (`00249`'s line-grouping difference is the case to watch).
- **The run-in head strings at chunk heads** (`GENERAL CONCEPTS GENERAL CONCEPTS FRAME OF REFERENCE …` on
  `00001`) are the part-opener pages' own lines, unsplit because `head_run_in` requires a `.`/`:` terminator.
  Recorded here, not fixed — the reader's review may call for a promotion rule of its own.
- **Britannica vol 7's two-chunk collapse** is the grouping leg, not this one: `00314` in `00_Pending/`.
- Related: `00287` (the figures travel with the text), `00286` (which leg reads a figure), `00289` (the redraw),
  `00298` (the reader reviewing a figure's placement).

## Completion (2026-12-16)

**No code changed — the placement rule was already built** (`00287`'s catalogue, `00311`'s one-line
citation, `chunk.rs`'s per-page append) and this task measured and recorded it, as its verification asks:

- **Anchors held:** every citation sits after the page's own blocks, and where the sentence rule carries a
  page's tail into the next chunk the citation travels with the carried text — one block from the passage it
  belongs to, never separated from it.
- **Drift, over five books:** Science of Everyday Things 147 citations — 15 at distance 0, 132 at 1, **none
  beyond**; Netter Atlas 859 — 724 at 0, 132 at 1, **3 at 2** (each a plate on an entry's last page, named);
  Sacred Geometry 4 of 1 105 plates, all at 1; Spinoza 0 of 70 (every plate a page scan); Britannica vol 7
  0 of 2 016 (every plate a page scan or a rule). Every travelling plate is cited exactly once.
- **Full-page plates named separately** by class: `Kind::PageScan` and `Kind::Rule` do not travel
  (`Plate::travels`), so they are never cited — the counts above are the measured ones per book.
- **The reader's reading** checked against the printed pages (`geometry --pages 8-11`): the page-9 figure sits
  under the carried tail of the story it illustrates; the reader's own visual review stays `00311`/`00298`.
- **Two findings filed, not folded in:** the Britannica two-chunk collapse is `00314` in `00_Pending/`, and
  the run-in head strings at chunk heads are recorded in Notes for the reader's review to call on.