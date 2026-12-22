# The Paragraph Marks Come From the Reading the Chunk Reads

**Priority:** 00323
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. PENDING — 2026-12-17,
  opened from `00322` round 15's close, where the sample check was run on the product's own path for
  the first time and the figure came back **5** against the **18** the tests assert.
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-17
**Owner:** Agent

## Goal

The paragraph breaks a two-column page prints survive into the chunk, on the reading the chunk actually
classifies — so the reader's sample and the product agree on one figure instead of two.

## What was measured, in `00322` round 15

Three figures for the same two pages of *Science of Everyday Things* (36–37), and they do not agree:

| Reading | Paragraphs on pp. 36–37 |
| --- | --- |
| The committed sample (`sample-chunks/00001_Conservation_Laws_of_Mass.md`) | **12** |
| `route_over_a_real_book` as committed — `read`, `folios`, `indents`, no `columns` | **18** |
| The same route with `columns::apply` added, which is the path **333 of 365** pages walk | **5** |

The third is the product's. `route_over_a_real_book` never ran `columns::apply`, so `page.columns` was empty in
both fixtures and the route under test was the **single-column** one, on two pages the book prints as
two-column. The gate's *"pages 36–37 reproduce the committed sample"* was therefore measured on a path the book
does not walk, and the **18** in the assertion is the single-column figure.

## Where the marks go, and why a better fragment rule is not the fix

`crates/chunk/src/chunk.rs:346` reads

```rust
let fragments: &[String] = if page.columns.is_empty() { &page.indents } else { &[] };
```

so a two-column page gets **no** paragraph marks at all. The guard is there for a reason, and the reason is
locating rather than deriving:

- `indents.rs` is already column-local — `COLUMN_POINTS = 20.0` reads a line's margin from the lines within
  twenty points of it, and `MAX_INDENT_POINTS = 40.0` bounds an indent — so the derivation is not what fails.
- Dropping the guard and using `&page.indents` on every page gave **34 / 93 / 11 / 7 / 4 / 2** over the **357**:
  the openings unmoved at **34**, and the endings **66 → 93**, the bare one-word line **0 → 11**, the fused
  run-in **2 → 4**, the URL **1 → 2**. Reverted; `cargo test -p chunk` **215 passed, 0 failed**.
- The two readings do not agree. `indents::apply` marks from `PageLines`, which `read::read` fills with
  `span_lines` — character baselines split on every size or bold change, **109** lines on page 39 against the
  **68** `FPDFText_GetBoundedText` prints — while the chunk classifies `page.text`, the bounded reading. On
  pages 36–37 the fragments still locate and the indents give **18** against **5**; over the whole book the same
  fragments give **93** endings against **66**.

So the guard is right for most pages and wrong for these, and the marks have to come from the lines the chunk
classifies. **A parallel per-line vector cannot be zipped against `page.text`**, because the two readings carry
different line counts — **109** against **68** on page 39 — which is the fact `00321` already recorded in
`chunk.rs`'s own comment.

## The fragments are right, and the text they are placed into is interleaved

Measured after the task was filed, on the same two runs. Chunk `00041` is **page 48** (`pp. 48-48` in the run's
own chunk list), and page 48 carries **24** fragments — the body's paragraph starts (`The same principle appli…`,
`In old Superman comics,…`, `THE CRACK OF THE BAT:`, `Consider the momentum ch…`) and the reference list's own
one-line entries (`Wesley, 1991.`, `Sterling, 1999.`, `<http://www.glenbrook.k1…`, `(March 7, 2001).`).

**24 fragments and 25 blocks.** `breaks_in` returns at most one offset per fragment
(`crates/chunk/src/prose.rs:585-620`), so the count is the marks landing, and most of them are correct — a
bibliography is one entry per line. The extra blocks end mid-thought because the page's **text** is the fused
reading: line 1 of page 48 is `Momentum The same principle applies if one were`, the running head and the body's
first line on one baseline, so a break placed at a fragment inside it cuts a sentence. Over the book the
unmarked endings went **220 → 353** by count and **66 → 93** by the scorecard's, across **64** chunks.

**So the two readings are the problem, and the split is the other way from what `00321` recorded.** The
*bounded* reading — `FPDFText_GetBoundedText`, **91** printed lines on page 36 — is the clean one: one line per
visual line, page 48's lines 2–8 each a single column's line. The *span* reading — `read::span_lines`, **105** on
page 36 and **109** on page 38 — is the fused one, and it is the one `indents::apply` marks from, because
`PageLines` is where the left edges live. The marks come from the fused reading and are placed into the clean
one.

That is the round's decision, and the measurement says which side moves: the marks need the clean reading's own
lines, and the clean reading carries no geometry — so the geometry has to be attached to it rather than the
text replaced by the fused reading.

## The marks are not the lever, and the four combinations are measured

Built and run on the same binary four ways: the guard in `chunk.rs:346` on or off, and the break placed by byte
offset in the joined stretch (today) or at the head of a printed line (`groups_of`, `paragraphs` re-cut,
`breaks_in` and `insert_breaks` removed, six tests replaced by four, `cargo test -p chunk` **211** and clippy
clean). Over the **357**:

| guard | placement | openings | endings | no prose | bare one-word | fused | URL |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **on** | **offsets — today** | 34 | **66** | 7 | **0** | **2** | **1** |
| on | line boundaries | 34 | 68 | 7 | 0 | 2 | 3 |
| off | offsets | 34 | 93 | 7 | 11 | 4 | 2 |
| off | line boundaries | 34 | 92 | 7 | 2 | 4 | **25** |

**The baseline wins every column**, and the reason is the guard: on a two-column page it hands `paragraphs` no
fragments at all, so **333 of 365** pages carry none under either placement, and the placement rule only moves
the pages that do. Supplying the marks splits the page whatever the placement — **92** and **93** endings — and
at line boundaries the URL class goes **1 → 25**, because a reference list's one-line entries each open a group
and every `<http://…` is then cut at a line head.

So the task's premise is wrong as filed. The marks are suppressed on the pages that need them and harmful on the
pages that have them, which makes the lever the **fused reading they are computed from** rather than where they
are placed — and the clean reading carries no geometry through pdfium's public API (`segments()` groups into
**109** against the **91** printed lines on page 36). What is left is per-page evidence rather than a global
rule: pages 36–37 print **8 + 9** paragraph starts and the indents give **18**, so the marks are right there.

## What the round would decide, before it is written

Which reading the chunk reads. `page.text` is `normalise(&text_layer.all())` and carries no geometry; the
geometry lives on `LineFacts.x`, taken from the character that opened a span line. So one of the two has to
move: either the chunk classifies the span lines and the bounded reading stops being the text, or the marks are
derived from the bounded reading's own characters and the span-line reading stops being the source of them.
`read::span_lines`'s own doc names the cost of the first — reading the span lines put `…real val` and `ues.`
back together badly and `a paragraph ends on a word, mid-sentence` went **72 → 165**.

## Gate, stated before the round

- `the_route_breaks_the_pages_where_the_book_indents` passes on the product's path, and its figure is the
  product's own — not a number carried over from a path the book does not walk.
- `a paragraph ends on a word, mid-sentence` does not go up from **66**.
- `opens mid-sentence` does not go up from **34**; the four column routes measured in `00322` are **17 / 81 /
  83 / 41**, **23 / 90 / 81 / 41**, **45 / 77 / 84 / 4**, **21 / 67 / 0 / 6 / 2 / 1**, and the last is the only
  one that improved the class, at the cost of the paragraphs.
- The committed sample's **12** is the figure the reader judged, so a route that reproduces neither **12** nor
  the book's own **8 + 9** paragraph starts on those two pages is a regression and is named as one.
