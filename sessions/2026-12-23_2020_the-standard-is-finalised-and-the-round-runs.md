# The standard is finalised, and the two recurring tasks run

- **When:** 2026-12-23 20:20 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `bd1774074`
- **Goal of the session:** settle the ebook base standard before any repair, then run the two recurring tasks the reader named — the code graph and the inconsistency pass.

## Summary of progress

The standard is **finalised**. Twelve reader decisions were taken in three numbered rounds and landed in `docs/base_book_rules.md` and `docs/base_book_rules.json`, which now carries **22 rules** against the **7** it held before, and covers every element a book carries rather than the subset the base book demonstrates. Both recurring tasks ran and are recorded in their own files. The PDF restoration work is **paused at the reader's direction** — one half of a heading rule is built and measured, the other three rules are measured and not yet built.

## What was done

- `docs: the ebook standard is finalised with 22 rules (00394)` — the twelve decisions, in the human guide and the machine table.
- `fix: the renderer stops inventing a heading appearance (00394)` — the level-four heading no longer carries an italic the book does not print; both books re-rendered, **2** and **92** pictures cited, **0** missing.
- `chore: the code graph is rebuilt for this round (00010)` — `tasks/04_Recurring/00010_rebuild_the_code_graph.md` carries the run.
- `docs: the round's inconsistency pass and its seven fixes (00006)` — `README.md`, `AGENTS.md`, `docs/base_book.adoc`, `docs/download-queue.md`, and the two recurring task files.
- `docs: the session measurements re-taken over the whole window (00006)` — the same file.
- `fix: the page's underline is a drawn rule, not an absence (00006)` — `crates/editorial/src/page_side.rs`, `crates/extract/examples/run_ins.rs`, both rule files, `.gitignore`.
- New: `crates/extract/examples/run_ins.rs`, a page-side measurement of the run-in shape.

## Decisions

- **The standard covers every element a book carries**, not the subset the base book shows. Question marks stay out of the base book on the reader's own choice, so the book is not the whole rule.
- **A heading's evidence runs page first, then both layout classifiers, then a model pass on one suspicious word** — the reader's ordering, over the outline-first rule already in force.
- **An untitled chapter gets a model-generated name, marked in the metadata as AI-generated** — the reader's reason is comprehension and the book's organisation, and it reverses the recommendation on the table.
- **The two copies must agree on the words**, and a dispute is settled by vision against the page: a difference that does not change meaning — a two-column page restored as one column — is allowed.
- Rejected: warn-and-publish on the two copies, and allowing layout drift anywhere, because both leave the reader reading two different books from one entry.

## Verification

- `python3 -I -c "json.load(...)"` on the rule table — parses, **22** rules, all ids unique.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` at both roots — exit **0**, no warnings.
- `cargo run -p chunk --example render_book` — base book **2** pictures, science book **92**, **0** missing beside either.
- `graphify update . --force --no-cluster` then `cluster-only` — **7 669** nodes, **17 443** edges, **326** communities; `diagnose multigraph` reports **0** dangling endpoints and **0** exact duplicates.
- `run_ins` over the science book — **805** run-in shapes on **242** pages, **737** at the body size, **638** kept after the running heads are dropped.
- `decoration` over the science book — **365** pages, **0** annotations of every kind.
- The reader's own vision on the crop of page 19 — four sub-titles underlined; `THE FIRST HYPOTHESIS.` runs into its paragraph with none.

## Open items / blocked on

- **Rule 3's second half** — the book's own heading appearance is not recorded beside the heading. Tracked in `tasks/01_In_Progress/00394_ebook_base_standard.md`.
- **Rules 1, 2 and 4** — measured and not built: **3** page-break shapes library-wide, **638** run-in titles against **14** tests and **1** caller, and page 13's graph with **no** image object. The reader paused this work.
- **398 held-open rows** across the eight elements with no page-side contract — `check.tsv` reads `underline`, `numbered_points` and `line_through` at count 0, `no_page_evidence`, one row per chapter.
- **The re-score of the provisional core** after the 100-book scan; the library holds **6** live books.

## Next steps, in order

1. `ls sessions/ | tail -1` — read the newest note before any work.
2. `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium/libpdfium.dylib cargo run -p extract --example run_ins -- archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/original.pdf --show 19` — the page the run-in rule is written against.
3. Build rule 2 on `crates/chunk/src/headings.rs`, whose blast radius the graph names: `graphify affected "crates/chunk/src/headings.rs::classify" --depth 1`.
4. `cargo run -p chunk --example render_book -- docs/base_book.adoc output/base_book.html docs/figures` — the standard's page, after any change to it.
5. When the reader lifts the pause: the polished ebook in AsciiDoc, then EPUB, then PDF, for *Science of Everyday Things* first.