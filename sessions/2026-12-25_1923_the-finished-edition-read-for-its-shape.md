# The finished edition is read for its shape, by heuristics and not by examples

- **When:** 2026-12-25 19:23 (local)
- **Branch / HEAD at close:** `main` at `025010d1a`
- **Goal of the session:** the reader's pre-handover instruction — check the final `book.adoc` for mid-sentence
  cut-offs, wrong hyphens, wrong page geometry and wrong element places, with heuristics first and vision behind
  them — and then the widening: *"develop proper heuristics based on the base book model example and space
  optimizations and layout geometry that are naturally found in any ebooks."*

## Summary of progress

The finished edition is now read by rules, and the rules come off the base model rather than off the reader's
examples. `docs/base_book.adoc` was measured first — **536** lines, **0** double spaces, **0** trailing-whitespace
lines, **4** indented lines, **148** blank lines, one between every pair of blocks — and those figures are the space
rules, so the standard and the check cannot drift. **23** shapes now run over every assembled book by
`--edition-entry NAME | all`, over the reader's four families and the elements a polished ebook carries: headings,
lists, tables, figures, geometry and layout.

**The counts were read before they were trusted**, which is what caught the first writing. It returned **2 547**
flags over the six live books, and the samples were the book's own furniture (`:figure-caption: Figure`,
`// pages 1-3`, `[verse]`), an ISBN read as a broken word, and lines of Rumi read as cut sentences. Four rules took it
to **1 353**: the furniture is not prose, a hyphen inside a line is hyphenation and not a defect, a paragraph and not
a line carries the cut rules, and a caption is set in capitals. The remaining samples are real — `On the DeathbedGo`,
`beganHow`, *lation to weather changes* — and **58** figures carry no caption above them, which is the figure `00394`
recorded independently.

## What was done

- `crates/editorial/src/edition_shape.rs` — the rules, **23** shapes in five families, with the measurement behind
  each one and eight tests, one per rule the first writing got wrong.
- `crates/cli/src/commands/edition.rs` — `--edition-entry NAME | all`, writing `edition.tsv` beside the book with the
  line, the shape and the heading. It reads `book.adoc` and changes nothing.
- `docs/CRUNCHER_REQUIREMENTS.txt` §7 — the rule and the reader's own list of what a perfect output is.
- `tasks/02_Done/00409_Stage9_the_finished_edition_is_read_for_its_shape.md` — the work, its figures and the four
  corrections.
- Six `edition.tsv` reports, tracked the way `suspicion.tsv` and `furniture.tsv` are, **151 KiB** between them.

## Decisions taken unattended, and why

- **The reader's folder correction was taken as given.** They wrote `chunk_llm` and corrected it out of band to
  `chunk_md`; the tree carries `chunks_adoc/` and `chunks_md/`, and `find -name '*chunk_llm*'` returns nothing, so the
  correction is right and no third name was invented.
- **The cut rules fire on a paragraph and not on a line.** A lone short line is a verse line, a caption or a list item.
  The figure behind it is Rumi, where **223** of the first writing's **559** cut flags were a line of poetry under
  sixty characters. `PARAGRAPH_CHARS` is **60**, measured rather than chosen.
- **`cargo fmt` was reverted across **89** files.** The tree is not rustfmt-clean and the project does not run it, so
  formatting the two crates touched every file in them — **7 523** insertions of pure churn. All of it was restored and
  only this task's four edits re-applied by hand, because the rule is to touch what the task needs.
- **The reports are tracked, not ignored.** `suspicion.tsv`, `furniture.tsv` and `check.tsv` are tracked; `edition.tsv`
  is **151 KiB** across six entries and is the reader's record of what the run found, so it follows them.
- **The vision leg was left as it is.** `--confirm-entry` still takes the two suspicion shapes; extending it to **23**
  would be **23** passes a book, which is the reader's cost rule and not this task's scope, so the route is recorded
  in the task file rather than built.

## Verification

`cargo test -p editorial --lib` — **175 passed, 0 failed**, of which the eight new ones. `cargo test -p cli` —
**195 passed**. `pytest tests/ -q --ignore=tests/e2e` — **270 passed, 2 skipped**. `cargo clippy --locked
--workspace --all-targets -- -D warnings` clean at the workspace root and at `ui/`.

`--edition-entry all` over the six live entries — **1 353** flagged places: *Science of Everyday Things* **772**,
*Britannica* first 100 pages **273**, *Who Really Rules the World* **156**, *Britannica* pages 46-65 **72**, *Britannica*
no text layer **47**, Rumi **33**.

## What is left

- **The vision pass over the new flags** — the route exists (`--confirm-entry`, one pass per shape) but carries two
  shapes, not **23**.
- **The 70 % bar has never been read per page** over a whole library, and the concept graph has never run its own gate.
- The next queue file is the lowest prefix in `00_Pending/`, `00304`, once the run is proved on the **9-page** book.