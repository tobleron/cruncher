# A list of entries is not one paragraph

**Priority:** 00329
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. TO_DO
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-17
**Owner:** Agent

## Goal

Break a page's list of entries back into one entry per line, so the organisation the author printed survives into
the chunk instead of being flattened into a single paragraph.

## Context

Two pages of the reference book carry the same shape, and the reader found both by reading:

- `00003_Table Of Contents.md` — the `##` part headings are correct, and **every entry under a part is glued into
  one paragraph**: `Frame of Reference…… 3 Kinematics and Dynamics …… 13 Density and Volume …… 21 …`.
- `00294_Holographic Memory and Leibniz_s Monads.md` — `## WHERE TO LEARN MORE` over **seven** bibliography
  entries in one paragraph, `Barrett, Norman S. Lasers and Holograms. … Snedden, Robert. …`.

**The owner is the page's line assembler and not the readers of either page.** `blocks_of`
(`crates/chunk/src/chunk.rs:285`) splits a page on blank lines, so a page that prints 44 entries with no blank line
between them hands back one paragraph; the contents reader and the bibliography reader are both downstream of it
and neither can see the entries.

The bars already exist and are measured:

- `front_matter::dot_runs` (`crates/chunk/src/front_matter.rs:224`) counts dot leaders as **matches**, and
  `MIN_ENTRIES = 40` is the bar a contents page passes at **44**. A two-entry fixture measures **2**, which is why
  the first test of the class read zero — a count taken from a report rather than from the file.
- A bibliography has **no** dot runs, so it needs its own mark: `(Web site)`, `http`, and the printed form
  `Author. Title. City: Publisher, Year.` Measured at a ≥3-marker bar: **1** chunk.

`00328`'s footnotes are a third case of the same flattening and are filed separately.

## Steps

1. Measure the shape over the **363** chunks: how many paragraphs carry more than one entry, by both marks — dot
   runs and the bibliography markers.
2. Split on the entry marks in `blocks_of` or in `prose`, whichever the measurement puts the seam at. **One
   entry per line**, and the line keeps the page's own dot leaders where the page prints them.
3. Keep the `##` part headings as headings: a contents page's parts are the book's own, and `00326`'s round 2
   already named the page `Table Of Contents` off its marks.
4. Re-measure the contents page's entry count before and after, against **44** dot runs, and the bibliography's
   against **7** entries.
5. Re-run the triage — `assessment.tsv`'s `bodies` column counts prose blocks under a heading, so a split page moves
   that figure and the move is recorded rather than absorbed.

## Verification

- `00003`'s contents entries are one per line and the count is **44**, measured against the page's own dot runs.
- `00294`'s bibliography is one entry per line and the count is **7**.
- `cargo test --workspace`, clippy at both roots, `crunch --verify-archive` after the chunks are carried in.
- The parity jobs are re-run and the difference written down, because the chunk writer's output changes shape.

## Notes

Decision 4 of the approved plan is the standard this is measured against: *"the fully restored chunks … organized
in a way that when they are aggregated we can easily transform into a perfectly restored pdf."* A list flattened
into a paragraph aggregates into a paragraph, so the page's organisation is lost and cannot be rebuilt.

The reader, 2026-12-17, on the same family: *"I noticed there are bullet points in some screenshots, and I have not
seen ANY bullet point representations in the chunks"* — measured over the original PDF's text layer, **79** `•`
glyphs on **34** pages of **365** and **44** numbered-list line starts, against **1** markdown list line in the
**363** chunks. The bullet pages are `00330`'s, and their route is `yolo26`'s, because the running layout model's
**19** labels carry no list class.
