# The Chunks Are Compacted to Fit the Context Window Available

**Priority:** 00349
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed from the reader's answer on what the graph pre-calculates and what is not.
**Stage:** retrieve
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00363_Stage8_retrieve_the_graph_is_built_once_traversed_by_depth_fitted_answered_and_listed.md` (`00363`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**When a key concept point is delved into, the chunks the graph named for it are fitted into the context window the
user is actually connected to** — verbatim first, in order of relevance, and compacted only where the budget forces
it — so a deeper dive on any concept is answered from as much of the book's own text as the window allows.

## Context

**The reader, 2026-12-19**, answering what happens to the keypoint set:

> *"BUT HOW the chunks are injected into the model WILL be calculated on the fly (not pre-calculated) why? Because it
> will depend on the existing context window that may change from time to time if the user connected to a model with
> lower or higher context window. So this means that the chunks injected into the model will be algorithmically
> compacted to fit into the budget of the available context window."*

And the worked case:

> *"Let's say that a key concept point is connected to 7 chunks across the entire ebook. 3 of these chunks have the
> highest relevance and 2 are less relevant and another 2 are complimentary stories or author supporting evidences for
> their claims. But here is the problem, the context window cannot fit all these chunks together there is not enough
> budget ctx left, so what will cruncher do? In this case it will do the math to prioritize the higher relevance
> chunks without summarization and compact (lossy) only the less relevant. So the first 3 chunks will go to the model
> as they are, and 1 of the less relevant will also go to the model as they are, and the remaining 3 will be compacted
> (summarized) to fit with the rest of the chunks. All of these will be 'crunched' into cruncher and then it will be
> ready to fully elaborate in great detail that key concept."*

**The split, and where the line is.** The graph pre-calculates **which** chunks a key concept point needs and how many
there are; the **fitting** is computed per question, because the window belongs to the model the user connected to and
changes between sessions. So the pre-calculated half is per book and stable, and this task is per question and
variable.

**What exists today, measured.** Retrieval has three tiers and two bounds (`00237`, `00218`): the whole chapter when it
fits the request's fair share of `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` (**120 000**), else the chapter's **generated
summary** from `summaries/summary.json`, else the best-matching paragraphs trimmed to `DATA_CRUNCHER_CHUNK_TRIM_CHARS`
(**8 000**). A paragraph over the trim bound is cut at **the sentence ends the page prints** and not at a character
count (`crates/chunk/src/sentences.rs`, `00339` round 4) — measured on the reader's book, longest paragraph
**16 712 → 2 992** and paragraphs over 3 000 going **50 → 0**. Summaries are **one request per chapter, 300 s, no
retry, no resume** (`00215`), so a run holding them and one that does not are different runs.

**The arithmetic today uses a floor** (`CRUNCHER_REQUIREMENTS.txt` §1): 64k minimum, 128k preferable, and *"the
arithmetic uses the FLOOR, never the preferred figure"* so a run sized for 128k does not overflow a machine offering
64k. The reader's rule here is the other direction — the window may be **lower or higher** than the one the run was
sized for — so the two rules meet and the meeting is an open question below.

## Steps

1. **Rank the chunks the graph named** for a key concept point, by the relevance the graph already carries, so the
   order of the fit is measured and not assigned.
2. **Compute the budget from the window the user is connected to**, resolved from the endpoint rather than assumed,
   and against the floor where the window is unknown.
3. **Fill verbatim from the top down** — the highest-relevance chunks go as the book prints them, and the walk
   continues into the less relevant while the budget allows.
4. **Compact the remainder** — summarised, lossy, and the least relevant last — until the whole fits.
5. **Say what was compacted.** The answer carries which chunks went verbatim and which were compacted, so the reader
   can tell the book's words from the pipeline's summary of them.
6. **Measure it on the reader's own case shape** — a concept point connected to seven chunks across three relevance
   classes, against a window that cannot hold all seven.

## Verification

- **The fit is measured, not asserted**: a concept point with seven connected chunks returns a whole answer with every
  chunk accounted for, verbatim or compacted, and the count of each is reported.
- **Verbatim before lossy**, in relevance order, checked against the reader's worked case: the three highest go as
  they are and the rest are compacted.
- **A different window gives a different fit** — the same concept point against a smaller window compacts more, and the
  pages named are the same either way.
- **Nothing is lost silently**: a compacted chunk is marked in the answer, the discipline the objective applies to a
  derived page (*"marked as derived rather than passed off as clean"*).

## Open questions for the reader

1. **Answered 2026-12-19 — the connected window when it is known, and the floor otherwise.** Both standing rules hold:
   a machine offering 128k is used to its full window, and one offering less than the floor still gets the floor's
   arithmetic, so nothing overflows. The window is **read from the endpoint rather than assumed**, which is how the
   relay already resolves the model (`ui/src/provider.rs`).
2. **Is a compacted chunk marked in the answer**, or only counted? The marking is what lets the reader tell the
   book's words from a summary of them.
3. **Answered 2026-12-19 — the entry's own summaries.** The compaction reads the generated summary the entry already
   carries, so a deep dive costs nothing extra at question time. The consequence is recorded rather than hidden:
   summaries take **one request per chapter, 300 s, no retry, no resume** (`00215`), so an entry whose summaries are
   missing has a slower deep dive than one that has them, and the two give different text — which is why step 5 marks
   what was compacted.
4. **Answered 2026-12-19 — the model's coverage judgement**, the same bar the concept set is judged against
   (`00343`, round 3, question 3): the model judges which chunks carry the idea and disregards side material, and no
   figure is scored against it. So the pre-calculated half and the concept set are held to one standard.

## Notes

- **The name is the operation.** *"All of these will be 'crunched' into cruncher"* — the tool is named for the
  compaction, so the term belongs in `GLOSSARY.md` once the leg exists.
- **The complementary material is one of the relevance classes** (`00346`): the reader's own case puts *"complimentary
  stories or author supporting evidences"* in the least relevant group, so the evidence artefact is ranked with the
   prose and not set apart from it.
- **The keypoint list is shown on request** (`00343`, round 5, question 7) and this is what answering one of them
   runs, so the app surface is `00345`'s question rather than this task's.
- **The reference implementation is frozen** (reader, 2026-12-19), so no parity job constrains the compaction's shape.
