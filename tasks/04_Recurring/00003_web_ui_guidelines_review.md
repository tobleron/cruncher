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

## Run of 2026-12-27 — the first round under the count trigger (short form)

**Scope:** the components and sheets the round touched — **27** files under `ui/frontend/src` — against the pinned
`references/command.md`, no network fetch. The three sweeps that cost the most and repeat least are skipped: all
**24** palettes, both viewports, and the contrast range per state. Those are `00240`'s work.

**The two standing rules, checked rather than assumed** (`docs/UI_Preferences.md` §1–§2):

### §1 — every menu-bar icon opens a centred dialog over a blurred background

**Holds.** `grep -rln "import Dialog" ui/frontend/src/components/` returns **9** components, and the four that
mention a backdrop are three comments and one real exception:

| file | what it is | reading |
|---|---|---|
| `ToolRail.svelte:11, 183` | comments naming §1 and `Dialog.svelte` as the owner | not a modal |
| `NoteBubble.svelte:50` | a comment citing `00003`'s own recorded backdrop defect | not a modal |
| `Dialog.svelte` | the frame itself | the owner |
| **`ChatPane.svelte:583-589`** | `role="dialog"` on `.dictionary-popover`, positioned `left:…; top:…` at the double-clicked word | **outside §1's scope** |

**The exception is recorded and not treated as a violation.** §1 binds a **menu-bar icon**; the dictionary popover is
anchored to the reader's own selection and carries no backdrop, no focus trap and no centring, because it answers a
double-click rather than opening a panel. `00368`'s card — `OriginalDialog.svelte`, opened from a menu-bar row — goes
through `Dialog` with `slotClass="menu-dialog original"`, so the rule the reader's own citation work added it under
is the one §1 states.

### §2 — one motion signature applied by family

**Holds, and the second signature is the backdrop's, not a rival.** Measured over `ui/frontend/src/styles/*.css`:
**6** sites on `appear var(--motion-enter) var(--motion-ease)`, **3** on `depart var(--motion-exit) … forwards`, one
`fade-in` and one `blink`. The `fade-in` is at `dialog.css:24`, on **`.dialog-backdrop`**, and the file's own comment
above it states the split: *"The card rises on the signature motion — `appear` — and the backdrop fades."* So there is
one signature for the family and a documented fade for the layer behind it, which is what §2 describes rather than a
second signature competing with it. `blink` is the reasoning bulb's own rhythm, the third family §2 names.

**Verified:** `check_frontend.py` — **19 stylesheet(s) brace-checked, checked=19 issues=0**; `npm run build` clean in
**301 ms**.

## Verification

- The review ran against the pinned snapshot, not a network fetch.
- Findings carry `file:line` and a concrete fix.
- The file stays in `04_Recurring/`.

## Notes

Run once for task 00142 on 2026-12-11; its findings are recorded in that task's file.