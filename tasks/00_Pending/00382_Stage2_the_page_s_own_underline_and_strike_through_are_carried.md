# 00382 — The page's own underline and strike-through are carried

**Priority:** 00382
**Status:** IN_PROGRESS — steps 1 and 2 are measured; the leg waits on the reader's eyes
**Stage:** 2 — extract (`crates/extract`)
**Created:** 2026-12-21
**Owner:** Agent

## Goal

Read the page's decoration flag at extraction and carry it into the edition, so underline and strike-through reach the
reader's book instead of being dropped.

## Context

The reader's guarantee names both marks: *"bold, italics, underlined, crossed, superscript"* (`CRUNCHER_REQUIREMENTS.txt`
§4a). Asked whether the leg reads the flag now or later, the reader chose **now** (question 4, 2026-12-21).

**The measurement behind it.** The page's span contract is `crates/extract/src/engine/style.rs:74` —
`Span { text, size, bold, italic, raised }` — and it carries **no** underline and **no** strike-through field, so the
two marks have nowhere to land today. The base model carries both (`[.underline]#…#` and `[.line-through]#…#`, in
`docs/base_book.adoc`), and the writer's marks are the two-character pair in `crates/chunk/src/layout.rs`
(`EMPHASIS: [char; 2] = ['*', '_']`).

**Unmeasured, and the first step:** whether any page of the three books prints either mark. The reader's rule is that a
claim about the finished edition is measured on a book and not asserted, so the leg is sized by what the library
actually carries.

## Step 1, measured 2026-12-21 — the library prints neither mark as an annotation

`crates/extract/examples/decoration.rs` reads every page of the three books and counts what the pages carry as
decoration:

| Book | pages | underline | strike-out | squiggly | highlight | links | other |
| --- | --- | --- | --- | --- | --- | --- | --- |
| *Science of Everyday Things* | **365** | **0** | **0** | **0** | **0** | **0** | **0** |
| *Who Really Rules the World* | **107** | **0** | **0** | **0** | **0** | **1 496** | **20** |
| *Encyclopedia Britannica* | **100** | **0** | **0** | **0** | **0** | **0** | **0** |

**572 pages, and not one underline or strike-out.** Pdfium carries both as annotations
(`pdfium-render-0.9.7/src/pdf/document/page/annotation.rs:98`), and the character attributes the reading leg takes are
size, weight and slant (`crates/extract/src/engine/read.rs:151`) — decoration is not among them, so a page's underline
in a typeset or scanned book is either a drawn rule or nothing, and the two are not the same fact.

**What the sweep did find:** **1 496** link annotations on the website book, which is what a printout of a site
carries, and **20** other annotations. The physics book's links are printed as text — the check reads `http://` inside
the chapters, not from the page — so the guarantee's *links* item is real on the website and present in the text
elsewhere.

**So the flag is added against a fact that is not yet known.** Step 2 waits on whether the pages **draw** the marks:
the annotation route is empty over this library, so the question is a rendered page and a reading of it, which is the
read-back leg's shape (`00290`) and not a character attribute. Recorded rather than built on a guess.

## Steps

1. Measure the library: count the pages of all three books whose spans carry an underline or a strike-through. — **done, 0 over 572 pages**
2. Add both flags to the span contract, and carry them through the schema-versioned JSON both engines answer.
3. Emit a writer mark for each in the canonical edition, and render the same mark in the derived one so the two copies
   cannot disagree.
4. Where the library prints neither mark, report the figure and leave the leg in place rather than tuning it to a book.

## Verification

- The span contract carries both flags and the extraction document answers with them.
- The canonical and the derived editions carry the same marks, measured on a book that prints one.
- The three books re-measure after the change with no lost word (`--agreement-entry`).

## Notes

**A mark the page prints and the edition drops is the same defect class the reader named** — the author meant it, and
the restored book does not carry it. It is filed as a leg and not folded into the check, because the check counts
against the base model and can only report the absence; something has to read the flag for the absence to be filled.

## Step 2, measured 2026-12-21 — the pages **do** draw rules

`crates/extract/examples/rules.rs` renders every page through the plates leg's own render and reads the pixels: a
horizontal run of ink is a rule, and **a run has to reach into the row above and the row below** to be counted, because
a line of type also produces long runs — the strokes of a bold heading chain across a row. Both figures are reported.

| Book | pages | runs under a word | **drawn** under a word | across a column | across the page |
| --- | --- | --- | --- | --- | --- |
| *Science of Everyday Things* | **365** | 19 329 | **625** over **143** pages | 7520 / **363** over 122 | 1 446 / **149** over 80 |
| *Who Really Rules the World* | **107** | 32 609 | **370** over **66** pages | 27 743 / **356** over 49 | 15 977 / **290** over 38 |
| *Encyclopedia Britannica* | **100** | 130 | **46** over **9** pages | 42 / **8** over 5 | **0** |
| *A Selection of Poetry by Rumi* | **33** | 40 | **14** over **13** pages | 12 / **5** over 5 | **0** |

**605 pages rendered, and the pages carry drawn rules.** The physics book has word-length rules on **39%** of its
pages, the encyclopedia on **9%**, Icke on **62%**, and the poetry book on **39%** — measured on the fourth book
2026-12-21, which the first sweep did not cover, so the figure was 572 pages over three books until then. So the flag is not empty: the marks reach the page and are dropped on the
way into the edition.

**What the number is and is not.** A rule under a word, across a column and across the page are three different things —
an underline, a table line and a divider — and the render cannot tell them apart without reading the page. The three are
reported separately rather than folded into one figure, and the reading of an individual rule belongs to the page leg
(`00290`) and not to this measurement.

**The next step, and what blocks it.** Whether a word-length rule is an underline under a word or a rule beside one is a
question for the reader's own eyes: a crop of one page carrying the mark, named here, so the double-check is the
reader's and not the model's. The standing rule is that a vision pass is trusted only after the reader's eyes have
confirmed it.

## Step 2 extended to the fourth book — 2026-12-21

**The poetry book was not in the first sweep**, which ran over 365 + 107 + 100 = 572 pages and stopped there. It is
measured now, so the figure the leg is sized on covers every book the rule set has been run over:

| Book | pages | drawn rules under a word | share of pages |
| --- | --- | --- | --- |
| *Science of Everyday Things* | 365 | 625 over 143 | 39% |
| *Who Really Rules the World* | 107 | 370 over 66 | 62% |
| *Encyclopedia Britannica* | 100 | 46 over 9 | 9% |
| *A Selection of Poetry by Rumi* | 33 | 14 over 13 | **39%** |
| **Total** | **605** | **1 055** over 231 | 38% |

**The reader's own check is still the block.** A word-length rule on a poetry page is either an underline under a word
or a rule beside one, and the render does not tell the two apart. A crop is owed to the reader's eyes before step 3
builds the flag, by the standing rule that a vision pass is trusted only after the reader has confirmed it.

