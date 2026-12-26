# The caption is written in the mark the base model uses

**Priority:** 390
**Status:** DONE — 2026-12-22, **the mark is written, the printed page keeps it under the picture, and every suite is re-taken**
**Stage:** chunk
**Created:** 2026-12-22
**Owner:** Agent

## Goal

Write a figure's caption in the mark AsciiDoc defines for it — `.Caption` above the block — so the canonical edition
carries what `docs/base_book.adoc` carries, and the printed page still puts the caption under the picture.

## Context

**The reader's ruling, 2026-12-22:** *move the caption to the AsciiDoc mark.* It was put as a choice against leaving
it where it was, with the measurement behind it.

**The measurement that settled it is the base model, and it is the reader's own file.** `docs/base_book.adoc:330-336`
— the reader's statement of what a clean ebook looks like, and the reference the cycle is judged against — carries:

```
== Figures

.A Force Diagram
image::p00002-01.png[The forces acting on the body, 300]
```

The caption is **above** the block, in the title mark, with **no space after the dot**. `Complete_AsciiDoc.adoc:348`
carries the same shape (`.Image with link and caption` over `image::sample.png[…]`).

**Every book wrote the caption the other way.** Measured: **0** lines matching `^\.[A-Za-z]` anywhere under
`data/archive/`, and **0** files containing `caption=`. The captions were written as plain prose lines *under* the mark —
the physics book's `00000_Front matter.adoc:11-13` carries

```
image::../figures/p00002-01.png[figure]

Figure 2.1 — The image shows the publisher Gale Group/Thomson Learning and a list of their various global city offices.
```

So **all 31 caption rows** in the check are one defect and not thirty-one: the mark the reader's model uses is
never written. The pages do carry captions — `figure_title` regions on **64** of the physics book's pages, **11** of
the encyclopedia's 100, **3** of *Who Really Rules the World*'s 107 and **0** of Rumi's 33 — and the chapters carry
**184**, **119** and **2** picture marks against **0**.

## The reversal, recorded

Two earlier rulings pointed the other way, and both are named here rather than quietly overwritten.

- **2026-12-18, task `00336`** — the reader, on chunk `00050`: *"the caption of the photograph appears BEFORE the
  photograph, is that correct? Or it should be after?"* It was answered *after*, because a printed page puts the
  caption under the picture.
- **2026-12-19, task `00296` step 3** — the reader: *"if a caption of an image in the original ebook comes after the
  image, and in our asciidoc it comes before the image, that is a mis-representation."* `crates/editorial/src/order.rs`
  carries it and already has a test for the case (`a_caption_moved_above_its_picture_is_displaced`).

**The 2026-12-22 ruling takes the mark, and the printed page keeps the 2026-12-18 answer.** So the reader's page is
unchanged and only the canonical edition's mark moved. The cost is the order share, and it is measured below rather
than assumed.

## What changed

- **`crates/chunk/src/syntax.rs`** — `figure()`, the `Form::AsciiDoc` branch, writes `. {caption}` on the line above
  the mark instead of a blank line and the caption after it. **The two lines are adjacent**, because a block title in
  AsciiDoc belongs to the block under it and a blank line would detach it. **The Markdown branch is untouched**, and
  its tests pass unchanged — which is the proof the derived copy's words did not move.
- **`crates/chunk/src/syntax.rs`** — two new predicates: `is_a_caption`, and `is_figure_furniture`, which is
  `is_figure` or a caption. Five readers were moved onto the second, because a caption-led block satisfies none of the
  marks and every one of them would otherwise take it for prose: `merge.rs` (`is_prose`), `chunk.rs`
  (`last_prose_part`), `seam.rs` (`continues`), `captions.rs` (`lift` and `is_figure_line`).
- **`crates/publish/src/pdf.rs`** — `titles_move_under`, called at the head of `convert`. A title sitting **directly
  above a picture** swaps with it and loses its mark, so the printed page puts the caption under the picture and no
  leading dot prints. `. First step` is an ordered list and a title with no block under it keeps its place.
- **`crates/cli/src/commands/describe.rs`** — `caption_of` reads the line **above** the mark and only when it carries
  the title mark. The old reading took the next non-empty line, which under the new position is the prose above the
  picture; and every non-empty line qualified, so a picture the book does not caption took the prose beside it.

## Verification

- `cargo test -p chunk --lib` — **680 passed, 0 failed**. **679** before this change and one test added, so nothing
  was lost: `the_caption_is_kept_in_both_forms_and_the_picture_in_one` and
  `the_citation_carries_its_path_and_the_caption_in_both_forms` were re-taken, not deleted, and the new test is
  `a_caption_is_figure_furniture_and_an_ordered_list_item_is_not`.
- `cargo test -p publish --lib` — **11 passed, 0 failed**, including the two new ones:
  `a_caption_prints_under_its_picture_and_carries_no_mark` and `an_ordered_list_item_does_not_move`.
- `cargo test -p editorial --lib` — **113 passed, 0 failed**. `cargo test -p cli --bins` — **143 passed, 0 failed**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the workspace root.

## Steps

1. **Take the mark.** `crates/chunk/src/syntax.rs` — done.
2. **Move the five readers onto one question.** `merge.rs`, `chunk.rs`, `seam.rs`, `captions.rs` — done.
3. **Keep the printed page as the reader ruled it.** `crates/publish/src/pdf.rs` — done.
4. **Point the vision pass at the new position.** `crates/cli/src/commands/describe.rs` — done.
5. **Re-cut a book and re-take the check**, so the caption rows are counted from `check.tsv` and not from the run's own
   line — done on *Science of Everyday Things*, which carries **26** of the **31** caption rows. **`captions` fell
   26 → 5**, and **50** caption marks now sit **directly above** their pictures with **0** separated by a blank line,
   which is the position `titles_move_under` needs. **The re-cut cost 104 s** on a 365-page book.
6. **Measure the order share before and after** on one book, and report it. **Done, and the figure does not move** —
   *Science of Everyday Things*, both sides measured by running the leg twice on the same book, once with the caption
   above the picture and once with it back under, the writer flipped between the two runs: **kept 19 468, displaced
   7 947, paired 27 415, share 0.7101** on both. **28** pages' own rows differ between the two runs and the book's
   totals come back to the unit, so the movement is inside pages and not in the figure.

## Why the figure does not move, and what that costs the rule

**`crates/editorial/src/order.rs` promises to catch this** — its own header: *"A caption lifted above its picture is the
reader's own mis-representation, and the bag measure cannot see it."* It does not catch it, and the reason is measurable:
the figure is taken over the **page's** consecutive pairs, so only words the page carries enter a pair, and the only
edition token between a caption and the prose around it is the picture line, whose tokens (`p00002-01.png`, `figure`)
the page does not carry. Those are unpaired on both sides and counted out of the figure.

**So the caption's words keep their place among the page's own words**, and the figure reads no difference. The reader's
rule is satisfied — the printed page still puts the caption under the picture, and the canonical edition's caption sits
in the mark AsciiDoc defines for it — but **the order figure cannot be the proof of it**, and the module's own claim
should not be read as one. That is recorded here rather than left for a later session to re-derive.

## What the re-cut exposed, and the fix

**The re-cut closed twenty-one captions and opened twenty-four of a second defect**, on the same book and the same run:
`prose_run_unheld` went **0 → 24** and every sample was an `image::` line.

**The reader's own complaint is this defect** — *"some newlines happen too early in wrong places"* — so the number was
read off the samples and not accepted. `crates/editorial/src/check.rs`'s `is_prose` excluded list markers, headings, a
leading bar and the four block delimiters, and satisfied **neither** the caption mark nor the picture mark, so a
captioned picture read as two lines of prose with nothing holding them apart.

**The fix is the chunker's predicate and not a copy of it** — `is_prose` now excludes `chunk::syntax::is_figure_furniture`,
the same predicate `00390` moved five readers onto. `crates/editorial` already depends on `crates/chunk`, so the
direction stays acyclic and no second list is written.

**`cargo test -p editorial --lib` — 114 passed, 0 failed**, up from **113**, the new test being
`a_captioned_picture_is_figure_furniture_and_not_an_unheld_run`.

## The re-cut left the entry describing itself as it was — found and fixed

**The re-cut rewrote `chunks/` and `llm/` and never refreshed `integrity.json`**, which names every file an entry holds
and the SHA-256 of each. So the entry went on reporting the files it had before the cut.

**Measured, not assumed.** On *Encyclopedia Britannica, Volume 7, first 100 pages* a re-cut left **11** digest mismatches
— **2** canonical chapters and **9** files under `llm/` — and `crunch --verify-archive` failed on an entry whose chapters
were correct. Running `--build-index` on the same entry refreshed the manifest and the entry verified, which is what
proved the gap was the manifest and not the cut. *A Selection of Poetry by Rumi* passed only because its re-cut produced
identical content, so the pass was not evidence of anything.

**`crates/cli/src/commands/recut.rs` now refreshes the manifest in the same leg**, once, after both writes, for the
reason `super::check` gives — a refresh between them would describe an entry half cut. **`cargo clippy -p cli
--all-targets -- -D warnings` clean, `cargo test -p cli --bins` 143 passed, 0 failed.** Re-cut and verified on the same
entry with no other leg in between: **✓ Archive integrity verified**, at **39 s**, with no `--build-index` run first.

**Filed as a defect found while producing the work and not as a task**, for the reason `00392`'s own notes give: the fix
is one call in the leg that was already there, and the measurement that found it is above.

## The reading travels in one edition and not the other — 2026-12-24

**The reader's rule:** *"the markdown chunks hold the model's description of the image, and the asciidoc hold just the
image and the caption, and epub and PDF also like that."*

**The measurement behind it, over all 31 chapters.** Both copies were carrying the model's line in place of the book's
own caption:

| Copy | Picture citations | Caption lines | Of those, the model's reading |
|---|---|---|---|
| Canonical (`chunks/`) | 92 | 92 | **92** |
| Derived (`llm/`) | 0 | 92 | **92** |

So the canonical copy had **no caption of the book's own** wherever a vision pass had reached — the author's line was
displaced, not carried beside it. `figures/descriptions.json` names `Gemma-4-E4B-Q6_K_P` and carries **92** readings,
and `p00002-01`'s reading is the exact caption text in both copies.

**The fix is one branch**, in `crates/chunk/src/syntax.rs`: the `Form::AsciiDoc` case writes the caption mark over the
picture mark and nothing else, and the description is appended on the `Form::Markdown` path only. The test is
`the_reading_travels_in_one_copy_and_the_picture_in_the_other`, asserting
`".A CLOTHOID LOOP IN HAINES CITY, FLORIDA.\nimage::../figures/p00051-00.png[figure]"` for the canonical form and
`"Figure 51.0 — A long exposure of a light source on a rotating wheel.\nA CLOTHOID LOOP IN HAINES CITY, FLORIDA."` for
the derived one. **`cargo test -p chunk`: 690 passed, 0 failed**, up from 689.

**What this costs:** the carried entry still holds the old form on disk — `chunks/*.adoc` and `llm/*.md` are rewritten
only by `--recut-entry` (`00360`), so the published artefacts carry the description in both until that run.

**It supersedes `00376` and the description half of this task**, and both name it in their own files so a fresh session
reads one statement rather than two.

## Notes

- **`crates/chunk/tests/oracle_parity.rs`** compares 3 265 captured chunks byte for byte, and the fixtures carry **0**
  `image::` and **0** `Picture (`, so a canonical-form change cannot move them. A *wording* change would, and this run
  changes no wording.
- **`crates/chunk/tests/parse_back.rs`** counts `image::` against the catalogue and asserts only that every chunk
  parses, so the counts survive; `asciidoc-parser` reads `. Caption` as a block title and its warnings are reported.
- **`publish::build_pdf` is not wired to a CLI command yet**, so the printed page is verified by `crates/publish`'s own
  tests and not by a build a reader can open.
- **Cross-linked:** `00380` carries the check's own figures and the page-side ruling; `00386` already names *"150
  picture lines … 0 carrying a caption or a size"*; `00391` is the picture count this task's sibling.