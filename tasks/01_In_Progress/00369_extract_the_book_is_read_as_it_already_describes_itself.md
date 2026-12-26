# The Book Is Read as It Already Describes Itself

**Priority:** 00369
**Status:** IN_PROGRESS — 2026-12-27, criterion 1's route measured; the two criteria that need the model are named below and wait for it.
**Stage:** extract
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**The document is read the way it says it is** — an ebook in the structure its own tags declare, and a fast scan that
states what a book is about before anyone spends a run on it, with the cases where neither is possible named rather
than answered quietly.

## Context

**Aggregated from two task files**, remarked and moved to `02_Done/` rather than edited:

- `00338_an_epub_is_read_as_the_book_already_tags_it.md`
- `00307_a_fast_scan_states_what_the_book_is_about.md`

**The reader's method, 2026-12-19:** *"Aggregate these tasks into as few tasks as possible with new task numbers and
move the old file pending tasks into done with remark inside them that they were aggregated."*

**Why these two are one task.** Both read the document **as it declares itself**, before anything is done to it: the
ebook is processed by the structure its own tags carry (`00338`), and the opening pages carry a statement of what the
book is about (`00307`). Both are cheap reads the pipeline already has, both are measured on a named book, and both
have a case where the book says nothing — an untagged ebook and a book with no text layer — which each of them names
rather than filling in.

**The stage it spans.** `extract` is the first stage and `summarize` is the second; the statement in `00307` is the
summarizing leg reached over the cheapest read, so the spanning is named here rather than filed twice.

## Progress

- [ ] **An ebook is processed as its own tags say it is structured** — `00338`'s own criterion: the chunks follow the
  **spine's** order and the headings follow the markup's own levels; one EPUB runs to an entry that
  `--verify-archive` passes.
- [ ] **The untagged case is named, not grouped by character count** — `00338`'s own criterion: the one ebook that is
  not tagged is reported as the warning the map carries, and is **not** silently grouped by character count.
- [ ] **A fast scan states what the book is about in under a minute** — `00307`'s own criterion: a topic statement on a
  book in `data/input/` with the page count it read printed beside it, from the fastest text route the project has, so a
  book whose topic does not interest the reader costs minutes and not a run.
- [ ] **A book with no text layer is named** — `00307`'s own criterion, on the standing rule: say which variable would
  have prevented the failure rather than answering with an empty statement.
- [ ] **Both are run on the same book in one pass**, so the tags and the statement come from one read of one document.

## Verification

- `cargo test --workspace` and clippy at both roots.
- `crunch --verify-archive <entry>` on the ebook entry.
- **Nothing is downloaded**: the reader's approval rule binds models and large assets, and a book is the reader's own.

## Notes

- **`00282`'s rule binds both** — a machine with no engine bound is told which variable would have prevented it and
  stops, rather than falling into the reference implementation quietly.
- **The ebook's own tags are not trusted blindly**: the spine and the markup are read together, and a disagreement is
  reported rather than resolved by picking one.

## Open questions carried forward

The two files each carry their own open questions in `tasks/02_Done/`, under the name of the file that asked them;
they are not restated here, so a question is answered once.