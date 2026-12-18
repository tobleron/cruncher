# Two sub-agents at a time on the local model, not one

**Priority:** 00244
**Status:** DONE (2026-12-13)
**Created:** 2026-12-13
**Owner:** Agent

## Goal

`00243` capped sub-agents at **one** at a time on a custom/local model. The reader's mid-turn suggestion
(2026-12-13): *"If we modified the constraint instead of 0 subagents (1 agent only) let's say we made it 1 agent +
1 subagents (total max 2) would that be a more efficient approach for this capable endpoint that we have which is
good enough to handle that load?"* — make the cap **two**, and say what the change is worth.

## Context

The cap exists because the machine serves **one** local LLM: agents share one inference pipe, so concurrency
splits throughput rather than adding it. What concurrency *does* buy is overlap of the parts of a task that are
not inference — and those are a large share of wall-clock here. Measured in this repository:
`pytest tests/` → **273 passed, 23 skipped, 8 warnings in 530.66 s** (exit 0), pure local compute;
`cargo build --offline` ≈ **10 s**; `vite build` ≈ **0.2–0.8 s**; Playwright probes seconds each. Those run on the
machine's CPU and parallelise; the model does not.

Observed under **four** concurrent agents on 2026-12-13, which is the evidence for the cap being real rather than
theoretical:

| agent | what it produced |
|---|---|
| `00233` Rust | **7** commits, `ui/src/` split into `state.rs`, `conversations.rs`, `notes.rs`, `provider.rs`, `relay.rs`, `labels.rs`, `library.rs` |
| `00233` frontend | **2** commits, `lib/conversation.js` and `lib/tabWindow.js` new, `App.svelte` shrinking |
| `00231` | building `/tmp/dc_231/data/colour-inventory.txt` — step 1's measurement, in progress |
| `00229` | **stalled**: 324 → 327 transcript records in ~1.5 h, the last assistant actions identical across an hour (three screenshot Reads), and only `api-request` heartbeats at ~30-minute spacing |

Three agents held the pipe and worked; the fourth crawled. That is queueing, not a broken task — and it says the
marginal agent costs more than it buys.

Two flaws in `00243`'s wiring surfaced while widening it, both of which would have kept the cap from enforcing
anything:

- **The `run_in_background` deny branch is dead for the `Agent` tool.** The tool has no such input field, so
  `.tool_input.run_in_background` is always absent and `background` is always `false`; the "background sub-agents
  are disabled" message can never fire. Enforcement rests entirely on the lock.
- **`PostToolUse (Agent) → release` fires at launch.** The `Agent` tool returns as soon as it launches an async
  agent, so the slot was released in the same tool round that took it — a second spawn in the same message found
  the lock free.

## Steps

1. Rewrite `~/.claude/hooks/one-agent-at-a-time.sh` as a **slot** scheme: `agent-<n>.lock` for n in
   `1..ONE_AGENT_SLOTS` (default **2**), each holding `<session> <unix-ts>`; acquire takes the first free or
   stale slot; release frees the slot this session holds and falls back to the **oldest** live slot, because a
   sub-agent stopping under its own session id matches no holder. The 2 h TTL is unchanged.
2. Drop the `PostToolUse (Agent)` release wiring from `.claude/settings.local.json`, leaving
   `PreToolUse (Agent) → acquire`, `SubagentStop → release`, `Stop → release`.
3. Align the two documents that state the old cap: `Agents.md` → *Task Management* and
   `tasks/_Tasks.md` → *Completing a Task*, both of which said "at most one".

## Verification

- Custom-model env (`ANTHROPIC_BASE_URL=http://127.0.0.1:4000`, `ANTHROPIC_MODEL=qwen4-…`): first=**0**,
  second=**0**, third=**2** with the deny message; `agent-1.lock` and `agent-2.lock` both present.
- Release under a foreign session id frees the **oldest** slot (`agent-1.lock` gone, `agent-2.lock` kept); a second
  release frees the other; a further acquire returns **0**.
- `ONE_AGENT_SLOTS=1`: a=**0**, b=**2** — the cap is a parameter, not a hard-coded pair.
- `ANTHROPIC_BASE_URL=https://api.anthropic.com` with a `claude-*` model: **0**, ungated.
- Exec bit preserved (`-rwxr-xr-x`); `.claude/settings.local.json` parses (`json.load` → ok).
- `tests/test_docs_consistency.py` → **10 passed** after the two document edits.

## Notes

- **Takes effect at the next `claude-cli` launch.** The four agents running when the change was made are
  unaffected, and none was spawned under the new cap.
- `CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY: "1"` is left as it was — it serialises tool use for the main session,
  which is a different dial from agent concurrency.
- `.claude/` is **gitignored** (`.gitignore:57`), so the hook and the settings are local-only and this file is the
  only durable record of the change.
- What shortens a round more than the cap does: handing an agent **pre-measured data**. `00231` was dispatched with
  its step 4 already measured (19 animated selectors against 18 names in the list, 2 gaps, 2 dead names), so its
  inference starts at step 1 instead of re-deriving the sweep.