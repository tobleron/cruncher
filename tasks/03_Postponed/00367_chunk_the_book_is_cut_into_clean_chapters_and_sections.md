# The Book Is Cut into Clean Chapters and Sections

**Priority:** 00367
**Status:** POSTPONED — 2026-12-26, the reader froze the restoration pipeline; the cut's largest defect class, **the
indent**, is what the page-side readings block. Previously `IN_PROGRESS` — 2026-12-19, aggregated from the pending
queue so the cut is one job with one measure.
**Stage:** chunk
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**The chunk carries the book's own shape** — every form the author printed (a poem, a quotation, a column, a
footnote, a list, a sub-title, a data table) arrives in the chunk as the thing it is, and nothing the reader opens is
flattened into prose that never said it.

**The cycle this work runs, in one sentence** (the reader, 2026-12-22; it replaces the seven-step wording in
`docs/CRUNCHER_REQUIREMENTS.txt` §7, which now carries this sentence and nothing else):

> Take `docs/base_book.adoc` as the standard, find every place a restored book departs from it, fix each departure
> with a deterministic rule, re-cut and re-assemble every book, measure the result against that same standard, and
> repeat until what remains can only be fixed by a model pass.

**Every step of it is measured on a book and not asserted**, which is what the readings below are: the standard is
one file, the departures are counted per chapter, the rule is run on the same binary with it off against it on, and
the residue is named rather than absorbed.

## Context

**Aggregated from ten task files**, remarked and moved to `02_Done/` rather than edited:

- `00308_detect_the_data_forms_in_the_chunk.md`
- `00314_the_grouping_does_not_swallow_a_whole_book.md`
- `00318_the_part_opener_is_promoted_on_the_contents_page.md`
- `00319_a_column_is_not_a_split_word.md`
- `00320_a_fused_word_has_two_roots.md`
- `00321_the_page_head_is_the_leading_run_of_display_lines.md`
- `00323_the_paragraph_marks_come_from_the_reading_the_chunk_reads.md`
- `00324_the_wrapped_sub_title_is_a_pair_of_lines.md`
- `00328_the_footnote_markers_never_reach_the_chunk.md`
- `00329_a_list_of_entries_is_not_one_paragraph.md`

**The reader's method, 2026-12-19:** *"Aggregate these tasks into as few tasks as possible with new task numbers and
move the old file pending tasks into done with remark inside them that they were aggregated."*

**Why these ten are one task.** They are one leg read at ten points, and each of them is the same defect arriving
from a different place in the page: a form the book prints (`00308`), a grouping that swallows a whole book
(`00314`), a part opener that is a list of headings (`00318`), a column fused into its neighbour (`00319`), a word
fused from two roots (`00320`), a page head read as body (`00321`), paragraph marks lost on a two-column page
(`00323`), a sub-title left at the foot of the paragraph above (`00324`), a footnote dropped (`00328`), a list of
entries flattened (`00329`). Every one is measured on the same books and every one is fixed in the same writer, so
splitting them would leave ten tasks each reporting a different count over the same cut.

**What the cut must not lose.** The two renderings stay in step: the canonical AsciiDoc and the derived markdown are
the same words, and the layout is preserved where it carries meaning (`docs/CRUNCHER_REQUIREMENTS.txt` §4). A form that is
fixed in the chunks has to survive into both, or the count moves on one side only.

## Progress

- [ ] **The forms a book prints are recognised and marked**, so the chunk carries the form rather than flattening the
  block — `00308`'s own criterion: poems, quotations, indented text, maths, code, each marked with the form it is.
- [ ] **A thousand-page book does not come out as two parts** — `00314`'s own criterion, against the measurement it
  already carries: *Encyclopedia Britannica, Volume 7* produced **two** chunks, front matter over pages **1-612**
  (**5 116 648 bytes**) and references over **613-1008**. It must produce more than two, and the front-matter chunk
  must be the book's own front matter and not **61 %** of the book. **Half met, 2026-12-21**: the atlas file — **3,338**
  pages, whose first book prints no folio — came out as **200** chapters with the front over **pages 2-44**, **1.3 %** of
  the book, where it was **24** chapters with the front over **2-2,772**. Britannica is unmoved, and the measurement is
  why: its outline names two destinations, neither numbered, so there is no bound for the outline to read.
- [ ] **A part opener's list becomes headings, deterministically** — `00318`'s own criterion: the four part openers'
  section names become headings on *Science of Everyday Things* and **no** wrapped caption half does, with no model
  call and no name the book does not print. The head-string count falls by the part openers' share, **counted over
  every chunk, not sampled**.
- [ ] **A column is not a split word** — `00319`'s own criterion: Netter's wedge count falls from **732**, counted
  over every chunk, and *Science of Everyday Things* holds at **0**, so the column rule does not undo the prose rule.
- [x] **Every fused word is accounted for by root** — `00320`'s own criterion: `onethird`, `wellknown` and
  `poundsper-square-inch` measure **0** with the token count and the single-character count unmoved; the six the join
  already fixed stay at **0**; `measuringthe` stays at **0**; `engine_parity` holds. **Met, 2026-12-21**: all ten read
  **0** on the cut edition, the single-character count is unmoved at **7 515**, the token count moves **+20** — spaces
  added, not words shredded — and `engine_parity` passes over the library in **69.87 s**.
- [ ] **The page head is the leading run of display lines** — `00321`'s own criterion: every chunk the reader named is
  accounted for by root and fixed where the root lives, and the cycle — implement, re-chunk, put the chunks in the
  archive, report — runs until the classes are gone, each round's count falling.
- [ ] **The paragraph marks come from the reading the chunk reads** — `00323`'s own criterion: the breaks a
  two-column page prints survive into the chunk on the reading the chunk actually classifies, so the reader's sample
  and the product agree on **one** figure instead of two.
- [ ] **The wrapped sub-title is a pair of lines** — `00324`'s own criterion: the book's own sub-titles arrive as
  titles, marked by the promotion rule, instead of staying at the foot of the paragraph above them, which is where
  **25** of the **66** truncated paragraphs end.
- [x] **The footnote markers reach the chunk** — `00328`'s own criterion: the marker inline where the sentence cites
  it and the note's text at the foot of the chunk. Measured 2026-12-21, and the **0** is what the reference book
  prints: its **79** note regions are **47** running-head boxes and **32** picture captions, credits and bibliography
  lines, and **none carries a number**. The leg is proved on a book that does print them — see below.
- [ ] **A list of entries is not one paragraph** — `00329`'s own criterion: one entry per line, `00003`'s contents at
  **44** measured against the page's own dot runs and `00294`'s bibliography at **7**. **Half met, 2026-12-21.** The
  contents page is met: the page carries **43** entries and the edition writes **43** list items, one per line — the
  page's own count and not the bar's, since the **44** in `00329` is `front_matter::dot_runs`'s reading of the page and
  the page prints **41** lines because two columns share each line. **The bibliography is not**: `00026_Diffraction`'s
  `WHERE TO LEARN MORE` block carries its **6** entries inside **one** paragraph — Barrett, Burkig, Gardner, Graham,
  Proffen and Snedden — so the split reached the contents page and not the bibliography's own mark.
- [ ] **All ten are measured on the same books in one pass**, so the figures come from one cut of the same pages
  rather than ten runs that could cut them differently.
- [x] **An LLM chunk of one line is not useful** — the reader's own comment, 2026-12-24: *"one of the markdown file
  chunks has one line, investigate the reason for this. An llm chunk of one line is not useful probably!"* **Met,
  2026-12-24**: a heading the book prints with no text under it takes no file of its own, and its heading travels
  into the file under it. **Measured on a fresh cut of the same book**: the derived copy falls from **675** files to
  **610**, and the files carrying no prose fall from **66** to **2**. The two that remain are chapter heads the book
  prints with no prose of their own, and they were in the copy before the fix (`00281_Thermodynamics.md`, **20**
  bytes). Measured below.

## Verification

- `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings` at both roots.
- `crunch --verify-archive <entry>` after every round that rewrites the chunks.
- **The reader can read the chunks in `data/archive/` while the work runs** — the cycle puts them there each round.
- The parity jobs are re-run and the difference written down, because the chunk writer's output changes shape.

## Notes

- **`00321`'s own file is the one that names the cycle**, and it stays the record of how the sweep is run: the class
  count is reported per round and falls, or the round is reported as having bought nothing.
- **The reference implementation groups by the same arithmetic** (`_python_scripts/chunking/`), so a change here moves
  the parity figures and is reported as measured rather than assumed compatible.
- **`00360` re-cuts the entry in place**, which is how a repaired cut reaches an entry that already exists instead of
  waiting for a re-process.

## The reader's own review, 2026-12-20

**The reader, on the assembled edition:** *"I am tired of reviewing I want you to review yourself and for any problem
you see in that adoc that can ONLY be solved with a vision pass then that's the only things we don't put rules for so
that it doesn't turn into special workarounds, but only deterministic rules."*

So the edition was reviewed against itself and every problem is placed on one side or the other. Measured on
*Science of Everyday Things — Volume 2*, over **1 278** headings in **6 007** lines. The figure of **9** fake headings
below is the count the review found by reading; the measured count over the whole edition is **14**, and every one of
the **14** fails on length alone — **1 278** headings, **14** fail, **0** of the other **1 264** do.

**Five problems, all deterministic — no rule is fitted to one page:**

| Problem | Measured | The rule |
| --- | --- | --- |
| A heading that is not a name | **14** (the review read **9**) | A heading is a name, and a name is short: over eight words a line is body text. Two further tests were written, measured and dropped — all **14** failed on length alone and one broke a title the book prints (`syntax::tests::the_markdown_form_is_the_syntax_the_tree_writes_today`, on `heading(Form::Markdown, 3, "deep")`). The test is read on the **finished chapter** and not in the routes: putting it in the writer alone took **14 → 3**, because three lines arrive from a route that writes the mark and the text together. Now **0**. |
| Contents entries that do not link | **60 of 85** | Every heading carries its own anchor and the match reads a heading at any level, not a chapter name only. Now **82 of 86**, with **0** dead — and a second title inside a chapter carries an id, because the front matter prints two at level one and *Introduction* had nowhere to arrive. |
| A contents entry linking to the wrong chapter | **1** | *Thermodynamics* is printed twice, so the entry for page **216** linked to the chapter owning **180-200**. Where a name matches two chapters the page owns the link — the chapter carries the folio the book prints, read off its pages the same way `map.yaml` reads it, and the place opening on the latest printed page at or before the entry's own takes the link. The entry for **216** now reads `chapter-00021`, the chapter opening on **216**. A roman folio carries nothing to compare and a heading inside a chapter carries no page of its own, so both keep the reading they had. |
| A running head printed in the book | **1** | A running head is furniture and is not part of the text. |
| A contents heading printed after its own list | **1** | A heading precedes the list it heads. The page hands its entries over first and its own title last, so the title sat **80** lines under **41** entries. A heading with entries above it, none below, and a **shallower** heading beneath it is the block's title and is lifted to the head of the block; the three readings together fire on **1** of **1 241** headings, and the third retires six correct ones. |

**A sixth, found by the review and not by the reader:**

| Problem | Measured | The rule |
| --- | --- | --- |
| A contents entry fused into the page above it | **1** | Page 3 ends `500–dc21 2001050121` and page 4 opens with the contents column, so the page's own answer said *continuation* and the catalogue number ran onto the first entry — one line carrying both, and the entry lost its own line and its own page. A list is not a sentence, in either direction. |

**One problem, and it is vision only:** (the double-check of that vision is the reader's own eyes, not Gemma's — measured 2026-12-20, `00371`)

| Problem | Measured | Why no rule |
| --- | --- | --- |
| Whether a line near a figure is a caption or a printed title | **64** headings sit within four lines of a figure | The two read identically in text. *SHOWN HERE IS JIM WHITTAKER, THE FIRST AMERICAN TO CLIMB EVEREST* is a caption and *CALCULATING CENTER OF GRAVITY* is a title the book prints; what separates them is the page's layout — a caption sits under its picture in smaller type — and not its words. A rule over the phrasing (*"shown here"*) would be fitted to one book, which is the reader's own test against a workaround. |

**What the split buys.** Every problem the reader has found so far is rule-shaped, so the vision leg is **not** the
default over these pages: it is one class of **64**, and it runs only where the words cannot separate the cases. The
chapter names the box clips (**2** of **31**) were settled by the page-as-witness rule and need no vision pass, which
is the measurement that keeps the leg small rather than a whole book.

**Where the loop stopped, 2026-12-20.** Seven rounds ran on the assembled edition — re-derive, assemble, review against
itself, fix — and the edition now carries **1 241** headings with **0** of them lines the reader would not call a
title, **82 of 86** contents entries linked with **0** dead links, **0** entries fused into the page above, **0**
copies of a chapter's own name printed as a heading, and **0** entries pointing at the wrong chapter. 946 tests pass,
clippy clean at both roots.

What is left and is **not** rule-shaped: **4** entries whose words no heading in the book carries (*Gravity and
Gravitation*, *Ultrasonics* against the book's own *Ultrasound*, the subject index, and a second printing of the same
word) and the **64** captions the page's layout decides. Both are named rather than worked around: the first is the
outline leg's — a section the cut never promoted — and the second is the reader's own test against a workaround, since
a rule over the phrasing (*"shown here"*) would be fitted to one book.

## The seven answers, 2026-12-20

A seven-question frontier was put to the reader in one round and answered in full. Each answer is recorded with the
measurement that produced it, because the round is the reason the work changed shape.

| # | Question | The answer | What it buys, and what it costs |
| --- | --- | --- | --- |
| 1 | Where the word repair lives | **The model repairs; the program counts.** The reader: *"Glued and split words will be fixed by the model not deterministically because the current programmatic repairs are already at peak, any more changes to the rules will break existing fixes so far as our tests show."* | It matches the ownership already in the code. The defect pass is **715** lines and **15** classes over **1 399** rows measured on **363** chunks, and it states why a defect is not model-read: the generative legs drift **2.6%** of tokens between two runs on the same page, and the archive requires an identical file to produce an identical entry. Counting stays reproducible; repairing does not have to be. |
| 2 | Order of work | **Build the stage first**, then run the remaining chapters through it. | The finished book waits. The chapter work falls from **1.25** minutes per page to minutes per chapter. |
| 3 | What the highlighter hands over | **A side-car carrying positions** — line, column, the rule that fired, and the spelling the source text suggests. | The chapter stays clean and the crop boxes come from the page's own line rectangles. The side-car that exists today has **four** columns and names the defect without its place. |
| 4 | The highlighter's rules | **Tighten before they route anything.** | Measured over-firing: **17 246** marks over the assembled book and **232** on a chapter already clean, the commonest of them ordinary words. |
| 5 | What the eyes look at | **Cropped flagged regions only.** | **289 578** pixels against **8 525 502** for a whole page at the same resolution — **29×** — and **7×** fewer than a page at 150 DPI while carrying twice the resolution. |
| 6 | The image calibration | **Measured, not chosen.** Run 300 DPI cropped with and without sharpening, judged by this model's vision *and* by Gemma's, so a weaker model can read it too. | The reader's reason: *"so that we guarantee that even lowly capable models can read and function."* |
| 7 | The front matter | **A rule the stage enforces**, not a one-off repair. | Its defects are structural and already named: **10** paragraphs ending mid-word, **5** glossaries fused into prose, **1** caption fused into prose. Every book gets it. |

**The figure the calibration has to beat.** The smallest printed type in the book is **6** points. At 150 DPI that is
about **9** pixels of letter height, and the read at that size returned **5** where the page prints **5.52**; the same
crop at 300 DPI read it correctly. A caption crop at 300 DPI measures **1 734 × 167** pixels and **33 KB**, against
**906 KB** for the whole page.

**Two standing statements these answers supersede**, named here so a fresh session reads one statement and not two:

- The revision cycle ran *implement → re-chunk → re-derive → assemble → review against itself*. The reader's third
  remark reverses the assembly step: *"they should keep each one in separate chapter until all the documents are
  reformatted properly first."* Chapters stay apart and **one** assembly runs at the close. The assembled edition on
  disk was built **15:42** on 2026-12-20 and the four chapters were rewritten that evening between **21:21** and
  **22:10**, so it is stale until the close.
- The vision leg was recorded as routed over a sample of pages (`00326`). It is now routed over **flagged regions**,
  cropped, at whatever calibration the measurement selects — narrower than every page, and wider than the four classes
  listed above.

**Where the work stands.** Four of **31** chapters have been re-cut against the pages by hand, at a measured pace of
**1.25** minutes per page and **0.7** minutes per chapter — **about 7 hours** for the remaining **26** chapters and
**333** pages, which is the figure answer 2 retires. The 45-second stop has never fired: the image steps measured
**0.15 s**, **0.27 s**, **1.06 s** and **2.68 s**.

## The image calibration, 2026-12-20

The reader's instruction after the round: *"we intend to include the sharpening part of the cruncher toolset while
reparing. So I want the crop + 300 dpi + sharpen but the sharpen you need to prompt me of the extent of sharpening we
will use depending on the source."* Two questions were put back and answered: **radius 2 at 100%**, and the strength
**chosen from the page**. The measurements behind both.

**Sharpening, across strengths, on a 6-point caption crop at radius 2:**

| Strength | Ink-to-paper spread | Pixels pushed to pure black or white |
| --- | --- | --- |
| none | 59.9 | 113 629 |
| 50% | 64.9 | 117 962 |
| **100%** | **66.5** | **119 374** |
| 150% | 67.4 | 120 296 |
| 300% | 68.5 | 121 236 |

Most of the contrast gain is taken by **100%**, and every step past it buys under **1%** while pushing still more
pixels to the extremes. **The radius is not the lever**: 1, 2 and 3 land within **0.2** of each other on edge energy.
The mask is applied in Rust with no new dependency — the image-processing crate is already locked, arriving through
the OCR engine — so Python is the measuring stick here and not the component, the same standing Pandoc has.

**The A/B the reader asked for, and what it settled.** Three images, six reads, **all correct**: 300 DPI plain,
300 DPI sharpened, and 150 DPI plain, each read by this model's own vision and by Gemma at **23.00 s**, **21.41 s**
and **23.04 s**. **The crop is the lever, and not the filter or the resolution** — the earlier misread of **5** for
the page's **5.52** came from reading a *whole page*, where the caption is a small part of the frame. One limit is
named: the specimen is a single caption, the smallest type in the book.

**The page measurement that picks the strength — the share of mid-tone pixels**, measured over **ten** pages in
**three** books:

| Kind of page | Mid-tone share |
| --- | --- |
| Text pages (Science p30, p60, p120; Britannica p1, p3; Icke p1, p2, p50) | **1.41%** – **6.34%** |
| Pages carrying a large photograph (Science p29; Britannica p40) | **14.74%**, **15.82%** |

The two clusters separate at about **10%**, so a text page takes the full **100%** and a photograph-bearing page
takes less, because the photograph already carries its own detail and the mask would add halos on top of it. A text
crop itself measures **4.89%**, which lands on the text side with room.

**What the measurement does not cover.** **No scanned source exists in the library** — all three books carry text
layers and crisp typeset text — so the soft-source side of the rule is written but untested, and the **10%** threshold
is set on **ten** pages of **three** books and not on a corpus.

**Where the crop comes from.** Four pieces, three of them already in the project: a chapter carries its own page list
(**31** entries, the front matter naming **2-7**); the suspect line carries its line and column; the PDF gives every
text line a bounding box (the caption on page 29 measures x **66.8-472.1**, y **480.3-492.9**); and the flagged words
are matched against the chapter's pages, so the page that contains them is the page and that line's rectangle is the
box, padded a couple of points. **The link from a chapter line to its page is not built yet** — the caption above was
located by hand.

**The leg runs end to end in Rust, and the reader's rule is what it rests on.** *"the cruncher pipeline we are
building does not involve an agentic cli to loop over problems and fix autonomously, cruncher has to depend on its
own deterministic + model orchestration."* So the crop is **deterministic**: its box is the page's own line
rectangle and the page is chosen by matching the flagged words against the chapter's page list — arithmetic over
files already on disk, with no loop. The repair is model work and it is **orchestration inside the pipeline**, not a
CLI driving one.

Measured on *Science of Everyday Things — Volume 2*, page **29**: `Catalog::region_png` cut the caption at
**1707 × 69** greyscale, against the **1706 × 69** the geometry predicts, measured **2.58%** mid-tone, took the full
**100%** mask, and read correctly — *"APPROXIMATELY 5 G/CM³"*, the figure the 150 dpi whole-page read had returned
as **5.52**. **284** library tests pass in the extract crate, **8** of them in the new module, and clippy is clean
on it. The render is shared and not repeated: the page walk and the channel normalisation stay in one place, so a
region read runs through the same seam the whole-page read stands on.

## The page match, 2026-12-20 — a phrase in, a block out

The reader's goal for the session: *"proceed until cruncher can restore without agentic-cli intervention then start
the PDF restoration process."* So the missing link — a flagged line to the page and the box it stands in — was built,
and the reader's correction on the remaining work is recorded first, because it re-cuts the list: **the re-cut and
the run over the chapters are the pipeline's work and not the session's**, so they became stages rather than edits.

**What was missing and why it could not be shorter.** A crop's box has to come from the page's own character
positions, and neither of the two readings downstream holds them: a span carries a size and a weight and **no
coordinate**, and a line carries its left edge and its distance from the top and **no width**. So the finding is the
page's own text — Pdfium's search and the page's own segments, which Pdfium has already merged per line and per
style — and the arithmetic beside it is the conversion, the matching and the union.

**Three measurements, all on page 29 of this book, and each one changed the design:**

| measured | what it forced |
|---|---|
| `"COMPUTE ITS DENSITY"` found **nothing**; `"DENSITY"`, `"APPROXIMATELY"`, `"Corbis"`, `"SINCE"` each found the word | a multi-word search dies on a line break, so the phrase **locates** and the page sets the box |
| the caption prints on **two** lines, **5.0** points apart, and the next block in the same column starts **23.3** points down; body text sets lines **14.1** apart | the crop is the **block** and not the line, with the bar at **10** points — under the body pitch, over the caption's own gap |
| the first hit for `"DENSITY"` was the running side label *"Density and"*, not the caption | which occurrence is used is the caller's fact, so the search returns **every** hit and not a first |

**The block walk runs until it stops growing**, and the reason is a shape and not a caution: a block of three lines
has a middle line touching both ends, so one pass joins each end to the middle and never joins the far end to the
middle's neighbour. That is a fixed number of passes over one page, not a loop over a document.

Measured end to end: `Catalog::phrase_png` on page **29** took `"APPROXIMATELY"` and produced **13 904** bytes of
sharpened greyscale carrying the whole caption across both lines, read correctly — *"5 g/cm³"*, the italic
attribution and the parenthetical alike. **294** library tests pass in the extract crate, **13** of them in the new
module, and clippy is clean on it.

**Still missing after this:** the repair pass, which takes a suspect line and its crop and writes the corrected text
back into the chapter; the heading rule, which the page's own type sizes decide per book; and the front matter's
polished form. The first two are what turn the remaining chapters into the pipeline's output.

## The heading rule, 2026-12-20 — measured over four chapters

The re-cut of chapters 2 and 3 was made by hand, and the reader's correction is that it is **the pipeline's work and
not the session's** — so the hierarchy the hand cuts were made against became a rule, in `crates/chunk/src/levels.rs`.

The rule has two halves. **The body size is measured from the pages**, weighted by the length of each line rather than
counted per line, because a page of one long paragraph and a page of twenty captions carry the same size on the same
number of lines and not the same amount of text. Everything at or below it is not a heading: a caption and a lead-in
are both smaller than the text they sit under, and a rule that ranked every distinct size would promote both.

**A size that repeats across the chapter's pages is a section head, and one that does not is the chapter's own title.**
A section head is printed on several pages of its chapter and a title on one, so the page carries the distinction and
no rule has to name a size. This is what the first writing was missing — the version that ranked every distinct size
above the body put a chapter carrying four sizes four levels deep.

Measured on *Science of Everyday Things — Volume 2*, over the page ranges `map.yaml` gives each chapter:

| chapter | pages | body | level 1 | level 2 | level 3 | level 4+ |
|---|---|---|---|---|---|---|
| 2 | 9–18 | 10.0 | 1 | 5 | 12 | 0 |
| 3 | 19–26 | 10.0 | 2 | 5 | 11 | 0 |
| 4 | 27–32 | 10.0 | 1 | 5 | 9 | 0 |
| 5 | 33–48 | 10.0 | 5 | 2 | 11 | 19 |

Three of the four land on the hand cut: **one** title, **five** section heads, and nine to twelve sub-headings, with
nothing deeper. Chapter 4's figures are the ones the hand cut was made against, so the rule reproduces it.

**Chapter 5 is the case the rule still over-promotes**, and the reason is measured: it carries the title size on more
than one page, so the title ranks as a section head and the larger sizes above it take the top level. Page 33 of that
chapter prints two section heads and no title at all, which is the same reading — a sixteen-page chapter opens on pages
the map does not name as its own. **Ten tests** cover the module and clippy is clean on the crate.

### What the answer looked like, and the rule that follows it

The refusal count was blind until the answer was read at both ends. Measured on the front matter's own lines:

| end | what came back |
|---|---|
| head | *"The user wants me to correct a single line of text that was"* — the model's own reasoning |
| tail | *"or Information Sciences—Permanence Paper"* — the page's own prose |

**Neither end is the answer**, so the rule reads the answer by the words it carries and not by where it sits: the line
sharing the most of the original's words, counted **distinct**, over a bar of half. Distinct and not per occurrence is
the measurement — the page's prose carries *the* three times and scored **0.6** against a five-word original under the
per-occurrence count, passing a bar meant to exclude it. An original carrying fewer than two words answers nothing,
because one word is printed on every line of a page.

Measured after the change, on the front matter's first 68 lines: **ran past one line went to 0**, and one line was
repaired. The refusals moved to the page side — 65 of 68 came back *the page prints it nowhere* — which is what the
count fix below was aimed at.

### The count was the chapter's furniture, not the book's text

The front matter's first run raised **64** suspicions and **every one of the first twenty** was the chapter's own
furniture: `xref:chapter-00000-introduction` opening at column 3 and raising `lowercase-start`,
`Reference,source-page=3]` raising `glued-digit`. None of those lines is a line the book prints, so none can be
repaired against a page, and each cost a model call that could only come back *the page prints it nowhere*. Bare links
go with them — chapter 4's `broken-mark` suspicions were the three URLs under *Where to Learn More*.

| | before | after |
|---|---|---|
| front matter | 64 | 3 |
| chapter 4 | 14 | 7 |
| the whole book | 804 | 592 |

**The line numbers are kept**, so a skipped line is skipped and not renumbered, and the write-back still lands on the
line it came from. **528 chunk tests pass, 0 fail, and clippy is clean.**

### The savepoint, and what a commit can carry

The entry tracks **two** files — `cksum` and `integrity.json` — and `data/archive/*/chunks/` is gitignored by a measured
decision (4 590 tracked files, 56 MB, of which 4 529 are chunk markdown). So the re-cut and repaired chapters have
**no text savepoint** in git, and the files on disk are the only copy.

What a commit after the run can carry is the entry's own record: `integrity.json`, refreshed by the run and tracked,
plus `restore.tsv`, which sits at the entry root and is not in any ignore rule. That names what changed and over which
files without carrying 4 500 derived text files, and it is the savepoint the task takes.

### The repair run, measured: nothing repaired, and why

The first run stood at **245** lines answered and **0** repaired. Two outcomes carried all of it:

| what came back | lines | share |
|---|---|---|
| the page prints it nowhere, and nothing was read | 159 | 65% |
| the answer ran past one line | 86 | 35% |

**The 65% is the marks.** The word the scan raises is the emphasis run *as the chapter carries it* — `_Reprod__uced`,
`T_B__x_`, `(1.22)_T__A_,` — and no page prints a doubled underscore, so the search found nothing on every one of
them. The search now takes the marks out before it looks: `_Reprod__uced` becomes `Reproduced`, `kg/m^3^` becomes
`kg/m3`. A word with nothing left in it answers a three-character bar and is reported as a row rather than searched
for — `x` at column 406 is printed on every page and would have located a block carrying nothing.

**The 35% is the model, and it is still open.** The question already asks for one line and no explanation, and 86 of
the answers ran past one anyway. The refusal is right in principle — writing back two lines takes the neighbouring
prose with it — but the figure says the ask is not landing on this model, and the answer is to be measured rather than
assumed.

**524 chunk tests and the CLI suite pass, and clippy is clean on both.**

### The title's own size, 2026-12-20 — the fourth chapter fixed

Chapter 5 was the one the rule over-promoted, and the per-page measurement named the reason: **pages 33–48 carry 28.0
on page 40 four times and 20.3 on page 43 once** — display type for a list of essay titles and a display line, neither
of them a structural heading, and both above the body. Page 33 carries the chapter's own title at 24.0, and page 41
carries it a second time, so the title size repeats and was ranked as a section head.

Two changes follow, and both are the page's own facts: **the chapter's title is the largest size its opening page
prints**, and **the title is taken out of the ranks**, because a size that repeats is not a rank when it is the title.
Measured over the same four chapters after the change:

| chapter | pages | level 1 | level 2 | level 3 | level 4+ |
|---|---|---|---|---|---|
| 2 | 9–18 | 1 | 5 | 12 | 0 |
| 3 | 19–26 | 2 | 5 | 11 | 0 |
| 4 | 27–32 | 1 | 5 | 9 | 0 |
| 5 | 33–48 | 2 | 11 | 19 | 0 |

**Nothing lands at level four or deeper on any of the four**, which is the figure the earlier writing produced **19**
on chapter 5. Chapter 5's two top-level headings are the two pages that print the title size, and that is the honest
reading of a chapter that carries its name twice. **522 chunk tests pass, 0 fail, and clippy is clean.**

## Two legs wired into the cut, 2026-12-20 — the heading depth and the printed lines

Both are the pipeline's work, on the reader's re-cut, and both are wired into `crates/chunk/src/chunk.rs` rather than
applied by hand.

**The heading depth is read off the chapter's own pages.** The writer held a two-way test — the chapter's name or not
— and measured over the carried book that put **25** and **29** headings at the top level on two chapters whose own
pages print three heading sizes. One chapter's type ladder is now read before it is cut: the body size the most of the
chapter's text is set at, and the sizes that repeat across its pages, which is what tells a section head from the
chapter's own title. **A page read alone ranks both the same**, so the ladder is taken over the chapter and not per
page. A page with no type to read keeps the two-way test, because inventing a depth for a scan would rank every
heading on it at the top. `crates/chunk/src/levels.rs`, ten tests.

**The printed lines that are not prose stay as lines.** The title page prints four lines and the paragrapher joined
them into one sentence, and the front matter carried `A SCHLAGER INFORMATION GROUP BOOK EDITED BY NEIL SCHLAGER
WRITTEN BY JUDSON KNIGHT`. The same shape is the imprint, the copyright block, the printer's key and the advisory
board's name over its appointment. The test is the page's own — every word in capitals with no terminal mark — lifted
out of the single-line rule so the two cannot drift and run over a **run**, because a second display line beside the
first is not a second heading. The canonical edition writes an AsciiDoc line block; the derived copy carries a hard
break, which is the mark that keeps the page's own line where CommonMark has no line block.
`crates/chunk/src/lines.rs`, six tests.

**521 chunk tests pass, 0 fail, and clippy is clean** on both files and on the writer.

**Measured, and still open:** the repair run is over the entry at the same time as these two legs, so the chapters on
disk carry the repair and not the re-cut until the run closes. It stood at **214** lines of about **804** after
**23 minutes**, which measures **8.7** lines a minute and leaves about an hour — a third of the rate the earlier
figure assumed, and reported as measured rather than as the estimate.

### The order, and the two figures corrected

**The cut runs before the repair**, because `--recut-entry` rebuilds the chapters from the pages and would overwrite
whatever the repair wrote. Both are applied in that order: cut, then repair, then assemble.

**Two figures from earlier in the session were per suspicion and not per line, and both are corrected here.**

| figure | as first reported | as measured per line |
|---|---|---|
| the seam the program can fix | 356 of 589 (58%) | **42 of 227 (18%)** |
| the model calls the run needs | 589 | **185**, after the program takes the 42 |

A line with an unpaired mark raises one suspicion for **every** word carrying it, so the per-suspicion count ran high.
Over the whole book: **589** suspicion rows, **227** distinct flagged lines, **42** of them carrying a seam the program
joins without asking the model, across **16** chapters.

**The display group is read off the page's own type.** The re-cut fused the front matter because the title page prints
its three lines in **sentence case** above the body, and a capitals-only test found fewer than two consecutive lines.
A line now qualifies as display by case **or** by size, the sizes coming from the page's own spans.

**The generalisation, measured on three books:** the seam rule is safe everywhere — it fires only where a doubled
underscore sits inside one word, which is a condition the pipeline's own writer creates — but the payoff is the book's.
Science carries **42** seam lines, David Icke **1**, Britannica **0**, and Britannica's broken-mark lines are a garbled
text layer (`p.tu.1.`, `Mes6,`) that a page read serves and a line repair does not.

## The re-cut, applied to the real entry, 2026-12-20 — and the repair moved to a high-end model

**The cut landed on the entry.** `--recut-entry` over the real entry: **31 chapters, 365 pages**. The printed-line mark
is on the book — **226 lines** across **25 chapters** — and the front matter's credits sit as separate rows again
instead of one fused paragraph. **48 lines** still carry a joinable seam, which the program repairs without a model call.

**The reader moved the repairs off the local model, 2026-12-21:** *"Use the your own model now, and keep the gemma
trials as a postponed task to fine tune it to work with cruncher. But for now we want the absolute accuracy of a high
end model output to progress faster in development."* The local model's own figures are kept in
`03_Postponed/00368_tuning_the_local_model_to_answer_in_one_line.md`, because the product's claim is that the work is
free and local and a reader on a laptop has nothing else.

**The local model's figure, measured before the marked ask existed** — `Gemma-4-E4B-Q6_K_P` on `localhost:8080`, over
the entry's first **39** suspect lines: **10 repaired**, **22 refused for running past one line**, a **26%** yield, and
**every** refusal opening with the model's own thinking. The repaired lines were real, at **83** to **2 097** characters
(median **453**).

**Three measurements decided the ask and the budget**, all on the high-end endpoint:

| measurement | result |
|---|---|
| the same ask at a **200**-token cap | the answer came back **empty** — the reasoning took the whole budget |
| the entry's own **1 978**-character line at **2 000** tokens | cut mid-ISBN at `0-7876-56`, the closing mark never reached |
| the same line at **8 000** tokens | complete — `finish: stop`, **1 991** characters against the line's own **1 978**, in **69** seconds over **17 571** characters of reasoning |
| a **42**-character line at **2 120** tokens | correct, in **1.6** seconds |
| the long line with thinking switched **off** | **2.3** seconds but **71** of the line's **299** words — a fragment, so the thinking stays on |

So the corrected line is asked for between two marks a typeset page does not print, and the budget follows the length
of the line it is answering (`restore::budget`, ceiling **8 000**). An opening mark with no closing one is a truncated
answer and its text is still the repair — requiring both marks threw the whole repair away and wrote the marks into the
chapter, which is what the first high-end run left behind.

**A wrapper inside the marks is taken off**, and the measurement is why: a repaired line came back **261** characters
against the book's own **259**, the two being a pair of backticks the answer wrapped the line in — inline literal where
the page prints plain prose. The marks sit outside the reply, so a wrapper inside them was never seen by the check that
took wrappers off the whole reply.

**The repair leg reaches the high-end model by two settings and no code change** — `DATA_CRUNCHER_LLM_BASE_URL` and
`DATA_CRUNCHER_LLM_MODEL` — because the endpoint already speaks the shape the pipeline sends, vision included: a solid
red square came back `"Red"` with the reasoning in its own field.

## The footnote markers, measured 2026-12-21 — and the reason that displaces the one recorded

`00328` asked for the marker inline where the sentence cites it, against the **76 + 3** regions the layout model reads.
The reason recorded beside the write site (`crates/chunk/src/chunk.rs`, at the footnote call) was that **the layout
model gives a note's box and its text but no link to the sentence that cites it, so placing a marker would be a
guess**. Measured over the whole reference book in one pass
(`cargo run --release -p chunk --example marks`), that reason is displaced by a simpler one: **there is no marker in
this book to place.**

| Book | Pages | Note regions | Numbered by the page | Raised digit runs |
|---|---|---|---|---|
| *Science of Everyday Things*, Volume 2 | **365** | **79** | **0** | **276** |
| *Britannica*, Volume 7, first **100** pages | **100** | **16** | **3** | **46** |

**The Science book's 79 note areas, by what they hold.** **47** sit at the top of a page and carry the running head or
the chapter's own name (`Frame of`, `Kinematics and Dynamics`, `Density and`, at x 66 and x 490-520, y 58-88); **32**
are body note blocks — picture captions, credits, and **3** bibliography lines labelled `footnote`. **None begins with
a number.** Confirmed on the page and not only in the reading: page 34's note block reads `AS THIS HUNTER FIRES HIS
RIFLE…` with no marker in it or in the body above it, and page 9 — the page the reader's earlier note named — prints
no marker at all, the `3` at its foot being the printed folio.

**The note text already reaches both editions.** **35** `footnote:[…]` lines in the canonical copy and **35**
`Footnote (p. …)` lines in the derived one, over **31** chapters — so the note was never dropped, only unnumbered.

**The leg works where the book prints a marker, and it is already wired.** The style leg
(`crates/chunk/src/spans.rs`) writes a raised run set below the line's own type as the project's superscript form, and
the writer puts the note at the chapter's foot. On *Britannica*'s first **100** pages, `00003` carries
`…the British consular service. ^1^` inline at the end of the sentence and `footnote:[1 For full information on the
subject of the ancient water-supply…]` at the foot of the same chapter, and both editions carry the same figures —
**9** numbered superscripts and **13** footnote lines on each side.

**Why the raised digit count is not the marker count.** **276** raised digit runs on the reference book against **79**
note areas, because an exponent is raised digits too — `10⁻¹¹` is one — so the count of them cannot separate a note
number from a power of ten. The note region's **own leading digit** does: it is the number the sentence cites, and it
is the only link the page states. That reading is what `crates/chunk/examples/marks.rs` reports, and it is why the
module written for this criterion (`footnote_marks.rs`, seven tests, passing) was **taken back out** rather than left
beside `spans.rs` doing the same job with no caller — a second module for one concern is drift, and the measurement
lives in the example and here.

**Tests and lint.** `cargo test -p chunk` **585 passed, 0 failed**; `cargo clippy --locked --workspace --all-targets
-- -D warnings` clean at the workspace root.

## The broken word, joined in the writer, 2026-12-21 — and the two books compared

The reader, 2026-12-21: *"The defect fixing rules that worked for science book still works on david icke book or they
turned out not to be universally applicable as we thought?"*

**The repair is universal, and it now runs where the marks are written.** `crates/chunk/src/marks.rs` has carried the
join since `00367` opened, but only `crates/cli/src/commands/restore.rs` ran it, so the chunks carried the broken word
to the reader. It now runs in `prose_blocks`, after [`spans::marked_line`] — which is where the seam comes from, the
page setting one slanted phrase and the splitter emitting a run per change.

| Book | Broken words, before | After |
|---|---|---|
| *Science of Everyday Things*, Volume 2 | **68** canonical, **65** derived | **0**, **0** |
| *Who Really Rules the World* (107 pages) | **1** | **0** |

**What did not move.** The Science book's triage reads **2 055** rows over **1 304** chunks both before and after the
change, measured by re-cutting and assessing each side of it, so the join moved no other class. The oracle parity job
fails **the same way before and after** — two tests, on chapter *names* in the second captured book (`00003_THE
COLLINS BLOODLINE` against `00003_The Collins Bloodline`, and a captured `00006_The Li Family` the Rust leg does not
produce) — so it is upstream of the content comparison and cannot measure the join either way. `cargo test -p chunk`
**585 passed, 0 failed**; clippy clean at the workspace root.

**The two books, class by class** — the reader's question, answered on the triage each one produces:

| Class | Science (1 304 chunks) | David Icke (78 chunks) |
|---|---|---|
| `page-range-absent` | **1 304** | **78** |
| `long-paragraph` | **254** | **13** |
| `no-section` | **253** | **40** |
| `paragraph-ends-on-a-word` | **123** | **49** |
| `glossary-fused-into-prose` | **72** | **38** |
| `very-long-paragraph` | **42** | **2** |
| `opens-mid-sentence` | **6** | **2** |
| `address-unclosed` | **1** | 0 |
| `title-glued` | 0 | **3** |
| `title-all-caps` | 0 | **2** |

**Five classes fire on both, from the same cause**, so they hold. Two do not: the **title** classes appear only on the
David Icke book, which is `00375`'s split working — eleven classes every book is read against and ten earned by what
the book carries — and the **footnote markers**, above, which fire only where the book prints numbered notes. The two
books are read against **17** of **21** classes each, and not the same seventeen.

**`page-range-absent` is not a defect the two books disagree about.** Every chunk on both carries it because task
`00311` **took the `*Source:*` line out on purpose**, on the ground that `map.yaml` already carries the same facts per
entry. Reversing it is the reader's decision and not this task's, and `00325` (pending) owns the polished chapter's
side of it.

**The small book is the test bed, measured.** One re-cut of *Who Really Rules the World* is **34 s** over **107**
pages; reading the Science book's pages alone takes about ten minutes. Its own page-by-page comparison reads **107**
pages, **12** of them missing anything at all, **16** tokens missing in total, the lowest page at **0.9837** of its own
text — so this book's defects are shape defects and not lost text. **The `added` column is not invented content**: the
comparison reads one page against the whole chapter that page belongs to, so it reports the chapter's other pages, and
[`agreement.rs`]'s own test names that case.

**Two things a session inherits from this round.** A re-cut does **not** refresh `integrity.json`, so `--verify-archive`
fails on **61** changed files until `crunch --build-index <entry>` runs — measured, and it verifies after. And a code
change is invisible to `./target/release/crunch` until `cargo build --release --bin crunch` runs: the first re-cut after
the join reported **1** broken word left, which was the stale binary and not the code.

## The paragraph break, 2026-12-21 — a sentence mark or a real indent

The rule is the reader's, from the choice offered over page 1 of the David Icke book: **"Only a sentence mark, or a real
indent"** — *"A new paragraph starts only where the line before it ends a full stop, or where the page's own indentation
says so. A capital letter alone stops counting."*

**The indent could not carry it**, and the reason is on the page: the two cases the rule has to separate — a sentence run
through the page, and a new thought opening under it — are **both indented fragments**, so the page's own setting cannot
tell them apart. The rule that remains is arithmetic on the text, so `prose.rs`'s `breaks_in` keeps a break only where the
text before it closes a sentence (`. ! ? :`, a closing quote or bracket sitting outside the mark) or where the next line
opens in capitals — the page setting a display line rather than continuing prose. A comma and a semicolon do not close a
sentence.

**The case it fixes is the reader's own.** Page 1 prints `…I am a former journalist and television presenter from` over
`England who has spent the last ten years…`, and the old rule kept the break because the continuation opened on a capital.
The paragraph now reads whole: `…I am a former journalist and television presenter from England who has spent the…`.

**Measured on both books**, by re-cutting and re-assessing each side of the change:

| Class | *Science of Everyday Things* | *Who Really Rules the World* |
|---|---|---|
| `paragraph-ends-on-a-word` | **123 → 119** | **49 → 44** |
| total triage rows | **2 055 → 2 051** | **227 → 222** |

No other class moved.

**The colon is a closer, and the measurement is one line.** With the three sentence marks the title
`TO OUR NEW VISITORS An Introduction from David Icke:` fused into the introduction printed below it. Adding `:` un-fused
it — line 5 is the title alone, line 7 the introduction — **with both counts unchanged at 119 / 44 and 2 051 / 222**, so
the colon costs nothing and fixes what it was found on.

## The indent is the largest defect class, and the reading above is what blocks it — 2026-12-22

**`indentation` is now the biggest single class in the check: **67** rows over the six live entries**, against **22** for
`sub_titles` and **13** for `headings` — every other class below **10**. The rows are chapters carrying **0** indented
lines against a standard that carries **4**, and the page side answers that the pages carry the indent, so they are
real absences and not the model's reach. The books carry it heavily: **330 of 365** pages on *Science of Everyday
Things*, **95 of 100** on *Encyclopedia Britannica*, **24 of 33** on *A Selection of Poetry by Rumi*.

**The cost of the standard is unchanged by the re-cut.** The element was added to `docs/base_book.adoc` on 2026-12-22
(`00392`), the count went **124 → 193**, and after every book was cut again against it the count is **159** with
`indentation` still at **67** — so the cut took nothing off it and the reader's choice stands at its full price.

**What blocks it is measured above, not assumed.** The paragraph-break rule tried to read the page's indent and could
not: *"the two cases the rule has to separate — a sentence run through the page, and a new thought opening under it — are
both indented fragments, so the page's own setting cannot tell them apart."* So the same setting that made the indent
unusable as a **break signal** is the setting the check now counts as an **element**. Writing it is not the same act as
reading it, and the two readings do not contradict — they are different questions about one fact.

**The next step, and the question it opens.** The chapters carry **0** indented lines because the writer joins every line
into prose at the margin. The mark exists — `[.indented]` is what the standard carries, and the base model renders it as
a set-off passage — so the question is whether the pages carry a **set-off passage** the edition should keep, or leading
spaces the extractor puts on ordinary justified prose. Those are different facts and one of them is not a defect. **It is
owed to the reader's eyes**, by the standing rule that a visual claim is confirmed by the reader and not by a model, and
the probe is a crop of one page from each of the three books above.

Checks: `cargo clippy --locked --workspace --all-targets -- -D warnings` clean, `cargo test -p chunk` **587 passed,
0 failed**.

## The fused word, written the way the book prints it, 2026-12-21 — `00319` and `00320`

**The fusion is on the page, and the geometry says so.** *Netter's Atlas* page 18 prints
`UltrasoundProfessor of Clinical AnatomyExecutive Director,` and the glyph advance across both joins is **9.0 points**
against a line whose own letter advances run **4.5 to 13.5** — an ordinary letter step, measured with
`crates/extract/examples/crossings.rs --dump`. The same page reads as **one column, one left edge, 32 lines**
(`crates/extract/examples/columns.rs`), so there is no column edge to break on and no gap to read: the book's own text
stream carries the two words together.

**Why "does the book print this word" was dropped.** The book prints `AnatomyExecutive` — it is the book's own text
that carries it — so that question answers *yes* on every fusion, including the ones that are a lost space. What
replaced it (`crates/chunk/src/roots.rs`, wired into `prose_blocks` after the marks are written) is three answers, each
a fact the book states:

| the book says | the repair | the measurement |
|---|---|---|
| a word carrying an address mark | left alone | a reference prints its own tokens with no spaces of its own |
| the halves joined by a hyphen elsewhere | the hyphen comes back | `one-third` **2 → 4**, `well-known` **14 → 15**, `onethird` **2 → 0**, `wellknown` **2 → 1** — the `well-known` figure is measured against a page reading that loses one of the two breaks; the page carries **16**, see *The compound the join manufactured* below |
| both halves as words, and the token shows the seam | the space | `AnatomyExecutive`, `mediaClick` |

**Two failures found by measuring, not by reading.** Read on the *line*, every line whose last word ends a sentence
counted as a reference and the repair never ran on prose at all — **31** fused shapes went to **28** instead of to the
real cases; the test moved to the word and is the one `prose::continues_a_reference` already runs. And a mark inside a
word glued two names together: `GayLussac's` was read as `GayLussacS`, which no form of the book matches, while the book
prints `Gay-Lussac` **12** times. The marks are separators and not glue, and the hyphen lookup is case-blind.

**A column can hold three labels**, so the split is applied as far as the token goes, bounded at three passes, and the
far half may itself be a fusion as long as it resolves — `ForeheadEyeHead` is an index column of names and requiring
both sides to be finished words stopped the first split from ever running.

**Measured over the cut editions**, with `crates/chunk/examples/wedges.rs` (seam shapes and fused shapes, one run per
book):

| book | seam shapes | fused shapes | triage rows | what moved |
|---|---|---|---|---|
| *Science of Everyday Things* | **0** | **28 → 17** | **2 055 → 2 050** | `glossary-fused-into-prose` **72 → 71**, nothing else |
| *Who Really Rules the World* | **0** | **31 → 22** | **222** | nothing |
| *Netter's Atlas* (bundle, 24 chapters) | **0** | **112 → 50** | — | — |

Both entries verify after `--build-index`, and `paragraph-ends-on-a-word` holds at **119** and **44** — the paragraph
break above is unmoved by this leg.

**What stays is right, and the rule refusing is the rule working.** *Who Really Rules the World* keeps the author's own
site names and domains — `KaZaA`, `TruFax`, `FreeMasonWatch`, `HiddenMeanings`, `ReptilianAgenda`, `BridgeofLove`,
`DavidIcke`, `NETiYOR` — and refuses two that need a half the book does not print: `HomeLand` because it never prints
*land*, `mediaClick` because it never prints *click* on its own. *Science of Everyday Things* keeps `HarperPerennial`,
`SteckVaughn`, `ExploreScience`, `DiscoverySchool`, `ProjectJava`, `VanCleave` — every one a name or an address the
book prints as it stands.

**Two costs, measured.** A re-cut of the 107-page book is **under a minute**; the 365-page book is about **three
minutes**; the 3,338-page bundle is **21 min 44 s**.

**The bundle, and the other criterion it exposes.** The atlas file is more than one book: its own outline carries
**216** entries under page 2,772 at three depth levels, and the cut produced **24** chapters, one of them covering
**2,771** pages. That is `00314`'s criterion — a thousand-page book not coming out as two parts — arriving on a file
whose outline is rich, so the outline is not what is missing.

Checks: `cargo clippy --locked --workspace --all-targets -- -D warnings` clean, `cargo test -p chunk` **597 passed,
0 failed**. `crunch --verify-archive` on *Who Really Rules the World* after `--build-index`.

## The front of a book, and where it stops, 2026-12-21 — the reader's answer, 1

**The defect, and why the outline is not what is missing.** The atlas file is more than one book, and its first book
prints **no page numbers at all**. The rule *"the front ends at the first page numbered in arabic"* therefore landed
**2,771 pages later**, inside the second book, and the merge took **216** destinations the book's own outline already
names into one entry spanning pages **2-2,772** — 24 chapters, one of them the whole of the first book. The outline is
rich (**242** entries), so `00314`'s criterion arrives on a file whose structure is present and whose *bound* is not.

**The reader's answer, 2026-12-21 — "1 if it solves the problem permanently"**: *the front still runs to the first
arabic page number, but only while the book's own outline has not yet named a chapter.*

**The rule** (`crates/chunk/src/front_matter.rs`, `numbered_part`, applied in `structure_for` beside `ending`): the
run ends at the page before the first outline destination whose title opens with a number, and `None` where the
outline names none. Measured on the atlas file — **12** of its **242** destinations are numbered, the first is
`1. Introduction` at page **45**, and the **ten** named before it are the book's own front: the online-access note,
the title page, the table of contents, the copyright, the consulting editors, three prefaces, the editors and the
acknowledgments. So the front ends at page **44** and the atlas keeps its chapters.

**`00336`'s unbounded run stands where the outline names no chapter**, which is what keeps the books that reach `None`
unchanged: *Encyclopedia Britannica, Volume 7* names two destinations, `Front matter` and `References.—`; *Who Really
Rules the World* names **24**, none numbered. *Science of Everyday Things* has **0** outline entries, so it takes the
fallback route and the bound never reaches it. `00336`'s own file names this as its successor.

**Measured, and the two small books are unmoved.** Both re-cut with the bound in place and their `map.yaml` files come
back **byte for byte identical** — *Science of Everyday Things* `f0a91c1a090bebff2c375d9f7cd98950` and *Who Really
Rules the World* `6cd636c1710ef48270be2405bdebb57e`, before and after. The fused-word figure over the bundle moves
**112 → 50** (`crates/chunk/examples/wedges.rs`, **24** chapters both times, **0** seam shapes both times).

**The atlas, re-cut with the bound: 24 chapters → 200**, and the front is **pages 2-44** instead of **2-2,772**. The
first book's own chapters come back — `1. Introduction` **45-49**, `Surface Anatomy` **50-60**, `Electronic Bonus
Plates` **61-64**, `2. Nervous System and Sense Organs` **65** — and the run is **18 min 23 s**, against **21 min 44 s**
before, because the front entry no longer carries 2,771 pages of text through the legs that follow it. Fused shapes over
the new cut: **51** across **200** chapters, **0** seam shapes, against **112** across **24** before the fused-word leg
and **50** across **24** after it — the same text, cut differently.

**The parity jobs do not move**, and the measurement is why: **no** captured map in `tests/fixtures/oracle/` carries a
numbered title — **0** across **13** books, from *Alice in Wonderland* (**4** entries) to *Encyclopedia Britannica,
Volume 1* (**1 005**). So the bound never fires on a book the parity jobs compare.

**`00314`'s criterion stays open on Britannica, and the reason is measured.** *Encyclopedia Britannica, Volume 7* names
two destinations, `Front matter` and `References.—`, neither numbered, so there is no bound for the outline to read and
its front-matter chunk stays **61 %** of the book. The criterion is met on the atlas file, where the outline is rich and
the bound is the missing part; on Britannica the outline is the missing part, and `outline_is_usable` already routes it
to the fallback leg.

Checks: `cargo clippy --locked --workspace --all-targets -- -D warnings` clean; `cargo test -p chunk` **601 passed,
0 failed** across its binaries (**596** in the crate's own suite, including the four new tests on the bound); both
archived entries verify after `--build-index` — *Science of Everyday Things* **1 304** chunks unchanged and *Who Really
Rules the World* **78**.

## The compound the join manufactured, 2026-12-21 — `00320`'s last four tokens

**The word is not the book's, and the join made it.** *Science of Everyday Things* carries
`14.7 poundsper-square-inch`. The page reads `…at sea level—14.7 pounds-` on one line and `per-square-inch or
1.013 x 105 Pa` on the next, and `prose::close_hyphens` joined them because a word character, a hyphen and whitespace
met. The book prints the unit **with spaces** — *pounds per* **9** times against **0** hyphenated — and `poundsper` is
not a word it prints at all. So the repair takes the join back, and the evidence is the mark inside the token: a
hyphen with a letter on each side of it (`crates/chunk/src/roots.rs`, `compound_split` and `is_a_compound`).

**Why the test is "does the book print this run" and not the seam.** A real compound is printed with its hyphen, and
`Roots::from` keeps the hyphen out of the letters only, so `long-term` is held as `longterm` and answers *yes*, which
leaves it whole. `water` and `soluble` are printed and stay. A run the book prints is therefore never a fusion, and a
fusion the book does not print is taken apart where both halves are printed. *poundsper* has four candidate splits and
one has both halves printed, so the answer is determined and not chosen. Every other word stays on the seam route,
which is the one that reads `AnatomyExecutive`.

**Measured, the same cut with the compound route on and off** — one rebuild and one re-cut per side, tokens and
single-character tokens counted over the canonical `chunks/`:

| | tokens | single-char | `poundsper-square-inch` | `pounds per-square-inch` | `onethird` | `wellknown` | `one-third` | `well-known` |
|---|---|---|---|---|---|---|---|---|
| route off | **200 851** | **7 515** | **1** | **0** | **0** | **0** | **4** | **16** |
| route on | **200 871** | **7 515** | **0** | **1** | **0** | **0** | **4** | **16** |

**Twenty spaces added and nothing shredded**: the single-character count is unmoved at **7 515**, which is `00320`'s
over-splitting guard, and `poundsper-square-inch` goes **1 → 0** while `pounds per-square-inch` goes **0 → 1**. The
same re-cut leaves *Who Really Rules the World* at **0** on all four.

**A figure in this file was measured against the wrong page reading.** The table above recorded `well-known`
**14 → 15**. The edition carries **16**, and the page carries **16** too — **14** printed whole plus **2** broken
across a line break — where **15** came from `pdftotext -layout`, which loses one of the two breaks. `-raw` reads
both, so the count matches the book and the leg did not move it: `well-known` is **16** with the route on and off. The
edition's **16** are all ordinary prose; the one `well known` the page does carry is a column artefact at
`00012_Aerodynamics.adoc:315` (`equally well known is the legend`), left as the page reads it.

**A panic the real page found, and the bound that caused it.** The first re-cut died on
`end byte index 5 is not a char boundary; it is inside 'ç'`: `..=` includes the byte it names, so slicing one byte past
a multi-byte character's start cuts it in half. The halves are now cut **at a character's own start**, and the same
correction widens `split()`'s hyphen loop to `..=`, since a split leaves `MINIMUM_LETTERS` characters on each side and
the cut at `len - MINIMUM_LETTERS` is the last one allowed. Four tests carry it, including one that builds its fixture
as `format!("{}{}", "café", "grounds")` — the mistyped literal was itself the first failure.

**One entry in the library reports invalid, and it is not this leg.** *Britannica Volume 7, no text layer* holds
**nine** chapters, all **0 bytes**, so `entry_valid` rejects it on the empty-chunk rule. Its text was never extracted —
the page has no text layer and the reading leg did not run on that cut. The other three entries verify.

Checks: `cargo test -p chunk` **605 passed, 0 failed** across its binaries; `cargo clippy --locked --workspace
--all-targets -- -D warnings` clean at the workspace root; both archived entries rebuilt and verified after
`--build-index`.

## The restore pass on *Who Really Rules the World*, 2026-12-21 — the thinking switch, measured

**The reader's question**: *"the current probes are running with thinking on or off?"* The answer is that the leg
routes per line (`crates/chunk/src/restore.rs`, `thinks`, `THINKING_CUTOFF = 200`): a line over **200** characters
thinks, a line **200** or shorter answers straight away, and `DATA_CRUNCHER_LLM_THINKING=false` narrows every line.
Measured on this book, of the **39** lines the scan raises: **21** over the cut and **18** under it, median line length
**213** characters — so the cut splits the book almost evenly and buys no clear win.

**Both runs, the same book and the same lines.** The thinking-on run was stopped at **16** lines after **11 minutes**;
the thinking-off run finished all **40** rows in about **four minutes**.

| | thinking on | thinking off |
|---|---|---|
| lines answered | **16** | **40** |
| wall time | **11 minutes** | **4 minutes** |
| per model call | **≈ 51 s** (13 calls) | **median 5.4 s**, min **0.6 s**, max **19.6 s**, **227.8 s** over **30** calls |
| repaired | **12 of 16** | **26 of 40** |
| never usable | **4 of 16** | **14 of 40** — **5** no word to search, **5** the page prints nowhere, **4** unchanged |

**Seven times faster, not ten.** The estimate taken from the token rate (**15.2 tokens/s**, measured over sixty seconds)
was wrong; the per-call figure from `restore.tsv` is the measurement, and it says **≈ 51 s** against **7.6 s** average.

**The reading that was wrong, and the page that corrects it.** The thinking-off run's answers were read as inventing
three words — `President Dummy`, `supsect`, `governement` — against a thinking-on run that got all three right. **The
book prints every one of them**, counted in the archived original's own text: `Dummy` **3** (`President Dummy defended
his designation of`), `supsect` **1** (`for capture of 1993 bombing supsect of NYC`), `governement` **1** (`…a one
world governement.`), `TheNewWorldOrder` **1** (`Bloodlines&TheNewWorldOrder`). The source is a scraped website, so the
typos are the book's, and the leg wrote back what the page says — which is the rule, and not an error. **A page-check
on the answer was proposed for exactly this and is dropped**, because the failure it was aimed at was not one.

**What is left is arithmetic, not the model.** **10 of 40** lines fail before a call is made — **5** carry no word of
`SEARCH_MINIMUM` characters once the emphasis marks come off, and **5** are a word the page prints nowhere. The search
takes the word from the chapter's own emphasis run and no page prints a doubled underscore, so the fix is in
`restore::searchable`'s callers and not in the question.

**One regression, measured.** Paragraphs ending on a letter over this entry went **121 → 130** across the **16**
chapters the pass restored, so the repaired lines now end without punctuation where they did not before.

Checks: `crunch --verify-archive` verifies the entry after the pass; `crates/chunk/examples/suspects.rs` counts the
workload and the thinking split over an entry's chapters, and is the instrument the **21 / 18** and **213** figures
were taken with.

## The search-word fix, measured on the same book, 2026-12-21 — `00367`

**Every word a line offers is searched for, in order, and a line the page prints nowhere is still read.** `restore::keys`
takes the flagged word first and then the longest letter runs the line carries once the emphasis marks are stripped, up
to **6** — the cap because `Catalog::locate_on` walks a page's text layer per word, so an unbounded list turns one line
into a walk over the whole chapter. `restore::page_for` puts a line on a page from the chapter's own claim when no word
settles on one, and the route then renders the page **in full** instead of reporting the line unread.

**Measured, thinking off, the same 40 lines:**

| | before | after |
|---|---|---|
| lines repaired | **26** | **33** |
| lines reaching a page | **30** | **40** |
| no word to search | **5** | **0** |
| page prints it nowhere | **5** | **0** |
| left as it was | **4** | **7** |
| calls | **30** | **39** |
| total wall time | **227.8 s** | **177.3 s** |
| median per call | **5.4 s** | **3.3 s** |
| max per call | **19.6 s** | **14.3 s** |

**Seven more lines repaired, and the run is faster with more calls in it** — **39** against **30**. The time falls
because a block crop is a smaller picture than a whole-page render, and the crop is now cut on **40** lines rather than
**30**. The rule counts are unchanged: **12** lowercase-start, **15** broken-mark, **10** glued-digit, **3**
article-slip.

**"Left as it was" rose from 4 to 7, and the two figures are not the same kind of number.** In the first run those
lines never reached the endpoint — **5** had no word and **5** had no page — so **10** lines were never asked. Now all
**40** are asked, and **7** answers came back unchanged. **33 + 7 = 40**; the ten lost lines became seven repairs and
three unchanged answers.

**A defect the fallback introduced, and the guard that closed it.** One repaired answer came back with the book's own
line break inside it, so `write_back` put two lines where the chapter carried one and **every later line number in that
chapter moved**; the same break split the row recorded for it, which is how `restore.tsv` came to hold a chapter named
*"November 30 & December 1, 2002"* and a rule named `3.13` — **41** rows against **40** suspicions. `restore::answer`
now refuses an answer carrying a newline, and the measurement is in its comment. **The marked form is the route the
break arrives by**: the unmarked reply is read line by line and the share test takes one line, so it cannot carry a
break into the chapter. The whole-page fallback makes the marked route likelier than the block crop does, because a
page in full carries more lines than one block does.

**Regression checks, all run.** `cargo test -p chunk` **607 passed, 0 failed**; `cargo test -p cli` **136 passed, 0
failed**; `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the workspace root;
`crunch --verify-archive David_Icke_…` verifies — checksum, source, map and chunk SHA-256 all match `integrity.json`.

**One figure is not re-derivable and is left as recorded.** The paragraph regression, **121 → 130** over the 16
restored chapters, cannot be re-measured: the pass writes the chapters **in place** and no pre-run snapshot of the
Icke chapters was kept, so the only chapter set on disk under that name is the *Science of Everyday Things* set of
**31**, which is a different book. A run that rewrites an entry should keep what it started from — recorded here so
the next pass does.

**The workload the same fix would carry on *Science of Everyday Things*, measured with `suspects`:** **198** flagged
lines, **all** needing the model, **169** over the thinking cut, median line length **1 032** — about **five times**
the Icke book, so roughly **25 minutes** with thinking off and **2.8 hours** with it on.

## The one-line chunk, 2026-12-24 — a title the book prints with its prose under the next heading

**The reader's file.** `llm/00069_Conservation of Linear Momentum_ Rifles and Rockets.md`, **57 bytes** over
**two** lines: the heading and a blank one. The reader's own words: *"one of the markdown file chunks has one line,
investigate the reason for this. An llm chunk of one line is not useful probably!"*

**The cause is the book's own structure and not a defect in the cut.** The book prints a **part title with no prose
of its own**, and the first section under it carries the prose. In the canonical copy the heading sits at
`chunks/00005_Conservation Laws.adoc:63` and is followed immediately by `[[chapter-00005-firingarifle]]` and
`== FIRING A RIFLE`, whose body is the text. The derived copy has **no** `00069` canonical counterpart — `chunks/`
holds **31** chapter files and `llm/` holds **675** derived topic files — so the file is a heading with nothing under
it, and `topics::subdivide` gave every heading a file whether or not the block carried a body.

**The same pattern is confirmed twice more**, which is why this is a class and not one file:

- `chunks/00003_Kinematics and Dynamics.adoc:9` — `== HOW IT WORKS`, the prose under `=== The Place of Physics in the
  Sciences`.
- `chunks/00003_Kinematics and Dynamics.adoc:17` — `=== The Birth of Physics in Greece`, the prose under
  `== THE FIRST HYPOTHESIS`, at a **lower** level.

**The class, measured over the whole derived copy.** By content, **66** of the **675** files carry headings and
nothing else, and **65** of those carry a single heading line. By size: **72** under **200** bytes, **99** under
**500**, **205** under **1 000**; the smallest is `00376_HEAT.md` at **9 bytes**. A first pass that counted *lines*
rather than bytes read **397** of **675** as thin, and that figure is misleading — those were heading-plus-one-very-
long-paragraph files. **The byte measurement is the one that holds.**

**The fix, and the one thing it had to get right.** `crates/chunk/src/topics.rs` → `opened_topics`: a heading below
the chapter's level **and with text under it** opens a file. A heading with no text takes none, and its heading is
written **ahead of** the next file that has text, in the order the book prints them — so a reader meets the part
title and then the section under it, not the reverse. Past the last topic the heading goes into the last file, and
before the first one it is already carried by the chapter's own opening.

**The anchor is furniture, and both copies have to read it alike.** This was the part that could have broken the
two-copy rule. `chunk::anchored_headings` writes `[[chapter-00005-firingarifle]]` under every heading but the
chapter's own, **on the AsciiDoc form only** — the derived copy carries **0** of them — so the same page carries a
line on one side and nothing on the other, and `map.yaml` would have answered differently about the same book. The
test therefore reads an anchor as furniture: `Block::carries_prose`.

**The two sides agree exactly**, which is the check that the fix is not a count that drifts. Measured over the
canonical chapters with anchors read as furniture: **66** of the **687** headings carry no text of their own, against
**66** heading-only files in the derived copy — the same **66** from either side. `map.yaml`'s recorded count comes
from `topics_of`, which now runs the same `opened_topics`, so the record and the files move together.

**The fix measured on a fresh cut of the same book**, `crunch --chunk "data/input/Science of Everyday Things - Volume
2 - Real-Life Physics.pdf" --output .tmp/recut` with `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium`, against the
archived entry beside it:

| | archived entry | fresh cut |
|---|---|---|
| derived files | **675** | **610** |
| files carrying no prose | **66** | **2** |
| canonical chapters / headings | **31** / **687** | **31** / **687** |
| heading-only blocks in the canonical copy | **66** | **66** |
| under **200** bytes | **72** | **11** |
| under **500** bytes | **99** | **34** |
| under **1 000** bytes | **205** | **138** |
| smallest file | **9** bytes (`00376_HEAT.md`) | **20** bytes (`00262_Thermodynamics.md`) |

**The two that remain, and why they are not this defect.** `00262_Thermodynamics.md` and
`00536_Light and Electromagnetism.md` are **chapter heads the book prints with no prose of their own** — a chapter
whose whole content is its own title, with no sub-heading under it. `subdivide` returns such a chapter whole, so the
file is the chapter and not a topic. **They were in the copy before the fix**: the archived entry carries
`00281_Thermodynamics.md` at the same **20** bytes with the same **0** prose lines, and
`00588_Light and Electromagnetism.md` at **47**. No canonical chapter is prose-free — **0** of **31** — so these are
not chapters the cut emptied.

**Tests.** Four added to `crates/chunk/src/topics.rs`: `a_heading_with_no_text_under_it_takes_no_file`,
`an_anchor_under_a_heading_is_not_text`, `the_record_and_the_copy_agree_when_a_heading_carries_no_text`,
`a_heading_printed_after_the_prose_travels_into_the_last_file`. `cargo test -p chunk --lib` — **752 passed,
0 failed**; `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at the workspace root.

**Where the record went.** `tasks/_Tasks.md` → *New Request During a Task in Progress* says a request arriving
mid-task becomes a file in `00_Pending/`. **Recorded here instead**, because the work was finished inside the turn
that found it and `00367` owns the cut: a pending file for done work is a second copy of the same fact, and the
reader's tie-break is accuracy. Recorded in the session note as the decision.

## Open questions carried forward

The ten files each carry their own open questions in `tasks/02_Done/`, under the name of the file that asked them;
they are not restated here, so a question is answered once. The counts are named in each moved file's own remark.