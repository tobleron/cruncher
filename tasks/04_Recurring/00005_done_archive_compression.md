# 00005 — Compress the oldest `02_Done/` tasks (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-12
- **Owner:** Claude Code
- **Rules:** `tasks/_Tasks.md` → *Archiving `02_Done/`*

## Goal

Keep `tasks/02_Done/` readable while the history grows: **the newest 20 task files stay loose**, and every
older one is compressed into **one** archive, `tasks/02_Done/archived_tasks.tar.xz`. `tasks/02_Done/_index.md`
keeps **one line per task** — its filename inside the archive, plus a one-line description — so the whole
history stays findable.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty) and never completes. `02_Done/`
grows by one file per completed task, so the folder needs a standing rule rather than a one-off cleanup.

## Steps

**Gate:** runs only if the loose count in `tasks/02_Done/` exceeds 20 (`_Recurring.md` table);
at 20 or fewer, verify-only (archive member count == `_index.md` rows) and stop.

1. List `tasks/02_Done/*.md` in filename order (sort by filename, not mtime — the prefix *is*
   the record). The **last 20** stay loose; everything before them is archived. `_index.md`
   is not a task file and is never counted or archived.
2. Run the repack script — the procedure is code now, not six manual steps:
   `portable_tools/venv_data_cruncher/bin/python -I _python_scripts/maintenance/repack_done.py --old <existing-archive> --new <output-archive> --index tasks/02_Done/_index.md --done tasks/02_Done --loose <explicit paths that stay loose>`.
   Pass paths as arguments (never an unquoted `$OLDER` list — zsh does not word-split it, and the
   script fails with `OSError: [Errno 63] File name too long`); `--loose` takes explicit paths.
   The script writes the archive with `tarfile` (`w:xz`), each file at its own name inside, and
   rewrites `_index.md` from `tar -tJf` so the index can only contain what the archive holds —
   one row per archive member, oldest first, description from the file's own `# <title>` and
   Status (`status_label()`; see the run log below).
3. Remove the archived files from `02_Done/` **only after** the archive is written and verified
   (`tar -tJf` lists them; the count matches the expected set). The script's run log in this file
   records the split used; `git status` must show removals only under `02_Done/`.
4. Commit before and after (the archive is a binary file — say so in the message), staging
   explicit paths only.

## Verification

- `tar -tJf tasks/02_Done/archived_tasks.tar.xz | wc -l` equals the number of archived files.
- `ls tasks/02_Done/*.md | wc -l` is 20 or fewer.
- `_index.md` has one row per **archive member**, and the row count equals `tar -tJf … | wc -l`.
- A round trip: extract one archived file into a fresh directory and `diff` it against git's copy.

## Run of 2026-12-13 (round 2)

**40** loose task files → the newest 20 (`00220` … `00245`) stay loose and 20 more (`00111` … `00219`) went into
the archive: **218 members**, **218 index rows**. The 198 pre-existing rows are kept verbatim; 20 were derived
from each file's own `# <title>` and Status. Round trip verified byte for byte against git's copy.

Two things the run changed rather than repeated:

- **The repack script now lives in the repository** — `_python_scripts/maintenance/repack_done.py`, with
  `tests/test_repack_done.py`. It was written into `/tmp` on the previous run and rewritten every round, which
  is the wrong home for work that recurs.
- **Row descriptions are normalised to the house style.** The first run published
  `Fix the shell helper scripts (** DONE (2026-12-13))` into a table whose other 198 rows read
  `Title (DONE)`. `status_label()` strips the markdown markers and the date parenthetical and keeps any prose
  after an em dash — `CANCELLED — moot: the Python web app retired` — because the reason is the finding.

**Invoking it:** `--loose` takes explicit paths. zsh does not word-split an unquoted expansion, so a
`$OLDER` list arrives as one argument and the script fails with `OSError: [Errno 63] File name too long`.

## Notes

- **Nothing is deleted.** Git history holds every file that was ever loose, and the archive is reproducible
  from it, so a run is reversible.
- The reader asked for "keep only the last 20 in one compressed file"; this file records the reading used —
  the newest 20 stay loose, the older ones go into the single archive — so a later session can correct the
  intent in one place rather than re-deriving it.
- `_index.md` is the map, not a duplicate of the content: one line per archived task, no bodies. It does not
  list the loose files — those are found by listing `02_Done/` (task 00177).