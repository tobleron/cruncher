# One sub-agent at a time: the machine serves one local model

**Priority:** 00243
**Status:** DONE (2026-12-13)
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Keep claude-cli's parallel aggregation but stop it from running several sub-agents
concurrently, because this machine serves one local LLM that cannot answer several
agents at once. Aggregation stays: tasks are still combined in one turn/agent when
their files can be edited together.

## Context

Measured 2026-12-13: the `Agent` tool was called **53** times in this project's
transcripts, twice in one message for `00233`, again for `00231`. Causes found:

1. `tasks/_Tasks.md` → *Completing a Task* step 3 instructs parallel aggregation;
   `Agents.md` repeats it.
2. `~/.claude/settings.json` has `"Agent"` in `permissions.allow` with
   `defaultMode: bypassPermissions`.
3. Installed skills (`code-review`) themselves say they run parallel sub-agents.
4. Nothing states the one-model constraint (no `CLAUDE.md`; `Agents.md` silent).

The local endpoint is a single llama-server; concurrent agents serialize on one
slot at best, and hit stream timeouts / KV-cache thrash at worst.

## Steps

1. Add a `PreToolUse` hook on `Agent` (project `.claude/settings.local.json`):
   one lock file; a second spawn while an agent is live is denied with a reason.
   Release on `PostToolUse(Agent)`, `SubagentStop` and `Stop`; stale-lock expiry.
   Background agents (`run_in_background: true`) are denied outright.
2. Set `CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY=1` in the project settings `env`, so
   several tool calls issued in one message serialize.
3. Amend `Agents.md` and `tasks/_Tasks.md`: "aggregate" means running the tasks
   together in one turn, at most one agent at a time on this machine.
4. Do **not** add a blanket `permissions.deny: ["Agent"]` — parallel aggregation
   stays possible, just serialized.

## Verification

- Hook fed sample payloads: first call exits 0 and takes the lock; a second exits 2
  with the message; after a release hook it exits 0 again; a stale lock is ignored.
- `Agents.md` and `tasks/_Tasks.md` still contain the file-set test (disjoint files
  can be aggregated) and now name the one-agent limit.
- No `Agent` deny rule in settings.

## Notes

- Machine-level hook lives in `~/.claude/hooks/` beside `block-dangerous-git.sh`;
  the project settings reference it, so the rule stays scoped to this project.
- Settings changes apply to the next claude-cli launch, not the running session.

## Completion (2026-12-13)

- `~/.claude/hooks/one-agent-at-a-time.sh` (new, executable): `acquire`
  takes a session lock (`$TMPDIR/claude-one-agent/agent.lock`,
  `<session> <unix-ts>`); a second spawn is denied with exit 2 and a
  message naming the single local model and suggesting aggregation;
  `run_in_background: true` is denied outright; locks older than 2 h
  (`ONE_AGENT_LOCK_TTL`) are stale and taken over; `release` removes it.
- Project `.claude/settings.local.json` wires it: `PreToolUse(Agent)` →
  acquire, `PostToolUse(Agent)` / `SubagentStop` / `Stop` → release, and
  `env.CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY=1` to serialize tool calls
  issued in one message (the hook is the primary gate; the env switch's
  exact effect could not be proven from the compiled CLI).
- **No deny rule**: `Agent` stays allowed and the parallel-aggregation
  rule stays in force, just serialized.
- Instruction fixes: the aggregation bullet in `Agents.md` and in
  `tasks/_Tasks.md` → *Completing a Task* now state that aggregation
  never means concurrency on this machine.
- **Scoped to custom models** (reader follow-up, same day): the hook gates
  only sessions on a custom/local model. It counts a session as custom when
  `ANTHROPIC_BASE_URL` is set to anything but `api.anthropic.com`, or
  `ANTHROPIC_MODEL` is not a `claude-*` id; `ONE_AGENT_ENFORCE=1/0`
  overrides. The main Claude models run parallel agents untouched.
- Verified: hook fed sample payloads — custom model: first spawn exit 0 +
  lock, second exit 2 with the message; main-model env (`api.anthropic.com`
  + `claude-*`): three spawns all exit 0; unset env: allowed; forced
  override on a main model: gated; background exit 2; release removes the
  lock; stale 3 h lock ignored. Settings JSON parses. The hook takes
  effect on the next claude-cli launch.
