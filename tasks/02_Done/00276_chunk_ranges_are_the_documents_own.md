# A Chapter's Range Starts and Ends Where the Chapter Does

**Priority:** 00276
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A chapter's range starts where the chapter starts and ends where it ends — neither spilled into the next nor
cropped short — measured over the stress library, with every disagreement named.

## Context

The reader's item 4: *"Verify that the chunk ranges (chapter ranges) are accurate and not overflowing to other
chapters or cropped before finishing."* `crates/chunk` writes `map.yaml` per entry and archive validation
requires one chunk per map entry; what is not measured is whether the **ranges** are right.

## Steps

1. **Diff the two sets** per book: the outline's page ranges against the chunks' ranges.
2. **Name every disagreement** — a chapter starting a page early, a chapter running past its heading, a page
   belonging to no chapter.
3. **Decide per disagreement** whether the outline or the heading pass is wrong.
4. **Record the table** in this file.

## Verification

- A table over at least four books with different structures; every disagreement named, none smoothed.

## Notes

- The scan books carry few outline entries, so the fallback's ranges are the ones to check first — and the
  fallback never splits a page, which is the rule that produces the long ranges `00252` measured.

## Completed, 2026-12-15

**What was measured.** Seven books, each chunked into its own fresh directory (`/tmp/cruncher-00276/out/<slug>`),
the extractor running with `DATA_CRUNCHER_PDFIUM` bound and Tesseract answering the scans. The audit is
`scripts/quality/diff_ranges.py`, read-only, run with `python3 -I`, one directory per book passed as an
argument; `--detail` names every disagreement a map records, `--outline` diffs the outline's own pages
against the chunks' ranges.

| Book | Pages | Entries | Gaps | Overlaps | Spill | Largest range | Pages with several headings | Rejected boundaries | Supplemental starts | Warnings | Leg recorded |
|---|---|---|---|---|---|---|---|---|---|---|---|
| *A Selection of Poetry by Rumi* | 33 | 19 | none | none | none | 4 | 0 | 0 | 0 | 1 | yes |
| *The Modern Theologians* | 844 | 66 | none | none | none | 32 | 2 | 4 | 6 | 6 | yes |
| *Spinoza, Practical Philosophy* | 70 | 70 | none | none | none | 1 | 0 | 0 | 0 | 2 | yes |
| *Sacred Geometry* | 18 | 14 | none | none | none | 4 | 0 | 0 | 0 | 2 | yes |
| *The Deep Self* | 169 | 7 | none | none | none | **135** | 0 | 0 | 0 | 1 | **no** |
| *Quran Al-Muyasar* | 609 | 99 | none | none | none | 48 | 13 | 0 | 0 | 15 | **no** |
| *Netter Atlas of Human Anatomy* | 3 338 | 184 | none | none | none | **368** | 13 | 0 | 22 | 17 | yes |

**The ranges are exact.** No gaps, no overlaps and no spill on any of the seven books, and `actual_page_count`
agrees with `end − start + 1` in every one of the 459 entries. On the four books that carry an outline, **every
outline page has a chunk starting on it** — zero orphans — and the difference between the entry count and the
chunk count is exactly the page collisions: *Theologians* 68 entries on 66 pages → 66 chunks, *Quran* 116 on 99
→ 99, *Netter* 208 on 184 → 184.

**So the disagreement is in the boundaries, and the map names every one of them.** The five cases:

1. **An outline whose first bookmark is late makes a huge front matter.** *The Deep Self*'s first accepted
   bookmark is p.136, so `from_outline`'s front-matter entry — inserted at `1-1`, then extended to the next
   entry's start minus one — covers **pages 1–135**. It is a range of 135 blur pages under the name *Front
   matter*. *Netter* carries the same shape at 368 pages: a bookmark named `Index` at p.832 whose next
   bookmark is at p.1200, and the outline holds **three** bookmarks named `Index` (832, 2779, 3291). The
   arithmetic is right and the range is still unusable.
2. **Outline titles that are truncated and duplicated.** *The Deep Self*'s seven bookmarks are
   `Appendix II on contained mind).`, `APPENDIX III C.N.S. Energy Sources for`, `APPENDIX IV Hyperstability
   and`, `APPENDIX VI A Useful Metabelief about` — cut mid-phrase — and **two of them are the same appendix**
   (p.136 and p.150). This is a fourth failure `00277`'s step 1 does not name.
3. **Destinations that do not resolve.** *Theologians* rejects four outline boundaries (p.170 *8. Jurgen
   Moltmann*, p.186 *Section B: Britain*, p.217 *Section C: USA*, p.252 *Section D: …*), all with *"title terms
   absent from the destination and adjacent pages; dense text page"* and the action *"boundary omitted; its
   source text remains in neighboring chunks"* — the text is kept, the boundary is not invented.
4. **A heading pass that picks up a footnote.** *Theologians*'s six supplemental starts include p.305
   `chapter 13 above; also J. Fodor, "Postliberal` — a fragment of a footnote, not a heading. The rest are real
   (Bibliography p.38, Notes p.145, Introduction p.170, Conclusion p.553, Acknowledgments p.683). *Netter*
   carries 22 of them.
5. **Several headings on one page.** *Theologians* p.152 and p.310, *Quran* 13 pages, *Netter* 13. On *Theologians*
   p.152 the outline itself carries a level-2 section (*Section A: Germany*) and a level-3 chapter
   (*7. Wolfhart Pannenberg*) on the same page, and both are recorded in the entry's `outline_headings`. The
   outline is right; page-level extraction cannot separate them, and **no chunk is split at ingest**, so the
   second chapter lives inside the first's range and the citation resolves to the page.

**Decisions per disagreement (step 3).** In every case above the **outline is right and the pipeline is
faithful to it**: the ranges follow the outline's own destinations, and where the outline is wrong the map says
so rather than smoothing it — `outline_destination_checks` for the rejected boundaries, `supplemental_candidates`
for the invented starts, `outline_headings` plus a warning for the collisions. The one place the pipeline is
wrong is the **front matter**: a 135-page entry named *Front matter* is a correct computation over a bad input
and a bad result either way, and it is the case `00277` has to fix.

**Two findings that are not about ranges.**

- **`deepself` and `quran` carry no `structure_detection` block.** `crates/extract/src/engine/map/mod.rs` →
  `structure_blocks` has four branches: `physical_page_groups`, `embedded_outline_supplemented_with_text_and_layout`,
  `typography_fallback`, and **nothing at all**. The two books that fall in the fourth are exactly the ones
  whose outline leg ran cleanly with nothing to supplement — so the leg that produced their structure is
  recorded in five of seven books and missing in the two best cases. `00277`'s step 2 asks for this record.
- **`page_numbering` is empty and `start_printed_page` is null in all 459 entries.** The map supports printed
  labels (`printed_page_labels_embedded`, `printed_page_map`) and this library never populates them, so every
  citation lands on a **physical PDF page** and there is no printed numbering to check the ranges against. That
  is `00292`'s input.

**The fallback leg, checked rather than assumed.** *Spinoza* produced 70 chunks for 70 pages, and 66 of them are
over the 2 000-character target (median 4 779, min 538) — so the per-page result is the dense pages' own
consequence, not the leg defaulting to one chunk per page. *Rumi* produced 19 chunks for 33 pages at a median of
1 568 characters, where the pages **are** merged. The leg groups by the target and the target is doing work.

**Aggregation.** Done inline in the main session — no sub-agent. Three chunking runs were left in the background
(*The Deep Self* 169 OCR pages ≈ 25 min, *Quran* 609, *Netter* 3 338) and all three landed; `--phases` on *Netter*
was run separately so its page classes were measured without paying its OCR.

## Notes

- **The largest book is the largest failure.** *Netter* is 3 338 pages and prices at **17 h 23 m**, of which
  **17 h 20 m is `Summarise`** — a per-chapter phase over 208 chapters. `--estimate` prints it as
  `Summarise 208 chapter(s)` while `--phases` prints `Summarise 0 page(s)` for the same cost: the two commands
  agree on the figure and disagree on the unit, which is the residue `00301` left. `crates/cli/src/commands/estimate.rs`
  carries the comment *"showing it as `0 page(s)` would read as free rather than as per-chapter"*; `phases.rs`
  still prints `page(s)` for every row.
- **Pages by class on *Netter*:** `CleanText × 3257, ThinText × 4, ImageOnly × 58, FigureHeavy × 19` — the
  figure-heavy case is 0.6 % of the book, so a figure leg on it is a small number of pages, not the majority.
- Related: `00277` (the TOC leg, which owns the front-matter case), `00278` (the fallback leg), `00246` (the
  structure pass), `00292` (open the original at the cited page — and no printed page exists to open).