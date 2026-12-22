> **Historical record — superseded 2026-12-13.** This session document predates the
> `sessions/` system (`sessions/_Sessions.md`). It is preserved verbatim below as a
> record of what was verified on 2026-12-10; its folder names, counts and branch
> state are **not** current instructions. Living state: `AGENTS.md`, `tasks/`,
> `git log`.

---

# Session — repo analysis (2026-12-10)

> Was a stub pointer ("current state lives in `README.md`, `tasks/` and `git log`"). It now holds the
> 2026-12-10 full-repo analysis. Live state still lives in `README.md`, `tasks/` and `git log`; this
> file records what was verified and what the findings became.

## Method

Three parallel deep reads (ingest pipeline / HTTP+chat / tests-CI-docs), plus direct verification of
the working tree, the test suite, and the archive layout. Every finding below was either run, hashed,
or read at a `file:line` — none is inferred from documentation alone.

## What was verified

- **Tests: green.** `portable_tools/venv_data_cruncher/bin/python -I -m pytest tests/ -q` →
  **253 passed, 26 skipped, 18.5s**, 279 collected, 0 load errors. Python 3.14.9 in the venv.
- **Task backlog: exhausted** before this session — `tasks/000_to_do/` 0, `tasks/001_in_progress/` 0,
  `tasks/002_done/` 99, `tasks/postponed/` 1. This session refilled `000_to_do/` with 16 tasks.
- **Task prefixes normalized to 4 digits.** All 100 pre-existing files (`0001_`…`0099_`, `0064_` in
  `postponed/`) plus the new backlog (`0100_`…`0115_`) now share one width, so `ls`/`sort` order
  matches priority order. `_Tasks.md` and `Agents.md` were updated to match, including the sorting
  rule, `postponed/`, and a `POSTPONED` status.
- **Git:** branch `fix/chat-retrieval-fallback` at `d79d7359`; `main` at `df6be7f1`. **30,131 pending
  deletions**, all under `archive/`.
- **CLI:** `--help`, `--list-archives` (46), `--migrate-cksum all --dry-run` (45 planned, **1 error**),
  `--verify-archive`, `--build-index --dry-run`, `--cleanup-superseded --dry-run` (45 groups,
  0 duplicates), `--quality-report` (45 valid / **1 invalid**) all execute.

## Repo shape

4.8 GB on disk; 259 MB `.git`; **60,558 tracked files of which 60,223 are `archive/` data (99.5%)**;
~16k LOC of Python across 23 scripts and 49 test files. `input/` is 1.3 GB and `documents/` is empty.

Two halves, no shared framework:

| Half | Code | Notes |
|---|---|---|
| Ingest pipeline | `scripts/processing/crunch.py` (2509 LOC, class `DataCruncher`) | Linear `process_document` (:1576); 17 CLI flags (:2293-2320); everything else in scope is a standalone CLI or helper library, none on the pipeline path |
| HTTP + chat | `scripts/webserver.py` (1886 LOC), `scripts/chat/chat.py` (1482) | stdlib `ThreadingHTTPServer`, `if/elif` routing chains, process-global state under `RLock`; frontend is one 1240-line `templates/page.html` |

## Working-tree state (the undecided item)

The 30,131 deletions are the **supersession dedupe**: 52 duplicate archive entries moved into
`archive/_superseded/` (1.5 GB, checksum-keyed dirs with `supersession.json`). HEAD tracks 99 archive
directories; the disk has 48. `_superseded` is **not** in `.gitignore`, so `git add -A` would commit
1.5 GB of moved content. This is the largest open decision in the repo → task **0107**.

Also: `original.*` files are **not tracked** (`*.pdf` is ignored, 0 tracked `original.`), so the
documented `sha256sum -c cksum` verification only works where the files exist locally.

## Archive reality vs. documentation

- 48 live entries; 44 have `integrity.json`; **zero have `search_index.json`**.
- Indexes actually live in `output/<doc>_index.json` (97 files). Chat's fallback reads
  `output/<doc>_search_index.json` (`chat.py:229`) — a **third** name. Docs (`Agents.md:114`,
  `README.md:148`) say the archive entry. → task **0108**.
- The LZMA variant (`payload.lzma` + `manifest.json`, `compressed_store.py:49,131,138,199`) is
  implemented but **no entry on disk uses it**.
- Three conflicting layouts are documented (`README.md:96-107`, `Agents.md:34-46`,
  `archive/_templates/README.md` → `analysis.json`, never written); the code matches none.
- `_forced_<timestamp>` is produced by **no current code** (only a comment at `crunch.py:1768` and a
  reader at `webserver.py:964`), yet 15 live directories use it — legacy naming the server still honours.
- One broken entry: `archive/David_Icke_Children_of_the_Matrix/` — bare 64-hex `cksum` with no
  filename → `parse_cksum` (`crunch.py:85`) returns `None` → permanently invalid, excluded from
  `--cleanup-superseded`, and duplicating the checksum of the live `…_f628a7693aac3a12` entry. It also
  uses a third layout (`pdf_chunks/` + `summaries/`, no `chunks/`). → task **0106**.

## Findings, ranked

| # | Where | Issue | Task |
|---|---|---|---|
| 1 | `crunch.py:2443` | `--process-dir` with ≥2 files → `PicklingError: Can't pickle local object`; batch parallelism unreachable | 0100 |
| 2 | `webserver.py:1686`, `chat.py:1081` | `keypoints_index(…, history=…)` on a wrapper that drops `history` → **every** key-points request raises `TypeError`, uncaught; frontend always sends it (`page.html:732`) | 0101 |
| 3 | `chat.py:1369` | `_hybrid_raw_with_summary_orientation` body is `return None`; `context_mode: "raw-chunk-hybrid"` (:1037) is a label with no implementation | 0102 |
| 4 | `crunch.py:1329`, `:1594` | OCR cache leaks across documents: `cache_key` reads `getattr(self,"_current_checksum","")`, never assigned; `_ocr_cache` not reset per document | 0103 |
| 5 | `webserver.py:465` | `summary_too_big_for_chat` reads `ROOT/"archive"/name` directly instead of `chat._archive_path(name)`, bypassing `resolve_archive` — compressed entries gated wrongly while chat resolves them | 0104 |
| 6 | `crunch.py:1762` | `if self.archive_dir.exists() or self.archive_dir.mkdir(...)` — `mkdir` returns `None`, so `dest` is undefined at `:1778` when the dir is missing | 0105 |
| 7 | archive data | Broken/duplicate entries, `--migrate-cksum` never applied | 0106 |
| 8 | working tree | `_superseded` 1.5 GB untracked + 30,131 pending deletions | 0107 |
| 9 | docs vs code | Search-index location, three archive layouts, `$PROJECT_DIR` never exported, `documents/` documented but empty (`setup_symlinks` imported at `crunch.py:36`, never called) | 0108, 0112 |
| 10 | `ci.yml:21` | `node --check page.html \|\| true` — `.html` is not JS and `\|\| true` makes it unconditionally green; 935-line frontend has zero verified syntax checking; task 0091 acceptance unmet | 0109 |
| 11 | `webserver.py:1715`, `:162`, `:68` | `_client_disconnected` set but never read (SSE keeps generating after abort); `_save_sessions()` called outside the lock at six sites with a fixed tmp filename; `_save_jobs` swallows all errors | 0110 |
| 12 | `requirements.txt` | 9 unused pins; `pymupdf_layout==2.0` has no importable top-level module; `sentence_transformers` unpinned → semantic search off in CI while `tests/test_chat.py:382` asserts it | 0111 |
| 13 | code hygiene | 8 uncalled `utils.py` helpers; 4 copies of the venv shim; 3 DOCX readers; `editorial.py:38` imports `normalize_title` from `crunch` though it lives in `utils.py:141`; 48 exception handlers in `crunch.py`, 19 in `webserver.py` | 0112 |
| 14 | `crunche.sh:180`, `:96-113`; `test_web.sh:52-78` | Undefined `$VENV_PY`/`$VENV` print a bogus hint after every success; `shift` inside `for arg in "$@"` with unquoted `$OUTPUT`; `--titles` branch unreachable and becomes the port | 0113 |
| 15 | `tasks/` | Duplicate `0039` prefix; gap at `0064`; `postponed/` documented nowhere; prefix width — **normalized 2026-12-10**, remainder is documentation | 0114 |
| 16 | `page.html:1065`, `webserver.py:1489` | Chat history scraped back out of rendered DOM (`innerText.split('\nSources')[0]`); `/api/context-estimate` passes an empty question, so it measures fallback front-matter | 0115 |

## Retrieval path (for orientation)

Question → `prepare_question_payload` (`chat.py:927`) → page-count shortcut, else summary injection,
else per-chunk BM25 (`bm25_score`, :444) with inherited-term weighting (:435), title cap 6.0 (:450),
optional cosine (:312, **off by default**) → trimming (:161) → relevance floor `max(1.0, top×0.5)`
(:507) → RRF fusion `k=60` (:946). No index → lazy in-memory rebuild with a 30s negative cache (:260).
Nothing found → `_fallback_chunks` (:521), opening chunks tagged `match: "fallback"`. Budget is
**characters, not tokens** (`DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`, default 120000, :969-985); `budget.py`
gates but never builds the prompt.

## Outcome of 2026-12-10 (session closed)

Findings **1–9** (tasks `0100`–`0108`) are all implemented, verified and committed — nine
commits from `07b4e36a` through `28b43424`; every one is in `tasks/002_done/` with a completion
note. Highlights:

- **0100:** `--process-dir` parallelism fixed (module-level worker); sequential batch no longer dies on one broken PDF.
- **0101–0105:** key-points `TypeError`, hybrid-mode stub decision, OCR cache leak, one archive resolver for the webserver gate, unconditional archive mkdir.
- **0106:** bare-digest `cksum` migration (`_BARE_DIGEST_RE`), `--cleanup-superseded` dry-run inversion fixed; legacy duplicate entry dropped (decision: Drop).
- **0107:** 30,131 supersession deletions landed; `archive/_superseded/` pruned (decision: Prune) and gitignored; `archive/` 2.9 GB → 1.4 GB.
- **0108:** 45 BM25 `search_index.json` built (`--build-index all`), 1.8 GB gitignored; integrity tolerates a rebuildable-but-absent artefact (`REBUILDABLE_ARCHIVE_FILES`, `crunch.py:75`); README/Agents/templates rewritten from `ls archive/<entry>/`; suite **269 passed**.

Known carry-over: the e2e suite still has `test_llm_chat_modes_against_compressed_archive` timing out at 1200 s (recorded in 0104's note).

## Next session

Backlog is `tasks/000_to_do/` **0109–0117** (9 tasks), starting with `0109_ci_frontend_syntax_check`: CI frontend syntax check, then webserver SSE/persistence reliability (0110), dependency hygiene (0111), dead-code and duplication sweep (0112), shell helper bugs (0113), task-system hygiene (0114), frontend history and context estimate (0115), the model router for a selectable secondary endpoint (0116), `--prune-superseded` CLI (0117). Per `tasks/_Tasks.md`, commit a pre-task checkpoint, move the lowest-numbered task to `tasks/001_in_progress/` and set status `IN_PROGRESS` before starting.