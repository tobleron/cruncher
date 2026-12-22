# The Mindmap Is Drawn From the Graph's Tags and Frequencies

**Priority:** 00350
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00365`. 2026-12-19, filed on the reader's answer that the mindmap returns as its own task.
**Stage:** app
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00365_Stage12_app_the_reader_is_shown_the_graph_as_a_mindmap_and_a_job_estimate.md` (`00365`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**A mindmap the reader can look at** — one book's topics and how often each appears — drawn from the data the graph
already builds, and kept apart from the graph itself, which is for the model.

## Context

**The reader, 2026-12-19**, choosing between the mindmap returning and it being dropped: *"Yes, as its own task."*

**The predecessor is cancelled and named.** `00340_a_mindmap_looks_up_the_whole_book_by_relationship.md` was
**cancelled** into `02_Done/` on 2026-12-19 as adopted by `00343`, because the reader's step 3 states the graph is
*"not a mindmap intended for the user but it is intended for llm consumption"*. This task is that mindmap, and the
graph is its supplier rather than its competitor.

**The data already exists in the plan.** Step 2 of `00343`: *"Find all the topic tags for every chunk of information
and chapter and calculate the frequencies of these topic tags across all the ebook which will be used for the final
mindmap as well."* So the tags and the frequencies are computed once, during processing, and the mindmap is a reading
of them.

**Measured, from the reference book's own map.** `map.yaml` carries `tags` per entry and a book-level `tags` block,
and the layout model labels **437** `paragraph_title` regions over **257** of **365** pages and **48** `doc_title`
boxes over **48** pages — so the chapter layer is **34** nodes and the topic layer is in the hundreds
(`00340`'s context, `00343`'s). Wide at the topic level, narrow at the chapter level, which is the shape a mindmap has
to solve rather than a fact to report.

## Steps

1. **Read the graph's tags and frequencies**, not the book's raw vocabulary — the one-off words are already excluded
   before the graph is built (`00342`'s floor table, **4 698** terms down to **1 583**), so the mindmap inherits that
   cut and does not re-derive it.
2. **Decide the grain** — chapters as the outer ring and topics inside them, or topics alone with a frequency ranking.
   The measured shape (34 chapters, hundreds of topics) is what makes the choice, and it is put to the reader.
3. **Draw it in the app**, on the surface `00345` owns — every menu-bar icon opens a centred dialog over a blurred
   background (`UI_Preferences.md` §1), so the mindmap's route is a dialog and not a panel.
4. **Keep it apart from the graph** — the graph is traversed for answers and carries page references; the mindmap is
   shown to a person and carries none of that.

## Verification

- **It is drawn from the graph's own data**, measured: the tags and frequencies it shows are the ones `00343` computes,
  and a book with no tags shows nothing rather than an empty frame.
- **The chapter layer and the topic layer are both present** at the measured counts — 34 and in the hundreds on the
   reference book — rather than one of them flattened away.
- **It opens on the app's own motion signature** — the `appear` animation every dialog uses
   (`UI_Preferences.md` §2).

## Open questions for the reader

1. **Answered 2026-12-19 — chapters outside, their topics inside.** The reader chose it over topics alone ranked by
   frequency and over chapters with counts beside them, so the map carries the book's own structure first and what
   each part is about inside it — which is the shape the measurements show: **34** chapter nodes and topic tags in the
   hundreds on the reference book.
2. **Answered 2026-12-19 — per book, with a chapter's slice reachable from it.** The graph is per book, so this is one
   artefact read two ways and not two artefacts: the map is the book's, and opening a chapter gives that chapter's own
   topics.
3. **Does it carry page references**, or is it purely a map of what the book is about? The graph's answers cite pages;
   a mindmap may not need to.
4. **Where it appears in the app** — `00345` is the postponed question of what the reader is offered, and the mindmap
   is the first concrete item on that list.

## Notes

- **It is derived**, like the other entry artefacts, so an entry without it still verifies once its name is in
  `REBUILDABLE_ARCHIVE_FILES`.
- **The model is Gemma-4-E4B-Q6_K_P** and resolved from the endpoint, so the tags it reads are the ones the processing
  run produced (`CRUNCHER_REQUIREMENTS.txt` §1).
