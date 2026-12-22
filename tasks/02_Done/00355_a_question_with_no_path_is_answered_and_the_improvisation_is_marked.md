# A Question With No Path Is Answered And The Improvisation Is Marked

**Priority:** 00355
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00363`. 2026-12-19, filed by the audit `00352`: the decision had no task.
**Stage:** retrieve
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00363_Stage8_retrieve_the_graph_is_built_once_traversed_by_depth_fitted_answered_and_listed.md` (`00363`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**When the graph finds no route for a question, the answer still comes** — from the book summary or the summaries of
the chunks involved, plus the model's own knowledge — and **the part that is the model's is named as the model's**
rather than passed off as the book's.

## Context

**The reader, 2026-12-19:**

> *"Internal only but for questions that do not find a path to traverse on the graph cruncher will be fed with the book
> summary OR the intendet part summaries of the chunks involved PLUS an improvised answer from internal model knowledge
> but then it should be very clear by cruncher where the improvisation happened."*

**The rule this completes.** `Objectives.md` → *What "restored" means* 7 says *"nothing substitutes a programmatic
stand-in for a summary or an answer"*, and the clause added on 2026-12-19 states the case this task owns: where the
book carries no path, the answer says so. The discipline is the objective's own — *"a derived page is marked as derived
rather than passed off as clean."*

**The order the reader gave, and it is a priority and not a menu.** The book summary first, then the summaries of the
chunks involved, then the model's own knowledge — and the third is the one that has to say it is the model's.

**What exists.** `00346` stores the supporting material and searches it; `00343` is the graph whose traversal finds the
path or does not; the summaries are one request per chapter, 300 s, no retry, no resume (`00215`), so an entry with
summaries and one without are different runs.

## Steps

1. **Detect the no-path case** — the traversal returns nothing, and that is a state and not an error.
2. **Feed the summaries in the reader's order**, the book's first and the chunks' when the book's do not cover it.
3. **Mark the improvisation** in the answer, so the reader can see which sentences came from the model and which from
   the book.
4. **Measure it** — the number of answers on a book that relied on it, reported rather than assumed to be rare.

## Verification

- **Every such answer says where the improvisation happened**, measured over a question set that includes questions the
  book cannot answer.
- **The count is reported**, and a book whose graph covers the questions shows a smaller count than one it does not.
- **The pages named are the book's own** wherever the summaries carry them, on the objective's bar that an answer which
  cannot name its page is not evidence.

## Open questions for the reader

1. **Is the mark a line in the answer, a badge in the app, or both?** (`00345` owns the surface.)
2. **Does an improvised answer cite pages at all**, or is it marked as unplaced?
3. **Can the reader ask for the improvised part separately**, so a grounded answer and the model's own view are not
   fused?

## Notes

- **The graph is upstream** — a path is found or not found by `00343`, so this lands after it.
- **The marked cut in `00351` is the same discipline** applied to an answer that ran out of budget: both are cases where
  the reader is told what the pipeline did rather than shown a clean result.
