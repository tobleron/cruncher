# The Book Is Assembled, Not Accumulated

**Priority:** 00293
**Back in the queue:** 2026-12-19 — moved out of `01_In_Progress/` on the reader's instruction, because the file carries no stage marker. The status line below is left as it was: the work this file records is not lost, and only the folder changed.

**Status:** IN_PROGRESS — 2026-12-19, **the glue and the command have landed** (`00341`): `--assemble-entry NAME`
writes `book.adoc` and `book.md` at the entry root and `--verify-archive` passes on the entry. The real-book half
of this verification lands — **31** chapters in, **31** headings out, first *Front matter*, last *Light*.
**Remaining:** step 4's summary edition, which is written by `assemble_summaries` and has no command yet, so
`00316` still waits on an edition that carries the summaries.
**Stage:** publish
**Created:** 2026-12-15
**Owner:** Agent

## Goal

The document's chapters are assembled into one markdown edition — cover, index, preface, chapters in the
document's own order — with an aggregated summary edition beside it.

## Context

`crates/summarize` writes per-chapter summaries (`summaries/summary.json`, `summary.md`) and a polished
`_Summary.md` from a `--polished` run. What is missing is the **edition**: the front matter and the ordering,
and the aggregated book. The reader's item 9: *"the markdown book should also have all the components with
cover, index, preface etc. just like the original."*

## Steps

1. **Take the front matter from the document** — cover, title page, preface, index — as its own entries.
2. **Order the chapters by `map.yaml`**, so the edition follows the document.
3. **Assemble `book.md`**: each chapter's polished markdown, its figures, and its page range — and
   **re-level the headings on aggregation** (the reader, 2026-12-16, choosing the edition route from three):
   `#` the book's main title **once**, the chapter at `##`, the book's own sub-headings at `###`, and the
   cruncher's generated topic titles **smallest**. The chunks keep their own contract — each opens with `#` as
   its top heading (`shape.rs:176` `NoHeading`, and the four readers of the body in `editorial`, `cli` and
   `summarize`) — so the ladder is applied at assembly and not inside the chunks. The measured reason: **357 of
   357 entries of *Science of Everyday Things* carry `title_generated: true`**, so aggregating the chunks as
   they stand would give 357 largest-size headings with the author's 841 headings one level below them.
4. **Aggregate the per-chapter summaries** into the summary edition.
5. **Decide where the edition lives in the entry**, and whether it ships in git, under `00251`'s Fix 3 rule.

## Verification

- One book produces an edition whose chapters match `map.yaml` in order and in count.
- The summary edition has one section per chapter, and every section is grounded in a chapter.

## Notes

- Aggregation is one request per chapter at 300 s with no resume (`00215`), so the budget is stated before
  the run, not discovered during it.

## Progress tracking — assembly module, 2026-12-17 (parallel lane, worktree `../Cruncher-00293`)

Status stays **IN_PROGRESS**. Branch `task/00293-book-assembly` from the main tree's `4a1b36a5f`. The
neighbouring Claude session's footprint is `crates/chunk` + `crates/cli` on `00326`; this lane touched
`crates/summarize` only (new `assemble` module + one `pub mod` line), disjoint from it and from the
other lanes' files.

**Steps 2–4 — the assembly logic, as a pure module.** `crates/summarize/src/assemble.rs`:
`assemble_book(title, chapters)` and `assemble_summaries(title, chapters)` over resolved chapter
inputs (map title, `title_generated`, physical pages, markdown) in the caller's — `map.yaml`'s —
order, front-matter entries included as the chapters they are. The ladder is the reader's
2026-12-16 decision implemented literally: book `#` once; author chapters `##`; their sub-headings
shifted to `###`; generated topic titles smallest at `####`; the chunk's own leading `#` dropped so
it is replaced, never duplicated; headings capped at `######`; fenced code untouched; each chapter
carries `<!-- pages X-Y -->` when the map has physical pages. Figures need no rewriting: chunks cite
`figures/…` from the entry root, which is where `book.md` lives. The summary edition is the same
ladder over the rendered per-chapter summary texts — arranged, never generated here.

**Step 5 — decided, recorded in the module doc:** the edition lives at the entry root (`book.md`,
and the summary edition beside it), a derived artefact rebuilt by assembly like `summaries/` is
today — refreshable, outside the integrity core, nothing to ship in git (live entries are untracked).

**Verification, measured 2026-12-17:** `cargo test -p summarize assemble` — **6 passed**, holding
title-once and map order, the generated-title tier, the six-level cap, fence immunity, the absent
page comment on sectioned sources, and one grounded section per chapter in the summary edition.
Full `cargo test -p summarize`: 40 unit + 2 parity passed. Clippy clean.

**Remaining, recorded rather than claimed:** the entry-reading glue (resolve an entry through
`archive::resolve`, read `map.yaml` order + chunk files + `summary.json` sections into `Chapter`
inputs) and its CLI command — the `cli` crate is `00326`'s active footprint, and the chunk contract
is moving under its rounds, so assembly against it lands after that commits. The verification's
real-book half (one book's edition matching its `map.yaml` in order and count) runs then; the
order/count half is held by test until it does. `00316` speed reading waits on this edition existing
on a real entry, per its own first step.

## Progress tracking — the glue and the command, 2026-12-19 (worktree `resume-pending-queue`)

**The entry-reading glue and its command landed under `00341`**, which is the file that says what the two
artefacts are. `crates/cli/src/commands/assemble.rs` resolves an entry through `archive::resolve` — so a packed
entry answers the same as an unpacked one — reads `map.yaml` out of the entry rather than off disk, and pairs the
records **positionally** against both copies. The ladder moved to `crates/summarize/src/assemble.rs` as an
`Edition` pair (`=` / `#`, `//` / `<!-- -->`), and **the dependency edge is the reason it is a local pair and not
`chunk::syntax::Form`**: `crates/summarize` does not depend on `crates/chunk`, and adding that edge for one enum
would invert a layer that runs chunking before summarising. The reason is written beside the enum.

**The derived copy is grouped, not pasted.** Its **1 236** files are per section, so the aggregation groups
consecutive files under one chapter into runs and gets **31** chapters out of them — measured, the same **31** as
the canonical copy, in the same order. **The grouping is by position and not by name**, because two chapters of
this book are both named *Thermodynamics* and a third carries a title the page fused
(`MatterSTRUCTURE OF MAT TER`): a name-keyed grouping merges the two into **171** files and interleaves the fused
one inside them.

**The correction to the record above stands and is measured here.** *357 of 357 entries carry
`title_generated: true`* is the paragraph-level count; this entry carries **0** occurrences over **31** records, so
every chapter takes the author tier and the generated tier is exercised by test rather than by this book.

**Verification, measured 2026-12-19:** `cargo test --workspace --no-fail-fast` — **1 112 passed, 0 failed, 51
ignored** over **40** suites; clippy clean at both roots; `--assemble-entry` and `--verify-archive` both exit **0**.
This file's own verification line — *one book produces an edition whose chapters match `map.yaml` in order and in
count* — lands: **31** chapters in, **31** level-2 headings out, first *Front matter*, last *Light*. The second
line, the summary edition's one section per chapter, is held by test (`assemble_summaries`) and has no command.

**One finding belongs to the derived copy and not to this task.** The two books are **540 words apart** over **271**
differing blocks, **4 of 31** chapters word-identical and **27** differing by **2 085** words — and the text is
missing from `llm/` and present in `chunks/` (*CALCULATING CENTER OF GRAVITY* and the paragraph under it, in **1**
canonical file and **0** derived files). The same **540** was measured before the aggregation, so the assembly
carries what the entry carries. Recorded in `00341`; the leg it belongs to is the subdivision.
