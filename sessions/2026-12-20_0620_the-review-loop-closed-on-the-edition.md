# The review loop closed on the book's edition

- **When:** 2026-12-20 06:20 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `405598f1d`
- **Goal of the session:** fix every defect in the assembled AsciiDoc edition that a
  deterministic rule can settle, re-derive and re-review each round, and cycle until
  only the vision pass is left.

## Summary of progress

Done. Seven rounds ran on *Science of Everyday Things — Volume 2*: fix, re-derive,
assemble, review the edition against itself, then fix what the review found. The
edition now carries **1 241** headings with **0** of them lines the reader would not
call a title, **82 of 86** contents entries linked with **0** dead links, the contents
title above its own list, no entry fused into the page above it, and no entry pointing
at the wrong chapter. What is left is two classes that words cannot separate: **4**
entries whose words no heading in the book carries, and **64** lines beside a picture
where the page's layout says caption from printed title.

## What was done

Four commits, all on the pipeline's chunking stage and one CLI command:

- `fix: a title stands above the list it names (00367)` — `95a360772`. A new module
  `crates/chunk/src/ordering.rs` lifts a block title to the head of its block; a list
  stopped being a sentence at the page seam in `crates/chunk/src/seam.rs`; a second
  title inside a chapter took its own id in `crates/chunk/src/chunk.rs`.
- `docs: the review's own count is corrected and the loop is recorded (00367)` —
  `c99cdfdaf`. `tasks/00_Pending/00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md`
  carried **9** fake headings where the measured figure is **14**.
- `fix: the page the book prints chooses between two chapters of one name (00367)` —
  `5fac6ee9a`. The chapter carries the folio the book prints; `contents::Target` carries
  it into the link; `crates/cli/src/commands/assess.rs` reads it off the map.
- `docs: the wrong-chapter link is closed and the loop is recorded (00367)` —
  `405598f1d`. The task file's last open rule-shaped item is closed and the two remaining
  classes are named as the outline's and the page's.

No task moved between folders. `00367` stays in `00_Pending/` — the vision pass is still
its own stage.

## Decisions

- **Three readings at once, not two.** A block title was identified by entries above it
  and none below it, which fires on **7** headings. Adding the third reading — the next
  heading beneath is shallower — retires the six correct ones and fires on **1** of
  **1 241**. Recorded in `crates/chunk/src/ordering.rs` and in `00367`. The alternative,
  a vocabulary of apparatus names (`CONTENTS`, `PREFACE`), was rejected as fitted to one
  book, which is the reader's own test against a workaround.
- **A list is not a sentence, in either direction.** The page's own answer says whether
  a *paragraph* starts; it has nothing to say about a *list*. Measured: the join fired on
  **1** line in the whole book and it is the case.
- **The tie-break reads chapter names only.** A heading inside a chapter carries no page
  of its own, because the chapter's folio is where the chapter *opens*, and a roman folio
  carries nothing to compare — so the front matter keeps the reading it had.
- **An empty exclusion excludes nothing.** `starts_with("")` is true of every anchor, so
  the part opener's own column had reached an empty list and every entry fell to the
  shortest-title fallback. The exact match is now tried first, which is the rule the
  function had always stated; `MAGNETISM`, `ACOUSTICS` and `MOLECULAR DYNAMICS` still
  reach the chapter that carries them.

## Verification

- `cargo test -p extract -p chunk -p summarize -p cli` — **946 passed, 0 failed** (the
  figure the session started from was 934; twelve tests were added).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and the same at
  `ui/Cargo.toml` — **0** errors at both roots.
- `cargo test -p chunk` after each round: **476 → 477 → 479 → 481 → 483**, no failures.
- The edition was re-derived seven times (`crunch --chunk` over the input PDF with
  `DATA_CRUNCHER_PDFIUM` exported) and re-assembled (`crunch --assemble-entry`), and each
  result was measured with a Python pass over `book.adoc`. Final figures: **1 241**
  headings, **0** fake, **1 063** distinct ids, **86** entries, **82** linked, **0** dead.
- `crates/chunk/examples/digest` was run over the PDF to read page 3's tail and page 4's
  head, which is what located the fused line at the page seam.

## Open items / blocked on

- **4 entries with no heading anywhere in the book** — *Gravity and Gravitation*,
  *Ultrasonics* against the book's own *Ultrasound*, the subject index, and a second
  printing of the same word. Tracked in `00367`. The first is the outline leg's: a section
  the cut never promoted.
- **64 lines beside a picture** — caption or printed title, decided by the page's layout.
  Tracked in `00367` as the vision leg's one class.
- **The reader's own uncommitted files** — nine `integrity.json` edits and nine
  `agreement.tsv` files, left unstaged in every commit because a second session shares
  this working tree.
- Carried and not started: the `00_Pending` collapse (11 → 6), the repack of
  `02_Done` (69 loose files, `scripts/maintenance/repack_done.py`), `AGENTS.md` cut to
  pointers, `00293` step 4, the public mirror with no remote, and `00341`'s narrowing so
  the markdown stays per-section.

## Next steps, in order

1. Run the vision pass over the two remaining classes in `00367`, and record what it
   finds against the **64**.
2. Commit the reader's nine `integrity.json` edits and nine `agreement.tsv` files, once
   their own session confirms them.
3. Take the `00_Pending` collapse and the repack of `02_Done`, both already costed.