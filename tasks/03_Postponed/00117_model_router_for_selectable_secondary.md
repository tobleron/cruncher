# Route both model servers behind one base URL

**Priority:** 0117 (launcher / model selection)
**Status:** POSTPONED (2026-12-11 — ranked 7 of 7 by importance; parked during the ui redesign)
**Stage:** model
**Created:** 2026-12-10
**Owner:** Agent

## Goal
Make a secondary model server genuinely reachable from `/model`, instead of selectable-but-answering-as-the-active-model.

## Context
`~/.claude/sync_claude_models.py` now exposes the local server's model (`Spark-X2.6-4B-128K-Q8`) through `ANTHROPIC_CUSTOM_MODEL_OPTION`, so it appears in `/model` while the startup model stays `qwen4-35b-a3b-gsq-rco-uncensored`. The gap is reachability, measured on 2026-12-10:

- Claude Code has **one** `ANTHROPIC_BASE_URL` and no per-model URL variable (grep of `~/.local/share/claude/versions/2.1.341` shows only provider-scoped bases: `ANTHROPIC_VERTEX_BASE_URL`, `ANTHROPIC_FOUNDRY_BASE_URL`, `ANTHROPIC_AWS_BASE_URL`, …).
- `http://192.168.1.186:8080/v1/chat/completions` with `model: Spark-X2.6-4B-128K-Q8` → `200`, body echoes `"model": "qwen4-35b-a3b-gsq-rco-uncensored"`. The server ignores the requested id and answers with its loaded model.
- `http://127.0.0.1:8080/v1/chat/completions` with `model: qwen4-35b-…` → answered as Spark. Same behaviour, mirrored.
- Both servers speak Anthropic `/v1/messages`: `.186` → `200` with a `thinking` content block; `127.0.0.1:8080` → `200`, and `stream: true` yields `event: message_start` SSE.

So the only way to have both models really reachable is a single base URL that dispatches on the model id. A pass-through reverse proxy needs **no** format translation, since both upstreams already speak `/v1/messages`.

## Steps
1. Move this task to `tasks/01_In_Progress/`, set status `IN_PROGRESS`.
2. Add a stdlib-only router (e.g. `~/.claude/model_router.py`) on `127.0.0.1:8081`: read `~/.claude/model_endpoints.json`, map model id → upstream root, forward `/v1/messages` (and `/v1/models`, merged across upstreams) verbatim, streaming responses through unbuffered.
3. Have the `claude` wrapper start it lazily (spawn detached only when the port is closed) and fall back to today's behaviour when it cannot.
4. Point `ANTHROPIC_BASE_URL` at the router in `sync_claude_models.py` and keep `ANTHROPIC_CUSTOM_MODEL_OPTION` as the secondary model; the active model id stays the startup model.
5. Decide the policy for a model id no upstream serves (404 vs. first upstream) and record it.
6. Move to `tasks/02_Done/` with a completion note.

## Verification
- `curl 127.0.0.1:8081/v1/models` lists both model ids.
- `/v1/messages` with `model: Spark-X2.6-4B-128K-Q8` returns a response whose `"model"` is Spark; with the qwen id it returns qwen.
- Streaming works: `stream: true` yields `message_start` … `message_stop` SSE events end to end.
- `claude` launches with the router as base URL and `/model` selects Spark without restarting.

## Reader decision (2026-12-13)

Parked as a suggestion that will **usually be rejected**: the web app this
setup serves is built around **one local model specifically** (qwen4 35B
A3B) and is not designed to be used with small models, so a per-model
router has little to switch between in practice. Kept in `03_Postponed/`
as the recorded idea, not scheduled.

## Notes
- Cost is a new long-lived process in the user's setup — confirm before adding it; the alternative is per-launch profiles (`claude --profile local`), which reach Spark for real but switch at launch rather than mid-session.
- Keep the router out of the repo tree if it is launcher-owned, or version it under `scripts/` with a test.
- `CLAUDE_CODE_ALLOW_OTHER_MODELS` is about managed settings / `--client-data-url`, not the picker — it is not the lever here.
