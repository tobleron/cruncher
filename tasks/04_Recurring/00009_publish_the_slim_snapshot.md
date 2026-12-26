# 00009 — Publish the slim snapshot to GitHub (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-14
- **Owner:** Claude Code
- **Rules:** `README.md` → *Publishing to GitHub*; the procedure itself is `_python_scripts/publish_github.py`

## Goal

Keep `github.com/tobleron/cruncher` in step with the work: the public mirror carries the **committed HEAD
tree minus runtime data and the archive's book texts**, as one snapshot commit force-pushed over `main`, while
the local repository keeps its full history untouched as the rollback source.

## Why it recurs

The mirror is a *derived* artefact — a projection of HEAD, not a second history — so it goes stale exactly
the way a build output does: nobody pushes it until somebody notices. That is what happened. The reader asked
on 2026-12-14 whether there were push instructions at all, having seen GitHub a day behind: there were none in
`README.md` or `AGENTS.md`, only the completion note of task `00221` (2026-12-13), and **104 local commits**
had accumulated unpublished. A standing file plus a script is the fix; a note in a finished task is not.

## Steps

**Gate:** runs at a round close, and any time the mirror is measurably behind — the check is
`gh api "repos/tobleron/cruncher/commits?per_page=1"`, compared against the round's own commits.

1. Commit the round's work first. The snapshot is built from **committed** HEAD, so anything uncommitted is
   omitted by construction; `_python_scripts/publish_github.py` prints the paths it is leaving out rather than hiding
   them, and those printed paths are the check that nothing was forgotten.
2. `python3 _python_scripts/publish_github.py --dry-run` — build and report. It reports the HEAD commit, the file and
   byte counts, which exclusion patterns matched, and whether the mirror's `LICENSE` had to be carried over.
3. `python3 _python_scripts/publish_github.py` — commit the snapshot as its own root (identity
   `tobleron <24490704+tobleron@users.noreply.github.com>`) and force-push `main`. Auth is the existing `gh`
   login over HTTPS; nothing else is configured, and no remote is set in the local repository.
4. Verify against the mirror, not against the script's own exit code:
   `gh api "repos/tobleron/cruncher/commits?per_page=1"` shows the new commit, and a fresh
   `gh repo clone` runs `_python_scripts/check_frontend.py`, `_python_scripts/chunking/chunk_format.py archive` and
   `crunch --list-archives`.
5. Record the figures in the round's session note (`sessions/`) — the commit sha, the file and byte counts,
   and any path the script said it was leaving out.

## Verification

- The mirror's newest commit is the snapshot commit the run printed, and its tree has no `ui/data/`, no
  `conversations.json` / `study_notes.json`, no derived `data/output/*.json` reports and no `data/archive/*/chunks/`.
- The local repository's history is unchanged: `git rev-list --count HEAD` before and after the run is the
  same number, and no branch was rewritten.
- The snapshot's file count is the tracked count minus the excluded ones (`git ls-files | wc -l` minus
  `git ls-files -- 'data/archive/*/chunks/*' | wc -l`).

## Run log

**2026-12-14 (first run, the one that filed this file).** Pushed. The mirror's `main` is now `d2e1a3af`
("CRUNCHER — public snapshot of 5bbde896", 2026-12-14T10:34Z), built from HEAD `5bbde896` at **518 files,
14.5 MB** — against a tracked tree of **4 681 files, 64 MB**, with `data/archive/*/chunks/` (4 166 files, 50 MB of
book text) excluded. Verified against the mirror rather than the script's exit code: `gh api` on the tree
returns **629 entries, 0 under `data/archive/*/chunks/`, 0 under `ui/data/`, `LICENSE` present**; CI run
`49266369751` started on the new commit. The mirror was at `0c0bc1f6` (2026-12-12T23:48Z) — "feat: accept
Markdown as an input format" — which is **not a local object**: the mirror's history is snapshot history,
re-rooted, so it shares no commit with this repository and can only be compared by date. `LICENSE` (1 211
bytes) was carried over from the mirror because the local tree holds no copy and a force-push would delete it.

One operational fact the run recorded: **the first push attempt failed on the network**, not on the procedure —
`fatal: unable to access 'https://github.com/tobleron/cruncher.git/': Failed to connect to github.com port 443
after 75080 ms`, while `curl -sI https://github.com` returned 200 in the same minute and `gh api` had worked
minutes earlier. The identical retry succeeded, so a failed publish is worth retrying once before it is read as
a defect in the script. The script is idempotent by construction: every run rebuilds from HEAD into a fresh
temp directory.

Two things the first run established rather than assumed:

- **The mirror's commits are not this repo's commits.** `git cat-file -t 0c0bc1f6` fails locally, so "is the
  mirror behind?" can only be answered by dates, never by `origin/main..HEAD` — there is no `origin` here
  (`git remote -v` is empty) and no shared ancestry to compare.
- **The script, not the note, is the procedure.** `00221` recorded the steps in its completion note; running
  them again from prose is how the mirror went a day stale. `_python_scripts/publish_github.py` carries them, with
  `--dry-run` so the numbers are visible before anything is pushed.

## Notes

- **The snapshot is public and slim by design.** The rejected alternative (task `00221`) was the full-history
  push: a 252 MB pack publishing 211 conversations and the deleted book library to a public repo.
- **`ui/static/` is included.** The same task recorded the deviation: excluding the prebuilt bundle saved ~1 MB
  and broke the turnkey clone, so the project convention (ship it prebuilt) wins.
- Nothing here is versioned or tagged: a tag names a commit, and the snapshot commit is a fresh root with no
  counterpart in the local history (`docs/CHANGELOG.md` → the tag policy).