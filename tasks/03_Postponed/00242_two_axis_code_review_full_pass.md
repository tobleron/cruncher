# The two-axis code review, full pass

**Priority:** 00242
**Status:** POSTPONED — 2026-12-13 (precondition: the project is complete and the reader asks for a full pass)
**Stage:** project
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Run `code-review` with **both** axes over the same diff in one round — *Standards* (does the code follow
this repository's documented standards?) and *Spec* (does it match what the originating request asked
for?) — one axis after the other, both in the session's own foreground — and aggregate the two reports side by
side. The reader, 2026-12-26: *"no background task using the model. All foreground"*, so the two axes are taken in
sequence and never as parallel agents.

## Context

The standing version is [`04_Recurring/00006_proactive_inconsistency_analysis.md`](../04_Recurring/00006_proactive_inconsistency_analysis.md),
whose *Steps* 1 names this skill. It now runs **one axis a round**: *Standards* every round, *Spec* in any
round whose commits are `feat` or `fix`.

Measured 2026-12-13, the two axes of one run:

| axis | wall-clock | subagent tokens |
|---|---|---|
| *Standards* | **10 690 s** (178 min) | **87.1k** |
| *Spec* | **11 218 s** (187 min) | **82.2k** |

Together they were the most expensive part of the round — more than either standing audit — and they read
the **same diff**. That overlap is the reason for parking: the two axes answer different questions but pay
for the same reading, and a round that changes behaviour is the only kind where *Spec* has anything to say.

**What one round of the split version produced** (2026-12-13), so the full pass is not run for its own
sake: four documents-against-code fixes, four dead-or-duplicated items, three motion and focus fixes, the
`.gitignore` change, the tag move — plus eight decisions filed (`00230`-`00237`). None of that needed both
axes at once.

## Steps

1. Pin the fixed point (the previous round's close) and confirm the diff is non-empty.
2. Identify the spec source: the originating request, the task file, or `Objectives.md` → *Purpose*.
3. Collect the standards sources: `AGENTS.md` → *Engineering Awareness*, `UI_Preferences.md`,
   `tasks/_Tasks.md`, plus the smell baseline.
4. Run both axes over the same diff **in sequence**, each with a fresh context window — *Standards* first, then
   *Spec* — and never as parallel agents (the reader, 2026-12-26: *"no background task using the model. All
   foreground"*). The cost below was measured with them side by side; in sequence it is the sum of the two.
5. Aggregate under `## Standards` and `## Spec` without merging or re-ranking, and close with one line per
   axis: the total and the worst finding **within** that axis.

## Verification

- Both reports exist, and neither is merged into the other.
- Every finding carries a `file:line` and says which of the three outcomes it took.
- The run's cost is measured and recorded, so the next round can decide whether to pay it again.

## Notes

- Precondition: the project is complete and the reader asks for a full pass; then move this file back to
  `00_Pending/` with `TO_DO`.
- The skill keeps the axes separate on purpose: code that follows every standard but implements the wrong
  thing passes one axis and fails the other. Merging them is what hides that.
- `docs-sync-audit` is the other installed skill in this round and covers the document drift on its own —
  it is cheap enough to keep running every round in both versions.
