# The Reader Is Shown the Graph, as a Mindmap and as a Job Estimate

**Priority:** 00365
**Status:** TO_DO — 2026-12-19, **unstarted**: the file sits in the in-progress folder on the reader's instruction and no step has been worked in it yet.
**Stage:** app
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**The graph is visible before and after a run** — the reader is offered a mindmap of the book's topics and how often
each appears, and the estimate the app already gives names the graph's share before the run starts.

## Context

**Aggregated from two task files**, remarked and moved to `02_Done/` rather than edited:

- `00350_the_mindmap_is_drawn_from_the_graphs_tags_and_frequencies.md`
- `00356_the_graph_s_share_is_named_in_the_job_estimate.md`

**The reader's method, 2026-12-19:** *"Aggregate the tasks into staged with detailed checkboxes that track progress.
But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and
create newly numbered aggregated staged tasks."*

**Why these two are one task.** Both are what the reader is *shown* about the graph, and both are answered in the
interface rather than in the pipeline: one before the run (the estimate) and one after it (the mindmap). `00356`
took **both** offered answers — *"Estimated before the run"* and the phase visible while it runs — so the estimate and
the running phase are one obligation.

**What is already in place.** `00340` is cancelled and `00350` names it as its predecessor. The app already gives a job
estimate, so this adds the graph's share to an existing readout rather than building one.

## Progress

- [ ] **The mindmap is drawn from the graph's own data**, measured: the tags and frequencies it shows are the ones
  `00343` computes, not a second count of the same thing — `00350`'s own criterion.
- [ ] **The estimate holds on two books of different lengths**, measured: the predicted figures against the actual
  ones — `00356`'s own criterion.
- [ ] **The graph's share is named before the run starts** and the phase is visible while it runs, both taken by the
  reader, so neither is optional.
- [ ] **The two follow the standing UI rules** — every menu-bar icon opens a centred dialog over a blurred
  background, and one motion signature applied by family — measured against `docs/UI_Preferences.md` rather than assumed.

## Verification

- **The mindmap's numbers are the graph's numbers**, checked by comparing the two rather than by reading the picture.
- **The estimate is a predicted-against-actual pair** on two books, so a wrong figure is a difference and not a claim.

## Notes

- **`docs/UI_Preferences.md` and `ui/static/` are single-writer files**, so this task lands after whichever UI task writes
  them last (`tasks/_Tasks.md` → *Completing a Task*, step 3).
- **The stage is `app`** because both answers are given in the interface (`ui/`), and the graph itself is built and
  traversed in `00363`.
- **`00352` is the audit that filed this pair**, and `00345` — POSTPONED, owned no stage — is the predecessor named
  in that audit's table.

## Open questions carried forward

**7 numbered questions** stood under an *Open questions* heading in the files this task aggregated, and the move took them out of the queue — so they are named here rather than left in `02_Done/`.

| File | Questions |
| --- | --- |
| `00350` | 4 |
| `00356` | 3 |

**Several were answered by later rounds inside those files**, which is why the count is larger than the questions still standing: a file records its questions first and the reader's answers after, under a round heading. So the figure is the number of questions filed, and reading a file is what tells which are open.

**The questions are read from the files, not restated here** — `02_Done/` holds them, and a restatement would be a second copy that drifts.
