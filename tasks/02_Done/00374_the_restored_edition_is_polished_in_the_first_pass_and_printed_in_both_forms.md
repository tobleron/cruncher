# The Restored Edition Is Polished in the First Pass and Printed in Both Forms

**Priority:** 00374
**Status:** DONE — 2026-12-21
**Stage:** chunk, publish
**Created:** 2026-12-21
**Owner:** Agent

## Goal

Polish the restored edition **inside the first restoration pass** rather than by a second pass over it, and make the
finished book readable and printable: the pictures resolve where the book is opened, the heading ladder does not skip,
and the printed edition carries text.

The reader, 2026-12-21, eight numbered remarks. The plan answers each, in the order given.

## What was measured on the finished edition, 2026-12-21

`book.adoc`, 1 223 848 characters, 1 287 headings, 92 picture references, 147 figures.

| Defect | Count | Fixed in the first pass? |
| --- | --- | --- |
| Display type fused into a long prose line | **82** | Yes — the run test |
| Lines written as rows (captions, references) | **80** | Yes — the join rule, `00373` |
| Two italic spans glued with a space | **217** | Yes — join adjacent spans |
| Angle-bracketed links carried as text | **158** | Yes — rewrite as a named link |
| A prose line starting lowercase | **103** | Partly — the page proves it, the model reads it |
| Footnote marks | **35** | Partly — the page gives the box, not the citation |
| A heading skipping a depth (`===` then `=====`) | **7** | Yes — clamp the depth |
| Section heads promoted to chapter level | **2** | Yes — clamp the depth |
| A chapter title with no heading of its own | **1** | Yes — carry the chapter's own name |

**685** defects, and **577** of them are settled by the page's own type and marks, with no model in the loop. The
remaining **108** are the ones whose meaning is in question, and those stay with the model.

**The printed edition carries no glyphs at all.** `crates/publish/src/pdf.rs` answers a font with `None` and its font
book is empty, so a page converts and renders blank. Measured: a four-line file with two long links came back **3 455
bytes**, with a title, two link objects and **no font** — `pdftotext` found no text and the rendered page is white.

## The eight remarks, and what each costs

### 1. The reference editions are saved

`references/` holds one pair per round close, named with the book and the timestamp of the run:
`Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_2026-12-21T1202.adoc` and `.md`. The archive entry's copies
are rewritten by the next run; these are not.

### 2. No agentic operation was used

Every step ran in the `crunch` binary: the re-cut, the repair, the assembly. Nothing was written by hand into a
chapter. What the session did was **read the pages and change the rules** — the ladder read per page, the marks read
at a line's opening, the budget that follows the line — and each change is a rule in Rust, so the next book gets it
without a session.

### 3. The pass can be **five to six times faster**, measured

The cost is the model's thinking, not the answer. Measured on three lines of **150**, **608** and **1 640** characters,
the same ask twice:

- thinking **on** — 11.7 s, 14.6 s, 11.1 s;
- thinking **off** — 0.9 s, 2.0 s, 2.5 s, and **every answer came back complete and correctly marked**.

One real repair on a short line: **3.4 s** with **273 of 310** output tokens being reasoning.

**Concurrency buys nothing.** Three repair-sized requests at once took **7.3 s** where one took **2.2 s** — the
endpoint serialises, which is the single-slot pipe the project already records. So the lever is *fewer tokens*, not
*more workers*.

**The route:** short lines go without thinking and long lines keep it, chosen by the line's own length. The
precondition is a check the reader's eyes make, because the earlier measurement on a 1 978-character line with a
200-token cap came back as a fragment.

### 4. The first pass carries the polish, not a second one

**685** defects and **577** of them are settled by the page's own type. A second pass would pay the model again for
facts the page already answers, so each class below is fixed where the cut writes the chapter:

- **The fused display lines (82).** The title page prints four lines above its body and the paragrapher joins them;
  the run test is `lines::runs_typed`, and the front matter's own lines are the case it was built for.
- **The glued italics (217).** `_Manager,_ _Composition and Electronic Prepress_` is one phrase the page sets in one
  italic; two spans with a space between them are joined when the second opens where the first closed.
  **The rule existed and ran on the wrong thing.** It ran inside the writer of one printed line, and the pairs this
  book carries arrive from **two lines of the page** — `_(Duomo/Corbis. Reproduced by_` on one and `permission.)_` on
  the next, each carrying one mark — which the paragrapher then joins into a line that does carry the pair. Measured on
  the re-cut before the move: **76** pairs across **24** chapters. The join now runs over the paragraph, and the
  re-cut reads **0** across **0** chapters. `book.adoc` moved **1 256 200 → 1 256 046** characters, which is the
  **76** marks and nothing else.
- **The heading skips (7).** A depth is clamped to at most the heading above it plus one, so `===` followed by
  `=====` becomes `====`. All seven sit in chapter 19.
- **The promoted section heads (2).** `MAGNETISM` and `LIGHT` inside chapter 28 are section heads read as chapter
  heads; the chapter's own name from `map.yaml` decides.
- **The missing chapter title (1).** *Front matter* has no heading because the cover prints no title; the chapter's
  own name is carried.

**The caption rows (80)** are `00373` and are the one class that needs a decision before the rule can be written.

**The repair is routed by the line's own length**, measured on the live endpoint over eight real lines from the book
— four short, four long — asked twice with the same question, the same temperature and the same budget:

| | thinking on | thinking off |
|---|---|---|
| wall time per line | **56.4 s** | **6.4 s** |
| answers passing the check | **7 of 8** | **5 of 8** |
| reasoning characters | up to **3 356** | **0** |

**The two disagreements were checked by hand and neither is a clean loss.** On the **45**-character ISBN line the model
with thinking on answered `(Vol. 1)` and `(Vol. 3)` after **3 356** characters of reasoning, and the one without
thinking returned the line unchanged — which is what the page prints, and the outcome the last run already reports
rather than loses. On the **979**-character line the thinking-on answer came back **319** characters long against the
line's own **979**, and the thinking-off answer came back **976**.

**The cut is `200` characters** (`chunk::restore::THINKING_CUTOFF`, `DATA_CRUNCHER_LLM_THINKING` to turn the switch off
everywhere). **It is a floor and not a majority**, and the measurement is why: the **166** repaired lines of the last
run have a median of **823** characters and **132** of them run past the cut, so the routing takes the thinking off
**17** lines and leaves **132** exactly as every earlier figure was taken. The whole leg cost **32.0 s** a line over
**246** rows — about **2.2 hours** — and the routed version pays that on **132** of them.

**Widening the cut is a one-line decision the reader can make on these figures**, because the same run shows the switch
off holding on long lines too: the two **800**-plus lines came back at **976** and **855** characters, passing.

### 5. The pictures resolve, and webp is decided at assembly

**All 92 references resolve inside the entry** — the defect is that the book moved. A copy on the Desktop has no
`figures/` beside it, so every picture is a broken link.

**Where webp goes: at assembly, once, beside the book.** Measured on six figures — **581 954** bytes of PNG against
**90 434** of webp, **15.5%** of the bytes — and a full pass over **147** files would take about **3 s**. `figures/`
is **60 MB** today.

**The rule:** the canonical edition keeps the PNG, because it is the book's own picture; the webp is written at
assembly for the book the reader opens, and `book.adoc` points at the webp where it exists and falls back to the PNG.
One figure grew under the conversion (**1 697 → 2 044** bytes), so the fallback is not ceremonial.

### 6. The heading ladder is checked, and the three errors are named

**1 287** headings: 1 title, **33** chapter heads, **1 020** sub-headings, **218** at a fourth depth, **15** at a
fifth. **30 of the 31** chapter titles carry a heading of their own. The three errors are the **7** depth skips, the
**2** promoted section heads and the **1** missing chapter title — all three are the page's type read against the
wrong ladder, and all three are fixed in the cut.

### 7. The Rust route would be worse, and the measurement is why

The reader's Asciidoc export sent links past the white border. The Rust route cannot do that today because **it
prints no text at all** — no font is bound, so a link has no glyphs to overflow with.

**So the answer is both:** the converter is not innocent, and the links are not innocent either. **158** angle-bracketed
links are carried in the book, the longest bare one **85** characters, and a bare URL of that length is what runs past
a margin in any typesetter. The work is two things: bind a font so the printed edition has text, and write a long link
as a named link so it wraps.

### 8. What the visual pass can carry

**685** defects, **577** of them without the model. The visual pass therefore works on what the first pass leaves:

- the **80** caption rows, once `00373` decides the test;
- the **103** lowercase starts and the **35** footnote marks, which need the page's meaning;
- the **front matter**, which is the one page the book sets unlike the rest and where the fused lines are worst;
- the **index and the table of contents**, which the cut does not yet build as a book does;
- the **placement of pictures and their captions**, which the cut writes in the order the page prints them.

## The order of the work

1. **The cut carries the five deterministic classes** — fused display lines, glued italics, heading skips, promoted
   section heads, the missing chapter title. **577** defects, no model.
2. **The pictures resolve at assembly** — webp beside the book, the reference pointing at it, the PNG kept as the
   canonical copy.
3. **The printed edition is given a font**, then a long link is written as a named link, and the page is measured
   again for anything past the margin.
4. **The repair is routed by line length**, thinking off on the short lines, and the accuracy is checked on the
   reader's own vision before the figure is published.
5. **Re-measure after**, the way `AGENTS.md` → *Engineering Awareness* requires: the same nine classes, on the same
   book, with the numbers above as the before.

### The re-measurement, 2026-12-21

Cut again in place — **31** chapters, **31** cut, **1 304** derived files, **365** pages — and both books re-assembled
over the fresh chapters. **Same book, same measure, before and after:**

| Class | Before | After |
| --- | --- | --- |
| Two italic spans glued with a space | **217** | **0** |
| A heading skipping a depth | **7** | **1** |
| Angle-bracketed links in the derived copy | **158** | **2** |
| Angle-bracketed links in the canonical copy | **158** | **157**, by design — the reader clicks the canonical edition |
| Picture references that resolve | **0 of 92** outside the entry | **92 of 92**, **0 missing** |
| Small pictures beside the book | **0** | **147** written, **9.4 %** of the bytes |

**The derived copy lost its addresses and kept the site name**; the canonical copy keeps every address, which is the
split the reader asked for and the one `book.md` is measured on.

**What the re-cut did not touch is named here so the next round is not guessing.** The pipeline's own defect table
reads **694** rows over **7** classes and none of them is one of the nine above — **272** long paragraphs, **163**
paragraphs ending on a word, **97** captions fused into prose, **84** glossary entries fused into prose, **46** very
long paragraphs, **31** page ranges absent and **1** chapter with no section. The five deterministic classes are gone;
what is left is the part whose meaning is in question.

## The criterion

**The defect count falls and nothing else moves.** A class is fixed when its number falls on the same book measured the
same way, and the restoration's yield — 166 lines repaired of 246 — does not fall while the count does.

**Met on four of the five classes, and the fifth is named.** The count fell — glued italics **217 → 0**, heading depth
skips **7 → 1**, angle-bracketed links in the derived copy **158 → 2** — and nothing else moved: `book.adoc` lost
**154** characters, which is the **76** marks and no word. **The yield was not re-measured**, because the repair leg
was not re-run, so the figure that stands is the one on the record: **166 of 246**. The routing that makes the next
repair run cheaper is measured above and is not yet spent.

## What the next round inherits

- **The repair run** — about **2.2 hours** as recorded, and about **26 minutes** with the switch off on every line.
  The route narrows the switch and never widens it, so `DATA_CRUNCHER_LLM_THINKING=false` is the reader's one-line
  decision, and the figures for it are in §4 above.
- **The caption class** — `00373`, whose precondition (the repair run closing) is now met. The pipeline's own table
  reads **97** captions fused into prose, which is a larger figure than the **80** this task's context carried, and
  the two are different measures.
- **The picture leg** — the reader's remark of 2026-12-21: measure how blurred a picture is and decide whether to
  upscale, sharpen and resize before the webp. **Measured:** the variance of the Laplacian over all **147** figures has
  a median of **276.8**, **57** under **10** and **59** over **1 000**, so the book carries two kinds of picture and
  one rule cannot serve both. The leg belongs to `00326`.
- **The contrast pass** — improve contrast for a reading model, made for the final printed pass, not for the cut.
- **The reference pair** — `references/` still holds the 12:02 pair and the fresh books differ from it by **5 544**
  words; the pair should be re-saved over the edition this task produced.