# Speed Reading Runs One Paragraph At a Time

**Priority:** 00316
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00368`. TO_DO — 2026-12-16,
  **waits on `00293`**: the reader chose the assembled edition as the source, so the mode is built
  after the assembly exists. The same dependency `00291` carries.
**Aggregated into:** `00368_publish_the_book_is_published_in_two_forms_and_read_by_the_reader.md` (`00368`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** app
**Created:** 2026-12-16
**Owner:** Agent

## Goal

A second reading mode beside the chat window: the reader sets a words-per-minute rate and the book's
paragraphs flash past one at a time, at that rate, in a window of its own.

## Context

The reader, 2026-12-16, filing it as a **future** request: *"Speed reading the chunk paragraphs with the user
set word per minute one paragraph at a time. There will be a special window instead of the chat window
(different mode) that will allow the user to speed read the chunk paragraphs at any time they want, with quick
flashes of only one paragraph chunk at a time."*

The paragraphs it would read are the chunks' own — `crates/chunk` breaks the prose at the page's indents, so a
paragraph is already a unit the pipeline produces rather than one the viewer would have to cut.

## The three decisions, asked and answered (2026-12-16)

The reader was invited to answer before anything is built, and answered all three:

1. **The source is the assembled edition** — the book as `00293` assembles it, cover and front matter and
   chapters in the document's order, not the pipeline's units. So the mode **waits on `00293`**, the same
   dependency `00291` carries.
2. **A pause holds and resumes** — the current paragraph stays on screen and resuming continues at the same
   words-per-minute rate from the next paragraph. Not a step-through mode and not a restart.
3. **The rate is per session**, and the reader's reason is the app's own shape: *"this app does not have per
   reader user login mechanism"*. The remembered rate is filed separately as `00317`, in `03_Postponed/`,
   behind a reader identity the app does not have yet.

## Steps

1. **Wait on `00293`** — the edition is the source, so the mode is built after the assembly exists.
2. **Set the rate** — words per minute, the reader's own number for the session, and the dwell it implies per
   paragraph.
3. **Build the window** — a mode beside the chat, not inside it, per `UI_Preferences.md` §1–§2: a centred
   dialog over a blurred background, and the one motion signature applied by family.
4. **Flash one paragraph at a time** — the edition's paragraphs in the document's order, each shown for the
   dwell the rate implies.
5. **Implement the pause** — hold the paragraph, resume at the same rate from the next one.

## Verification

- The assembled edition's paragraphs run at a set rate, one at a time, in the document's own order.
- A pause holds the paragraph and resuming continues at the same rate from the next one.
- The window is a mode of its own and follows the app's motion rules.

## Notes

- **It is filed, not built** — the reader marked it a future feature request, so it sits in `00_Pending/`
  behind the work in progress rather than pausing it (`tasks/_Tasks.md`, mid-task requests).
- **The paragraphs are the pipeline's own** — `crates/chunk` breaks the prose at the page's indents, so a
  paragraph is a unit the pipeline produces rather than one the viewer would have to cut, and the edition
  (`00293`) keeps that break.
- Related: `00317` (the rate remembered per reader, postponed on an identity the app does not have), `00293`
  (the assembled edition the run reads), `00311` (the reader's visual review of these chunks),
  `UI_Preferences.md` §1–§2 (the window's shape).
