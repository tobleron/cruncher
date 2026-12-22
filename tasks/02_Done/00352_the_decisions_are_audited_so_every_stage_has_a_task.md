# The Decisions Are Audited So Every Stage Has a Task

**Priority:** 00352
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00370`. TO_DO — 2026-12-19, on the
  reader's instruction: *"for every stage of the decisions there is a task that represents it to be
  sure we complete the project in stages perfectly and successfuly with measrurable criteria."*
**Aggregated into:** `00370_project_the_project_is_run_and_its_decisions_are_audited.md` (`00370`), 2026-12-19 — the work continues there and this file is the record of the move.
**Superseded:** 2026-12-20 — the contents route this file's work landed, which moved an entry's page number into a comment (`- <title> // page <page>`), is superseded, on the reader's *"Why the backslashes?"*. `//` opens a comment only at the **start** of a line, so mid-line it prints and the reader reads the marker as text. Measured on the carried entry: **19** of the **43** contents entries took that arm and **24** already linked to a chapter the book carries.

**Superseded again, same day:** the repair above put the page back into the visible line (`- <title> — <page>`), which reversed this file's own instruction that the number leave the text and live in metadata — and the reader filed it twice: *"Momentum 37 is still the same as well"*. The number now leaves the line for an entry nothing carries, because a page has nowhere to be invisible unless the entry links to something, and `map.yaml` already carries every entry's page range and printed folio while the derived copy keeps `- <title> — <page>` for the model. Measured after the re-cut: **0** entries print a page number, **24** link. What is left is the match, which stops at chapter titles — **48** of the **85** entries would match a heading at any level against **24** linking today, and section anchors do not exist yet, so widening it is the next stage and not a repair.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** project
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**Every decision the reader has made has a task carrying it, with a criterion that can be measured** — so the project
finishes in stages, and a stage is not closed by assertion.

## Context

**The reader answered 20 questions over five rounds**, on 2026-12-19, and the answers landed in `00343`, `00346`
through `00351`. This task is the audit that walks them against the queue and names what was uncovered.

**Those fourteen files were aggregated on 2026-12-19**, on the reader's instruction: *"Aggregate the tasks into staged
with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they
have been aggregated and move to done and create newly numbered aggregated staged tasks."* They are remarked and moved
to `02_Done/` — not edited — and the work now sits in **five** staged tasks: `00011` (extract), `00012` (structure),
`00013` (retrieve), `00014` (model), `00015` (app). The nine page-level readings are swept separately in `00016`.

**What the audit found, measured 2026-12-19.** Eight stages had no task:

| Decision | What was missing | Filed as |
| --- | --- | --- |
| The keypoint list is upgraded, unbounded, shown on request | No task; `00294` is DONE holding the retired count | `00353` |
| Embeddings measure semantic proximity | Named in `00343`, but no task fetches or verifies a model | `00354` |
| A question with no path is answered from summaries plus the model's knowledge, **marked** | No task | `00355` |
| The graph's share is named in the job estimate before the run | `00345` is POSTPONED and owned no stage | `00356` |
| The model is one model, resolved from the endpoint | **`crates/llm/src/lib.rs:118` still defaults to `"granite"`** | `00357` |
| The language is detected over the whole document; the Arabic pair is excluded | `00285` is DONE at the script-count level, and no entry records a language | `00358` |
| A superseded rule names what replaced it | No gate — and the drift already measured is one stale figure standing in three documents | this task |
| A disagreement between the two editions is resolved by vision against the original page | The rule stood in the requirements file and no task carried it — `00335` is a different use of the same capability | `00359` |

**The gate this task owns.** A decision that reverses a standing rule lands in **two** places and both are checked: the
living document states the rule as it now stands, and the superseded task names its successor in its own file. Done in
this session for `00237`, `00294`, `00311`, `00345`, and for four living documents
(`CRUNCHER_REQUIREMENTS.txt` §1 and §2, `Objectives.md`, `AGENTS.md`, `README.md`).

**Why a gate is needed and not a promise.** The same drift was measured twice in one day: the equality figure
*"1 197 323 on both sides"* stood in `README.md`, `AGENTS.md` and a task file while the measurement gave different
numbers, and `AGENTS.md` claimed **31** frontend modules where the tree carried **32** — the second caught by
`tests/test_docs_consistency.py`, the first by a reading.

## Steps

1. **Walk every decision against `tasks/`** and name the ones with no task — the table above, re-run rather than trusted.
2. **File each uncovered stage** with a criterion that can be measured, not an intention.
3. **Assert what a count can carry** in `tests/test_docs_consistency.py`, and leave the prose rules to the recurring
   audit `00006`, which checks that the records say what the code does.
4. **Re-run the audit at the close of the round** and report the number of decisions without a task — zero, or named.

## Verification

- **Every decision has a task**, measured by repeating the walk and reporting the count of uncovered stages.
- **Every task names a criterion that can be measured**, on the reader's standing rule that a claim about the finished
  edition is measured on a book and not asserted.
- **A superseded rule appears once**: the four superseded tasks name their successor and the living documents state the
  rule as it stands, so a fresh session reads one statement rather than two.

## Open questions for the reader

1. **Does the check live in the suite or in the recurring audit?** A count can be asserted in the consistency suite; a
   prose rule needs a reading, and the suite cannot read prose.
2. **Does the audit run per round or per decision batch?** The round close is when `00001`/`00002`/`00006` run.

## Notes

- **The reader's rule, corrected the same day:** *a task per stage* — a feature or a stage of a decision. A **defect is
  troubleshooting and not a task**: *"this is normal troubleshooting not feature requests that deserve tasks."* The
  earlier *a task per defect* is superseded, and the rule is now in `tasks/_Tasks.md` → *Creating a Task*, step 4.
- **A cancelled task gets the same treatment as a superseded one** — `00340` is cancelled and `00350` names it as its
  predecessor, which is the rule applied to a cancellation rather than a reversal.
