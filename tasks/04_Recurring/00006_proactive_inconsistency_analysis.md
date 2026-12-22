# 00006 — Proactive inconsistency analysis (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-12
- **Owner:** Claude Code
- **Skills:** `mattpocock/skills@code-review` (1M installs) and `github/awesome-copilot@docs-sync-audit`
  (123 installs), installed globally 2026-12-12 — see *Steps* 1

## Goal

Find the logical errors that have surfaced against the project's main objective or against what the end
user actually does, and **remove** them: fix the ones that are quick and high-confidence, file the ones
that need the developer's decision.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty). It never completes — the
inconsistencies are re-found each round, so the file stays here. The point is that the developer is the
**user, not the coder**: the errors that matter are the ones they cannot see because they are not reading
the code.

## The rule for acting

| what is found | what happens |
|---|---|
| A quick, high-confidence fix — or something that just makes sense | **applied in the same run**, with the commit naming it |
| A big change, or one that needs the developer's decision | **a task file in `00_Pending/`** with the decision stated |
| Neither | reported, and left where it is |

## Short form — what actually runs every round

**Gate:** every round (`_Recurring.md` table) — but still one `code-review` axis per round, per the short form below.


**Measured cost** (2026-12-13): the two `code-review` axes ran **10 690 s** (178 min) and **11 218 s**
(187 min) with **87.1k** and **82.2k** subagent tokens — the most expensive part of a round, and the part
whose two axes overlap most (both read the same diff). Steps 2-7 are the cheap half and are the half that
produced this round's fixes, so the short form keeps them whole and bounds **step 1**:

1. Run **one** `code-review` axis per round over the diff since the previous round close:
   ***Standards*** every round, and ***Spec*** in any round whose commits are `feat` or `fix` (readable
   from `git log --oneline`). Over two rounds both axes are covered.
2. Steps 2-7 run in full.
3. Apply, file, commit as *Steps* 7 says.

**Stop rule:** one axis a round. The full two-axis pass is parked in
[`03_Postponed/00242_two_axis_code_review_full_pass.md`](../03_Postponed/00242_two_axis_code_review_full_pass.md)
and runs when the project is complete.

## Steps

1. **Run the two installed skills.** `code-review` walks the changes since a fixed point along two axes —
   *Standards* (does the code follow this repo's documented standards?) and *Spec* (does it match what the
   originating request asked for?) — which is exactly the split this task needs: the standards axis is the
   document-against-code check in step 5, and the spec axis is the objective check in step 2.
   `docs-sync-audit` covers step 5's document drift on its own. Both are installed globally
   (`~/.agents/skills/`, symlinked into `~/.claude/skills/`), so every future session has them.
   If a better-matching skill is found in a later round, install it and name it here.
2. **Read against the objective, not against the code.** The objective is `AGENTS.md` → *Purpose*: extract,
   chunk, archive, summarize, chat. Any place where the code does something the objective does not ask for
   is an inconsistency, whichever layer it sits in.
3. **Walk the user's own path.** The end user's route is `input/` → `scripts/processing/crunch.py` →
   `archive/` → the UI on :8090. Every hop is a place a contradiction can hide: a checksum that is checked
   one way and written another, a route that answers a shape the frontend does not read, a placeholder that
   outlives the thing it stands for.
4. **Look for the invisible kinds.** Syntax errors, dead code, unreachable branches, a constant no longer
   read, a token declared and never used, a route registered after a static segment so the static one wins,
   a file whose name no longer matches what it holds. None of these are visible to a reader of the UI.
5. **Check the documents against the code.** `AGENTS.md`, `UI_Preferences.md`, `tasks/_Tasks.md` and
   `README.md` each state a rule; any rule the code no longer satisfies is a finding, and the fix is either
   the code or the document — say which.
6. **Check the counts.** Every number the documents assert (the palette catalogue's size, the archive's
   entry count, the task numbering's width) is re-measured rather than trusted, because 00182 and 00194
   both found a stated count that had moved.
7. **Check the session notes against the session rule** — the reader, 2026-12-22: *"Fold it into the
   inconsistency pass, which already runs every round."* The rule lives in `AGENTS.md` → *Sessions* and
   `sessions/_Sessions.md`, and a rule nothing measures is a claim. Two counts, both arithmetic over the tree
   and neither a review pass, so the round's cost does not move:
   - **Sessions that changed the tree against the notes they carry.** `git log --pretty='%ad' --date=short`
     against `ls sessions/[0-9]*.md`, per day. Measured 2026-12-22 over ten days: **174** commits on two days
     with **no** note at all — **42** and **132** — while the days that do carry notes ran **110**, **84**,
     **73** and **56**. The busiest day in the window is one of the empty ones.
   - **The four rules against the notes.** The newest note is read before any work; a note is written at the
     close of every session that changed the tree; the note is capped at one screen; the next steps are
     mandatory and written as commands. Measured against the twenty notes that existed when the rules were
     written: **20 of 20** committed the day they were written, **20 of 20** correctly named, **0** carrying
     an absolute path, **18 of 20** carrying next steps and **10 of 20** over **100** lines.
   A day that changed the tree and carries no note is a finding, and the finding names the day and the commit
   count rather than back-filling it — the reader, the same day: *"Leave them."*
8. **Apply, file, commit.** Quick fixes go in with a `Post-task`-shaped commit naming them; decisions go
   into `tasks/00_Pending/` as `001xx` files; the run's report names files and lines, not impressions.

## Verification

- Every finding has a path and a line, and says which of the three outcomes it took.
- Every applied fix is in a commit, and every filed decision is a file in `00_Pending/`.
- The counts asserted in step 6 are measured, not copied.
- The two session counts in step 7 are measured over the tree, and a day that changed the tree with no note is
  named by day and commit count rather than back-filled.
- No file in this folder moved to `02_Done/`.

## Notes

- Filed 2026-12-12 by the reader, mid-turn, while `00183` was in progress.
- Related to `00001` (architecture audit) and `00002` (module/interface design): those audit the
  *structure*; this one audits the *contradictions*, including the ones no reader of the code would see.
- Related to `00191` (revisit and review the pipeline): that task reviews the pipeline end to end as a
  deliverable; this one is the standing version of the same walk.