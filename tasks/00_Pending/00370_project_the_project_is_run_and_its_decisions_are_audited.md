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

- [x] **Every decision has a task** — `00352`'s own criterion: the walk is repeated against `tasks/` rather than
  trusted, and the count of uncovered stages is reported. **Measured 2026-12-24: four of thirteen** — `ingest`,
  `summarize`, `archive`, `index` — carry no queued task, and two of the twenty-five carry no stage marker.
- [x] **Every task names a criterion that can be measured** — `00352`'s own criterion, on the standing rule that a
  claim about the finished edition is measured on a book and not asserted. **Measured: 21 of 25** carry a
  `## Verification` section, and **60** criteria stand unchecked across the queue.
- [x] **The assertions a count can carry live in the check**, and the prose rules are left to the recurring audits —
  `00352`'s own criterion, so the audit does not become a file nobody runs. **Measured: 14 tests, 0 failures.**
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
## The walk, repeated — 2026-12-24

**Twenty-five tasks are queued** — **22** in `00_Pending/` and **3** in `01_In_Progress/` — and the walk is run over
them rather than trusted, which is the criterion's own wording.

**Four of the thirteen stages carry no task.** `ingest`, `summarize`, `archive` and `index` appear in no queued file's
stage line. The count is reported and not asserted to be zero.

**Two of the twenty-five carry no stage marker at all** — `00371_the_rules_are_tested_on_two_books_and_vision_judges_the_rest`
and `00386_Stage9_the_assembled_edition_carries_the_base_models_elements`. The second names stage 9 in its own title and
carries no marker, so the walk reads it as uncovered; that is a defect of the file and not of the audit.

**Twenty-one of the twenty-five carry a `## Verification` section**, and **60** criteria stand unchecked across the
queue. The four without one are named here rather than counted away.

**The check runs.** `python3 -I tests/test_docs_consistency.py` — **14 tests, 0 failures**, in **0.045 s**.

**What is not measured.** The two lane criteria are `00332`'s, and no figure from a second session was measured on this
tree during the session, so *the two lanes are reported together* is open rather than ticked. **The second session
shares the working tree**, which is why every commit here stages explicit paths.
