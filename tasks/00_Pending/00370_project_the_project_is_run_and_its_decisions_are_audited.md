# The Project Is Run, and Its Decisions Are Audited

**Priority:** 00370
**Status:** TO_DO — 2026-12-19, aggregated from the pending queue so the project's own work is one job with one measure.
**Stage:** project
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**The project runs itself in stages** — every decision the reader has made has a task carrying it with a criterion
that can be measured, and the work that does not collide with the main session is handed to a second session so
neither re-does the other's.

## Context

**Aggregated from two task files**, remarked and moved to `02_Done/` rather than edited:

- `00332_opencode_takes_the_lanes_that_do_not_collide_with_the_sweep.md`
- `00352_the_decisions_are_audited_so_every_stage_has_a_task.md`

**The reader's method, 2026-12-19:** *"Aggregate these tasks into as few tasks as possible with new task numbers and
move the old file pending tasks into done with remark inside them that they were aggregated."*

**Why these two are one task.** Neither is a stage of the pipeline; both are **how the project is run** — the audit
that says every decision has a task and a measurable criterion (`00352`), and the lane a second session takes so the
main session's sweep is not interrupted (`00332`). Both are measured by repeating a walk and reporting a count, and
both are checked by the same file, `tests/test_docs_consistency.py`.

**The stage it carries.** `project` is the thirteenth stage and the only one with no crate behind it — it is the
project's own work, and `tasks/_Tasks.md` → *The Thirteen Stages* is where that is stated.

## Progress

- [ ] **Every decision has a task** — `00352`'s own criterion: the walk is repeated against `tasks/` rather than
  trusted, and the count of uncovered stages is reported.
- [ ] **Every task names a criterion that can be measured** — `00352`'s own criterion, on the standing rule that a
  claim about the finished edition is measured on a book and not asserted.
- [ ] **The assertions a count can carry live in the check**, and the prose rules are left to the recurring audits —
  `00352`'s own criterion, so the audit does not become a file nobody runs.
- [ ] **A second session takes the lanes that do not collide with the sweep** — `00332`'s own criterion: the
  instructions are written to it, the tasks it takes are named, and one verification the main session runs when it
  reports back, so neither session re-does the other's work.
- [ ] **The two lanes are reported together**, so a figure from the second session is measured on the same tree the
  main session measured.

## Verification

- `python3 -I tests/test_docs_consistency.py` — the counts the audit asserts.
- The walk is re-run at the close of the round and the uncovered count reported, not asserted to be zero.
- **Explicit paths only** when staging: a second session shares this working tree, so a blanket add takes its
  in-progress files too (`AGENTS.md` → *Git Checkpoints*).

## Notes

- **`00352` is the file that carries the fifty-three filed questions**, so its table is re-run rather than quoted —
  the count moves as tasks are filed and aggregated.
- **`00332`'s lanes are named in its own file**, which is the record of what the second session was given; a lane
  taken twice is a re-do, and the report says so.
- **This aggregation is itself an instance of the audit**: the queue was walked, and files with no partner are left
  where they are rather than moved for the sake of a smaller count.

## Open questions carried forward

The two files each carry their own open questions in `tasks/02_Done/`, under the name of the file that asked them;
they are not restated here, so a question is answered once.