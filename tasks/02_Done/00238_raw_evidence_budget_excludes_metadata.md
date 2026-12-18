# The raw evidence budget does not count the metadata blocks it appends

**Priority:** 00238
**Status:** DONE (2026-12-13)
**Created:** 2026-12-13
**Owner:** Agent

## Goal

`prepare_question_payload`'s raw path keeps the ranked excerpts inside
`DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`, but then appends per-document metadata
blocks and (on the hybrid path) a summary-orientation block *after* the
budget has been spent. Decide whether the budget covers the whole assembled
evidence, then make the code and `Agents.md` agree.

## Context

Measured 2026-12-13 (task 00237's follow-up probe): two documents, one with a
79-chapter `map.yaml`/`summary_map`, budget 20 000 →
**assembled `context_evidence` = 52 826 chars (2.6× the budget)**,
`context_mode: raw-chunk-fallback`. The metadata blocks
(`[RAW-CHUNK DOCUMENT METADATA …]` + JSON chapter map) are the bulk; the
orientation block adds up to another `max_chat_chars // 4` on the hybrid path.
The request is then cut by whatever the endpoint's real window is, not by
the stated budget.

## Steps

1. Measure the overflow on the live library at the default budget (120 000).
2. Decide: (a) reserve the metadata/orientation size out of the budget before
   the excerpt loop, (b) cap the metadata blocks (e.g. chapter map only when
   it fits, summary map scaled), or (c) document that the budget governs
   excerpts only.
3. Implement the decision and give the metadata allowance a named constant.
4. Test: the assembled `context_evidence` is bounded by the budget (plus a
   stated allowance) for a document with many chapters.

## Verification

- The measured figure from step 1 exists before and after; after, the
  assembled evidence is within the stated bound at the default budget.
- The existing summary-path budget test still holds.
- `Agents.md`'s retrieval sentence describes what the code does.

## Resolution (2026-12-13) — decision (a), reserve, with a cap

`prepare_question_payload` now builds the orientation block, the metadata
blocks and the fallback note **before** the excerpt loop and reserves their
measured size (`_overhead()`), so `evidence_budget = max_chat_chars - overhead`
(floor 1,000). If metadata alone would exceed half the budget it is capped per
document with an explicit `[... metadata truncated to fit chat context budget ...]`
marker, so excerpts always keep the other half.

Measured (same fixture as the Context above): budget 20 000 → **52 826 before,
6 734 after**; budget 120 000 → 52 826, within budget either way. Regression
test `RawEvidenceBudgetTests` asserts the assembled evidence fits the budget.

## Notes

- Found while landing `00237` (whole chapter → summary → trim); the excerpt
  loop there is now budgeted, which made the uncounted metadata visible.
- `_fit_summary_evidence` already bounds the summary path; this is the raw
  path's counterpart.
