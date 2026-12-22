# A Wrapped Caption Is One Sentence and Not Two Rows

**Priority:** 00373
**Status:** PENDING
**Stage:** chunk
**Created:** 2026-12-21
**Owner:** Agent

## Goal

Decide which runs of printed lines are **one thing wrapped** and which are **a list**, and write the first as a single
line and the second as rows.

## Context

The reader's review of the re-cut chapter 9, 2026-12-21: *"I see | before the titles which is not a syntax for headings
in adoc right?"* The titles are fixed — the reader's own case now reads `The Cannonball or the Feather? Air Resistance
vs. Mass` on one line (`crates/chunk/src/chunk.rs`, the ladder read per page, commit `72daad677`). What is left is
measured below.

**Measured over the re-cut edition, 2026-12-21:** **28** runs of printed lines, **80** lines, in **14** chapters.

- **2** runs are genuinely display type — the front matter's staff credits, set at 12.0 against a body of 10.0, and
  correct as rows.
- **0** runs are caught by the case test alone. Every other run is grouped by **size**: the lines are set above the
  body the page carries the most text at.
- **The rest are figure captions and wrapped references**, and the caption is the shape that reads worst. Chapter 7,
  lines 54–57: the caption's opening line is written as prose and its two continuation lines are written as rows —

  ```asciidoc
  A figure, constant for a particular pair of surfaces in contact, that can be multiplied by

  |the normal force between them to calculate
  |the frictional force they experience.
  ```

  One sentence, cut in two places, with the second half marked as a list.

**The same shape is a reference in a bibliography.** Chapter 9 carries four:

```asciidoc
|Richardson, Hazel. _How to Build a Rocket._ Illustrated by
|Scoular Anderson. New York: F. Watts, 2001.
```

## What the work is

1. **Decide the test.** A run is one thing wrapped when the page prints it as one thing; it is a list when the page
   prints separate items. The candidate that reads off the page rather than off taste is **whether the run's first line
   ends with a terminal mark** — a caption's opening does not, and a list item's does not either, so that alone does not
   separate the credits from the caption and the test has to carry the page's own type as well.
2. **Write the one thing as one line**, the way `lines::join` does for a wrapped title, and leave the list as rows.
3. **Measure the result on a book** and re-measure after, the way `AGENTS.md` → *Engineering Awareness* requires. The
   figure to move is the **26** runs that are not the credits.

## The precondition that blocks it

**The single repair run has to close first.** The cut writes the chapters, so a re-cut during the pass would overwrite
what the repair wrote — the reader's ordering, 2026-12-20, *"Land the fixes, cut once, repair once"*. This is measured
against the entry the pass is working on, so it waits for `restore.tsv`.

## What it costs if it is left

A caption that is cut in two reads as two things, and a reader meeting the restored edition sees a list where the book
prints a sentence. It is **80** lines in a **365**-page book, so it is a small defect and not a large one.