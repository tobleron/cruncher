# The Model Is Configured Outside the Source, and the Proximity Model Is Fetched

**Priority:** 00364
**Status:** IN_PROGRESS — 2026-12-19, **unstarted**: the file sits in the in-progress folder on the reader's instruction and no step has been worked in it yet.
**Stage:** model
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**The model and the endpoint are configured outside the source**, and a run asks the endpoint which model it holds —
with the semantic-proximity model fetched, checksum-verified and measured before the measure runs.

## Context

**Aggregated from two task files**, remarked and moved to `02_Done/` rather than edited:

- `00354_the_embedding_model_is_fetched_and_verified_before_the_measure_runs.md`
- `00357_the_model_configuration_is_an_external_file_and_the_model_is_resolved_from_the_endpoint.md`

**The reader's method, 2026-12-19:** *"Aggregate the tasks into staged with detailed checkboxes that track progress.
But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and
create newly numbered aggregated staged tasks."*

**Why these two are one task.** Both are the same question — *which model is this run using, and where did it come
from* — answered at the same point: before a run. `00357` resolves the resident model from the endpoint and takes the
name out of the source; `00354` fetches and verifies the second model the graph's proximity measure needs. One run
needs both answers, so they are measured together.

**What the audit found behind them.** `00352` measured that `crates/llm/src/lib.rs` still defaulted to a named model,
so the source carried a model name to answer with, and that the proximity measure had no task fetching or verifying a
model at all. Both gaps are named here rather than left in the audit's table.

## Progress

- [ ] **A run with nothing set names the resident model**, measured, and **the source carries no model name to answer
  with** — `00357`'s own criterion. The configuration is an external file and the model is resolved from the endpoint.
- [ ] **A cold fetch verifies the checksum and a warm one reads from cache**, both measured, and the offline case says
  what it could not reach — `00354`'s own criterion. Nothing is downloaded without the reader's yes, so the fetch is
  named before it runs.
- [ ] **The proximity measure runs on a verified model**, reported as a figure over a named book rather than as a
  claim that embeddings work.
- [ ] **One model is resident at a time** across both tasks — the endpoint is a single slot, so the two are not run
  concurrently.

## Verification

- **The source holds no model name**, checked by search rather than asserted, so the configuration cannot drift back
  into it.
- **Both fetch cases are measured**, cold and warm, and the offline case is reported rather than left silent.

## Notes

- **The reader's rule on downloads binds here**: no model or large asset is fetched without the reader's yes, and
  silence continues the work instead of blocking it.
- **`00117` (a model router for a selectable secondary) is POSTPONED** and is the next step past this one, not part
  of it — one model at a time is the standing constraint it would have to lift.
- **The stage is `model`** because both answers are given before any stage runs (`crates/llm`).

## Open questions carried forward

**8 numbered questions** stood under an *Open questions* heading in the files this task aggregated, and the move took them out of the queue — so they are named here rather than left in `02_Done/`.

| File | Questions |
| --- | --- |
| `00354` | 3 |
| `00357` | 5 |

**Several were answered by later rounds inside those files**, which is why the count is larger than the questions still standing: a file records its questions first and the reader's answers after, under a round heading. So the figure is the number of questions filed, and reading a file is what tells which are open.

**The questions are read from the files, not restated here** — `02_Done/` holds them, and a restatement would be a second copy that drifts.
