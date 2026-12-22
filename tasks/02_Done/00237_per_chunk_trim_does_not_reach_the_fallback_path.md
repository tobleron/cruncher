# The per-chunk retrieval bound does not reach the fallback path

**Priority:** 00237
**Status:** DONE (2026-12-13)
**Created:** 2026-12-13
**Owner:** Agent

**Superseded in part, 2026-12-19:** the concept graph **replaces both retrieval bounds on its own path** — the depth of
a question, measured as the count of key concept points, chunks and topics its answer needs, sets how far the graph is
traversed and how long the answer may run (`00351`, `00343` round 5). The tiers below keep governing the keyword path
until that path is retired, and the app's search route still reads the index.

## Goal

`Agents.md` states that the chunk size bound lives at retrieval — chat trims each hit to at most
`DEFAULT_TRIM_CHARS`. One of the two paths that produce hits does not trim, so a single very large chunk
can take the whole request budget and leave nothing for the other documents. Decide what the bound means
on that path, then make the document and the code say the same thing.

## Context

**The rule as written** (`Agents.md:95`): *"The size bound lives at retrieval: chat trims each hit to at
most `DEFAULT_TRIM_CHARS` (8000, `DATA_CRUNCHER_CHUNK_TRIM_CHARS` to override) keeping the best-matching
paragraphs (task 00218)."*

**What the code does** (measured 2026-12-13):

| path | where | trims? |
|---|---|---|
| scored hits | `scripts/chat/chat.py:535` — `"content": self._trim_chunk_content(cd["content"], question_words, max_paragraphs=trim_paragraphs, max_chars=trim_chars)` | yes |
| fallback hits | `scripts/chat/chat.py:570-587` — `fallback.append({… "content": entry["content"] …})` | **no** |

Two details sharpen it:

- `_trim_chunk_content` (`scripts/chat/chat.py:182`, guard at `:186`) returns the content **unchanged**
  when `len(paragraphs) < 3 or not question_words`. So even the scored path escapes the bound whenever the
  question carries no terms — which is the case the fallback exists for.
- The request-level cap does hold: `scripts/chat/chat.py:930-936` applies
  `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` (default **120 000**) and truncates with a marker, and the evidence
  loop budgets per item from `remaining` (`:1012`). So the failure is **distribution, not overflow**: a
  chunk of the size the pipeline can produce — `Agents.md:95` records the largest measured at
  **291 162 characters** — can consume the entire budget alone, and the other books in a multi-document
  question contribute nothing.

**Why it matters here rather than anywhere.** Accuracy is the objective (`Objectives.md`), and the stated
test is a needle in a haystack across a library. A query that silently drops every book but one is a
correctness question, not a performance one.

## Steps

1. Measure the failure on the live library: a question whose terms match nothing in book A but do match
   book B, over two or more documents, reporting how much of the 120 000 budget each document received.
2. Decide between:
   - **(a)** apply the trim on the fallback path too — which needs a relevance order the fallback does
     not have, so the decision is *what to keep* when nothing matches (the head of the chunk, its heading
     and meta lines, or the whole chunk);
   - **(b)** keep the fallback untrimmed and record the bound as applying to **scored** hits, stating what
     the fallback path guarantees instead.
3. Whichever way, make `Agents.md:95` and `scripts/chat/chat.py` agree, and give the fallback path a
   named constant or a documented behaviour rather than an absent one.
4. Add a test that a multi-document question returns evidence from more than one document when the
   budget is the default.

## Verification

- The measured figure from step 1 exists before and after, and the after figure shows more than one
  document in the evidence.
- `pytest tests/ -q` green; a needle-in-haystack query over two books answers from the book that holds the
  needle **and** still cites the other.
- `Agents.md:95`'s sentence matches the code path it describes (and `tests/test_docs_consistency.py`'s
  chunk-size assertions still hold — that file pins *"No chunk is split at ingest"*).

## Completion (2026-12-13)

The reader's direction reshaped the decision: the pipeline is summary-based,
so after it finishes a chapter's full text **and** its summary both exist.
The evidence for a hit is now, in order:

1. **the whole chapter**, when it fits this request's fair share of
   `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` (remaining budget ÷ remaining hits);
2. **the chapter's generated summary**, from `summaries/summary.json`
   (`_chapter_summary_map`: matched by `chunk_file`, then by title), labelled
   `[CHAPTER SUMMARY: …]` so it is never passed off as raw text;
3. **the retrieval-trimmed paragraphs** (`DEFAULT_TRIM_CHARS`, task `00218`)
   as the last resort.

Both hit paths feed this one decision: `find_relevant_chunks` now keeps
`full_content` beside the trimmed `content`, and `_fallback_chunks` does the
same, so the fallback path is bounded by the same share instead of shipping a
291k-char chunk whole. `Agents.md`'s retrieval sentence rewritten to match.

Tests (`ChapterOrSummaryEvidenceTests`, 3 new): a >8k chapter arrives whole
(tail marker present); an oversized chapter with a summary sends the summary
and neither the raw tail nor a truncation marker; a 300k-char fallback chunk
over two documents still leaves the second document's text in the evidence.

Follow-up filed as `00238`: the metadata blocks are appended **after** the
budget (measured 52 826 chars for a 20 000 budget), so the assembled
evidence can exceed it.

## Notes

- `00056` (chunk-level context trimming), `00082` (fidelity while trimming) and `00207`/`00218` (the size
  bound moving to retrieval) are the history of this rule; none of them covers the no-signal path.
- The fix is not automatically "trim everything": a 291 162-character chunk trimmed to 8 000 loses 97 % of
  the section, and the objective is accuracy. That is why this is a decision and not a quick fix.
- `DATA_CRUNCHER_CHUNK_TRIM_PARAS` and `DATA_CRUNCHER_CHUNK_TRIM_CHARS` are the two switches; both are
  read at `scripts/chat/chat.py:419-420` and neither is documented in `README.md`.
