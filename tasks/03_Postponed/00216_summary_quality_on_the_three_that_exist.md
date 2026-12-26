# The summaries that exist carry frequency lists and front-matter titles

**Priority:** 00216
**Status:** POSTPONED — 2026-12-12
**Stage:** summarize
**Created:** 2026-12-12
**Owner:** Agent

## Summary

Read against `Objectives.md` #3 (*"The summary is grounded, not written"*), the three archived summaries show
three defects: an overview that is sometimes the first chapter's summary verbatim, `key_topics` that is a
word-frequency list with stopwords and HTML tokens in it, and chapter titles taken from front-matter pages.

## Goal

A summary a reader can trust: an overview that is an overview, topics that are topics, and chapters named for
what they are.

## Context

Measured (task `00191`, 2026-12-12) over the three entries that have `summaries/`:

**1. The overview duplicates chapter 1.** For *Who Really Rules The World*:

```
overall_summary.strip() == chapter_summaries[0]['summary'].strip()   →  True
```

(1,331 characters, identical). The other two entries differ (`False`, `False`). So the aggregated overview is
sometimes the first section's summary restated.

**2. `key_topics` is a frequency list, not topics.**

| entry | `key_topics` |
|---|---|
| Who Really Rules The World | `icke, david, http, html, world, hidden, they, mysteries, davidicke, have` |
| Alice In Wonderland / WTC Disaster | `they, icke, have, david, their, world, people, what, which, about` |
| Alice in Wonderland / WTC | `bush, world, they, have, said, their, george, illuminati, trade, been` |

`http`, `html`, `they`, `have`, `what`, `which`, `about`, `been`, `said` are not topics. The list has no
stopword filtering and no phrase evidence.

**3. Chapter titles are front-matter artefacts.** *Who Really Rules The World*'s `map.yaml` titles, in order:

```
Who Really Rules The World.pdf
Additional recommended free reading:
David Icke - Children of the Matrix - The Biggest Secret - Reptilian Agenda - Freedom Road
David Icke - Children of the Matrix - The Biggest Secret - Reptilian Agenda - Freedom Road   (again)
- David Icke -
Welcome to David Icke's WebSite ~ www.davidicke.com
```

24 sections, **22 distinct titles** — one title repeated verbatim. `chapter_summaries[0]['title']` is the file
name, and its summary describes the whole book rather than pages 1-5.

Also measured: `chapter_summaries` are all distinct (24 of 24), mean **541** characters each; 9 of the 24 begin
with the phrase *"The source chapter"*, which is the prompt's own wording leaking into the text.

## Steps

1. Fix the overview so it is synthesised from the section summaries, not copied from the first one — check
   `scripts/summarizing/summarize.py` where `overall_summary` is produced and assert the two differ.
2. Filter `key_topics`: stopwords, single tokens shorter than a threshold, and tokens that appear in the
  document's own URLs/filenames. Prefer bigrams where the model returns phrases.
3. Improve the title source: a section whose title is a filename, a URL, or a list of other books is not a
  chapter title. Either take the first real heading on the page or mark the section as untitled.
4. Re-run one entry end to end and compare the three defects against the figures above.

## Verification

- `overall_summary != chapter_summaries[0]['summary']` on a fresh run, asserted by a test.
- `key_topics` on a fresh run contains no stopword and no `http`/`html` token.
- A test over the three existing summaries reproduces the measured figures before the fix and the improved ones
  after.

## POSTPONED note — 2026-12-12

**Precondition: summaries produced by the current code.** The three entries this file measures were deleted with
the rest of the cached library at the reader's instruction (2026-12-12), and the reader asked that tasks about
old cached summaries be left alone until the pipeline is retested on a single PDF ebook. The measurements below
are the record of those three files; re-take them against whatever the retest produces.

Return to `00_Pending/` after the retest.

## Notes

- `Objectives.md` #3 is the standard here: the summary must be grounded, and a topic list with `http` in it is
  evidence that the grounding is thinner than it looks.
- Interaction with `00193`: if the opened book loads its summaries, these are what the reader would see.
- Filed from the whole-pipeline review `00191`.
