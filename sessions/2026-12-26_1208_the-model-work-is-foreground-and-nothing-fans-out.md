# The model work is foreground, and nothing fans out into the background

- **When:** 2026-12-26 12:08 (local)
- **Branch / HEAD at close:** `main` at `76a65b31d`
- **Goal of the session:** the reader asked whether the documents said not to use model-consuming agents or
  background tasks, found the wording incomplete, and asked for the rule to be landed across every document that
  carries an instruction.

## Summary of progress

Done. The answer to the reader's first question was *partly*: `AGENTS.md` carried a concurrency cap — one sub-agent
at a time, in sequence, hook-enforced — but nothing said **where** the work runs, and two routes escaped the cap
untouched: the `Workflow` tool, which fans many agents out from one call and runs in the background by default, and
a background agent. The hook watches only the `Agent` tool, so neither was enforced. The rule is now written into
seven files, and the reader's own qualification — the product's own model passes — is recorded with it.

## What was done

- `AGENTS.md` — the *Task Management* bullet re-cut: the session's own model work runs in the foreground, at most one
  sub-agent leaves it in sequence, `Workflow` is not run, background is left for work with no model in it, and the
  product's own model passes are the exception. Commit `76a65b31d`.
- `tasks/_Tasks.md` → *Completing a Task* — a new bullet carrying the full rule, its four consequences, and the
  note that the `Workflow` fan-out is ruled out **by the text and not by enforcement** (the hook gates only `Agent`).
- `docs/CRUNCHER_REQUIREMENTS.txt` — the rule added as an agentic-operation instruction, pointing at `_Tasks.md`.
- `tasks/04_Recurring/_Recurring.md` — every recurring pass runs in the foreground; the three scripted rows take no
  inference, so the rule does not bind them.
- `tasks/04_Recurring/00001_architecture_audit.md` — the parked full sweep will run in sequence, not as parallel
  agents, so its cost is the sum of the two passes and not their overlap.
- `tasks/04_Recurring/00006_proactive_inconsistency_analysis.md` — `code-review` as installed runs two axes through
  parallel sub-agents, so the skill is invoked for its standards and not for its shape: the round's one axis is read
  in the main session.
- `tasks/03_Postponed/00242_two_axis_code_review_full_pass.md` — Goal and step 4 re-cut to two axes in sequence.
- No task file was filed (the reader's choice: *"just do it"*), so this note and the commit carry the record.

## Decisions

- **The rule binds model work, not every process** (reader, 2026-12-26, answering the scope question: *"Yes model
  work only with one exception, to use the local model set in cruncher (gemma) to model pass with vision capability
  for the book restoration itself when needed"*). Rejected alternative: nothing in the background at all — that would
  have dropped the standing 2026-12-21 rule that the Telegram watcher starts in the background at session open, and
  the watcher takes no inference.
- **The product's own model passes are outside the rule** — Gemma and its vision pass read a page for the book
  restoration, which is the pipeline's work and not the session's, so a restoration run may go off to the side.
- **`Workflow` is ruled out by text rather than by hook.** Wiring a second matcher into `~/.claude/hooks/one-agent-at-a-time.sh` was offered and not taken in this session; the gap is written down in `_Tasks.md` so a later session knows the enforcement does not cover it.
- **No task file.** `_Tasks.md` → *Creating a Task* earns a task a feature or a stage of a decision; this was a
  wording pass over the instruction documents.

## Verification

- `grep -rn -i -E "spawn|subagent|sub-agent|fan out|parallel agents|background" ` over `AGENTS.md`, `README.md`,
  `docs/*.md`, `docs/*.txt`, `sessions/_Sessions.md` and `tasks/` — after the edits, the only remaining
  parallel-agent wording is the two historical measurement rows (`00238`'s scope line and `00242`'s cost table),
  which record a past run rather than instruct one.
- `git -C . commit -F .tmp/commit_msg.txt` → `[main 76a65b31d] … 7 files changed, 45 insertions(+), 5 deletions(-)`.
- The hook was read, not run: `~/.claude/hooks/one-agent-at-a-time.sh` takes `ONE_AGENT_SLOTS=1`, gates only the
  `Agent` tool, and is wired from `.claude/settings.local.json` (`PreToolUse`/`SubagentStop`/`Stop`).

## Open items / blocked on

- The `Workflow` fan-out is unenforced. Closing it means a second `PreToolUse` matcher in the hook, which lives
  outside the repository — the reader's call, and named here rather than filed as a task.

## Next steps, in order

1. `grep -rn -i -E "parallel agents|background" tasks/ AGENTS.md docs/` — confirm no new file has reintroduced the wording.
2. Read `tasks/01_In_Progress/` and take the file the reader names; the six-book rebuild chain from the previous note (`sessions/2026-12-26_0320_the-page-type-reads-a-heading-and-the-feasibility-answer.md`) is the standing background run and is not model work, so it is unaffected by this rule.
3. If the reader wants the fan-out enforced: add the `Workflow` matcher to `~/.claude/hooks/one-agent-at-a-time.sh` and wire it in `.claude/settings.local.json`.