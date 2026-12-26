# The web-interface guidelines review, full pass

**Priority:** 00240
**Status:** POSTPONED — 2026-12-13 (precondition: the project is complete and the reader asks for a full pass)
**Stage:** app
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Re-check the **whole** UI against the bundled web-interface guidelines — every component, every sheet, both
viewports and the full palette catalogue — so nothing has drifted off the rules.

## Context

The standing version is [`04_Recurring/00003_web_ui_guidelines_review.md`](../04_Recurring/00003_web_ui_guidelines_review.md),
which now runs a **short form** after every round: the components and sheets the round touched, one pass.

Measured 2026-12-13 for the full pass: **6 881 s** (115 min) and **112.5k** subagent tokens — the second
most expensive of the four standing audits, because it sweeps **24** palettes and **two** viewports per
state.

It is parked because those sweeps are the expensive and least-changing part: a palette that failed contrast
last round fails it again unless a token moved. The short form covers new controls; the full pass covers
the ones already on screen.

**Related and already filed:** `00231` (one measured accessibility and motion pass) carries the pending
label's contrast — **3.44 – 7.06**, below AA on **13 of 24** palettes — which `00194` left open. Run this
full pass with `00231` rather than repeating its measurement.

## Steps

1. Invoke `web-design-guidelines` and read its bundled `references/command.md` (never fetch from the
   network).
2. Review every file in `ui/frontend/src`: `components/*`, `lib/*`, `styles/*`, `src/themes.css`.
3. Sweep the palette catalogue across both viewports (1280 × 900 and 420 × 800) and report the contrast
   range per state, with `belowAA` and `below3` counts.
4. Report findings in the skill's terse `file:line` format, ranked by severity; apply what belongs to the
   round and record the pre-existing backlog (skip link, live regions on the older panels).

## Verification

- The review ran against the pinned snapshot, not a network fetch.
- Every finding carries `file:line` and a concrete fix.
- The palette sweep reports a number per state, from the command that produced it.
- The recurring file stays in `04_Recurring/`.

## Notes

- Precondition: the project is complete and the reader asks for a full pass; then move this file back to
  `00_Pending/` with `TO_DO`.
- Run once for task `00142` on 2026-12-11; those findings are in that task's file.
- `UI_Preferences.md` §2's reduced-motion list is exhaustive by name, so a full pass is also the check that
  no animated selector is missing from it — the failure this round found was `.book-hero`.
