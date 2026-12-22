# A Fast Scan States What the Book Is About

**Priority:** 00307
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00369`. TO_DO
**Aggregated into:** `00369_extract_the_book_is_read_as_it_already_describes_itself.md` (`00369`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** summarize
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Before a reader spends days on a book, a fast scan says what it is about — a few sentences from the fastest text
route the project has, so a book whose topic does not interest them costs minutes and not a run.

## Context

The reader, 2026-12-15: *"a FAST (not necessarily accurate) scan over the PDF using the fastest text extraction
to give a very quick, ultra-concise summary of what the ebook is about, so a reader does not spend days on a book
whose topic does not interest them."* They chose the route: **the text layer over the opening pages** — no OCR, no
figures, no full run.

The measured cost, and why the route is the fast one. Two requests pin the resident model at **267 tok/s prefill
and 20.5 tok/s decode** (solved exactly from 8 597 prompt + 1 024 completion → 82.06 s and 27 003 + 1 802 →
188.87 s), so a small prompt with a short answer is **~40 s**, against the 41-minute order a whole-book run takes.
`crates/extract` reads the text layer in process through Pdfium, so the scan needs no new reader.

## Steps

1. Read the text layer of the opening pages with `crates/extract`, no OCR and no figures — the cheapest read the
   pipeline already has.
2. One request over it returns an ultra-concise statement of what the book is about: a topic line and a short
   paragraph, nothing else.
3. Present it beside the entry before the run, so the reader can stop a book that does not interest them.
4. Name the page count the scan actually read, so "fast" is a measured figure and not a claim.

## Verification

- The scan runs on a book in `input/` and returns a topic statement in well under a minute, with the page count it
  read printed beside it.
- A book with no text layer is named rather than answered with an empty statement — `00282`'s rule: say which
  variable would have prevented the failure instead of falling into another engine.

## Notes

- **Cheap enough to pull forward.** It touches `crates/extract` and one request, and it blocks nothing, so it can
  be taken out of order ahead of `00288_meaningful_chunks_titled_and_page_numbered.md` if the reader wants it
  before a long run.
- The fast scan and the outline pass (`00288`) read the same text layer for different purposes: the scan wants the
  opening pages, the outline pass wants a whole-book digest. They are not the same leg and should not be merged.
- `00306` prices the model per leg; this one is prefill-bound and short, so the resident model carries it.
