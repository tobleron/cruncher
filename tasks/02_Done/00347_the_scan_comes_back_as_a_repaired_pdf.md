# The Scan Comes Back as a Repaired PDF

**Priority:** 00347
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00361`. 2026-12-19, filed from the reader's answer on what the "pdf form" of a restoration is.
**Stage:** extract
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00361_Stage2_extract_the_reading_leg_repairs_the_scan_names_the_language_and_settles_the_disagreement.md` (`00361`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**The original pages, with a clean text layer laid over them** — a PDF that reads, searches and prints as the book,
and is the scan repaired rather than a new book laid out from it.

## Context

**The reader, 2026-12-19**, on what a restoration produces:

> *"PDF restoration is currently under focus, the entire cruncher app since it depends on highly accurate chatting
> with ebooks and study local ai platform. That's why PDF restoration is currently under focus because it is the most
> difficult to accomplish compared to epub, text, markdown, and other forms of documents who are predictable and easy
> to parse. But old pdfs with bad text layer or bad scanning or without even text layer require accurately restoring
> that pdf in text form and in pdf form to be able to provide the user with reliable answers."*

Asked what the **pdf form** is, the reader chose **"A repaired PDF"** over the printed edition and over both: the
original pages with a clean text layer, so the book reads, searches and prints as a PDF.

**This is not the published edition.** `00295_the_publisher_epub_and_pdf_from_the_canonical_asciidoc.md` and
`00305_the_book_is_published_in_two_forms.md` lay a book **out** from the canonical AsciiDoc — a new PDF, typeset. This
task keeps **the reader's own pages** and gives them a text layer. The two are different artefacts and the reader put
the published edition **"still later"**, so nothing here waits on it.

**What exists today, measured.** The archived original is the file as it arrived
(`archive/<entry>/original.<ext>`, ignored by extension, so a clone holds no copy of it), and the text layer the
pipeline produces is the **edition** — `chunks/*.adoc` and `llm/*.md`, the two renderings (`00336`). OCR runs where a
page has images and little extractable text and marks the page as derived
(`crates/ocr/src/substitute.rs:14`, `[OCR-derived text; physical page N]`). **No command writes a repaired PDF**: the
text is written into the edition and the pages are never given a layer of their own.

**The objective's own rule this serves** — *"The text is right before anything is done with it"* and *"a derived page
is marked as derived rather than passed off as clean"* (`Objectives.md` → *What "restored" means*, item 1).

## Steps

1. **Decide where the repaired PDF lives** — beside the archived original in the entry, as its own artefact, and
   whether it is derived (rebuildable, gitignored, named in `REBUILDABLE_ARCHIVE_FILES`) or shipped.
2. **Write the text layer over the original pages** — the edition's own text, placed on the page it came from, with
   the derived pages marked as they are in the edition.
3. **Keep the page geometry** — the repair is a layer over the scan, not a re-layout, so a two-column page stays
   two-column and a figure stays where the author put it.
4. **Measure it on a hard book** — the reader's rule is that a claim about the finished edition is measured on a book,
   not asserted, and `scripts/run_book.py` is the vehicle.
5. **Make it readable by the reader** — the artefact is for opening, so it is reachable from the app or named as
   command-line-only (`00345_what_the_reader_is_offered_in_the_app.md`).

## Verification

- **The repaired PDF searches** — a fact asked for directly comes back with the page it is on, measured on a book whose
  scan had no text layer at all.
- **Every derived page is marked**, and the count of repaired pages per book is reported rather than asserted.
- **The original pages are unchanged** — the layer is added, the scan is not redrawn.

## Notes

- **The engine is Pdfium**, bound at run time through `DATA_CRUNCHER_PDFIUM`; a machine without it is told which
  variable would have prevented it and stops (`00282`).
- **Writing a text layer over a page is not string building** — it is a PDF write, and the workspace already carries
  `typst` 0.15.1 and `typst-pdf` 0.15.1 with `printpdf` 0.13.2 beneath them, so the Rust rule is met without a new
  external engine (`AGENTS.md` → *Rust*).
- **The reference implementation is frozen** (reader, 2026-12-19), so the parity jobs do not gate this artefact.
