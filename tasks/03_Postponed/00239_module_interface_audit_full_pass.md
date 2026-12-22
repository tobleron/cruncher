# The module and interface audit, full pass

**Priority:** 00239
**Status:** POSTPONED — 2026-12-13 (precondition: the project is complete and the reader asks for a full pass)
**Stage:** project
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Audit **every** seam between modules — where an interface is too shallow, too wide, or leaks its internals
— and propose the deep-module refactors, using the `codebase-design` vocabulary.

## Context

The standing version is [`04_Recurring/00002_module_interface_design.md`](../04_Recurring/00002_module_interface_design.md),
which now runs a **short form** after every round: at most three seams, the ones the round touched, one
pass, no sub-agents.

Measured 2026-12-13 for the full sweep: **6 624 s** (110 min) and **99.5k** subagent tokens.

It is parked because the short form's three seams are chosen by *what changed*, and the seams that matter
are also the ones that were already wrong. The three the short form names — `App.svelte` ↔ its components,
the components ↔ the `/v1/*` relay contract, `webserver.py` ↔ `scripts/chat/` — are the ones carrying the
most state today; the full pass covers the rest, including `scripts/chat/` ↔ the archive store and the
`ui/` relay ↔ `ui/data/` persistence.

## Steps

1. Run the `codebase-design` skill over the repo, using its deep-module vocabulary.
2. Cover every boundary that carries state, in both halves: the Svelte components ↔ the relay contract, the
   relay ↔ the persisted JSON stores, `webserver.py` ↔ `scripts/chat/`, `scripts/chat/` ↔
   `scripts/archive/`, and the pipeline ↔ the archive entry.
3. For each candidate: name the seam, say what leaks through it, and sketch the narrower interface.
4. Report; apply only what the next task needs, and file the rest as decisions.

## Verification

- Every finding names a seam and a concrete interface change.
- The report says which boundaries were covered and which were not.
- The recurring file stays in `04_Recurring/`.

## Notes

- Precondition: the project is complete and the reader asks for a full pass; then move this file back to
  `00_Pending/` with `TO_DO`.
- Paired with `00238` — the architecture pass finds the *files*, this one finds the *edges*. Running both
  at once is what cost 110 and 96 minutes on 2026-12-13.
