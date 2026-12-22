# The Graph's Share Is Named In The Job Estimate

**Priority:** 00356
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00365`. 2026-12-19, filed by the audit `00352`: the reader took both answers and no task carried them.
**Stage:** app
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00365_Stage12_app_the_reader_is_shown_the_graph_as_a_mindmap_and_a_job_estimate.md` (`00365`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate the tasks into staged with detailed checkboxes that track progress. But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and create newly numbered aggregated staged tasks."*

## Goal

**The estimate the app already gives names the graph's share before a run starts, and the phase is visible while it
builds** — so a job the reader cannot see is not a job they cannot trust.

## Context

**The reader, 2026-12-19**, choosing how the graph's cost is shown, took **both**: *"Estimated before the run"* and
*"Progress while it builds"*.

**The rule it serves** (`Objectives.md` → *The one drawback, and it is known*): the app *"calculates how long a given
PDF will take from what the scan shows it — pages, image geometry, blurred or missing text, scripts, whether an outline
exists — and tells the user before the run starts. The estimate is why 'days' is acceptable: it is known, not
discovered."* Measured against it: blur runs at roughly **9 seconds a page** (1 569 s over 169 pages of a 72 ppi scan)
where a 39 883-page book with a text layer runs in **105 s**.

**What the graph adds.** It is a model pass over the whole book, in the first phase, before the first chat
(`00343` step 4) — requests, not seconds — on an endpoint that holds **one model at a time**. So its share is the part
of the estimate that was never measured, because nothing built it before.

## Steps

1. **Cost the build** on one book: the number of requests, the tokens, and the wall-clock, measured rather than scaled
   from another book.
2. **Add its share to the estimate** the app gives before a run, so the reader sees it as part of the job and not as a
   surprise.
3. **Show the phase while it runs**, on the job's own progress, so a long build is visible.
4. **Report the estimate against the measured run** and state the margin, the way `00281` and `00322` reported theirs.

## Verification

- **The estimate holds on two books of different lengths**, measured: the predicted figures against the actual ones,
  with the margin stated rather than the estimate asserted.
- **The phase appears in the job's progress**, and a book whose graph is unbuilt is told so before the run.
- **The figure is per book and not scaled from one**, since the reader's own point elsewhere is that a count taken on
  one book does not hold for another.

## Open questions for the reader

1. **Is the estimate per phase or per book?** A phase-level estimate lets the reader stop after one; a book-level one
   is the figure they asked for.
2. **Does the estimate cover the graph's rebuild** on a reprocess, or only the first build?
3. **Where the figure is shown** — in the library list, or when a book is opened (`00345`).

## Notes

- **`00343` is upstream**: the estimate costs a build that does not exist until that task lands.
- **The reader accepted days** (round 1) on the condition that the cost is known, so the estimate is the condition and
  not a nicety.
