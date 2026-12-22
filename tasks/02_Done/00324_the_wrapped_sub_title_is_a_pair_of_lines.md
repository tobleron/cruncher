# The Wrapped Sub-Title Is a Pair of Lines, and No Leg Produces It

**Priority:** 00324
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. PENDING — 2026-12-17,
  opened from `00322` round 14's ceiling measurement, which is the last remaining lever on the two
  largest reader-visible classes.
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-17
**Owner:** Agent

## Goal

The book's own sub-titles arrive as **titles** — `promote_edge` marks them — instead of staying at the foot of
the paragraph above them, which is where **25** of the **66** truncated paragraphs end.

## What `00322` measured, and what blocks the leg

`crates/chunk/src/headings.rs:531` (`promote_edge`) takes a title string and splits the paragraph at it, and the
guard is the paragraph's own ends. The string is the blocker, and round 14 measured every candidate for it:

| Candidate | Result |
| --- | --- |
| The book's outline | **0** entries on this book |
| The layout model's title regions | **485**, and **none** carries a sub-title of the six named |
| A title-case test over the page's **lines** | **1 057** candidates, of which **1** is one of the six |
| The six named, as lines the page carries | **5 of 6 wrap** across two lines |

So the test runs over single lines and the sub-titles are pairs: page 19 prints `The Birth of Physics in` on one
line and `Greece` on the next, and `join_lines` puts them back together at the **foot** of the paragraph above —
`…the most basic science—physics. The Birth of Physics in Greece`. The same page prints `The Place of Physics in
the` / `Sciences` at the **head** of the paragraph under it. Both are `paragraph_title` at **0.944** and
**0.942**, and neither is a line the page carries whole, so `classify`'s line test never sees one.

`is_title_shape` (`crates/chunk/src/headings.rs:423`) is the weaker of the two tests — it opens upper case and
closes on none of `.`, `!`, `?` — and round 11's plan named the stricter one: every content word capitalised,
function words (`and`, `the`, `of`, `in`, `under`) lower, two or more words, no terminal mark. Length does not
separate them: short plus no terminal gives **15 924** candidates and 30–45 characters gives **5 438**. The case
pattern is what does, and it has to be applied to the **joined pair**.

## The pair join recovers them, and does not isolate them

Measured over the **365** page texts the run carries, with the rule above applied to the de-spaced concatenation
of every consecutive line pair (`/tmp/cruncher-00324-scripts/wrapped.py`):

| Test | Candidates over 365 pages | Named sub-titles found |
| --- | --- | --- |
| Title case on **single** lines | **1 090** | **1** (`Kinematics: How Objects`, p22 — the only one the book prints whole) |
| Title case on **joined pairs** | **877**, **687** distinct | **4** of the **6** |
| …with the first line short of the page median (`< 0.6 × median`) | **591**, **416** distinct | **4** |

**5 of 6 are recoverable, and the sixth is a three-line title:** page 37 prints
`Conservation of Linear` / `Momentum: Rifles and` and continues, so no pair of consecutive lines carries it.
Page 19 carries both of its own — `The Place of Physics in the` / `Sciences` and `The Birth of Physics in` /
`Greece` — and pages 145 and 248 carry `Pressure and the Human Body` and `Thermometers and Thermostats` across a
pair, so **the wrap is the fact and the pair join reaches it**.

**What the join does not do is tell a wrapped title from two titles beside each other.** The pair rule re-pairs
adjacent title lines rather than recovering the wrapped ones, and the three front-matter pages carry the whole
noise: page 3's credit list passes on every consecutive pair (`A Schlager Information Group Book` +
`Neil Schlager, Editor`, and so on down the page), page 4's contents lines pass, and the running head passes.
The short-first-line guard cuts **877 → 591** and takes out nothing that matters — page 19's two and pages 145
and 248's are in either figure — because the credit page's lines are short in absolute terms too.

So the leg is not one test. It is the pair join **plus** a scope guard: the candidate has to be a wrap inside a
column of body text, and the discriminator has to be the one that makes `The Birth of Physics in` + `Greece` a
title and `Neil Schlager, Editor` + `Written by Judson Knight` two of them. The available fact is the first line's
own ending — a wrap ends on a function word (`…in`, `…in the`), a second title beside it does not — and the
three-line title on page 37 shows that the ending test alone is not enough either.

## The gate, stated before the round

- `a paragraph ends on a word, mid-sentence` goes down from **66** by roughly the **25** the sub-titles account
  for, and not by a rule that promotes a common noun: page 9's `CONCEPT` is the same character sequence as the
  `concept` in page 19's own paragraph, which is what the unguarded locate split.
- `opens mid-sentence` does not go up from **34**.
- The six named sub-titles are located on the pages that print them — `The Birth of Physics in Greece` (p19),
  `The Place of Physics in the Sciences` (p19), `Kinematics: How Objects` (p15),
  `Conservation of Linear Momentum: Rifles and Rockets` (p30), `Pressure and the Human Body` (p137's page),
  `Thermometers and Thermostats` (p240's page) — and **all six**, not the one that happens to print whole.
- `cargo test -p chunk` and `cargo test --workspace` pass, and clippy is clean at both roots.

## Verification

- `python3 -I /tmp/cruncher-00324-scripts/wrapped.py /tmp/cruncher-00322r-digest/pages` — **365** pages,
  **1 090** single-line and **877** joined-pair candidates, **1** named sub-title printed whole and **4** across a
  pair.
- `python3 -I /tmp/cruncher-00324-scripts/short.py` — the same with the short-first-line guard: **591** candidates,
  **416** distinct, the same **4** named.
- Page 19, 37, 145 and 248 read from `/tmp/cruncher-00322r-digest/pages/`, which is `page.text` — the bounded
  reading the chunk classifies, so the strings measured here are the strings the leg would be given.
