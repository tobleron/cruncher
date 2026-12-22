# The Reader Can Open the Original At the Cited Page

**Priority:** 00292
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00368`. IN_PROGRESS — 2026-12-19,
  **unstarted**: no step has been worked, and the file has sat in this folder since 2026-12-16 with
  nothing landing in it. What blocks it is not another task but the work itself — the four steps are
  the page route in the app, the citation becoming the link, the two page cases, and the dialog
  family. **Opened 2026-12-16.** It does not wait on `00291`: the citations `crates/chat` already
  produces carry both page numbers (`start_pdf_page`/`end_pdf_page`, the printed pair,
  `page_range`), so the link is built on what exists. `ui/` depends on `chat` but **not** on
  `extract`, so the page is opened from the entry's own archived original served by the app (`tower-
  http`'s `fs` is already a dependency) rather than re-rendered in process — and a compressed
  entry's `original.*` lives inside `payload.lzma`, which the route has to resolve first.
**Aggregated into:** `00368_publish_the_book_is_published_in_two_forms_and_read_by_the_reader.md` (`00368`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** app
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A citation in an answer is a link: the reader opens the original book at that page and finds the topic.

## Context

`Objectives.md` → *Needle in a haystack*, and the reader's item 11: *"show the reference of the page number
accurately to the user connected to the original ebook so if the user decides to go to that page and read it they
will find the topic."* `crates/chat` already produces the chapter and the page range; nothing in `ui/` opens the
original at a page.

## Steps

1. **Render or open the page** — the archived original at the cited page, in the app.
2. **Make the citation the link**, with the chapter name beside it.
3. **Handle the two cases** — a page the pipeline read by OCR (the marked page) and a page with a text layer — so
   the reader sees what the pipeline saw.
4. **Keep it inside the app's motion rules** (`UI_Preferences.md` §1–§2): a centred dialog over a blurred
   background, one signature by family.

## Verification

- Three answers, each citing a page, each opening that page in the original and showing the topic.

## Notes

- The original is the archived copy, so the reader is looking at the same file the pipeline read.
