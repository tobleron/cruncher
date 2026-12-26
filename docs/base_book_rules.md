# Ebook base standard

Companion to `base_book.adoc`. The machine-readable table is `base_book_rules.json`.

**Status: finalised, 2026-12-23 — and re-cut the same day.** Twelve decisions were taken in three rounds, each with a measurement behind it. A second round then landed **eleven** more answers on the same day, and each landed in **three places**: the standard, the task that carries the stage, and the superseded statement naming its successor. What is still open is the re-score of the provisional core after the 100-book scan, and the reader's own review of the finished editions.

## What the standard covers

Every element a book carries. That is the reader's own twenty: titles, sub-titles, headings, bold, italics, underline, struck-through, superscript, bullets, numbered points, symbols, question marks, mathematics, line breaks, split blocks, indentation, capitals, links, images, captions. Beside them, the five presentation classes: double spaces, trailing spaces, tabs, prose run unheld, indented lines.

The reader chose the whole set rather than the subset the base book shows today. Question marks are in the standard and are deliberately left out of `base_book.adoc` — 19 of the 20 — on the reader's own choice, so the book is not the whole rule.

## Output contract

- Canonical stored form: **AsciiDoc**. Every other format is converted from it.
- Original PDF: original pages, printed page numbers, page breaks kept as metadata.
- Optional A4 PDF: A4, CMYK, a new page-number sequence.
- EPUB: reflowable, no page numbers; contents and index regenerated from headings.

## Preservation contract

- **Rigid:** meaning, reading order, structure, relationships, assets.
- **Flexible:** geometry, font, color, spacing, columns.
- Provisional core: text, structure, tables, figures, notes, references. Re-scored after 100 books; the library has 6 live books today.
- Optional: visual styling, decoration, conditional blocks.

## Rules

### Words and lines

- **A word a page break split is rejoined.** A page ends `impor-` and the next begins `tance`; the reader reads one word. Rejoin the fragments, keep the hyphen only where the author printed one.
- **Fused words are split unless the author glued them.** 712 paragraph breaks land inside a sentence; 550, 504 and 261 cut words are recorded.
- **A paragraph break inside a sentence is dissolved.** Where a break falls mid-sentence rather than between sentences, the two halves become one paragraph. The reader chose dissolution, not preservation of the break.
- **Spelling: correct only in the document's own language.** Another language is left as written, and slang is left. 555 distinct words on the physics book have no form within two edits; the wider figure is 991. **One model pass runs at the end**, on the words the deterministic dictionary cannot settle.

### Structure and headings

- **A heading's role is separated from its appearance.** The original prints the science book's sub-headings in capitals with an underline; the renderer had been styling them italic. Role decides the mark; appearance is recorded beside it and not carried into the text.
- **A run-in heading stays inline.** `THE FIRST HYPOTHESIS.` at the head of a paragraph is a sub-title held by its paragraph, not a section that breaks one. Measured over the science book: **805** run-in shapes on **242** pages, **737** of them at the page's own body size, **638** kept after the running heads are dropped. Reversing the rule touches **14** named tests and **1** caller.
- **Heading precedence: the outline first, then the page's own evidence.** Isolation on its own line, and font size against the rest of the page. Conflicts are flagged, not silently resolved.
- **Then the layout classifiers**, and a model pass only where a gate opens — *When a model pass runs* below. **The first is in force**, by measurement — *The classifier test* below.
- **A caption's order is not proved by the order metric.** Above versus below returns 0.7101 over 27 415 pairs, so the caption's place comes from the page.
- **The eight elements without a page-side contract** — underline, struck-through, bullets, numbered points, links, question marks, line breaks, split blocks — take **the page's spans first, the classifiers second.** 398 rows are held open under them today, 95 of 104 on the poetry book.

### Tables

- **A table is a table.** Inside the region the layout model returns, the rows and columns are cut off the page's own geometry. 9 regions over 30 pages carry tables; one trade table arrives today as a single 10 765-character line.

### Pictures

- **Picture size comes from the plate's own pixel dimensions**, written into the image macro.
- **A caption is recovered from the layout classification first, then heuristics, then one model pass per picture — which runs when a gate opens and is no longer offered** (*When a model pass runs* below). 58 citations still carry no caption.
- **A drawn figure is read from the drawing first, then the model.** Page 13's graph has no image object at all; 147 pictures were recovered from the book and none from that page. The two are not the same problem: a page whose drawing carries no picture object is a **stopped strategy** for recovering the object, while reading what the drawing shows is a **model pass** on a crop of the drawing, which Gate A opens.
- **Every picture runs the same five steps** — scanned for blur, sharpened at the strength the picture's own edge smear computes, upscaled 4× by the model, resized back to its own pixel size, sharpened again. The strength is **one constant over one measurement**: the mean gradient over the picture's own 95th percentile, taken two pixels apart, over **155.1**, which is the reader's own figure of **40** for one plate over that plate's own **0.2578**. `DATA_CRUNCHER_SHARPEN_CONSTANT` overrides it for a book scanned otherwise. Measured over the **147** plates of the book: **0** at zero, **0** under **10**, **1** over **80**, a median of **30.8** — against the arithmetic it replaced, which put **45** at zero, **58** under **10** and **59** over **80** and gave the reader's own plate **0**.
- **A picture is measured against the plate it came from, and the number is reported rather than claimed.** On the two photographs the route was approved on, detail goes **22.08 → 26.00** and **5.54 → 7.00**, the colour gap **0.00 → 2.28** and **0.00 → 1.33**, and the mean comes off by **0.2** and **0.0** — so the pictures are not lifted the way the published edition's were.
- **The rendition is encoded losslessly** (task `00411`, the reader, 2026-12-26: *"Then make it lossless."*). The reader's own complaint was *"a green border around the image"*, and the border is the **encoder's and not the leg's**: the same picture comes out of the five steps with **0** green pixels and out of the lossy writer with **3 408**, in a frame on its last two rows and columns, on **116 of 154** plates across the library. `image-webp` 0.2.5 carries a **pure-Rust VP8 writer** for the lossy path and libwebp is a third program — `cwebp` on the same picture is clean — so the lossy route was the Rust writer's and not the format's. Over the **96** plates of the reference book, lossless is **31.8 %** of the PNG and smaller than its own PNG on **96 of 96**; the route it replaces was **9.3 %** and carried green on **75 of 96**. **The cost is 3.4×** the bytes, and it is the reader's to see: the published ebook grows with it.
- **The plates are re-cut from the archived original when an entry holds no master** (`--replate-entry`). `00404` took the masters out and the picture leg reads its plates out of the entry's own `figures/*.png`, so an entry holding only renditions has nothing for the leg to run on — measured on *A Selection of Poetry by Rumi*, `--assemble-entry` ran in **0.99 s** and printed no picture line at all.

### Chapters

- **Every chapter carries the pages it was cut from.** A missing range is a named defect and stops the book being called clean. 31 ranges are absent in the re-cut census.
- **An untitled chapter gets a name from one model pass per chapter**, and the name is marked in the metadata as AI-generated. The reader's reason: it improves comprehension and the book's organisation. Ten poetry chapters are untitled; 91 of 133 canonical chapters had no heading in an earlier count.

### Editions

- **The canonical edition is measured against the source, and never against the markdown** (reader, 2026-12-24: *"Asciidoc being the canonical format DO NOT compare it with markdown AT ALL, compare asciidoc directly with the pdfium output, and if the pdfium output is not clear, take a screenshot of the PDF page and run it with model vision pass"* … *"Make this the default behaviour"*). **The reason is the grain, and the reader gave it:** the markdown is cut into **1 305** topic files where the canonical copy carries **31** chapters and **1** file for all the front matter, so the two are not the same shape and a comparison between them measures the cut and not the book. The check is therefore **canonical against the Pdfium read** — every heading the page prints is carried, and no heading the page does not print is.
- **The earlier pair is superseded, and the figures are kept as history** (reader, 2026-12-23). **1 292** of **1 293** titles were shared and their **relative order preserved**: **779** of **782** unique titles formed a common subsequence, the difference being **insertions and not reordering** — the markdown carrying **44** more unique titles — with only **6** titles at the same index and the shift running to **+466**, averaging **+33.5**. Those numbers compare the cut against the book, which is what the ruling above took out.
- **The two word counts are not compared at all** (the reader's own side note, 2026-12-23). The markdown is made for the model and differs legitimately: a link carrying only its domain, an image description in place of the image. Words the AsciiDoc does not carry are expected there and are not defects. Measured 2026-12-23: **3 949** words apart by count, **1 651** apart on the body once markup is set aside, **1 338** metadata comment lines in the markdown alone, **57** extra sections, **51** titles the canonical copy lacks and **1** the markdown lacks. The ruling above makes this a consequence and not a rule: the markdown is not a check partner, so a difference in it is not a difference to settle.
- **An unresolved disagreement is settled by vision against the original page**, and it counts as a defect only when it changes meaning. A difference that does not — a two-column page restored as one column — is allowed, because the reader's own vision read the page. **The vision is the reader's own model's**, not Gemma's, and it is a **fallback and not a first pass** (reader, 2026-12-24): it runs where the Pdfium read is not clear, on a screenshot of the page. The measured reason it is the fallback and not the opener is the pass that opened this question — **1 231.3 s** over **17** pages returning **0 agreeing** readings.
- **The cause of the gap is read before anything is fixed**, and the reading covers **the unexplained part only** (reader, 2026-12-23, question 13): the model reads what the table cannot answer, not what the table already explains. The reader is then **prompted with suggestions and recommendations** before a repair is chosen.
- **The four agreement figures reproduce once the measurement's own pairing is fixed.** Recorded 2026-12-19: **0.9827** whole, **0.9936** the author's words, **0.8827** the numbers, **0.9965** the order. Re-measured 2026-12-23 with the pairing broken: **0.1317**, **0.1240**, **0.0436**, **0.7096**. Re-measured after the fix: **0.9824**, **0.9933**, **0.8949**, **0.9957** — within **0.0003**, **0.0003**, **0.0122** and **0.0008**, the residue being the entry's own re-cut since 2026-12-19. The cause was the pairing, which indexed **31** map entries into **1 307** derived files: page 9 prints *Frame of Reference* and was paired with the contributors page, sharing **3** of its **169** long words. This reopens the closeness measurement the reader stopped on 2026-12-19, narrowed to the cause; the five layout classes and the library-wide re-measure stay stopped.

### Languages

- **A language the pipeline cannot read keeps its words as written and the book is logged as unsupported.** Two Arabic books are excluded today; the reading engine carries a registered Arabic recognizer, so support is a decision still to be taken, not a missing part.

### When a model pass runs

**Two gates open it, and when one opens the pass runs** — it is not offered (reader, 2026-12-23).

- **Gate A — the classification does not apply to that element.** Where the layout models return no region for it, the element has no classified place.
- **Gate B — the element's confidence is under 0.90.** The same bar as the page's, read per element, and **it reads a number and not a claim**: `--element-confidence NAME` writes `element-confidence.tsv`, one row per scope, and the figures are measured on the reference book under *The confidence figure decides*.
- **One problem per request**, unchanged.

**The pass reads a crop of the exact place**, not the page: the region the classification returns, tightened to the element's own mark. Where the classification returns no region, the crop **falls back to the element's own box built from the page's spans**, and the pass is **marked as taken without a region**. The eight elements with no page-side contract are exactly where this bites — **398** rows held open — and the fallback's known weakness is measured: **88.6%** of **9 688** image objects were classified as not pictures, so a picture element's box comes from the wrong place, which is why the mark is carried.

**The run is `--element-pass NAME`, and it writes `element-pass.tsv`** — one row per page per element, carrying which gate opened, whether the box came from a **region** or from the **fallback**, and the mark of the fallback. `--read-pages` narrows the run and costs it; with none named the set is the entry's own hard pages, the same set `--read-back-entry` reads.

**The place is cut from the page's own readings, and the edition's marks are not on the page** (measured 2026-12-24, `00398`). The detectors in `check::ELEMENTS` read the AsciiDoc the pipeline wrote — `==` for a heading, `*…*` for bold, `image:` for a picture — and a page carries typography and the model's labels, so running them over a page's own lines returned **0 of 20** elements on page 9 and the first run cut **0** crops. The place therefore comes off the readings the page does carry: **the page's own heading candidate** for the three title elements, **the page's own typography** for `bold`, and **the labelled region** where the classification named one. **The remaining elements have no page-side place** and the row says so, which is the same bound `00397` recorded from the other side — no line carries a page number.

**The pass has been run, and it agrees every time it runs** (measured 2026-12-24, `00398`). Over the reference entry's own **16** hard pages — **320** rows, **9 min 51 s** — **42** places were found and **18** passes ran: **39** cut from a region, **3** from the fallback and marked. **18 of 18 agreed**, at **27.3 s** each, against the **24.6 s** a whole-picture reading measured for `00289`. `mathematics` carries **9** of the **18**, the element whose published figure is the lowest at **0.5789**. **The 3 marked are all `bold`**, and the fallback's weakness is visible in them: their marks read *inline mathematical formulas*, *body text* and *a heading*, so the model reports what is there and the mark is carried and not dropped.

**The suspicion count is a review aid, not a trigger.** It still marks the pages worth reading; it no longer decides what runs. Reversed 2026-12-23; the superseded statement is the judge line in `00371`, which names this section as its successor.

### The classifier test, and what it named (2026-12-24)

**The first classifier is in force**, and the second is the measured candidate that did not take its place. The measure is the one question 8 named — **agreement with the page's own evidence** — and it was run over **all six** live entries, wider than the **4** the task names, because the two it does not name are the two the measure cannot rank.

| | First | Second |
| --- | --- | --- |
| Line-weighted agreement over **50 769** printed lines | **84.14 %** | 82.84 % |
| Books won, of the **5** that carry printed lines | **3** | 2 |
| Regions over those five | **10 641** | 9 284 |
| Sub-titles | **606** | 1 279 |
| Labels | **19** | 11 |

**The margin is 1.30 points and it is not close enough to call a tie**, but the second's own standing is recorded beside it rather than buried: it marks **2.11 times** the sub-titles, fires **all eleven** labels where the recorded run left one dark, and covers **365** of **365** pages against **364**. What it does not carry is the label set — DocLayNet's eleven collapse `paragraph_title`, `figure_title`, `table_title`, `aside_text` and `vertical_text`, the distinctions the book's defects turn on. **The tie-break is accuracy for the reader.**

**One entry ranks nothing.** The scan with no text layer carries **0** printed lines over **9** pages, so both score **0.0 %** on **0** measured pages — an absence and not a disagreement.

**This reverses the reader's answer of 2026-12-23** — *"The second takes the first's place"* — given before either had run. Recorded for the reader to confirm or overturn; `00396` carries the figures.

### Who reads the page

**The reader's own eyes read the finished editions** — AsciiDoc, EPUB and PDF — **after they are published**, to fix the defects the pipeline did not detect (reader, 2026-12-23).

**A sample of 5 of 365 pages is read before publication**, so the trust rule survives: a vision pass is trusted only after the reader's eyes have confirmed it. The sample stays because the figure behind it is measured — the model's own read-back returned **0 agreeing** pages out of **19** on one set, **0** out of **70** on another, and **0** out of **16** on a third, measured 2026-12-23 at **64.9 s** a page over **1 038.0 s**, so a pre-publication pass with no human check has no authority. **Three sets, three zeros**, and none of them produced a single page the model read the same as the edition. The reader's own vision is the only vision that has read a page correctly: **1779–1831** against the model's **1772–1851** on the same page.

**The eyes are a development instrument and not a stage of the run** (reader, 2026-12-24: *"my eyes are actually during development period only. After we succed to scan and recover all types of PDF files, my eyes will not be part of the pipeline … cruncher is designed to run smoothly without much user intervention"*). The sample above is what the development period buys; the pipeline does not wait on a reader, and **any document that puts the eyes inside a run is superseded by this line**. What takes their place is a mark: where a part of the page cannot be recovered the word is generated and **carries an AsciiDoc highlight with an ultra-concise bracketed marker** — `[ai]#word#` — so the reader meets a word the pipeline supplied and can see that it may not be the book's.

### Standing rules

- **Page furniture is metadata, not prose.** Page numbers appear only in the PDF edition.
- **An unsupported element is preserved and marked unresolved in a task.** Publish with a visible warning.
- **Model use: one problem per request, and only after every deterministic rule.** A model proposal is accepted only after a deterministic check. If that check fails, use the safest heuristic that does not break the rules. If none is safe, leave it unresolved. **When a gate opens, the pass runs rather than being offered** — *When a model pass runs* above.
- **Example pictures are deterministic placeholders.** No download is needed.

## What the pipeline can and cannot do

**The confidence figure decides** (reader, 2026-12-23: *"The confidence level is what will decide that for professional work"*).

- **The bar is 0.90, and a page under it is a named defect.** Measured over **527** pages across the four books: **381** at 0.95 or above, **120** between 0.80 and 0.95, **26** between 0.50 and 0.80, and none below 0.50. The bar sits above what recognition costs — a recognised page scores **0.85** exactly — and over the capture set it puts **50** of **1 890** pages in the review queue, against **6** at 0.85.
- **The bar is 0.90 per element as well as per page** (reader, 2026-12-23), and an element's figure is **two numbers — the element's own evidence agreement and the classifier's own score — with the lower one deciding**. Both are reported whenever they disagree, because the pair is what the standard's own tie-break reads. The page figure alone cannot fire on a single element, and **26** of **527** pages already sit between 0.50 and 0.80 with good and bad elements lumped together inside them.
- **Three cases the figure has to answer, and each is a pick rather than an inference** (task `00397`, `crates/editorial/src/element.rs`):
  - **An element with nothing to compare carries no figure, and the gate opens.** A drawn rule or an underline has no tokens — measured, **365** pages read **0** annotations of every kind — so it does not inherit the whole mark an empty side gives. No evidence that an element is right is the weakest case, and the weakest case is the one a reading is for.
  - **Where one figure is absent, the other decides**, and the absence is carried beside it, so a report can tell an element the two readings agree on from one only one reading spoke for.
  - **Disagreement is the pair straddling the bar** — one number under 0.90 and one at or above it. That is the case where the choice of number changes the outcome: under the bar a pass runs, above it stays shut. A pair entirely on one side is reported as agreeing, and no choice turns on it.
- **The report is run and the figures are published**, over **25** scopes — the **20** elements and the **5** classes of the look — by `--element-confidence NAME`, which writes `element-confidence.tsv` beside the chapters. Measured on *Science of Everyday Things*, Volume 2, the reference book: **17** of **25** scopes carry a figure, **8** carry none because the chapter holds nothing of them, and **23** open a gate — **20** of them on **Gate A**, because the layout models label no region for **15** elements and for none of the five classes. **A re-run returns the same 25 rows byte for byte.**

  | Scope | Lines | Regions | Evidence | Classifier | Figure | Gate |
  | --- | --- | --- | --- | --- | --- | --- |
  | `titles` | 467 | 48 | 0.9870 | 0.7034 | **0.7034** | B, pair |
  | `mathematics` | 53 | 213 | 0.9912 | 0.5789 | **0.5789** | B, pair |
  | `captions` | 46 | 64 | 0.9978 | 0.8909 | **0.8909** | B, pair |
  | `headings` | 721 | 485 | 0.9917 | 0.9031 | **0.9031** | shut |
  | `sub_titles` | 254 | 437 | 1.0000 | 0.9251 | **0.9251** | shut |
  | `symbols` | 883 | 0 | 0.9946 | — | **0.9946** | A |
  | `links` | 821 | 0 | 0.7012 | — | **0.7012** | A, B |
  | `bullets` | 79 | 0 | 0.3584 | — | **0.3584** | A, B |
  | `images` | 92 | 0 | 0.0938 | — | **0.0938** | A, B |

  **The evidence reading is the whole one and the classifier's own score is what discriminates.** Every element the chapter carries reads **0.99** or above on the words — the edition holds them — while the model is **0.70** sure of the book's titles and **0.58** of its equations. So the lower number, which is the figure, is the model's, and Gate B fires on the three scopes whose regions the model is least sure of. That is the reader's own point about the classifier's score alone: it scores the classifier's own output, and a bad region can score well.

  **Three marks are the pipeline's own naming and not the page's words**, and their evidence figure measures a file name against a page: `images` **0.0938** over **92** lines, `links` **0.7012** over **821**, `bullets` **0.3584** over **79**. Recorded and not corrected, for the reason the standard gives for one tokeniser — a second would be the copy that drifts. Their gates open anyway, and `images` is the case the picture pass is for.

  **The place is the chapter's page range and cannot be narrower.** A chapter is the whole outline entry and no line of it carries a page number, so the finest place an element's tokens can be read against is the pages the chapter's own map entry claims. That bounds the evidence figure high, which is why the pair is published rather than the figure alone.
- **A book is called clean only when no page is under the bar.** On the carried book that is **16** pages of **365**, and they are reviewed or named before the claim is made. Three things read the figure today — the review queue, the read-back set and the agreement report — and none of them stopped a book, so the stopping is the new part.
- **The claim is a measured edition with named defects, and not a perfect one.** The two renderings of one book are **540** words apart in **27** of **31** chapters, so the promise the figures support is the measured one. That figure compares the cut against the book; the standing measure is the canonical copy against the source (*Editions* above), and the two-copy number is kept as history.

**When a stage cannot run, the warning names the stage.** The element is preserved, marked unresolved in a task, and published with a visible warning that says which stage failed and what would have prevented it — the same rule a machine without the library already follows.

**Four strategies are named as unable to work, and nothing is built against them:**

| strategy | the figure |
|---|---|
| Two models running at once | The endpoint is one slot; the reader's own rule is one model at a time |
| Fetching what the restoration needs | About **15 GB** on disk against a **200 MB** budget, and **9.9 GB** of it is read by no leg |
| Recovering a page whose drawing has no picture object | Page 13's graph has none; **147** pictures were recovered from the book and none from that page |
| Restarting a summarising run | **300 s** per chapter, no retry and no resume, so a restart redoes every section — **31** chapters is days |

**The last one is being un-stopped:** a resume is built, so a restart picks up where the run stopped. The other three stay stopped.

**The layout classifier does not change — yet.** The reader's answer of 2026-12-23 put the second in the first's place, and the test that was to decide it named the **first** instead: **84.14 %** against **82.84 %** over **50 769** printed lines, and **3** books of **5**. The first ran on **365** of **365** pages and returned **5 956** regions over **19** labels, **437** of them sub-titles. The second has now run, in Rust and in the reference implementation, and is **56 MB** on disk read by the measurement and by no leg of the pipeline. **The reader confirmed the first, 2026-12-24** (*"The first stays"*), asked with the second's name — `yolo26-doc-layout` — and the measure behind it, so the reversal is settled and not pending.

## Example repair

The example repair is `base_book.adoc` plus `docs/figures/`: placeholders written by the writer, both figures rendering with their own caption and their own number, 0 parser warnings and 0 missing pictures.

## Acceptance

The reader will revise the final AsciiDoc, EPUB and PDF and report when all is good. The 100-book re-score stays pending.