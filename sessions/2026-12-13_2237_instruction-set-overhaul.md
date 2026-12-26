# Instruction-set overhaul: sessions system, `AGENTS.md`, dedup, gated recurring round

- **When:** 2026-12-13 22:37 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `dd78f484` before this
  session's commit (subject search finds it; two other-lane commits landed mid-session, see
  Decisions)
- **Goal of the session:** Analyse all instruction markdown (`AGENTS.md`, `tasks/_Tasks.md`,
  recurring tasks, `Session.md` files) for efficiency waste, then implement every
  recommendation: a `sessions/` system, the all-caps `AGENTS.md` rename, dedup of repeated
  rules to one canonical home each, diff-gated recurring tasks, and the small fixes.

## Summary of progress

Done. The instruction set now has one home per rule: `AGENTS.md` (213 lines, was 235) keeps
only always-loaded bindings and points; procedures live in `tasks/_Tasks.md`, recurring
trigger/gates/costs in `tasks/04_Recurring/_Recurring.md`, UI decisions in
`UI_Preferences.md`, measurements in task records. Recurring tasks are gated on the round's
diff. The root `Session.md` is deleted and replaced by timestamped notes in `sessions/`,
starting with this file. Four other lanes' uncommitted work in the same tree (UI
components, the `00001` recurring run, untracked `crates/` + `scripts/extract_service.py`,
pending tasks `00246`–`00248`) was left untouched and is not in this commit — with one
exception noted under Decisions.

## What was done

- `sessions/_Sessions.md` — new instruction for writing session notes: naming
  (`YYYY-MM-DD_HHMM_<slug>.md`), template (progress summary, what was done, decisions,
  verification, open items, next steps), never-edit-history rule.
- `Session.md` (root) deleted; `docs/Session.md` moved to
  `sessions/history/2026-12-10_repo-analysis.md` with a superseded banner; `docs/Plan.md`
  kept in place with a superseded banner.
- `Agents.md` → `AGENTS.md` (`git mv` via an intermediate name — the filesystem is
  case-insensitive, so a direct case rename does not register). Every living reference
  updated (README, `UI_Preferences.md`, recurring `00004`/`00007`/`00008`, postponed
  `00238`/`00241`/`00242`, `00244_rust_migration.md`); `tasks/02_Done/` records and the
  archived tarball keep the old spelling as history.
- `AGENTS.md` deduped: Task Management, UI Preferences, Chunking Strategy and Processing
  Workflow now state the binding + pointer; measured detail (`00207`, `00215`) stays in
  those tasks' records. Sessions pointer added (`AGENTS.md` → *Sessions*).
- `tasks/_Tasks.md`: recurring section deduped to `04_Recurring/_Recurring.md` with the
  trigger redefined as a **round close** (pending empty *and* `round-<n>` tag cut);
  Archiving section deduped to `00005` + script; duplicate step `4` in *Completing a Task*
  renumbered to 5; *Creating a Task* aligned to the template; `_index.md` "keeps it on
  top" claim corrected (`_` sorts after digits in byte order); cite-by-filename rule added
  for shared numbers; `ONE_AGENT_SLOTS=2` clarified (name from the one-at-a-time cap,
  value is the cap).
- `tasks/04_Recurring/_Recurring.md`: gate column on the short-form table; round diff
  computed once and shared; market searches every fourth round; gated-out = skipped, not
  failed.
- `00002`–`00008` (and `00001`, see Decisions): `**Gate:**` line in each short form;
  `00007`/`00008` market-search cadence; `00005` steps shortened to the scripted
  `scripts/tasks/repack_done.py` procedure with a >20 loose-count gate.
- `README.md`: `sessions/` in the structure tree.
- `tests/test_docs_consistency.py`: +4 tests — case-exact tracked filename via
  `git ls-files`, sessions-system invariants, living counts (lib modules, palettes)
  asserted against the tree, recurring Gate lines present. Dual `AGENTS.md`/`Agents.md`
  fallbacks removed.

## Decisions

- **Dedup means one canonical home per rule.** The same fact written in three living docs
  must be edited in three places and drifts in the meantime (the mid-task-request rule
  literally said "written in both files"). Deduped files now point at the home instead of
  repeating it; always-loaded `AGENTS.md` keeps only what must be known before opening the
  canonical file.
- **`00244` was not renumbered.** The number is shared (`00244_subagent_concurrency_cap_of_two.md`
  in `02_Done/`, `00244_rust_migration.md` in `01_In_Progress/`). Renaming an in-progress
  task whose crates are untracked in this tree would collide with the active lane, and the
  prefix is the priority sort key, not a unique key — so living docs now cite the ambiguous
  task **by filename**. A renumber, if ever wanted, belongs to that task's close-out.
- **`tasks/04_Recurring/00001_architecture_audit.md` carried an uncommitted run from
  another session** (the round-2 short-form run, plus filed `00246`–`00248`). Its Gate
  line was added in place but the file was **excluded from this session's commit paths** —
  committing it would land the other session's run under this session's subject. In the
  event the other lane committed it first (`dd78f484`, "the architecture audit for the
  round, and three splits filed"), Gate line included; `aa05b468` likewise swept this
  session's staged rename/deletions (`Agents.md` → `AGENTS.md`, root `Session.md` deleted,
  `docs/Session.md` moved) and the `00002` Gate line. The shared index is shared: staged
  renames can land under another session's commit. Pathspec commits (below) are the
  mitigation for the rest.
- **`ONE_AGENT_SLOTS` was not renamed** in the hook (`~/.claude/hooks/one-agent-at-a-time.sh`,
  outside the repo): the variable is historic, the value `2` is the cap, and the docs now
  say exactly that. Renaming an env var the hook reads would break the gate for no gain.

## Verification

- `portable_tools/venv_data_cruncher/bin/python -I -m unittest discover -s tests -t . -p 'test_docs_consistency.py'`
  → **14 tests OK** (10 previous + 4 new).
- Full suite re-run recorded in the commit/close-out of this session.
- Grep: no `Agents.md` (mixed case) remains in living docs outside `sessions/history/`
  and `tasks/02_Done/` records.
- `AGENTS.md` 235 → 213 lines; `tasks/_Tasks.md` → 176 lines (recurring + archiving
  procedures moved to their canonical files, much of _Tasks unchanged in substance).

## Open items / blocked on

- Nothing carried over from this session: the `00001` run and this session's
  rename/deletions/`00002` Gate line landed in `dd78f484`/`aa05b468` from the other lane.
- Untouched by design: UI lane files, `crates/`, `scripts/extract_service.py`, pending
  `00246`–`00248`, in-progress `00244_rust_migration.md` (one case-only reference update
  to `AGENTS.md` landed in it).

## Next steps, in order

1. Commit this session's files by explicit path (never `git add -A` — other lanes share
   the tree).
2. Next round close: cut the `round-<n>` tag, compute the diff once, run gated recurring.
3. When the `00001` lane commits, confirm its Gate line survived (test covers it).
