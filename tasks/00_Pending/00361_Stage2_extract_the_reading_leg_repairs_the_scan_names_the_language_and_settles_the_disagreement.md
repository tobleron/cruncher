# The Reading Leg Repairs the Scan, Names the Language and Settles the Disagreement

**Priority:** 00361
**Status:** IN_PROGRESS — 2026-12-19, **unstarted**: the file sits in the in-progress folder on the reader's instruction and no step has been worked in it yet.
**Stage:** extract
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**One reading of the original pages, three answers, each measured on a book** — the scan comes back readable, the
book's own language is recorded on the entry, and where the two editions disagree about a word the page settles it.

## Context

**Aggregated from three task files**, which are remarked and moved to `02_Done/` rather than edited
(`tasks/_Tasks.md` → *Completing a Task*):

- `00347_the_scan_comes_back_as_a_repaired_pdf.md`
- `00358_the_language_is_detected_over_the_whole_document_and_the_arabic_pair_is_excluded.md`
- `00359_the_disagreement_between_the_two_editions_is_resolved_by_vision.md`

**The reader's method, 2026-12-19:** *"Aggregate the tasks into staged with detailed checkboxes that track progress.
But instead of editing the following tasks, just remark in them that they have been aggregated and move to done and
create newly numbered aggregated staged tasks."*

**Why these three are one stage.** All three are the reading of the original pages and all three are answered before
anything downstream is written: the scan is conditioned, the language is detected over the whole document, and the
disagreement is settled against the page. `00359` is also one of the **nine page-level readings** swept in `00366`,
so its checkbox below is the capability and the sweep's line is the reading — the same work counted once in each.

## Progress

- [ ] **The repaired scan searches** — `00347`'s own criterion: *a fact asked for directly comes back with the page it
  is on*, measured on a book whose text layer is unusable. The artefact is the PDF with a clean text layer laid over
  the original pages, so it reads, searches and prints as the book.
- [ ] **Every live entry carries a detected language**, and the count is reported over the **18** entries in this
  checkout — `00358`'s own criterion. A minority of foreign words never decides the language; the Arabic pair is
  excluded and the exclusion is recorded rather than silent.
- [ ] **Every disagreement is resolved with a recorded decision**, measured over a book and reported as a count —
  resolved, unresolved, and unresolved because the page could not be read. The rule stands in
  `CRUNCHER_REQUIREMENTS.txt`, and this is the task that carries it (`00352` found it there with no task).

## Verification

- **Each figure is reported as measured**, on the reader's standing rule that a claim about the finished edition is
  measured on a book and not asserted — so a count that could not be taken is named rather than smoothed.
- **The three answers are reported together** in one pass over the same books, because the language and the
  disagreement both depend on what the reading leg returns.

## Notes

- **The stage is `extract`** because the reading leg is where all three are answered, and the readers and the vision
  leg both live there (`crates/extract`).
- **`00358`'s predecessor is `00285`**, DONE at the script-count level — no entry recorded a language, which is the
  gap this task closes rather than a new discovery.
- **`00335` is a different use of the same capability** — describing a picture into the edition — and is not folded
  here; it is in the `00366` sweep.

## Open questions carried forward

**8 numbered questions** stood under an *Open questions* heading in the files this task aggregated, and the move took them out of the queue — so they are named here rather than left in `02_Done/`.

| File | Questions |
| --- | --- |
| `00358` | 4 |
| `00359` | 4 |

**Several were answered by later rounds inside those files**, which is why the count is larger than the questions still standing: a file records its questions first and the reader's answers after, under a round heading. So the figure is the number of questions filed, and reading a file is what tells which are open.

**The questions are read from the files, not restated here** — `02_Done/` holds them, and a restatement would be a second copy that drifts.
