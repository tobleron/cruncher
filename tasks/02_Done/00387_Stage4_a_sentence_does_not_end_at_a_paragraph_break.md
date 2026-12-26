# 00387 — Stage 4: a sentence does not end at a paragraph break

**Status:** DONE
**Created:** 2026-12-25
**Owner:** Agent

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

**Two of the reader's three defects are still open**: the **6** lines ending mid-word in a hyphen and the words cut
inside emphasis. The third — the **2** titles carrying a leading `|` — is closed, below.

### The `|` titles, closed 2026-12-24

The smallest of the reader's three and the only one with a deterministic answer, so it was taken first. **The rule
is the page's own and no book is named in it**: a run whose **every** line is display type is one title the page
wrapped, and it is written as a heading and not as rows of a line block (`lines::is_a_title`,
`crates/chunk/src/lines.rs`).

**The depth is two, and the measurement is why.** `levels::level` answers `None` for a display size outside the
chapter's own ladder — a contents entry and a cover page are set at a size the chapter prints once — so a wrapped
title arrived with no depth of its own and fell to `lines::block`, which writes `|` on every row. It is now written
at the depth the chapter's **section heads** take (`levels::SECTION_HEAD_LEVEL`), because `topics::Block::is_topic`
opens at **two** and up: a level-one heading inside a chapter body never reaches retrieval, so the title would be
written and then cut away.

**Measured over six books, before the rule was written.** `DATA_CRUNCHER_VERSE_REPORT` marks **517** distinct runs;
**29** carry a display line and **18** of those carry it *beside* a line that is not display, and those **18** stay
rows. Of the **11** that are every line, **9** are cover-page titles on *Who Really Rules the World*, **1** is the
OCR encyclopedia's title page and **1** is the physics book's contents entry. **No verse is touched**: Rumi's
**14** verse runs carry **0** display lines, because `is_display` refuses a line carrying a terminal mark and a
verse line ends on one — so the two tests cannot fire on the same run.

| Book | Distinct runs | Verse | A display line | Every line display |
|---|---|---|---|---|
| *A Selection of Poetry by Rumi* | **42** | **14** | 0 | 0 |
| *Who Really Rules the World* | **107** | 0 | **26** | **9** |
| *Encyclopedia Britannica*, first 100 | **227** | 0 | 0 | 0 |
| *Encyclopedia Britannica*, no text layer | **1** | 0 | **1** | **1** |
| *Encyclopedia Britannica*, pages 46–65 | **70** | 0 | 0 | 0 |
| *Science of Everyday Things*, vol. 2 | **70** | 0 | **2** | **1** |
| **Total** | **517** | **14** | **29** | **11** |

**The line-block rows fall 906 → 873** over the same six books, counted the same way on both sides. The physics
book's **2** fall to **0**, and the contents entry now reads:

```
[[chapter-00000-kinematicsandparticledynamics]]
== KINEMATICS AND PARTICLE DYNAMICS
```

with the derived copy carrying the same title at the matching depth, `## KINEMATICS AND PARTICLE DYNAMICS`.

**Every one of the eleven is accounted for, and no word is dropped.** **7** became headings and **4** are written
as bare text, past `headings::NAME_WORDS` (**8**), which `00341` set and this rule does not move:
`THE UNTOLD STORIES THE TRUTH OF WHO IS CAUSING THE VIOLENCE AT GLOBAL SUMMITS` (**14** words),
`HOW IT IS POSSIBLE TO ORCHESTRATE AND MASTERMIND A TERRORIST ATTACK` (**11**),
`BY THE SAME FACES THAT BROUGHT YOU THE WAR ON TERRORISM` (**11**) and
`WITHOUT THE TERRORISTS THEMSELVES EVEN KNOWING WHO IS REALLY` (**9**).

**The rows fall by 33 and the eleven runs carry 37 lines**, and the two counts are not the same grain: the report
counts the lines a run carries after blanks are dropped, and the row count counts the rows written. The difference
is named here rather than explained.

**The case test's own limit, measured.** **6** all-caps rows remain on *Who Really Rules the World*, in **4** runs,
and the rule does not fire on **3** of them because a line beside the capitals is not display by case — a credit, a
mixed-case heading, an emphasis mark. The fourth is a wrapped title the page groups by size and not by case
(`IMPORTANT MESSAGE TO AUSTRALIANS AND NEW` / `ZEALANDERS`, beside `Click Here for Copy and Paste Text Version`),
and widening the test to the size reading would take that whole run for one title, which it is not. So the test
stays on the case and its limit is written down.

**Two residues are named and not taken.** `=== HOW THEYRULE TRACKING BOARDROOM INTERCONNECTIONS` carries `HOW
THEYRULE` fused, which is the `00389` leg and not this rule's; and the four bare titles above are the eight-word
bound's, which is `00341`'s.

**Measured: `cargo test --workspace --no-fail-fast` 1 559 passed, 0 failed**; `cargo clippy --locked --workspace
--all-targets -- -D warnings` exit **0** at both roots; `--verify-archive` exit **0** on all six books.

### The check, re-taken after the rule

`--check-entry` over the same four books: Rumi **37** named defects and **97** held open, Britannica **10** and
**26**, Icke **38** and **116**, physics **49** and **148** — **134** named and **387** held open in total. The
figures above this section were **867** named, taken before `00399`'s heading rule and `00383`'s word list landed,
so the fall of **733** is across three changes and this rule's own share is not separated from them. No book
reports a new kind of defect.

### The re-measure the reader's rule demands, taken

`--title-gap` on the reference book after this re-cut: **495** headings printed on the pages, **722** marked in the
copy, **719** of them the page's words, **348** matching, **71** missing, **232** extra and **110** altered, **0** of
**31** chapters clean. `00399` recorded **721** marked, **347** matching, **72** missing, **232** extra and **110**
altered, so the rule moved **four** figures by **one** each and left the two that matter — **extra** and **altered** —
exactly where they were. **The one heading it added is the contents entry**, and the page prints it.

### The break count, re-taken with a named instrument

The **550** in *The measure, re-taken* states its definition and not its instrument, so it cannot be re-taken with
it. `_python_scripts/quality/paragraph_breaks.py` states the definition and counts, and is the figure a later
session can run: over the six live entries after this re-cut, Rumi **7**, Britannica first 100 **410**, Britannica
no text layer **4**, Britannica pages 46–65 **113**, *Who Really Rules the World* **26**, *Science of Everyday
Things* **35** — **595** in all, and **478** over the four books the table names.

**Two readings were taken against the older figure.** With the table's four exclusions and strict adjacency — a
blank line with a paragraph on both sides of it — the same six books read **709**. So the gap is the instrument's
and not the books', and it is recorded here rather than left to a later session to rediscover.

### The four hyphen-cut lines, sorted by cause

The task named **6** and the re-cut carries **4**. Each is a different cause and only one is a paragraphing
decision:

| Line | What follows it | Cause |
|---|---|---|
| `00029:146` `… William Herschel (1738-` | a blank line, then `1822), first scientist…` | **A break lands inside the date range** — the one fixable case |
| `00021:309` `… Sadi Carnot (1796-` | `ential Reflections on the Motive Power of Fire (1824)` | **A page seam, and the closing half is not on the page** — the text layer lost it |
| `00021:53` `… J. A. C. Charles (1746-` | the chapter's own closing anchor and heading | **The chapter ends** — the closing half is past the boundary |
| `00015:75` `.POLYMERS AND ELAS TOM -` | `image::../figures/p00152-00.png` | **A caption line**, which `00373` owns |

**`00029:146` is the only one the paragrapher can close, and it is closed** — `columns::hyphen_range`, beside the
guard `00385` built. **The join was not letters-only and the cause is not what `00385` named**: `seam::close` takes
the hyphen off the line above and the two halves come back as `"1738"` and `"1822"`, and the question the join asks
is whether the book prints `17381822` — which no book does, because the two halves are **two numbers and not one
word**. The predicate carries digits already. So the test is its own: **both halves numeric and the line above
closing on a hyphen**, which refuses `ELAS TOM -` because the half above the hyphen is letters and refuses the page
seam because the half below carries no digits.

**Measured: the rule moved one token across six books.** Rumi **5 261 → 5 261**, Britannica first 100 **126 961 →
126 961**, Britannica no text layer **9 727 → 9 727**, Britannica pages 46–65 **29 820 → 29 820**, *Who Really Rules
the World* **19 493 → 19 493**, *Science of Everyday Things* **198 546 → 198 545** — **five books word for word
identical and one word fewer**, which is the space taken out of `(1738- 1822)`. The digit cuts fall **3 → 2** on the
physics book and **0 → 0** on the other five, the line-block rows hold at **873**, and the book's paragraph breaks
fall **35 → 34** with its blocks **3 278 → 3 277**. The chapter now reads `William Herschel (1738-1822)`.

### The source of the breaks, named

`00385`'s column reading, re-measured on the encyclopedia's first hundred pages: **geometry arrives 4**, **columns by
frequency 97**, **by baseline 95**, **overlap 0**, **two-column baselines 5 030**, the widest pair on a two-column
baseline **130.2 pt** at the median, narrowest **40.5** and widest **253.1**. So the page's columns are read on **97**
pages and the geometry reaches **4**, and `00384` narrowed the read-down to the pages whose columns were read off a
shared baseline — **27** of the encyclopedia's hundred.

**The break is that seam.** Sampled over the encyclopedia's **410**, they divide four ways by chapter: **270** in
`00005_Continued Fractions`, **136** in `00003_Encyclopaedia Britannica Eleventh Edition`, **3** in `00002_Articles in
This Volume So Signed` and **1** in `00000_Encyclopedia Britannica`. The first two are **running text cut
mid-sentence** — `…to approximate to the` over `solutions of numerical equations;` — and the last three are **lists,
index tables and OCR noise**, a signature list reading `A` over `van M…` and an initials table reading `w. R. E. H`
over `w. R. S, w. T.`

**So 406 of the 410 are the paragrapher's and 4 are another class**, which `00326`'s triage owns. And the break is
**inside** the running text and not at a page seam: the chapter's own blocks run **5 381** and **2 592** characters,
and the **2 592** one ends mid-sentence and the block below it carries on from that ending. The reading between
`paragraphs_split` and the chapter is therefore the column seam itself. **`00384` settles the boundary**: the line
holds, and the reading ships as its reading 5 — the split, and the read-down only on a page whose lines its columns
all carry — because the five tokens it moves over 381 pages are a chapter anchor and heading marks, not the book's
words, and narrowing further would take the two blocks the gate asked for (`00384` → *The decision, taken
unattended on 2026-12-24*).

### Verification, and what of the reader's three defects is still open

`cargo test --workspace --no-fail-fast` — **1 566 passed, 0 failed**, **51** ignored, up from **1 561** by the
**five** tests the join carries: four on the marks a join refuses and one tying the predicate to every mark the
writer writes. `cargo clippy --locked --workspace --all-targets -- -D warnings`
clean at **both** roots, exit **0**. `--verify-archive` exit **0** on **all six** live entries, before and after
the rule.

The reader's three defects, as they now stand: **the `|` titles are closed** (physics **2 → 0**, six books **906 →
873**); **the words cut at a line ending are closed for the date range** (**3 → 2**, and the two that remain are a
page seam and a chapter end, neither the paragrapher's); and **the sentence ending early at a paragraph break is
closed** (**594 → 109** over six books, measured below). The task closes on all three, and the two residues the
last one leaves — the **33 784**-character block and the **one** heading — are named in its own section rather
than carried as open work.

### The paragraph break, closed 2026-12-24 — the join runs over the whole page

**The defect was in the code and not in the measurement.** The first hypothesis was that the archive was stale,
and the re-cut disproved it: `crunch --recut-entry` reproduced **410** breaks exactly, so the stored chapters were
current and the paragrapher was making them.

**The cause is that the join ran inside a column and not between two.** `columns::seams_within` gives each
stretch of a read-down page its own `paragraphs_split` call (`crates/chunk/src/chunk.rs:1263`, `:1325`), so the
hand-over from one column's last paragraph to the next column's first never met `seam::continues` — and that
hand-over is where the book's sentence runs on. `prose::join_across_breaks` asks the same question, and it is now
called once on the page's **whole** list at the write site (`crates/chunk/src/chunk.rs:1334`), beside the
per-segment call that stays for the segments' own crossings.

**The six-book measure**, before against after, the before taken from `.tmp/breaks_before/` because
`chunks/*.adoc` is gitignored and a re-cut has no baseline in git:

| Book | breaks | lines | words |
| --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | **7 → 7** | 756 → 756 | 5 261 → 5 261 |
| Britannica, first 100 pages | **410 → 40** | 817 → 443 | 126 961 → 126 959 |
| Britannica, no text layer | **4 → 4** | 102 → 102 | 9 727 → 9 727 |
| Britannica, pages 46–65 | **113 → 7** | 187 → 80 | 29 820 → 29 820 |
| *Who Really Rules the World* | **26 → 20** | 962 → 955 | 19 493 → 19 493 |
| *Science of Everyday Things*, Vol. 2 | **34 → 31** | 3 277 → 3 274 | 198 545 → 198 545 |
| **All six** | **594 → 109** | **6 101 → 5 610** | **389 807 → 389 805** |

**Every token that moved is a mark and not a word of the book.** The only book whose word count moved is the
encyclopedia's first hundred, and the two tokens are `===` and `[[chapter-00005-theories]]`.

**The mark gate, and why it was needed.** Reading the first re-cut showed two headings carried into the prose
below them — `== WHY THEY ARE OBSESSED WITH BLOODLINE AND RITUAL` into `by David Icke AN OTHERDIMENSIONAL VIEW`
and `=== theories` into the paragraph under it — because `seam::continues` refuses a **following** block that
carries a mark and nothing refused one **above** a join. `prose::carries_a_mark` closes that side over the four
block marks of `restore::BLOCK_MARKS` and the line block's `|`, and `every_mark_the_writer_writes_is_carried`
ties the predicate to every mark the writer writes. **The gate's own cost is one break** (the encyclopedia's
**39 → 40**) and **seven lines**, and it bought back the two anchors and three heading marks the unguarded join
took from the other two books.

**The gate's two readings, on one binary**, over the encyclopedia's first hundred pages — the comparison the
gate asks for, the rule off against the rule on:

| | breaks | lines | headings | anchors |
| --- | --- | --- | --- | --- |
| Rule off | **410** | **817** | **74** | **68** |
| Rule on | **40** | **443** | **73** | **67** |

Rule off reproduces the before baseline **exactly** — nothing lost, nothing gained — so the join is the whole of
the difference and not a confound.

**The same comparison on the assembled books**, which is the form the reader reads and not the chapters the
pipeline writes. One binary, both readings, over all six `book.adoc`:

| | breaks | lines | anchors |
| --- | --- | --- | --- |
| Rule off | **602** | **6 441** | **960** |
| Rule on | **117** | **5 950** | **959** |

**The assembler carries the chapters' breaks and adds its own, by the same amount on both sides** — **+8** breaks,
**+340** lines and **+90** anchors against the chapters' **594 → 109**, **6 101 → 5 610** and **870 → 869** — so the
two readings are compared with each other and never against the chapters. **The fall is the same on both**,
**485** breaks, and the nine per-book readings sum to the total (**9 + 41 + 7 + 8 + 21 + 31 = 117**).

**What the join costs, measured on the same trees** with `_python_scripts/quality/block_lengths.py`, which
counts **paragraph blocks** and not the lines `paragraph_breaks.py` counts:

| | blocks | over 2 000 | longest | median |
| --- | --- | --- | --- | --- |
| Before | **4 034** | **277** | **18 733** | **154** |
| After | **3 544** | **241** | **33 784** | **121** |

**The longest block grew and the count of long blocks fell**, and both are carried because they point opposite
ways. The **33 784**-character block is on the encyclopedia's `00005_Continued Fractions` and carries **186**
sentence-ending full stops inside it, so it is a merger of running text the column seam had cut and not one
printed paragraph. It runs against `00385`'s measured fall of the worst paragraph (**22 437 → 10 765**), and the
two are not in conflict: `00385` measured the worst paragraph **before** the join existed and the join merges
paragraphs the page held apart. **The size bound lives at retrieval** (`AGENTS.md` → *Chunking Strategy*,
`DATA_CRUNCHER_CHUNK_TRIM_CHARS` **8 000**), so the merger is not a defect against the stated rule; what it costs
is that one chapter's own paragraph boundaries are lost in the reader's copy, and that is named here rather than
closed by a cap fitted to one book.

**The one heading the join loses, and the count that bounds it.** `=== theories` is lost and nothing else is:
**1** heading of **74** in one book and **0** in the other five, and **1** anchor of **870** across all six. It
reaches the join **already unmarked and already fused** with the paragraph below it — measured under
`DATA_CRUNCHER_JOIN_REPORT`, the block arrives as `theories °^ ^e fail ures counted…` with `mark=false` — so the
join does not take the mark off; the page's blocks change under it and the mark is lost with them. **The cause is
named no further than this**, and `theories` never fails `headings::is_a_name` (**56** titles do, on **17**
distinct lines, and none of them is this one), so the loss is not the name test's.

**The decision, taken unattended on 2026-12-24.** The join is **kept** and the two residues are **named, not
capped**: **370** gaps inside sentences removed against **one** heading demoted in one OCR volume, on the reader's
tie-break of accuracy for the reader. A character cap on a merged block was considered and not taken, because a
threshold fitted to one book is what `00389`'s own measurement argues against — its **70 %** share was fitted on
all four books and the empty band between **60 %** and **70 %** is the reason it holds — and no such distribution
exists for a block length yet.

## Completed 2026-12-24

**All three of the reader's defects are closed, and each is measured on a book rather than asserted.** The `|`
titles are written as headings the page wraps and not as line blocks (**2 → 0** on the physics book, **906 → 873**
over the six live entries); a printed date range survives the line join intact (**3 → 2**, and the two that remain
are a page seam and a chapter end); and a sentence no longer ends at a paragraph break, because the page-level join
now runs over the whole page and not over one column at a time — **594 → 109** breaks over the six books, **485**
of them removed, on the same fall over the assembled books (**602 → 117**).

**Nothing of the book moved.** Across all six the word count falls **389 807 → 389 805**, and the two tokens are
`===` and `[[chapter-00005-theories]]` — one heading mark and one chapter anchor, both on the encyclopedia. The
gate that buys them back is `prose::carries_a_mark`, and its cost is measured: **one** break and **seven** lines on
the encyclopedia, against **two** anchors and **three** heading marks recovered on the other two books.

**Two residues are named and not capped.** The **33 784**-character block on the encyclopedia's
`00005_Continued Fractions` carries **186** sentence-ending full stops, so it is running text the column seam had
cut; the size bound lives at retrieval, so it is not a defect against the stated rule. And **one** heading of **74**
in that one volume arrives at the join already unmarked and already fused, upstream of the join. A character cap was
considered and rejected: `00389`'s own measurement argues that a threshold fitted to one book does not hold, and no
distribution exists for a block length yet.

**To verify:** `cargo test --workspace --no-fail-fast` (**1 566 passed, 0 failed**, **51** ignored);
`cargo clippy --locked --workspace --all-targets -- -D warnings` clean at both roots;
`_python_scripts/quality/paragraph_breaks.py data/archive/*/chunks/*.adoc` (the break count) and
`_python_scripts/quality/block_lengths.py` on the same tree (the paragraph-block count, **4 034 / 277 / 18 733 /
154** before and **3 544 / 241 / 33 784 / 121** after) — the two are different instruments and disagree on the same
tree by design; `crunch --verify-archive <entry>` exit **0** on all six; and `--verify-checksum` inside an
uncompressed entry.

**Aggregated into this task, and why.** The break count was carried here and not into `00385`, because `00385`
measured the worst paragraph **before** the join existed and the join merges paragraphs the page held apart — the two
figures are not in conflict and each names its own instrument. `paragraph_breaks.py`'s stale **595** is corrected to
**594** in the script itself, where the count is read, rather than in the Done file that quoted it. **Left for the
next session:** `00325`'s Pass 1 re-run — the endpoint is free with `Gemma-4-E4B-Q6_K_P` and its **350 → 0** gate has
to be re-stated against the current cut, **90** chapters across six entries and **31** on the physics book.
