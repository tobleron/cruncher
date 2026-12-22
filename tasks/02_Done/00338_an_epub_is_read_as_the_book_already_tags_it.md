# An EPUB is read as the book already tags it

**Priority:** 00338
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00369`. TO_DO
**Aggregated into:** `00369_extract_the_book_is_read_as_it_already_describes_itself.md` (`00369`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** extract
**Created:** 2026-12-18
**Owner:** Agent

## Goal

An EPUB is processed as the book's own tags say it is structured, and the one EPUB that is **not** tagged is named as
a scan rather than quietly grouped by character count.

## Context

**The reader, 2026-12-18:** *"Needless to say that EPUBs should be very easy to process as all its elements are
already tagged inside, so that one should be a task later but I am sure it is going to be very easy. Do you agree?"*

**Agreed on the reading side, and the code says why.** `crates/extract/src/engine/sources/epub.rs` resolves the
package the way an EPUB is meant to be read — `META-INF/container.xml` → the OPF's `manifest` and `spine` → the
spine's files — and **step 4** sends every spine file's markup through the HTML leg and the shared tail, which
*"groups the records by heading"*. So a tagged EPUB's own structure **is** the chunking's structure, and no layout
model or heading detection is needed to recover it. `zip` 9.9.0 is already in the workspace and reads it.

**The one exception is a scan-shaped EPUB**, and it is the case the reader's premise does not cover. `epub.rs` step 3:
if at least **ten** of the spine's files are named `page_<n>.html` and they are at least **three quarters** of the
spine, the book is a scan — one file per source page, **no article-level structure**, `level: 0` (`epub.rs:284`),
grouped into sections of about `DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS`, with `start_page`/`end_page` **null** and the map
carrying a warning that *"the chunks are source-page groups and must not be treated as chapters"*. That is a PDF
problem wearing an EPUB's clothing.

**Two facts make this a task and not a certainty:**

- **No EPUB exists in `input/`** — the route has never been run end to end. `ls input/*.epub` finds none.
- **The four tasks naming EPUB are all about publishing one**, none about reading it: `01_In_Progress/00295`,
  `00_Pending/00305`, `00_Pending/00303` and `00_Pending/00328` in passing. `03_Postponed/00331` names EPUB *from*
  AsciiDoc as the one place the Rust rule could license an external engine.

**Where the hierarchy is lost.** `chunk::for_sections` (`crates/chunk/src/chunk.rs:803`) writes every section as a
**level-1 heading** — `syntax::heading(form, 1, &section.title)` — so a chapter's own sub-headings have nowhere to
land even when the markup carries them. That is the step where the tagged case stops being free.

## Steps

1. **Put an EPUB in `input/`.** Nothing is downloaded: the reader's approval rule binds models and large assets, and
   a book is the reader's own.
2. **Run the tagged route end to end** — `crunch --chunk`, carry into the entry, `--build-index`, `--verify-archive`,
   `--assess-entry` — and record what the HTML leg's heading grouping produces against the spine's own order.
3. **Name the scan-shaped case** on the record, with `level: 0` and the null pages stated, so the warning the map
   already carries is what a reader sees rather than a silent character-count grouping.
4. **Carry the sub-levels** where the markup has them, so a chapter's hierarchy survives `for_sections` instead of
   every section arriving at level 1.

## Verification

- One EPUB runs to an entry that `--verify-archive` passes.
- The chunks follow the **spine's** order, and the headings follow the markup's own levels.
- The scan-shaped case is reported as the warning the map carries and is **not** silently grouped by character count.
- `cargo test --workspace --no-fail-fast`, clippy clean at both roots.

## Notes

**`map.yaml` needs no change for an EPUB, and the measurement is why.** The record's `pages` key and `page_range` are
both derived from `start_page`/`end_page` (`crates/chunk/src/map.rs`, task `00336` leg 2), and a sectioned source
carries neither — so `pages()` and `page_range_text()` return `None` and **neither key appears**, which is the
"only when present" precedent `title_generated` and `confidence` already set. A test holds it
(`map::tests::a_sectioned_entry_has_no_pages_and_no_range`).

**This is the last leg of the reader's close**, and it lands after the trial over the other PDFs: *"the very last
stage we will to test cruncher on other PDF ebooks to verify generalization works and cruncher is ready FOR EVERY kind
of PDF ebook."* The trial is `00336`'s leg 8 and runs over the eight books `input/` already holds; this one is the
format the trial does not cover.
