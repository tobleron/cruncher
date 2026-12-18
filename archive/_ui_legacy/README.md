# Legacy UI snapshot — pattern reference for the new interface

`page_legacy_2026-12-11.html` is the complete Data_Cruncher web interface as of
2026-12-11: one 1310-line HTML file (inline CSS + ~1200 lines of inline JS) served
by `scripts/webserver.py` (stdlib `ThreadingHTTPServer`, `PAGE` baked in at import).
The live app still runs on :8765 — this copy is study material, not the served page.
The successor UI lives in `ui/` (Axum backend relaying `/v1/*`, Vue 3 + Vite frontend,
llama.cpp-style design tokens, sidebar on the right, port 8090).

This directory is not a document archive entry: `_ui_legacy` is in
`NON_LIVE_ARCHIVE_DIRS` (`scripts/processing/crunch.py`) and the web_docs listing
skip-set, so `/api/documents` and `--build-index all` ignore it.

## Patterns worth carrying into the new interface

1. **Streaming chat loop** — `fetch` POST + manual SSE frame parsing (`data:` lines,
   `[DONE]` sentinel). Token events carry `predicted_tokens`, `elapsed_ms`, `live_tps`,
   `context_used`, `context_estimated`; the `done` event carries llama.cpp `timings`/
   `usage`. Stop = `AbortController`; the server now breaks its generation loop on
   disconnect (task 0110, `scripts/webserver.py::handle_chat_stream`).
2. **Live context meter** — `contextBar`/`contextMeter`/`contextStrip`: prompt tokens
   come from the final `timings` chunk, per-token updates, explicit estimated-vs-exact
   labelling. `/api/context-estimate` gives a pre-flight number before sending.
3. **Honest compaction UX** — `compactChat` with `compactionBar`/`compactionProgress`:
   the response always reports `before_tokens`/`after_tokens`/`saved_tokens`,
   `original_transcript_preserved`, and a plain-language `reason` when compaction
   would not help. Numbers, not vibes.
4. **Sessions sidebar** — list with `conversationSearch` filter + result count,
   copy/export (`/api/sessions/<id>/export`), create/rename/pin/delete, per-session
   `selected_docs` and `persona`.
5. **Upload pipeline UX** — drag-and-drop zone (`drop`/`dropOverlay`), client-side
   SHA-256 duplicate pre-check (`/api/upload-check`) *before* uploading bytes,
   `filelist` per-file progress, job polling with stage text + progress %
   (`/api/jobs/<id>`), `clearJobs`.
6. **Mode gating** — keypoints/concise/deep-dive buttons (`modeKeypoints` etc.) with
   `modeState`/`chatStatus` messaging; disabled while summarisation is active or the
   summary is too big for chat (server enforces the same gates).
7. **Settings + discovery** — `base_url`/`model`/`api_key` POST `/api/settings`
   (non-secret persisted, key stays in memory), `/api/llm-info` discovery rendered in
   `llmMeta`/`llmStats`, persona picker fed from the server's `personas` list.
8. **Durability signalling** — `sessions_warning`/`jobs_warning` surfaced in
   `/api/settings` instead of silently swallowed (task 0110).

## Where the server side lives

- Endpoints: `scripts/webserver.py` (`/api/chat/stream`, `/api/context-estimate`,
  `/api/chat/compact`, `/api/sessions*`, `/api/upload*`, `/api/jobs*`, `/api/settings`).
- Frontend checks in CI: `scripts/check_frontend.py` extracts the inline script for
  `node --check` and cross-checks handler/id wiring (task 0109).
- The new UI has no equivalent document workspace yet (upload/jobs/summaries are
  Data_Cruncher-only); `ui/` currently mirrors plain llama.cpp chat.