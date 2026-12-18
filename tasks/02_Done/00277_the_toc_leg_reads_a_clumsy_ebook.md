# The TOC Leg Reads a Clumsy Ebook

**Priority:** 00277
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

The document's own table of contents is extracted **accurately from any kind of clumsy PDF ebook** — a missing
outline, an outline whose page numbers are wrong, one nested three deep — and the leg says which of the three it
found rather than reading whichever is there.

## Context

The reader, 2026-12-15: *"In regards to TOC extraction we need to find a way for accurately extracting that from any
kind of clumsy PDF ebook."*

`Objectives.md` → *Chunking Strategy* item 1 puts the TOC first: *"Parse the PDF's TOC (outline) to identify
chapters/sections and their page ranges."* Today `crates/extract/src/engine/outline.rs` reads the outline that is
there, and `crates/chunk/src/structure.rs` turns it into page ranges. What is missing is the judgement: a scan book
carries few or no outline entries, an ebook's outline may point at the wrong page, and both failures look alike from
the outside.

`00276` measures whether the ranges are right; this task is about **getting an outline to be right in the first
place**, which is the earlier failure.

## Steps

1. **Name the failures** over the stress library: no outline, an outline with destinations that do not resolve, page
   numbers off by a constant, a bookmark tree walked past its depth (`engine/mod.rs` bounds the nesting because
   Pdfium does not).
2. **Decide which signal wins per book** — the outline, the heading pass, or the fallback — and record the decision
   in `map.yaml`, so the reader can see which leg produced the structure.
3. **Recover what the outline got wrong** where it is recoverable: a destination that resolves to a page near the
   heading's own page is a corrected page number, not a discarded entry.
4. **Measure it over at least four books** with different structures and record the table in this file.

## Verification

- Every book in `input/` reports which leg produced its structure, and a book whose outline is wrong is corrected
  rather than dropped.
- The table names the failure per book, and none is smoothed.

## Verified, 2026-12-15

**Every readable book in `input/` reports which leg produced its structure — 10 of 11**, each re-chunked into
its own fresh directory with the release build after the change, exit 0 on every one:

| Leg | Books |
|---|---|
| `physical_page_groups` | *التفسير الميسر*, *Rumi*, *Science of Everyday Things*, *Spinoza*, *Sacred Geometry* |
| `embedded_outline_as_written` | *Quran Al-Muyasar* — **was silent** |
| `embedded_outline_supplemented_with_text_and_layout` | *The Modern Theologians*, *Netter Atlas* |
| `typography_fallback` | *The Complete Works of Osho* |
| `detected_text_starts` | *The Deep Self* — **was silent** |

The eleventh, `input/Fk It ( … ) .pdf`, writes no `map.yaml` at all: Pdfium answers `FormatError` on a truncated
file and `crunch --chunk` exits 1 naming the stage. That is the unreadable book step 1 named, not a leg the record
fails to name.

**The correction is confirmed on the book it was reasoned about.** *The Deep Self*'s entries are `Front matter`
(pp. 1-135), then `Appendix II on contained mind).` (136-149), `APPENDIX II The Contained Mind` (150-156),
`APPENDIX III …` (157), `APPENDIX IV …` (158-159), `APPENDIX V …` (160), `APPENDIX VI …` (161-169) — the
numbered appendix markers `text::detect` reads off the page text and the front matter the first one implies, with
`Validation::accepted` empty. So the book never had an embedded outline to be clean, and the branch that used to
be silent is the one it takes.

## Notes

- **The structure leg is the other half** (`00279`, `00290`): a document-understanding model reads the headings the
  outline does not name. This task is the outline's own quality; the other is what happens when there is none.
- Related: `00276` (the ranges are the document's own), `00278` (the fallback leg), `00246` (the structure pass).

## Completed, 2026-12-15

### Step 1 — the four named failures, measured over the library

| The failure the task names | What the library carries |
|---|---|
| **a missing outline** | **3 of 7 books** — *Rumi* (33 p), *Spinoza* (70 p), *Sacred Geometry* (18 p). All three fall to `physical_page_groups`, confidence *"low; pages were grouped for retrieval because no reliable chapter boundaries were found"*. |
| **an outline whose page numbers are wrong** | **none measured.** The contract's outline pages are 0-based and `from_outline` adds one; on all four outline books the first destination lands on physical page 1 and the last sits inside the page count — *Quran* 604 of 609, *Netter* 3 290 of 3 338, *Theologians* 816 of 844, *The Deep Self* 160 of 169. No constant offset and none out of range. |
| **destinations that do not resolve** | **4 of 68** on *The Modern Theologians* (p.170 *8. Jurgen Moltmann*, p.186 *Section B: Britain*, p.217 *Section C: USA*, p.252 *Section D: …*), all *"title terms absent from the destination and adjacent pages; dense text page"*. |
| **a bookmark tree walked past its depth** | **none.** `MAX_DEPTH` is **32** (`crates/extract/src/engine/mod.rs`) and the deepest tree in the library is **3 levels** — *Theologians* 3, *Quran* and *Netter* 2. The bound is never approached, and a bookmark past it is still emitted clamped at 32 rather than dropped. |

**Three failures the task does not name, and the library carries those instead.**

1. **Titles truncated and duplicated.** *The Deep Self*'s seven bookmarks are `Front matter`, `Appendix II on
   contained mind).`, `APPENDIX II The Contained Mind`, `APPENDIX III C.N.S. Energy Sources for`,
   `APPENDIX IV Hyperstability and`, `APPENDIX V Forcible Indoctrination`, `APPENDIX VI A Useful Metabelief about` —
   five cut mid-phrase, and **two are the same appendix** (p.136 and p.150). Nothing in the outline leg repairs a
   title, and nothing records that one is.
2. **A late first bookmark.** *The Deep Self*'s first accepted destination is p.136, so pages **1–135** become one
   *Front matter* range. *Netter*'s `Index` at p.832 runs **368 pages** to the next bookmark, and the outline holds
   **three** bookmarks named `Index` (832, 2779, 3291). The arithmetic is right over a bad outline and the result is
   still a 368-page chunk.
3. **One input book is not readable at all.** `input/Fk It ( … ) .pdf` is truncated: `qpdf --check` reports *"file
   is damaged"*, *"can't find startxref"*, *"EOF after endobj"*, *"unable to find trailer dictionary while recovering
   damaged file"*, and `pdftotext` yields nothing. Pdfium answers `PdfiumLibraryInternalError(FormatError)` and
   `crunch --chunk` exits 1 naming the stage, so the stress library is **10 readable books of 11**, not 11.

### Step 2 — the leg now says which one it is

`crates/extract/src/engine/map/mod.rs` → `structure_blocks` had **four** branches and the fourth wrote **nothing**:
an embedded outline whose destination check rejected nothing, verified nothing and supplemented nothing. `00276`
measured that this is the case that was silent — *The Deep Self* and *Quran Al-Muyasar* carried no
`structure_detection` block at all, so the two best-behaved books were the two that said least.

The branch now writes:

```yaml
structure_detection:
  method: embedded_outline_as_written
  confidence: the document's own outline; every destination resolved against the pages it names
```

and `legacy/scripts/processing/crunch.py` carries the same `elif`, so the two sides still write the same block. The
branch is guarded on `has_embedded_outline` alone, so it cannot swallow the case with no outline and no candidates.

**A second hole showed up once the first was closed, and it is the one the table's worst book takes.** *The Deep
Self* carries no `structure_detection` either — but not because its outline was clean. Its seven starts are **not
embedded bookmarks at all**: `text::detect` finds the numbered appendix markers on the page text, and `combine`
inserts the *Front matter* at page 0 because the first detected start sits at p.136. `Validation::accepted` is
therefore empty, `has_embedded_outline` is false, and the typography leg proposes nothing (a scan has no font
metrics), so **no branch fires**. The book's structure came off the page text and nothing recorded it.

The chain now has a fifth branch for exactly that case:

```yaml
structure_detection:
  method: detected_text_starts
  confidence: no embedded outline; the starts were read off the page text
```

Guarded on `!request.page_groups` as well, because the fallback case writes its own method in the `if` at the top of
`structure_blocks` and an unguarded `else` would overwrite it — which is what the first attempt did, and
`the_page_groups_case_names_its_target` caught it. `starts_read_off_the_page_text_name_themselves_too` is the new
test; the reference carries the matching `elif`.

### Step 3 — the recovery does not fire, and that is measured

The rule is *"a destination that resolves to a page near the heading's own page is a corrected page number, not a
discarded entry."* `validate()` looks at a three-page window (`skip(page.saturating_sub(1)).take(3)`), and the
recovery would mean widening it. Tried against the four rejections on *The Modern Theologians*, the terms the check
looks for are the ones that defeat it: **Moltmann**, **Britain**, **USA** occur throughout the book as contributor
names and section labels — *Moltmann* in four chunks, *Britain* in four, *USA* in four, *United States* in four —
so a wider search finds **a** page, not **the** page. A correction would be wrong rather than missing, so the
rejection stands and the action the map already records — *"boundary omitted; its source text remains in
neighboring chunks"* — is the right one. The recovery is left unimplemented rather than implemented badly.

### Step 4 — the table

From `00276`, over seven books; the *Leg recorded* column is the one step 2 changes.

| Book | Pages | Entries | Gaps | Overlaps | Spill | Largest range | Pages with several headings | Rejected boundaries | Supplemental starts | Warnings | Leg recorded |
|---|---|---|---|---|---|---|---|---|---|---|---|
| *A Selection of Poetry by Rumi* | 33 | 19 | none | none | none | 4 | 0 | 0 | 0 | 1 | `physical_page_groups` |
| *The Modern Theologians* | 844 | 66 | none | none | none | 32 | 2 | 4 | 6 | 6 | `embedded_outline_supplemented_with_text_and_layout` |
| *Spinoza, Practical Philosophy* | 70 | 70 | none | none | none | 1 | 0 | 0 | 0 | 2 | `physical_page_groups` |
| *Sacred Geometry* | 18 | 14 | none | none | none | 4 | 0 | 0 | 0 | 2 | `physical_page_groups` |
| *The Deep Self* | 169 | 7 | none | none | none | **135** | 0 | 0 | 0 | 1 | `detected_text_starts` — **was silent** |
| *Quran Al-Muyasar* | 609 | 99 | none | none | none | 48 | 13 | 0 | 0 | 15 | `embedded_outline_as_written` — **was silent** |
| *Netter Atlas of Human Anatomy* | 3 338 | 184 | none | none | none | **368** | 13 | 0 | 22 | 17 | `embedded_outline_supplemented_with_text_and_layout` |

**The verification runs wider than seven books.** `00276` measured seven; the whole of `input/` was
re-chunked into fresh directories after step 2, and `scripts/quality/diff_ranges.py` reports all of them.
Every range is still exact — no gap, no overlap and no spill anywhere — and **all four methods are now
exercised on a real book**, which the seven-book set never showed:

| Book | Pages | Entries | Gaps | Overlaps | Spill | Largest range | Several headings | Rejected | Supplemental | Warnings | Leg recorded |
|---|---|---|---|---|---|---|---|---|---|---|---|
| *التفسير الميسر* (the Quran in Arabic) | 644 | 600 | none | none | none | 22 | 0 | 0 | 0 | 2 | `physical_page_groups` |
| *A Selection of Poetry by Rumi* | 33 | 19 | none | none | none | 4 | 0 | 0 | 0 | 1 | `physical_page_groups` |
| *Science of Everyday Things* | 365 | 361 | none | none | none | 2 | 0 | 0 | 0 | 1 | `physical_page_groups` |
| *Spinoza, Practical Philosophy* | 70 | 70 | none | none | none | 1 | 0 | 0 | 0 | 2 | `physical_page_groups` |
| *Sacred Geometry* | 18 | 15 | none | none | none | 3 | 0 | 0 | 0 | 2 | `physical_page_groups` |
| *Quran Al-Muyasar* | 609 | 99 | none | none | none | 48 | 13 | 0 | 0 | 15 | `embedded_outline_as_written` |
| *The Modern Theologians* | 844 | 66 | none | none | none | 32 | 2 | 4 | 6 | 6 | `embedded_outline_supplemented_with_text_and_layout` |
| *Netter Atlas of Human Anatomy* | 3 338 | 184 | none | none | none | 368 | 13 | 0 | 22 | 17 | `embedded_outline_supplemented_with_text_and_layout` |
| *The Complete Works of Osho* | **39 883** | 25 | none | none | none | **18 640** | 0 | 0 | 0 | 1 | `typography_fallback` |
| *The Deep Self* | 169 | 7 | none | none | none | **135** | 0 | 0 | 0 | 1 | `detected_text_starts` — **was silent** |
| *Fk It ( … )* | — | not written | — | — | — | — | — | — | — | — | unreadable, `FormatError` |

*Sacred Geometry* is the one book whose **entries** moved between the two runs: 14 entries with a largest
range of 4 pages in `00276`, 15 with a largest range of 3 here. That is `00278`'s blank-page rule closing a
four-page group before a near-blank page, and it is recorded there rather than smoothed.

**The largest book in the library is the worst case for the outline leg, and `00276` never reached it.**
*The Complete Works of Osho* is 39 883 pages off a 199 MB file with no embedded outline, so it takes
`typography_fallback` — and the typography leg finds only **five** boundaries in it. The ranges are
`1-14 402`, `14 403-14 460`, `14 461-14 463`, `14 464-33 103`, `33 104-38 420`, … so one chunk covers
**18 640 pages**. The arithmetic is exact and the result is not a chapter. That is the case the structure
leg (`00279`, `00290`) exists for, and it is larger than anything measured before it.

### Tests

`cargo test --workspace` — **403 passed, 0 failed**; `cargo clippy --locked --workspace --all-targets -- -D warnings`
clean. Two new tests: `a_clean_outline_names_the_leg_that_produced_the_structure` and
`starts_read_off_the_page_text_name_themselves_too`. `the_typography_case_needs_no_embedded_outline` now asserts
that the same candidates with an outline present name the outline leg, where it used to assert silence.

### Two verification gaps, and neither is this change's doing

- **The parity job that would check the two sides agree never runs.** `crates/cli/tests/ingest_parity.rs` asserts
  `unequal == ["processed_at"]` over every `map.yaml` block — the check that a new branch has to be added on both
  sides — and it **skips on this tree**: `input/David Icke - …And The Truth Shall Set You Free.pdf` is not in
  `input/`. So the Rust branch and the Python branch agree because one is a port of the other, not because a run
  proved it.
- **`chunk_parity` was already red before this change.** It walks `input/` in name order and the second document is
  `input/Fk It … .pdf`, on which the ported run exits 1 (`FormatError`). Confirmed by running the job with the change
  stashed: the same failure at the same line. The job is `#[ignore]`d, so CI has never run it.

## Notes

- **The four blocks are not one shape.** `physical_page_groups` carries `target_characters`, the supplemented case
  carries `supplemental_candidates`, `typography_fallback` carries `candidates`, and the new branch carries nothing
  but a method and a confidence. Recording which leg won is now true for every book; the *record* is still four
  different shapes, which is what an architecture pass would name.
- **A bookmark past the depth bound is clamped, not lost** (`depth.min(MAX_DEPTH)`), so a deep tree degrades into a
  flat one rather than losing its leaves. Measured here as unreachable: the deepest tree is 3.
- Related: `00276` (the ranges are the document's own), `00278` (the fallback leg), `00246` (the structure pass),
  `00279` (the structure leg reads what the outline does not name).