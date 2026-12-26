# 00380 — The chapter is checked against the base model after every write

**Priority:** 00380
**Status:** TO_DO — the first run has landed; the reader's in-progress file is `00379`, so this file stays in `00_Pending/`
**Stage:** 9 — editorial (`crates/editorial`, carried by `crates/chunk` and `crates/cli`)
**Created:** 2026-12-21
**Owner:** Agent

## Goal

Every write of a chapter is followed by a measured check against `docs/base_book.adoc`, so the guarantee the reader
set out is enforced by a number and not by a claim — and every shortfall arrives as a named defect row.

## Context

The reader's round of 2026-12-21 asked how the pre-defined accuracy is *guaranteed* through the restoration
development, and answered the frontier in six prompts. The two answers that open this task:

- **Q1** — *"Yes, 1. But, make sure to include design beautification measures and making the formatting look pretty
  without losing original meaning (such as proper spacing etc.)"*: a measured check after every write, plus the
  presentation measures.
- **Q2** — the guarantee's own list, counted per chapter against the base model's set.
- **Q3** — *"It should be a named defect"*: a shortfall is a row, not a percentage.

The guarantee is written in `docs/CRUNCHER_REQUIREMENTS.txt` §4a. The base model is `docs/base_book.adoc` (**364** lines,
parses clean: title, one author, three toc levels, **145** blocks, two cross-reference warnings), verified through
`cargo run -p chunk --example asciidoc_check -- docs/base_book.adoc`.

The legs that already exist and the check must not duplicate: `crates/chunk/src/layout.rs` (five rules, measured over
the archive in `00379`), `crates/chunk/src/furniture.rs` (`00378`), `crates/cli/src/commands/agreement.rs` (the four
accuracy figures), `crates/editorial/examples/missing_words.rs` (the original's words the edition does not carry).

## Steps

1. Take the base model's element set — what `docs/base_book.adoc` carries — as the reference the chapters are counted
   against, derived from the file and not written down beside it.
2. Build the check as one module in `crates/editorial`: per chapter, count every element of the guarantee's list
   (indentation, capitals, bullets, numbered points, symbols, question marks, mathematics, line breaks, blocks kept
   whole across columns and pages, bold, italics, underline, struck-through, superscript, headings, titles, sub-titles,
   links, images, captions) and report what is present and what is missing.
3. Add the presentation half: spacing between blocks, no double space inside a line, no trailing whitespace,
   indentation kept where the author indented.
4. Write the result as `check.tsv`, one row per defect naming the defect, the chapter and its count.
5. Run it after every write in the pipeline — the layout pass, the strip, the repair leg — so the number is taken on
   what was written and not on what was intended.
6. Re-measure all three books and report the residue as named rows, classified.

## Verification

- The check runs per chapter and reports a count for every element of the guarantee's list, on all three books.
- Every shortfall lands as a named row with a chapter and a count; no check reports only a percentage.
- The presentation half is measured on the same run and its residue is named.
- The books verify after the run (`--verify-archive`), and the two clean books lose nothing.

## The first run, measured 2026-12-21

`--check-entry` runs over all three books, and `check.tsv` carries one named row per shortfall. **20** elements are
counted — the reader's list, in the reader's order — and **five** presentation classes.

| Book | chapters | named rows | of which absences | presentation rows |
| --- | --- | --- | --- | --- |
| *Science of Everyday Things* | **31** | **295** | **264** | **31** |
| *Who Really Rules the World* | **24** | **296** | **293** | **3** |
| *Encyclopedia Britannica* | **6** | **63** | **62** | **1** |

**The presentation half is the part that is real today.** *Science of Everyday Things* carries **31** chapters whose
prose runs on with no blank line before it — the credits pages are the worst, **22** lines in the front matter — and
**2** double spaces. That is the reader's *"proper spacing"* and it is measured on the chapters as they stand.

**The absences are the reference's reach, and that is stated rather than hidden.** The base model is a showcase, so it
carries every element, and a book that has no mathematics reports an absence of mathematics. Whether an absence is a
defect depends on whether **the original page carried the element** — which the page side does not yet answer: the span
contract has no underline or strike-through (`00382`) and the readings do not yet mark equations. So the rows are
published in two kinds and the second kind is what the page legs will turn into a verdict.

**Counts by element, over *Science of Everyday Things*** — the shape the residue has: `underline` **31**,
`numbered_points` **31**, `mathematics` **31**, `line_through` **31**, `line_breaks` **31**, `captions` **31**, `bold`
**27**, `bullets` **22**, `superscript` **11**, `symbols` **6**, `split_blocks` **5**, `sub_titles` **2**, `images` **2**,
`capitals` **2**, `italics` **1**.

## The spacing rule, and the residue it took — measured 2026-12-21

The residue the first run named was **a run of credits**: one person per line, *Kimberley A. McGrath, _Senior Editor_*,
then *Margaret A. Chamberlain, _Permissions Specialist_*. AsciiDoc joins the lines of a paragraph when it renders, so as
they stood the whole run collapsed into one line and the author's own layout was lost.

**`crates/chunk/src/spacing.rs`** — one concern: a run of complete items is held where the page put it with a hard
break, and a wrapped paragraph is left alone. The test is the pair — the line ends on a full stop or a closing mark and
the next opens with a capital — so a paragraph cut mid-thought is never touched.

| Book | lines held | check rows | presentation rows |
| --- | --- | --- | --- |
| *Science of Everyday Things* | **215** | **295 → 237** | **31 → 2** |
| *Encyclopedia Britannica* | **3** | **63 → 61** | **1 → 0** |

**The check had to learn what the fix does**, and it was measured rather than assumed: after the run the presentation
count did not move, because the class counted blank lines and the fix places hard breaks inside a paragraph. The class
is now *a run the writer has not held apart* — two prose lines with nothing between them and no hard break on the line
before — which is the defect and not its remedy.

**What is left on the physics book: 4 double spaces**, in `00019_Thermodynamics` (**3**) and `00020_Structure of
Matter` (**1**) — and they are closed by the same module, measured on the next run: **4 closed**, and the check falls
**237 → 235** with **every remaining row an absence** and the presentation residue at **0** on both books.

**The rule is idempotent, and the second run shows it.** On the repeat run the physics book places **0** lines held and
closes **3** marks, because the first run already placed them — a run over its own output does not double up, which is
what a check that runs after every write needs.

## The page side answers it, and the absences fall — 2026-12-22

**The reader's ruling of the same day, from three offered next steps:** *close the absences*. **862 of the 871 rows
were absences** and only **9** were named, so the work was the question this file had left open: *"whether an absence
is a defect depends on whether the original page carried the element — which the page side does not yet answer."*

**`crates/editorial/src/page_side.rs`** — one concern: **what a book's own pages carry**, read **per page** and not
per book, because a chapter is a page range. *Who Really Rules the World* carries bold on **91 of 107** pages and *A
Selection of Poetry by Rumi* on **6 of 33**, so a book-wide answer would call every chapter of the first book
defective and every chapter of the second clean.

**What the page contract carries — measured over all four books.** `PageText` carries `spans` (one run per line, each
with `bold`, `italic` and `raised`), `images`, `indents`, and `regions`, whose labels are the layout model's own.

| Book | Pages | bold | italics | superscript | images | indentation | `figure_title` | `doc_title` | `paragraph_title` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rumi poetry | 33 | **6** | **7** | 1 | 1 | 24 | 0 | 1 | 21 |
| *Who Really Rules the World* | 107 | **91** | 6 | 1 | 55 | 51 | 3 | 28 | 90 |
| Britannica, 100 pages | 100 | 0 | 0 | **92** | 100 | 95 | **24** | 7 | 40 |
| *Science of Everyday Things* | 365 | 11 | **216** | **96** | 0 | 330 | **64** | 48 | 437 |

**Twelve elements have an answer and eight have none**, and the split is written beside itself rather than merged:
`bold`, `italics`, `superscript`, `images`, `indentation`, `titles`, `sub_titles`, `headings`, `captions`,
`mathematics`, `symbols` and `capitals` — the last two read off the page's own **text**, for the reason the chapter's
text is written *from* the page's, so a symbol the page prints and the chapter does not carry is a loss and not an
absence. The other eight — `underline`, `line_through`, `bullets`, `numbered_points`, `links`, `question_marks`,
`line_breaks`, `split_blocks` — have no mark in the contract and no label in the model's set, which is the same finding
this file reached for `underline` and `line_through` by reading **572** pages and finding **0** annotation marks
(`00382`), arrived at here from the contract.

**The pictures are one fact read two ways, and the larger reading is taken.** `page.images` is the page's own image
objects and the model's picture regions are a second reading of it, and the two disagree in both directions: the
encyclopedia carries **200** objects over **100** pages against **46** picture regions, and the physics book carries
**0** objects against **130** regions. Adding them would count one picture twice.

**`check::split` turns an absence into one of two kinds**, and `check.tsv` carries a fifth column, **`kind`**:

- **An element the page answers and the chapter's pages do not carry is a defect** — the page says the element is
  there, so the chapter's silence is a loss.
- **An element the page answers and the chapter's pages do not carry it either is not a defect and writes no row** —
  settled, and not held open.
- **An element the contract carries no mark for is held open**, `no_page_evidence`, because a chapter with no picture
  because the book has none and a chapter with none because a leg dropped one are different facts and a silence cannot
  tell them apart.
- **A row with a count above zero, and every presentation class, is always a defect** — they are not absences.

**Measured on all six live entries, current binary, one run each — rows counted off `check.tsv` on disk rather than
taken from the run's own line:**

| Book | Chapters | Named defects | Held open | Rows |
| --- | --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | 19 | **48** | 104 | 152 |
| *Who Really Rules the World* | 24 | **46** | 116 | 162 |
| *Science of Everyday Things* | 31 | **71** | 149 | 220 |
| Britannica, 100 pages | 6 | **10** | 26 | 36 |
| Britannica, no text layer | 9 | **16** | 63 | 79 |
| Britannica, pages 46-65 | 1 | **2** | 3 | 5 |
| **All six** | 90 | **193** | **461** | **654** |

**Taken against the standard of 2026-12-22 evening (`00392`), which carries **19** of the 20 elements. The run before it
carried **18**, so the two tables are not comparable and the rise is the standard's and not the books':**

| Book | Chapters | Named defects | Held open | Rows |
| --- | --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | 19 | **32** | 104 | 136 |
| *Who Really Rules the World* | 24 | **30** | 116 | 146 |
| *Science of Everyday Things* | 31 | **40** | 149 | 189 |
| Britannica, 100 pages | 6 | **5** | 26 | 31 |
| Britannica, no text layer | 9 | **16** | 63 | 79 |
| Britannica, pages 46-65 | 1 | **1** | 3 | 4 |
| **All six** | 90 | **124** | **461** | **585** |

**The named count went **124 → 193**, and the whole of the rise is one element: **`indentation` 67** rows** — the element
the reader chose to add to the standard on 2026-12-22. `indentation` is on the page side's answered list, so those rows
are real absences and not the model's reach: the book's own pages carry the indent and the chapter does not. **The held
count did not move at all, 461 on both runs**, which is the check that a standard change touches the named rows and not
the ones the page cannot answer.

**`images` moved **2 → 4**, and the two extra rows are on the physics book — chapters `00001_General Concepts` and
`00016_Work and Energy`, both real absences. They reproduce: the entry was re-run and came back with the same two.**

**The cause is not established, and the model cannot be it** — `page_side::carries` reads the page reading alone and the
model enters nowhere, and `split` promotes an `images` absence only when the book's own pages carry one. **The likely
cause is named as a hypothesis and not as a finding:** `check.rs` opens the plate catalogue with `unwrap_or_default()`, so
a catalogue that will not open leaves every absence standing, and the earlier run took the physics book last in a
sequence of six. A run that opens the catalogue reports the pictures and a run that does not reports none.

**The sixth entry is new to the first of these tables, not to the check** — *Encyclopedia Britannica*, no text layer,
**9** chapters, **16** named defects and **63** held, which the five-book figures earlier in this file never carried.

**The **341** rows that left in the page-side run are absences the page settled** — **871** before and **530** written
after — and the named count rose by **8** over that same run because two elements became answerable mid-measurement:
`capitals` turned into a defect where the page sets lines in capitals and the chapter does not carry them. So the
reading is not a discount, it settles an absence where the page had none and confirms one where the page had it.

**The second run, after the caption mark and the picture count (`00390`, `00391`), is a cross-run figure and is not
comparable to the one above** — it compares this table against the run that produced it. On the same five books the
named count fell **132 → 108**, and **every part of the fall is image rows: 26 → 2**, both of them on
*Who Really Rules the World*. The poetry book's **15** image rows went to **0**, which is what the reading predicted:
its pages carry **23** image objects and the pipeline writes **2** marks, so the check stopped demanding a picture on
every scanned page. The remaining **2** are the book whose **119** marks cite **57** names with no `figures/`
directory at all (`00386`).

**`captions` did not move, and the reason is the cut, not the rule.** All **31** rows stand, unchanged, because every
stored chapter was cut before the caption mark existed — the mark is written by the chunker now, and the chapters on
disk are the ones the chunker wrote before it. So the caption rows fall on a re-cut and not on this run (`00390` step 5).

**The ceiling is measured and it is the five with no mark at all: 95 of the poetry book's 104 held-open rows** are
`underline`, `line_through`, `bullets`, `numbered_points` and `links` at **19** chapters each, plus `split_blocks` **8**
and `line_breaks` **1**. So after this the count can fall only on the twelve answered elements.

## The re-cut, and the count it took — 2026-12-22

**All six live entries were re-cut and the check re-taken, rows counted off `check.tsv` on disk rather than from the run's
own line. The caption rows fell on the cut, exactly as the table above predicted.**

| Book | Chapters | Named defects | Held open | Rows | Against the run above |
| --- | --- | --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | 19 | **48** | 104 | 152 | unchanged |
| *Who Really Rules the World* | 24 | **38** | 115 | 153 | **−8** |
| *Science of Everyday Things* | 31 | **50** | 148 | 198 | **−21** |
| Britannica, 100 pages | 6 | **10** | 26 | 36 | unchanged |
| Britannica, no text layer | 9 | **11** | 62 | 73 | **−5** |
| Britannica, pages 46-65 | 1 | **2** | 3 | 5 | unchanged |
| **All six** | 90 | **159** | **458** | **617** | **−34** named, **−3** held |

**Three of the six books moved and three did not, and the three that did not carry no caption row that could move** — the
poetry book has **0** and the 100-page encyclopedia's two sit on chapters the cut left as they were. So the fall is the
caption mark and not a general improvement: a book with nothing to re-mark comes back unchanged.

**`captions` went **31 → 9**, and **`prose_run_unheld` went 24 → 1**. The second is not the cut's doing but the check's
own, and it was opened by the cut: the re-cut wrote captioned pictures and `check.rs`'s `is_prose` satisfied neither the
caption mark nor the picture mark, so a captioned picture read as two lines of prose with nothing holding them apart.
**`is_prose` now excludes `chunk::syntax::is_figure_furniture`**, the chunker's own predicate, reached rather than
restated because `crates/editorial` already depends on `crates/chunk`. **114 tests pass** in `editorial`, up from **113**,
the new one being `a_captioned_picture_is_figure_furniture_and_not_an_unheld_run`.

**`indentation` stands at **67**, unchanged**, which is the reading that matters for the standard: the element the reader
added on 2026-12-22 is still an absence on every book, and the cut took nothing off it. The cost of widening the standard
is unchanged by everything the cut did.

**`images` went **4 → 3**, and the cause named as a hypothesis above is not settled by this run** — the count moved by one
on a book whose catalogue opens cleanly, so the `unwrap_or_default()` reading does not explain it either way.

**The re-cut cost, measured per book:** Rumi **13 s**, Britannica 100 pages **39 s**, no text layer **50 s**, Britannica
46-65 **8 s**, Icke **30 s**, physics **104 s**.

**On the poetry book the **32** are the reader's own defect list arriving as a count, minus the pictures:**
`sub_titles` **9**, `headings` **9**, `italics` **6**, `bold` **3**, `capitals` **3**, `titles` **1**,
`prose_run_unheld` **1**. The **15** image rows it carried are gone (`00391`).

**The reader's cycle now has a count it can drive to zero.** Before this the count could not fall, because the base
model is a showcase and every book reports an absence of everything the model carries; the page side is what makes
**124** a number with work behind it rather than **585** rows of the model's own reach.

**Two elements moved when the page text was read for them, and both directions are the right answer.** `symbols` left
both lists on the poetry book — **19** rows settled as not defects — because that book prints **0** non-ASCII
characters, measured in this file above and confirmed here. `capitals` became **3** defects because the book's pages
set lines in capitals and the chapters do not carry them.

## Notes

**The check is the enforcement, and the enforcement is the guarantee.** A leg that writes without being checked can
regress silently, which is what the reader found when chapters 6 and 9 were called garbage after reports said the work
was fine.

**What the check cannot fix is reported, not hidden.** The residue already measured in `00379` — the page's own stray
underscores, rubric pairing that needs a model pass, front matter ending mid-name — belongs in the rows so the
bottleneck of deterministic rules stays visible.

## The mathematics element, fixed and measured 2026-12-21

The check read `stem:[`, `latexmath:[`, `[stem]`, `[latexmath]` and `++++` — the AsciiDoc marks — and reported the
physics book as carrying **none** of them in all **31** chapters. The book writes its mathematics as
`_m_/_V_ = 10/0.91 = 11 g/cm^3^`: **123** lines with a raised or lowered figure, **78** with figures set against each
other by `=`, and not one `stem:[`. **The base model the reader chose carries no `stem:` either**, so the detector was
the outlier and not the book.

**The rule:** an equation is a figure on **both** sides of an `=`, a multiplication or division sign, or a raised figure.
**A digit has to sit on both sides**, because the book's own cross references carry `source-page=3`, which the looser
reading counted as 78 lines of the physics book.

**Measured, after the fix:**

| Book | Named rows before | After |
| --- | --- | --- |
| *Science of Everyday Things* | 235 | **215** |
| *Britannica Volume 7* | 63 | **57** |
| *Who Really Rules The World* | 296 | **294** |

`mathematics` fell from **31 of 31** chapters to **11 of 31** — twenty chapters now carry recognised equations.

## What is left, and what it is 2026-12-21

Four elements are absent from every chapter of the physics book: `underline`, `line_through`, `numbered_points` and
`captions`. **All four are the base model's own front matter, not body content** — measured:

- `underline` and `line_through`: the base model carries **1** of each, and the pages carry **0** annotation marks over
  **572** pages (`00382`), so the question is whether the pages *draw* them.
- `numbered_points`: the base model carries **2**; the book's chapters and its derived copies carry **0** of either.
- `captions`: the base model's **20** lines starting with `. ` are its own credits — *Jane A. Author*, *Publisher of the
  City*, *Year of Printing* — and not figure captions.

**So the reference is one book's front matter, and an absence against it is not yet a defect.** The next step is the
page side (`00382`'s shape): whether the pages carry the element at all, which a rendered page can answer and a
front-matter file cannot.

## The symbols element, widened to what the pages print — 2026-12-21

**Measured: 58 characters the four books print outside the list the check carried**, led by `—` **1 827** times, `’`
**845**, `”` **773**, `“` **765**, and the Greek letters of the physics book's own notation (`δ` 28, `λ` 12, `π` 8,
`θ` 6, `φ` 5). So every chapter read as carrying no symbol at all.

**What is deliberately not added: the accented letters.** `é`, `ÿ`, `ö`, `ç`, `Ð`, `Þ` are the author's own language and
the spelling rule owns them (`00381`) — a word written in another language is not a symbol the author set among the
prose.

**Measured, after the widening:**

| Book | Before | After |
| --- | --- | --- |
| *Science of Everyday Things* | 215 | **210** |
| *Encyclopedia Britannica* | 57 | **56** |
| *Who Really Rules the World* | 294 | **289** |
| *A Selection of Poetry by Rumi* | 315 | **315** |

The poetry book does not move because it prints **0** non-ASCII characters at all, measured — which is the right answer
and not a failure of the rule.

## The lines the page holds apart, and the check that could not see them — 2026-12-22

**The reader's item is *"new lines"* (`docs/CRUNCHER_REQUIREMENTS.txt` §4a), and the edition writes three marks for it.** The
check read only one of them — AsciiDoc's hard break, ` +` — so it reported the element absent from every chapter of
*Science of Everyday Things* and every chapter of *A Selection of Poetry by Rumi* while the cut had just written
**567** rows of the line block (`00382`).

**The three marks, and the fourth thing that was hiding one of them:**

| Mark | What it is | Written by |
| --- | --- | --- |
| ` +` at end of line | AsciiDoc hard break | the spacing leg (`00380`) |
| `|` on a row | the line block | `chunk::lines::block` (`00382`) |
| two trailing spaces | the derived copy's own hard break | the markdown rendering |
| `[%hardbreaks]`, `____` | the block switch and the thematic break | the cut |

**The trailing spaces had to be read untrimmed.** Trimming the line first erased the derived copy's own mark and the
element read **0** of it — measured on the same run, before the reading was corrected.

**Measured: the held lines the four books carry, before and after.**

| Book | Chapters | Before | After | Chapters carrying it now |
| --- | --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | 19 | **0** | **610** | **18** |
| *Science of Everyday Things* | 31 | **0** | **2** | 1 |
| *Encyclopedia Britannica* | 6 | **1** | **17** | 4 |
| *Who Really Rules the World* | 24 | **0** | **436** | 19 |

**The base model moved with them**: it carries **29** held lines, and the old reading found **4** of them in it. So the
expectation grew and the chapters met it.

**Measured: the check rows the widening took**, over the two books whose chapters did not change:

| Book | Line-break rows | Named rows |
| --- | --- | --- |
| *A Selection of Poetry by Rumi* | **19 → 1** | **315 → 301** |
| *Who Really Rules the World* | **24 → 5** | **289 → 268** |
| *Encyclopedia Britannica* | 3 → 2 | 56 → 54 |

**The physics book moved the other way — 2 → 30 — and that is the re-cut and not the rule.** Its chapters are mid-chain
on 2026-12-22 (`--restore-entry` still running), and the hard breaks those chapters carried are placed by the leg that
has not finished yet. Measured: the four books carry **0** hard breaks right now, and the two books whose chapters were
stable move by exactly the rule and by nothing else. The figure is held until the run lands rather than reported as a
loss.

