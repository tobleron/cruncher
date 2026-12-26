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

Recurring tasks are **project-reinforcing** work, not deliverables. The whole rule — the trigger, per-task
**gates** on what the round touched, the run order, the measured cost table, the short forms, the numbering and the
rule for adding one — lives in [`04_Recurring/_Recurring.md`](04_Recurring/_Recurring.md) and is not repeated here.
What this file binds is the two facts a reader of the queue needs before opening it: **they never go to `02_Done/`**
— no move, no status change, no completion note, because the record of a run is the work itself — and **a round is
a count, not an empty queue**: one every 20 commits (reader, 2026-12-27), because the earlier trigger was *pending
queue empty and the tag cut*, which measured 2026-12-27 had not fired once in fourteen days across **243** commits.

**What tells a session what is owed is a measurement, not a memory:** `python3 -I
_python_scripts/maintenance/recurring_check.py`, run by a `SessionStart` hook. It prints every row in run order
with its state and the figure behind it, and its suite asserts that **every file in the folder appears in the
table** — a row missing from the table is a row no session sees.

## Naming Convention

Each task gets its own file named with a **5-digit** priority prefix, and the **stage travels in the name as
`Stage<N>`**, where **N is the stage's number from the table below** — `<prefix>_Stage<N>_<name>.md`:

- `00001_Stage1_<name>.md` — highest priority
- `00050_Stage5_<name>.md` — medium priority
- `09999_Stage13_<name>.md` — lowest priority / nice-to-have

The reader, 2026-12-19: *"I still do not see the prefixed `XXXXX_Stage_N_Title`. (where N is the number of the stage)
in the in-progress tasks."* **`N` is read from the file's own `**Stage:**` field** against the table, so a name and the
field inside it cannot disagree — `00361_Stage2_…` is a file whose field says `extract`, which is stage 2. The stage's
name stays in the field, so the folder carries the number and the file keeps the word.

**The number stays the sequence** — the increment the task was filed as — because the reader, the same day: *"so as not
to destroy the sequence number of the tasks but just prefix the task name and calibrate it with `_STAGE_1_Better_Title`"*.

**The marker is on the six staged files, and no others.** The reader, when a wider pass was attempted: *"undo that, you
were supposed to only prefix 6 stage files right?"* So `00361`–`00366` carry `Stage<N>`, and the rest of the queue keeps
the name it was filed with. **A new file takes the marker when it is filed**; an older one is a record and is not
renamed for it, and a name in `02_Done/` that no longer resolves is a citation to fix rather than a file to move.

**`01_In_Progress/` holds the file being worked, and the reader says which one that is.** The reader, 2026-12-19:
*"ok, then move the rest of the tasks in pending and keep only that staged file inside in-progress so I can focus."* So
the folder holds **one** file — `00336`, the canonical edition and the markdown derived from it — and the **six**
marked files went back to `00_Pending/`.

**This reverses the rule landed earlier the same day**, which said the folder holds the marked files and nothing else —
*"Good now the rest which do not have the stage prefix inside in-progress move them to pending."* Both are the reader's
instruction and the later one stands, so this paragraph names the successor rather than leaving two statements. **What
survives from the earlier rule** is the part that is not about the folder: **a file's status line is left as it was when
it moves**, because each of those files already carries measured work and setting it to `TO_DO` would erase that record.

**The consequence is stated rather than hidden.** The folder now says *what is being worked on* and nothing else — one
file, chosen by the reader — so it no longer groups by stage, and the marker is not what sorts the queue. The stage
carries on in the file's own `**Stage:**` field, which is the statement that survives every change of folder.

**The file's own figures are corrected when it is focused on**, because the reader is about to work from them: `00336`'s
status line carried *"1 197 323 characters identical on both sides"*, which the 2026-12-19 measurement supersedes — the
two sides carry **1 212 067** and **1 209 019** over **31** canonical and **1 236** derived files, and the assembled
books are **540** words apart. A task file is living state, so its figures are updated; a session file is a dated
snapshot and never is.

Example files:
- `tasks/01_In_Progress/00361_Stage2_extract_the_reading_leg_repairs_the_scan.md` — carries the marker
- `tasks/00_Pending/00367_chunk_the_book_is_cut_into_clean_chapters.md` — filed before the marker
- `tasks/02_Done/00005_setup_systemd_service.md` — a record, and not renamed for it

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

**The one renumbering, made and then reversed** (2026-12-19). The six staged tasks carrying the reader's answers were
filed at `00361`–`00366` and so sorted **last** in a queue of 26 — the reader's question was *"are the tasks
prioritized properly?"*, and the honest answer was no: the prefix is chosen by urgency but assigned by filing date, and
the two disagree exactly where the newest decisions are concerned. They moved to the front at `00011`–`00016`, and then
came back, on the reader's second answer: *"so as not to destroy the sequence number of the tasks but just prefix the
task name and calibrate it with `_STAGE_1_Better_Title`"*.

**So the number is the sequence and the stage travels in the name.** The six are `00361`–`00366` again, each named
`<prefix>_<stage>_<title>`, which is what *Naming Convention* now states. **The trade is named rather than hidden:**
the six sort last again, and the reader gets the grouping the stage word gives instead of the front-of-queue position.

**What the round cost, stated rather than smoothed.** The commit subjects name the numbers as they stood when each was
filed, so the history carries `00361`–`00366`, then `00011`–`00016`, then `00361`–`00366` again — the trail of a task
whose number moved twice in one day, and it is a record rather than a defect. Rewriting those subjects would rewrite
commits already reachable from the reader's own branch, so the history keeps the old numbers as the record of when the
work was filed and the files carry the new ones.

**The sweep ran three times, and each pass found a different failure.** The first missed **23** files because a
word-boundary match does not fire where a number is followed by an underscore, which is how every *filename* citation
reads. The second swept the whole tree and rewrote digits that were **not** task numbers: `00013` in an old record is
usually a **chunk** — `00013_Statics and Equilibrium` — and `02_Done/_index.md` names six **archived** task rows
under the same digits, so **59** chunk citations and the index rows had to be restored from git and only the task
citations re-applied. The third found that the renumbering had moved the digits and left the titles, so **22** records
cited `00361_Stage2_the_reading_leg_…` against a file named `00361_Stage2_extract_the_reading_leg_…`, which resolves to nothing.
Measured after each pass: **0** stale numbers and **0** dangling citations.

**A renumbering is therefore a two-part edit, not one.** It moves the number *and* the title, and it touches only the
citations that mean a task. The check that catches all three is a filename citation resolved against the tree, not a
count of digits.

## The Queue Is One File Per Stage

The reader, 2026-12-19, on the shape the queue had by then: *"I still think that the tasks are not properly organized
for my project."* The measured reason was that the reader opens a folder of files with no grouping and finds out what
each one is by opening it. Six decisions land here, all taken in one round.

**One file per stage, within a folder.** A stage holds at most one file in `00_Pending/`, one in `01_In_Progress/` and
one in `03_Postponed/`. It is **per folder, not per tree**, because **7** stages already held files in more than one
folder — extract and model each held files in all three — and the lifecycle moves a file between folders rather than
merging it. Measured cost of the rule: `00_Pending/` **11 → 6**, `03_Postponed/` **21 → 8**.

**The exception, and its test.** A stage may hold **two** files where one **repairs the document** and the other
**reports on it** — a repair and a reading are different kinds of work, and merging them leaves one file whose closed
boxes say less about which kind of work they were. The reader's own pair is the case: the reading leg repairs a scan
and names the language (`00361`), and the nine page readings report what is wrong on pages (`00366`). **A third file in
one stage merges into the older of the two.** A count limit was offered and rejected: nothing about the work makes two
the right number.

**The folder wins when it and the status line disagree.** Measured before the rule: **10** files disagreed — 7 in
`00_Pending/` saying they were in progress and 3 in `02_Done/` saying the same, plus 1 cancelled. The status line is
rewritten to match the folder and **the old wording is kept beside it**, so a file that already carries measured work
does not lose the record of it. The alternative — the status line winning — was rejected because it grows
`01_In_Progress/` to **13** and undoes the grouping the reader asked for.

**A stage file carries every unit of work, as a checkbox.** One file per stage holds all of that stage's work, each
checkbox carrying the criterion the file it replaces stated. **A unit already measured lands as a closed box carrying
its figure**, and an unstarted one lands open — so the sweep's **12** closed and **259** open boxes arrive in the file
the reader works from rather than staying in a moved record. The merged file therefore opens with some boxes ticked,
and each carries the measurement that closed it.

**`04_Recurring/` is outside the rule**, stated once here: a standing job is gated on what a round touched and not on a
stage, so its **10** files carry no stage field and no marker. The alternative — giving them all the project stage — was
rejected because the stage would stop meaning anything for them.

**A citation of archived work names the number and says it is in the archive.** The repack moves **69** loose files
into `archived_tasks.tar.xz` and **49** citations across **15** live files point into that folder, so a path citation
would not resolve. A number and the archive resolve by lookup; leaving **49** dead links was rejected, and removing
every citation was rejected because the reason a figure was measured disappears with the file.

**The numbering of a merged file follows *Aggregating Task Files*** — the lowest number in the group keeps its name and
becomes the successor, and the rest are remarked and moved to `02_Done/`. No new rule is invented for it.

## Lifecycle Rules

### The Folder Binds, and the Field Follows It

**The folder a task file sits in is the truth, and its `**Status:**` field is written to match it**
(reader, 2026-12-25). Measured the same day: **30** files of **174** disagreed — **17** in `00_Pending/`
marked `IN_PROGRESS`, **6** in `02_Done/` carrying no status at all, and **3** in `01_In_Progress/`
marked `TO_DO`, `PENDING` and `IN PROGRESS`, the last of which is not a value this file defines.

So the allowed pairing is fixed and checked: `00_Pending/` → `TO_DO`, `01_In_Progress/` →
`IN_PROGRESS`, `02_Done/` → `DONE` (or `CANCELLED` where the file was cancelled), `03_Postponed/` →
`POSTPONED`. **`04_Recurring/` is exempt** — those files never move and carry no status. `tests/test_docs_consistency.py`
→ `test_task_folder_binds_over_the_status_field` holds the two in step, so a field that contradicts its
folder fails the suite rather than misleading the next session.

**A status line keeps whatever it carries after the status.** The date and the reason stay — the field
is corrected, not the record erased.

### Creating a Task
1. When the user asks to add a task, create a new `.md` file in `00_Pending/`
2. Use priority prefix based on urgency/importance
3. Use the template below exactly: header (Priority / Status / Stage / Created / Owner) plus Goal, Context,
   Steps, Verification, Notes. (One template — this list and the template used to disagree.)
4. **What earns a task: a feature, or a stage of a decision** — not a defect found while producing the edition. A
   defect is troubleshooting: it is fixed in the work and reported. It becomes a task only when the fix is a
   capability, or when it cannot be generalised over other books and the reader has to decide what to do about it.
   The reader, 2026-12-19: *"I do not want you to create tasks for the defects.. this is normal troubleshooting not
   feature requests that deserve tasks."*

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
   `docs/UI_Preferences.md` or both rebuild `ui/static/`.
   - **Aggregate when the file sets are disjoint.** Parallelise across areas — the Python side (`_python_scripts/`,
     `data/archive/`) against the frontend (`ui/frontend/`) — and run several tasks in one area when they touch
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
   - **No background work that uses the model.** The reader, 2026-12-26: *"no background task using the model.
     All foreground."* So the session's own model work runs in the **foreground** — the main session does it and
     waits for the result. Four lines follow from it:
     - **A sub-agent is the only model work that leaves the foreground**, one at a time, and only under the two
       conditions above: a file set disjoint from the main session's, and enough local CPU work to overlap its
       next step.
     - **`Workflow` is not run on a custom/local model.** It spawns many agents from one call and runs in the
       background by default, and the hook watches only the `Agent` tool, so nothing would cap it — the fan-out is
       ruled out by this text and not by enforcement.
     - **Background is left for work with no model in it**: the Telegram watcher (`AGENTS.md` → *The reader is on
       Telegram*), and a long build or test run moved aside. Those take no inference, so the single-slot pipe is
       untouched by them.
     - **The exception is the product's own model passes** (the reader's own qualification, the same day): the local
       model configured in Cruncher — Gemma, vision included — reading a page for the book restoration itself. That
       is the pipeline's work and not the session's, so a restoration run may go off to the side while the session
       takes its next step.
   - **Serialise on the shared documents.** `docs/UI_Preferences.md` (every UI decision appends a numbered section) and
     `ui/static/` (every frontend change rebuilds the bundle) are single-writer files: whichever task lands last
     writes them, and the other waits.
   - **Say what was aggregated and why** in the completion note, and keep the priority prefixes as the order they
     were filed in — running two tasks together does not reorder the queue.
4. Keep in `02_Done/` for reference (don't delete)
5. **Leave `02_Done/_index.md` alone.** The index maps the **archive**, not the folder: a completed task gets
   its row when the compression run (`04_Recurring/00005`) moves it into `archived_tasks.tar.xz`, not when it
   is completed.

### Aggregating Task Files

**Several files become one, and the originals are remarked rather than edited.** The reader, 2026-12-19: *"Aggregate
the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just
remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

1. **Create the successor with a new number** in `00_Pending/`, carrying a **Progress** section of checkboxes — one
   per unit of work, each with the criterion the original file stated. The checkbox carries the criterion, not a
   paraphrase of it, so the successor is measurable where the file it replaces was not.
2. **Remark each original** with one line under the header naming the successor's filename, and the reader's own
   wording beneath it. Nothing else in the file changes.
3. **Move each original to `02_Done/`** and take its status off `TO_DO`, keeping the note it already carried — so the
   folder and the line inside it say the same thing.
4. **Name the successor in the file that filed them**, so a task whose Context pointed at the originals does not leave
   a stale pointer behind.

**A file that belongs to two aggregations names both**, and the count is not double-read: `00359` is the capability in
`00361` and the reading in `00366`, and its remark names both.

**Why the originals are kept rather than edited.** A moved file is the record of what was asked, and the successor is
the record of what is being built. Editing the original would leave one file answering two questions.

### The Second Aggregation, Over the Whole Queue (2026-12-19)

The reader, the same day and after the six above: *"After renaming with the prefix properly keep the stage tasks in
in-progress folder and the rest keep them in pending. After you put the rest in pending folder, aggregate these tasks
into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside
them that they were aggregated."*

**Two moves, in this order.** The **six** staged tasks `00361`–`00366` moved from `00_Pending/` to
`01_In_Progress/`, which is where the reader wants them and where a task with work already described belongs. Then the
**remaining 20** pending files were aggregated into **four** successors — `00367` (stage `chunk`, from **10**),
`00368` (stage `publish`, from **5**), `00369` (stage `extract`, from **2**), `00370` (stage `project`, from **2**) —
and those **19** files were remarked and moved to `02_Done/`.

**How few is few, stated as a criterion rather than a number.** A group is **one concern the reader can name**, and
the group takes the stage of its first file with the rest named in its Context. That is what produces four rather
than one: the four concerns are *the cut*, *the finished edition the reader holds*, *the first read of a document*,
and *the project's own work*. Merging further would put a chunk writer and a publisher in one file, which is the
merge the stage field exists to prevent.

**A task with no partner is not moved.** `00304` is the only pending file left standing alone, and it stays in
`00_Pending/` — moving it to `02_Done/` and filing it again under a new number would change its name and nothing else,
which is churn rather than aggregation. The queue holds **5** files after the round: `00304` and the four successors.

**The counts, measured.** `00_Pending/` **26 → 5**, `01_In_Progress/` **6 → 12**, `02_Done/` gained **19**. Every
moved file carries exactly one remark naming the file it went into, and every citation of a moved file resolves.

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
as `_python_scripts/maintenance/repack_done.py`, run at a round close gated on the loose count exceeding 20 (`_Recurring.md`).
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
**Stage:** <one of the thirteen below>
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

## The Thirteen Stages

**A task carries the stage it works on**, because the queue is ordered by priority alone and two tasks in the same
folder can belong to different halves of the pipeline — so nothing in the file says which half. The first twelve are
the pipeline's own order (`AGENTS.md` → *Processing Workflow*) with one name per stage, and they are named after the
workspaces the codebase already has (`Cargo.toml` → workspace members) rather than invented for this file:

| # | Stage | What it is | Carried by |
| --- | --- | --- | --- |
| 1 | **ingest** | The archive check, the checksum, and never re-processing a file already archived | `crates/cli` |
| 2 | **extract** | Reading the document into the schema-versioned JSON; the readers and the OCR leg | `crates/extract` |
| 3 | **structure** | The outline, the heading detection, and the page-range map | `crates/chunk` |
| 4 | **chunk** | The two editions of the same blocks — the canonical and the derived | `crates/chunk` |
| 5 | **summarize** | Per-chapter and per-document summaries | `crates/summarize` |
| 6 | **archive** | The entry, its checksum, the packing and the rollback store | `crates/archive` |
| 7 | **index** | The search index built and cached for retrieval | `crates/search` |
| 8 | **retrieve** | The two hit paths — keyword and the concept graph | `crates/search`, `crates/chat` |
| 9 | **editorial** | The polished pass and the defects it repairs | `crates/editorial` |
| 10 | **publish** | The assembled book and its printed and ebook editions | `crates/publish` |
| 11 | **model** | The endpoint, the passes, and the run-time configuration | `crates/llm` |
| 12 | **app** | The interface and the relay in front of it | `ui/` |
| 13 | **project** | The work that is not a stage — the task files themselves, the audits over the whole repository, the operational scripts | none |

**Four facts the list needs beside it, so the table is not read as the crate list:**

- **`crates/cli` and `crates/phases` are carriers, not stages.** Every command goes through the binary and the job
  runner schedules the stages, so a task about either is filed under the stage whose work it changes.
- **`crates/ocr` is a sub-concern of extraction** and not a stage of its own (`Cargo.toml` says so), so an OCR task
  is stage **2**.
- **A task that spans stages takes the first one it changes**, and names the rest in Context — the field is one
  value, and a queue that cannot be read is the failure this field exists to prevent.
- **Three stages carry nothing today.** Measured 2026-12-19 over the **69** active files — 42 pending, 6 in
  progress, 21 postponed — **ingest**, **archive** and **index** hold no task, while **extract** carries **14** and
  **chunk** **12**. The empty rows are the queue's shape, not an error in the list: nothing is queued on the
  checksum, the entry or the index build because those legs are running and not being worked.

**The field is set when the task is created** (*Creating a Task*, step 3) and updated when the work moves to a
different stage, which is what a mid-task request does: the request lands in the folder and the stage changes with
it, so the file keeps saying where the work is.
