# The Disagreement Between The Two Editions Is Resolved By Vision

**Priority:** 00359
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00361`. 2026-12-19, filed by the audit `00352`: the rule exists in the requirements and no task carried it.
**Stage:** extract
**Created:** 2026-12-19
**Owner:** Agent

**Aggregated into:** `00361_Stage2_extract_the_reading_leg_repairs_the_scan_names_the_language_and_settles_the_disagreement.md` (`00361`) and `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> Both, because the work is a capability and a reading: *"Aggregate the tasks into staged with detailed checkboxes that track progress"* and *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

**Where the canonical AsciiDoc and the derived markdown disagree about a word, the original page is looked at and the
change is taken only when the context is in its favour** — so a disagreement is resolved by the page and not by a
choice between two readings of it.

## Context

**The reader, 2026-12-19**, answering which copy a disagreement is resolved in:

> *"These inconsistencies will be resolved later. How? When the gemma vision capability is used to see the original book
> page, and see the suggested change, if the context is in favor of the new word, then it is used."*

**The rule it serves** (`CRUNCHER_REQUIREMENTS.txt` §4): the two copies are the same blocks rendered twice, **the words
are identical and the layout is preserved where it carries meaning**, and *"a disagreement between the copies is
resolved by vision against the original page."*

**Measured, and the size of the job.** On *Science of Everyday Things, Volume 2* the two copies are **3 048**
characters apart (**1 212 067** against **1 209 019**), the assembled books are **540** words apart and **27** of **31**
chapters differ — against the standing claim of *"the same text character for character, 1 197 323 on both sides"* which
no population reproduces. So the pass has a population to work over and a number to close on.

**No task carried it.** The rule stands in the requirements file only, and `00335` is a different use of the same
capability — the vision model describing a photo into the edition.

## Steps

1. **List the disagreements** between the two copies over a book, and count them before any of them is resolved — the
   figure the pass closes on.
2. **Put the page and the suggested change to the endpoint's vision**, one at a time, with the page the word came from.
3. **Take the change when the context is in its favour** and keep the original when it is not, so the resolution is a
   decision and not a default.
4. **Record which was taken and why**, with the page, so the reader can audit the pass rather than trust it.
5. **Re-measure the two copies** and report the gap that remains.

## Verification

- **Every disagreement is resolved with a recorded decision**, measured over a book and reported as a count — resolved,
  taken, kept.
- **The gap closes**, measured again on the same population, and the figure reported rather than asserted to be zero.
- **The page each resolution came from is named**, on the objective's bar that an answer which cannot name its page is
  not evidence.
- **The cost is estimable before the run** (`00356`), since one page per disagreement is a request per disagreement.

## Open questions for the reader

1. **Does a resolution go into both copies or only the canonical one?** The canonical edition is the source of every
   other format, so a resolution there reaches the rest; the derived copy is a second rendering of the same blocks.
2. **Is a rejected change recorded**, or is only the accepted one kept?
3. **Who proposes the change** — the two copies disagreeing is itself the proposal, or does a third pass suggest one?
4. **Does the pass run per book during processing, or on demand** when the reader reviews?

## Notes

- **The model has vision** and is resolved from the endpoint (`00357`), so the capability is present and the pass is
  the missing part.
- **`00336` is in progress** and carries the two editions; this task is the resolution leg over them, not a competing
  one.
- **A defect found while producing the edition is troubleshooting**, not a task (`tasks/_Tasks.md` → *Creating a Task*,
  step 4) — so this is a task because the reader asked for a capability, and the four defects from 2026-12-19 are not.
