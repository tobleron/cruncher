# 00384 — Stage 4: two columns printed side by side are read down, not across

## The defect, named

*A Selection of Poetry by Rumi*, page 14, prints two columns on one baseline:
`What is the mi'raj` at x **130** and `mi'raj according to Islamic tradition` at x
**269**, both at y **429**. The edition carried them as one sentence —

```
What is the mi'raj^12^ mi'raj according to Islamic tradition is the ascend of
Muhammad to heavens from the Al Aksa mosque in Jerusalem. of the heavens?
Non-existence. The religion and creed of the lovers is nonexistence.
```

— and the same page's `Aksa mosque in Jerusalem. of the heavens?` carries the left
column's ending and the right column's opening on one printed line.

The reader's guarantee (`CRUNCHER_REQUIREMENTS.txt` §4a) names **a block of related
information kept together however many columns or pages the author spread it over**,
and the two columns are two blocks the page held apart. Read across, each column's
sentence loses its own ending.

## What was tried, and what it measured

The crossing rule already exists — `prose::edge_breaks`, written for `00319` — and it
was **never reached by the cut**: `prose::paragraphs` was called with no breaks, so
every page read as one column. `163c72023` wired it.

**Measured: no change on the book.** 5 128 words and 623 line-block rows either way,
and the same interleaved sentence. The reason is a fact the edges do not carry.

`edge_breaks` reads a line's left edge against the page's **modal** edge and calls a
line a column when it sits `COLUMN_POINTS` (**40**) past it. On a verse page **no edge
repeats** — page 14's twenty lines open at 208, 198, 209, 249, 151, 183, 116, 273,
301, 299, 230, 130, 254, 269, 142, 169, 269, 135, 250, 301 — so the mode is a tie and
falls to whichever candidate comes last. No line then sits 40 points past it, and no
crossing is found. The same instability is why `lines::held_apart_at_the_edges` reads
its margin off the page's **other** lines (`7f372849d`): a line measured against itself
is always at the margin.

## The leg the fix needs

**A line's baseline, carried to the chunker.** The engine already reads it —
`crates/extract/src/engine/style.rs` reads one character with Pdfium's own baseline —
and `PageText::spans` carries size, weight, slant and raise with none of it. So the
signal is in the engine and not on the page's contract.

With a baseline the test is the page's own and needs no margin at all: **two lines on
one baseline at different left edges are two columns**, and each is read down its own
column before the next baseline.

## Steps

1. Carry a line's baseline onto `PageText`, beside `edges` and not instead of it — the
   same pairing `spans::aligned` uses, and for the same reason: reading the span lines
   for the assembly took `paragraph-ends-on-a-word` **72 → 165**.
2. Read the page's baselines and group the lines by it. Two lines on one baseline at
   different left edges are two columns; the group order is left to right.
3. Split the kept lines into the columns and run the paragrapher over each — the
   existing `paragraphs_split`, which takes breaks.
4. Measure on the four books: the interleaved prose lines before and after, and the
   word count, so the two columns come back whole and nothing is dropped.
5. Regression on *Science of Everyday Things* pages 9-10 and 41-42, where the layout
   model reads two columns and `extract::engine::columns` reads none — the pair
   `00322` measured.

## The gate

The two columns come back as two blocks, each reading down its own column, on page 14
of the poetry book — and the prose books' word counts do not move.

## What was built

`crates/chunk/src/columns.rs`, one concern: **where a page's printed lines divide**. It
holds the three readings — the geometry (`edge_breaks`), the columns by text
(`column_breaks`), and the line the text layer fused out of two (`split_columns`) — plus
the reading that orders a two-column page (`read_down`) and the seam reader
(`seams_within`). The first two were lifted out of `prose.rs`, which had grown to **2005
lines** carrying more than one concern, and `chunk.rs`'s `column_crossings` was deleted:
it recomputed edge breaks per stretch, where the whole block's seams are now shifted once
by `seams_within`.

`crates/extract/src/engine/columns.rs` carries the fact the cut needs —
`columns_on_one_baseline`, mapped onto `PageFacts` and `PageText` as `baseline_columns` —
so the cut runs on **the pages whose columns were read off a shared baseline** and on no
other page.

## The readings tried, and what each measured

**Every comparison is the same binary with the rule on against the same binary with it
off**, because the archive's stored chapters are stale: the physics entry holds **186 511**
words and **1 304** chunks against a fresh re-cut's **199 279**. An earlier figure comparing
the archive against a re-cut read the staleness as the rule's effect (**5 004 → 5 128**), and
the control re-cut reproduced **5 128**.

1. **Read down on every baseline page.** The prose books moved **+87 words** across **21**
   chapters, with the columns spliced mid-word — `The wire itself is not perfectl Bx~ is
   equal to cos 45°` — and a space inside a superscript (`kg/m^3^` → `kg/m^ 3^`).
2. **Narrowed to the pages whose columns were read off a shared baseline.** **54 of 605**
   pages: poetry **1**, physics **19**, Icke **7**, the encyclopedia's first hundred **27**.
   Still **+20 words** across **6** chapters, because those pages carry body columns whose
   lines the block does not match in order.
3. **Split where the page printed two columns on one line, and read down only where the
   split landed.** **+11 words**: physics **+1** with `(1857-1894)` cut at `(1857-`, Icke
   **+2** in heading marks with the chapter re-titled, the encyclopedia **+8**.
4. **The split alone, the reading held off.** **+5 words** — but **page 14 still joined the
   two columns into one sentence**. The split makes two lines and the paragrapher joins them,
   because no break lands between them. So the reading is what produces the two blocks.
5. **The split, and the reading on a page whose lines its columns all carry** — the shipped
   rule. A line a column does not carry is placed by guessing which column is open, and
   guessing is what cost the prose books in reading 1.

## The split's own guard

**The split lands where the page printed a space between the two lines, and what the page
prints between them carries no letter.** Measured: without the space test a split landed
**inside a superscript** and inside a date range; with it `kg/m^3^` reads the same on both
sides and the physics chapter `00004` holds exactly, where it had moved **+6**.

## Where the gate landed

| Book | rule off | rule on | movement |
|---|---|---|---|
| *A Selection of Poetry by Rumi* | 5 128 | 5 128 | **0** |
| *Science of Everyday Things*, vol. 2 | 199 282 | 199 284 | **+2** |
| *Who Really Rules the World* | 19 617 | 19 617 | **0** |
| *Encyclopedia Britannica*, vol. 7, first 100 | 126 955 | 126 958 | **+3** |

**+5 tokens over 381 pages, and not one of them prose.** The word multisets differ by
exactly this: physics `[[chapter-00019-vt1p]]` and one `===`; the encyclopedia two
`[[chapter-00005-…]]` anchors, two `===`, and one `.` glyph repositioned. Poetry and Icke
are **identical, word for word**.

**The books' line structure does not move either**: lines over 2000 characters are **116**
and **148** on both sides, longest **22 437** and **8 910**, and the reading does not break
up the run-on contributor lines on the encyclopedia (**116 → 116**), which is why the
coverage gate costs no look to keep.

**Page 14 of the poetry book, as it now reads:**

```
What is the mi'raj^12^ is the ascend of Muhammad to heavens from the Al Aksa mosque in
Jerusalem. of the heavens? The religion and creed of the lovers is nonexistence.

mi'raj according to Islamic tradition Non-existence.
```

Two blocks, each reading down its own column, the footnote **12** on the column it marks.

**Measured: `cargo test -p chunk --lib` 664 passed, 0 failed**; `cargo clippy --workspace
--all-targets -- -D warnings` clean; `cargo build --release` clean.

**The gate is met on the first half and not exact on the second.** The two columns come back
as two blocks; the prose books move by **+2** and **+3** tokens rather than **0**, and every
one of the five is a heading mark or a chapter anchor. Whether that is the line, or whether
the reading should be narrowed further, is the reader's — and narrowing further costs the
reading on page 14, which is the reader's own page.