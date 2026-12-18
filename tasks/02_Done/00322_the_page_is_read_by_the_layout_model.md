# The Page Is Read By the Layout Model

**Priority:** 00322
**Status:** IN PROGRESS — 2026-12-16, opened from the reader's element-detection question and the two
approvals that followed it (PP-DocLayoutV4, and a new top-level `models/`).
**Created:** 2026-12-16
**Owner:** Agent

## Goal

A page's elements are **read**, not inferred. `crates/chunk` decides what a page is — a heading, a running
head, a glossary entry, a paragraph — from shapes in the text layer: a line's left edge, how many pages
repeat it, whether it ends in a terminal mark. That works because it has to, and this task takes the fact
from the page's own picture instead.

## Why the inference costs what it does

The measured case is **page 9**, whose span geometry is:

```
x 66.64   SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 3
x 66.63   Frame of Reference
x 96.67   FRAME OF REFERENCE
x 66.64   CONCEPT
x 66.64   Among the many specific concepts the student of
```

`page.text` fuses the middle two into one line, `collapse_repeats` cannot collapse it (its run test compares
`words[..run]` with `words[run..2*run]` case-sensitively, so `["Frame","of","Reference"]` is not
`["FRAME","OF","REFERENCE"]`), and `headings::classify`'s `head && index == 1` fallback then merges both into
one `## ` heading — `00002` reads `## Frame of Reference FRAME OF REFERENCE Among the many specific concepts
the student of` and **swallows the page's first sentence**. The two lines are distinguishable by *where they
are on the page*, which the text layer does not carry.

## The model, and the measurement that put it there

**PP-DocLayoutV4**, `PaddlePaddle/PP-DocLayoutV4_onnx`, `inference.onnx` — **136 832 715 bytes** (130.50 MiB),
sha256 `47e158c877ba082674a00463e01a52aa84917f3ba5a2c77731688c85eb4b6e75`, fetched in **40.65 s**. Two facts
decided it over the alternatives the reader pasted:

- **The 25-label vocabulary.** `paragraph_title`, `doc_title`, `header`, `footer`, `figure_title`,
  `table_title`, `aside_text`, `vertical_text` — the distinctions the book's defects turn on. DocLayNet's
  **eleven** (Caption, Footnote, Formula, List-item, Page-footer, Page-header, Picture, Section-header,
  Table, Text, Title) collapse them, and `cmarkea/detr-layout-detection` is the same eleven at 42.9 M params.
- **It is the only family wired in Rust in this workspace** — `oar-ocr-core` 0.11.2, `LayoutDetectionConfig::with_pp_doclayoutv4_defaults()`, `LayoutModelConfig::pp_doclayoutv4()`, and regions returned **in the reading order the model decodes** from its successor and relative-order logits.

**The pasted table does not rank, and that was checked against its own sources.** `juliozhao/DocLayout-YOLO`'s
card is headed *"Main Results (mAP50-95)"* over **D4LA / M6Doc / HJDataset / PRIMA-LAD** — no DocLayNet
figure, no parameter count, no class list beyond "22 fine-grained layout categories", and **no reading order
and no masks**; the 79.7 in the paste is cited from `VigneshPR/doclayout-yolo-indic`, an Indian-languages
fork. `PaddlePaddle/PP-DocLayoutV3`'s card carries **no benchmark numbers at all**. And mAP@0.5 is looser than
mAP50-95, so **79.8 @0.5 is a weaker result than 79.7 @50-95** — the two are not near-tied. DocLayout-YOLO
produces no reading order, which is what the page seam and the column order need.

## What was built, and measured

1. **`crates/ocr/src/layout.rs`** — `Layout::open` and `Layout::read`, a session built once per document and
   read per page, for the reason `model.rs` gives (the measured pipeline build is 42.74 s). `Element` carries
   the model's own label, its score and an axis-aligned box; `Page` carries `reading_order` as the fact the
   crate reports rather than a promise. `weights()` resolves `DATA_CRUNCHER_LAYOUT_MODEL`, defaulting to the
   project folder's `models/inference.onnx` — the weights are **not in the auto-download registry**
   (`oar-ocr-core` has **101** rows and none is `pp-doclayoutv4`), so they are a file and not a name.
2. **`crates/extract/examples/layout.rs`** — the diagnostic beside `geometry`, reading a page's **pixels**
   rather than its text, so nothing passes through `FPDFText_GetBoundedText`.
3. **`models/` at the repository root**, gitignored, with the measurement in the comment: the reader,
   2026-12-16 — *"Any models should be under models folder in our project directory not in other places."*

**Measured, pages 9–11 of *Science of Everyday Things*, at scale 2.0 (1241×1582 px):**

| page | regions | in reading order | what the model separates |
| --- | --- | --- | --- |
| 9 | 16 | yes | `doc_title` = the running head; `paragraph_title` = `Frame of Reference` at x **64.5–155.5 pt**; the prose under it is `abstract`; `CONCEPT` is a second `paragraph_title` |
| 10 | 16 | yes | `aside_text` at x 66–122 pt, low confidence **0.575** |
| 11 | 18 | yes | `figure_title` under the image; two overlapping `image` regions at **0.343** and **0.389** |

**Three of three pages came back in the model's reading order**, and the two columns are read directly —
left at x **63–264 pt**, right at **275.5–477.5** — which is the structure `engine/columns.rs` was
approximating with an edge tally and a `COLUMN_SHARE` of 0.25.

**Page 9's fusion is the point.** The line `headings::classify` merged into one heading arrives as **two
regions with different labels**, and the running head is a third region labelled `doc_title`. The 111
mid-sentence openings are downstream of a fact the text layer never carried.

## The leg wired into `crates/chunk`, and what it measured

`crates/chunk/src/regions.rs`, one concern: the page's furniture, taken **by position** rather than by how
many pages repeat a line. `blocks_of` runs it after `prose::kept_lines`, and the order is measured, not chosen
— `drop_margin_head` reads the page's **leading run**, and a running head sits above it, so taking the
furniture first handed page 8's section list to the head rule as the page's leading display run and
`kept_lines` returned **0** lines of 7: the part opener came back as its figure alone.

Three measurements moved the rule, each against the whole book:

| the rule | what it took | what it lost |
| --- | --- | --- |
| line equality | **0** lines over the book | nothing — `FPDFText_GetBoundedText` prints a foot on **one** baseline, so page 9's foot arrives as `SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 3` against three regions |
| every word, case folded | the foot, the folio, the running head | `Volume 2: Real-Life Physics` out of page 5's list of four volumes — the chunk read `Volume 1 … Volume 3 … Volume 4` |
| every word, **in the case printed** | the foot on one baseline, the folio | five entry pages' names — `Momentum MOMENTUM` is the mixed-case running head fused to the capitals title block, and `MOMENTUM` is the only word in the box |

`header` came **out of the furniture labels** for that last reason: on an entry's first page the running head
*is* the entry's name, so the head edge is content and the count route reads it on the pages that repeat it.
The labels that remain are `footer`, `number`, `header_image` and `footer_image` — **708**, **362**, **0** and
**1** regions over the book.

`crates/chunk/examples/furniture.rs` prints the two readings side by side — a page's blocks with the regions
and with them taken off — which is how the page-41 and page-8 findings were measured.

**The line-level fact is 339, and the chunk-level fact is 0.** Over all **365** pages the position rule takes
**339** lines on its own — the foot on one baseline, the folios — and the run comes back **byte-identical** to
round 4 across all **357** chunks, because `prose::Furniture`'s count route has already taken every one of them
on this book. With `DATA_CRUNCHER_LAYOUT=off` the run is likewise byte-identical, so the leg is inert where the
model has nothing to say.

## The title leg, and the two headings the route cannot see

`regions::titles` reads the page's `paragraph_title` regions and `headings::classify` promotes a line the model
labels a sub-title, before the run-in tests. **`head_run_in` needs a `.`/`:` terminator**, which a sub-title
carries none of, so pages 36–37 — the sample's pages — produced **2** headings where the committed sample names
**4**:

| | the route, today | the model |
| --- | --- | --- |
| `CONSERVATION OF MASS.` | `## CONSERVATION OF MASS. Mass itself is relative…` — a run-in fused to the prose under it | a `text` region |
| `ELECTRIC CHARGE.` | `## ELECTRIC CHARGE` | a `text` region |
| `Other Conservation Laws` | **not a heading** | `paragraph_title`, **0.967** |
| `REAL-LIFE APPLICATIONS` | **not a heading** | `paragraph_title`, **0.904**, set over two lines in the box |

The comparison **collapses the whitespace on both sides**, because a sub-title set over two lines arrives in the
box as `REAL-LIFE\nAPPLICATIONS` and the page's own text prints it on one line.

**`doc_title` is not a title label yet**, and the reason is page 9: the model labels the running head's box
`doc_title` at y 82–103, so taking it would promote 48 running heads. **`figure_title` (64) and `table_title`
are captions**, which `captions.rs` peels.

## Three readings that outrank the count route, and what each took

Rounds 6–8, every one over the same **357** chunks and against round 5.

| the reading | what it took | what it lost |
| --- | --- | --- |
| `Furniture::without_titles` — a line the model labels a sub-title is not furniture, however many pages print it | `CONCEPT`, `HOW IT WORKS` and their kind back as headings | nothing measured; `opens mid-sentence` **111 → 75** |
| the display head ungated by the column count, and one word is a head | the seven entry names — `MOMENTUM`, `HEAT`, `OSCILLATION`, `FREQUENCY`, `ACOUSTICS`, `MAGNETISM`, `LUMINESCENCE` | `a bare one-word line` **9 → 1** |
| `case_differing_run` — the doubling runs past one word | `Frame of Reference FRAME OF REFERENCE` → `FRAME OF REFERENCE` | nothing measured; **9** chunks rewritten, headings **1 577 → 1 586** |

**The first is the largest, and the reason is a position.** `CONCEPT` and `HOW IT WORKS` on page 9 print across
the book and clear the count bar, while the model reads both as `paragraph_title` at **0.965** and **0.960** —
inside the page's own column, at the body's edge and not at its margin. The count route took them, the chunk
lost two headings with them, and with `CONCEPT` gone the line under the running head became index 1, where
`headings::classify` reads it as the title's completion and fuses the page's first sentence into the heading.
Restoring the sub-title is what stopped the fusion on page 9.

**The second is a gate that was measuring nothing.** `extract::engine::columns` returns **0** columns on pages
9 and 41 — `crates/chunk/examples/furniture.rs` prints the count beside every page — while the model reads two
columns directly on both (left x **63–264 pt**, right **275.5–477.5**). So `is_display_head` never ran on the
pages it was written for. `00319` measures the column rule against the model.

**The third is the fusion the task opened on.** The running head and the entry's title print on one baseline,
in two cases, and the exact-equality run test reads neither because the halves differ in case. Measured: the
one-word marker (`Momentum MOMENTUM`, p41) was already covered by `case_doubling`; the multi-word shape was
not, and both survived as bare paragraphs beside the sub-titles.

### The label the two pages disagree on

The same box at the top of an entry's page carries **two labels**, and the measurement is what settles it:

| page | label | x | y | score | text |
| --- | --- | --- | --- | --- | --- |
| 9 | `doc_title` | 94 | 82 | **0.933** | `FRAME OF REFERENCE` |
| 41 | `header` | 287 | 82 | **0.80** | `MOMENTUM` |
| 225 | `header` | 394 | 82 | 0.58 | `HEAT` |
| 306 | `header` | 284 | 82 | 0.74 | `ACOUSTICS` |

`doc_title` is **48** regions on **48** pages and every one is the page's own head — `KINEMATICS AND DYNAMICS`
(p19), `DENSITY AND VOLUME` (p27), `CONSERVATION LAWS` (p33), `INTRODUCTION` (p5), the part opener's
`GENERAL CONCEPTS GENERAL CONCEPTS` (p8). **The earlier note in this file that taking it would promote 48
running heads was wrong**: the running head is not a `doc_title` on any of the 365 pages, and it is not a
region at all.

`header` is **218** regions on **148** pages and carries both facts — the running head (`SCIENCE OF EVERYDAY
THINGS real-life Physics`, `Frame of Reference` at y **58–59**) and the section name (`KEY TERMS`,
`Conservation Laws` at y **74**, `Beyond Mechanics`). So `header` stays out of the title set, and the seven
entry names are reached by the route's own display test instead.

### The scorecard, round 4 to round 15

| class | r4 | r5 | r6 | r7 | r8 | r9 | r10 | r11 | r12 | r13 | r14 | r15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| opens mid-sentence | 111 | 111 | **75** | 75 | 75 | 75 | 75 | **75** | **75** | **31** | 34 | 34 |
| a paragraph ends on a word, mid-sentence | 72 | **59** | 74 | 74 | 74 | 74 | 74 | **58** | **58** | 66 | 66 | 66 |
| a capitals-only run inside prose | 52 | 52 | 52 | 52 | 52 | 52 | 52 | 52 | 52 | 56 | **0** | **0** |
| no prose at all | 7 | 7 | 7 | 7 | 7 | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| an all-caps run-in fused to the prose under it | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 24 | **2** | 2 |
| a bare one-word line | 1 | 2 | 9 | **1** | 1 | 1 | 1 | 1 | 1 | **0** | **0** | **0** |
| a URL broken at a line end | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| the heading's own words printed again | — | — | — | — | — | — | — | — | — | — | — | 4 |
| headings | 1 293 | 1 483 | — | 1 577 | **1 586** | 1 588 | 1 588 | **1 604** | **1 604** | 1 323 | 1 350 | 1 346 |
| headings that are a **name** | — | — | — | — | — | **859** | 859 | **878** | **878** | 775 | 786 | 1 345 |
| headings that are a **sentence** | — | — | — | — | — | **157** | 157 | **157** | **157** | **0** | **0** | **0** |

**Round 15 counts `##` only, and the reason is the title line.** `headings.py` matches any line starting
`#`, so on the titled run its **1 703** includes the **357** generated `# ` lines; every earlier round's
column came from a set with none of those (`353` of `357` had no leading `# `). Re-counted over `## ` alone
the titled set is **1 346** headings, **1 345** names, **0** sentences — against round 14's **1 350** /
**786** / **0**. The heading count drops by **4**, which is the four chunks below.

**The capitals row moves because the regex moved, not because the chunks did** (round 14). The class was written
for `firefight` + `Machines` + `er` — a capitals run *inside one token* — and its pattern carried spaces, so it
matched any initialism between two lowercase words. Measured over round 14's **357**: **147** matches over
**56** chunks, of which **145** are a **single** word — `by NEIL SCHLAGER written`, `the TV monitor`, `whether KE
is`, `its INS measures` — and the two longer ones are the imprint and a caption in capitals. The glued form
`[a-z]{2,}[A-Z]{2,}[a-z]{1,}` measures **0**, and it is **0** on round 13's set as well. So the class was the
scorecard's, and the pipeline never had it.

### Round 11 — the title leg, and the part opener (`00318`)

The round took **four** steps, each measured over the whole book before the next one was written. The
first was the decisive one and it is not a rule: **the book's sub-titles wrap over two lines in the page's
own text** — p19 `The Birth of Physics in` / `Greece`, p248 `Thermometers and ` / `Thermostats`, p22
`REAL-LIFE` / `APPLICATIONS` — so no single line carries one whole, `classify`'s line test can never see it,
and `join_lines` fuses the pair into the paragraph it was printed on. The **model** reads them: p19
`paragraph_title` at **0.944** and **0.942**, p22 `doc_title` at **0.870** for `REAL-LIFE APPLICATIONS`.
That is why the leg runs on the page's labelled *regions* and not on its lines.

| step | run | chunks changed vs the previous | opens mid-sentence | ends on a word | headings |
| --- | --- | --- | --- | --- | --- |
| r10 | `/tmp/cruncher-00322s-science` | — | 75 | 74 | 1 588 |
| edge promotion, `paragraph_title` only | `/tmp/cruncher-00322r-science` | 15 | 75 | 72 | 1 603 |
| + `doc_title`, both-ends split | `/tmp/cruncher-00322t-science` | 29 | **76** | 59 | 1 618 |
| + the two guards above | `/tmp/cruncher-00322u-science` | **22** | **75** | **58** | **1 611** |
| + the part-opener leg | `/tmp/cruncher-00322v-science` | **25** | 75 | **58** | **1 604** |

- **`promote_edge` / `promote_edges`** (`headings.rs`) — a title at the foot of a paragraph becomes the
  heading under it; a title at the head is the heading over it. A **bounded fixed-point loop** replaces the
  single `find_map`, because one paragraph carries two: 00012's holds `The Place of Physics in the Sciences` at
  its head and `The Birth of Physics in Greece` at its foot, and the first pass promoted only the head.
- **Two guards, both measured as regressions.** The unguarded pass took **76** on `opens mid-sentence` in
  00020 — the case-folded match took `DENSITY AND VOLUME` out of the front of `Density and volume are simple
  topics…`, printing the page's own heading **twice** and leaving `are simple topics…` as the paragraph. The
  guards: a head-position title must leave a **capital** tail behind it, and a sub-title already carried as a
  page heading is filtered out of the reading set. Back to **75**.
- **A byte-offset bug the tests found.** `squeezed` returned a `String` haystack while `find` returned byte
  offsets into it, which align only while every surviving character is one byte. Page 19's paragraph carries an
  em dash, so the heading landed four characters late and the paragraph came back ending on `The B`. Both sides
  are `Vec<char>` now.
- **The part opener** (`00318`) needed a third fact: `display_headings` joins a display line that ends on a
  function word (`AND`, `OF`, `THE`) to the line under it, over `WRAP_WORDS`. p40 prints
  `KINEMATICS AND` / `PARTICLE DYNAMICS` **twice**, and the per-line `collapse_repeats` in `kept_lines` cannot
  reach it because the wrap spans four lines. Measured: **30** all-capital lines end on a function word over
  the book, mixing section names with captions — but a caption carries a terminal mark on its last line, so a
  caption page is not display-only and the join only fires there. Three chunks moved
  (00033, 00147, 00314), each from **four** truncated headings to **one** wrapped name.
- **The gate was missed and is reported as measured.** The plan set `a paragraph ends on a word` **74 → ~35–45**;
  the truth is **58**. The sub-title class is essentially cleared — the named survivors `The Birth of Physics in
  Greece`, `Pressure and the Human Body`, and 00143/00240's are gone, and the truncated bucket moved short **58 →
  46** / long **26 → 22**. What remains is `00015 … Kinematics: How Objects` and `00030 … Conservation of Linear
  Momentum: Rifles and Rockets`, which **the model reads as neither a title nor a sub-title**, and then the page
  seams (`…left and right is still`, `…for measuring`, `…the mass (a property`), which are rounds 12 and 13.

**Rounds 9 and 10 are byte-identical to each other** (`diff -rq` over the 357 chunk files: **0** differences), so
the shape gate costs nothing on this book and is the guard the next one needs. A full round is measured at
**540 s** (user **532.19**, sys **8.51**) over **365** pages, **357** chunks and **147** figures, which is why
the cycle stays whole-book: the reader's three named defects are on pages **73**, **78** and **79**, and a
front-of-book pass would have found none of them.

**The one class that moved the wrong way is measured, and it is mostly the fusion becoming visible.** 32 chunks
regressed on `a paragraph ends on a word` between r5 and r7, and the tails are `Frame of Reference FRAME OF
REFERENCE` (p9), `Density and Volume DENSITY AND VOLUME` (p20) and `INEMATICS AND Kinematics and Dynamics
DYNAMICS` (p12) — the same fused line, now standing as its own paragraph instead of hidden inside a heading.
Round 8's multi-word collapse is the fix for that shape, and it moved **10** chunks and **9** headings without
moving any class count, because each of those chunks already carried another unfinished paragraph.

**The example was measuring a different set than the route.** `examples/furniture.rs` built
`Furniture::from_book` over the *filtered* pages while `for_paged` (`chunk.rs:131`) builds it over **every**
page, so `CONCEPT` survived in the diagnostic and was furniture in the run. The whole book is read now and the
range decides only what is printed.

### Round 12 — the break byte, and the point bound retired (`00320`, second half)

The round's premise was the plan's: a point bound, calibrated against the page's own line leading, because
`FPDFText_GetFontSize` returns **1** on this book. **The measurement retired it before a line was written.**
`crates/extract/examples/gaps.rs` reads the page's characters directly and the fused pair is **not a narrow
gap** — it is a **control byte** the text layer prints where the break falls:

```
page 29, line 16   …it is one<02>third that of a cylinder of equal base and height.
   737  "e"   x 254.12  right 258.08  y 712.22
   738  \u{2}  x 258.13  right 261.18  y 712.22
   739  "t"   x  66.77  right  69.81  y 726.36      <- the next baseline, the column's left edge
```

`--census` over all **365** pages counts the bytes: **4 327** `\x02` and **23 623** `\x0D`, and nothing else.
`--breaks` measures across each one, and the three kinds are read side by side:

| byte | n | median step | same baseline | median jump |
| --- | --- | --- | --- | --- |
| `02` | **4 327** | **12.69 pt** | **8** | **−194.39** |
| `0D` | 23 977 | 0.00 | 23 977 | 0.00 |
| `0A` | 23 977 | 12.72 | 0 | −191.05 |

So `\x02` is a **line break of the same kind as `\n`** — one leading down, back to the left edge — and
`normalise` was throwing it away, which is what fused `one` onto `third`. `engine/text.rs` was changed to
emit `\n` for it, and the whole book was run: **293 of 357** chunks changed, the five fused tokens went to
**0**, tokens **198 297 → 199 273**, single-character **9 119 → 9 132** — no jump toward **942 253** — but
`opens mid-sentence` **75 → 80** and `a paragraph ends on a word` **58 → 64**.

**The reason is measured, and it is not the join rule.** `crates/chunk/examples/splits.rs` sorts every break
against the book's own vocabulary — built the way the page was read *before* the round, because read the new
way `prin` and `ciples` are each tokens and every cell collapses into one:

| cell | n | what is in it |
| --- | --- | --- |
| both halves printed | **922** | `one\|third`, `under\|standing`, `present\|ed`, `com\|posed` |
| head printed, tail not | **615** | `per\|ceptions`, `illus\|trates`, `pop\|ulation` |
| head not, tail printed | **784** | `access\|ing`, `observa\|tions`, `judg\|ment` |
| neither printed | **2 006** | `prin\|ciples`, `compris\|es`, `gen\|eral`, `ele\|phant` |

The cells **overlap**: `under|standing` sits in the same cell as `prin|ciples`, so no test over the book's
vocabulary separates a word boundary from an intra-word break, and the three rules tried over them agree only
on `one`. Read as a newline the byte splits **2 006** words the page printed whole — `perceptions`,
`measurements`, `rollercoaster`, `straightline`, `threedimensional` — and clears **5**. Read as a filler it
fuses **5** and leaves the rest whole. **The trade is 5 against 2 006**, so the byte stays dropped, the run is
**byte-identical to round 11** (`diff -rq`: **0** of **357**), and the five are named: `onethird` ×2,
`wellknown` ×2, `poundsper-square-inch` ×1, on chunks **00022**, **00023**, **00188**, **00199**, **00311**,
which map to pages **29**, **30**, **196**, **207**, **320**.

**What survives of the round is two diagnostics and one corrected premise.** `gaps.rs` names the bytes and
measures across them; `splits.rs` sorts a break against the book's vocabulary; `engine/text.rs`'s module note
carries the measurement beside the rule it justifies; and `seam::Words::prints_token` is the question the
diagnostic asks. The point bound is not built — there is no gap to bound.

### Round 13 — the position was not the fact (`00319`, first half)

The plan carried the **75** mid-sentence openings to the column route's `head && index == 1` fallback as an
*interleaving* — one sentence cut in half on the page. The measurement says otherwise, and the fallback is still
the owner, but for a different reason.

**`furniture.rs` was reading less than the route.** It called `read::read` and ran only `layout::apply`, while
`derive_pages` runs `folios`, `indents` and `columns` over the same evidence, so the example printed `0 columns`
on pages 9, 41, 78 and 79 and the file's claim that "the column count read 0 on pages 9 and 41" came from a
diagnostic the route does not share. With the route's own derivations applied (`crates/chunk/examples/furniture.rs`):
**333 of 365** pages carry **2** columns and **32** carry **0**; pages **9** (62 lines), **41** (66), **78** (93)
and **79** (92) all carry **2**.

**So `head` is true on almost the whole book, and the fallback fires on almost the whole book.** `head` is
`page.columns.len() >= 2` (`chunk.rs:322`), and the guard `head && index == 1` pops the page's **first kept line**
into a heading joined with the second. On an ordinary body page those two lines are consecutive lines of one
wrapped sentence in one column. Page 23 keeps:

```
    The character of Salviati argued for Galileo's
    ideas and Simplicio for those of Aristotle, while
    the genial Sagredo sat by and made occasional
```

one sentence, one column, consecutive lines — and the fallback printed
`## The character of Salviati argued for Galileo's ideas and Simplicio for those of Aristotle, while` over the
prose below it. **20** of the **75** openings had a heading above them that opened lowercase and **55** that
opened upper case; **197** headings book-wide run past 70 characters carrying no internal mark, and **69** of
those sit on a chunk that opens mid-sentence.

**The gate.** The two lines join only when the first is a title: `is_display(first)`, or **two words or fewer**
and `is_title_shape`. The measurement behind the count is the pairs themselves — `Conservation` is **1** word and
**12** characters, `Frame of` is **2** and **9** — against page 23's first line at **6** words and **45**
characters, in a book whose body lines run **40–59** and **87–145**.

**Measured, over all 357:** `opens mid-sentence` **75 → 31**, `headings that are a sentence` **157 → 0**,
`a bare one-word line` **1 → 0**, headings **1 604 → 1 323**, names **878 → 775**, tokens **198 297 → 198 284**
and single-character **9 119** unmoved — so nothing upstream moved and the change is entirely on the chunk side.
Two classes rose, both in the direction the plan named in advance: `a paragraph ends on a word` **58 → 66** and
`an all-caps run-in fused to the prose under it` **5 → 24**. **282** of **357** chunks changed.

**The residual 31 are a different class**, and it is not the fallback: the heading above them is a real display
title — `## ABSOLUTE`, `## WHERE TO LEARN MORE` (which appears on **8** chunks) — and the prose under it is the
previous page's body continuation landing beneath it. **27 of 31** open on a complete sentence. That is the page
seam, `00319`'s second half.

**Two wider readings were measured and are named, not taken:**

| gate | opens mid-sentence | fused run-in | ends on a word |
| --- | --- | --- | --- |
| display, or ≤ 2 words and title-shaped (**taken**) | **31** | 24 | 66 |
| every run-in line | 41 | **5** | 60 |
| run-in capped at four words | 35 | 20 | 64 |

The run-in arm restores the glossary's terms — `ANGLE OF SHEAR: The angle of deformation…` — but puts **10** more
chunks back on a mid-sentence opening, because a definition's first half then becomes the heading over the rest
of it. The glossary's bare term line is round 14's.

### Round 13, second half — the page read column by column, and measured worse

The residual **31** are the interleave the plan named, and the fact is two pages: page 20's **right** column ends
`praise must be qualified. Certainly, Aristotle was` and page 21's **left** column opens `one of the world's
greatest thinkers` — one sentence split by the page, with the stream order putting the tail before the head.

`crates/extract/examples/columns.rs` reads the page's own text layer per column and prints each column's ends, so
the order can be read rather than inferred. `read::read` was then changed to rebuild `page.text` column by
column, and three readings were measured over all 357:

| reading | opens mid-sentence | ends on a word | capitals run inside prose | fused run-in |
| --- | --- | --- | --- | --- |
| the stream order (**taken**, round 13) | **31** | **66** | **56** | **24** |
| column by column, band per character | **17** | 81 | 83 | 41 |
| …and a full-width line kept whole | 23 | 90 | 81 | 41 |

Two defects were found and fixed on the way, and each is a measurement in its own right:

- **The column is taken before the baseline.** A two-column page puts both columns' lines on the same baselines,
  so grouping characters by baseline first merges the columns into one line — `…on Earth, and vice trained on a
  clock, and a signal relays…` — at **90** openings and **280** endings.
- **The band the edge opens, not the nearest edge.** `columns.rs`'s `nearest` cuts a printed line at the midpoint
  between the two edges, so `COORDINATE: A n` came back with the rest of the word in the column beside it.
- **Pdfium's baseline is measured from the bottom**, so sorting on the raw value reads a column upside down —
  page 17 returned `with relativism.”` first and `than a vague source of unease` last.

**And it is still the worse reading.** The band split takes the running head apart: it prints at x **16** on a page
whose first column edge is **67**, so it lands inside the body as `…but ATICS AND DYNAMICS one corner…` and
`…of the funda ND VOLUME mental quality…`, which is what the **83** and **41** are. Keeping the head whole rather
than splitting it costs **6** openings back, so the head's placement is not the lever — the count route's furniture
recognition is, and it reads whole lines.

The reader-visible gate is a wash between the two: `0 / 66 / 31` against `1 / 81 / 17`, and the fusion classes are
**80** against **124**. So the leg is **reverted and recorded**, `page.text` stays the page's own reading, and
`read.rs` / `columns.rs` are back at `6377600e7` byte for byte — the run after the revert is `diff -rq` **0** of
**357** against round 13.

### Round 14 — the title leg's ceiling, and where the 25 come from

The **25** long paragraphs that end on the book's own sub-titles were the title leg's job, and the leg left them
where they were. Four sources were checked, and none of them carries them:

| source | measured | what it gives |
| --- | --- | --- |
| the book's outline | `analysis.json` → `outline` | **0** entries on this book — there is no PDF outline to read |
| the model's title regions | **485** `paragraph_title` / `doc_title` over 365 pages | page 22's `Kinematics: How Objects` is labelled **`text`**, and the page's one `paragraph_title` sits at **0.532** |
| the page's own lines, title case | **1 057** of **23 988** lines | front matter and credits dominate — `Neil Schlager, Editor`, `Printed in the United States of America` — and **1** of the six named sub-titles is found |
| a sub-title on one line | **1** of **6** | `Pressure and the Human Body`, `Thermometers and Thermostats`, `Conservation of Linear Momentum: Rifles and Rockets`, `Steel Bars and Rubber Bands Under Stress` and `The Birth of Physics in Greece` appear on **no** page as one line |

The last row is the reason, and it is the one round 11 already named: **the book's sub-titles wrap**, so no line
carries one whole and a line-level test cannot see any of them. `promote` locates a sub-title **inside a joined
paragraph**, so the missing input is the sub-title string, and on this book the only route that produces one is
the model's regions — whose coverage of these is measured at zero.

So the **25** are **named, not chased**: the title leg's ceiling is the model's coverage, and the residue is the
sub-titles the model labels `text`.

### Round 14, second half — the run-in at the head of a column (`00319`, third)

The **24** fused run-ins had a determinate owner, and it was found by reading one chunk rather than by measuring a
population. Chunk **00168**'s first line is `ENERGY. Thermal and electromagnetic energy are much more readily
recognizable manifestations of energy…` — an all-caps run-in and the prose under it on one line — and it came back
as the chunk's **first paragraph**, not as a heading.

The position is the reason. `headings::classify` takes `head && index == 0` and pushes the line to prose **before**
any run-in arm runs, so on the **333 of 365** two-column pages the run-in at the head of a column never reached the
arms that split it. The guard now lets a run-in through:

```rust
if head && index == 0 && head_run_in(trimmed).is_none() {
    push_prose(&mut blocks, trimmed);
    continue;
}
```

Measured over all **357**: the fused class **24 → 2**, headings **1 323 → 1 350**, names **775 → 786**,
sentence-shaped headings **0** unmoved, endings **66** unmoved, tokens and single-character figures unmoved.
Chunk 00168 now reads `## ENERGY` and its prose below it. `opens mid-sentence` **31 → 34** — the same three are the
page seam the column round measured as needing the count route's furniture recognition first, so the trade is
**22** fusions closed against **3** openings.

The residual **2** are not index-0 cases and are **named, not zeroed**: `00024:7` and `00128:19` are mid-body lines
where the run-in is glued by the page's own text layer — `SPECIFIC GRAVITY AND THE DENSITIES OF PLANETS.` and
`CALCULATING CENTER OF GRAV ITY.`, the latter carrying the inter-character gap the point bound does not reach, and
the first carrying a column-boundary fusion (`the spe` / `ARCHIMEDES’S PRINCIPLE:`).

### Round 14, third — the column leg re-measured on top of the fix, and worse again

The column leg lost in round 13's second half on a **fusion** penalty — the band reading's **81 / 41** against the
stream order's **66 / 24** — and round 14's second half removed **22** of those **24** fusions. So the leg was
re-measured on the new set, over all **357**, reading each column's box with `PdfPageText::inside_rect`:

| reading | opens mid-sentence | ends on a word | capitals run | fused run-in | chunks |
| --- | --- | --- | --- | --- | --- |
| the stream order (**kept**) | **34** | **66** | **0** | **2** | **357** |
| the page read column by column | 45 | 77 | 84 | 4 | 356 |

**It fixed the case it was written for.** Chunk `00013` now *opens* `Certainly, Aristotle was one of the world's
greatest thinkers, who originated a set of formalized realms of study.` — page 20's right column ends
`praise must be qualified. Certainly, Aristotle was` and page 21's left column opens the rest, and the box reading
puts the two halves in one paragraph at the head of the chunk instead of splitting them across the boundary.

**And every reader-visible class is worse**, so the leg stays out. The reason is a page fact, and it is now
printed rather than inferred — `crates/extract/examples/columns.rs` reports every left edge with its line count:

```
== page 31 — 87 printed lines, 17 distinct left edges, 3 carry a tenth
   edge 16.0 — 1 lines      edge 66.7 — the body column
   edge 67.0 — 7 lines      edge 78.7 — 10 lines   (the bullet list)
   edge 79.0 — 10 lines     edge 91.0 — 23 lines
   edge 280.0 — 30 lines    (the right column)
```

**The left column's own lines span three edges**, 66.7 / 78.7 / 91, twelve points apart, so a box that opens at
any of them cuts the heads of the lines below it: `As noted several times` arrives as `ted several times`,
`materials` as `ials`, `Comparing Densities` as `mparing Densities`, `SCIENCE OF EVERYDAY THINGS` as `ENCE OF
EVERYDAY THINGS`. The boxes returned **3 105** characters against the page's own **3 071** — the reading is not
losing text, it is cutting it at the wrong place.

The page's own lines also show *why* the interleave is in the text layer and not in the ordering: page 31 prints
`x 78.7  • Hydrogen: 0.09 kg/mcific gravity of other substances.` — the bullet and the right column's line share a
baseline, and `lines_of` reproduces that because the stream does. So the fact is upstream of every ordering, which
is what the four measurements keep finding.

### Round 15 — the close: the titles, and the gate measured on them

`DATA_CRUNCHER_GENERATE_TITLES=1` over the whole book, on the current binary (`380b86d54`). The run printed
**357 map entries, 357 generated titles, 147 figures travelling, 357 chunks** and **no `!` line at all** — which
is `chunk::shape::stopped` returning empty (`crates/cli/src/commands/chunk.rs:154-158` prints one line per
out-of-shape chunk), so **`NoHeading` and `EmptyBody` fire zero times over all 357**. The previous titled run
printed **five** `! …_untitled.md: no_heading` over pages 361–365; this one prints none, and the chunk set
carries **0** names containing `untitled`.

The seven no-prose chunks are contents and divider pages, and they pass the structural gate rather than
tripping it: each carries its heading lines plus one `![figure](figures/p…-00.png)` line, so the body
`shape::findings` computes — everything after the leading `#` and `*` lines — is non-empty
(`crates/chunk/src/shape.rs:207-215`). `UnresolvedFigure` fires on them and is not in `STRUCTURAL`.

**Temp 0 is not byte-reproducible, re-measured rather than assumed.** The archive held titles from a run of
`2026-12-16T09:17`; the new run's `map.yaml` differs from it on **52** `title:` lines — **26 of 357** entries
named differently — and on nothing else: the page ranges are identical line for line, and the only other
difference is `processed_at`. `titles::title` takes its source from `kept_lines` over the entry's own pages
(`crates/cli/src/titles.rs:60-75`), which round 14's `headings.rs` change does not touch, so the two runs read
the same text and the **26** are the endpoint's own variance.

**The scorecard's new row is mostly the rule, and one of the four is real.** `the heading's own words printed
again` compares the generated title's first two words against the start of a paragraph, and **3** of the **4**
are ordinary prose meeting two common words: `Density and Volume Mass` against `Density and volume are simple
topics`, `When the Temperature Changes` against `When the nozzle is depressed`, `Laws of Gases and Related
Concepts` against a bibliography entry, `Laws of Gases. New York: Arno Press, 1981.` The fourth is the model
naming a chunk after the book's own figure caption, which is also in the body — `00176_A HOT-AIR BALLOON
FLOATS BECAUSE`, whose `# ` line reads `A HOT-AIR BALLOON FLOATS BECAUSE...`, truncated at eight words with the
caption continuing under it.

The running-head class the previous run showed (`# CIENCE OF EVERYDAY THINGS`, the leading `S` lost) does not
reproduce: page 360's text layer prints `SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 367` intact, and
the new run names that entry `00350_Frequency and Wavelength Range` and `00351_Early Observations of
Luminescence`. The furniture drop is holding.

**The close, carried.** `357` mirrored into the entry and **26** stale names removed, `map.yaml` copied, the
**147** figures `diff -rq` identical, `--build-index` **1 built (357 chunks)**, `--verify-archive` verified
against `integrity.json`.

## Still open, in order

- **`doc_title` is taken** — round 11 reads it beside `paragraph_title` (`regions::subtitles`), and it is what
  caught p22's `REAL-LIFE APPLICATIONS` at **0.870**. The reason this file gave for leaving it out was wrong.
- **The column count is measured and it is not zero** — **333 of 365** pages carry **2** columns, and pages 9,
  41, 78 and 79 all carry **2**; the `0` was `furniture.rs` running `layout::apply` alone. `00319`'s first half
  is closed by round 13 (`head && index == 1` gated on the first line being a title, **75 → 31**); its second
  half is the **34** above and reading the page column by column has now been measured **four** times and is
  worse each time — **17 / 81 / 83 / 41**, **23 / 90 / 81 / 41**, and **45 / 77 / 84 / 4** on round 14's set
  against the stream order's **34 / 66 / 0 / 2**. It fixes the case it was written for (`00013` opens
  `Certainly, Aristotle was one of the world's greatest thinkers…`) and cuts the heads of the lines below the box
  edge, because **the left column's own lines span three edges twelve points apart**. The fact is upstream of the
  ordering: page 31 prints the bullet and the right column's line on one baseline.

  **The **34** openings are owned, on the closed set, and the owner is not the seam** (round 15). The named case
  is now visible in the chunk rather than on the page: `00013` carries `…any praise must be qualified.
  Certainly, Aristotle was ically tested for accuracy. Thales's pronouncement did not mean h…` — the fragment the
  next chunk continues sits **mid-paragraph**, fused with the other column's own fragment on the same baseline.
  So `00014` opening `one of the world's greatest thinkers…` has no adjacent half to join, and `seam::continues`
  is right to fire nowhere. Every one of the **34** shows the same shape: the previous chunk ends on a closed
  sentence or on a `![figure]` line, and the next opens on a continuation whose other half is buried inside the
  previous chunk's body. The seam gate is not the defect; the page's lines are interleaved before it.

  **Two more routes measured on top of the close, and both reverted** (round 15).

  *Whole lines assigned to a column* — `columns::joined`, the page's own grouping read column first with a
  blank line between two columns. **`opens mid-sentence` 34 → 21**, and the named case joins: `00014` carries
  `Certainly, Aristotle was one of the world's greatest thinkers, who originated a set of formalized realms of
  study.` The costs are the paragraph breaks. `crates/chunk/src/chunk.rs:346` drops `page.indents` on a
  two-column page (`if page.columns.is_empty() { &page.indents } else { &[] }`), so **333 of 365** pages lose
  their per-column indent marks: the sample check over pages 36–37 goes **18 → 5** paragraphs, and over the
  book the fused run-in **2 → 6**, the bare one-word line **0 → 2**, the sentence-shaped heading **0 → 1** and
  the endings **66 → 67**. Against round 13's box readings (**45 / 77 / 84 / 4**) this is a different
  measurement — `columns_of` assigns each **line** by its own left edge and keeps every character, so nothing
  is cut — and the seam improves, but the reader's sample is the gate and it moves by **13**.

  *A character set back past the run's own edge opens a new line* — one clause in `span_lines`. **Nothing
  moved**: `diff -rq` against the reverted baseline is **0** over all **357**, and the scorecard is identical at
  **34 / 66 / 0 / 7 / 2 / 0 / 1**. The reason is the direction of the jump. The interleave on this book is
  **forward** — the left column at x **67** and the right at **280** arrive left-then-right on one baseline, so
  the x advances and a backward-jump test never fires. Splitting on the edge needs the edges, and using them is
  the reordering above.

  So the owner does not move, and what a follow-up would need is named: per-column indents, because the
  reordering is only acceptable once the paragraph breaks survive it — and `PageText.indents` is `Vec<String>`
  per page, not per line, so it cannot be re-zipped against reordered lines without a redesign.

  **The follow-up was measured and it is worse, and the reason is locating rather than deriving** (round 15).
  `indents.rs` is already column-local — `COLUMN_POINTS = 20.0` reads a line's margin from the lines within
  twenty points of it and `MAX_INDENT_POINTS = 40.0` bounds an indent — so the derivation is not what fails on
  a two-column page. Dropping the `page.columns.is_empty()` guard in `crates/chunk/src/chunk.rs:346` and using
  `&page.indents` on every page gave **34 / 93 / 11 / 7 / 4 / 2** over the **357**: the openings unmoved, and
  the endings **66 → 93**, the bare one-word line **0 → 11**, the fused run-in **2 → 4** and the URL **1 → 2**.
  Reverted; `cargo test -p chunk` **215 passed, 0 failed** after the revert.

  **And the sample route does not take the path the product takes** — the same round. `route_over_a_real_book`
  runs `read::read`, `folios::apply` and `indents::apply` and never `columns::apply`, so `page.columns` is empty
  in both fixtures and the route under test is the **single-column** one, on two pages the book prints as
  two-column. The product takes the other branch on **333 of 365** pages. So the gate's "pages 36–37 reproduce
  the committed sample" is measured on a path **333** of the book does not walk, and the **18** paragraphs are
  the single-column figure — which is also why the reordering above looked so much worse against it.

  **Run on the product's own path, the sample's two pages give `5`, and the measurement is the whole
  gap** (round 15). `columns::apply` added to both fixtures and nothing else — no reordering, so `page.text`
  stays the stream order and `page.columns` becomes non-empty exactly as it does in the run — puts the route on
  the branch **333** of **365** pages walk, and `the_route_breaks_the_pages_where_the_book_indents` fails at
  `left: 5, right: 18`. The three figures are therefore the committed sample's **12**, the single-column
  route's **18** and the product's own **5**, and the gate's sample is the first of them while the tests assert
  the second.

  **The two readings do not agree, and that is where the paragraphs go.** `indents::apply` marks from
  `PageLines`, which `read::read` fills with `span_lines` — character baselines split on every size or bold
  change, **109** on page 39 against the **68** `FPDFText_GetBoundedText` prints — while the chunk classifies
  `page.text`, the bounded reading. On pages 36–37 the fragments still locate and the indents give **18**
  against **5**; over the whole book the same fragments give **93** endings against **66**. So the guard in
  `chunk.rs:346` is right for most pages and wrong for these, and the fix is not a better fragment rule but
  one reading: the marks have to come from the lines the chunk classifies.

  **Filed as `00323`, and re-scoped on the day it was filed.** Chunk `00041` is **page 48**, which carries
  **24** fragments — the body's paragraph starts and the reference list's own one-line entries — and the run
  produced **25** blocks, so the marks land and most are right. The extra ones end mid-thought because the
  page's **text** is the fused reading: page 48's line 1 is `Momentum The same principle applies if one were`,
  the running head and the body's first line on one baseline.

  **And the split between the readings is the other way from what `00321` recorded.** The bounded reading —
  **91** printed lines on page 36 — is the clean one, one line per visual line; the span reading — **105** on
  page 36, **109** on page 38 — is the fused one, and it is the one `indents::apply` marks from, because
  `PageLines` is where the left edges live. The marks come from the fused reading and are placed into the clean
  one. `00323` carries the measurement and the gate.

  **Built and run four ways, and the baseline wins every column.** The guard in `chunk.rs:346` on or off, and
  the break placed by byte offset in the joined stretch or at the head of a printed line (`groups_of`;
  `breaks_in` and `insert_breaks` removed, six tests replaced by four, `cargo test -p chunk` **211**, clippy
  clean): **34 / 66 / 7 / 0 / 2 / 1** today, **34 / 68 / 7 / 0 / 2 / 3** at line boundaries with the guard on,
  **34 / 93 / 7 / 11 / 4 / 2** with it off, **34 / 92 / 7 / 2 / 4 / 25** with it off at line boundaries. All
  three reverted; `cargo test -p chunk` **215 passed, 0 failed** and `git status --short` **0**.

  The reason is the guard itself: on a two-column page it hands `paragraphs` no fragments, so **333 of 365**
  pages carry none under either placement and the placement rule only moves the pages that do. Supplying the
  marks splits the page whatever the placement, and at line boundaries the URL class goes **1 → 25** because a
  reference list's one-line entries each open a group and every `<http://…` is then cut at a line head. So
  `00323`'s premise is wrong as filed, and the file says so.
- **The capitals run is the scorecard's, not the pipeline's** — **147** matches over **56** chunks, **145** of them
  a single word between two lowercase words (`by NEIL SCHLAGER written`, `the TV monitor`, `whether KE is`), and
  the glued form the class was written for measures **0**.
- **The glossary's term line is closed, and what is left of it is the page's own text layer** — round 13 left
  `ANGLE OF SHEAR: The angle of deformation…` as a paragraph opening on the run-in and the **24** fused run-ins as
  that class; round 14's second half took the **24** to **2** by letting a run-in through the `head && index == 0`
  position guard, so the term line is now `## ANGLE OF SHEAR` over its definition. The residual **2** are
  mid-body lines glued by the text layer itself — `SPECIFIC GRAVITY AND THE DENSITIES OF PLANETS.` and
  `CALCULATING CENTER OF GRAV ITY.` — and are named above. Two wider gates were measured in round 13 and are worse
  on `opens mid-sentence` (**41**, **35**), so the reading is named rather than taken.
- **A heading that is a sentence has a class now, and it is the largest one left** (`headings.py`, over the
  round-10 set): **157** of **1 588** headings open lowercase, against **859** that are a name, **61** that
  close on a terminal mark and **284** that run past eight words. `is_title_shape` gates the sub-title branch
  on the shape — a title opens upper case and carries no terminal mark — and moved **2** headings (both
  captions: `A "New" Form of Matter?`, `Light: Waves or Particles?`). The **157** did not move because none of
  them arrive through that branch: they are the page seam promoting a body continuation, which `blocks_of`
  measures directly — page 78 keeps one line, `acceleration must have an inverse relationship. This can be
  illustrated by performing a simple`, and page 10 keeps `trate the ways that frame of reference affects
  perceptions.` The two are the text layer's own fusion, upstream of any layout detector.
- **The sub-titles the model labels `text` have no source** — round 14 measures every candidate: the outline is
  **0**, the model's **485** title regions do not carry them, a title-case test over the page's lines gives
  **1 057** candidates of which **1** is one of the six named, and **5** of the **6** appear on no page as one
  line because they **wrap**. `promote` needs the string and nothing produces it, so the **25** stay.
- **The **74** unfinished paragraphs are measured into three kinds, and only one of them is a cut**
  (`00000`'s imprint lines, **3**; under 200 characters, **56**; over, **25**). **None** is a paragraph
  followed by a lowercase-opening one — **0** over the whole book — and **0** end on a capitals word, so the
  class is not the page seam at all. The **25** long ones end on the book's own sub-titles carried in the
  prose — `The Birth of Physics in Greece` (00012), `Kinematics: How Objects` (00015),
  `Conservation of Linear Momentum: Rifles and Rockets` (00030), `Pressure and the Human Body` (00137),
  `Steel Bars and Rubber Bands Under Stress` (00143), `Thermometers and Thermostats` (00240) — which is
  `headings::promote`'s job and the title leg's, not the seam's.
- **The two low-confidence readings are named, not hidden** — `aside_text` 0.575 and page 11's overlapping
  `image` pair are the model's own uncertainty and a threshold has to be chosen rather than assumed.
- **`segments()`**, approved and not started — `read::span_lines` reconstructs a line from character
  baselines and splits it on every size or bold change, so page 39 carries **109** span lines against the
  **68** `FPDFText_GetBoundedText` prints, and `…real val` / `ues.` arrive as two lines. `pdfium-render`
  0.9.7 already exposes `PdfPageText::segments()` with `FPDFText_GetRect`.
- **`00320`'s second half is measured and closed, and the point bound is retired** — the fusions are a
  **control byte**, not a narrow gap, and the byte is a line break the book cannot adjudicate: **4 327** of them
  over **365** pages, sorted into **922 / 615 / 784 / 2 006** against the book's own vocabulary, with the cells
  overlapping. Read as a newline it clears **5** tokens and splits **2 006** words; read as a filler it fuses
  **5** and leaves the rest whole, so it stays a filler and the five are named. `FPDFText_GetFontSize` returning
  **1** is still true and still means an `em` bound is not a unit — at `0.16 em` the bound was **0.16 pt** and
  every character separated (tokens **196 461 → 942 253**, single-character **7 724 → 894 988**) — but there is
  no gap left to bound. The reader's three named shapes are a different population and stay open:
  `EARTH , GRAV ITY` and `TERM INAL VELOC ITY` are inter-character gaps, and
  `GRAVITY AND … GRAVITATION` is a page-head edge fact, `00319`'s.
- **The generated titles run two section names together, and the figure is `32`** (round 15). Measured over the
  **357** titles the close produced: **0** open lowercase, **7** end on a terminal mark (**3** of them `...`,
  truncated at the caption — `A HOT-AIR BALLOON FLOATS BECAUSE...`), **14** run past eight words, **5** repeat a
  title another entry took. A crude test — a title containing more than one of the chunk's own `##` headings —
  gives **79**, and most of those are well-formed (`Introduction and General Concepts`, `Relativity and its
  implications`), so it overcounts. Counting a title that prints **two of the chunk's own headings back to back**
  with nothing between them gives **32**: `General Concepts Frame of Reference Kinematics and Dynamics`,
  `Coordinates and Axes The Triple Point`, `Kinematics and Particle Dynamics Momentum Centripetal Force`.
  `titles::source_of` keeps the book's own headings in the request because a heading is the best name a page has
  (`crates/cli/src/titles.rs:56-75`), and on a page that prints several run-ins the model names two of them at
  once. The three `...` titles are `MAX_TOKENS = 48` meeting a caption longer than eight words.

## Verification

- `cargo test -p ocr` — **18 passed, 0 failed**, 1 ignored (the fixture run).
- `cargo test -p chunk` — **215 passed, 0 failed**, up from **214** at round 13 by
  `a_run_in_at_the_head_of_a_column_is_the_heading_under_it`. The twelve added:
  a sub-title at the foot of a paragraph becomes the heading under it; at the head it is the heading over it;
  a common word between two prose runs is not promoted; a sub-title inside a sentence is not promoted; a
  paragraph carrying two sub-titles is split at both ends; a wrapped section name is one heading; a section name
  printed twice is one heading; a part opener keeps one heading per name; a wrapped sub-title at either end is
  promoted through the page; a heading the page already carries is not promoted twice; a run-in at the head of a
  column is the heading over the prose under it.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at the `crates/` root and at `ui/`.
- The three pages above, read from the book, with the coordinates printed rather than asserted.
- **The sample check, run for real** (`route_over_a_real_book`, `-- --ignored`, Pdfium bound) — **6 passed,
  0 failed**. Its six tests are `#[ignore]`, so `cargo test --workspace` skipped every one of them in every round
  up to this one; the paragraph figure had therefore never been re-measured. It is **18**, not **19**, and the
  cause is `cf6616fdf`'s `last_prose` fix rather than a lost break: page 36 ends `…Likewise, throughout the
  universe, there is` and page 37 opens `always the same number of negative and positive electrical charges`, one
  sentence, now one block. Bisected over the whole tree — **19** at `5d26fcab0`, **18** at `cf6616fdf` and at
  every commit after it, round 14's included — and neither of that commit's two new arms reproduces it on its own
  or together. **4** headings, the book's own four sub-titles, the part line, no `*Source:`, no printed folios in
  the chunk, and the whole-book sequence at **0** for `PAGE BREAK` and `Unstructured`.
- **Round 10, whole book:** **357** chunks, **1 588** headings, scorecard **75 / 74 / 52 / 7 / 5 / 1 / 1**, and
  `diff -rq` against round 9 returns **0** differences.
- **Round 11, whole book:** **357** chunks, **1 604** headings, scorecard **75 / 58 / 52 / 7 / 5 / 1 / 1**,
  **25** chunks changed against round 10, carried into the archive entry (`357` written, `357` kept their title),
  `integrity.json` refreshed (**25** digests), `--build-index` rebuilt (**357** chunks), `--verify-archive`
  verified.
- **Round 12, whole book, twice.** The `\x02`-as-a-newline run: **357** chunks, **1 607** headings, scorecard
  **80 / 64 / 53 / 7 / 5 / 1 / 1**, **293** chunks changed, tokens **199 273**, single-character **9 132**, the
  five fused tokens at **0**. The reverted run: **357** chunks, **1 604** headings, scorecard **75 / 58 / 52 / 7 /
  5 / 1 / 1**, tokens **198 297**, single-character **9 119**, and `diff -rq` against round 11 returns **0**
  differences. `cargo test --workspace` — **46** suites, **0** failures; `cargo clippy --locked --workspace
  --all-targets -- -D warnings` clean at both roots.

- **Round 13, whole book.** **357** chunks, **1 323** headings, scorecard **31 / 66 / 56 / 7 / 24 / 0 / 1**,
  tokens **198 284**, single-character **9 119**, `headings.py` — **775** names, **0** sentences.
  `cargo test --workspace` — **0** failures across every suite; clippy clean at both roots. Carried into the
  archive entry: **357** written, **357** kept their title, **0** without a counterpart; `integrity.json`
  refreshed (**282** digests, **282** mismatched before, **0** after) and `--verify-archive` verified.

- **Round 13, second half — the column leg, three runs.** `cargo test --workspace` — **46** suites, **0**
  failures; clippy clean at both roots. The band reading: **357** chunks, scorecard **17 / 81 / 83 / 41 / 7 / 4 /
  1**. The full-width variant: **357**, **23 / 90 / 81 / 41 / 6 / 4 / 4**. Both reverted; the run after the revert
  is **357** chunks and `diff -rq` **0** of **357** against round 13.

- **Round 14, second half — the run-in at the head of a column, whole book.** **357** chunks, **1 350** headings,
  scorecard **34 / 66 / 56 / 7 / 2 / 0 / 1**, `headings.py` — **786** names, **0** sentences, **1** closing on a
  terminal mark, **8** past eight words. `cargo test --workspace` — **712** passed, **0** failed, **48** ignored;
  `cargo test -p chunk` **215**. Clippy clean at both roots. Carried into the archive entry: **357** written,
  **357** kept their title, **0** without a counterpart; `integrity.json` refreshed (**25** digests, **25**
  mismatched before, **0** after) and `--verify-archive` verified. **0** chunks carry a `*Source:*` line; **353** of
  **357** have no leading `# ` because `DATA_CRUNCHER_GENERATE_TITLES` is off — the close is round 15's.

- **Round 14, third — the column leg re-measured, and the scorecard's own class closed.** The column reading:
  **356** chunks, scorecard **45 / 77 / 84 / 6 / 5 / 4 / 1**, tokens **199 120**, single-character **9 373**;
  reverted, and the run after the revert is `git status --short` **0**. `crates/extract/examples/columns.rs` now
  prints every left edge with its line count and the boxes' character total against the page's own, which is where
  page 31's three edges (**66.7 / 78.7 / 91**) and the **3 105** against **3 071** come from. The capitals class:
  **147** matches over **56** chunks, **145** a single word, and the glued form **0** — so the scorecard's pattern
  lost its spaces and the class is **0** on round 13's set too.

- **Round 15, the close — titled, whole book, `DATA_CRUNCHER_GENERATE_TITLES=1`.** **357** map entries,
  **357** generated titles, **147** figures travelling, **357** chunks, and **no `!` line** — `shape::stopped`
  empty over all **357**, so `NoHeading` and `EmptyBody` fire **zero** times. **0** names contain `untitled`;
  **357 of 357** carry a leading `# `. Scorecard **34 / 66 / 0 / 7 / 2 / 0 / 1 / 4**; `headings.py` over `## `
  alone **1 346** headings, **1 345** names, **0** sentences. Temp 0 re-measured: **26 of 357** titles differ
  from the `2026-12-16` run's, and the page ranges are identical — the only other difference is `processed_at`.
  Carried: **357** mirrored, **26** stale names removed, `map.yaml` copied, **147** figures `diff -rq` identical,
  `--build-index` **1 built (357 chunks)**, `--verify-archive` verified against `integrity.json`.

- **Round 15, the two column routes after the close — both reverted, both measured.** `cargo test -p extract`
  **253 passed, 0 failed** with the reordering in place and **253** after the revert; clippy clean on `extract`.
  The reordering (`columns::joined`): **357** chunks, scorecard **21 / 67 / 0 / 7 / 6 / 2 / 1**, `##` headings
  **1 367** / **1 364** names / **1** sentence, and the sample check **5 passed, 1 failed** — `left: 5,
  right: 18`, the paragraph figure. The backward-jump clause in `span_lines`: **357** chunks, **34 / 66 / 0 / 7 /
  2 / 0 / 1**, and `diff -rq` against the rebuilt baseline **0** over every chunk. The sample check with the
  tree reverted: **6 passed, 0 failed** in **79.85 s**. The indents on every page: **357** chunks, **34 / 93 /
  11 / 7 / 4 / 2**, reverted, `cargo test -p chunk` **215 passed, 0 failed**. The sample route on the product's
  own path — `columns::apply` added to both fixtures, nothing else — **5 passed, 1 failed**, `left: 5,
  right: 18`, in **67.51 s**.

- **The one combination neither half was measured in — the reordering *and* the marks together — and it is worse.**
  Both reverted routes point at it: `columns::joined` fixes the interleave and costs the paragraph marks, and
  dropping the guard in `chunk.rs:346` supplies the marks and splits the page. Built together, over the **357**:
  **34 → 21** openings, but **66 → 93** endings, **0 → 2** bare one-word, **2 → 9** fused run-in, **1 → 2** broken
  URL, and the sentence-shaped heading **0 → 1** (`00015_untitled.md: and GALILEO`), with `headings.py` at
  **1 374** headings over **357** chunks and **57** past eight words. **353** `no_heading` lines, which is the
  untitled run's own — the titled close fires **0**. Reverted; `cargo test --workspace` **712 passed, 0 failed**,
  clippy clean at both roots, tree at `0`. So the reordering buys the one class it was built for and pays for it
  in every other, and the two halves do not compose.

- **The plan's five rounds have all landed, and the residue is filed.** Round 11 (the title leg and the part
  openers), round 12 (the break byte, `00320`'s second half, the point bound retired — **5** named fusions, no gap
  to bound), round 13 in both halves (the position was not the fact; the page read column by column, worse),
  round 14 in three parts (the title leg's ceiling and where the **25** come from; the run-in at the head of a
  column; the column leg re-measured on top of the fix) and round 15 (the close, titled, and the gate measured on
  it). Every leg was built, run over the **357**, scored and either kept or reverted, and the baseline wins every
  column. What is left is not a route: **`00323`** owns the two readings the paragraph marks come from and are
  placed into, and **`00324`** owns the wrapped sub-title, measured — **877** joined-pair candidates against
  **1 090** single, **4 of 6** named sub-titles reachable, and the pair join does not isolate them from two titles
  beside each other.

## Notes

- Related: `00321` (the page's head is the leading run of display lines), `00320` (a fused word has two
  roots), `00319` (a column is not a split word), `00318` (the part opener), `00288` (the chunking route).
## Completed 2026-12-17 — moved to `02_Done/`

The five rounds landed and every leg was built, run over the **357** and scored; the baseline won every column,
which is the measurement the later rounds are held against (`00322`'s four combinations: **34 / 66 / 7 / 0 / 2 /
1**). What it leaves behind is carried forward rather than closed out:

- **`regions::without`** drops the page's furniture by position, and `00326`'s round 3½ widened it by one label —
  `ROUTER_FURNITURE` adds `header`, because a running head is never body. The two sets differ by a question and
  not by an inconsistency, and both are written down beside the code.
- **`regions::titles` / `subtitles`** carry the model's own labels, and `00326`'s router reads them to decide
  which pages need the vision leg. The measurement that put `paragraph_title` *out* of the resolving set is
  `00358`: the model labels a photo caption as a heading on the one page the reader read.
- **`00327`** stays open — the layout model feeds neither routing rule — and is the task this one's labels would
  have to grow into.

Verified by `cargo test --workspace` (**761 passed, 0 failed**), clippy at both roots, and `crunch
--verify-archive` on the reference entry.
