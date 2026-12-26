# The canonical edition is measured against the source

- **When:** 2026-12-24 04:00 (local)
- **Branch / HEAD at close:** `main`, with the work below committed in this session
- **Goal of the session:** produce the polished ebook in AsciiDoc, EPUB and PDF for *Science of
  Everyday Things*, Volume 2, and settle what the title check compares against.

## Summary of progress

**The reader re-cut the pair the check reads.** The ruling, in their words: *"Asciidoc being the
canonical format DO NOT compare it with markdown AT ALL, compare asciidoc directly with the pdfium
output, and if the pdfium output is not clear, take a screenshot of the PDF page and run it with model
vision pass"* … *"Make this the default behaviour"* — the reason being the grain, since the markdown
is cut into **1 305** topic files where the canonical copy carries **31** chapters.

So the check no longer compares the two renderings. It reads the entry's **own archived original**
through Pdfium and the layout model, and compares what the page prints against what the copy marks,
**chapter by chapter**. Seven documents stated the two-copy comparison as the measure and are
corrected; the superseded figures stay in each, marked as history.

**The reader's opening question is answered with a number.** *"Where does the markdown chunks get the
titles that do not exist in the original PDF from?"* — **1 343 of 1 348** marked headings have their
words on the page, and the **5** that do not are two fusions, one composition, one name on a page
outside its chapter's range, one equation, and one chapter name. **None is an invented title.**

## What was done

- `crates/editorial/src/titles.rs` — the check's arithmetic re-cut: the host set is the source's own
  regions, the kinds are **missing / extra / altered**, and `on_the_page` answers the words question.
  Nine tests.
- `crates/cli/src/commands/titles.rs` — reads the entry's own `original.pdf`, pairs chapters by
  **position**, names the pages the read answered nothing for.
- `crates/cli/src/args.rs` — the flag's own description and the two help lines.
- `AGENTS.md`, `README.md`, `docs/base_book_rules.md`, `docs/CRUNCHER_REQUIREMENTS.txt`,
  `docs/markup-formats.md` — the pair corrected in five documents.
- `tasks/00_Pending/00399_…md` — the ruling, the table of documents, the measure and the bug.

## Decisions

- **The pair is the source and the canonical copy, and not the two copies.** The reader's ruling, and
  the reason is the grain. The alternative — keep the two-copy comparison — was measured at **0**
  differing and is why it looked clean: it compares the cut against the cut.
- **The chapter prefix on the model's titles stays open.** **1 208** of **1 213** topic titles carry
  it. The reader answered *"will not answer now"*, so it is recorded and not decided.
- **The check's grain is the chapter**, settled by the ruling rather than asked again: the copy is one
  file per chapter and the map carries the pages each chapter was cut from.

## Verification

- `cargo test --workspace` — **1 500 passed, 0 failed** (up from **1 498**).
- `cargo test -p editorial` — **130 passed, 0 failed**.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at **both** roots.
- `crunch --title-gap` over the reference book — **495** headings printed, **1 348** marked, **1 343**
  of **1 348** with their words on the page, **0** pages the read answered nothing for.
- The label set is measured, not guessed: `cargo run -p extract --example layout -- --pages 1-365
  --tally` over **365** pages and **5 956** regions gives `doc_title` **48**, `paragraph_title` **437**,
  `figure_title` **64**, and **no `table_title`**.

## Open items / blocked on

- **The five headings whose words are off the page**, named in `00399` with the cause of each.
- **The chapter prefix** on **1 208** of **1 213** model-side titles — the reader has not answered.
- **`title_generated`** appears **once** in `map.yaml`.
- **`00396`** — the two layout classifiers tested against the page; `00397` and `00398` sit behind it.
- **The reader's review** of the finished editions, after publication.

## Next steps, in order

1. `00396` — free now, and it unblocks `00397` and `00398`. The reader was offered it and has not yet
   answered.
2. The five headings, as a choice: fuse, compose, or leave, with the cause of each already named.
3. `crunch --title-gap` after any change to either copy, as the re-measure.