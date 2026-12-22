# What the Reader Is Offered in the App

**Priority:** 00345
**Status:** POSTPONED — 2026-12-19, filed by the reader's own answer: *"Unclear question — create a postponed task
to ask this later."*
**Stage:** app
**Created:** 2026-12-19
**Owner:** Agent

**Three items have since arrived, and they are concrete** (reader, 2026-12-19), so the question is no longer unclear
and these are what it is about:

- **The key concept list, shown on request** — unbounded, explorable, and each point carries the graph's
  pre-calculated chunk references, so going deeper into one injects them (`00343` round 5, `00353`).
- **The mindmap** — chapters outside, their topics inside, per book with a chapter's slice reachable from it
  (`00350`), opening on the app's own motion signature.
- **The deep dive** — the graph's chunks fitted to the connected window, verbatim before lossy (`00349`).
- **The job estimate** — the graph's share named inside the estimate the app already gives before a run starts
  (`00343` round 5, question 5).

## Goal

**Decide what the reader is offered in the app**, and whether the command line is a second surface or a gap.

## Context

**The question, as asked, and the answer.** The reader was asked what goes into the app next, given the measurement
below, and answered: *"Unclear question — create a postponed task to ask this later."* So the question is kept here
in the form it was asked, with its measurements, rather than being re-asked badly later.

**The measurement behind it** (2026-12-19, `crates/cli` and `ui/`):

| What | Figure |
| --- | --- |
| Commands the tool takes | **22** value flags and **17** boolean flags, plus `--chat` and a `chat` subcommand |
| Reachable from the app | **2** — uploading a book (`ui/src/jobs.rs:392`) and summarising an entry (`:446`) |
| The assembled book | **no route at all** — `book.adoc` and `book.md` are written at `crates/cli/src/commands/assemble.rs:59-60` and read by nothing |
| The word *confidence* in the app | **0** occurrences in `ui/src/` or `ui/frontend/src/` |
| The export dialog | exports the **chat transcript** as markdown/PDF (`ExportDialog.svelte:18,40`), not the book |
| The publisher | `crates/publish` builds an EPUB with **no caller** outside its own tests and one sample |

**Command-line only, with no route and no component:** `--read-back-entry`, `--review-queue`, `--agreement-entry`,
`--assess-entry`, `--redraw-entry`, `--assemble-entry`, `--chunk`, `--route-pages`, `--phases`, `--run`, `--floor`,
every `--verify-*`, `--build-index`, and the archive maintenance.

**Why it matters, in the objective's own words.** *"The user is the reader, not the coder … a defect they cannot see
is still a defect"* and *"a multi-day job they cannot see is a job they cannot trust."*

**Two decisions already taken beside it** (reader, 2026-12-19), which narrow what is left:

- **The review-or-automatic choice at job start is dropped** — *"Drop the promise"* — so the app no longer has to
  offer two handings. `Objectives.md` item 5 records it.
- **The published edition is still later** — *"Still later"* — so `crates/publish` having no caller is expected, not
  a defect, until the reader says otherwise.

## Steps

1. **Ask the reader the question again, in a form they can answer** — what they open, what they revise, and what
   they watch while a job runs.
2. **Decide whether the command line is a surface** or whether every leg the reader is promised has a route.
3. **Carry the book into the app if the answer is yes** — `book.adoc` and `book.md` are the two artefacts the reader
   asked for on 2026-12-19 and the only ones with no route.

## Verification

- **Every promise in `Objectives.md` is either reachable from the app or named as command-line-only**, with the
  count measured rather than asserted.
- **The reader can open what they were given** — the assembled book — without leaving the app.

## Notes

- **Single-writer files bind it**: `UI_Preferences.md` and `ui/static/` are written by whichever task lands last, so
  a route added here appends a numbered section to `UI_Preferences.md` rather than editing one.
- **The two motion and focus rules stand** (`UI_Preferences.md` §1–§2): every menu-bar icon opens a centred dialog
  over a blurred background, and one motion signature is applied by family.
