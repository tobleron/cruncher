# A Column Is Not a Split Word

**Priority:** 00319
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — relabelled
  2026-12-19 from PENDING, because the folder is the lifecycle (`tasks/_Tasks.md` → *Lifecycle*) and
  the file has been in `01_In_Progress/` since 2026-12-16. Opened from `00315`'s verification line,
  which asks for wedge **0** on every chunk and is met on three books and not on two.
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-16
**Owner:** Agent

## Goal

An atlas's and an encyclopaedia's **columns** come out as separated labels, deterministically — no model call,
and no label fused into its neighbour.

## Goal's question, and the reader's

The reader, 2026-12-16: *"Do you think that your deterministic polishing of the chunks will work on all PDFs or
it's specifically crafted for the Science of Everyday.. ebook?"* The measured answer is **not all**, and the
split is by what kind of book it is:

| book | kind | chunks | seam wedges | chunks opening lowercase |
| --- | --- | --- | --- | --- |
| Science of Everyday Things | justified prose | 357 | **0** | 44 |
| Sacred Geometry | justified prose | 15 | **0** | 0 |
| Spinoza, *Practical Philosophy* | justified prose | 60 | **1** | 26 |
| Netter Atlas | plates, columns, labels | 183 | **732** | 12 |
| Britannica vol 7 | encyclopaedia columns | 2 | **194** | — |

**The rules generalise; the constants do not.** `seam::Words::from` is built from *that* book's pages on every
run, so the vocabulary is never hard-coded, and `captions::marks` reads the run's own terminator — **113** of
917 capitals-only runs carry one and **804** do not, measured over *Science of Everyday Things*, which is a fact
about capitalised display type and not about one volume. What does not generalise is the measured constants:
`FURNITURE_PAGES = 30`, `HEAD_FURNITURE_PAGES = 2` and `MARGIN_HEAD_CHARS = 20` were taken against this book's
footer at 164 and 166 pages against a bar of 91, and nothing has measured them on an atlas.

## Context

**Netter's 732 are a different defect, and the sample names it.** They are **not** split words — they are
columns, measured over the 183 chunks of `/tmp/cruncher-00315g-netter`:

- `UltrasoundProfessor of Clinical AnatomyExecutive Direc` — two catalogue entries in adjacent columns.
- `Acetabulum Acromion Clavicle C.MachadoHead of femur` — an index column.
- `Straight sinusTransverse sinus Sigmoid sinusInternal jugula` — a list of structures.
- `ForeheadEyeHead Nose Face Cheek Mouth Chin` — a list of facial regions.
- `Right main bronchusAortic arch Subcostal m.` — a list.

An atlas prints labels down a column with no justified paragraph, so there is **no word to rejoin** and the
right output is a **separator** — neither a space nor nothing. `prose::join_lines` decides between those two by
asking whether the book prints the fused word, and on a column the question has no answer: the pair is two
labels, and `Words::prints_join` correctly says no, which leaves them fused by the join that follows.

**Two of the sampled sites are the text layer, not the chunk leg:** `Twier` for `Twitter` and `I_m thinking` for
`is thinking` — `00296`'s class, named there and not fixed here.

## Approach

1. **The signal is the line's left edge**, `LineFacts.x` — the same geometry `engine/indents.rs` already reads
   for paragraph starts, and `PageText` already carries `indents`. A column is a run of lines sharing an
   x-edge that is not the page's modal margin, so it is a measurement away rather than a new mechanism.
2. Carry the edge on `PageText` beside `indents`, `#[serde(default)]` so a version-2 document still reads and
   the Python reference supplies none — the precedent `ocr` and `images` set.
3. In `prose::join_lines`, a line whose edge is a **column** edge does not join into the prose above it: it opens
   its own block, the way `captions::marks` lifts a caption out.
4. Measure on all five books, not on this one, and record which constants move.

## Progress, 2026-12-17 (opencode, worktree `../Cruncher-opencode-batches`)

**Investigation recorded before the code, and it changes the approach's step 2.**

- **The `edges` field is expensive.** `PageText` is built from `PageFacts`
  (`engine::mod::page_texts`), so carrying a new edge list means a new field on **both**, and a grep
  counts **60** `PageFacts` literals across `crates/` and `ui/src/` that would each need updating.
- **The geometry the rule needs may already travel.** `PageText.columns` (`00321`) carries the
  page's lines read column by column, and `PageText.indents` already carries the paragraph
  fragments. So the first rule to measure is the one keyed on `columns`, not on a new field.
- **`prose::join_lines` is geometry-free** (`crates/chunk/src/prose.rs:379`): it takes `&[&str]` and
  the book's vocabulary and decides joins from text alone (captions, references, split words). The
  column rule therefore belongs where lines are grouped per column before joining, or it needs the
  edge passed down explicitly.

**Plan: measure the `columns` rule first** on the Netter sample; take the `edges` schema change only
if that measurement shows the column reading is insufficient. The Netter run is long (3 338 pages),
so it is scheduled as its own step.

**The measurement, 2026-12-17 (the full atlas, 3 338 pages, text-only: `DATA_CRUNCHER_LAYOUT=off`,
`--no-summarize --no-ocr`, so no model is involved and the run is repeatable).** Both legs were run
on the same build pair and counted with one metric over all 184 chunks: words carrying an internal
lower→upper fusion (`[a-z]{2,}[A-Z][a-z]`, the shape of `AnatomyExecutive`, `MachadoHead`,
`sinusTransverse`) plus six named sample sites.

| | chunks | fused words | sample sites |
| --- | --- | --- | --- |
| before (no column rule) | 184 | **87** | 2 |
| after (`column_breaks` wired) | 184 | **87** | 2 |

**No effect, and the reason is measured, not guessed.** The matcher compares the kept lines against
the column reading by exact text, and the two are different readings of the page: `chunk.rs`'s own
comment records **109 span lines against 68 bounded lines** per page, because `page.text` is
`FPDFText_GetBoundedText` and `columns` is reconstructed from character baselines. A kept line is
rarely equal to a column line, so no crossing is ever found. The wiring was reverted; the tested
primitives (`column_breaks`, `paragraphs_split`) stay for the geometric route.

**Next, therefore, is approach step 1–2 after all:** the line's left edge has to travel with the
kept line for the crossing to be decided by geometry rather than by text equality. That is the
`edges` field (60 `PageFacts` literals to update) plus a rule keyed on the page's modal margin.

**The geometric rule, measured 2026-12-17 (`997d6b1` carries the edges).** `PageText.edges` now
carries the left x of every bounded-text line (`read::bounded_edges`, grouped by baseline only, so
it is parallel to `page.text`'s lines), and `prose::edge_breaks` matches each kept line to its edge
by exact text and breaks where a line sits past the page's modal margin. Re-run over the same atlas
with the same metric: **87 before, 87 with the edge rule** (184 chunks, sample sites 2). The rule is
tested (`cargo test -p chunk` 260 passed) but the atlas figure does not move yet; distinguishing an
empty-edge case from an unmatched-line case on real pages is the next diagnostic, and the wiring is
left out until a figure moves.


## Verification

- Netter's wedge count falls from **732**, counted over every chunk, not sampled — and the sampled sites above
  come out separated.
- *Science of Everyday Things* holds at **0**, so the column rule does not undo the prose rule.
- The `00312` figures hold on every book: 357 / 183 / 15 / 60 / 2 chunks, forbidden strings **0**.
- `cargo test --workspace` and clippy at both roots.

## Notes

- **This is the honest limit of `00315`**, and the reason its verification line is not met: the wedge rule was
  written against a justified paragraph, and a column is not one.
- Related: `00315` (the seam and the caption leg), `00314` (the grouping that swallows a whole book —
  Britannica's 194), `00296` (`ULTRASON ICS`, the text layer dropping a space), `00290` (vision, gated).
