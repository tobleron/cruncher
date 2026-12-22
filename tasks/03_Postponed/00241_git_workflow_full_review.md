# The git workflow review, full pass

**Priority:** 00241
**Status:** POSTPONED — 2026-12-13 (precondition: the project is complete and the reader asks for a full pass)
**Stage:** project
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Audit the **whole** history against `git-workflow-and-versioning`: every commit's atomicity and message
discipline, the branch story end to end, the tags, and the checkpoint pattern the tasks system depends on.

## Context

The standing version is [`04_Recurring/00004_git_workflow_review.md`](../04_Recurring/00004_git_workflow_review.md),
which now runs a **short form** after every round: this round's own commits on the four checks, plus one
read of the branch and tag state.

Measured 2026-12-13 for the full pass: **7 487 s** (125 min) and **83.9k** subagent tokens — the most
expensive of the four standing audits.

It is parked because most of its cost is re-deriving answers already recorded. Three are settled and must
not be re-measured by either version:

| question | answer, and where it is recorded |
|---|---|
| merge or rebase `fix/chat-retrieval-fallback` | **merge, fast-forward** — `main` had zero unique commits, so a rebase would rewrite 112 commits for nothing. Performed 2026-12-12; recorded in `04_Recurring/00004` → *Steps* 3 |
| the checkpoint ratio | **13** `Pre-task` against **61** `Post-task` commits of **221** on this branch — the rule working as written, since `AGENTS.md` says to skip the pre-commit when a checkpoint already exists |
| the branch name | `feature/ui-chrome-and-figures` names the work on it; the old name's residue is recorded, not renamed |

**Also already filed:** `00236` carries the tagging policy and the merged agent branches (all four carry
**0** unmerged commits), so the full pass should read it rather than re-open it.

## Steps

1. Invoke `git-workflow-and-versioning` and apply its rules across the whole history, not one round.
2. Audit atomicity and message discipline over every commit: does any commit mix a refactor with a feature,
   or formatting with behaviour; does every body say *why*.
3. Check size: anything over ~1000 lines split, and `ui/static/assets/*` treated as generated output.
4. Check pre-commit hygiene across the history — the staged diff, secrets, tests where they exist.
5. Check the branch and tag story end to end, and report which rounds left a design checkpoint untagged.

## Verification

- The review ran against the installed skill, not a recollection of it.
- Findings name a commit (`git log --oneline`) and a concrete fix.
- No settled question above is re-derived; each is cited where it was answered.
- The recurring file stays in `04_Recurring/`.

## Notes

- Precondition: the project is complete and the reader asks for a full pass; then move this file back to
  `00_Pending/` with `TO_DO`.
- The PreToolUse hook blocks `git push`, `reset --hard`, `clean -f`, `branch -D`, `checkout .` and
  `restore .` for every project, so a full pass that wants to clean anything up needs the reader's
  allowance first — measured 2026-12-12, `~/.claude/hooks/block-dangerous-git.sh`.
- No remote exists, so nothing diverges and no PR is in the picture; that shrinks the full pass to local
  history reading.
