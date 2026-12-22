# 00387 — Stage 4: a sentence does not end at a paragraph break

## The defect, named by the reader

The reader, 2026-12-22, on the science edition: *"some words are cut off, and some newlines happen too early in
wrong places, and some titles precede with `|`."* The second of the three is the largest and it was **not** named
before this message.

**712 paragraph breaks land inside a sentence** in *Science of Everyday Things*, Volume 2 — a break whose line
above carries no end punctuation and whose line below opens in lower case. Measured on the assembled book and on
the **31** chapter files: **712** on both sides, so the chunker makes them and the assembler carries them
unchanged.

```
It is easy to understand,
                                     <- a paragraph break, and a comma above it
then, why governments want to standardize weights and measures…

Scientists
                                     <- a paragraph break, and one word above it
almost always use the metric system, not because it is necessary…
```

**Why it reads wrong.** A paragraph break is a visible gap in the rendered book, so **712** of them put **712**
gaps in the middle of sentences. The page printed those lines as one run; the break is the pipeline's, not the
author's.

## The other two, measured on the same book

**Two titles carry a leading `|`** — `|KINEMATICS AND PARTICLE` and `|DYNAMICS`, in the contents list, both of them
real chapter titles the page printed on two lines. `lines::block` writes `|` on every row of a run the page holds
apart (`crates/chunk/src/lines.rs`, `MINIMUM` **2**), so a two-line title arrives as verse. **2** lines, and both
are titles rather than verse.

**Six lines end mid-word in a hyphen** — `(1627-`, `(1746-`, `(1796-`, `(1824-`, `(1738-` and `ELAS TOM -`. Five are
date ranges cut where the page split them and one is a word broken across a printed line. `00385` names the first
class: `prose::joins` reads **letters only**, and `(1627-` carries none, so the pair stays cut.

**Words are also cut inside emphasis** — `*Real-Li*fe Applications` and `*Where t*o Lear`, where the page's bold
run ends mid-word. That is the text layer's own damage and not a paragraphing decision.

## The mark is a run-length rule and not a reading of the page

The reader, 2026-12-22: *"Are you sure it is easy to detect poetry line mark from noise in cruncher? Just
checking."* **It is not**, and the two `|` titles above are one instance of a wider defect. Measured over the
four assembled books: **1 077** marked rows in **111** runs.

`crates/chunk/src/lines.rs` marks a run the page holds apart at `MINIMUM` **2** and asks nothing about what
the run says, so the mark fires on anything printed as two short lines. What the runs actually carry:

| Book | Marked rows | Runs | Two-line runs carry |
|---|---|---|---|
| Rumi poetry, 33 pages | **623** | **48** | Verse — and a title with its translator credit, `Rumi 'I Am Wind, You are Fire' / Translation by Annemarie Schimmel` |
| *Who Really Rules the World* | **440** | **56** | Cover-page fragments — `Love, / *David Icke*` |
| Britannica, 100 pages, no text layer | **12** | **6** | **Noise and maths** — `w- Corona borealis Xretfrkvov (3op / w Hercules…`, `1 i 2 3j 5? 2 / 1 + 2 + 2+2 + . -` |
| Science of Everyday Things, Vol. 2 | **2** | **1** | A chapter title — `KINEMATICS AND PARTICLE / DYNAMICS` |

So the mark is right on the book written in verse and wrong on the three that are not: on the OCR'd
encyclopedia **every** two-line run is noise or a maths line, on the physics book the only run is a title,
and on Icke's cover page they are title fragments. **1 077** rows carry the mark and only one book's worth
of them is verse.

**What follows for the standard.** The line mark stays — the reader, 2026-12-22 — because it is AsciiDoc's
own and §4a counts line breaks the author wrote deliberately. But keeping the mark does not settle when it
is written: the standard needs the rule that separates verse from a title, a cover page, a maths line and
OCR noise, and that rule is this task's, not the base model's.

## The gate

A paragraph break lands where the book ends a sentence, and the count is measured on the chapters and on the
assembled book rather than asserted — with the two readings compared on the same binary, the rule on against the
rule off, because the archive's stored chapters are stale.

## The rule, run and measured

**The defect was in the paragrapher, and it was the page's own crossings.** `prose::paragraphs_split` takes the
page's column and edge crossings as **segment bounds** and pushes every segment's paragraphs into one list, so
each crossing lands in the book as a paragraph break and nothing asks whether the sentence above it ended.
`prose::breaks_in` does ask — for the breaks a layout fragment locates — but the crossings never reach it. The
page seam asks the same question at a page boundary, through `seam::continues`; inside a page nothing did.

**The rule** (`crates/chunk/src/prose.rs`, `join_across_breaks`): a break inside the page carries the page seam's
own test. A heading, an item, a figure and emphasis are not a continuation, and a block ending on a full stop is
a thought ended, so those stay apart.

**Measured with the rule off against the rule on, on the same binary, over the four assembled books:**

| Book | Rule off | Rule on |
|---|---|---|
| Rumi poetry, 33 pages | **6** | **1** |
| Britannica, 100 pages | **455** | **390** |
| *Who Really Rules the World* | **26** | **21** |
| Science of Everyday Things, Vol. 2 | **609** | **22** |
| **Total** | **1 096** | **434** |

**662 closed, 60%.** No book moved the other way.

**The figures above were taken on a count that does not reproduce**, and the re-taken measure is below — a
re-cut of the same book on the same binary returned **504 – 525** blocks across nine runs
(`00388_Stage4_the_same_book_re-cuts_to_a_different_book_each_run.md`), so a before-and-after pair taken
across that spread is not a comparison. The rule's own effect on the reader's example is not in doubt: the
sentence now reads as one paragraph.

**The words did not move.** The token streams are **identical** on all four books — **5 267**, **127 055**,
**19 738** and **201 332** — and the one place they differ is an improvement: with the rule off the physics book
splices a figure citation into the middle of a sentence (`concept of light without image::p00359-00.png[figure]
FREQUENCY AND WAVELENGTH RANGE.`), and with it on the sentence reads `concept of light without heat.`

**The check moved +3 and +2, and the movement is the fix.** `307 → 310` on Rumi and `235 → 237` on the physics
book; the other two books are unchanged. The only class that moved is `split_blocks` (**9 → 12** and **2 → 4**),
and `editorial::check` reports an element as an **absence** when the chapter carries **zero** of it — so a
chapter that now has no mid-sentence pair is counted as missing one. The rule landed and the checker reads it
backwards, which is `00380`'s own ground.

**Tests: 669 passed, 0 failed**; clippy clean at the workspace root.

## The measure, re-taken

**A break is a blank line between two paragraphs, and the count is over paragraph pairs** — the upper one ending
on something other than `. ! ? : ; " ” )` and the lower one opening in lower case, with a heading, an item, a
figure and a line block left out. That is the break the reader sees: a gap in the middle of a sentence.

**Measured on the four assembled books, on one binary, after the re-cut became repeatable:**

| Book | Breaks | Blocks | Anchors | Tokens |
|---|---|---|---|---|
| Rumi poetry, 33 pages | **3** | 125 | 19 | 5 267 |
| Britannica, 100 pages | **399** | 717 | 74 | 127 055 |
| *Who Really Rules the World* | **49** | 525 | 92 | 19 740 |
| Science of Everyday Things, Vol. 2 | **99** | 3 225 | 1 292 | 201 332 |
| **Total** | **550** | | | |

**504** of them sit on the encyclopedia, and **261** of the encyclopedia's are in one chapter,
`00005_Continued Fractions` — the OCR'd mathematics pages. The physics book's **99** are mostly a caption
above a figure line, which `seam::is_figure` holds apart by design.

### The page-level extension, run and dropped

The same test was run over the whole page rather than over the stretches one call produced, on the ground that
a page whose lines are set apart sends the prose between them through a call each and the joins never met.
Measured, it buys nothing and costs two things:

- **Zero breaks closed.** **550** before it and **550** after it, on all four books.
- **Two cover-page titles fused into one line**, and a third split in two:
  `Livestock Selling Out` / `Selected Clips from 'They Live'` came back as `Livestock Selling Out Selected
  Clips from 'They Live'`, and `Robert Bryant - another JW Murderer! … New! - Master the Matrix *April 30,
  2002*` was cut into two paragraphs.
- **A heading and its anchor lost on two books** before the guard — `==== theories` on the encyclopedia and
  `==== . f = 1 T = 1` on the physics book — because `syntax::heading` hands a title over as a **bare title**
  when the title is not a name, so `seam::is_heading` had no mark to read. Guarding it with a recorded list of
  the run positions (`join_across_breaks(paragraphs, barriers)`) restored both, and the break count did not move.

**The tie-break is the reader's own** — accuracy for the reader — so the extension is out and the committed
rule stands: `join_across_breaks` inside `paragraphs_split`, one call over the stretches a page's crossings
produce.

### The check, re-taken

`--check-entry` over the four books on the fixed build: Rumi **310**, Britannica **54**, Icke **266**,
physics **237** named defects — **867** in total, and every one an absence but the six on Icke. The figures
are the same as before the re-cut became repeatable, so the determinism fix moved nothing.

## What is left

**550**, and **504** of them on the encyclopedia — **399** on the 100-page book, **261** of those in
`00005_Continued Fractions`. Chapter `00003` of the 100-page book carries **189** blocks over **31** pages, so
the breaks are **inside** the pages and not at page seams, and `breaks_in` cannot produce them — a break it
keeps carries either a sentence mark above or capitals below, and both of those are outside this defect. So the
source is one of the readings between `paragraphs_split` and the chapter, and it is not yet named.

**Two of the reader's three defects are still open**: the **2** titles carrying a leading `|` and the **6** lines
ending mid-word in a hyphen, plus the words cut inside emphasis.