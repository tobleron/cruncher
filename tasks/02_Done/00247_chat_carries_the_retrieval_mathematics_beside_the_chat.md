# Chat carries the retrieval mathematics beside the chat

**Priority:** 00247
**Status:** DONE
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Split `scripts/chat/chat.py` (1 634 lines) so the retrieval and evidence code has its own module, leaving
`DocumentChat` to orchestrate.

## Context

Filed by recurring `00001` on 2026-12-13 over the round that closed on `round-2`.

`DocumentChat` is **1 259 lines and 37 methods**, and the file carries **14 module-level functions beside
it** that are already free functions — `_parse_chapter_token`, `_result_key`, `_reciprocal_rank_fusion`,
`_ensure_one_per_document`, `_fit_summary_evidence`, `_requires_raw_evidence`,
`_hybrid_raw_with_summary_orientation`, `_conversation_terms`, `_resolve_query`, `_is_ambiguous_followup`,
`_filter_history`, `_unit_vector`, `_minmax`, `complete_with_retry` — roughly 190 lines with no class state
in any of them.

Inside the class the concerns are: scoring and ranking (`find_relevant_chunks` 161 lines, `_semantic_scores`,
`_cached_chunk`, `_fallback_chunks`), evidence shaping (`_prepare_summary_payload` 163,
`prepare_question_payload` 172, `_fit_summary_evidence`, `_chapter_summary_map`), metadata and citation
(`_book_metadata` 101, `_summary_pages`, `_summary_page_range`, `_is_page_count_question`), the post-summary
modes (`modes_available`, `keypoints_index`, `concise_summary`, `deep_dive`) and the CLI
(`interactive_chat`, `list_chunks`, `list_documents`, `display_relevant_chunks`).

`scripts/chat/` already holds `budget.py`, `modes.py` and `chat.py`, so the folder is the documented shape —
`AGENTS.md` → *Engineering Awareness* names `chat/` as a helper module with its own tests.

## Steps

1. Move the free functions into `scripts/chat/retrieval.py` (the ranking and fusion maths) and
   `scripts/chat/evidence.py` (the payload shaping), leaving the ones the class calls in place only if they
   touch its state. Update the one external importer: `tests/test_chat.py:636` imports `_resolve_query` from
   `scripts.chat.chat`.
2. Move `_book_metadata` and the page-range helpers into `scripts/chat/citation.py`, since they are the
   code that turns an archive into a citation.
3. Keep `DocumentChat` as the orchestrator: index loading, scoring, and the two payload paths.
4. Re-run the chat tests and `scripts/processing/capture_oracle.py`'s retrieval over one book, and diff the
   top-5 hits against `output/oracle/<entry>/hits.json` — the Phase 0 capture is the acceptance test.

## Verification

- The top-5 hits per question are unchanged against `output/oracle/` for the books already captured.
- `tests/test_chat.py`, `tests/test_bm25_search.py` and `tests/test_context_mode_honesty.py` pass.
- `chat.py` is under the ~600-line bound `00001` audits against.

## Notes

- `00244` Phase 4 is "search and chat — same top-k chunks for the fixed question set", so this split lands
  before Phase 4 rather than being redone inside it.
- `complete_with_retry` is shared with `00246` step 3 (the three LLM transports); whichever task lands first
  owns it, and the other imports rather than re-writing it.
## Completion (2026-12-14)

**What was done.** `chat.py` **1 634 → 595**, under the ~600-line bound, with five modules beside it:

- `retrieval.py` (396) — the 14 free functions the audit named (`parse_chapter_token`, `result_key`,
  `reciprocal_rank_fusion`, `ensure_one_per_document`, `conversation_terms`, `resolve_query`,
  `is_ambiguous_followup`, `minmax`, `unit_vector`) plus the retrieval budget (`split_chunk_paragraphs`,
  `trim_chunk_content`, the `DEFAULT_TRIM_*` and `BONUS_*` constants), and the per-candidate arithmetic
  lifted out of `find_relevant_chunks` as `question_signals` / `ScoringPlan` / `score_chunk`.
  `QUESTION_STOPWORDS` is defined here — `chat.py` and the follow-up resolver both read it — so the
  dependency runs one way and there is no cycle to break.
- `evidence.py` (489) — `_prepare_summary_payload` (163 lines) and `prepare_question_payload` (172) as
  `prepare_summary_payload(chat, …)` / `prepare_question_payload(chat, …)`, with `requires_raw_evidence`,
  `fit_summary_evidence`, `hybrid_orientation`, `chapter_summary_map` and `structure_notes`. The message
  assembly was duplicated in both payload paths and is now one `assemble_messages`; `CHAT_HISTORY_LIMIT`
  and `OUTPUT_CONTRACT` are defined here and re-exported by `chat.py`, which is what `modes.py` and the
  retired web app import.
- `citation.py` (235) — `book_metadata`, `page_count_payload`, `is_page_count_question`,
  `summary_page_range`, `summary_pages`, and `read_map` / `read_summary`.
- `cli.py` (165) — `main`, the REPL and the three printers. `chat.py` keeps `main()` and the `__main__`
  guard, because `scripts/crunche.sh` invokes `scripts/chat/chat.py` directly; the engine class is passed
  in, since running that file puts `scripts/chat/` first on `sys.path` and `import chat` then resolves to
  `chat.py`, not to the package.
- `llm.py` (79) — `complete_with_retry`, so `00246` step 3 has one home for the transport.

`DocumentChat` keeps index loading and the chunk cache, `_semantic_scores`, the greeting and persona
handling, the mode wrappers, `answer_question` and the two payload paths as thin delegations onto the
modules — the same shape the moved code already had through `_hybrid_raw_with_summary_orientation`.
Dead locals went with the code they sat in: the unused `chapter_number` closure, `map_entries` and
`n_docs` in `find_relevant_chunks`, and four unused imports (`math`, `datetime`, `List`, `Tuple`).

**Beyond the four steps.** `answer_question` had its own three-attempt `urlopen` retry loop beside
`complete_with_retry`; it now calls the shared transport (the Notes above give this task ownership), which
removes ~30 lines. Two behaviours moved with it: backoff is `min(2 ** attempt * 0.5, 8)` instead of
`2 ** attempt`, and the transient set is `429` or any `5xx` instead of `{429, 500, 502, 503, 504}`. The
exception stays a `RuntimeError` naming the base URL.

**Test seams that moved.** The tests import three names that left `scripts.chat.chat`, and they were
repointed rather than left behind as aliases: `requires_raw_evidence` from `scripts.chat.evidence`,
`resolve_query` and `parse_chapter_token` from `scripts.chat.retrieval`. Ten `urlopen` patch targets moved
from `scripts.chat.chat` to `scripts.chat.llm` — the module that makes the request now (`tests/test_chat.py`
nine, `legacy/web_app/tests/test_webserver.py` one). `HAS_SEMANTIC` and `SentenceTransformer` stayed in
`scripts.chat.chat` because `_semantic_scores` stayed there, so those patches needed no change.
Instance methods keep working: `chat._book_metadata(...)`, `chat._page_count_payload(...)`,
`chat._prepare_summary_payload(...)` and `DocumentChat._is_page_count_question(...)` delegate.

**Line counts.** `chat.py` **1 634 → 595**; `retrieval.py` 396, `evidence.py` 489, `citation.py` 235,
`cli.py` 165, `llm.py` 79. `budget.py` (181) and `modes.py` (138) were untouched.

**How to verify.**

- `pytest tests/test_chat.py tests/test_bm25_search.py tests/test_context_mode_honesty.py
  tests/test_page_metadata.py -q` → **60 passed**, the same 60 as before the split.
- `pytest tests -q` → **281 passed, 23 skipped, 1 failed**: `tests/e2e/test_e2e_compressed_archive.py::test_llm_chat_modes_against_compressed_archive`, the LLM-bound 1200 s timeout the repo has carried since December (task 0104's note, `sessions/history/2026-12-10_repo-analysis.md`). Re-run alone it fails the same way: `subprocess.TimeoutExpired` on the `crunch.py … --summarize --compress` step, before any chat code runs — the summarising pass is the LLM-bound part, and `_summary_md`, `modes.concise_summary` and `complete` are unchanged by the split. The non-e2e suite on its own: **270 passed**.
- Retrieval parity, all 13 captured books rather than one: `.tmp/parity_00247/parity.py` calls
  `capture_oracle.capture_hits` against each live entry and diffs top-5 hits against
  `output/oracle/<entry>/hits.json` question by question — **13 entries × 20 questions, 0 differences**
  on file, order, score and content hash, and byte-identical to a run taken before the split. No EPUB
  entry exists under `archive/`, so that leg of the acceptance test had nothing to reach.
- `python scripts/chat/chat.py --list` and `… <entry>` both work from the project root.
- `README.md` names the `chat/` modules; `GLOSSARY.md` gained a *retrieval* row.
