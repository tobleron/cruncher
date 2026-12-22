# The Visual Sweep Records Every Defect, and Each Is Checked Off

**Priority:** 00331
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`. 2026-12-19, mid-way. **12** boxes closed and **259** open over the **363** chunks;
**remaining:** the pages not read yet, each adding boxes here, and the two boxes with no owner.
**Stage:** editorial
**Created:** 2026-12-17
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

Read every chunk against the page it came from, write **every** problem down as a checkbox in this file, and then
solve them one at a time against those checkboxes — so the list is fixed before anything is fixed, and a fix is
only done when its box is ticked with a measured figure beside it.

## Context

The reader, 2026-12-17, after reading four chunks and the contents page: *"The chunks mostly look good but still
has problems, needs a visual sweep from your side to record problems again. TOC is still not formatted properly by
the way. … Can you create a task in which you will record all problems you determine from the next visual sweep
and then we solve the problems one by one in that task by checking on the checkboxes?"*

This follows the reader's earlier finding that **7 of the 163** chunks the triage put in `tmp_good_chunks/` each
carried a real defect (`00015`, `00058`, `00164`, `00265`, `00294`, `00320`, `00358`). So the `good` predicate is
not the bar the reader uses, and a round aimed at the predicate's output is aimed at the wrong set.

**Why a visual sweep and not the triage alone.** `defects.tsv` counts what a rule can see inside a chunk's own
text. Four of the five pages below carry a defect that **no in-chunk rule can see**, because the defect is the
relationship between the page and the chunk: a heading the page prints at a size the chunk flattens, a running
head the chunk keeps as body, a line that is on the *previous* page, a display title that ends up at the bottom.

**The standard every fix is judged by** is the reader's decision 4 — *"the fully restored chunks … organized in a
way that when they are aggregated we can easily transform into a perfectly restored pdf"* — so a fix is right when
**aggregating the chunks reproduces the page**, not when the chunk reads better on its own.

**The instrument.** `crunch --chunk` over the reference book (`input/Science of Everyday Things - Volume 2 - Real-Life
Physics.pdf`, **365** pages, **363** chunks), the entry at
`archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/`, and pages rendered with
`pdftoppm -r 110` into a scratch directory so the page and the chunk are read side by side.

**Where the sweep stands.** Five pages read visually — **p4** (the contents), **p14**, **p19**, **p128**, **p134** —
against `00003`, `00013`, `00018`, `00126`, `00132`. The boxes below are what those five produced, plus the counts
the triage carries over all **363**. The remaining **358** pages are not read yet; each one adds boxes here before
any of them is fixed.

## Steps

1. **Read the rest of the book the same way** — page against chunk, one page at a time, every finding written here
   as a checkbox with the page it came from and the owner that would fix it. A finding with no owner is a box and a
   question, not a box and a fix.
2. **Take the boxes in this file's order**, one at a time, and tick each with the figure it was measured to.
3. **Re-measure after each tick**, over the whole book and not the one chunk — the reader's standing rule: a class
   of defect gets a number over the whole library before it is called fixed.
4. **Re-run `crunch --chunk` and the triage after every tick**, and carry the chunks into the entry so the reader
   can read them while the work is going.

## The boxes

### A. What the five pages read visually produced

**`00013` — p14, *Calibration and Standardization to Society***

- [ ] **The chunk opens mid-word.** Line 5 is `tance reflects that of England itself…` — the paragraph's head is on
  p13. Owner: `seam::is_continuation` (`crates/chunk/src/seam.rs`) needs the next page's first line to be
  *indented*, and on a two-column page every line sits at the column edge, so the signal is absent. Measured over
  the **363**: `opens-mid-sentence` **34**.
- [ ] **A figure's axis labels are the chunk's first line.** `There is (x-axis) temperature triple point (solid)
  (liquid) (vapor)` is not on p14 at all — it is a phase diagram's labels lifted out of the figure and set above the
  body. Owner: the figure/region leg, `crates/chunk/src/figures.rs`. Not on p14, so it is also a **mis-attribution**:
  a line from outside the chunk's own page range.
- [ ] **A run-in heading is split across the paragraph boundary.** p14's right column prints
  `METHODS OF DETERMINING` / `STANDARDS` as one two-line heading; the chunk put `METHODS OF DETERMINING` at the end
  of the body paragraph and made `## STANDARDS` of the second line. Owner: `blocks_of`
  (`crates/chunk/src/chunk.rs:285`) and the run-in family, `00321`.
- [ ] **Three of the page's four run-in headings became `## ` and one stayed in the body.** `CALIBRATION`,
  `THE VALUE OF STANDARDIZATION TO A SOCIETY`, `METHODS OF DETERMINING STANDARDS`, `METRIC VS. BRITISH` — the page
  prints all four at one size, and the chunk separates them by accident. Owner: the same family. Measured:
  `stacked-headings` **89** chunks.
- [ ] **The capitals are broken by letter-spacing.** `THE VALUE OF STANDARDIZAT ION TO A SOC IETY.` — the text layer
  emits `STANDARDIZAT ION` and `SOC IETY`. Owner: `00320` (`a fused word has two roots`) and `00319`
  (`a column is not a split word`).

**`00018` — p19, *Kinematics and Dynamics DYNAMICS***

- [ ] **The page prints four levels and the chunk flattens them to two.** Measured on the page: the display title
  `KINEMATICS AND / DYNAMICS` at the top, the essay titles `The Place of Physics in the Sciences` and
  `The Birth of Physics in Greece` in the right column, and the run-in sub-heads `CONCEPT`, `HOW IT WORKS`,
  `THE FIRST HYPOTHESIS` inside the columns. Owner: `blocks_of` (`crates/chunk/src/chunk.rs:285`) — one place, and
  the facts are already carried (`PageText.regions` labels `doc_title` against `paragraph_title`,
  `crates/chunk/src/regions.rs`). This is the reader's question of 2026-12-17: *the title precedes the subtitle and
  is smaller than it* — the ordering is the page's own reading order and is right; the **sizes are lost**, because
  the essay title and the run-in sub-head arrive at the same `## ` level.
- [ ] **The title is glued.** `# Kinematics and Dynamics DYNAMICS` — the display title with the next line's
  `DYNAMICS` fused to it, and line 3 reads `KINEMATICS AND Kinematics and Dynamics DYNAMICS`. Owner:
  `crates/chunk/src/title_shape.rs`, `fused_tail` — which requires the capital run to *be* one of the chunk's own
  headings, so this pair does not fire. Measured: `title-glued` **124**.
- [ ] **A heading has no body under it.** `## HOW IT WORKS` is followed immediately by `## The Place of Physics in
  the Sciences`. Owner: the restated-headings family — `00326` round 5 measured **151** `## ` headings in **139**
  chunks restating the title's leading words, and **54** of the wider family carrying no body.

**`00126` — p128, *How a Balloon Floats***

- [ ] **The running head lands inside one sentence.** The chunk reads `Instead of going lower` / `Buoyancy than
  anyone ever had, …`; p128's own first line is `than anyone ever had, …` and `Buoyancy` is the bold label at the top
  of the column. So a **furniture word sits mid-sentence** and the sentence is split across two chunks. Owner:
  `regions::ROUTER_FURNITURE` already names `header` as never-body for the router, while the **chunk writer keeps
  it** for a measured reason (p41 `Momentum MOMENTUM`, five entry pages opening on a sentence) — the two sets differ
  by a question, and this is the cost of the chunk-side one.
- [ ] **A heading restates the chunk's own title.** `## HOW A BALLOON FLOATS` under `# How a Balloon Floats`. Owner:
  `title_shape::settle_chunk`, the duplicate rule. Measured: `# `/`## ` duplicates **43 → 13** after the pass, and
  the **13** that remain sit under a *later* `## `, because the rule reads only the first.

**`00132` — p134, *Resolving X and Y Components***

- [ ] **A heading is cut across two lines with a hyphen, and the tail becomes a heading of its own.** p134 prints
  `RESOLV ING X AND Y COMPO -` / `NENTS`; the chunk has `… do not contribute to its equilibrium. RESOLV ING X AND Y
  COMPO -` then `## NENTS`. Owner: the wrapped-heading family, `00324` (`the wrapped sub title is a pair of lines`)
  and `00320`. The same page prints `REAL-LIFE APPLICATIONS` over `EQUILIBRIUM AND CENTER OF GRAVITY IN REAL
  OBJECTS` at two sizes, and the second is **fused into the body paragraph**.
- [ ] **The last paragraph is cut at the page bottom.** `… but the line of` — the seam, continuing on p135. Owner:
  `seam::is_continuation`, the same signal gap as `00013`. Measured: `paragraph-ends-on-a-word` **140** chunks /
  **180** paragraphs.

**`00003` — p4, the contents page**

- [x] **Every entry is on one line.** 20 entries in 9 paragraphs — `Frame of Reference…… 3 Kinematics and
  Dynamics …… 13 Density and Volume …… 21 …`. Owner: `00329` (`a list of entries is not one paragraph`); the
  contents reader is `structure/text.rs:74` `is_contents_page` and `front_matter::dot_runs` counts **44** leaders
  against `MIN_ENTRIES = 40`. Measured: `contents-entries-glued` **1**.
  **Landed 2026-12-17, rule 11** — `crates/chunk/src/contents.rs`, wired at `chunk.rs`'s prose arm. The page's own
  lines were already one entry each (page 4 carries **56** of them, `crates/chunk/examples/furniture.rs -- --pages
  4-7`) and the passage that merged them was the prose join. **41** entries, longest paragraph **637 → 118**, and
  the page numbers the join had cut are whole again (`Momentum … 3`, `Temperature … 23` → **37**, **236**). **1 of
  363** chunks changed.
- [x] **Two of the nine section headings are fused into the body.** `KINEMATICS AND PARTICLE DYNAMICS` sits inside
  the GENERAL CONCEPTS paragraph and `STATICS` inside the FLUID MECHANICS one; the other seven became `## `. Owner:
  the same run-in family — the page prints all nine at one size. **Cleared by the same fix**: all nine stand as
  `## ` and `STATICS` comes back as the page's furniture, so no section name is inside a paragraph.
- [ ] **One entry is wrapped across two lines.** `Mechanical Advantage and` carries no leader and `Simple Machines
  …… 157` does, so the entry's first half is a body line and its second half is an entry. Owner: the wrapped-heading
  family, `00324` — the page prints the name over two lines at one size, which is the same fact `blocks_of` reads
  for a sub-title.
- [ ] **Two front entries are promoted to headings.** `## Introduction` and `## Advisory Board` are the front
  matter's own entries (pages v and vii), not sections. Owner: `00318` (`the part opener is promoted on the
  contents page`).
- [ ] **The display title ends up at the bottom.** `CONTENTS` — the page's largest element, centred at the top — is
  `## CONTENTS` written **after every entry**, with the ornament `![figure](figures/p00004-00.png)` under it. Owner:
  `blocks_of`, and the ornament question (`00320`'s family, `shape::UnresolvedFigure`). **This is decision 4 failing
  on the page**: aggregating the chunk does not reproduce p4.
- [ ] **The dot leaders are printed in two forms.** `Frame of Reference....................... 3` against
  `Conservation Laws . . . . . . . . . . . . . . . . . . . . . 27` — one uniform leader on the page. Owner: the
  contents reader's line assembler.

### B. What the whole-book counts carry, and no page reading has yet owned

- [x] **`page-range-absent` — the fix is in: the range comes from `map.yaml`. The class is *not* cleared by it —
  re-measured after the carry, `page-range-absent` is still **363 of 363**, because the class reads the chunk's own
  text and rule 12 fixed the *polished* pass. The two are different readings and the box says which is which.**
  Owner: `00325` /
  round 3, `polished.rs:152` calling `source_pages` on the chunk's own text; the range is in `map.yaml` on both sides.
  **Measured after the fix:** `page_ranges()` reads the map beside `chunks/` and pairs positionally, and
  **363 of 364** entries carry both `start_pdf_page` and `end_pdf_page` against **363** chunk files — so every chunk
  takes a range and the one entry without a pair is the one past the last chunk. `source_pages` is gone, its regex
  with it, and two tests replaced: one asserting the map's own pair beats a `*Source:*` header naming a *different*
  range, and one asserting an entry with no pair gives `None` rather than a guess. **63 passed, clippy clean.**
  The `_Polished.md` re-measurement — `not inferred/unknown` on the physical side **357 → 0** — belongs to the
  round's run against the endpoint, not to this commit.
- [ ] **`long-paragraph` 211 / `very-long-paragraph` 40.** Over 1 500 and over 3 000 characters. Owner: unruled —
  the reader's `_Polished.md` counted **81** over 2 500, a different bar, and both figures hold at their own.
- [ ] **`images-at-end` 137.** Every image line at the very end of the chunk. Owner: round 6,
  `figures::cite` (`crates/chunk/src/figures.rs:98`) and `block:85`.
- [ ] **`caption-fused-into-prose` 105** (and **91** paragraphs over 200 characters carrying an all-caps run by an
  independent reading). Owner: round 6, `00358` being the shape.
- [ ] **`glossary-fused-into-prose` 83.** Owner: the glossary comment, `crates/editorial/src/document.rs:89` and
  `preserve_terms_exact` (`run.rs:122`), which lists English words, URL fragments and proper names.
- [ ] **`title-all-caps` 13 → 0, measured on a stale binary.** The chunk-side pass took the figure to **0** but the
  re-measurement ran against a binary that predated it; the map-side fix (`crates/cli/src/commands/chunk.rs`, the
  records taking the chunk's settled title) is in flight. **The honest figure is not yet taken.**
- [ ] **`no-section` went 49 → 61** after the title pass, and **10 chunks moved from good to bad**. Cause: dropping a
  chunk's *only* `## ` heading leaves a chunk with no section at all. Owner: `title_shape::settle_chunk`, which
  drops the duplicate without asking whether anything is left under it.

### C. What the reader named and is still open

- [ ] **The seven chunks the reader read** — `00015`, `00058`, `00164`, `00265`, `00294`, `00320`, `00358` — each
  carrying the class that describes them and none of them worse. `00164` (the duplicate dropped) is done; `00015`
  is **not**, and the earlier line here claiming it was is corrected by the measurement below. The other five are
  **unchanged**, because their classes are rounds 3½, 5 and 6 and none is written yet.
- [ ] **`00015` still opens its successor mid-sentence.** The seam's own signal now takes the ellipsis
  (`seam::ends_on_a_mark`, rule 17, tested both shapes), and the carried chunks still split: `00015` ends
  `…to whom Newtonian physics...` and `00016` opens `were perfectly comprehensible…`. **Owner, measured:**
  `sentences::cut` — the paragraph holds **no complete sentence**, so `last_sentence_end` returns the text's own
  end, `carried` comes back empty and `close_every_chunk` carries nothing out, so `prepend` never sees the pair.
  The fix is therefore not in `seam.rs` but in the carry: a fragment ending on a mark has to be carried into the
  next chunk before `seam::continues` can join it. Measured over the **362** page breaks of the **363**: **35** open
  lower-case, **30** end on a full stop and stay apart, **4** carry a figure citation as the page's last prose
  block, and **1** is this one.
- [ ] **The aggregation check** — the **363** chunks concatenated in `map.yaml` order reproduce the book's page
  sequence, headings, lists and captions in place. Decision 4's own gate, and the close's gate.

### D. The second visual batch — p5, p7, p8 (read 2026-12-17)

**`00007` — p8, the part-title page (*General Concepts*)**

- [ ] **The display title and the first two essay titles are one glued title.** `# General Concepts Frame of
  Reference Kinematics and Dynamics` — the page prints `GENERAL CONCEPTS` at one size and four essay titles at a
  smaller one, and the chunk took the first three lines as a name. Owner: `title_shape::settle_chunk`, `fused_tail`,
  which requires the capital run to *be* one of the chunk's own headings. Measured: `title-glued` **124**.
- [ ] **Five headings at one level, where the page prints two.** `## GENERAL CONCEPTS` is the **display title** and
  `## FRAME OF REFERENCE`, `## KINEMATICS AND DYNAMICS`, `## DENSITY AND VOLUME`, `## CONSERVATION LAWS` are the
  **essay list** under it — the page prints them at two sizes and two indents. Owner: `blocks_of`
  (`crates/chunk/src/chunk.rs:285`), the reader's decision 3. This is the page the plan named, and the facts are
  already carried: `PageText.regions` labels `doc_title` against `paragraph_title`.
- [ ] **Every heading has no body under it.** All five are bare, so the chunk is five headings and one figure. Owner:
  the same family — the page genuinely has no prose, which is why it routes `composite` (`00326`'s router put p8 and
  p323 there, and `no_prose` is **1 of 363** as a chunk).
- [ ] **The series line is missing.** `SCIENCE OF EVERYDAY THINGS / REAL-LIFE PHYSICS`, printed centred above the
  display title, is in no artefact. Owner: `regions::FURNITURE_LABELS` — the line is furniture on a content page and
  the router drops it, while the chunk writer keeps `header`; neither keeps this one.
- [ ] **The ornament and the edge bar are both wrong.** The three overlapping circles are kept as a content figure
  (`p00008-00.png`) and the **vertical bar at the right edge carrying the folio `1`** is in no artefact at all. Owner:
  `shape::UnresolvedFigure` (`crates/chunk/src/shape.rs:147`) for the ornament — a figure with no caption and no body
  around it is an ornament — and the folio leg for the bar, `engine::folios`, which reads the printed folio on
  **330 of 365** pages.

**`00004` — p5, the introduction**

- [ ] **Two headings with no body, and the body belongs to both.** `## INTRODUCTION` then `## Overview of the Series`
  then one paragraph. Owner: the restated-headings family, and `00326` round 5's measurement — **151** `## ` headings
  in **139** chunks restate the title's leading words and **54** of the wider family carry no body.
- [ ] **Three of the page's own sub-headings are fused into the body.** `Arrangement of Real Life Physics`,
  `Within each entry, readers will find the following rubrics:` and `About the Editor, Author, and Advisory Board` all
  sit inside one paragraph. Owner: the run-in family, `00321`.
- [ ] **A four-item bullet list is one paragraph.** `• Concept … • How It Works … • Real-Life Applications …
  • Where to Learn More …` — four rubric lines glued. Owner: `00329`, and `00330`'s `yolo26` figure precedes the rule.
  Measured over the book: **79** `•` glyphs on **34** pages against **1** list line in the **363** chunks.
- [ ] **Four volume names are fused.** `Volume 1: Real-Life Chemistry Volume 2: Real-Life Physics Volume 3:
  Real-Life Biology Volume 4: Real-Life Earth Science` — one line where the page prints four.
- [ ] **The title is two headings.** `# Introduction Overview of the Series`. Owner: `title_shape`.
- [ ] **The paragraph is cut mid-citation.** `… Best Literature By and About Blacks (Gale,` — continuing on p6. Owner:
  `seam::is_continuation`.

**`00005` — p6, comments and suggestions**

- [ ] **The chunk opens mid-sentence, and a running head is dropped inside the fragment.**
  `Introduction 2000); Contemporary Novelists, 7th ed. …` — the head is on p5, and `Introduction` is the page's own
  running head sitting inside a citation. Owner: the seam **and** `regions::ROUTER_FURNITURE`, the same furniture
  question `00126`'s `Buoyancy` is.
- [ ] **A four-line address block is one line.** `Please write: The Editor, Science of Everyday Things, Gale Group,
  27500 Drake Road, Farmington Hills, MI 48331.` Owner: `00329`.

**`00006` — p7, the advisory board**

- [ ] **Seven board members are one paragraph.** `William E. Acree, Jr. Professor of Chemistry, University of North
  Texas Russell J. Clark Research Physicist, Carnegie Mellon University …` — the page prints **seven** name lines
  over seven italic affiliation lines, at one size, and every name and title is fused. Owner: `00329`.
- [ ] **A word the page does not print is in the heading.** `## ADVISORY BOARD TITLE` — p7 prints `ADVISORY BOARD`
  and no `TITLE`, so `TITLE` is **invented**. Owner: the run-in family and `00278`'s rule that an invented name is
  marked as an addition, not written in by a pass.
- [ ] **One board member became a heading and six did not.** `## Rashmi Venkateswaran` — the page prints all seven
  identically. Owner: `blocks_of`, the same flattening that made the other six body text.
- [ ] **Two figures at the end, unlinked to anything.** `p00007-00.png` and `p00007-01.png` are the page's **circle
  ornament and its edge bar**, both kept as content figures. Owner: `shape::UnresolvedFigure`, and `images-at-end`
  (**137** of **363**).

### E. The third visual batch — p9 to p13 (read 2026-12-17)

**`00008` — p9, *Frame of Reference: Understanding Relativity***

- [ ] **A running head restating the title becomes a heading, with nothing under it.** `## FRAME OF REFERENCE` then
  `## CONCEPT` then the body. Owner: the restated-headings family — `00326` round 5 measured **151** `## ` headings in
  **139** chunks restating the title's leading words and **54** of the wider family carrying no body.
- [ ] **A heading sits at the very end of the chunk with no body under it.** `## Understanding Frame of Reference` is
  the last line. Owner: `blocks_of`, and the same family — a heading whose body is above it is the running head, not
  a section.

**`00009` — p10, *America and China: Frame of Reference in Practice***

- [ ] **The chapter's own name is split across the paragraph boundary and the tail becomes a heading.**
  `… the subject's frame of reference. AMERICA AND CHINA: FRAME` / `## OF REFERENCE IN PRACTICE`. **This is the third
  instance of the shape** — p14's `METHODS OF DETERMINING / STANDARDS` and p134's `COMPO - / NENTS` are the same
  family, so the class is real and recurring and not one page's accident. Owner: `blocks_of` and `00324`.
- [ ] **A sub-heading is fused into the body mid-paragraph.** `The View from Outside and Inside Now imagine that the
  visitor…` Owner: the run-in family, `00321`.
- [ ] **A heading is placed under its own body.** `## Frame of Reference in Science` comes after the paragraph it
  belongs to, and the line under it is a different sentence (`Philosophy (literally, "love of knowledge")…`). Owner:
  `blocks_of`.
- [ ] **The chunk opens mid-paragraph**, continuing from p9. Owner: `seam::is_continuation`.

**`00010` — p11, *Points and Graphs***

- [ ] **A caption sits two paragraphs away from its image.** The all-caps caption `LINES OF LONGITUDE ON EARTH ARE
  MEASURED AGAINST THE LINE PICTURED HERE: …` and the credit line `(Photograph by Dennis di Cicco/Corbis. Reproduced
  by permission.)` are both set between body paragraphs, and `![figure](figures/p00011-00.png)` is at the very end.
  Owner: round 6, `figures::cite` (`crates/chunk/src/figures.rs:98`) and `block:85`. Measured: `images-at-end`
  **137** of **363**, `caption-fused-into-prose` **105**.
- [ ] **The credit line does not travel with the figure.** `(Photograph by …)` is its own paragraph. Owner: the same
  leg — the credit is part of the citation, and `00287`'s own line was *Physical page N, image object N, 916×1188 at
  144 ppi — figure.*
- [ ] **Both body paragraphs are cut mid-sentence.** `… the correct orientation of left and right is still` —
  continuing on p12. Owner: `seam::is_continuation`.
- [ ] **The chunk has no heading at all.** Owner: `no-section` (**61**), and `shape::NoHeading`
  (`crates/chunk/src/shape.rs:122`).

**`00011` — p12, *Coordinates and Axes The Triple Point***

- [ ] **A caption and a body line are on one line, and two columns are interleaved.**
  `THE PRIME MERIDIAN, HOWEVER, IS AN ARBITRARY STANDARD THAT DEPENDS ON ONE'S FRAME fairly obvious.` — the caption
  runs into the body's continuation. Owner: `00058`'s family, `crates/chunk/src/chunk.rs:339-350`, which records that
  reading `page.columns` instead took `paragraph-ends-on-a-word` **72 → 165**, so the chunk-side reading is the
  measured one and the third reader is the only route left.
- [ ] **A running head is split into the body and a heading.** `… ONE'S FRAME` / `## OF REFERENCE` — the same split as
  `00009`'s and `00011`'s own title. Owner: `blocks_of`.
- [ ] **`xand` — a fused word, five times in one chunk.** `the xand y-axes meet`, `the xand yaxes`, `the xand
  y-axes`. Owner: **`00320`**, in opencode's batch 1, and the root is `x and` losing its spaces.
- [ ] **A hyphen is lost inside a number.** `René Descartes (15961650)` for `(1596-1650)`, and `base2 system` for
  `base-12`. Owner: `00320`'s second root — the hyphen leg — and it is a **digit** case, which the word-root rules do
  not cover.
- [ ] **A heading restates the title.** `## COORDINATES AND AXES` under `# Coordinates and Axes …`. Owner:
  `title_shape`, the duplicate rule.

**`00012` — p13, *Coefficients and Standards of Measurement***

- [ ] **The chunk opens on a fragment and a folio digit is dropped into the sentence.** `## Numbers` then
  `In the above discussion—and indeed throughout` then `10, numeration system is taken for granted.` — the `10` is the
  page's folio sitting inside a sentence. Owner: `regions::FURNITURE_LABELS` (`number`), the same furniture question
  as `00126`'s `Buoyancy` and `00005`'s `Introduction`.
- [ ] **One heading is in mixed case where the page's others are capitals.** `## Numbers` against `## COEFFICIENTS`
  and `## Standards of Measurement`. Owner: `blocks_of` — the page prints them at one size and the text layer gives
  them different case, so the case is the layer's and not the book's.
- [ ] **`base2 system` again** — the hyphen loss, a second chunk. Owner: `00320`.
- [ ] **Two headings restating the title.** `## COEFFICIENTS` and `## Standards of Measurement` under
  `# Coefficients and Standards of Measurement`. Owner: `title_shape`.

### F. The fourth visual batch — p15 to p21 (read 2026-12-17)

**The split heading is now six instances, and it is the largest family in the sweep.** p15 ends
`ASTRONOMY AND RELATIVE` / `## MOTION`; p21 ends `ARISTOTLE'S MODEL OF THE` truncated at the page bottom; p12 has
`… ONE'S FRAME` / `## OF REFERENCE`; p10 has `AMERICA AND CHINA: FRAME` / `## OF REFERENCE IN PRACTICE`; p13 has
`… COMPO -` / `## NENTS`; p14 has `METHODS OF DETERMINING` / `## STANDARDS`. **Six pages out of the twenty read**, so
the rate is about **one in three** and the class is `blocks_of`'s, not any page's.

- [ ] **One rule for the split heading, over all six.** Owner: `blocks_of`
  (`crates/chunk/src/chunk.rs:285`) and `00324` — a heading whose last line ends the paragraph above and whose tail
  became a heading of its own is **one heading wrapped**, and the join is `00324`'s pair join, which reaches **4 of 6**
  on the book's own mixed/mixed pairs.

**`00014` — p15, *Frame of Reference in Classical Physics and Astronomy***

- [ ] **`inertialframe` — a fused word.** `Physicists sometimes speak of an "inertialframe of reference"`. Owner:
  **`00320`**, opencode's batch 1; the root is `inertial frame` losing its space.
- [ ] **The chunk opens mid-paragraph**, continuing from p14. Owner: `seam::is_continuation`.

**`00016` — p17, *Relativity and Absolutes: Definitions and Concepts***

- [ ] **A key-terms entry and its definition are one paragraph.** `## ABSOLUTE` then `Fixed; not dependent on anything
  else. The value of 10 is absolute, relating to unchanging numerical principles; …` — the term, the definition and
  the example are a single block. Owner: `glossary-fused-into-prose` (**83** chunks), and the glossary is
  `crates/editorial/src/document.rs:89` against `preserve_terms_exact` (`run.rs:122`).
- [ ] **The chunk opens mid-sentence**, lower-case, continuing from p16. Owner: `seam::is_continuation`.
- [ ] **`map.yaml` quotes a title that contains a colon** — `title: 'Relativity and Absolutes: Definitions and
  Concepts'`, and the chunk's own `# ` line carries no quotes. Owner: the map writer, and it is a **YAML quoting**
  rather than a defect of the name, so it is recorded and not fixed by the title pass.

**`00017` — p18, *Frame of Reference***

- [ ] **Eight bibliography entries in one paragraph.** `## WHERE TO LEARN MORE` over Fleisher, King, Parker, Robson,
  Rutherford, Swisher and two web sites. Owner: **`00329`** — the same shape as `00294`'s seven entries and the
  contents page's twenty, so `00329` covers three pages already read.
- [ ] **A URL is broken by a space.** `<http://id.mind.net/~zona/mstm/physics/mechanics/framesOfReference
  /inertialFrame.html>` Owner: the line assembler, and it is a **URL** case which no word rule covers.
- [ ] **The chunk opens mid-sentence.** `If so, this was certainly not Einstein's intention.` Owner: `seam`.

**`00019` — p20, *Attempting to Understand Physical Reality***

- [ ] **A word is truncated at the page break.** `a statement capable of being scientif` — `scientific` cut to
  `scientif`, then a blank line. Owner: `seam::is_continuation`, and it is a **mid-word** cut, which the sentence-level
  rule does not read.
- [ ] **A section heading sits in the body as a bare capitals line.** `MATHEMATICS, MEASUREMENT, AND MATTER.` between
  the truncated word and the paragraph. Owner: the run-in family, `00321`, and `page_class::has_bare_capital_line`
  already reads this shape for the router.
- [ ] **A heading at the very end with no body.** `## Aristotle's Flawed Physics`. Owner: `blocks_of`.

**`00020` — p21, *The Four Elements and Aristotle's Model of the Universe***

- [ ] **The chunk opens mid-sentence.** `one of the world's greatest thinkers, who originated…` Owner: `seam`.
- [ ] **A space after an em dash.** `That his writings— which on the whole did much more…` Owner: the line assembler,
  and it is a **punctuation** case which no word rule covers.

### G. The fifth visual batch — p22 to p29 (read 2026-12-17), and three new classes

**`00021` — p22, *Galileo's Revolution in Physics*** — **the split tail is sometimes a different heading.**
`… the work of one extraordinary thinker … Kinematics: How Objects` / `## ARISTOTLE`. The wrapped line is
`KINEMATICS: HOW OBJECTS MOVE` and `ARISTOTLE` is a **separate** heading from the page's other column, so a naive join
fuses two unrelated headings. Owner: `blocks_of` and `00324` — and this is the constraint on the join, not a case of
it: **the pair join has to test that the two lines are one heading**, which is what `00324`'s **4 of 6** already
measured.

**`00023` — p24, *Pointing the Way Toward Newton's Three Laws*** — **the split tail is a fragment of the chapter's own
name.** `POINTING THE WAY TOWARD` / `## NEWTON`, where the page prints `POINTING THE WAY TOWARD NEWTON'S THREE LAWS OF
MOTION`. Joining gives `POINTING THE WAY TOWARD NEWTON` and **loses the rest of the name**. Owner: `blocks_of`, and
the same test as `00021`'s.

**`00025` — p26, *Extending the Realm of Physical Study to Modern Physics*** — **the tail carries the letter-spacing
break.** `EXTENDING THE REALM OF` / `## PHYS ICAL STUDY` — `PHYSICAL` broken as `PHYS ICAL`, the same artifact as p14's
`STANDARDIZAT ION` and `SOC IETY`. Owner: **`00320`**, opencode's batch 1, and the break is inside the *tail*, so the
join has to happen before the repair or after it, and that order is a decision.

**`00028` — p29, *Measuring Volume*** — **a formula is mangled and fused into the sentence.**
`and is M • D t 2 convertible with energy` — the equation's `=` and its operators are gone and the remains sit inside
a sentence. With it on the same page: `V = πr2h` for `πr²h`, `(4/3)πr3` for `r³`, and `H2O` for `H₂O` on p28. Owner:
**a new class** — the layout model reports **205** `inline_formula` and **8** `display_formula` regions on the
reference book and **none reaches the chunk**. `crates/chunk/src/chunk.rs` has no formula leg, and `00299`'s KaTeX
renderer (`UI_Preferences.md` §21) waits on text that does not exist yet.

**`00028` — p29** — **the split applies to a caption, not a heading.**
`THE ANSWER LIES IN ITS CURVED HULL, WHICH CONTAINS A LARGE AMOUNT OF OPEN SPACE AND ALLOWS THE SHIP TO SPREAD ITS
AVERAGE DENSITY TO A LOWER the volume of other straight-sided objects…` then `## LEVEL THAN THE WATER` at the end. Two
things at once: the caption and a second column are **interleaved on one line** — `00058`'s shape, and
`crates/chunk/src/chunk.rs:339-350` records that reading `page.columns` took `paragraph-ends-on-a-word` **72 → 165** —
and the caption's **tail became a heading**. Owner: `blocks_of`, the caption leg, and `00321`.

**`00027` — p28, *Density Mass and Volume Explained***

- [ ] **`M • D t 2` inside a sentence.** See above. Owner: the formula class.
- [ ] **`H2O` for `H₂O`.** Owner: the formula class — a subscript, and the same leg as a superscript.
- [ ] **A heading at the very end with no body.** `## Density`. Owner: `blocks_of`.
- [ ] **The title is two headings.** `# Density Mass and Volume Explained`. Owner: `title_shape`.

**`00024` — p25, *Acceleration and fundamental concepts in physics***

- [ ] **`MASS AND GRAVITATIONAL` / `## ACCELERATION`.** The seventh instance of the split heading. Owner: `blocks_of`.
- [ ] **70 lines — the largest chunk read so far.** Owner: `long-paragraph` **211** and `very-long-paragraph` **40**,
  and the reader's `_Polished.md` counted **81** over **2 500**, a different bar. Both figures hold at their own.

**`00026` — p27, *Density and Volume Mass***

- [ ] **Two headings back to back, the first with no body.** `## DENSITY AND VOLUME` then `## CONCEPT`. Owner: the
  restated-headings family.
- [ ] **The title is two headings.** `# Density and Volume Mass`. Owner: `title_shape`.

**`00022` — p23, *Scalars and Vectors***

- [ ] **`## GALILEO` at the top with nothing under it.** A running head restating the previous page's heading. Owner:
  the restated-headings family.

**`00021`, `00023` — p22, p24**

- [ ] **Both open mid-sentence**, continuing from the page above. Owner: `seam::is_continuation`.
- [ ] **`nonintuitive` for `non-intuitive`.** Owner: **`00320`**, opencode's batch 1.

### H. The sixth visual batch — p30 to p37 (read 2026-12-17), and the formula class is the largest one found

**The lost exponent is in 6 of the 29 chunks read**, and it is one class with four shapes. Every one of them is a
character the text layer drops, and every one lands **inside a sentence**:

| Chunk | What the page prints | What the chunk has |
| --- | --- | --- |
| `00027` p28 | `M = D·V` | `and is M • D t 2 convertible with energy` |
| `00027` p28 | `H₂O` | `H2O` |
| `00028` p29 | `V = πr²h`, `(4/3)πr³` | `V = πr2h`, `(4/3)πr3` |
| `00029` p30 | `1.013 × 10⁵ Pa` | `1.013 x 105 Pa` |
| `00030` p31 | `kg/m³` × **10** | `kg/m3` × **10** |
| `00031` p32 | `g/cm³` | `g/cm3` |
| `00035` p36 | `√(1 − (v²/c²))` | `8(1 – (v2/c2)` — the **radical** gone and the parenthesis unbalanced |

- [ ] **One class for the lost exponent, the superscript, the subscript and the radical.** Owner: **new** — the layout
  model reports **205** `inline_formula` and **8** `display_formula` regions on the reference book and **none reaches
  the chunk**, so `00299`'s KaTeX renderer (`UI_Preferences.md` §21, KaTeX **0.19.1**, `katex.min.js` **273 081 B**)
  is waiting on text that does not exist. The four shapes above are the whole of what has been seen; a batch that
  finds no fifth shape is reported as such, and the remaining pages are then covered by the count and not re-read.

**`00029` — p30, *Buoyancy: Volume and Density*** — **`00324`'s wrapped pair, in the book.**
`## Buoyancy: Volume and` is the chunk's last line and `Density` is in the next chunk. This is the pair the plan named
and `00324` measured at **4 of 6**. Owner: `blocks_of` and `00324`.

- [ ] **`poundsper-square-inch` for `pounds-per-square-inch`.** Owner: **`00320`**, opencode's batch 1 — two hyphens
  lost in one phrase.

**`00030` — p31, *Comparing Densities and Specific Gravity Definitions***

- [ ] **A ten-item bullet list in one paragraph.** `• Hydrogen: 0.09 kg/m3 • Air: 1.3 kg/m3 • Oak: 720 kg/m3 …` Owner:
  **`00329`** — the fourth page it covers, after `00017`'s eight bibliography entries, `00294`'s seven and the contents
  page's twenty.
- [ ] **The title is two headings plus a third.** `# Comparing Densities and Specific Gravity Definitions`. Owner:
  `title_shape`.

**`00031` — p32, *Density and Specific Gravity***

- [ ] **The chunk opens mid-word.** `cific gravities of gases are usually determined…` — `specific` cut to `cific`.
  Owner: `seam::is_continuation`, and it is a **mid-word** cut, the same as p20's `scientif`, which the sentence-level
  rule does not read.

**`00034` — p35, *Rest Energy and Relativity Explained***

- [ ] **A caption is split across the page and its tail becomes a heading.**
  `THIS KICK, WITH A VELOCITY IN THE OPPOSITE DIRECTION OF THE BULLET'S TRAJECTORY, HAS A MOMENTUM EXACTLY THE SAME` /
  `## AS THAT OF THE BULLET ITSELF: HENCE MOMENTUM IS CONSERVED`. Owner: `blocks_of`, the caption leg — the second
  caption-split found, after p29's `TO A LOWER` / `## LEVEL THAN THE WATER`.

**`00036` — p37, *Conservation of Linear Momentum: Rifles and Rockets***

- [ ] **The page's display title is in the body and the next heading became one.**
  `… linear momentum, angular momentum, and electrical charge. Conservation of Linear Momentum: Rifles and Rockets` /
  `## FIRING A RIFLE`. Owner: `blocks_of` and the run-in family, `00321`.

**`00032`, `00033`, `00035` — p33, p34, p36**

- [ ] **Two headings back to back, the first with no body.** `## CONSERVATION LAWS` / `## CONCEPT` (p33) and
  `## CONSERVATION OF MASS` under the title (p36). Owner: the restated-headings family.
- [ ] **A heading at the very end with no body.** `## Energy and Mass` (p34) — the wrapped pair's first half, with the
  second in the next chunk. Owner: `blocks_of` and `00324`.

### I. The seventh visual batch — p38 to p46 (read 2026-12-17): the running head destroys a phrase

**Three chunks, three phrases.** The page's running head is written *inside* a sentence and the sentence's own words
go missing around it. `00042` p42 prints `contrary to popular belief`; the chunk has
**`contrary to Momentum popular belief`**. `00044` p44 prints `on the other hand`; the chunk has
**`on the other Momentum hand`**. `00043` p43 opens **`Momentum another so that they collide head-on.`** — the
running head at the head of a continuation, with no heading and no paragraph break.

- [ ] **The running head interleaved inside a sentence, and the phrase is the casualty.** Owner: `crates/extract`'s
  line assembler — the same interleave p58's `fricFriction` came from, and p128's `Buoyancy` inside one sentence —
  but this is the first measurement where the interleave **splits a fixed idiom** (`on the other hand`). It is not a
  cosmetic break: `contrary to Momentum popular belief` reads as a claim about *Momentum*.

**The split heading inside one chunk, not across a page.** Two instances, both with the two halves in the **same**
chunk, so the join is local and needs no seam:

| Chunk | What the page prints | What the chunk has |
| --- | --- | --- |
| `00037` p38 | the glossary entry `CONSERVATION OF ELECTRICAL CHARGE` | `… an axis of rotation. CONSERVATION OF ELECTRICAL` / `## CHARGE` |
| `00045` p46 | `CONSERVATION OF LINEAR MOMENTUM` | `… in time. CONSERVATION OF LINEAR` / `## MOMENTUM` |

- [ ] **`blocks_of` cuts an all-caps run into a body line and a heading.** Owner: `blocks_of`
  (`crates/chunk/src/chunk.rs:285`) and `00324`'s pair join. **This is the cheaper half of the family** — the page
  break cases need the seam, these do not — so `00324`'s **4 of 6** is measured against *this* case first, not
  against `00029`.

**The stub, and its continuation in the next chunk.** Three chunks end on a paragraph cut mid-thought, and the
continuation is the **head of the following chunk**:

- `00037` p38 ends `Not only is “pushing” irrelevant to the operation of` and `00038` p39 opens
  `the rocket, but the rocket moves much more efficiently…` — with a **title** (`Conservation of Angular Momentum:
  Skaters and Other Spinners`) that has no heading anywhere in `00038`'s body and no relation to what the body is
  about (rockets, then ice skating).
- `00044` p44 `Consider the behavior of two lumps of clay, thrown at one` / `The colliding lumps of clay, on the…`
- `00045` p46 `… two cars to bounce off one another than` / `A change velocity.`

- [ ] **The seam puts the continuation under the wrong chunk's title.** Owner: `seam::is_continuation`
  (`crates/chunk/src/seam.rs`, `00315`) — and the measured case is not the two-column one the task records but a
  **glossary page**, where the continuation lands under a heading that describes a different essay.

**`00039` — p40, and the composite class has a second member.** Eight `## ` headings, **every one empty** —
`KINEMATICS AND PARTICLE DYNAMICS`, `MOMENTUM`, `CENTRIPETAL FORCE`, `FRICTION`, `LAWS OF MOTION`, `GRAVITY`,
`PROJECTILE MOTION`, `TORQUE` — then `![figure](figures/p00040-00.png)` and **no prose at all**.

- [ ] **`no_prose` reads 1 of 363 and this page is prose-free too.** Owner: `shape.rs:119` `Kind`, and the bar the
  figure was taken at. `00039` carries nine headings and an image, so it is not title-only at a bar that reads a
  heading as content — which is why the count missed it. The reader's decision 3 (the composite page keeps its own
  hierarchy) has **two** members, not one: p8/p323 and p40.
- [ ] **Three of the eight empty headings were glued into the title.**
  `# Kinematics and Particle Dynamics Momentum Centripetal Force` — the chapter's own index lines, the essay titles
  printed inside the chapter, are the title. Owner: `title_shape` and the furniture leg.
- [ ] **The figure is at the very end with nothing under it.** Owner: `00321`'s caption leg and `UnresolvedFigure`
  (`shape.rs:147`).

**`00045` — p46: the formula class grows a fifth shape.**

- [ ] **A Greek letter is lost and fused to the word before it.** `Acceleration can be expressed as a
  formulaδv/δt—that is, change in velocity divided by change` — the page prints `Δv/Δt`; the chunk has
  `formulaδv/δt` with **no separator**, and `A change velocity` where the page has `Δv`. Owner: **the same new
  class** as batch H's lost exponent, and it is the first case where the damage runs *into* the prose rather than
  replacing a character inside it.

**Fused words and lost exponents, `00043`–`00044`**

- [ ] **`energyand/or`** for `energy and/or`, and **`poolball`** for `pool ball` (`00044`). Owner: **`00320`**,
  opencode's batch 1.
- [ ] **`MV = m1v1 + m2v2`** for `M·V = m₁v₁ + m₂v₂`, and **`the larger mass MV`** for `M·V` (`00043`);
  **`1 ⁄2 mv2`** for `½ mv²` (`00044`). Owner: batch H's class, now with a subscript as well as a superscript.

**`00040`, `00041`, `00045` — the restated heading and the glued title, again**

- [ ] **`## MOMENTUM` then `## CONCEPT`**, the first with no body (`00040` p41) — `00265`'s class, and the pair
  reaches the same shape the sweep found on p33 and p36. Owner: the running-head restatement family.
- [ ] **Four titles are two headings glued**: `Conservation Laws Definitions and Concepts` (`00037`),
  `Kinematics and Particle Dynamics Momentum Centripetal Force` (`00039`), `Velocity and Speed Linear Momentum`
  (`00041`), `Momentum, Energy, and Collision Concepts` (`00045`). Owner: `00322`'s title split, at the six-word bar
  and past it.

### J. The eighth visual batch — p47 to p55 (read 2026-12-17): the title carries a sentence

**A title ending in `…`, measured over the whole book: 3 of 363.** One `grep` on `map.yaml`'s `title:` lines gives
all three, so this class is found once and then counted rather than read:

| Page | The title as written |
| --- | --- |
| p51 `00050` | `Centripetal Force Now that we have established...` |
| p122 | `Buoyancy The principle of buoyancy holds...` |
| p184 | `A Hot-air Balloon Floats Because...` |

- [ ] **The title pass glued a heading and the first sentence's opening, and cut it with an ellipsis.** Owner:
  `crates/cli/src/titles.rs` and `title_shape`. In `00050` the same words are then in the chunk again —
  `# Centripetal Force Now that we have established...` over a body that opens `It follows, then, that…` and then
  carries `## Centripetal Force` / `Now that we have established the existence of a force…` — so the fragment is
  present **twice**, once as the title and once as the heading. That is the measurable consequence: the fragment is
  in the title *and* under the heading.

**The worst title in the book, measured.** `00053` p54 carries **fifteen words**:
`Acceleration Centrifugal Centripetal Inertia Mass Scalar Speed Tangential Uniform Circular Motion Vector Velocity` —
ten running heads glued. The **13** titles past eight words are the whole family, and these are the three longest:
**15** at p254 (`Transverse Waves Produced By a Water Droplet Penetrating the Surface of a Body o…`), **14** at p199
(`Potential Energy Solid Statistical Mechanics Sublimation Curve System Temperatur…`), **13** at p54. Owner:
`00322`'s title split, and it is the case that decides whether the join is capped at eight.

- [ ] **A title that is ten running heads glued.** Owner: `title_shape`. The three longest above are the ceiling the
  split has to reach; `00322`'s gate is **0** titles past eight words by the join, and **13** is the figure it must
  bring down.

**`00046` — p47: the essay's own heading inside the body paragraph, in full caps**

- [ ] **`REDUCING IMPULSE: SAVING LIVES, BONES, AND WATER BALLOONS.` sits inside a paragraph** —
  `… allow the fender to collapse. REDUCING IMPULSE: SAVING LIVES, BONES, AND WATER BALLOONS. An airbag is another
  way…` — and it is the chapter's own title, so the reader sees the book's name written through the middle of a
  sentence about crumple zones. Owner: `caption-fused-into-prose` (**105** chunks) and `00321`'s run-in family; this
  is the instance where the fused run is the chapter title itself, which makes it the most visible case of the class.

**`00047` — p48: the running head at the head of the body, fused**

- [ ] **`Momentum The same principle applies if one were catching a water balloon.`** The running head is written
  before the first sentence with no separator. Owner: `crates/extract`'s line assembler — **the fourth instance**
  after `00042`, `00043` and `00044`, over **48** pages, so it is the sweep's densest new family.

**`00049` — p50: a letter lost, and two paragraphs spliced into one line**

- [ ] **`Local traffic reporters avoid giv means that it is experiencing acceleration.`** Two damages in one line:
  `give` loses its final letter to become **`giv`**, and a *different* paragraph's continuation
  (`means that it is experiencing acceleration`) is spliced onto it. Owner: `crates/extract` — the same line
  assembler as `00047`, and this is the first case where a **word is truncated** rather than a character replaced.

**`00052` — p53: the body's first paragraph is the previous page's essay**

- [ ] **`Typically a centrifuge consists of a base…` under `# Roller Coasters and Centripetal Force`.** The chunk
  opens with a centrifuge, and the roller coaster is the *next* paragraph. Owner: `seam::is_continuation` (`00315`)
  — and the shape is the one `00037` → `00038` had: the continuation under a title that names the following essay.

**`00054` — p55: the bibliography, a fifth list page**

- [ ] **Six entries in one paragraph, with URLs and `(Web site)` markers.**
  `“Centrifugal Force—Rotational Motion.” National Aeronautics and Space Administration (Web site).
  <http://observe.ivv.nasa.gov/…> (March 5, 2001). …` Owner: **`00329`**, and this is the page its own rule names —
  `(Web site)`, `http`, `Author. Title. City: Publisher, Year.` — so the deterministic separation is already
  specified and this page is the measurement it will be written against.

**`00051` — p52, and the first clean chunk the sweep has read**

`## Riding in a Car` over a body that argues the language (`“tends to move” rather than “is pushed”`), no
interleave, no fused run, no split heading, no lost exponent. Recorded as the sample the whole sweep is measured
against: **the reader's seven named chunks are the regression sample**, and this is the shape a fix has to preserve
while it removes the other eight classes.

### K. The ninth visual batch — p56 to p64 (read 2026-12-17): 15 of 154 URLs are unclosed

**The figure, and the correction that produced it.** The first measurement of this read **154 of 154**, and it was
wrong: the pattern `<\b(https?://\S*)` matches greedily and **swallows the closing `>` itself**, so every link looked
unclosed. Re-measured with a character class that stops at the bracket:

```
URL runs: 154
closed '>'   : 139 runs in 44 chunks
missing '>'  :  15 runs in 11 chunks
```

`00071` p72 is the clean side — `<http://www.dfrc.nasa.gov/trc/saic/newton.html>` closed correctly — and `00061` p62
is the damaged one, `<http://focus.aps.org/v3/st9.html(March 8, 2001).` and
`<http://www.exploratorium.edu/skateboarding/ (March 8, 2001).`, where the page prints `<…st9.html>` and
`<…skateboarding/>`.

- [ ] **15 of 154 angle-bracketed URL runs are missing their closing `>`, in 11 chunks.** Owner: the bibliography
  leg, in `crates/extract` — one deterministic string rule, and the only defect in this batch with a whole-book
  figure and no reading required. **The correction is kept in the record**, because the wrong figure was larger than
  the right one and a number is reported as measured rather than as convenient.
- [ ] **`(March 8, 2001).Suplee, Curt.` — no space after the closing parenthesis** (`00061`), measured at **1**
  chunk by `\)\.[A-Z]` over the whole book. Owner: the same leg. It is the same damage as the unclosed bracket — a
  character is dropped at a boundary — so the two are fixed together and measured together.

**`00055` — p56: the run-in heading fused into one heading line**

- [ ] **`## FRICTION Friction`** — the running head and the essay heading, caps then mixed, on **one** heading line,
  with `## CONCEPT` under it carrying no body. Owner: `run-in-heading-fused` (**6** chunks,
  `crates/chunk/src/defects.rs`) — `KINEMATICS AND Kinematics and Dynamics DYNAMICS` was the earlier instance, and
  this is the same shape with the two halves adjacent.
- [ ] **`onequarter`** for `one-quarter` (`00055`). Owner: **`00320`**, opencode's batch 1.

**`00057` — p58: a caption spliced into the middle of a word**

- [ ] **`negTHE RAISED TREAD ON AN AUTOMOBILE'S TIRES, COUPLED WITH THE ROUGHENED ROAD SURFACE, PROVIDES SUFFICIENT
  FRICTION FOR THE DRIVER TO BE ABLE TO` / `## TURN THE CAR AND TO STOP`.** Three damages in one place: the body word
  `negligible` is truncated to **`neg`**, the caption is spliced straight onto it, and the caption's own second half
  becomes a heading. Owner: `blocks_of` and the caption leg. **The third caption-split found**, after p29's `TO A
  LOWER` / `## LEVEL THAN THE WATER` and p34's `… EXACTLY THE SAME` / `## AS THAT OF THE BULLET ITSELF`.

**`00058` — p59, the reader's own chunk, and it carries four defects**

The reader named `00058` from the seven, and the page confirms all four of them. It is kept here as the **regression
sample** the fix has to pass:

| What the page prints | What the chunk has |
| --- | --- |
| a caption beginning on this page | `ACTOR JACK BUCHANAN LIT THIS MATCH USING A SIMPLE DISPLAY OF FRICTION…` — the first line is a fragment |
| `perpetual motion across the rink` | **`petual motion across the rink`** — mid-word, the second such opening |
| `friction` | **`fricFriction tion`** — the running head inside the word, leading and trailing halves both present |
| the caption's second half | `## AGAINST THE BACK OF THE MATCHBOX` — a heading made of a caption's tail |

- [ ] **`00058` is the reader's sample and carries four classes at once.** Owner: `crates/extract` for the
  interleave and the fragment, `blocks_of` for the caption's tail. The plan's own figure for it — `paragraph-ends-on-a-word`
  measured **72 → 165** when `page.columns` was read instead (`crates/chunk/src/chunk.rs:339-350`) — is the
  constraint on which reading is taken.

**`00056` — p57: the running head mid-paragraph, a sixth instance**

- [ ] **`… its surface area would increase as well. Friction But what if one were to compare…`** Owner:
  `crates/extract`'s line assembler. The phrase-destroying interleave is now **six** instances over **57** pages,
  across six different chunks (`00042`, `00043`, `00044`, `00047`, `00056`, `00058`).

**`00062` — p63, and `## X` / `## CONCEPT` for the fifth time**

- [ ] **`## LAWS OF MOTION` / `## CONCEPT`**, the first with no body (`00062`). Owner: the restated-headings family —
  `00265`'s class, now measured at **five** chunks in the first sixty-three pages (`00032`, `00040`, `00048`, `00062`,
  and `00055`'s `## CONCEPT`).

**`00063` — p64: the title names a heading that is not in the chunk**

- [ ] **`# The Cargo Bay of the Space Shuttle Discovery` over a body about friction and the first law of motion.**
  Owner: `map.yaml`'s pairing and `blocks_of` — the same shape `00038` had, where the title belongs to a later
  heading and the body carries the previous page's essay.

**`00059`, `00060` — p60, p61, and the glossary leg working**

`00059` `## When Sparks Fly` over a body that argues it, clean. `00060` carries a bibliography in one paragraph and
then a **glossary handled correctly** — `## ACCELERATION` / `A change in velocity.`, `## FORCE` / `The product of mass
multiplied by acceleration.` — so the glossary leg is measured working on this page and the defect is on the
bibliography side only. Owner: **`00329`** for the bibliography, and no owner for the glossary, which is the
measured reason the two are not one rule.

### L. The tenth visual batch — p65 to p73 (read 2026-12-17): a caption spliced into a paragraph, twice

**`00067` — p68: a caps caption running straight into the body, and an unmatched parenthesis**

- [ ] **`BUT THOUGH ITS MOTION HAS STOPPED, IN THE SPLIT SECONDS AFTER THE CRASH IT IS STILL RESPONDING TO that will
  be discussed below) of the table settings…`** Three damages: the caption ends mid-phrase on `TO`, the body resumes
  lower-case with **no separator**, and `(that will be discussed below)` carries an **opening paren whose first half is
  on the previous page**. Owner: `blocks_of` and the caption leg. **The second caption-into-a-paragraph**, after
  `00046`'s chapter title inside a paragraph of crumple zones — and both are the `caption-fused-into-prose` family's
  **105** chunks at their worst, because here the caps run and the prose are in the same line.

**`00072` — p73: three headings on one line**

- [ ] **`GRAVITY AND Gravity and Gravitation GRAVITATION`** — caps, then mixed, then caps, on **one** heading line,
  with `## CONCEPT` under it. Owner: `run-in-heading-fused` (**6** chunks). This is the worst instance of that class
  in the book so far: `00055`'s `## FRICTION Friction` is two halves and this is **three**.

**`00065` — p66: a heading, a caption and a body fused into one run**

- [ ] **`Galileo's Challenge: The Copernican Model Galileo Galilei (1564-1642) likewise embraced a heliocentric…`** —
  the heading, then the caption naming the sitter, then the body, in one line with no break. Owner: `blocks_of` and
  the caption leg.
- [ ] **`(15711630)` for `1571-1630`, in the same chunk as `(1564-1642)`** — the hyphen lost in one date and kept in
  the other, so the damage is not a rule the text layer applies consistently. Owner: **`00320`**, opencode's batch 1,
  and it is the third date of this shape after `(15961650)` on p27 and `base2`.

**`00066` — p67: a mid-word splice, and the third of the class**

- [ ] **`… everything in the vehicle—its ing to inertia, and therefore “wants” to move forward…`** — two sentences
  spliced through a fragment, `ing to inertia`, where the page prints a complete clause. Owner: `crates/extract`'s
  line assembler. **The third mid-word splice** after `00031`'s `cific` and `00049`'s `giv`, and it is the only one
  where the fragment is **inside** a sentence rather than at a boundary.

**`00069` — p70: one sentence broken by a paragraph break**

- [ ] **`… the comet he had observed in` / blank line / `1682—the comet that today bears his name— would reappear in
  1758…`** — the sentence is split across a **paragraph** break, so the continuation reads as the start of a new
  thought. Owner: `seam::is_continuation` (`00315`). This is the seam's damage in its **clearest** form: unlike
  `00015`'s comma cut, the two halves are separated by a blank line, so any rule that reads paragraph boundaries sees
  the break and can join it.

**`00070` — p71: a body fragment spliced into a glossary entry**

- [ ] **`## ACCELERATION` / `In this situation, you are exerting force on the rock, and this` / `A change in velocity
  over a given time period.`** — the entry's definition arrives **after** an unrelated body fragment. Owner:
  `blocks_of`; the same shape `00037`'s `Not only is “pushing” irrelevant…` had. **The second instance**, and both are
  on glossary pages, which is where the leg is weakest.
- [ ] **`The Laws of Motion and Related Concepts`** — a glued title, `00322`'s split.

**`00064`, `00068` — p65, p69: the continuation opening the chunk, lower-case**

- [ ] **`00064` opens `thanks to the first law of motion.`** and **`00068` opens `Yet you could just as easily say…`** —
  both mid-argument, neither with a heading. Owner: `seam::is_continuation` (`00315`) and the `opens-mid-sentence`
  class, measured at **34** chunks over the whole book.

**`00071` — p72, and the bibliography's clean side**

Four entries in one paragraph, but the URLs are **closed correctly** — `<http://www.dfrc.nasa.gov/trc/saic/newton.html>`
and `<http://www.beyondbooks.com/psc91/4.asp>`. Owner: **`00329`** for the gluing, and the record's clean case for the
bracket figure above: **139 of 154** runs are closed, so the defect is **15**, not all of them.

### M. The eleventh visual batch — p74 to p82 (read 2026-12-17), and the page's own text layer is the first witness

**The method changed in this batch, and it is the reason the figures below are attributed differently.** The earlier
batches asked *what the page prints* by inference from the chunk. This one asked it directly:

```
pdftotext -f 81 -l 81 -layout input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf
```

which answers in under a second and costs no image, where `pdftoppm` and a page read cost one image per page. The
remaining **292** pages are affordable at that price, so the rest of the sweep runs on this instrument and every
claim about the page below is checked against it.

**Two damages are upstream of the pipeline, in the page's own text layer.** Both were read off the chunk and both
survive in `pdftotext`'s output, so neither is `crates/chunk`'s:

| Chunk | The chunk has | `pdftotext -layout` on the same page |
| --- | --- | --- |
| `00076` p77 | `the British unit of mass—called trast, scientists make…` | line 1 of p77: **`trast, scientists make regular use of the SI unit of`** |
| `00080` p81 | `it should not surprising to learn that Mars is` | p81 line 20: **`ity, it should not surprising to learn that Mars is`** |

- [ ] **The text layer prints `trast` and `it should not surprising`, so the damage is upstream.** Owner:
  **`00320`** and **`00319`**, opencode's batch 1, in `crates/extract` — not `blocks_of`. `trast` is the tail of
  `contrast` whose head is on the previous page, and `should not surprising` is missing its verb. **The attribution
  moves**, and it moves because the page was read rather than inferred.

**p81 is a three-column page, and the running head is in the third column.** `pdftotext -layout` on p81 shows three
text blocks side by side, with `Gravity and` / `Gravitation` at the right edge of the first line — the running head
printed in a column of its own:

- [ ] **The interleave is the reader flattening three columns, and the running head is one of them.** Owner:
  `crates/extract`'s column reading, against the figure `crates/chunk/src/chunk.rs:339-350` already records — reading
  `page.columns` took `paragraph-ends-on-a-word` **72 → 165**. The measurement that decides it is per page, not per
  book, and p81 is the page that shows why.
- [ ] **A URL is hyphenated across a line break.** p81's middle column prints `<www.Gravi-` on one line and `ty.org>`
  on the next, and the right column prints `<www.Gravity.org>`. Owner: the bibliography leg — the un-hyphenation is a
  deterministic rule, and it is the reason **15** of **154** runs lost their closing `>`: a broken URL does not
  carry its bracket.

**`00075` — p76, the reader's own chunk, and the map-title fix is confirmed on it**

- [ ] **`00075` now reads `# Mass and Force`**, which is the chunk the map-title defect was measured on
  (`00075_MASS AND FORCE` → `00075_Mass and Force`, `title-all-caps` **13 → 0**). Owner: `commands/chunk.rs`, landed.
  Recorded here because the reader named this chunk and the fix is checkable on it.
- [ ] **`BECAUSE OF THE ABSENCE OF AIR RESISTANCE, THE TWO OBJECTS FALL around it.`** — a caps caption fused into the
  body, **the third instance** after `00046` and `00067`. Owner: the caption leg and `caption-fused-into-prose` (**105**).

**`00074` — p75: a mid-word opening, and the caption fused with it**

- [ ] **`vate: “E pur si muove!” (But it does move!)`** — `evaluate` cut to `vate`, with the quoted caption spliced
  onto it. Owner: `crates/extract` and the caption leg. **The second mid-word opening**, after `00058`'s `petual`.

**`00076` — p77: five damages in one paragraph**

- [ ] **`(m/s2)` for `m/s²`**, **`m1 AND M2`** with caps inside a lower-case glossary line, **`Fgrav` for `F_grav`** —
  a **subscript** lost — and **`Fgrav = G `** ending in a **dropped glyph** where the formula's next character should
  be. Owner: batch H's lost-exponent class for the first two, and `crates/extract` for the glyph, which is the first
  case where a character is **replaced by nothing** rather than by its base form.

**`00081` — p82: the title carries a sentence, and the `grep` is not a complete instrument**

- [ ] **`# Projectile Motion A projectile is any object`** over `## PROJECTILE MOTION Projectile Motion` /
  `## CONCEPT`. The title carries a sentence with **no ellipsis**, so the three found by the `grep` above are a
  **lower bound and not the class**. Owner: `title_shape`. The instrument is corrected in the record: the `grep` on
  `…` finds the cut ones, and a title carrying a sentence un-cut is found only by reading.
- [ ] **`## PROJECTILE MOTION Projectile Motion`** — the run-in fusion again, two halves on one heading line, the
  second instance after `00055` and `00072`'s three.

**`00073`, `00077`, `00078`, `00079` — p74, p78, p79, p80: four more clean chunks**

`00073` `# Galileo Takes Up the Copernican Challenge` opens on a complete sentence and carries four paragraphs, none
fused. `00077`, `00078` and `00079` are the same — `00079`'s `## Gravity and Curved Space` over a body that argues
it. **Five clean chunks in the first 82 pages**, which is the figure the whole sweep is measured against: the
`good` predicate read **163** of **363** and the reader found a defect in all seven they read, so the clean sample
here is the shape a fix must preserve while it removes the other classes.

### N. The twelfth visual batch — p83 to p91 (read 2026-12-17): a caption split by the other column

**Verified on the page, `pdftotext -f 85 -l 86 -layout`.** The caption the book prints is
`GOLF BALLS ARE DIMPLED BECAUSE THEY TRAVEL MUCH FARTHER THAN NONDIMPLED ONES.`, and the text layer carries it as
**three interleaved lines**:

```
GOLF BALLS ARE DIMPLED BECAUSE THEY TRAVEL MUCH
than a mere trick.
FARTHER THAN NONDIMPLED ONES. (Photograph by D.
```

The middle line is the **left column's own sentence**, printed between the caption's two halves. So the caption is not
split across a page — it is split **by a second column on the same page**, which is the interleave in its purest form
and the reason `00320`'s root is the column reader and not a hyphenation rule.

- [ ] **A caption split by the other column, and the two halves land in different artefacts.** The first half reaches
  **`map.yaml`'s title** (`Golf balls are dimpled because they travel much farther`, `00084` p85) and the same text
  reaches **p86's body** fused into a sentence (`… tends to ensure a GOLF BALLS ARE DIMPLED BECAUSE THEY TRAVEL MUCH
  more regular trajectory`, `00085`). Owner: `crates/extract`'s column reading, and `title_shape` — the generated
  title is the caption's first half because the caption is the most salient text on the page.
- [ ] **The running head is printed on two lines in the right column** — `Projectile` / `Motion` — which is where
  `## PROJECTILE MOTION Projectile Motion` and the `run-in-heading-fused` class come from. Owner: the same leg.
- [ ] **`nondimpled`** for `non-dimpled` (`00085`). Owner: **`00320`**.

**The title instrument, corrected and then decomposed.** Batch J's `grep` on `…` found **3**. A wider instrument — a
finite verb past the first word — gives **9 of 363**, and the nine decompose honestly:

| | Titles | Pages |
| --- | --- | --- |
| **a heading followed by prose** | **5** | p51, p82, p85, p122, p184 |
| a question heading with a glued running head | 2 | p80 `Why Is Earth Round? and Definitions`, p351 `Why Is The Sky Blue? Rainbows` |
| false positives of the instrument | 2 | p363 `Processes that Create Bioluminescence`, p192 `How Small Are Molecules?` |

- [ ] **The class is 5 of 363, not 3, and the `…` grep is a lower bound.** Owner: `title_shape`. The instrument is
  recorded with its false positives named, because a count that is larger than the truth is the same error as the one
  batch K corrected.
- [ ] **The **13** titles past eight words are four things, not one** — **7** glued heading stacks (p21, p26, p173,
  p255, p268, p276, p336), **1** stack of ten running heads (p54), **4** real headings (p66, p84, p254), and **1**
  sentence (p85). Owner: `00322`'s split, and the gate is that it must take the **7** down without touching the **4**.

**`00083` — p84: a caps caption fused into the body, and a word truncated inside it**

- [ ] **`BECAUSE OF THEIR DESIGN, THE BULLETS IN THIS .357 MAGNUM WILL COME OUT OF THE GUN SPINNING, WHICH ted to the
  barrel of the musket.`** — the caption runs into the body and `tend` loses its `n` to become **`ted`**. Owner: the
  caption leg and `crates/extract`. **The fourth caption-into-a-paragraph**, after `00046`, `00067` and `00075`, and
  the first where the body word is also damaged.
- [ ] **`ammunitionmakers`** for `ammunition makers` (`00083`). Owner: **`00320`**.

**`00082`, `00086` — p83, p87: fused compounds, and the rest clean**

- [ ] **`up-anddown`** and **`steepparabola`** (`00082`); **`AfghanSoviet War`** for `Afghan-Soviet` (`00086`). Owner:
  **`00320`**, and all three are the **lost hyphen inside a compound** — the same root as `(15961650)` and
  `(15711630)`, which makes it the largest single root in the sweep.

### O. The thirteenth visual batch — p92 to p101 (read 2026-12-17): the running head inside a sentence, eight times

**`pdftotext -f 92 -l 93 -layout` shows why.** The running head is printed as **its own block** at the top of the
page — `Torque`, alone, on its own line — and then the two columns run beneath it. So the head is not part of either
column and the reader has no reason to keep it apart: it is one more line in the same text stream.

**Eight instances, and one paragraph carries two.** `00094` p95-96:
`Torque is also important in the operation of Torque electric motors, found in everything from vacuum cleaners…` —
the head is written **twice in one paragraph**, splitting `the operation of electric motors` in two places.
`00092` p93: `Hence, a remedy would be for the two to Torque switch positions…`.

- [ ] **The running head is printed as its own block above the columns, and the reader folds it into the text
  stream.** Owner: `crates/extract`'s column reading, against `PageText.regions`' `header` label and
  `ROUTER_FURNITURE` (`crates/chunk/src/regions.rs`), which already names it as furniture. **Eight instances over 101
  pages** — `00042`, `00043`, `00044`, `00047`, `00056`, `00058`, `00092`, `00094` — and the family is large enough
  that a rule can be written against it now rather than waited on.

**`00091` — p92: the caption above the figure, and one leg working**

The page prints the caption **above** the photograph, and the chunk reproduces that order — caption text, then
`![figure](figures/p00092-00.png)`. The caption is also **hyphenated across two lines on the page**,
`(Photograph by Richard Cummins/Corbis. Repro-` / `duced by permission.)`, and the chunk carries **`Reproduced`**
correctly.

- [ ] **The caption's placement is right and its fusion is not.** The caption sits between two prose paragraphs rather
  than with the figure. Owner: `figures::cite` (`crates/chunk/src/figures.rs:98`) and `block:85` — Round 6's
  `images-at-end` (**137** chunks). Recorded with the leg that works beside it, because **`Repro-duced` →
  `Reproduced`** is a measured un-hyphenation and the caption leg is not uniformly broken.
- [ ] **`00091` opens on a continuation** — `In order for the two to balance one another perfectly…` — the previous
  page's argument, with no heading. Owner: `seam::is_continuation` (`00315`).

**`00094` — p95-96: `## WHERE TO LEARN MORE` over a bibliography in one paragraph**

- [ ] **Sixth list page.** Owner: **`00329`** — `00017`'s eight bibliography entries, `00294`'s seven, the contents
  page's twenty, `00054`'s six and `00061`'s four are the others, and this one carries `(Web site)` and
  `<http://…>` markers, so it is the page the deterministic separation is written against.

**`00092` — p93, and the one-word title**

- [ ] **`# Gyroscopes`, one word.** Owner: `title_shape`, and it ties to the two map titles that survived the
  all-caps pass — **`ACOUSTICS`** and **`MAGNETISM`** — because `all_capitals` requires **two words**, so a
  one-word all-caps title is invisible to the rule. The figure is **2** and the reason is now named.

**`00093` — p94: the mixed-case heading working, and the title glued**

- [ ] **`## Torque in Complex Machines`** is a correctly cased heading with a body under it, while the title above it
  is `# Torque in Complex Machines and Definitions` — the heading plus a glued running head. Owner: `title_shape` and
  `00322`. **The case where the fix is visible on the chunk**: the heading is right and the title is wrong, so a
  reader comparing the two sees the defect without a page.

### P. The fourteenth visual batch — p102 to p109 (read 2026-12-17): the run-in fusion leaves the same word twice

**A whole-book figure, no reading required — 4 of 363 titles carry a doubled adjacent word:**

```
19-19   Kinematics and Dynamics DYNAMICS
104-104 Aerodynamics Aerodynamics Though the term
275-275 RESONANCE Resonance Though people seldom witness it directly
283-283 Interference Interference Waves Parameters of Wave Motion
```

Every one of the four is the **run-in fusion** — the running head and the essay heading written as one line, so the
same word reaches the title twice, in two cases. Two of the four also carry a sentence fragment (`Though the term`,
`Though people seldom witness it directly`), which is how the two classes meet on one title.

- [ ] **The run-in fusion leaves the same word twice in the title, 4 of 363.** Owner: `title_shape` and the
  furniture leg. **This is the fourth whole-book figure the sweep has produced** after the 15-of-154 URLs, and it is
  a rule the pipeline can compute from its own artefacts with no reading at all.

**The title-carrying-sentence class grows again, and the instrument's limit is named.** A clause marker past the first
word gives **11 of 363**, decomposing as:

| | Titles | Pages |
| --- | --- | --- |
| **a heading followed by prose** | **7** | p51, p82, p85, p104, p122, p184, p275 |
| a question heading with a glued tail | 2 | p80, p351 |
| a real question or heading, false positives | 2 | p192 `How Small Are Molecules?`, p363 `Processes that Create Bioluminescence` |

- [ ] **The class is 7 of 363, up from the 3 the `…` grep found and the 5 batch N measured.** Owner: `title_shape`.
  **The instrument keeps widening, and that is the finding**: a clause marker catches `Though` and misses `because`,
  and no text rule separates `Processes that Create Bioluminescence` — a heading — from `A projectile is any object`
  — prose. So the fix cannot be a title rule at all: it is **the page's own display heading**, which
  `PageText.regions` already labels `doc_title` against `paragraph_title`.

**`00100` — p102: a caption split with two fragments on either side of a body word**

- [ ] **`an inanimate PUMPS FOR DRAWING USABLE WATER FROM THE GROUND ARE UNDOUBTEDLY THE OLDEST PUMPS source`** — the
  caption's head and tail are both inside one body phrase, so `inanimate … source` is broken by its own caption. Owner:
  the column reading and the caption leg. **The strongest interleave instance in the sweep**, because the caption is
  not merely interleaved with prose — it is interleaved with **itself**.
- [ ] **`## KNOWN` — a split heading whose tail is one word** (`… ARE UNDOUBTEDLY THE OLDEST PUMPS` / `## KNOWN`).
  Owner: `blocks_of` and `00324`. The tenth split-heading instance, and the first whose tail is a **single word**,
  which is the case a word-count join has to survive.
- [ ] **`## AERODYNAMICS` / `An area of fluid d`** — a glossary definition **truncated at the chunk's end**. Owner:
  the chunk boundary and `paragraph-ends-on-a-word` (**140**).

**`00102` — p104: the fused heading is the same word in two cases**

- [ ] **`## AERODYNAMICS Aerodynamics`** — the running head and the essay heading, the **same word** upper and lower
  case, on one heading line. Owner: `run-in-heading-fused` (**6**). And **`a bird'swings`** for `bird's wings`
  (`00102`) — owner **`00320`**, and it is a **possessive apostrophe** joining two words, which is a root the
  earlier compounds did not have.

**`00101`, `00103` — p103, p105: the seam, and a truncation at the chunk's end**

- [ ] **`00101` opens `the development of the hourglass…`** — mid-sentence, no heading. Owner:
  `seam::is_continuation` (`00315`), `opens-mid-sentence` **34**.
- [ ] **`00103` ends `an object behaves according to B`** — a word cut at the chunk's own end. Owner: the chunk
  boundary. **The sixth truncated fragment**, after `cific`, `giv`, `petual`, `vate` and `ted`, and the first at a
  chunk's **end** rather than its start.

### Q. The fifteenth visual batch — p110 to p117 (read 2026-12-17): the title casing is not settled, 26 of 363

**A whole-book figure, and it is twice the all-caps one.** `title_shape` settles a title's casing, and the reading
is a lower-case content word after the first word, with a named connective set excluded
(`and`, `of`, `the`, `vs`, `per`, units, `non`, `multi`, …):

```
titles with a lower-case content word after the first: 26 of 363
```

**`title-all-caps` reads 13** on the map side. The casing defect is therefore **26**, not 13, and it decomposes:

| | Titles | Examples |
| --- | --- | --- |
| **whole titles in sentence case** | **13** | `Relativity and its implications`, `Acceleration and fundamental concepts in physics`, `Sorting out metric and British units`, `Critical point and sublimation`, `Examples of spectra` |
| a heading plus prose | 6 | p51, p82, p85, p104, p122, p275 — the sentence-carrier class |
| a heading plus a glued tail | 7 | `Gas and its laws Plasma Quasi-states`, `Kinetic Theory and Gases Maxwell's and Boltzmann's work`, `Wave Motion and Sound waves` |

- [ ] **26 of 363 titles are not in title case, against the 13 all-caps.** Owner: `title_shape`
  (`crates/cli/src/titles.rs`). **The figure is larger than the one the plan carries**, and the reason is that the
  plan measured the caps direction only. The **13** sentence-case titles are the ones a reader sees as generated
  rather than as the book's own headings.
- [ ] **`Aerodynamics definitions and principles` (`00110` p112)** — the specific case the figure was taken on, and
  it is in the sentence-case group, so the fix has one shape and not two.

**`00110` — p112, and the glossary leg working again**

The chunk ends `## TURBULENT` / `## VISCOSITY` / `## YAW`, each with **its own definition** under it, correctly
separated and correctly cased.

- [ ] **Recorded as the third clean reading**, after `00060`'s glossary and `00051`'s `## Riding in a Car`. Owner:
  none — the leg works, and the reason it is recorded is that **`00110`'s body is right and its title is wrong**, so
  the two artefacts disagree on one page and the fix is visible without a page.

**`00112` — p114: a figure with no caption at all**

- [ ] **`![figure](figures/p00114-00.png)` at the very end, and no caption anywhere in the chunk.** Owner:
  `UnresolvedFigure` (`crates/chunk/src/shape.rs:147`) and Round 6's `images-at-end` (**137**). **The first figure in
  the sweep with no caption**, so the case is not a mis-placed caption but an absent one.
- [ ] **`BERNOULLI'S PRINCIPLE` / `## CONCEPT`**, the first with no body — **the sixth** instance of the restated pair.
  Owner: the running-head restatement family, `00265`'s class.

**`00111` — p113: the bibliography, a seventh list page, and three smaller damages**

- [ ] **`## WHERE TO LEARN MORE` over eight entries in one paragraph.** Owner: **`00329`**, the seventh page after
  `00017`, `00294`, the contents page, `00054`, `00061` and `00094`.
- [ ] **`(web site)` in lower case against `(Web site)` — measured **3** against **148** across all 363 chunks.**
  Owner: the bibliography leg. The marker is inconsistent in **3** places out of **151**, so it is a real defect and a
  small one, and both figures are reported rather than rounded into "mostly correct".
- [ ] **`dragreducing`** for `drag-reducing` (`00111`) — owner **`00320`**, and it is the seventh lost hyphen inside a
  compound. **`K8AIT`** is a mangled token in a citation (`K8AIT Principles of Aeronautics Advanced Text`), which is
  the same class as `00061`'s `<…st9.html(March 8, 2001)` — the citation's own characters are damaged.

**`00110`, `00111` — p112, p113: the seam again**

- [ ] **`00110` opens `the threat of instability.`** and **`00111` opens `truck is moving at high speeds:`** — both
  mid-sentence, both lower-case, neither with a heading. Owner: `seam::is_continuation` (`00315`),
  `opens-mid-sentence` **34**. **The seventh and eighth** of the class in the first 117 pages.

**`00114` — p116: the caption above the figure, the placement right**

- [ ] **The caption runs to four lines and then `![figure](figures/p00116-00.png)`** — the caption sits **above** the
  figure line as the page prints it, and `(Roger Ressmeyer/Corbis. Reproduced by permission.)` is carried correctly
  with its hyphenation resolved. Owner: the caption leg for the placement (**137**), and the un-hyphenation is the
  second case working after `00091`'s `Reproduced`.

### R. The sixteenth visual batch — p118 to p127 (read 2026-12-17): 7 of 8 front-matter labels sit on the wrong page

**The largest finding of the sweep, and it is a measurement over the whole book.** Eight chunks are titled with a
front-matter kind, and each was checked against `pdftotext -f N -l N -layout` on its own page:

| Chunk | Page | The label | What the page prints | Prose chars |
| --- | --- | --- | --- | --- |
| `00001` | p1 | `Cover` | the cover | **0** |
| `00002` | p2 | `Imprint` | `SCIENCEOF EVERYDAY THINGS volume 2: REAL-LIFE PHYSICS edited by NEIL SCHLAGER` — a half-title | 2 382 |
| `00003` | p3 | `Copyright` | `S C I E N C E O F E V E RY DAY T H I N G S` — the **title page**, and no copyright line | 2 049 |
| `00004` | p4 | `Table Of Contents` | `CONTENTS` with dot leaders — **correct** | 2 615 |
| `00127` | p127 | `Copyright` | Kaiko, Piccard and Walsh, the Mariana descent; running head `Buoyancy` | 2 558 |
| `00259` | p259 | `Imprint` | a **bibliography** — `Catherall, Ed. Exploring Sound…`; running head `Wave Motion` | 2 392 |
| `00267` | p267 | `Imprint` | a **bibliography** — `“Foucault Pendulum” Smithsonian Institution FAQs…` | 2 387 |
| `00322` | p322 | `Imprint` | a **`KEY TERMS` glossary** in two columns — `FREQUENCY: The number of waves…`; running head `Ultrasonics` | 2 337 |

- [x] **7 of 8 front-matter labels sat on a page that is not the kind they name; **measured after the fix: 4 labels,
  all four on the front**.** Owner: `front_matter::kind_of` (`crates/chunk/src/front_matter.rs:193`) and Round 2's
  split (`3de9d12b9`), which is the change that produced one entry per kind. **One label is correct** (`00004`),
  **one is defensible** (`00002` on a half-title) and **six are wrong** — `00003`'s `Copyright` on a title page, and
  `00127`, `00259`, `00267`, `00322` deep in the book on prose, bibliography and glossary pages.

  **The cause was not `kind_of` but where it ran.** `name_front_matter` (`crates/chunk/src/lib.rs:117`) mapped over
  **every** entry, so `kind_of` matched the book's words on body pages: `Copyright` on p127 inside Kaiko and Piccard's
  prose, `edited by` on p259, p267 and p322 inside bibliographies and a `KEY TERMS` glossary — measured against the
  pages' own text, not inferred. The bound is `front_matter::ending`, the same fact Round 2 already uses to say where
  the front stops. **Measured on a re-run over the real book: `Cover` p1, `Imprint` p2, `Copyright` p3,
  `Table Of Contents` p4 — four labels, all on the front, and none past it.** The four body pages now carry no
  front-matter label at all.
- [x] **The instrument's figure of 7 is now a rule and a measurement.** The plan's Step 1 says a front-matter chunk
  records *"whether the page looks like the kind the marker says it is"* — written on the side rather than resolved.
  `00127` and `00322` are exactly that case, and the reading is made: **the label is bounded by the book's own
  numbering**, so the class is not a reading per page but one bound. Owner: `crates/chunk/src/lib.rs`, with a test
  asserting a marked front page keeps its label and a body page past the bound does not. **257 passed, clippy clean.**
- [ ] **This is the class Round 1's instrument was built to record and did not.** The plan's Step 1 says a
  front-matter chunk records *"whether the page looks like the kind the marker says it is"* — a cover with too many
  lines, a contents page under `MIN_ENTRIES`, a copyright page carrying body text — **written on the side rather than
  resolved**. `00127` and `00322` are exactly that case, at index 127 and 322, and the reading is now made. Owner:
  `crates/chunk/src/assess.rs`, and the figure is **7**.
- [ ] **`00003`'s title page is letter-spaced by the text layer** — `S C I E N C E O F E V E RY DAY T H I N G S` and
  `Re a l - L i f e physics`. Owner: **`00320`**, and it is the same root as p14's `STANDARDIZAT ION` and `SOC IETY`,
  so the damage reaches the front matter and not only the body.

**`00120` — p122: the run-in fusion on a title that also carries prose**

- [ ] **`BUOYANCY Buoyancy`** under `# Buoyancy The principle of buoyancy holds...` — the same word twice on one
  heading line, and the title carries a sentence. Owner: `title_shape` and the furniture leg; this is **one of the 4**
  doubled-word titles and **one of the 7** sentence-carriers, so a single title carries both classes.
- [ ] **`## HOW IT WORKS` / `## Archimedes Discovers Buoyancy`**, the first with no body — **the seventh** instance of
  the restated pair. Owner: the running-head restatement family.

**`00121` — p123: the running head inside a sentence, the ninth instance**

- [ ] **`… a ship made of steel, which is obviously heavier than Buoyancy water, can float?`** — the head splits
  `than water`. Owner: `crates/extract`'s column reading. **Nine** instances over **123** pages.

**`00118`, `00119` — p120, p121: the glossary working, and the seam**

- [ ] **`00118` ends `## AERODYNAMICS` / `## AIRFOIL` / `## ANGLE OF ATTACK`, each with its own definition** — the
  glossary leg working, the **fourth** clean reading. **`airplane'swing`** for `airplane's wing` — owner **`00320`**,
  the eighth fused compound and the second possessive one after `00102`'s `bird'swings`.
- [ ] **`00118` cuts `This means that the air flowing` and `00119` opens `over the ball is moving in a direction
  opposite to the spin…`** — one sentence across the chunk boundary. Owner: `seam::is_continuation` (`00315`), the
  ninth and tenth of the class.

### S. The whole-book census — every figure over all 365 pages, and four corrections to my own numbers

**The instrument.** One `pdftotext -layout` over the whole book gives **1 672 125 bytes** and **366** form-feed
separated pages in one file (`/tmp/cruncher-00331-text/all.txt`), so every page is present and any pair can be asked
about. Three scripts read it: `/tmp/cruncher-00331-scan.py` over the chunks,
`/tmp/cruncher-00331-scan2.py` over the chunk pairs, `/tmp/cruncher-00331-shape-scan3.py` over the pages.

**The seam, over every page break — 66 of 365.**

```
the next page opens lower-case: 66 of 365 breaks
the previous page ends on a fragment: 3 of 365 breaks   (all three are front-matter dot leaders)
the previous page ends on a hyphen:   0 of 365 breaks
```

- [ ] **66 of 365 page breaks carry the seam, against `opens-mid-sentence` at 34 chunks.** Owner:
  `seam::is_continuation` (`crates/chunk/src/seam.rs`, `00315`). **The figure is nearly double the one the plan
  carries**, and the reason is that the plan counted chunks that read as defective while this counts breaks where the
  next page opens lower-case. `p38→p39 … / the rocket, but the rocket mov…` is batch I's case, and it is one of the
  66.
- [ ] **No page ends on a hyphen, so the text layer already un-hyphenates across a break** — which is why `00091`'s
  `Repro-duced` and `00114`'s `Roger Ressmeyer/Corbis. Reproduced by permission.` come out correctly. Recorded as a
  leg working, and it is the reason the un-hyphenation rule does not need writing.

**Four corrections to my own measurements, each of which had produced a figure too large.**

| The reading | First figure | Corrected | Why the first was wrong |
| --- | --- | --- | --- |
| URLs missing a closing `>` | **154 of 154** | **15 of 154**, 11 chunks | `<\b(https?://\S*)` matched greedily and swallowed the `>` itself |
| Pages with three text columns | **353 of 366** | **325 of 366** | splitting on `\s{3,}` counted `-layout`'s indentation as a column |
| Pages with letter-spaced capitals | **363 of 366** | **363 of 366** — **the figure holds** | tested on `" ".join(lines)` at first, and per line it still matches: p40 really prints `S C I E N C E O F E V E RY DAY T H I N G S` |
| Lines with a heading after a mid-phrase block | **729 "pages"** | **278 pages**, 714 lines | counted per matching **line**, not per page, and contents-page leaders ended on a digit |

- [ ] **Every correction is written in the record, not smoothed away.** Three of the four made the figure *smaller*,
  and the fourth — letter-spacing — made it stay, which is the more useful outcome: a figure that survives its own
  re-test is one a fix can be measured against.

**Two figures that reframe classes the sweep had been reading by eye.**

1. **The letter-spaced display type is the source of the fused words, and it is on 363 of 366 pages.** p40 prints
   `S C I E N C E O F E V E RY DAY T H I N G S`, `K I N E M AT I C S A N D`, `PA R T I C L E D Y N A M I C S`,
   `C E N T R I P E TA L F O R C E`; p12 prints `C O O R D I N`, `T H E T R I P L E P O I NT`. p2's chunk carries
   **`SCIENCEOF`** — the spaced capitals arrived with the spaces gone. So **`00320`'s root is the letter-spacing**, and
   `STANDARDIZAT ION` and `SOC IETY` on p14 are the same type set at a different size. Owner: **`00320`**, and the
   figure over the book is **363**.
2. **The interleave has an exposure and an incidence, and both are now measured.** **325 of 366** pages carry three or
   more text blocks on one line — the two columns *and* the running head — and **278 of 366** carry a line where the
   left block ends mid-phrase and the next block begins with a capitalised word. p12's lines are the shape:
   `Frame of` / `Reference` in the left column, the running head at the right edge, and the two prose columns between
   them. Against that exposure, **23 of 363** chunks carry the damage. Owner: `crates/extract`'s column reading.

- [ ] **The exposure is 278 pages and the incidence is 23 chunks, and the pair is the figure a fix is measured by.**
  Owner: `crates/extract`. **The sweep's largest family is a column problem and not a heading problem** — the running
  head is a third text block on the same line as the two columns, and the reader joins the line.
- [ ] **p12's `Frame of` / `Reference` is the split heading seen on the page.** The display title is set across two
  lines in the left column, so `blocks_of`'s split is the text layer's own line break arriving as two headings. Owner:
  `blocks_of` and the column reading, and it is the first instance where the page shows the break is in the *type*.

### T. The seventeenth visual batch — the 269 chunks the scanners call clean, read from the head

**The working set changed, and it is the reason this batch reads what it reads.** `/tmp/cruncher-00331-clean.py` runs
the nine named detectors over all **363** chunks and returns **269** carrying none of them — against the triage's
**163** in shape, so the two instruments disagree by **106** and the disagreement is the interesting part. The page
level is not usable: **363 of 366** pages are dirty, because the letter-spaced display type is on nearly every page.
So the remaining sweep reads the **269** and looks for what the nine detectors cannot see.

**Five new classes, four of them with a whole-book figure.**

| Class | Measured | The damage |
| --- | --- | --- |
| **A photo credit inside the body** | **55 of 363** chunks | `00084`: `This was because the lead balls they fired had not been fit (Photograph by D. Boone/Corbis. Reproduced by permission.)` |
| **A body line ending on a bare function word** | **21 of 363** chunks | `00084` `… had not been fit`, `00037` `… the operation of` |
| **An ellipsis run fused to a capital** | **6 of 363** chunks | `00016`: `had been dethroned.... All at once … the spheres....At the b…` — `00016`, `00050`, `00120`, `00182`, `00318`, `00345` |
| **A chunk opening on a citation fragment** | **6 of 363** chunks | `00005`: `Introduction 2000); Contemporary Novelists, 7th ed. …` — an unmatched close paren at the head |
| **A figure's axis labels in the body** | **1 of 363** chunk | `00013`: `There is (x-axis) temperature triple point (solid) (liquid) (vapor) tance reflects that of England…` |

- [ ] **A photo credit is inside the body in 55 of 363 chunks, and it is the largest new class.** Owner: the caption
  leg and `figures::cite` (`crates/chunk/src/figures.rs:98`). **The credit is part of the caption**, so a fix that
  places the caption places the credit, and the two are not separable.
- [ ] **A body line ends on a bare function word in 21 of 363 chunks** — `fit`, `of`, `the`, `and`, `with`, `that`,
  `be`. Owner: `paragraph-ends-on-a-word` (**140** chunks) and the chunk boundary. **The 21 are the ones a reader sees
  as a cut sentence**, and the bar is narrower than the 140 by design.
- [ ] **A source ellipsis is fused to the next sentence in 6 of 363** — `spheres....At`. Owner: `crates/extract`'s
  line assembler. The ellipsis is the book's own, so the damage is the missing space after it.
- [ ] **A chunk opens on a citation fragment in 6 of 363** — `00004`, `00005`, `00032`, `00056`, `00080`, `00180`,
  each opening on an unmatched `)` from a bibliography. Owner: the bibliography leg and `seam`.
- [ ] **A figure's axis labels are the body's first line in 1 of 363** — `00013`, the page-14 case batch A recorded.
  Owner: the figure leg. **One instance, and it is the case the sweep started from.**

**Six more, each a single instance and named as one.**

- [ ] **`00104` — a heading's last letter fuses onto the body's first word.**
  `How a Bird Flies—and Why a Birds are exquisitely designed (or adapted) for flight` — the heading is `How a Bird
  Flies — and Why a Bird` and the body's `s` is its tail, so the reader sees **`a Birds are`**. Owner: `blocks_of`.
  **The narrowest instance of the split family**: the break is inside one word's letters.
- [ ] **`00141` — two captions interleaved with each other.**
  `MOST CLIMBERS WHO ATTEMPT TO SCALE SHOWN HERE IS JIM WHITTAKER, THE FIRST AMERICAN` — the caption `MOST CLIMBERS
  WHO ATTEMPT TO SCALE …` and the credit `SHOWN HERE IS JIM WHITTAKER, THE FIRST AMERICAN …` are woven into one line.
  Owner: the column reading. **The third case of a caption interleaved with itself**, after `00100` and `00124`.
- [ ] **`00140` — three damages in one line.** `a fixture both of scientific laboraIN THE INSTANCE OF ONE CHEERLEADER
  STANDING ON Pressure both cases` — `laboratory` truncated to `labora`, a caption spliced on, and the running head
  `Pressure` between them. Owner: `crates/extract` and the caption leg.
- [ ] **`00136` — two glossary definitions fused with the heading missing.** `A change in velocity. The point on an
  object at which the total weights on either side of all axes (x, y, and z) are identical.` — the `## ACCELERATION`
  heading is gone and the next entry's definition follows it. Owner: `blocks_of`, the glossary leg. **The glossary leg
  failing**, against `00060`, `00110` and `00118` where it works.
- [ ] **`00127` — a hyphenated name with the space lost.** `Jean-BaptisteMarie Meusnier` for `Jean-Baptiste Marie`.
  Owner: **`00320`**, and it is a distinct root from the lost hyphen: here the hyphen **survives** and the space does
  not.
- [ ] **`00131` — three headings on one line, the second instance.** `STATICS AND Statics and Equilibrium EQUILIBRIUM`
  under `# Statics and Equilibrium_ Vectors and Vector Sums`. Owner: `run-in-heading-fused` (**6**). And **`00130`**
  carries `![figure](figures/p00132-00.png)` with **no body at all** — the composite page, after `00007` and `00039`,
  so the reader's decision-3 class has **three** members.

**`00142`, `00117`, `00056` — the running head and the fused compound, again**

- [ ] **`00142` — `some force must be acting Pressure upon the water`** — the head splits `acting upon`. Owner:
  `crates/extract`'s column reading, and the exposure figure is **278 pages** against this incidence.
- [ ] **`00117` — `the squeezepump`** for `squeeze pump`; **`00056` — `Friction But what if one were to compare…`**.
  Owner: **`00320`** and the column reading respectively.

### U. The eighteenth visual batch — clean chunks 125 to 220, and the interleave in its purest form

**A running head embedded in a word: 3 of 363, and the three are the whole class.**

| Chunk | The page prints | The chunk has |
| --- | --- | --- |
| `00058` p59 | `friction` | `bsence of fric**Friction** tion means th` |
| `00181` p183 | `mercury` | `e liter of mer**Gas Laws** cury, has a c` |
| `00183` p185 | `collide` | `r, only to col**Gas Laws** lide with oth` |

- [ ] **A running head lands inside one word in 3 of 363 chunks.** Owner: `crates/extract`'s column reading. This is
  the **purest form of the interleave** and the tightest figure the sweep has produced: against an exposure of **278**
  pages carrying a mid-phrase block followed by a heading, **3** chunks carry the damage inside a word. `mercury` and
  `collide` are split by a two-word head, so the head is longer than the word it lands in — which is why the column
  reader cannot recover it by length.

**Two looser bars, named as loose rather than reported as the class.**

- [ ] **A glossary definition spliced into a sentence — 46 of 363 by a bar that also matches ordinary prose.**
  `00195` and `00220` carry the same one: `such an defined as 0K on the Kelvin scale, at which the motion of molecules
  in a solid virtually ceases` — a definition spliced into a sentence, and `0K` for `0 K`. Owner: `blocks_of`, the
  glossary leg. **The bar is loose** — `the study of` and `the tendency of` occur in ordinary prose — so **46** is an
  upper bound and the two named instances are the confirmed ones.
- [ ] **Two glossary entries fused with the heading missing — 145 of 363 by a bar that reads any two sentences.**
  `00136` `A change in velocity. The point on an object at which…` and `00209` `The smallest particle of a chemical
  element. An atom can exist either alone…` are the confirmed shape. Owner: `blocks_of`. **Also an upper bound**, and
  the reason it is recorded is that the glossary leg is the one the sweep has found both working (`00060`, `00110`,
  `00118`) and failing.

**Nine single instances, each named as one.**

- [ ] **`00215` — a parenthetical fragment spliced into a sentence.** `the internal thermal energy of the 1823), that
  gas at 0°C (32°F) regularly contracts by about 1/273 of its volume` — `of the` then `1823),` then the sentence
  resumes. Owner: `crates/extract`. **The first case where a parenthesis's opening half is on the previous page.**
- [ ] **`00199` — a heading tail fused onto the body.** `Structure of The physical realm is made up of matter.` Owner:
  `blocks_of`. **The heading's own tail is the fragment**, which is the reverse of `00104`'s `a Birds are`.
- [ ] **`00159`, `00190`, `00216` — three truncated words inside a sentence.** `just below the reel ing upward`,
  `EASE AND ECONOMY IN cussion`, `pressure turns the er, the gas heats`. Owner: `crates/extract`. **The seventh,
  eighth and ninth** of the truncated-word class, after `cific`, `giv`, `petual`, `vate`, `ted` and `labora`.
- [ ] **`00165`, `00156`, `00171` — a caption's tail lands on the body, mid-word.** `the output cylinder—the slave A
  machine that combines multiple levers`, `PERFECTLY ILLUSTRATES THE A number of factors`, `SHATTERED BY THIS SUDDEN
  NET Energy For this reason`. Owner: the caption leg. **The fourth, fifth and sixth** of the caption-into-body class.
- [ ] **`00188` — the run-in fusion on the same word.** `MOLECULAR DYNAMICS Molecular Dynamics`. Owner:
  `run-in-heading-fused` (**6**), and it is the third doubled-word instance after `00018` and `00072`.
- [ ] **`00153`, `00178` — a figure with no body at all.** `![figure](figures/p00155-00.png)` and
  `![figure](figures/p00180-00.png)`, each alone in its chunk. Owner: `UnresolvedFigure` (`shape.rs:147`). **The
  reader's decision-3 composite class now has five members** — `00007`, `00039`, `00130`, `00153`, `00178` — against
  the plan's figure of **1** for `no_prose`, which is the bar that missed all five.
- [ ] **`00197` — the second ten-word title.** `Potential Energy Solid Statistical Mechanics Sublimation Curve System
  Temperature Thermal Energy The…` is the **14-word** title, and `00199`'s `Structure of Matter and Energy` sits above
  it. Owner: `title_shape` and `00322`.

**`00189`, `00191`, `00193`, `00194`, `00202`, `00203`, `00206`, `00207`, `00208`, `00210`, `00212`, `00213`,
`00217`, `00218`, `00219` — fifteen clean readings**

Each opens on a complete sentence with no interleave, no fused run, no split heading and no lost exponent. **Twenty
clean readings in the first 220 chunks**, against the triage's **163** in shape — so the two instruments agree on the
order of magnitude and disagree on the bar, which is the finding batch T recorded.

### V. The nineteenth visual batch — clean chunks 221 to 258, and the running head inside a date

**Three shapes of the interleave the word-splitting bar cannot see.**

- [ ] **The running head lands inside a date — 3 of 363 by a `\(\d{4}-?\s` bar.** `00228` p246 prints
  `Sadi Carnot (1796-1824)` and the chunk has `Sadi Carnot (1796- Heat ential Reflections on the Motive Power of Fire
  (1824)` — the head **`Heat`** lands between the two halves of one date, so `1796-1824` becomes `1796-` in one place
  and `1824` in another. `00214` and `00304` carry the same bar. Owner: `crates/extract`'s column reading. **This is the
  same damage as `00058`'s `fricFriction tion` at the character level**, and it is the reason the bar has to be a
  numeric one rather than a word one: a date is two four-digit runs and a hyphen, so a word-length rule cannot see it.
- [ ] **The running head lands inside a parenthetical — 41 of 363 by a `\([a-z] [A-Z][a-z]{3,} [a-z]` bar.** `00237`
  p249 prints `(Triple point is …)` and the chunk has `(Triple **Temperature** point is the temperature and pressure…)`.
  `00251` has `(the second) or megahertz…` opening on the unmatched half. **The bar is loose** — it also matches an
  ordinary parenthetical that happens to hold a capital — so **41** is an upper bound and `00237` and `00251` are the
  confirmed instances. Owner: `crates/extract`.
- [ ] **The running head lands inside a two-word phrase.** `00236` p248 prints `as the two parameters for temperature
  measurements` and the chunk has `the two parameters **Temperature** for temperature measurements`; `00250` p262 has
  `a spring is fixed in **Wave Motion** first spring is once again disturbed`. Owner: `crates/extract`. **`Wave Motion`
  is a two-word head splitting one word's phrase**, the same shape as `merGas Laws cury`.

**Four more losses in a sentence that is otherwise clean.**

- [ ] **`00251` p263 — `megahertz (MHz; 106 or 1 million cycles per second.)` for `10⁶`.** The **third** lost exponent
  after `105` on p30 and `kg/m3`, and the sentence is otherwise untouched. Owner: `crates/extract`'s superscript
  reading — the exponent is a raised glyph and the text layer takes it as a digit.
- [ ] **`00254` p266 — `assigned by the FCC (Federal Communications mission: for instance…`.** `(Federal Communications
  Commission)` is cut to `…mission` and the tail is spliced onto the body. Owner: `crates/extract`. **The second
  parenthetical cut after `00215`'s `of the 1823),`**, and the first where the cut is *inside* the parenthesis rather
  than at its closing mark.
- [ ] **`00255` p267 — `as with all AM, and this was the first type of commercial radio…`.** A fragment spliced, the
  third after `00215` and `00254`. Owner: `crates/extract`.
- [ ] **`00221` p237 — `(182419` for `(1824-1907)`, and `footpounds` for `foot-pounds`.** Owner: the same superscript
  and hyphen reading as `00230`'s `(18241907)`, which keeps the hyphen — so the bar catches both the cut and the whole.

**One heading cut, one clause with a word missing.**

- [ ] **`00223` — the title is cut short: `Transfers of Heat In`.** The page prints *Transfers of Heat: Conduction,
  Convection and Radiation*; **1 of 363** titles ends on a dangling function word, and this is it. Owner: `titles.rs`
  and `map.yaml`'s title. **A title is not a defect count — it is the edition's own label for the chapter**, and this
  one names nothing.
- [ ] **`00224` — `Heat means, convection. In fact, there are three methods heat is transferred:`.** Two damages: a
  glossary entry fused to the heading, and **a word dropped inside the clause** — `three methods in which heat is
  transferred` loses `in which`. Owner: `blocks_of` and the glossary leg. **The first instance where the chunk loses a
  word from inside a sentence rather than gaining one.**
- [ ] **`00239` — `er temperature readings than those offered by…`.** A truncated word at the chunk's head, the tenth
  after `cific`, `giv`, `petual`, `vate`, `ted`, `labora`, `ing upward`, `in cussion`, `turns the er`. Owner:
  `crates/extract`.

**`00229`, `00232`, `00238`, `00241`, `00242`, `00245`, `00246`, `00253`, `00257`, `00258` — ten clean readings**, each
opening on a complete sentence with no interleave, no fused run and no lost exponent. `00229`'s
`defined as 0K on the Kelvin scale` is the third glossary splice, counted in batch U's 46.

### W. The twentieth visual batch — clean chunks 259 to 295, and the caption split across two columns

**`00260` p272 is the interleave at its worst: a caption, a head inside one word, and a truncated word in one line.**

- [ ] **`00260` — `Upon passing through the stable equilibA BUNGEE JUMPER HELPS ILLUSTRATE A REAL-WORLD Oscillation
  rium position…`.** The page prints `…the stable equilibrium position…` with an all-caps caption beside it and the
  running head `Oscillation` in the third column. The chunk splits **`equilibrium` into `equilib` and `rium`**, keeps
  the caption whole, and lands the head between the two halves. Owner: `crates/extract`. **The single worst line the
  sweep has read**, and it is the same shape as `00058`'s `fricFriction tion` with a caption added.

**The caption splits and its tail lands on the body, three more times.**

- [ ] **`00267`, `00282`, `00283` — a caption's tail fuses onto the body.** `GRANDFATHER CLOCKS ARE ONE OF THE
  BEST-KNOWN man physicist Heinrich Rudolf Hertz (18571894)`; `…UTILIZES INTERFERENCE TO TUNE THE troughs align`;
  `THE RESULT WOULD BE BOTH CONSTRUCTIVE On the other hand, a husband and wife (or …`. Owner: the caption leg. **The
  seventh, eighth and ninth** of the caption-into-body class, and `00267` carries the lost date hyphen at the same
  time — `(18571894)` for `(1857-1894)`.
- [ ] **`00275` — `ON NOVEMBER 7, 1940, THE ACCLAIMED TACOMA NARROWS As its name suggests, resonance is a matter of
  **Resonance** one object or force "getting in tune with" another`.** The caption is cut at `NARROWS` and the head
  lands inside `a matter of … one object`. Owner: `crates/extract` and the caption leg. **Two damages in one line.**
- [ ] **`00290` — `SHOWN HERE IS A HOLOGRAM OF A ring from darkness to light.`** The caption is cut at `OF A` and its
  tail `A` becomes the body's first word. Owner: the caption leg. **The tenth.**

**The running head inside a sentence — six more, all in this batch.**

- [ ] **`00269`, `00277`, `00284`, `00291`, `00292` — the head lands between two words of one phrase.** `It so happens
  that the **For an object** oscillation, amplitude is…`; `the microwave oven, which **Resonance** cooks food
  without…`; `so is the sound **Interference** of both`; `gained wide**Diffraction** spread attention`; `Their work
  directly influenced **Diffraction** a breakthrough event`. Owner: `crates/extract`. **`wide … spread` in `00291` is
  the head landing between two halves of one phrase**, the closest the sweep has come to splitting a word without
  doing it.
- [ ] **`00268` — `in honor of nineteenth-century Ger Frequency If an object in harmonic motion…`.** `German` is cut
  to `Ger`, the head lands in the gap, and the next sentence is spliced. Owner: `crates/extract`. **A truncated word,
  the eleventh**, inside a phrase cut rather than at a chunk edge.
- [ ] **`00272`, `00280` — `RESONANCE Resonance Though people…` and `INTERFERENCE Interference When two or more
  waves…`.** Owner: `run-in-heading-fused` (**6**). **Measured over the body rather than the titles: 6 of 363 chunks
  carry a caps run and its own word in a different case** — `BUOYANCY Buoyancy`, `ENERGY\nEnergy`,
  `TEMPERATURE\nTemperature`, `HEAT\nHeat`, `INTERFERENCE Interference`, `THE\nThe` — of which **4 sit on separate
  lines** and are the heading-restates-the-caps-run class (**151**), not the fusion. The fusion is therefore **2**, and
  the batch P figure of **4** was measured on titles by a different instrument. Both figures stand at their own bar.
- [ ] **`00285` and `00286` — one sentence split across two chunks with a glossary definition landing in the gap.**
  `00285` ends `a car's leaky` and `00286` opens `crankcase, can produce a rainbow of colors`, with `The maximum
  displacement of particles in oscillation from a position of…` between them. Owner: `blocks_of` and the glossary leg.
  **The first instance where the gap is between two chunks rather than inside one.**
- [ ] **`00278` — a chunk of two glossary definitions and no heading at all.** `The maximum displacement of particles
  from their normal position during a single period of oscillation. One full repetition of oscillation.` Owner: the
  glossary leg. **The `00136` shape confirmed a second time**, and it is the only chunk in the batch with no body
  prose.
- [ ] **`00293` — `Thus, stereoscopic images grams convey the sensation…`.** `holograms` cut to `…grams`. Owner:
  `crates/extract`. **The twelfth truncated word.**

**`00259`, `00262`, `00266`, `00274`, `00281`, `00286`, `00288`, `00289`, `00295` — nine clean readings.** `00265` is
the reader's own named chunk and its title is `Frequency Harmonic Motion and Energy Kinetic and Potential Energy
Vibration` — **four headings in one title**, the class the sweep measured at **26 of 363** in batch Q; `00273` carries
the same shape at four.

### X. The twenty-first visual batch — clean chunks 296 to 330, and the letter-spacing inside the body

**Two of the sweep's largest classes now have a body-side instance.**

- [ ] **`00311` — `Ultrasonics ULTR ASON ICS The word ultrasonic combines…`.** The running head `Ultrasonics` is
  doubled *and* the body run is letter-spaced: `ULTR ASON ICS` for `ULTRASONICS`. Owner: `crates/extract`. **This
  locates `00320`'s letter-spacing root inside a body line rather than a display line** — the sweep's **363 of 366**
  page figure was measured on the page's own display type, and here the same spacing reaches the running text.
- [ ] **`00312` — `(kHz; 103 or 1,000 cycles per second) or megahertz (MHz; 106 or 1 million cycles per second.)`.**
  **Two lost exponents in one line**, `10³` and `10⁶`, in a chunk otherwise clean. Owner: `crates/extract`. **The
  fourth and fifth**, and the reason the `105`-class bar in `/tmp/cruncher-00331-clean.py` reads units and variables
  only — `103` and `106` are bare digits and no unit bar catches them, which is why this chunk is in the 269.

**The caption is spliced into a sentence whole, with its own tail cut.**

- [ ] **`00328` — `This in turn MAGLEV TRAINS, LIKE THIS EXPERIMENTAL ONE IN MIYAZAKI, JAPAN, MAY REPRESENT THE
  FUTURE OF would make possible a form of transport…`.** The page prints `This in turn would make possible…` with the
  caption beside it; the chunk splices the caption between the sentence's own halves and cuts the caption at
  `FUTURE OF`. Owner: the caption leg. **The eleventh**, and the **cleanest instance of the class** — the sentence is
  recoverable in full around it, which is what makes it fixable.
- [ ] **`00305` — `is a BECAUSE THE SOUND GENERATED BY A JET ENGINE CAN DAMAGE A PERSON'S HEARING, AIRPORT GROUND
  CREWS function of the relationships…`.** The same shape at the other end of the caption, cut at `CREWS`. Owner: the
  caption leg. **The twelfth.**
- [ ] **`00323`, `00324` — a caption cut at `ELECTROM` and at `PIECE`, with the body resumed mid-word.** `the object's
  magnetic THE RECORDING HEAD IS A SMALL ELECTROM…`; `…ON A PIECE **Magnetism** er, and a pair of like poles—for whom
  the line…`. Owner: the caption leg and `crates/extract`. **The thirteenth and fourteenth**, and `00324`'s
  `for whom the line` is a fragment with no antecedent.

**Three more heads inside a phrase, two more truncated words, and two fused words.**

- [ ] **`00315`, `00318`, `00325`, `00326`, `00327` — the head inside a phrase.** `a transducer equipped
  **Ultrasonics** with a specially cut piezoelectric crystal`; `clumps of fog and **Ultrasonics** mist off a runway`;
  `Earth's magnetic field describes a current l…`; `those atoms **Magnetism** emit bursts`; `a cutting head that
  responded to **Magnetism** vibrations`. Owner: `crates/extract`. **The fifteenth to nineteenth** of the
  mid-phrase class, and `00325` carries **three** at once — `opposing poles attracts one anoth` cut, the head
  mid-sentence, and a second column's sentence interleaved.
- [ ] **`00316` — `("quiet mode" (20,00050,000 Hz)` and `"loud Ultrasonics mode"`.** The hyphen of a numeric range is
  lost — `20,000-50,000` becomes `20,00050,000` — and the head lands **inside a quoted term**. Owner:
  `crates/extract`. **A third date-hyphen loss after `00221` and `00267`**, and the only case of a head inside
  quotation marks.
- [ ] **`00308` — `allow the astronaut to hear tions via microphone…` and `the vacuum of deepspace`.** A truncated
  word and a fused one in the same chunk. Owner: `crates/extract`. **The sixteenth truncated word**, and `deepspace`
  joins `SCIENCEOF`, `wavemotion` and `footpounds` as the letter-spacing root in running text.
- [ ] **`00300` — `The Doppler Effect in Light Waves So far the Doppler effect has been discussed… but Doppler The
  maximum displacement of a vibrating material. In wavemotion, amplitude is…`.** A heading, a glossary definition
  spliced into a sentence, and `wavemotion`. Owner: `blocks_of` and the glossary leg. **`wavemotion` is the
  fourteenth** instance of the fused-word family, and the first inside a glossary entry rather than a heading.
- [ ] **`00307` — `because ears do not Sound is a form of energy: thus, when an automobile…`.** A sentence cut before
  its verb and a new sentence spliced in. Owner: `crates/extract`. **A sentence cut mid-clause**, the first the sweep
  has read where the cut is before the object rather than after it.
- [ ] **`00302`, `00320` — a figure and no body at all.** `![figure](figures/p00305-00.png)` alone in `00302`, and
  `![figure](figures/p00323-00.png)` alone in `00320` — **`00320` is the reader's own named chunk and page p323**, the
  composite page the reader's decision 3 covers. Owner: `UnresolvedFigure` (`shape.rs:147`). **The reader's
  decision-3 composite class is now seven members** — `00007`, `00039`, `00130`, `00153`, `00178`, `00302`, `00320` —
  and both of the new ones are pages the plan named.

**`00296`, `00297`, `00298`, `00299`, `00303`, `00304`, `00309`, `00313`, `00317`, `00321`, `00322`, `00330` — twelve
clean readings.** Thirty-two clean readings over the first 330 chunks, against the triage's **163** in shape.

### Y. The twenty-second visual batch — clean chunks 331 to 360, the end of the set, and two corrections

**The head embedded in a word, a third time, in a one-word head.**

- [ ] **`00356` — `Though each occu Luminescence trary about the order in which…`.** The page prints one word and the
  chunk has it in two pieces with the head between. Owner: `crates/extract`. **The third of the purest form**, after
  `00058`'s `fricFriction tion` and `00181`'s `merGas Laws cury`, and the first where the head is **one word** rather
  than two — `Luminescence` is longer than the word it lands in, which is the same failure as `mercury`.
- [ ] **`00357` — `There is nothing arbiMODERN UNDERSTANDING OF LUMINESCENCE OWES will emit light of a given
  frequency…`.** A caption spliced in and `arbitrary` cut to `arbi`. Owner: the caption leg. **Two damages in one
  line**, the caption's tail landing where the word's own letters were.

**Six more heads inside a phrase — the mid-phrase class reaches 25.**

- [ ] **`00347`, `00348`, `00350`, `00351`, `00345`, `00359` — the head `Light` landing between two words.**
  `might have aspects of a wave phenomenon, and **Light** his experiments indicated`; `so powerful that exposure
  **Light** to even the minuscule levels`; `Red mixed with blue creates **Light** purple, blue mixed with yellow makes
  green`; `Because virtually all fuels came **Light** from edible sources`; `a prism could be used for the diffusion
  of light **Light rays**—in particular, to produce an array of colors`; `**Luminescence** of colors. Yet, because they
  are fluorescent…`. Owner: `crates/extract`. **`creates purple` split by one word** in `00350` is the tightest
  instance in the set, and `00359` is the head at a chunk's own head with a fragment after it.
- [ ] **`00332` — a caption spliced into a sentence at `a gap in a`.** `Hertz shone an ultraviolet beam on the
  negatively charged side of a **THE HUBBLE SPACE TELESCOPE INCLUDES AN ULTRAVIOLET LIGHT INSTRUMENT CALL**…`. Owner:
  the caption leg. **The fifteenth**, and the caption is cut at `CALL`.

**Two more glossary shapes and one symbol losing its case.**

- [ ] **`00341` — `In wavemotion, amplitude is the "size" of a wave … One complete oscillation. In wave motion, this…`.**
  **The same term fused and spelled correctly in one chunk.** Owner: `crates/extract` and `blocks_of`. **The
  letter-spacing root proved from inside one chunk**: `wavemotion` and `wave motion` are both present, so the damage
  is the spacing and not the word, which is what `00320`'s root claim needed.
- [ ] **`00342` — a chunk of three glossary definitions and no heading.** `Motion that is repeated at regular
  intervals. These intervals are known as periods. A wave in which a uniform series of crests and troughs follow one
  after the other…`. Owner: the glossary leg. **The third of the `00136` shape**, after `00136` and `00278`, and the
  largest of the three.
- [ ] **`00353` — `THE BEAM OF A MODE LOCKED, FREQUENCY DOUBLED ND YLF LASER IS REFLE…`.** The caption is cut at
  `ND`, so **neodymium's chemical symbol `Nd` loses its case** and becomes `ND`. Owner: the caption leg. **A symbol
  rather than a word**, which no word-level rule will catch, and the reason the class needs the page's own glyphs.
- [ ] **`00335` — `closer to 105 centimeters (about 328 ft)` for `10⁵`.** Owner: `crates/extract`. **The sixth lost
  exponent**, and the one the clean filter's own bar was written for (`105` appears in the batch H figure) — the filter
  reads unit strings, and `105 centimeters` carries no unit token the bar names.
- [ ] **`00339` — `it is, culated using the simple formula d = vt`.** `calculated` cut to `culated`. Owner:
  `crates/extract`. **The seventeenth truncated word.**

**Two corrections to figures the sweep and the plan both carried.**

- [ ] **`00300` and `00341` carry the identical title `Wave Motion Terminology Definitions`.** Re-measured over
  `map.yaml`: **exact duplicate titles are 7, over 5 distinct titles** — `Imprint` ×4, `Copyright` ×2,
  `Mechanical Advantage and Simple Machines` ×2, `The Hydraulic Press` ×2, `Wave Motion Terminology Definitions` ×2.
  The plan carried **25**. **Four of the seven are front-matter labels**, which round 2's one-entry-per-page split
  created, so the title duplicates the sweep can fix are **3**, and `The Hydraulic Press` is the reader's own named
  chunk `00164`. Owner: `titles.rs`. **The figure is smaller than the plan's and the difference is stated**, not
  smoothed: the plan's **25** was counted at the **357** before round 2 moved `map.yaml`.
- [ ] **The bare-digit power is 162 of 363 by a bar that also matches ordinary numbers.** `\b10(\d)\b` returns `102`,
  `100`, `107` from prose that has no power at all, so **162 is an upper bound** and the confirmed instances are
  `00335`'s `105`, `00312`'s `103` and `106`, `00251`'s `106` and `m3`-class units. Owner: `crates/extract`. **The
  bar has to read the raised glyph**, which the text layer does not carry — `10⁶` arrives as `106` and nothing in the
  string says a power was there.

**`00331`, `00333`, `00334`, `00336`, `00340`, `00344`, `00346`, `00352`, `00355`, `00358`, `00360` — eleven clean
readings, and the sweep is at the end of the set.** Forty-three clean readings over all 363, against the triage's
**163** in shape and the scanner's **269** carrying none of the nine named classes — so the reading finds damage in
chunks three instruments had cleared, which is the finding the whole sweep exists for.

### Z. The fix list — every rule, its count, and the two that are too small to generalise on

**The test the reader gave, 2026-12-17:** *"if the rule can apply to every PDF (generalize) then you apply it, if you
are building a custom rule JUST for this ebook, then we are working in the wrong way."* So each line below is stated
as a class of PDF and not as an instance of this book, and **the counts are this book's — they are gates, not rules.**
A rule written as *fix `SCIENCEOF`* would be bespoke; the rule is *a tracked letter run is one word*.

**Cost** is what a rule needs to land: **D** for deterministic and already in the tree, **V** for the vision leg the
route owns, **M** for the model endpoint, **L** for a download the reader has not approved. Rules are ordered by cost,
not by count, because the reader's standing instruction is that *the stages needing a decision come earlier and the
ones running for hours come later*.

#### The glyphs — `crates/extract`

| # | Rule, stated as a PDF class | Owner | Count on this book | Cost |
| --- | --- | --- | --- | --- |
| 1 | **A tracked letter run is one word.** Letter-spacing puts a space between glyphs, so the text layer carries the word in pieces. | `crates/extract` | **363 of 366** pages carry it; **14** fused words confirmed (`SCIENCEOF`, `ULTRASONICS`, `wavemotion`, `deepspace`, `footpounds`) | **D** |
| 2 | **A raised glyph is an exponent, not a digit.** `10⁶` arrives as `106` and nothing in the string says a power was there. | `crates/extract` | upper bound **162 of 363**; confirmed `00335` `105`, `00312` `103` and `106`, `00251` `106`, `m3`-class units | **D** |
| 3 | **A hyphen survives inside a numeric range or a date.** | `crates/extract` | **3** (`00221` `(182419`, `00267` `(18571894)`, `00316` `20,00050,000`) plus the `\(\d{4}-?\s` bar at **3** | **D** |
| 4 | **A symbol keeps its case.** `Nd:YLF` arrives as `ND YLF`. | `crates/extract` | **1** (`00353`) | **V** — **one-off, unmeasured** |

#### The reading order — `crates/extract`

| # | Rule | Owner | Count | Cost |
| --- | --- | --- | --- | --- |
| 5 | **A running head is furniture and leaves before the columns are read.** The largest family the sweep found. | `crates/extract` | exposure **278 pages**, incidence **23** chunks + **19** mid-phrase + **3** inside a word | **D**, then **V** |
| 6 | **A caption is placed with its figure and never inside prose.** The second largest. | the caption leg | **114** paragraphs in **105** chunks by the module's own class, **91** by an independent bar, **15** named | **D**, then **V** |
| 7 | **Reading order across columns comes from the page, not the stream.** | `crates/extract` | **325 of 366** pages carry three text blocks on one line | **D** |

#### The page's hierarchy — `crates/chunk`

| # | Rule | Owner | Count | Cost |
| --- | --- | --- | --- | --- |
| 8 | **A display title is the page's heading and its sub-heads nest under it.** The page prints two levels; `blocks_of` (`chunk.rs:285`) flattens them to one. | `blocks_of` | **156** stacked pairs over **181** chunks; **7** composite members | **D** |
| 9 | **A heading that restates the title and has no body under it is furniture.** | `title_shape` | **151** in **139** chunks; **54** of the wider family carry no body | **D** |
| 10 | **A list page is a list.** | `yolo26`, then a rule | **79** `•` glyphs on **34** pages against **1** list line in the **363** chunks | **L** — the weights are **already on disk** (`models/yolo26-doc-layout/yolo26s_doc_layout.pt`, **20 481 925 B**), so what is missing is the runtime: a `.pt` needs `torch` to export to `.onnx`, and the venv has no `torch`, which is the blocker `00286` recorded |
| 11 | **A contents page's dot leaders become entries.** | `front_matter::dot_runs` | **44** entries on one line, against `MIN_ENTRIES = 40` | **D** |

#### The metadata — `crates/cli`, `map.yaml`

| # | Rule | Owner | Count | Cost |
| --- | --- | --- | --- | --- |
| 12 | **The page range comes from `map.yaml`, never off the chunk's own text.** A code bug, not a reading. | `polished.rs:152` | `page-range-absent` **363** | **D** |
| 13 | **A front-matter page carries its own kind.** | `front_matter::kind_of` | **7 of 8** labels on the wrong page, **6** carrying 2 000+ chars of body | **D** |
| 14 | **Duplicate titles are settled once.** | `titles.rs` | **7** duplicates over **5** titles, of which **4** are front-matter labels and **3** are titles | **D** |

#### The titles — `crates/cli/src/titles.rs`

| # | Rule | Owner | Count | Cost |
| --- | --- | --- | --- | --- |
| 15 | **A title carries no heading, no glued run and no sentence.** | `title_defects` | **26 of 363** not in title case, **4** with a doubled word, **7** carrying a sentence, **3** ending in `…`, worst **15 words** | **D** |
| 16 | **A title is not cut short.** `Transfers of Heat In` for *Transfers of Heat: Conduction, Convection and Radiation*. | `titles.rs` | **1** (`00223`) | **D** — **one-off, unmeasured** |

#### The seam — `crates/chunk/src/seam.rs`

| # | Rule | Owner | Count | Cost |
| --- | --- | --- | --- | --- |
| 17 | **A sentence continues across a page break when the fragment ends on a mark and the next page opens lower-case.** `is_continuation` needs the next line *indented*, and on a two-column page every line sits at the column edge. | `seam.rs` | **66 of 365** page breaks | **D** |

#### The figures — `crates/chunk`, `crates/cli`

| # | Rule | Owner | Count | Cost |
| --- | --- | --- | --- | --- |
| 18 | **An image sits beside its caption and carries its ppi.** | `figures::cite` | **137** images-at-end; **15 of 154** URL runs unclosed in **11** chunks | **D** |
| 19 | **An ornament is marked as the page's graphic, not a content picture.** | `UnresolvedFigure` (`shape.rs:147`) | **7** composite members | **V** |

#### The words and the glossary

| # | Rule | Owner | Count | Cost |
| --- | --- | --- | --- | --- |
| 20 | **A word cut at a chunk edge is restored, not carried.** | `crates/extract` | **17** truncated words named | **D** |
| 21 | **A parenthetical is not spliced into a sentence at its own half.** | `crates/extract` | **4** (`00215`, `00251`, `00254`, `00255`) | **D** |
| 22 | **A glossary entry is an entry with its heading, not a sentence fragment.** | the glossary leg | upper bounds **46** and **145**; confirmed `00136`, `00209`, `00229`, `00278`, `00342` | **D** |

**Two of the twenty-two are too small to generalise on, and they are flagged rather than hidden.** Rule 4 has **one**
instance and rule 16 has **one**. Both are general *in kind* — every PDF has symbols and every title can be cut — but
with one instance I cannot tell a rule from a coincidence, so each is written as **one-off, general in kind,
unmeasured** and lands last, behind the ones with a count.

**The bespoke part, named where it lives.** `/tmp/cruncher-00331-clean.py` carries a hard-coded list of this book's
fused words (`onequarter`, `scienceof`, `nondimpled`). That is a **scan filter written to find instances**, not a rule,
and it does not ship: the shipped form of rule 1 is the class, not the word list. Same of the nine detectors — they
are the instrument, and their word lists are this book's.

- [ ] **Every rule above is stated as a PDF class and not as an instance of this book.** Checked line by line against
  the reader's test. **Twenty-two rules, two flagged as one-off, none bespoke.**
- [ ] **The rules are ordered by cost, not by count**, so the stages needing the reader's decision come first and the
  ones running for hours come last. **Twenty are `D`**, four need **`V`**, one needs **`L`** — and rule 10's `L` is a
  **runtime, not a model**: `yolo26s_doc_layout.pt` is already on disk at **20 481 925 B**, so what is missing is
  `torch` to export it to `.onnx` for the `ort` the tree already runs, and nothing new is downloaded for it.
- [ ] **Every figure is re-measured after the fix, not assumed** — the reader's standing rule, and the reason each
  rule carries its own count before it carries a fix.

### AA. The reader's three decisions, 2026-12-17, and the round they scope

**The sweep is finished and the fixing begins, on three decisions the reader took.** All three were asked as a choice
and all three took the recommended option, so the record is short and the reasoning is in §Z.

- [ ] **The first fix round carries the four largest families, not all twenty rules.** Rules **5** (a running head is
  furniture), **6** (a caption sits with its figure), **8** (a display title is the page's heading and its sub-heads
  nest under it), **9** (a heading restating the title with no body is furniture) plus the two metadata rules **12**
  (the page range comes from `map.yaml`) and **13** (a front-matter page carries its own kind). Counts **278 / 114 /
  156 / 151 / 363 / 7-of-8**, all deterministic. **Six rules, not twenty**, so a number that goes up after the round
  can be attributed to one of them — and the remaining sixteen boxes stay open in this file rather than being closed
  by a round that did not reach them.
- [ ] **The vision leg reads 41 pages: the 34 list pages and the 7 composites.** The two classes a picture settles and
  the text layer cannot: which lines are list items (**79** `•` glyphs against **1** list line in the chunks), and
  whether a page is a title over a list with an ornament. **Cached per page**, against the **2.6%** drift, so a
  re-run costs nothing. The **6** page images read so far — p4, p8, p16, p19, p24, p323 — are the only vision reading
  the sweep has, and §Z's rule 4 is the case they could not have settled: `ND YLF` for `Nd:YLF`.
- [ ] **`yolo26` is exported to ONNX now.** The weights are already on disk
  (`models/yolo26-doc-layout/yolo26s_doc_layout.pt`, **20 481 925 B**), so nothing new is downloaded; what is missing
  is `torch` to export it, and the venv's interpreter is **Python 3.14** (`portable_tools/venv_data_cruncher/`).
  `ort` is already in the tree and runs `models/inference.onnx` in process, so the route is an export and not a
  second runtime.

- [x] **Rule 10 is measured out: `List-item` peaks at 0.170 on the 34 bullet pages, against `Text` at 0.973.** The
  export ran (`models/yolo26-doc-layout/yolo26s_doc_layout.onnx`, **38 387 461 B**, opset 18, input
  `(1,3,1024,1024)`, **11 classes** confirmed from the model itself — `Caption`, `Footnote`, `Formula`,
  `List-item`, `Page-footer`, `Page-header`, `Picture`, `Section-header`, `Table`, `Text`, `Title`), and the
  thresholded run over the 34 pages found **0** `List-item` boxes against **79** `•` glyphs and **1** markdown list
  line in the **363** chunks. Every page does get detections, so the model reads the pages and the class is simply
  not among what it finds: `Text` 73–133 boxes a page.
  **The unthresholded re-measurement decides it rather than leaving it ambiguous** — best score per class over the
  same 34 pages: `Text` **0.973**, `Picture` **0.928**, `Caption` **0.827**, `Section-header` **0.758**, `Title`
  **0.601**, `Page-header` **0.365**, `Page-footer` **0.204**, `Formula` **0.184**, **`List-item` 0.170**, `Table`
  **0.141**, `Footnote` **0.009**. `List-item` is the weakest class above `Footnote` and its best score is a third
  of the bar, so the class does not fire on this book and the bullets sit inside `Text` boxes. **The reader's
  decision 2 — `yolo26` first, then a rule — has its first half measured as yielding nothing**, so what is left is
  the rule, written on the `•` glyph and not on a model.
  **The same measurement keeps `yolo26` for the other rules**, and that is the part worth having: **`Caption` 0.827
  and `Section-header` 0.758** are the two classes this book's defects are made of — rules 5, 6 and 8 — and both
  fire strongly where `List-item` does not.

- [x] **Rule 8's owner is a *position* test and not a label test, and the page's width is not on `PageText`.**
  Read while the title pass ran, and it changes what rule 8 costs. `TITLE_LABELS`
  (`crates/chunk/src/regions.rs:54`) is **`paragraph_title` alone**, and `doc_title` is excluded on purpose: on
  p9 the model labels the running head's box `doc_title` at **y 82–103**, so taking it would promote **48** running
  heads to headings. p22 is the counter-case — `REAL-LIFE` / `APPLICATIONS` read as `doc_title` at **0.870**, and
  there it *is* a sub-title. So one label carries both a running head, a display title and a column head, and the
  difference is the box, not the word.

  **`Region` carries the box** — `x`, `y`, `right`, `bottom` in points from the top-left
  (`crates/extract/src/engine/layout.rs:59-70`) — so the distinction is derivable. **But `PageText` carries no
  page geometry** (`crates/extract/src/lib.rs:78-137`: `n`, `text`, `ocr`, `images`, `folio`, `indents`,
  `columns`, `regions`), and `columns` is `Vec<Vec<String>>`, lines with no coordinates. The width exists during
  extraction — `engine::layout:207` converts against `pdf_page.width()` — and is dropped at the boundary.

  **So the test is relative and needs no new field:** a display title is wider than any body column's text box, so
  a `doc_title` whose `right - x` exceeds the widest `text` region on the page is the page's heading and one inside
  a column is a sub-title. **Measured before it is written**, on p8 and p323 against p9 and p22 — the two the plan
  named and the two the label's own record names. Owner: `blocks_of` (`crates/chunk/src/chunk.rs:285`).

  **Measured 2026-12-18, and the relative test is half right.** p8's `doc_title` runs **126 → 944** against the
  widest `text` box at **508 → 953**; p323's runs **126 → 948** against **471 → 954**; both wider, both carrying no
  prose. But **p9's runs 189 → 955 against 551 → 955 and is wider too**, and it is the running head — the case the
  exclusion was written against. So width alone does not separate them, and the second half of the gate is the one
  `page_class::classify` already reads: **no prose**. p9 carries an `abstract` and two `text` bodies; p22's `doc_title`
  runs **729 → 1006**, narrower than its own column's text box at **726 → 1128**. §AH carries the table.

**One fact the round has to work around, recorded before it starts.** The endpoint holds **one model at a time** and
the resident one is **`Gemma-4-E4B-Q6_K_P`** (`curl :8080/v1/models`), against the plan's reader advice of
**Qwen 4 35B A3B** and the session memory's **LFM2.5-8B**. The vision pass needs a **vision-capable** model resident,
and swapping is the reader's own action, not the agent's — so the 41 pages are read when a vision model is up, and
the deterministic rules run beside it rather than waiting on it. That is the reader's standing ordering rule applied
to this round: **the stages needing a decision come earlier, and the ones running for hours come later.**

### AB. The first two rules of the fix round, measured on the carried chunks — 2026-12-17

**Rule 15 — a title carries no glued run. Landed**, `crates/chunk/src/title_shape.rs`, `Fix::joined` and
`joined_tail`. The measurement that put it there: over the **363** carried chunks **17** titles are two of the
chunk's own headings printed back to back, and **10** of them have a second half of at least two words —
`Coordinates and Axes The Triple Point`, `Momentum and Inertia Mass and Weight`, `Three Types of Energy Kinetic and
Potential Energy Formulae`, `Mechanical Waves In Tune and Out of Tune`. Every one checked is `title_generated: true`
in `map.yaml`, so the join is an artefact of the naming pass and not of the page, and the page keeps both headings:
the title takes the first and the chunk's own `## ` sections carry the rest.

- [x] **The bar is two words and not one, and the seven it excludes are wrapped headings.** `17 → 10` under the bar:
  the excluded set is a single-word tail — `Buoyancy: Volume and` + `Density`, `DENSITY AND VOLUME` + `Mass` — which
  is one heading printed on two lines, and cutting it leaves `Buoyancy: Volume and`, a title **cut short**, which is
  rule 16's own defect. Two tests: the join keeps the first heading and the second stays in the chunk; the
  single-word tail leaves the chunk byte for byte. `cargo test -p chunk` **266 passed, 0 failed**.

**Rule 5 — the running head is furniture. Measured, and the measurement moves its owner.** Over the **314** carried
chunks that print a title and a heading, **142** carry a `## ` heading restating the title's leading 1–4 words, of
which **31** are exactly equal — rule 9's duplicate class — and **0** carry no body under them.

- [x] **So the "furniture" reading does not fire on this book, and rule 9's gate is not too tight.** A head that is
  dropped only when nothing is under it fires on **0** of the **142**, which is the same shape rule 9 measured
  (**14 of 14** duplicates carry a body). The heading is the section its prose belongs to. Rule 5's owner is
  therefore **not** the chunk's heading list: the running head arrives as a `header` region
  (`regions::ROUTER_FURNITURE` carries `header` beside `FURNITURE_LABELS`) and leaves in `crates/extract`, before the
  columns are read — which is why the sweep's own figure of **151 in 139** never reached a chunk-side rule.

**Rule 14 — duplicate titles are settled once. Landed**, `crates/cli/src/titles.rs`, `settle_repeats`. Rule 13
already took **4** of the **7** off the body pages, so what is left is measured on the carried `map.yaml`:

- [x] **3 titles carried twice, 3 extra copies, over 363 entries** — `Mechanical Advantage and Simple Machines`
  (pp. **156, 157**), `The Hydraulic Press` (pp. **159, 166**) and `Wave Motion Terminology Definitions`
  (pp. **303, 344**). Down from the sweep's **7 over 5** by rule 13 alone, and the figure is re-measured rather
  than assumed.
- [x] **The distinguisher is the page and not the chunk's own heading, and the pair that says so is `00300`/`00341`.**
  Both are key-terms pages and their own first headings are the **same** word — `AMPLITUDE`, `CYCLE` — so a heading
  cannot tell them apart. The first copy keeps the name and every later one carries `(p. N)`, the fact the citation
  already names; an entry with no page keeps the name rather than taking a suffix that says nothing. `generate` now
  carries each title's **entry index**, because a title the endpoint did not answer for is absent from the result
  and the position in the list is not the position in `entries`. Two tests, `cargo test -p cli` **67 passed**.

## The method, stated, so the rest of the book is not read twice

**A batch that adds no new class is reported as such**, and the remaining pages of that shape are then covered by the
count rather than re-read page by page. **From batch M the page is read, not inferred**:
`pdftotext -f N -l N -layout` answers *what the page prints* in under a second and costs no image, so a claim about
the page is checked against the page's own text layer and the damage attributed to the stage that produced it. That
is what moved `trast` and `it should not surprising` out of `crates/chunk` and into `crates/extract`.

**What the sweep is for is the classes the in-chunk rules cannot see** — the relationship between a page and its
chunk. Sixteen batches over **127** pages have produced **eleven** of them:

| Class | Measured | Owner |
| --- | --- | --- |
| **The running head inside a sentence** | **8** instances over **101** pages, one paragraph carrying two; the page shows the head printed as its own block above the columns | `crates/extract`'s column reading |
| **The split heading** | **8** instances over **37** pages, then **2 more inside one chunk** over **46** | `blocks_of`, `00324` |
| **The lost exponent, superscript, subscript, radical, Greek letter** | **6 of 29** chunks, then a fifth shape at `00045`; **205** `inline_formula` regions never reach a chunk | the new formula class |
| **The caption fused into a paragraph** | **4** instances, the first split by the other column on the same page | the caption leg, `00321` |
| **The title carrying a sentence** | **7 of 363**, the `…` grep finding **3** and a clause marker finding **11** with 2 named false positives | `title_shape`, and the page's own `doc_title` |
| **The title not in title case** | **26 of 363**, against the **13** all-caps — **13** of them are whole titles in sentence case | `title_shape` |
| **The run-in fusion doubling a word** | **4 of 363** titles carry a doubled adjacent word, all four of them the fusion | `title_shape` and the furniture leg |
| **The truncated or mid-word fragment** | **5** — `cific`, `giv`, `petual`, `vate`, `ted` | `crates/extract`, `seam` |
| **The lost hyphen inside a compound or date** | **6** — `(15961650)`, `(15711630)`, `base2`, `up-anddown`, `steepparabola`, `AfghanSoviet` | **`00320`** |
| **Unclosed angle-bracket URLs** | **15 of 154** runs, **11** chunks — a whole-book figure, no reading required | the bibliography leg |
| **The invented word** | **1** — `## ADVISORY BOARD TITLE` on a page printing `ADVISORY BOARD` | `title_shape` |
| **The front-matter label on the wrong page** | **7 of 8** labelled chunks, **6** carrying 2 000+ chars of body prose | `front_matter::kind_of`, `assess.rs` |

The families already counted over all **363** by `defects.tsv` are not re-measured visually; they are re-measured
after each fix.

### AC. Rule 11 — the contents page's entries are one per line, measured on the carried chunks — 2026-12-17

**Landed**, `crates/chunk/src/contents.rs` wired at `chunk.rs`'s prose arm, commit below. The measurement that put
it there is the page's own, and it moved the owner: `crates/chunk/examples/furniture.rs -- --pages 4-7` prints page
4's **56** lines and then what `kept_lines` keeps — the entries arrive **one per line** (`Frame of
Reference....................... 3`, `Kinematics and Dynamics ............... 13`) and the passage that merged them
is `join_lines`, not the text layer. So the fix is not a contents reader; it is the assembly reading the page's own
line as one entry.

| Figure | Before | After |
| --- | --- | --- |
| Entries on `00003` | **20**, in **9** paragraphs | **41**, one item each |
| Longest paragraph on `00003` | **637** characters, **11** leaders | **118** |
| Section names inside a paragraph | **2** (`KINEMATICS AND PARTICLE DYNAMICS`, `STATICS`) | **0** — all nine stand as `## ` |
| Page numbers the join cut | `Momentum … 3`, `Temperature … 23`, `Wave Motion … 25` | **37**, **236**, **255** |
| Chunks changed over the **363** | — | **1** |

**The bar is measured against the whole entry and not against the page it was written for.** Over the **363** carried
chunks **0** lines outside `00003` carry a leader, at a one-leader bar and at a two-leader bar alike, so the
generalisation costs nothing where it does not apply — and the page's own entry lines carry **one** each, which is
why a two-leader bar was wrong: it glued `Acoustics … 311` to `Ultrasonics … 319` as one line. A run of spaced dots
is **one** leader and not many, because the type sets one column of dots (`Magnetism . . . . 331`).

**What the fix leaves on the page, named and not absorbed.** The front entries are still promoted to headings
(`## Introduction……v Advisory Board ……vii`), `CONTENTS` still ends the chunk, and one entry is wrapped across two
lines (`Mechanical Advantage and` / `Simple Machines …… 157`) — the last is filed as a new box, and the first two
are the boxes the same section already carries.

### AD. The cycle over the carried chunks, and the two classes that went up — 2026-12-17

The run carries rules **11**, **14** and **15**; the cycle is the reader's: carry, `--build-index` (**built**, 363
chunks), `--verify-archive` (**verified**), `--assess-entry`. **139** in shape, **224** defecting, **15** classes,
**1 346** rows.

**The largest movement is not this round's, and the cause is named rather than absorbed.** The chunks carried
before this one hold **0** footnote lines; these hold **150** over **60** chunks, which is `00328`'s own figure —
the earlier carry was made from a binary that predated opencode's merge. So every class below moves against a
baseline that did not have the footnote leg, and the two that went up are read against it:

| Class | Before | After | Read |
| --- | --- | --- | --- |
| `contents-entries-glued` | **1** | **0** | **Rule 11.** The class is gone from the reading — 15 classes against 16 |
| `images-at-end` | **137** | **78** | The figure is no longer the chunk's last line; the footnote lines land after it |
| `caption-fused-into-prose` | **105** | **104** | Gained **14**, lost **15** — moved, not fixed |
| `title-glued` | **122** | **114** | Rules 14 and 15 |
| `stacked-headings` | **95** | **80** | |
| `no-section` | **49** | **41** | |
| `paragraph-ends-on-a-word` | **140** | **174** | **Up.** Gained **41** chunks, lost **7**; round 5's gate is 180, so it is under it |
| `opens-mid-sentence` | **34** | **45** | **Up, and over the gate.** Gained **13**, lost **2**; round 5's gate is **34** |

**`00028` is the worked example of why the two readings are not comparable.** Before: `stacked-headings`,
`images-at-end`, `caption-fused-into-prose`, `page-range-absent`. After: `paragraph-ends-on-a-word` **3**,
`page-range-absent`. The caption `THE ANSWER LIES IN ITS CURVED HULL…` became `28): Volume the volume of other
straight-sided objects…` and three `Footnote (p. 29):` lines were appended under the figure — the same page read by
a leg the earlier carry did not have.

**Rule 14's own defect, found on the carry and fixed** (`284b2ed`): the title becomes the chunk's file name through
the archive's sanitiser, which turns `(` and `)` into `_`, so `(p. 344)` landed as
`00341_Wave Motion Terminology Definitions _p_ 344.md` — a space inside a name and two stray underscores in the one
place the reader opens. The suffix is `p344` now.

### AE. Rule 3 — a parenthesised year range keeps its separator — 2026-12-17

**Landed**, `crates/chunk/src/ranges.rs`, wired over the whole chunk at `close_every_chunk`. The fix list carried
**3**, taken off the `\(\d{4}-?\s` bar; the class is larger than the instances that bar caught. Measured over the
carried **363**: **36** parenthesised runs of eight digits and **all 36** split into two years between 1000 and
2999 — `(1596-1650)`, `(1564-1642)`, `(1831-1879)`, `(1642-1727)`, `(1824-1907)`, `(1857-1894)`, `(1856-1943)`.

| Figure | Before | After |
| --- | --- | --- |
| Plain eight-digit parenthesised runs | **36** | **0** |
| Parenthesised ranges carrying a separator | **225** | **261** |
| Chunks changed, against the same build without titles | — | **31**, and **all 31** differ by the range fix and nothing else |

**The bar is the run's own shape and not the book's subject matter**, which is the reader's test: eight digits,
splitting 4/4, both halves years. An ISBN, a catalogue number and a decimal are left alone — `2001050121` is ten
digits, `48331-3535` already carries its hyphen, `3.141592` is not inside parentheses, `(p00002-00.png)` is a
figure's own name. **What is not here:** a run that is not eight digits — `(182419`, one of the fix list's own —
is left as it arrives, because `182419` is `1824-19` and `182-419` and nothing in the string says which.

### AF. Rule 1 — a tracked letter run is one word, and the count in §Z does not reproduce — 2026-12-17

**Landed**, `crates/chunk/src/tracking.rs`, wired over the whole chunk at `close_every_chunk` beside rule 3, so
neither pass can be undone by an assembly rule landing after it. The repair is the page's own complete copy of the
word, which `crates/chunk/src/headings.rs` already makes in the other direction against a title.

**The measurement is in `crates/extract/examples/tracking.rs`**, because §Z's figure for this rule was taken on the
display type and the character reading does not reproduce it. Three readings were taken over the reference book's
**365** pages and **29 441** lines, and each one is written down with what it caught:

| Bar | What it found | Verdict |
| --- | --- | --- |
| Four or more consecutive short tokens in the text | **10 630** runs | **Prose.** `["Where","to","Learn","More"]`, `["It","is","easy","to"]` — `the`, `and`, `of`, `one` are short and prose scatters them |
| Every word gap wider than every letter gap, per line | **398** lines on **365** pages | **365 of them are the printer's slug** (`set_vol2_sec1 9/13/01 12:22 PM Page 8`, word gap **5.5** against letter gap **4.9**), leaving **33** |
| The page's own complete copy of the word, per chunk | **32** instances over **25** shapes | **The defect.** Every one is a real tracked fragment |

**So §Z's `363 of 366 pages` is corrected to `32 instances over 25 shapes`**, and the correction is the finding: the
page prints the word complete beside the tracked copy, which is a fact the text layer already carries and needs no
geometry, no dictionary and no vision leg.

| Figure | Before | After |
| --- | --- | --- |
| Capital fragment pairs, at the bar the fix reads | **25** over **19** shapes | **0** |
| `STANDARDIZAT ION`, `SOC IETY` (p14's own line) | **2** | **0** |
| Chunks changed, against the same build with titles | — | **26** of **363**, and **all 26** differ by this fix and nothing else |
| `caption-fused-into-prose` | **104** | **103** |
| Defect rows | **1 346** | **1 345** |
| In shape / defecting | **139 / 224** | **139 / 224**, unchanged |

**The A/B is a re-assess of the previous chunks, not a remembered figure**: the old **363** were put back into the
entry and the triage re-run, giving **139 + 224** and **1 346** rows, so the one class that moved is measured against
the same build rather than against an earlier round. **No class went up.** The `153 / 210` split in §Verification is
the title pass's, not the previous carry's, and the difference between them is not this rule.

**`QUASI-STATES` is the one shape the loose bar counted and the fix does not touch**, and the reason is the page: the
heading prints `QUASI-STATES.` with its hyphen and the body carries `quasistates`, so the pair is not separated by
whitespace alone and the repair leaves it as printed. The **32** above is the loose bar's figure; **25** is the
bar the fix reads, and **0** is what it leaves.

**The instances**, over the carried **363**: `GRAV ITY` ×4, `MECHAN ICAL` ×3, `PHYS ICAL` ×2, `AMPL ITUDE` ×2, then
`STANDARDIZAT ION`, `SOC IETY`, `REAL ITY`, `TERM INAL`, `VELOC ITY`, `FRONT IERS`, `RESOLV ING`, `ULT IMATE` once
each.

**Two readings of the same family were measured and only the capitals are the defect.** The lowercase fragments join
to **109** pairs over **46** shapes — `wave motion` ×13, `Gay Lussac` ×8, `roller coaster` ×7, `per second` ×5,
`inertial frame` ×3 — and every one is two words the page prints as two; the join exists because the text layer
*also* fused them elsewhere, so joining would take the worse reading. The fused lowercase tokens come to **528**
over **162** shapes — `airflow` ×41, `cannot`, `aircraft`, `gravity`, `without` — and are overwhelmingly real
compounds. **The bar is the case and not the join.**

**What is not here.** `E L E C T R I C C H A R G E .` carries no wide gap and no complete copy beside it, so it stays
as the page prints it — the figure `runin.rs` records — and a fragment whose word the page never prints complete is
left alone rather than guessed at.

- [ ] **Every rule is landed with its own figure before it carries a fix** — rules 3 and 11 re-measured over the
  **363**, rule 1 re-measured over **29 441** lines and **363** chunks, and §Z's own figure for rule 1 corrected
  rather than left standing.

### AG. Rule 5 — the running head fused into a body line, and the four bars it needed — 2026-12-18

**The reader chose this rule first**, 2026-12-17, over the page's own hierarchy: *"Running head first
(Recommended)."* **Landed** as `crates/chunk/src/running_head.rs`, carried on `prose::Furniture` beside the counted
lines and the repeated patterns, and applied inside `prose::kept_lines`.

**Why neither existing route reaches it.** `head_patterns` (`prose.rs:981`) builds `^(?:…)$`, anchored to the whole
line, and the furniture drop only drops **whole lines** — so a head fused into a body line is not a line of its own
and no pattern sees it. The layout model does not carry it either: page 186's own furniture listing is the three
footers (`188`, `VOLUME 2: REAL-LIFE PHYSICS`, `SCIENCE OF EVERYDAY THINGS`) and `Gas Laws` is not among them. What
the page prints, measured on the two pages the reader's chunk came from:

| Page | The page's own line | Where the head lands |
| --- | --- | --- |
| 185 | `they simply bounce off one another, only to col- Gas Laws` | the **end** of the column's last line |
| 186 | `Gas Laws the pressure of the propellant forces the product` | the **front** of the page's first line |

**The class, over the 365 pages**: **261 pages**, **294 lines**, **43 shapes** — **190** at the head of a line and
**104** at its end. A second reading was measured and rejected as the bar: a fragment printed *both* standalone and
fused comes to **4** (`Volume`, `WHERE TO LEARN MORE`, `ELECTROMAGNETIC`, `KINEMATICS AND`), and `Gas Laws` is not
among them, because the book never prints it as a line of its own.

**Four bars, each measured and each named for what it caught.**

| Bar | Measurement | What it was written against |
| --- | --- | --- |
| A head-region shape printed on two or more pages, counted once per page | **108** shapes at the bar of two | The repeat is the signal `head_patterns` already uses, at the same bar |
| **The book does not open its body with it** | `The` opens **1 099** body lines; the largest genuine running head opens **30** (`Heat`), `Light` **13**, `Gas Laws` **3**, and `Dynamics`, `Advantage`, `Gravitation` **0** — against **29 441** body lines, so one per cent is **294** | `The`, `As`, `A`, `In`, `This`, `If` pass every case-based bar. The test is the book's own body, per book, with no stop list |
| **The body outweighs the head** | `Frame of` is a heading and its own first word is a shape too | The weaker test — *the body survives* — cut it to `of` |
| **The body on the far side of the cut opens lower-case** | the title's body reads `THINGS VOLUME 2…`, the bibliography's `(St. James` | The first bar cut `SCIENCE OF EVERYDAY` off the front matter's own title line and `Press,` off a bibliography line, and both repeat across pages |

**A word, not a character**, on the last bar, and the measurement is why: page 185's body closes on `col-`, a
hyphenated break, and a character test read the hyphen and rejected the fusion it was written for.

**The whole-line routes run before it**, and the leg's own test is what says so: the test page carries the book's
footer at index 2, inside the head region, and stripping the running head off it left `1 VOLUME 2: REAL-LIFE PHYSICS`
standing where the pattern had taken the whole line. `kept_positions` keeps each survivor's **position**, because the
strip is read by position and a filter that returns lines has thrown those positions away.

**The strip is confined to the page's opening lines.** The fusion happens there; unrestricted, the rule would take a
body line's closing word off wherever that word happens to be a section name.

**What the four bars do not catch, and it is measured rather than assumed.** Over the whole book the diagnostic moved
**707** lines before the case bar and **488** after it, and the remainder still cuts four shapes off real text: `As`
(`As for rockets, they do not—contrary to Momentum…` → `for rockets…`), `If` (`If so, this was certainly not
Einstein's intention…` → `so, this was…`), and `Frame` / `Density` off headings that are *also* running heads
(`## FRAME OF REFERENCE Among the many…` → `of Reference FRAME OF REFERENCE…`). `As` and `If` are rare sentence
openers, so the body-share bar cannot reach them; `Frame` and `Density` are section names that print as both furniture
and heading, which no textual bar separates.

**The clearest case is fixed**, and it is the reader's own: `The colliding lumps of clay, on the other Momentum hand,
are an excell…` reads `The colliding lumps of clay, on the other hand, are an excellent examp…`.

| Figure | Before | After |
| --- | --- | --- |
| `paragraph-ends-on-a-word` | **174** | **156** (−18) — the reader's own case |
| `opens-mid-sentence` | **45** | **70** (+25), and §AH records why |
| `run-in-heading-fused` | **6** | **6**, unmoved |
| `caption-fused-into-prose` | **103** | **107** (+4) |
| `stacked-headings` | **80** | **82** (+2) |
| Defect rows | **1 345** | **1 351** |
| Tests | **282** passed | **291** passed, **0** failed; clippy clean at the workspace root |

**Two classes went up and the reason is in the code, not the run.** The strip is admitted only where the body on the
far side of the cut opens lower-case, and `defects` counts a lower-case opening as `opens-mid-sentence` — **the same
test read in opposite directions**. Every one of the **70** rows opens lower-case, against **45** before, and **18**
of the openers are new. Under the reader's standard the strip is still right, because the page prints the head at the
top and the body below it; the cases where it is *not* faithful are the heading duplicates, which rule 8 owns.

- [x] **Rule 5 is landed with its own figure before it carries a fix** — **261** pages, **294** lines and **43**
  shapes measured over the **365**, four bars each named for what it caught, and the four shapes the bars do not
  catch written down rather than left standing.

### AH. The bar is the rate per page, and rule 8's two bars — 2026-12-18

**The first bar was too loose and the re-run over the whole book said so.** One per cent of the body is **287**
openings on this book, which admitted `In` at **281** and `As` at **133** — both sentence openers — so `As` was cut
off `As for rockets…` and `If` off `If so, this was certainly not Einstein's intention…`. Dividing by the pages a
shape prints on gives the **per-page rate**, and on this book the two populations part at a measured gap:

| Shape | Openings | Pages | Rate |
| --- | --- | --- | --- |
| `Heat` | 30 | 9 | **3.3** |
| `Frequency` | 20 | 5 | 4.0 |
| `ELECTROMAGNETIC` | 12 | 2 | **6.0** |
| `WHERE TO LEARN MORE` | 36 | 4 | **9.0** |
| `Beiser,` | 29 | 2 | 14.5 |
| `If` | 43 | 2 | 21.5 |
| `As` | 133 | 6 | 22.2 |
| `In` | 281 | 6 | 46.8 |
| `The` | 1 099 | 8 | 137.4 |

Every section name reaches **6.0** and the first thing that is not one reaches **9.0**, so the bar sits at **seven**,
inside that gap rather than between two guessed numbers. `HEAD_OPENING_RATE` replaces `BODY_OPENING_PERCENT`, and the
comparison is integer — `count <= rate × pages` — so no float enters the pipeline.

**A test that pinned the old behaviour had to carry a rate to test one.** Two pages with one body line each gave the
opener a rate of **1**, which every bar admits, so the strip went through and the assertion failed. The replacement
puts the opener at **24** openings over **2** pages — a rate of **12** — and a positive control is added at the
measured **6.0**.

**Rule 8 — a run of headings with no body between them is a list.** Landed as `crates/chunk/src/display.rs`, one
concern, pure over the blocks so it is tested without a page and without the layout model, and run **last** in
`blocks_of` because the promotion pass above it can split a heading and move a line.

The reader's decision, 2026-12-17: *"a composite page keeps its own hierarchy."* p8 and p323 print a display title
over the essays under it and nothing else, and the page prints **two** levels; `blocks_of` flattened every one of them
to `## `.

**The display title is measurable off the boxes**, and it was measured before the rule was written:

| Page | `doc_title` box | Widest `text` box | Carries prose |
| --- | --- | --- | --- |
| 8 | **126 → 944** | 508 → 953 | no |
| 323 | **126 → 948** | 471 → 954 | no |
| 9 | 189 → 955 | 551 → 955 | yes — `abstract` and two `text` bodies |
| 22 | 729 → 1006 | 726 → **1128** | yes, and narrower than its own column |

Width alone does not separate p9 from p8 and p323 — all three are wider than the column — so the gate is the width
**and** the absence of prose, and `page_class::classify` already reads the composite class off exactly that pair.

**Two bars, each measured over the 363 carried chunks:**

| Bar | Measurement | What it was written against |
| --- | --- | --- |
| **Three** consecutive headings | **90** chunks carry a run of exactly two — `FRAME OF REFERENCE` / `CONCEPT`, a section name over a sub-title, which is a pair — and **11** carry three or more. The next size up is **four**, so the band is empty | A run of two is a pair and stays stacked |
| **Every line entirely capitals** | `00154` prints `HOW IT WORKS` / `Machines and Classical` / `Mechanics` and `00335` `Broadcast Radio` / `THE DEVELOPMENT OF AM AND` / `FM` — each is one heading **wrapped across two lines** and each carries a mixed-case line. The nine that are lists are capitals throughout | A wrapped heading is not a list |

**The blanks inside a run go with it**, because `chunk.rs` joins the blocks with a blank line and a surviving one
would split the list into one item per paragraph. The capitals bar is `page_class::all_capitals` made `pub(crate)`
rather than copied, so the list rule and the router cannot disagree about what a heading is.

| Figure | Before | After |
| --- | --- | --- |
| `stacked-headings` (chunks carrying one) | **82** | measured below |
| `stacked-headings` (pairs) | **141** | measured below |
| Chunks carrying a run of three or more | **11** | measured below |
| `paragraph-ends-on-a-word` | **156** | measured below |
| `opens-mid-sentence` | **70** | measured below |
| Defect rows | **1 351** | measured below |
| Tests | **291** passed | **299** passed, **0** failed; clippy clean at the workspace root |

- [ ] **Rule 8 is landed with its own figure before it carries a fix** — the two bars measured over the **363**, the
  four pages' boxes read before the rule was written, and the eleven runs printed rather than counted.
- [ ] **The eleven runs are each checked against the page**, because nine are essay lists and two are wrapped
  headings, and a rule that turns a wrapped heading into a list item is worse than the stack it replaced.

**The rate bar's result, carried and measured.** 363 chunks, index rebuilt, integrity verified, **142 in shape and
221 defecting**, **1 346** rows over **15** classes. `opens-mid-sentence` **70 → 63** and `paragraph-ends-on-a-word`
**156 → 158** against the share bar, and `As`, `If`, `In`, `The` and `A` are gone from the openers.

**What is left is six `of` rows, and all five damaged chunks were read**: `of Motion` (`00062`), `of Reference`
(`00008`), `of colors.` (`00359`), `of particles…` (`00278`) and `of Gases.` (`00187`) — every one a heading with its
**first word** cut off, the head fused to the page's own capitals title block. Page 9 prints
`Frame of Reference FRAME OF REFERENCE`, the running head above `FRAME OF REFERENCE` in the body's case.

| Page | The line the page prints | What the cut left |
| --- | --- | --- |
| 9 | `Frame of Reference FRAME OF REFERENCE` | `of Reference` |
| 63 | `Laws of Motion LAWS OF MOTION` | `of Motion` |
| 362 | the rubies page | `of colors.` |
| 189 | the gas-law bibliography | `of Gases.` |
| 281 | `Oscillation of particles…` | `of particles…` — **the bar does not reach it** |

**The frequency bars cannot reach these, and the measurement says why.** `Frame`, `Laws` and `Gas` open the body
**four to six** times and are not running heads, while `Dynamics`, `Advantage`, `Gravitation`, `Effect` and
`Principle` open it **zero** times and are. A section name that opens no body line at all looks exactly like a rare
sentence opener, so **no count separates them** — which is the same overlap that killed the proper-prefix bar, the
one that would have fixed all five and lost `Heat`, `Light`, `Temperature` and `Pressure`.

**The line itself carries the answer**, and the bar is per line rather than per book: a run of **three or more**
capitals in the body is the page's own title block, so the cut leaves its remainder standing. `OF` is two
characters, and the first version's length floor broke `FRAME OF REFERENCE` into two runs of one and let the cut
through — the run is measured in words, not characters. **301 passed, 0 failed**; clippy clean.

- [ ] **Four of the five are saved and the fifth is named**, because `00278` cuts `Oscillation` off a line whose own
  remainder is eleven words and carries only `CYCLE`, and no run bar reaches it.

## Verification

- **Every box is ticked with a measured figure**, re-measured over the **363** after the fix and not after the one
  chunk — the reader's standing rule, and the reason `title-all-caps` is a box and not a claim.
- **`crunch --verify-archive` still verifies** on every carry, which is what proves the copies moved nothing.
- **The triage is re-run after every tick** and both folder counts reported: `163 + 200 = 363` before this round,
  **153 + 210 = 363** after the title pass.
- **`cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings`** at both roots,
  measured **776 passed, 0 failed** at the crates root on 2026-12-17.
- **Aggregating the chunks reproduces the page** on every page a box names — p4, p14, p19, p128, p134 first.

## Notes

- **A box with no owner is a question, not a fix.** Five of the boxes above name an owner that exists and is
  switched off or read from the wrong place; two (`glossary-fused-into-prose`, the letter-spacing breaks) have no
  owner yet and are filed rather than assumed.
- **The reader's rule on the model list applies to this task too**: the retired candidates are historical reference
  in one document under `docs/` and not in the task files, so a sweep reading this file does not re-derive them.
- **The `yolo26` measurement is `00330`**, on the **34** pages carrying a `•`, and it precedes any list rule —
  **79** bullets on **34** pages against **1** list line in the **363** chunks.
