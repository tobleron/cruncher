# Sessions

Timestamped session notes: one file per session, so progress can be tracked
without re-deriving it from git log, task files and chat transcripts. This file
is the instruction for writing them; it is not itself a session note. The
leading `_` marks it as **not a session file** (excluded from the chronological
listing below, the same convention as `tasks/02_Done/_index.md`).

**Living state stays elsewhere.** These notes are dated snapshots: `AGENTS.md`
holds the standing rules, `tasks/` the work queue, and git history the commits.
A session file going stale is expected — never edit an old session file to
"fix" its numbers. If a correction or follow-up is needed, write a new session
file and link back. Historical session documents from before this system live
in [`history/`](history/) (see there).

## When to write one

At the close of a session (or before a handoff, a lane switch, or a long
pause), whenever any of these is true:

- deliverable tasks were completed, filed, postponed or cancelled;
- a decision was made that a future session would otherwise re-litigate;
- measurements, verification results or open questions were produced that are
  not already recorded in a task file or a commit body;
- work is handed to another session/agent (the other lane, a sub-agent, or
  the next day's session).

A purely conversational turn that changes nothing needs no session file.

## Naming

```
sessions/YYYY-MM-DD_HHMM_<slug>.md
```

- Local time at writing, 24-hour, e.g. `2026-12-13_2235_docs-instruction-overhaul.md`.
- The timestamp prefix makes `ls sessions/` a chronological index, newest
  last — there is no separate index file to maintain, and no `_index.md` to
  drift (the lesson of `tasks/02_Done/_index.md` is that an index must be
  rebuildable from the thing it indexes; a directory listing is).
- `<slug>` is kebab-case, a few words naming the session's main thread.

## Template

```markdown
# <Session title>

- **When:** YYYY-MM-DD HH:MM (local)
- **Branch / HEAD at close:** `<branch>` at `<short-hash or "uncommitted work listed below">`
- **Goal of the session:** one or two sentences.

## Summary of progress

What the session set out to do and where it got: done / partly done / blocked,
in a few sentences. This is the paragraph a fresh session reads first.

## What was done

- Each change with its file(s) and commit subject (hash optional — git log is
  reachable from the subject; if the session file is committed together with
  the work it describes, say so rather than inventing a hash).
- Tasks moved between folders, filed, or cancelled, **by filename** (numbers
  alone are ambiguous — see `tasks/_Tasks.md` → *Naming Convention*).

## Decisions

- Decision + why, including alternatives rejected. A decision recorded here
  must also land in its canonical home in the same session if one exists
  (`AGENTS.md`, `UI_Preferences.md`, a task file, an ADR) — this file points,
  it does not become a second copy of the rule.

## Verification

- Exact commands run and their outcomes; numbers are measured figures with
  their viewport/command stated, never copied from an earlier note.

## Open items / blocked on

- What is unfinished and what unblocks it (a precondition, a reader decision,
  another lane's landing). Name the file it is tracked in, if any.

## Next steps, in order

1. The next session's first moves, in order — the same discipline as
   `Session.md` §4 had, kept because it works.
```

## Rules

- **One file per session.** A session that spans a lane switch or a round
  close still gets one file; use the sections, not extra files.
- **Never rewrite history.** Old session files are records. Corrections go in
  a new file that links to the old one.
- **Measured, not remembered.** Every figure (counts, timings, hashes of
  files) is re-measured in the session that writes it, or cited to the
  command that produced it. A copied number with no source is how stale
  counts enter living docs (`tasks/04_Recurring/00006` step 6 exists because
  of exactly this).
- **No secrets, no absolute user paths** in session files: no keys, tokens,
  and no home-directory prefix — repo-relative paths only.
- **Commit it with the work.** The session file is part of the session's
  deliverable: stage it by explicit path with the session's other files
  (`AGENTS.md` → *Git Checkpoints*: never `git add -A`).
- **Keep it skimmable.** Aim for one screen of summary plus the evidence
  lists. Detail that belongs in a task file goes in the task file; the
  session file links to it.
