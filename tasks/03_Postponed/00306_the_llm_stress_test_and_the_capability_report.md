# The LLM Is Stress-Tested, and the Device Gets a Report

**Priority:** 00306
**Status:** POSTPONED
**Stage:** model
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Every model Cruncher uses is tested and tuned to what this hardware can actually do, and the run ends with a
verdict: is this device able to run Cruncher in its optimal form, and if not, which external API stands in.

## Context

The reader, 2026-12-15: *"Cruncher needs to have a mechanism by which it tests and fine tunes every LLM used by
it to the best of the hardware's capability and then give the final report whether after the stress testing the
device of capable of using cruncher in its perfectly optimal form or not, and if NOT then alternatives of using
EXTERNAL apis should be offered."*

What is measured today, and why it is not enough:

- The endpoint is `http://localhost:8080/v1`, **one slot**, `n_ctx` **131 072**, resident model
  `Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q6_K_P`. `/Users/r2/Desktop/Local_AI/models` holds **37 GB** and
  **six** models, so the test costs no download.
- Measured 2026-12-15 against the resident model: a **title** request — 114 prompt / 7 completion tokens —
  returns in **0.35–0.86 s** and names the section correctly, three runs for run. A **grouping** request over 30
  pages — **27 000 prompt tokens** — takes **96.5 s** and returns **nothing** at a 512-token budget, the whole
  budget going before any text came out.
- So one endpoint is 0.4 s for one job and 96 s for another, and the second job's answer depends on a budget
  nobody chose. **Nothing in the pipeline records either figure**, which is the gap this task closes.

## Steps

1. **Define what "optimal" means** — a threshold per leg: a chunk title, a section summary, a polished chapter, a
   figure's caption. The thresholds are the pipeline's own budgets (`DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`, the 300 s
   summarise timeout), not new ones invented for the test.
2. **Stress-test each model against each threshold** — prompt-processing throughput, time to first token, and
   whether the model answers inside the budget at all. The 512-token silence is the case the test exists for.
3. **Tune per model** — sampling parameters, budget and prompt shape, so the report says what was *changed* and
   not only what failed.
4. **Give the verdict** — the device passes, passes with a named leg degraded, or fails; every named leg says
   which.
5. **Offer the external alternatives** — for each leg the device fails, the API that would carry it, with the
   cost beside it.

## Verification

- A report naming every model on disk, every leg, and the verdict per leg, with the figures **measured rather
  than assumed** — the standard `00286` and `00287` were held to.
- The alternatives offered for each failing leg, and the reader's choice recorded beside them.

## Notes

- **Six models are already on disk**, and two of them are the fast candidates: **LFM2.5-8B-A1B** (a 1B-active
  MoE, built for latency) and **granite-4.0-h-micro** (a hybrid-Mamba micro model). Alongside them:
  Spark-X2.6-4B, Nemotron-3.5-Bolt-E4B, Holo-3.1-4B and the resident Gemma-4-E4B.
- **One model at a time** — the server has a single slot, so the test swaps and reports per model, which is also
  why the figures cannot be taken in parallel.
- Related: `00117` (the model router for selectable secondary models) and `00304` (the model passes are a
  sequence with evictions).
