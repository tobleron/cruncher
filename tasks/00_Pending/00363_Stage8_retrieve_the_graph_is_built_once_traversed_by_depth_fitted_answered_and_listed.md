# The Graph Is Built Once, Traversed by Depth, Fitted, Answered and Listed

**Priority:** 00363
**Status:** IN_PROGRESS — 2026-12-19, **unstarted**: the file sits in the in-progress folder on the reader's instruction and no step has been worked in it yet.
**Stage:** retrieve
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**One graph per book, built during processing and traversed at query time** — every answer names its pages, the depth
of a question sets how far it goes and how long it runs, the chunks fit the window, a question with no route is still
answered and marked, and the key concept list is the reader's to explore.

## Context

**Aggregated from five task files**, remarked and moved to `02_Done/` rather than edited:

- `00343_the_concept_topic_graph_is_built_once_and_traversed_at_query_time.md`
- `00349_the_chunks_are_compacted_to_fit_the_context_window_available.md`
- `00351_the_depth_of_a_question_sets_the_traversal_and_the_output_length.md`
- `00353_the_key_concept_list_is_unbounded_and_shown_on_request.md`
- `00355_a_question_with_no_path_is_answered_and_the_improvisation_is_marked.md`

**The reader's method, 2026-12-19:** *"Aggregate the tasks into staged with detailed checkboxes that track progress.
But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and
create newly numbered aggregated staged tasks."*

**Why these five are one task.** They are one mechanism read at five points: the graph is built (`00343`), its depth
sets the traversal (`00351`), the chunks it names are fitted to the window (`00349`), a question it cannot route is
answered anyway (`00355`), and its concept points are the list the reader explores (`00353`). Splitting them would
leave four tasks each measuring a different part of the same traversal.

**The standing bounds this does not replace.** The keyword path keeps its own two bounds — the whole chapter inside
the request's fair share of `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`, else the chapter's summary, else the best-matching
paragraphs trimmed to `DEFAULT_TRIM_CHARS` — and the graph replaces both **on its own path** only (`00351`,
`00343`, round 5). `CRUNCHER_REQUIREMENTS.txt` §3 holds that rule.

## Progress

- [ ] **Every answer names its pages** — `00343`'s own criterion, against the bar the objective already states: *an
  answer that cannot name the page it came from* is not an answer. Built during processing, before the first chat.
- [ ] **A concept point with seven connected chunks returns a whole answer with every chunk cited**, and the fit is
  **measured, not asserted** — `00349`'s own criterion, against the context window actually available.
- [ ] **A yes-or-no question runs in a smaller budget than an explanation**, measured, and both answers are correct —
  `00351`'s own criterion. The same measure sets the traversal depth and the answer length.
- [ ] **Every such answer says where the improvisation happened** — `00355`'s own criterion, measured over a question
  set that includes questions the graph has no route for.
- [ ] **The count varies with the book**, measured on a short book and a long one — `00353`'s own criterion. The
  reader's own point is that a fixed count of 100 is the wrong shape; the list is unbounded and shown on request.
- [ ] **The five are measured on the same books in one pass**, so the figures come from one graph rather than five
  runs that could build different ones.

## Verification

- **Every figure is a measured number over a named book**, reported rather than rounded into a claim.
- **The keyword path still obeys its own bounds** after the graph path lands, so the two paths do not silently share
  one bound — the count is reported per path.

## Notes

- **`00340` is cancelled** and `00350` names it as its predecessor, which is the rule applied to a cancellation rather
  than a reversal; the mindmap is `00365`, not this task.
- **Topics are not carried by the re-cut** (`00360`), and no live entry has any to lose — measured over the five
  entries that hold chapters, none carries a `topics` key.
- **The graph's cost is shown before the run** by `00356`, folded into `00365`, so the estimate and the traversal are
  measured together.

## Open questions carried forward

**22 numbered questions** stood under an *Open questions* heading in the files this task aggregated, and the move took them out of the queue — so they are named here rather than left in `02_Done/`.

| File | Questions |
| --- | --- |
| `00343` | 8 |
| `00349` | 4 |
| `00351` | 4 |
| `00353` | 3 |
| `00355` | 3 |

**Several were answered by later rounds inside those files**, which is why the count is larger than the questions still standing: a file records its questions first and the reader's answers after, under a round heading. So the figure is the number of questions filed, and reading a file is what tells which are open.

**The questions are read from the files, not restated here** — `02_Done/` holds them, and a restatement would be a second copy that drifts.
