# The architecture audit, full pass

**Priority:** 00238
**Status:** POSTPONED — 2026-12-13 (precondition: the project is complete and the reader asks for a full pass)
**Stage:** project
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Walk the **whole** repository with `improve-codebase-architecture` — both halves, every module — and
report where the structure has drifted, with the smallest split for each finding.

## Context

The standing version is [`04_Recurring/00001_architecture_audit.md`](../04_Recurring/00001_architecture_audit.md),
which now runs a **short form** after every round: the files the round touched, plus any file over roughly
600 lines, one pass, no sub-agents.

The full sweep is what that file used to be, and it is expensive. Measured 2026-12-13:

| what | measurement |
|---|---|
| wall-clock | **5 747 s** (96 min) |
| subagent tokens | **83.9k** |
| scope | the whole repo, both halves, parallel agents |

It is parked rather than dropped because the short form's scope is *what changed*, and drift is also what
was true before anything changed: a module that carried two concerns for ten rounds is not in any round's
diff. The full pass is the only version that finds those.

**What the short form already covers**, so the full pass does not repeat it: `00233` files the three
largest UI files (`ui/src/main.rs` **1201**, `ui/frontend/src/App.svelte` **989**,
`ui/frontend/src/components/ToolRail.svelte` **577**) and `00113`/`00115` cover the Python side.

## Steps

1. Run the `improve-codebase-architecture` skill over the repo.
2. Cover both halves separately: the Python pipeline (`scripts/processing/`, `scripts/chat/`,
   `scripts/summarizing/`, `scripts/chunking/`) and the Rust + Svelte UI (`ui/src/`, `ui/frontend/src/`).
3. For each finding: the file, the concern it mixes, and the smallest split that restores one concern per
   file — `AGENTS.md` → *Engineering Awareness* is the standard being applied.
4. Report; act on the findings that block the next task, and file the rest.

## Verification

- Every finding has a path and a concrete split, not an impression.
- The report says which files were covered and which were not.
- No file in `04_Recurring/` moved to `02_Done/`.

## Notes

- Precondition: the project is complete — `00_Pending/` empty and the reader asks for a full pass. When it
  is met, move this file back to `00_Pending/` and set `TO_DO` (`tasks/_Tasks.md` → *Postponing a Task*).
- Installed 2026-12-11 as the standing pair with `00002`; Snyk flagged the audit skill CRITICAL at install.
- Cost is measured per run, so re-measure before scheduling: the number above is one round's figure, not a
  promise about the next.
