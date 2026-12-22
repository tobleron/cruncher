# The library cannot ask for a summary of a book it already holds

**Priority:** 00245
**Status:** DONE
**Created:** 2026-12-13
**Owner:** Agent

## Summary

Found while closing `00215`. The UI's job runner runs `crunch.py input/<file>` (`ui/src/jobs.rs:86-112`),
and `crunch.py` skips a document whose checksum is already archived — *"Document already archived … Skipping
processing. Use --force"* — so **the only way to summarise a book through the UI is to upload it again**. The
archive keeps one entry per checksum, so a re-upload either hits the cache or, with `--force`, supersedes the
entry it already has.

The CLI has the command; the app does not expose it: `scripts/summarizing/summarize.py <archive_dir>` writes
`summaries/` into an existing entry, which is exactly what `00215`'s measurement ran.

## Goal

A reader can ask for the summaries of a book that is already in the library, without re-uploading it and
without superseding the entry.

## Context

- `ui/src/library.rs` lists every live entry with `has_summary` (`:34`), so the app already knows which books
  lack one — the fact is on the screen (a `summary` badge on the rows that have it) with no way to act on it.
- The open path degrades honestly now (`00215`): the book hero states the level, `"No summaries yet — opened
  at the level of its chapters."`, so the reader is told rather than misled. What is missing is the *action*.
- Cost is the reason this is a task and not a fix: measured in `00215` (2026-12-13, alone on the endpoint),
  a summarising run is **67 – 77 s per chunk** — 24 chapters in 30:42, 3 chapters in 3:22 — and the three
  Britannica volumes hold **3 921 chunks** between them against the other ten entries' **245**. One volume is
  therefore **18 – 21 h**, all three **73 – 84 h**, the whole library **3.2 – 3.7 days**. A per-book trigger is
  also a per-book budget decision.
- `Objectives.md` #3: nothing substitutes a programmatic stand-in for a summary — so the trigger has to run
  the real stage, not write a placeholder.

## Steps

1. A route that starts a summarising run for an existing entry: `summarize.py <archive_dir>` as a job, with
   the same progress mirror the upload job uses (`ui/src/jobs.rs`, `DATA_CRUNCHER_PROGRESS_FILE`).
2. A trigger in the library list — on the rows without a summary, or on every row — that starts it and reports
   the run on the job board.
3. Decide what happens when a run is started twice, and what a partially-failed run leaves behind (`00217`:
   a run whose sections all timed out publishes nothing and exits non-zero).
4. Record the shape in `README.md` next to the summarising settings.

## Verification

- Starting a summarising run from the library produces `summaries/summary.json` + `summary.md` in that entry,
  and the row's badge appears without a reload.
- The entry is **not** superseded: `archive/_superseded/` gains nothing, and the checksum is unchanged.
- A second start while one is running is reported, not queued twice.

## Progress (2026-12-13)

**Steps 1 – 4 landed** — `576b1394` (the route and the trigger), `aff0a918` (the README), `e2efcaa2` (the two
stale tests the suite found).

1. `POST /api/library/<entry>/summarise` (`ui/src/jobs.rs`) starts `summarize.py <archive_dir>` as a job.
   The background shape the upload already had is now one function — `start_run(state, script, arg, label)` —
   holding the job registration, the progress mirror, the `DATA_CRUNCHER_LLM_*` resolution and the spawned
   child; the upload keeps its own filename sanitising and body handling. The entry name is checked by
   `library::safe_entry_name`, the guard `document()` already used, now with its own test.
2. The trigger sits on the rows **that lack a summary and only there**: a book that already has them would have
   them overwritten, which is a decision of its own (see *Notes*). The row became an `<li>` holding the open
   button and the trigger as siblings, because a `<button>` inside the open `<button>` is not valid markup and
   would take the click. The card follows the run to its end and re-reads the list, so the `summary` badge
   appears without a reload; `Uploader.svelte` now reads its job poll through `lib/relay.js`, the module that
   owns the routes.
3. **A second start is answered `409`, not queued twice** — both runs would write the same `summaries/`.
   **A partially-failed run leaves a marked pair behind**, not nothing: `summary.json` carries
   `complete: false`, `partial`, `failed_sections` and per-section `summary_available`, and `summary.md` prints
   `Status: Partial` with the failed count (`scripts/summarizing/summarize.py:352`, `:454`). The pipeline path
   is the stricter one — `crunch.py` publishes nothing and exits non-zero when **zero** sections completed
   (`scripts/processing/crunch.py:1491`, status `summarize_failed`). Neither has a resume: `checkpoint_dir` is
   passed only by the `--polished` path (`crunch.py:1819`), so a re-start redoes every section.
4. Recorded in `README.md` next to the summarising settings, together with which model a run asks for
   (`ui/src/provider.rs`, `first_model_id`) and the corrected bind address (`0.0.0.0:8090`).

**Measured on :8090 against the release build:** `400` for `a/b`, `404` for an unknown entry, `201` with
`{ id, entry }`, `409` on the second start, and the job board listing the run with `progress: null` — the
summariser writes no progress file, so such a run reaches the board through its exit code and log tail only.
`cargo test --offline` 13 passed, `npm run build` clean, `check_frontend.py checked=18 issues=0`.

**Verification, run through the route on a real entry** (`The Biggest Secret — Companion Book`, 3 chunks):

| what | result |
|---|---|
| the run | `201` → job `running` → **`done 0`** at **t = 202 s** |
| the summaries | `summaries/summary.json` 9 735 B + `summary.md` 6 028 B |
| the run's own record | `complete: true`, `3 / 3` sections, `failed: []`, `Status: Complete` |
| the checksum | **unchanged** — `7e4bc3ac…5735 original.pdf` before and after |
| `archive/_superseded/` | **0 entries** — nothing was superseded |
| the library | **2 of 13** entries now carry `summaries/` (was 0 of 13) |

**The full suite found two stale tests** (`2 failed, 271 passed, 23 skipped` in 20:07): `tests/test_page_marker.py`
read `ui/src/main.rs` for `PAGE_MARKER` and `strip_page_markers`, strings task `00233`'s split moved into
`library.rs`. They now read the whole `ui/src` tree — the agreement they assert is between the two *sides*, not
between two file names — and `scripts/web_docs.py`'s mirrored comment carries the same correction plus the
current figure (1 890 markers across 13 entries, not 4 317 across 45).

## Completed (2026-12-13)

Every line of the task's own verification list is satisfied by the table above: the run produces
`summary.json` + `summary.md`, the checksum is unchanged, `archive/_superseded/` gains nothing, and a second
start is reported (`409`) rather than queued twice. The badge appearing without a reload follows from the card
re-reading the list when the run leaves `running`; the same fact is visible at the API (`has_summary` true on
both books that have had a run).

## Notes

- Filed from `00215` step 2, which is where the coverage policy was decided.
- Related: `00215` (the level an open is at), `00217` (a failed run publishes nothing), `00193` (the open
  loads at the summaries level).
- **Open decision, not taken here:** re-summarising a book that already has summaries. The trigger is on the
  rows without one, so a reader cannot overwrite them from the app; the CLI can. Whether the app should offer
  it — and whether it should say what it would replace — is a reader's call.
- The trigger is a component fact, so it is recorded here and in `LibraryDialog.svelte` rather than in
  `UI_Preferences.md` ("Adding an entry": a fact true of one component belongs in the component).