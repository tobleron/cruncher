# A mindmap looks up the whole book by relationship

**Priority:** 00340
**Status:** CANCELLED — 2026-12-19, adopted by
`00_Pending/00343_the_concept_topic_graph_is_built_once_and_traversed_at_query_time.md`.
**Created:** 2026-12-18
**Owner:** Agent

**Why it was cancelled.** The reader, 2026-12-19: *"Create a task for this technique and other tasks that conflict
with it you should remove them and adopt this one instead."* This task's own data is what `00343`'s step 2 produces —
the topic tags and their frequencies across the whole book — and `00343`'s step 3 states the graph is *"not a
mindmap intended for the user but it is intended for llm consumption"*. So the mindmap is a by-product of `00343`
and not a task of its own; whether it returns as a user-facing artefact is question 6 in that file.

## Goal

**A mindmap over the entire ebook, built from the relationships between chapters, topics and tags** — the reader's
lookup, reached from `map.yaml`'s own records and not from a second reading of the book.

## Context

**The reader, 2026-12-18:**

> *"This will be very useful in the end when we create a mindmap lookup on the entire ebook by finding
> relationships between the chapters, the topics and the tags repeating among the topic level for all chapters
> combined."*

**It runs last, and the reason is the data.** `00339` records the topics and the tags, and this task reads them:
*"the yaml will have the chunk representing which page ranges, which topics, and which tags."* A mindmap built
before that lands has nothing to relate, so the order is the reader's own — *"in the end"*.

**The relationship is a repetition, and the measurement is on the book.** A tag is worth an edge when it repeats
**at the topic level across chapters**, which is why `00339` sets a frequency floor over the whole book and not per
chunk: one-off words are excluded before the graph is built, so every edge is a term the book prints more than once.
On the reference book the layout model labels **437** `paragraph_title` regions over **257** of **365** pages and
**48** `doc_title` boxes over **48** pages, so the chapter layer is **34** nodes and the topic layer is in the
hundreds — the graph is wide at the topic level and narrow at the chapter level, which is the shape the reader
described.

**Provenance is already in the records**, and that is what keeps the graph checkable. `00336` leg 2 made every
`map.yaml` record enumerate its own pages, measured over the carried entries: **354** cover one page, **2** cover
two, **1** covers seven, **365** pages in total. So a node carries the pages it prints on and an edge can be opened
against the source rather than asserted — the same rule `00337` and `00339` carry.

**The reader's standing rule binds the lookup, and it is the reason this is a task and not a feature sketch.**
*"if the rule can apply to every PDF (generalize) then you apply it, if you are building a custom rule JUST for
this ebook, then we are working in the wrong way."* A mindmap over one book's chapter names is a drawing; over the
repeated topics of every book in `input/` it is a lookup. `00336` leg 8's trial runs over the eight books `input/`
holds, and this task is measured on more than one of them before it is called done.

**Two readers already answer the same question, and neither is a graph.** `crates/search` is BM25 over the derived
copy, so it answers *where is this term* and not *what repeats*; `crates/chat` cites a chapter and a page range, so
it answers *which passage* and not *which relationship*. The mindmap is a third reading and needs no retrieval leg
under it.

## Steps

1. **Read the records, not the book.** `map.yaml`'s per-chunk `topics:` and `tags:` and the book-level `tags:`
   block from `00339`, so the graph is a projection of the entry and cannot disagree with it.
2. **Build the three layers** — chapters from the AsciiDoc editions, topics from the markdown editions, tags from
   the vocabulary — with every node carrying the pages it prints on.
3. **Draw the edges from repetition at the topic level**, which is the reader's own phrase, and report the edge
   count against the node count so a graph that is all edges is visible as one.
4. **Present it** where the reader can open it: the web app's sidebar is the product's surface (`ui/`), and
   `UI_Preferences.md` owns the motion and focus rules a new panel is bound by — every menu-bar icon opens a
   centred dialog over a blurred background, and one motion signature is applied by family.
5. **Measure it on more than one book** from `input/`, so the layers are not tuned on *Science of Everyday Things*.

## Verification

- **One node per chapter and per topic**, each carrying the pages it prints on, and an edge opened against the
  source for at least one tag by hand.
- **A tag that appears once in the whole book carries no edge**, so the graph is built from repetition and not from
  presence.
- The edge and node counts are reported for **more than one** book, and a book whose layers come out empty is
  reported as empty rather than excluded.
- The panel opens on the standing motion signature and the focus rule, measured against `UI_Preferences.md`.
- `cargo test --workspace --no-fail-fast`, clippy clean at both roots.

## Notes

**No new dependency, and the reason is the shape.** The graph is a projection of `map.yaml`'s own records, so it is
string building and integer counting — the same reading `crates/chunk/src/syntax.rs` takes for AsciiDoc, which
*"takes no dependency at all"* because writing the format is string building. A graph library would be the first
external engine this rule could license, and there is no work behind it that needs one.

**The lookup is read-only and derived**, so it follows the archive's rule for derived artefacts: `map.yaml` is
source and the graph is not, which is why it is rebuilt from the entry rather than stored beside it. `search_index.json`
is the precedent — gitignored, and a clone without it still verifies.

**It runs after the trial, not beside it.** `00336` leg 8 is the reader's close — *"the very last stage we will to
test cruncher on other PDF ebooks to verify generalization works"* — and a mindmap over one book's chapters cannot
tell whether the layers generalise. `00338` (the EPUB) lands after the trial too, and this task's layers are the
ones an EPUB would feed unchanged, since a tagged book's own structure is already its topics.