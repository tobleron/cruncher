# Detect the data forms in the chunk

**Priority:** 00308
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. TO_DO
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-15
**Owner:** Agent

## Goal

The route **recognises the forms a book prints** — poems, quotations, indented text, maths, code — and marks
each block with the form it is, so the chunk the reader opens and the edition the publisher builds carry the
form rather than flattening every block into the same prose.

The reader's request, 2026-12-15: *"What do you think if we add detection to unusal data forms so we can format
it properly in the chunk? 1. Poems. 2. Code blocks. 3. Quotations. 3. indented text. 4. Math formulas. 5. All the
other possibilities that you can think of. So can we and or should we implement detection of such data forms?"*

## The measurement the answer rests on

Every figure below is over the **whole book**, not a sample, from `crates/extract`'s `digest` example.

| form | Science of Everyday Things (23 988 lines) | Rumi (853 lines) |
| --- | --- | --- |
| **indented** — leading whitespace in the extracted text | **0** | **0** |
| **quoted** — a line opening or closing on a quote mark | **253** | **17** |
| **maths** — `=`, `×`, `÷`, `±`, `√`, `^`, a fraction | **97** | **0** |
| **code-like** — `>>>`, `$`, `#!`, `{`, `<` | **86** | **0** |
| **short lines ending in punctuation** | **291** | **104** |

**The indented figure is the finding, and it is zero on both books.** `crates/extract`'s `engine/indents.rs`
reads the **modal** left edge per page and returns *fragments* — the leading characters of an indented line —
because the text layer carries no indentation at all. `0` leading-whitespace lines does not mean the books have
no indented text; it means **the indentation is in the page's geometry and not in its text**, which is why
`indents` is a measured module and why *Science of Everyday Things* locates **6** paragraph starts on p36 and
**7** on p37 from it. So form 3 is already implemented, and by a different route than the one this request
imagines.

## What is taken, what is not, and why

**Taken — four forms, each by a rule the page already prints:**

- **Poems.** The Rumi book is 853 lines of verse and **104** of its lines are short and end in `!`, `?`, `,` or
  `;`; *Science of Everyday Things* has **291**. The signal is the line's own shape — a short line that closes
  on punctuation is a verse line, and prose does not print that way. `crates/chunk`'s `headings.rs` already
  splits a line at a head, so the block is located rather than guessed at.
- **Quotations.** **253** lines on the reference book and **17** on Rumi open or close on a quote mark. The
  reference's own `assemble.py` treats these as body text; the route can mark them, which matters because a
  quotation is the author's words inside someone else's sentence and a chat answer that quotes it should say so.
- **Maths.** **97** lines carry an equation mark. **`00299`** already holds the render side — the UI carries no
  math renderer today and the reader's decision is to add one — so this task supplies the **detection** and
  `00299` supplies the rendering. They are two concerns and the split is the one `crates/` runs on.
- **Indented text** is `engine/indents.rs`, measured, and it is already wired into `prose::paragraphs`.

**Not taken yet — two forms, and the measurement is why:**

- **Code blocks.** **86** "code-like" lines on *Science of Everyday Things* against **0** on Rumi, and the 86 are
  not code: they are the book's own `#`-prefixed display lines and its `$`-prefixed running matter. A code block
  in a physics textbook for general readers is rare enough that a detector would fire on prose, so the form is
  named here and **not built** until a book in `input/` actually carries one.
- **Everything else.** The reader asked for the other possibilities; the honest list from this measurement is
  **tables**, **figure captions** (already held — `00287`'s `figures.rs` cites them per page and `00288`'s
  `figures::block` places them), **lists**, and **side bars**. Tables and lists are the two worth building and
  they need the same evidence a poem needs: a shape the page prints.

## Steps

1. **Pre-task commit** — the baseline the task starts from.
2. **`crates/chunk/src/forms.rs`**, one concern: a block's form, from the block's own shape. `Form::{Prose,
   Verse, Quotation, Equation, Table, List}`, and `of(block) -> Form`. The markers are the page's own, in the
   shape `front_matter::Markers` already uses — supplied by the caller, not baked in — so `crates/chunk` holds no
   book's words.
3. **Wire it at the one seam.** `chunk::chunk::blocks_of` already produces the blocks, so the form is a fact
   beside each one rather than a second pass over the chunk. Nothing is hidden: a block keeps its text and gains
   a marker.
4. **The marker's shape is decided against the downstream readers.** Four modules parse the chunk body —
   `chunk/src/shape.rs`, `editorial/src/body.rs`, `summarize/src/polished.rs`, `cli/commands/polished.rs` — so
   the marker is added the way `figures::block` adds a citation: **one block among the page's**, and the
   strippers make it a no-op on old chunks rather than a breakage.
5. **Tests, on the measured figures.** A verse block, a quoted block and an equation block each asserted on a
   fixture drawn from the two books' own lines; a prose block asserted to keep its form; and the count of every
   form over both books recorded beside the test.
6. **The parity jobs are checked, not assumed.** `crates/chunk/tests/oracle_parity.rs` compares 3 265 captured
   chunks and the reader authorised the rename, so a new marker is a name-level difference until it is asserted.
7. **Post-commit**, staging explicit paths.

## Acceptance

- Every form the measurement names is either **detected and asserted** or **named and not built** with its figure
  beside it — no form is silently absent.
- The two books' totals are re-measured after the change and the deltas reported: *Science of Everyday Things*
  **253** quoted, **97** maths, **291** short-punctuated lines; Rumi **17**, **0**, **104**.
- A chunk's text is **unchanged** by the detector — the marker is added, the prose is not rewritten.
- `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings` at both roots.

## Related

- **`00299`** — the math renderer in the UI. This task detects the equation; `00299` renders it.
- **`00300`** (`03_Postponed/`) — Tectonic, the LaTeX route, reached only against a book whose mathematics goes
  past Typst's equation set. It is the print side of the same four forms.
- **`00288`** — the chunk route this lands in. `front_matter::Markers` is the precedent for a marker set supplied
  by the caller.
