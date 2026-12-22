# Two web apps ship in the repo — decide which one is the product

**Priority:** 00234
**Status:** DONE (2026-12-13)
**Created:** 2026-12-13
**Owner:** User (decision) / Agent (work)

## Goal

The repository carries **two** working web UIs and documents both. Decide which is the product, then
make the documentation describe one app first and the other as what it is.

## Context

| app | what it is | where it is documented |
|---|---|---|
| **Rust relay + Svelte** | `ui/` — Axum on :8090 (`ui/src/main.rs`, 1 201 lines), Svelte 5 + Vite (`ui/frontend/src`: 15 components, 19 lib modules, 18 stylesheets), the built bundle tracked in `ui/static/`. This is the one the reader runs: `<title>CRUNCHER</title>`, the wordmark, the job board, the study notes, the palettes | `README.md:57-59` (Quick Start), `ui/README.md`, `UI_Preferences.md` §1-§16 |
| **Python server + inline page** | `scripts/webserver.py` (**1 948** lines) + `scripts/templates/page.html` (**1 310** lines, one inline `<script>`), on **127.0.0.1:8765** (`scripts/webserver.py:1931`, `scripts/test_web.sh:13`) | `README.md:235-248` (*Local web app*), `README.md:209` (`web [--port PORT]`), `README.md:276` (the first-run line), `scripts/check_frontend.py` in CI |

Both are live and both are reachable. Neither is described as the other's predecessor anywhere a reader
would find: the README's *Local web app* section never mentions that a second, newer app exists, and
`Agents.md` → *Folder Structure* names `ui/` as the new interface without saying what replaces what.

**A placeholder on the legacy path.** `scripts/summarizing/summarize.py:295` — when no section summary
is available, the document-wide overview is the literal string `"No section summaries were available."`
rather than a summary. `README.md:105` states *"LLM-only summary path — … no sentence-ranking fallback
writes summary prose"*, which is true of the prose but leaves that string in place as the whole answer.
`00215`/`00216` cover the summary coverage in the archive; this is the legacy summariser's own text.

**One documentation fix already applied** in this round: `README.md:276` used to start the web app on
**8080**, the port the local model endpoint occupies
(`ui/README.md:42`, `LLAMA_BASE_URL` default `http://127.0.0.1:8080`), so the documented command
collided with the server it depends on. It now names the app's own default, **8765**.

## Steps

1. Decide: **retire** the Python app, **keep both** with stated roles, or **bring the Python app up** to
   the level of `ui/`.
2. Whichever way: give `README.md` one *Local web app* section that opens with the app the reader runs,
   and mark the other by name and status.
3. If retired: move `scripts/webserver.py` and `scripts/templates/page.html` to a legacy folder, drop
   `scripts/test_web.sh`, update the `web` row of the command table (`README.md:209`) and the folder
   tree (`README.md:82-94`), and keep `check_frontend.py` only if a page remains.
4. If kept: say what each is for (upload-and-process versus read-and-chat), and stop the two settings
   panels from disagreeing about the same endpoint.
5. Resolve `summarize.py:295`'s placeholder as part of the same decision — it is the legacy path's
   answer to a missing summary.

## Verification

- `README.md` has one *Local web app* section, and every command it names runs.
- `bash scripts/crunche.sh web` (or the decided replacement) starts, and the port it prints matches the
  documented one.
- `scripts/check_frontend.py` covers whatever page survives: `checked=1 issues=0`, or the check is
  removed with the page.
- `pytest tests/ -q` green, and `test_one_version_source` still resolves.

## Completion (2026-12-13)

Reader decision: **retire the Python app**; `ui/` (Rust relay + Svelte) is the
product.

- `scripts/webserver.py`, `scripts/templates/page.html` and
  `scripts/test_web.sh` moved to `legacy/web_app/` (with a README saying what
  it was and how to run it if ever needed); the server's project-root math
  and the driver's `crunche.sh web` call were fixed so the legacy stays
  runnable. Probed live on :8878 (start → `/api/settings` → stop).
- Server-specific tests moved with it: `test_webserver`, `test_gui_minimalism`,
  `test_sessions_persistence`, `test_jobs_clear`,
  `test_chat_disabled_while_summarizing`, `test_context_compaction`,
  `test_compressed_archive_integration`, the 4 e2e files, and the
  `/api/documents` endpoint tests split out of `test_supersession`. The legacy
  suite runs green in place: **65 tests OK (4 skipped)**.
- Tests of *shared libraries* were reworked to target them directly instead
  of webserver's aliases: `test_documents_cache` (now `web_docs.DocumentsCache`
  + `archive_dir_fingerprint`), `test_content_dedup` (`web_docs.apply_content_dedup`).
  `web_docs.py` stays as a library with a new docstring; `test_page_marker`
  and `test_chat_mode_history` stay.
- `crunche.sh web` removed (usage + branch); `setup.sh` next steps now point
  at `ui/`; **CI's frontend job** is the stylesheet brace check only (Node
  dropped) and `check_frontend.py` was narrowed to it (page extraction, JS
  syntax, handler/id/placeholder wiring all removed with the page);
  `test_frontend_check.py` reworked to the CSS pass.
- Docs: README (structure tree with `legacy/` + `ui/`, features line,
  command table row dropped, *Local web app* leads with `ui/` and marks the
  Python app retired, first-run lines, env table), `Agents.md` (folder
  structure + modularization sentence), `web_docs.py`/`chat.py` comments.
- **Step 5 (the placeholder)**: `summarize.py`'s `"No section summaries were
  available."` is now an honest empty `overall_summary` with
  `overall_summary_status: "no section summaries available"`; summary.md and
  chat already treat a falsy overview as absent, and the CLI prints the
  status instead of a fake summary. `tests/test_summarizing` updated.
- `00115`/`00116` closed as **moot** (CANCELLED, moved to `02_Done`).
- Full suite: **295 tests OK (skipped=23)**.

## Notes

- This is the largest open decision in the backlog: it decides whether the project maintains one UI or two.
- `00115` (split `page.html`) and `00116` (the legacy page's history scraping and context estimate) are
  both **postponed** and both assume the Python app stays. If it is retired, they close as moot.
- `Agents.md` → *Processing Workflow* and *Chat Interface* describe the pipeline, not either UI, so they
  survive every branch of this decision.
