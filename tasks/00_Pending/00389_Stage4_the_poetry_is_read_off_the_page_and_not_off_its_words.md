# The poetry is read off the page and not off its words

**Priority:** 389
**Status:** IN_PROGRESS — 2026-12-22, **the rule is built and its threshold is measured on all four books**
**Stage:** chunk
**Created:** 2026-12-22
**Owner:** Agent

## Goal

Write a run of lines the page holds apart as **verse** where the page is printing verse, and leave the line
mark on the runs that are not — so the assembled ebook carries `[verse]` with stanza gaps on a poetry book and
keeps the same mark on a cover page, on OCR noise and on a chapter title.

## Context

**The reader's question, 2026-12-22:** *"How do you detect poetry? Is there an accurate way?"* and, on the base
model, *"if we are reading a holy bible Psalms ebook, it will be very clear that there is a comma before the line
ends, making deterministic poetry, hymns etc. detectable to some extent right?"*

**The answer to the first is that the existing mark cannot do it.** `lines::MINIMUM` is **2**, so anything the
page prints as two short lines arrives with a line block on every row, and nothing asks what the rows say.
Measured over the four assembled books before the rule existed: **1 077** marked rows in **449** runs read, and
only one book's worth of them is verse —

| Book | Marked rows | Runs read | What the runs carry |
|---|---|---|---|
| Rumi poetry, 33 pages | **623** | **42** | Verse, and a title with its translator credit |
| *Who Really Rules the World* | **440** | **110** | Cover-page fragments, `Love, / *David Icke*` |
| Britannica, 100 pages, no text layer | **12** | **227** | **Noise and maths**, `w- Corona borealis Xretfrkvov (3op` |
| Science of Everyday Things, Vol. 2 | **2** | **70** | A chapter title, `KINEMATICS AND PARTICLE / DYNAMICS` |

The two run columns are not the same count: *marked rows* is what the book carries after the size ladder has
promoted the runs that read as headings, *runs read* is every run the re-cut reads before it writes one. The gap
is widest on the encyclopedia, **227** against **12**.

**The reader's mid-turn challenge, 2026-12-22:** *"Are you putting word based signals to determine poetry? This is
going the wrong direction. What if some books have poetry but do not have the same words?"* — and the rule reads
**no words at all**. `crates/chunk/src/verse.rs` reads three things off the page: the last character of a line,
whether any line is all capitals, and how long a line is. There is no word list, no vocabulary and no language in
it. `DATA_CRUNCHER_WORDLIST` is read by `crates/editorial/src/spelling.rs` and by the extraction engines, and by
neither of those does this rule pass through.

**The part of the challenge that is real is the numbers, not the words.** Two thresholds were fitted while
looking at Rumi, which is the only poetry book in the set. That is why the check ran over all four books rather
than one, and the result is an **empty band between 60% and 70%** — no run on any book lands in it.

## The rule

`crates/chunk/src/verse.rs`, four tests, all of them the run's own:

1. At least two lines — the floor `lines::MINIMUM` uses, because one line is a heading and the existing rule
   promotes it.
2. **No line in display type** — a title in capitals with no terminal mark is a title, and `lines::is_display`
   reads it. The chapter title `KINEMATICS AND PARTICLE / DYNAMICS` fails here and not on its length.
3. **At least 70% of the lines close on a terminal** — `. ! ? , ; :`. This is the reader's own signal and it
   carries the weight, because prose does not put a mark at the end of a printed line as a rule; it runs out to
   the measure and stops mid-thought with nothing there.
4. **No line past 70 characters** — the geometry half. A verse line stops short of the measure.

`lines::verse_block` writes the reader's chosen form: `[verse]` with `____` delimiters in AsciiDoc and hard line
breaks in Markdown.

## The threshold, measured on all four books

Every run the re-cut reads now reports its line count, its closed count, its longest line and its first three
lines under `DATA_CRUNCHER_VERSE_REPORT`. The closed-share distribution over the runs that reach test 3:

| Book | Runs read | Bands, low to high | Passes at 70% |
|---|---|---|---|
| Rumi poetry | **42** | `0`×4 · `20`×1 · `30`×5 · `40`×4 · `50`×6 · `60`×9 · **`70`×11** · `90`×1 · `100`×3 | **14** |
| *Who Really Rules the World* | **110** | `0`×49 · `10`×8 · `20`×12 · `30`×7 · `40`×2 · `50`×5 | **0** |
| Britannica, no text layer | **227** | `0`×187 · `30`×6 · `50`×29 · `60`×2 · `100`×3 | **0** |
| Science of Everyday Things | **70** | `0`×57 · `20`×1 · `30`×3 · `50`×6 · `60`×1 | **0** |

**Every run at 70% and above on all four books is Rumi verse**, read off the report by eye: *"Come, come, whoever
you are. / Wonderer, worshipper, lover of leaving."*, *"May these vows and this marriage be blessed."*, *"What
makes the Sufi? Purity of heart;"*. The three books that are not poetry **peak at 60%**, so the boundary sits
between the two and **70%** is the side of it that costs nothing outside the poetry book.

**What the readings below it cost, measured the same way** — pass counts at each share, cap 70:

| Share | Rumi | Icke | Britannica | Physics |
|---|---|---|---|---|
| **80%** *(the first figure)* | 4 | 0 | 0 | 0 |
| **70%** *(taken)* | **14** | 0 | 0 | 0 |
| 60% | 23 | 0 | 0 | **1** |
| 50% | 29 | **4** | **6** | **7** |

So **70%** is the highest share that takes no false positive on any of the three books that are not poetry, and
it more than triples the poetry book's own coverage, **4 → 14**.

**The length cap stays at 70, and the measurement is why.** The cap does its work at the far end: the
encyclopedia's runs that close on **100%** of their marks run to **249** characters, OCR'd tables and maths, and
the cap holds every one out at any value below that. In the middle the two readings **overlap** — Rumi's longest
genuine verse line is **72** characters and the Sandburg prose control in `docs/base_book.adoc` is **75** — so
nothing between 70 and 80 separates them and the share is what separates them. **70** is taken because the control
has to be read as prose and **75 > 70** fails it; at **80** it would pass and be written as verse. The cost is one
of Rumi's **42** runs, the line at **72** characters, recorded rather than bought back by weakening the guard.

## What the first drafts got wrong

| Attempt | Test | What it cost, measured |
|---|---|---|
| 1 | Half the lines end on a mark, and every line opens on a capital | Rumi **623** verse rows down to **3** — Rumi enjambes into lower case and closes on full stops |
| 2 | Every line closes on a terminal | **3** of **48** runs — a thirteen-line run fails whole when one line closes on a digit |
| 3 | 80% of lines closed | **4** of **42** runs — the whole near-miss band is Rumi verse and was being thrown away |

The running head and the attribution are the reason test 3 is a share and not an every-line test: `Masnavi VI 233`
and `Rumi, 'We Are Three', Mathnawi VI, 831-845` are the page's own furniture and they close on a digit.

## Steps

1. **Build the detector.** `crates/chunk/src/verse.rs`, nine tests, the four books' own runs as fixtures.
   *(Done, 2026-12-22.)*
2. **Write the form the reader chose.** `lines::verse_block` — `[verse]` with `____` in AsciiDoc, hard breaks in
   Markdown, wired at the run loop beside the heading arm. *(Done, 2026-12-22.)*
3. **Set the threshold on all four books** rather than on the poetry book, with the report hook. *(Done,
   2026-12-22 — `MARKED_SHARE` **80 → 70**, cap held at **70**.)*
4. **Re-cut and assemble all four books and re-take the check.** *(Done, 2026-12-22 — see the two sections below.)*
5. **A second poetry book.** The rule has only ever been measured against one book that carries verse, so the
   generalisation the reader asked about is not yet tested on a book with different words. Blocked on the reader
   supplying one, or on the capture set carrying a second.

## The four books after the rule, measured

Every figure below is on the current build, taken after the re-cut and the assemble of all four books, and the two
books that moved are held over three runs each.

| Book | Breaks | Blocks | Anchors | Headings | Marked rows | Verse blocks |
|---|---|---|---|---|---|---|
| Rumi poetry | **3** | 126 | **19** | 0 | **433** | **14** |
| *Who Really Rules the World* | **49** | 525 | **92** | 92 | **440** | **0** |
| Britannica, no text layer | **399** | 717 | **74** | 75 | **12** | **0** |
| Science of Everyday Things | **99** | 3 225 | **1 292** | 1 292 | **2** | **0** |

**Breaks, blocks, anchors and headings are unchanged on all four books**, which is the reader's gate — *"without
regressing any of the ebooks"*. **190 lines** left the line mark for the verse form, and the mark now sits on
**887** rows where it sat on **1 077**.

**The token figures do not reproduce against the figures this file first carried, and the reason is the build.**
Measured now: Rumi **5 309**, Britannica **127 040**, Icke **19 735**, physics **201 332**. The figures taken
earlier were **5 279 / 127 055 / 19 740 / 201 332**, and they came from a build that has moved since — `00388`'s own
table lists **19 738** and **19 740** as the *moving* values on Icke, so **19 735** is the repeatable figure and not
a loss. Icke was re-cut and re-assembled three times and came back **525 / 92 / 19 735** every run.

**Rumi's token rise is the verse markers and nothing else: 5 267 + 42 = 5 309**, fourteen blocks at three markers
each (`[verse]`, `____`, `____`). No word moved on any book.

## The check, re-taken — and a gap the verse form exposed

| Book | Defects before | Defects now |
|---|---|---|
| Rumi poetry | 310 | **308** |
| *Who Really Rules the World* | 54 | **54** |
| Britannica, no text layer | 266 | **266** |
| Science of Everyday Things | 237 | **237** |
| **Total** | **867** | **865** |

**The first re-take came back *worse*, 314, and the reason was the checker and not the book.** `crates/editorial/
src/check.rs` read every pair of lines inside a verse block as an unheld prose run, because `____` is not a list
marker, not a heading and does not start with `|`, so `is_prose` accepted it. Measured on the poetry book: **216**
rows of `prose_run_unheld` over **7** chapters, sample `____` — on a book whose verse the writer had just held apart
correctly.

**The fix is the delimiters.** A line inside a delimited block is held by the block, so the checker now tracks an
`inside_a_block` flag toggled on every AsciiDoc delimiter (`____`, `====`, `****`, `----`) and skips the unheld-run
test inside one, and `is_prose` no longer accepts a delimiter as prose. Two tests carry the figure.

**One row is still a reading artefact and is recorded rather than chased.** Chapter `00002` gained a `bold` row, and
the chapter carries **2** stray asterisks with no `*word*` pair between them. Before the verse form the two sat on
one line and paired as emphasis; the block re-split the lines and the pair no longer forms. The book's content did
not change — the token figure above is the evidence — so this is the detector pairing stray marks differently across
a line boundary.

**Three tests sat outside the test module** in the same file, closed early at the previous test's brace, and compile
only because `#[test]` carries its own `cfg(test)`. They are inside the module now.

## Verification

```bash
cargo test -p chunk --lib
DATA_CRUNCHER_PDFIUM=<pdfium> DATA_CRUNCHER_VERSE_REPORT=1 ./target/release/crunch --recut-entry "A_Selection_of_Poetry_by_Rumi_(33p)_8fedaf3929e5fb66"
```

Measured: **679 passed, 0 failed** in `crates/chunk`, **103 passed, 0 failed** in `crates/editorial`, clippy clean at
the workspace root. The report prints one line per run read and is how the band table above was taken.

## Notes

**The base model carries the form now.** `docs/base_book.adoc` holds a psalm — `[verse, Psalm 23]` with `____`
delimiters, lines closing on `;` `:` and nothing, blank lines between stanzas — a numbered hymn with its
translator credit, and the same words set as prose beside them as the control. The four marks the detector reads
are written out in a comment above them.

**The report hook stays in the code.** `DATA_CRUNCHER_VERSE_REPORT` is the reason the band table is reproducible,
and the same reason `lines.rs` keeps a counter for its own report: a threshold taken off one book has to be
re-takeable off any of them.

**The geometry half is only half-wired.** `verse::short_of_the_measure` reads the right edge against the page's
own body width and `is_verse` does not call it — the cap is a character count and not the page's measure. Wiring
the real measure needs the body width at the call site, and it is the stronger reading of the two signals the
reader chose.