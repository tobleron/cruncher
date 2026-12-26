# The page side answers the absences

- **When:** 2026-12-22 17:00 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `81007d79a`
- **Goal of the session:** the reader's cycle — restore the PDF ebooks so the assembled AsciiDoc reads like the base
  model under `docs/`. This window took the reader's ruling **close the absences**, and closed it.

## Summary of progress

The defect check counted every chapter against a showcase base model, so every book reported an absence of everything
the model carries and the count could not fall. Two things landed. First, the reader challenged the poetry detector
for reading **words**, and it does not: the rule reads only line-end characters, capitalisation and line length, set on
four books rather than one. Second, a new reading of the book's own **pages** now answers whether an absence is a
defect, per page and not per book, and the check reports one kind per row.

Measured on all five live entries: **871** rows before the split, **530** written after — **132** named defects and
**398** held open for want of a page mark. The remaining count is the reader's own defect list arriving as numbers, and
the ceiling on it is measured: **95** of the poetry book's **104** held-open rows are elements the page contract carries
no mark for at all.

## What was done

- `crates/editorial/src/page_side.rs` — new, one concern: what a book's pages carry, per page. Commit `14a446666`.
- `crates/editorial/src/check.rs` — `split()` turns an absence into a defect or a held row; the presentation leg no
  longer reads a verse block's own delimiters as prose. Same commit.
- `crates/cli/src/commands/check.rs` — `check.tsv` carries a fifth column, **`kind`**. Same commit.
- `crates/chunk/src/verse.rs` — the poetry threshold moved to **70%** with the four-book band table in its doc
  comment; `crates/chunk/src/lines.rs` writes the verse block. Commits `316159855`, `ce0d4f4d9`.
- `crates/editorial/examples/page_elements.rs` — the measurement tool behind the page table.
- `tasks/00_Pending/00380_Stage9_…md` and `tasks/00_Pending/00389_Stage4_…md` carry the figures. `CRUNCHER_REQUIREMENTS.txt`
  §7 carries the reader's three poetry rulings and the page-side ruling. Commit `81007d79a`.
- The public mirror was published on the reader's request: `pushed tobleron/cruncher main → b703848 (934 files, 24.8 MB)`.

## Decisions

- **The page reading is per page and not per book** — *Who Really Rules the World* carries bold on **91 of 107** pages
  and Rumi on **6 of 33**, so a book-wide answer would call every chapter of one defective and every chapter of the
  other clean.
- **Pictures are one fact read two ways and the larger reading is taken** — the encyclopedia carries **200** image
  objects against **46** picture regions and the physics book **0** against **130**, so the two disagree in both
  directions and adding them would count one picture twice.
- **Twelve elements are answered and eight are not**, written beside each other rather than merged, because the second
  list is a finding and not an oversight.
- **The poetry threshold is 70%**, taken on all four books: the distribution is bimodal with an empty band between 60%
  and 70% on every book, and the base model's own prose control is **75** characters, so a cap above **70** fails it.

## Verification

- `cargo test -p chunk --lib` — **679 passed, 0 failed**. `cargo test -p editorial --lib` — **113 passed, 0 failed**.
  `cargo test -p cli --bins` — **143 passed, 0 failed**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the workspace root.
- `crunch --verify-archive` on the poetry book passes.
- `--check-entry` re-run on all five entries, one run each; the table in `00380` was re-counted from the `check.tsv`
  files on disk rather than transcribed.

## Open items / blocked on

- `00389` step 5 — a second poetry book. Blocked on the reader supplying one, or the capture set carrying one.
- `00387` — the reader's own three items: cut words (**550**, **504**, **261**), **2** titles carrying a leading `|`,
  **6** lines ending mid-word in a hyphen.
- `00386` steps 2-4 — a caption and a size on **150** pictures, **57** references resolving to no file.
- The `table` label is routed by no leg — **9** regions over **30** pages.
- The `00_Pending/` queue is wider than `tasks/_Tasks.md` → *The Queue Is One File Per Stage* allows.

## Next steps, in order

1. `grep -n "prose_run_unheld" archive/*/check.tsv` — the **132** named rows are almost all absences the page proved;
   the next move is a leg that *writes* captions and images, not another rule, because discovery is not repair.
2. `cargo run -p editorial --example page_elements -- <entry>` — re-measure the page table before changing it.
3. `crunch --check-entry <entry>` — re-run after any leg change, and re-count from the `check.tsv` files.
4. Ask the reader for a second poetry book, to close `00389` step 5.