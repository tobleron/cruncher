# One agent per task on the local model (cap back to one sub-agent)

- **When:** 2026-12-13 22:54 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `dfc0a27c` (this session's
  commit lands on top)
- **Goal of the session:** Verify — before changing instructions — whether the qwen4
  Claude session is better off with a one-agent cap or with concurrent sub-agents, then
  state the verified rule in `AGENTS.md`.

## Summary of progress

Verified, then changed. The cap is now **one sub-agent at a time** on custom/local
models (superseding the two-cap from `00244_subagent_concurrency_cap_of_two.md`), with
inline work as the default. The reader's hypothesis was correct: on this endpoint
sub-agents queue rather than parallelise, so concurrency buys nothing except brief
overlap of local CPU work.

## What was done

- `AGENTS.md` → *Task Management*: cap bullet rewritten — **one agent per task**: the
  main session itself, plus at most one sub-agent at a time (`ONE_AGENT_SLOTS=1`),
  only for a large disjoint slice; otherwise inline, no sub-agent.
- `tasks/_Tasks.md` → *Completing a Task*: same rule in the canonical procedure
  (the two statements now agree by construction — one cap, stated twice because
  `AGENTS.md` carries the always-loaded binding and `_Tasks.md` the procedure).
- `~/.claude/hooks/one-agent-at-a-time.sh` (outside the repo, not in this commit):
  slot default `2` → `1`, header rationale rewritten with today's measurements.

## Decisions

- **Supersede, don't renumber.** `00244_..._cap_of_two.md` stays as the dated record
  of why two was chosen (CPU-overlap argument, fourth agent stalling); this note and
  the two doc bullets record why one replaces it. No new task number was minted for a
  same-day reversal.
- **One sub-agent allowed, not zero.** A foreground sub-agent serialises cleanly
  (main session waits; the pipe serves one request either way), and one background
  sub-agent still buys the `00244` overlap case (a 530 s `pytest` run is local CPU the
  pipe is not doing). Zero would forfeit that for no gain; two+ is pure queueing.
- **Running agents were not touched.** Both lock slots were held when the hook changed;
  the cap binds at the next launch, as `00244`'s notes already stated for its change.

## Verification

- Local llama-server (127.0.0.1:8080): `GET /props` → **`total_slots = 1`**; `/slots`
  lists exactly one slot.
- Routing: `~/.claude/settings.json` → `ANTHROPIC_BASE_URL=http://127.0.0.1:4000`,
  model `qwen4-35b-a3b-gsq-rco-uncensored`; LiteLLM config routes that model to a
  **single** remote llama-server (`192.168.1.186:8080`). Its slot count could not be
  read directly today (`/props` → 503 "the engine is not running") — see Open items;
  the single-upstream routing plus `00244`'s observed stall carry the conclusion.
- Transcripts, 2026-12-13: **23 sub-agent spans**, median **96 min**, max 339 min,
  **up to 6 concurrent**, sum of spans 2 620 min over a 1 086 min wall window —
  average concurrency ≈2.4 on a serial pipe.
- Hook probe (throwaway `TMPDIR`, custom-model env): first acquire exit **0**, second
  exit **2** with "Up to 1 sub-agents at a time: …"; `bash -n` OK.
- `tests/test_docs_consistency.py` → **14 passed**.

## Open items / blocked on

- Remote slot count for the qwen4 engine on `192.168.1.186` — unverified while the
  engine is stopped. If it ever reports `total_slots > 1` *and* measured throughput
  scales with concurrency, revisit: the cap is a parameter (`ONE_AGENT_SLOTS`), the
  docs state the measured basis, and this note records what would change the answer.
- The two sub-agents running at the moment of the change finish under the old cap.

## Next steps, in order

1. Commit this session's three files by explicit pathspec.
2. At the next `claude-cli` launch, confirm the deny message fires on a second
   concurrent spawn (hook probe already proves the mechanism; the launch proves
   the wiring picks up the new default).
