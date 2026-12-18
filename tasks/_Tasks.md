# CRUNCHER Task Management

## Directory Structure

```
tasks/
├── 00_Pending/       # Pending tasks (sorted by priority: 00001 highest, 99999 lowest)
├── 01_In_Progress/   # Active work-in-progress tasks
├── 02_Done/          # Completed tasks (for reference) — newest 20 loose, older ones
│   │                 # compressed into archived_tasks.tar.xz (see *Archiving 02_Done*)
│   ├── _index.md     # one line per archived task only (the `_` marks it as not a task file:
│   │                   # excluded from numbering and from the loose-20 count; it does not sort
│   │                   # first in byte order — `_` follows the digits — so find it by listing)
│   └── archived_tasks.tar.xz
├── 03_Postponed/     # Deferred tasks (kept out of the active rotation)
└── 04_Recurring/     # Project-reinforcing tasks that never complete (see below)
```

The folder names were renamed on 2026-12-11 from `000_to_do/`, `001_in_progress/`, `002_done/`,
`postponed/` to the `00`–`03` scheme above; `04_Recurring/` was added the same day. The numeric
prefixes keep alphabetical order equal to the lifecycle order. Historical task files (especially in
`02_Done/`) still mention the old folder names — those are records, not instructions to follow.

## Recurring tasks (`04_Recurring/`)

Recurring tasks are **project-reinforcing** work, not deliverables. The whole rule — the round-close
trigger, per-task **gates** on what the round touched, the measured cost table, the short forms, the numbering
and the rule for adding one — lives in [`04_Recurring/_Recurring.md`](04_Recurring/_Recurring.md) and is not
repeated here. What this file binds is the one fact a reader of the queue needs before opening it: **they never
go to `02_Done/`** — no move, no status change, no completion note, because the record of a run is the work
itself.

## Naming Convention

Each task gets its own file named with a **5-digit** priority prefix:
- `00001_<name>.md` — highest priority
- `00050_<name>.md` — medium priority
- `09999_<name>.md` — lowest priority / nice-to-have

Example files:
- `tasks/00_Pending/00001_deploy_brute_gen.md`
- `tasks/01_In_Progress/00010_fix_telegram_report.md`
- `tasks/02_Done/00005_setup_systemd_service.md`

**The width must stay uniform.** Priority is read by sorting the filenames, so a mixed-width set
breaks the ordering: `00100_x.md` sorts *before* `00099_y.md` (character `1` < `9` at index 1), which
would put a later task ahead of an earlier one. Normalized to 4 digits on 2026-12-10 and widened to
5 digits on 2026-12-11 ("the tasks may increase over time"); every existing file was renamed to the
new width with `git mv`, so the historical set and `03_Postponed/` all follow the same width.

Two tasks may legitimately share a prefix when they have equal priority (`00039_*` is such a pair);
the prefix orders work, it is not a unique key. **Cite a task by filename, not bare number,** whenever
its number is shared — `00244` names both `tasks/02_Done/00244_subagent_concurrency_cap_of_two.md` and
`tasks/01_In_Progress/00244_rust_migration.md`, so "task 00244" alone is ambiguous. (Numbers are not
renumbered to fix this: priority is the sort key, and an in-progress task's number is referenced by its
own commits and by untracked work in the tree.)

## Lifecycle Rules

### Creating a Task
1. When the user asks to add a task, create a new `.md` file in `00_Pending/`
2. Use priority prefix based on urgency/importance
3. Use the template below exactly: header (Priority / Status / Created / Owner) plus Goal, Context,
   Steps, Verification, Notes. (One template — this list and the template used to disagree.)

### New Request During a Task in Progress
If a new request arrives while a task is `IN_PROGRESS`, do not pause the current work:
1. Create a task file for the request in `00_Pending/` with its priority prefix and the standard template sections.
2. Continue the in-progress task until it completes, is cancelled, or is postponed.

### Starting a Task
1. Move file from `00_Pending/` to `01_In_Progress/` (rename if needed for ordering)
2. Update status to "IN PROGRESS"
3. Work on the task, updating as you go

### Completing a Task
1. Move file from `01_In_Progress/` to `02_Done/`
2. Add completion note with what was done and how to verify
3. **Check what is left for parallel work.** Before taking the next task, read `00_Pending/` and ask which of the
   remaining tasks touch **disjoint files** — then they can run at the same time instead of one after another. The
   test is the file set, not the topic: two tasks about different parts of the UI still collide if both append to
   `UI_Preferences.md` or both rebuild `ui/static/`.
   - **Aggregate when the file sets are disjoint.** Parallelise across areas — the Python side (`scripts/`,
     `archive/`) against the frontend (`ui/frontend/`) — and run several tasks in one area when they touch
     different files.
   - **But capped on a custom/local model: one agent per task.** The endpoint is a single-slot pipe —
     verified 2026-12-13 (`total_slots = 1` on the local llama-server; LiteLLM routes qwen4 to one remote
     llama-server), and 23 sub-agent spans that day ran median 96 min with up to 6 concurrent, i.e. queueing,
     not parallel generation (see `00244_subagent_concurrency_cap_of_two.md` in `02_Done/` for the original
     two-cap measurement and the fourth agent stalling). So: the main session works the task itself, plus
     at most **one** sub-agent at a time (`ONE_AGENT_SLOTS=1` in `~/.claude/hooks/one-agent-at-a-time.sh` —
     the name dates from `00243_one_agent_at_a_time_on_one_local_model.md`; hook-enforced for custom models),
     and only when its file set is disjoint *and* large enough that local CPU work (builds, test runs)
     overlaps the main session's next step. Everything else: inline, fold into one turn, no sub-agent.
     Never two or more sub-agents at a time on a custom/local model. The main Claude models are not gated.
   - **Sub-agents run in sequence, not in parallel.** One slot means a second sub-agent started beside the
     first does not generate concurrently — it queues, so the pair takes the sum of both waits and each one's
     latency grows. So a second sub-agent is launched only after the first has reported; work that could run
     beside it goes **inline in the main session** (read the files, run the checks) rather than being fanned
     out and waited for. Parallel *tool calls within one turn* are unaffected — those are one conversation.
   - **Serialise on the shared documents.** `UI_Preferences.md` (every UI decision appends a numbered section) and
     `ui/static/` (every frontend change rebuilds the bundle) are single-writer files: whichever task lands last
     writes them, and the other waits.
   - **Say what was aggregated and why** in the completion note, and keep the priority prefixes as the order they
     were filed in — running two tasks together does not reorder the queue.
4. Keep in `02_Done/` for reference (don't delete)
5. **Leave `02_Done/_index.md` alone.** The index maps the **archive**, not the folder: a completed task gets
   its row when the compression run (`04_Recurring/00005`) moves it into `archived_tasks.tar.xz`, not when it
   is completed.

### Canceling a Task
1. Move file from `00_Pending/` to `02_Done/`
2. Add "CANCELLED" prefix or note why it was skipped

### Postponing a Task
1. Move file from `00_Pending/` to `03_Postponed/`, keeping its priority prefix
2. Set status to "POSTPONED" and note the precondition that blocked it
3. When the precondition is met, move it back to `00_Pending/` and set status "TO_DO"

### Running a Recurring Task

`04_Recurring/_Recurring.md` owns all of it — the trigger, the round's diff computed once, each file's gate,
what a gated-out file means, and where the files stay afterwards. Nothing here restates it (the two copies
drifted the first time a gate changed). What this file binds is only that a recurring task is **run at a round
close and never completed**: no move, no status change, no completion note.

### Archiving `02_Done/`

**The definition is the newest 20 loose files stay in `02_Done/`; every older one is compressed into the single
`tasks/02_Done/archived_tasks.tar.xz`, and `_index.md` holds one row per archive member only.** Nothing is
deleted — git history holds every loose copy, so a run is reversible — and a still-loose task has no row until a
compression run archives it.

**The procedure, the counts and the verification are `04_Recurring/00005_done_archive_compression.md`**, scripted
as `scripts/maintenance/repack_done.py`, run at a round close gated on the loose count exceeding 20 (`_Recurring.md`).
This section states the shape only, so the two do not drift apart when either changes.

## Reading Tasks

**Always check `tasks/00_Pending/` and `tasks/01_In_Progress/` first** when starting work. The task with the lowest priority number is the highest priority. Don't guess — read what's in the folder.

Looking for work that is already finished: read `tasks/02_Done/_index.md` — one line per **archived** task,
with the filename it has inside the archive. Anything still loose sits directly in `02_Done/`; everything else
is inside `tasks/02_Done/archived_tasks.tar.xz`, and you extract it to read a single task
(`tar -xJf tasks/02_Done/archived_tasks.tar.xz -C <directory> <path-inside>`), never into the folder itself.
See *Archiving `02_Done/`* above and `04_Recurring/00005`.

**Context hygiene (added 2026-12-14).** A session's window is also spent by tool results, and
the spent stays in every later request — whole-file reads and unfiltered command output are
the recurring costs. Read large files by range (`offset`/`limit`, or `grep` to locate first),
cap shell output at the source (`head`/`tail`/`wc`, filters before dumps — never a full diff,
test log or JSON payload into context), and do not re-read a file already read this session
unless it changed. This is a consumption rule, not a style preference: at a correct window it
is the difference between compacting daily and compacting hourly (measured 2026-12-14 on a
32k-pinned session — the pin itself was the bug; see `sessions/2026-12-14_1854_claude-ctx-pin.md`).

## Task File Template

```markdown
# <Task Name>

**Priority:** XXX (lower = more urgent)
**Status:** TO_DO | IN_PROGRESS | DONE | CANCELLED | POSTPONED
**Created:** YYYY-MM-DD
**Owner:** Agent / User

## Goal
What this task should accomplish (1-2 sentences).

## Context
Background information, relevant files, current state.

## Steps
1. Step one
2. Step two
3. ...

## Verification
How to confirm the task was done correctly.

## Notes
Anything else worth remembering about this task.
```
