# 00003 — Web interface guidelines review (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-11
- **Owner:** Claude Code
- **Skill:** `web-design-guidelines` (user settings)

## Goal

Re-check the UI against the bundled web-interface guidelines so the new controls added each round do
not drift off the rules.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty) and never completes.

## Short form — what actually runs every round

**Gate:** runs only if the round's diff touched `ui/frontend/` (`_Recurring.md` table).


**Measured cost of the full pass** (2026-12-13, `web-design-guidelines` over the whole UI): **6 881 s**
(115 min) and **112.5k** subagent tokens. The short form:

1. Review **only the components and sheets the round touched**, against the pinned
   `references/command.md` — no network fetch.
2. Report in the skill's terse `file:line` form; apply what belongs to the round.
3. Skip the sweeps that cost the most and repeat least: all **24** palettes, both viewports, and the
   contrast range per state. Those are the full form's work.

**Stop rule:** the touched files only, one pass. The full pass is parked in
[`03_Postponed/00240_web_ui_guidelines_full_pass.md`](../03_Postponed/00240_web_ui_guidelines_full_pass.md)
and runs when the project is complete.

## Steps

1. Invoke `web-design-guidelines` and read its bundled `references/command.md` (never fetch from the
   network).
2. Review the files touched in the last round: `ui/frontend/src/components/*`, `src/lib/*`,
   `src/styles.css`, `src/themes.css`.
3. Report findings in the skill's terse `file:line` format, ranked by severity.
4. Apply the ones that belong to the round; leave the pre-existing backlog (skip link, live regions on
   the older panels) recorded rather than silently fixed.

## Verification

- The review ran against the pinned snapshot, not a network fetch.
- Findings carry `file:line` and a concrete fix.
- The file stays in `04_Recurring/`.

## Notes

Run once for task 00142 on 2026-12-11; its findings are recorded in that task's file.