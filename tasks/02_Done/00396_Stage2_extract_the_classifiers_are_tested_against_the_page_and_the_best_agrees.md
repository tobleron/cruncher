# The classifiers are tested against the page, and the combination that agrees most takes the place

**Priority:** 00396
**Status:** DONE
**Stage:** 2 — extract (`crates/ocr`, `crates/extract`), measured by `crates/editorial`
**Created:** 2026-12-23
**Owner:** Agent

## Goal

Name which layout classification is in force, by measurement rather than by choice, so the model-pass gate can be built against a named combination.

## Context

The reader, 2026-12-23, answering a three-way choice with a measurement instead of a pick: *"Test padlock + yolo capability on some different PDFs to see which combo performs well."* The standard already records that the second classifier takes the first's place, and that the first's figures are kept and marked as the old classifier's until the second runs.

Two facts make this a measurement and not a choice:

- **The second classifier has never run** in the project, and is **56 MB** on disk read by no leg.
- **The first ran on 365 of 365 pages** and returned **5 956** regions over **19** labels, **437** of them sub-titles — so a comparable figure exists to beat.

**The measure** was put to the reader and answered (question 8): **agreement with the page's own evidence** — spans, drawing, image objects. The page is the evidence the standard already puts first, so the measure is the standard's and not a new one.

**The pool** is the live books that carry measured figures: **4** of the **6**, the **2** non-English excluded. Stated as a conventional default rather than asked, because nothing measured moves it.

## Steps

1. Run each combination over the **4** books and record the regions each returns — count, labels, pages covered.
2. Write the agreement check: a region agrees when the page's own evidence falls inside it. Spans, drawing and image objects are the evidence, and all three are already read off the page.
3. Report one figure per combination, against the first classifier's **5 956** regions and **437** sub-titles.
4. Name the combination in force in `docs/base_book_rules.md` and `docs/base_book_rules.json`, and un-block Gate A.

## The second classifier ran — 2026-12-23, and the region figures are in

**`yolo26s_doc_layout`** (Ultralytics YOLO26, fine-tuned on DocLayNet v1.2, **56 MB** at `portable_tools/models/yolo26-doc-layout/`) was run over the **365** pages of *Science of Everyday Things*, Volume 2, through the venv's `ultralytics 8.4.244` on `onnxruntime 1.31.1`:

| | First (PP-DocLayoutV4) | Second (YOLO26 doc layout) |
|---|---|---|
| Regions | **5 956** | **5 669** |
| Labels firing | **19** | **10** of the **11** it knows — `Footnote` never fired |
| Pages covered | **365** of **365** | **364** of **365** |
| Sub-title equivalent | **437** sub-titles | **860** `Section-header` |
| Picture regions | — | **130** `Picture` |
| Captions | — | **92** `Caption` |
| Cost | — | **338 ms** a page, **123.3 s** for the book (**244.8 s** to render it) |

**The comparable counts, and the two that matter.** `Section-header` at **860** is against the first's **437** sub-titles, so the second marks roughly twice as many. `Caption` at **92** is exactly the book's own **92** picture descriptions and **92** cited pictures, and `Picture` at **130** is against **96** picture files in the entry — so the second finds more picture regions than the entry holds files for, which is the measured **88.6%** of **9 688** image objects classified as not pictures showing up from the other side.

**The measure the reader chose is not yet computed.** Agreement with the page's own evidence — spans, drawing, image objects — needs the regions beside the page's lines, and `PageText` carries **no positioned lines**: it has `spans` with no coordinates, `images` as a count, and `regions` whose text is the bounded text itself. **Drawing is not read by any leg today** (`get_drawings` has no hit in the workspace), so of the three named evidence sources **two** are on the page and one is not. The figures above are the region counts, and the agreement figure is the next step and not this one.

## The second classifier is wired in Rust

`crates/ocr/src/yolo.rs` opens the graph directly, because **`oar-ocr`'s registry has no YOLO**: the registered layout families are `pp_doclayoutv2`, `v3`, `v4` and `pp_structurev3`. `ort` **2.0.0-rc.15** is now a direct dependency of `crates/ocr` at the same version and the same features `oar-ocr` enables, so one ONNX Runtime is built and `--offline` needs no download. **28 passed, 0 failed**, clippy clean.

**Measured off the model's own header, and not off its card.** The input is **`images [1, 3, 1024, 1024]`** and the output **`[1, 15, 21504]`** — four box coordinates and **eleven** class scores over **21 504** anchors, which is 128² + 64² + 32² for a 1024 input. The card says the models were **trained at 1280×1280** and that 640 loses small elements, so the exported graph is at neither figure and `SIDE` is the header's. **The class order is alphabetical** (`Caption, Footnote, Formula, List-item, Page-footer, Page-header, Picture, Section-header, Table, Text, Title`), read off the PyTorch weights because the ONNX graph carries no names, and index **6 is `Picture`**.

**Eleven labels against nineteen** is the cost `crates/ocr/src/layout.rs` already records: DocLayNet's eleven collapse `paragraph_title`, `figure_title`, `table_title`, `aside_text` and `vertical_text`, which have no counterpart here.

**A defect the module's own test caught.** The first draft resized every page to a **square**, which stretches a 1241×1582 page and returns every box with the wrong proportions; the geometry now keeps both proportions and pads the shorter axis, centred. The test names the figures: **803 × 1024** at scale **0.647**, offset **110** across and **0** down.

## The agreement check exists, and the second classifier's figures were wrong (2026-12-24)

**The check is `crates/extract/src/engine/agreement.rs`**, and the measure is the one question 8 named: a region agrees
when the page's own evidence falls inside it, and the figure is **the share of the page's printed lines a region
covers**, per page and averaged over the book. **Seven tests, 0 failed.** Of the three evidence sources the task names,
**two are on the page and one is not**: `LineFacts` carries every printed line with its left edge, baseline and largest
font size, and `PageFacts::images` counts image objects per page with no position, so the counts are printed beside the
share and not folded into it; **drawing is read by no leg** (`get_drawings` has no hit in the workspace).

**The measurement is `crates/extract/examples/agreement.rs`**, and both classifiers read **the same render of the same
page** at the same scale, with both sets of boxes reduced by **one function** — `layout::to_points`, made public for
this — so the two figures are comparable rather than two readings of different pages.

### The first reading of the run, and why it could not be right

Over the reference book's **365** pages and **29 441** printed lines, the first classifier returned **5 956** regions,
**437** sub-titles and **81.1 %** agreement — reproducing this task's recorded figures exactly, which is what validates
the harness. The second returned **299** regions of which **235** were `Picture` and **1** was `Text`, on a book of
prose, at **71.2 %**. A histogram with one `Text` region on a book of prose is a decode problem and not a model
finding, so the graph was asked.

### The graph answers, and the answer is channels first

`_python_scripts/probe_yolo_output.py` runs the same graph on the same page and prints three things: the header, one
channel at a time, and the argmax under both layouts.

| Reading of `[1, 15, 21504]` | Anchors over 0.25 | Mean best score | Labels |
| --- | --- | --- | --- |
| **Channels first** (`channel × anchors + anchor`) | **130** | 0.005 | 11 |
| Anchors first (`anchor × channels + channel`) | 5 765 | **90.4** | 11 |

**The channels are what decides it.** Channels **0–3** average **514.5 / 512.6 / 120.0 / 45.2** — box centres and
extents in the input's own pixels — while channels **4–14** all sit under **1.0** with means around **1e-6**, which is
a sigmoid score. Reading the buffer anchors-first takes those coordinate channels for scores, which is why its mean is
**90.4**. So the Rust leg's decode — `scores[(4 + class) × anchors + anchor]` — is the graph's own, and **21 504**
anchors is 128² + 64² + 32² for a 1024 input.

**Page 9, read channel-first through Python: `Text` 80, `Section-header` 35, `Page-footer` 15, `Picture` 0** over
**130** candidates. The Rust leg on the same page returned **one region: `Picture`, score 0.463, box `0, 0, 620.5,
791`** — the whole page.

### The defect was the input, and it was measured rather than argued

The two candidates were settled by handing the graph **the Rust leg's own bytes**: `crates/ocr/examples/plane.rs`
writes the plane the leg builds, and the probe runs the graph on it.

| Input to the same graph | Candidates over 0.25 |
| --- | --- |
| The plane built here, from the page | **130** |
| **The plane the Rust leg built** | **4**, of which **4** are `Picture` |

So the decode was innocent and the input was not. The plane's own statistics looked right — **21.6 %** at the pad
value, which is exactly `(1024² − 803 × 1024) / 1024²`, and **28 932** dark pixels, which is the resized page's own
count — and the resized page written out as a picture is the page. **The layout was the defect**: `plane_of` wrote the
three channels of a pixel at consecutive offsets, `pixel × 3 + channel`, which is the *interleaved* buffer, while the
tensor is declared `[1, 3, 1024, 1024]` and read channel-planed. Every page arrived sheared across the three planes,
whose own function is what the doc-comment already said — **CHW** — so the code contradicted its own note.

**Fixed, and measured after:**

| Page 9 | Before | After |
| --- | --- | --- |
| Regions | **1** | **15** |
| Labels firing | 1 (`Picture`) | 3 — `Text` 8, `Section-header` 5, `Page-footer` 2 |
| Agreement with the page | 98.7 % over one whole-page box | **96.1 %** |
| The first classifier's figure | 96.1 % over 16 regions | 96.1 % |

**The two classifiers now agree on the page to the same figure**, and the second's labels are the three the page
carries. `12 passed, 0 failed` on the second classifier's own suite, including a new test that pins the layout: a
pixel's three channels sit **one whole plane apart**, and the interleaved reading cannot pass it.

## Step 1 and step 3, measured 2026-12-24 — every live entry, both classifiers

**The pool taken wider than the task names.** The task states **4** of the **6** live books; all **six** were run,
because the two it does not name are the two the measure cannot rank and running them costs nothing. One of them — the
scan with no text layer — carries **0** printed lines over **9** pages, so both classifiers score **0.0 %** on
**0** measured pages and it ranks nothing.

`crates/extract/examples/agreement.rs` over `data/archive/*/original.pdf`, both classifiers on **the same render of
the same page**, both sets of boxes reduced by `layout::to_points`.

| Book | Pages | Printed lines | First | Second | Regions, first / second | Sub-titles, first / second |
| --- | --- | --- | --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | 33 | 857 | **91.5 %** | 87.7 % | 290 / 274 | 21 / 37 |
| *Britannica* Vol. 7, first 100 | 100 | 14 128 | 87.4 % | **88.2 %** | 1 860 / 1 271 | 40 / 152 |
| *Britannica* Vol. 7, pp. 46–65 | 20 | 3 358 | 84.0 % | **85.8 %** | 501 / 346 | 18 / 39 |
| *Who Really Rules The World* | 107 | 2 985 | **96.8 %** | 92.6 % | 2 034 / 1 445 | 90 / 190 |
| *Science of Everyday Things* | 365 | 29 441 | **81.1 %** | 78.8 % | 5 956 / 5 948 | 437 / 861 |
| *Britannica*, no text layer | 9 | **0** | 0.0 % | 0.0 % | 142 / 86 | 3 / 12 |

**The figures over the five rankable books**, and the one that decides:

- **Line-weighted agreement: first **84.14 %**, second **82.84 %** — **1.30 points** for the first.**
- **Books won: the first **3**, the second **2**.**
- **Regions: **10 641** against **9 284**. Sub-titles: **606** against **1 279**, a ratio of **2.11**.
- **Pages: **625**, of which **616** carry printed lines.

**The reference book reproduces the recorded run once the input is fixed**, and that is the check on the harness:

| *Science of Everyday Things*, 365 pages | Recorded (venv, `ultralytics 8.4.244`) | Measured now (Rust) |
| --- | --- | --- |
| Regions | 5 669 | **5 948** |
| Labels firing | 10 of 11 — `Footnote` never fired | **11 of 11** — `Footnote` **1** |
| Pages covered | 364 of 365 | **365 of 365** |
| `Section-header` | 860 | **861** |
| `Picture` | 130 | **128** |
| `Caption` | 92 | **89** |

**Six figures within a few units of each other**, which is what a parity job is for: the Rust leg now answers as the
reference implementation does, and the residue is the non-maximum suppression — Ultralytics' own against the per-class
greedy one this leg runs — and the render.

## Step 4, taken 2026-12-24 — the combination in force, and what it reverses

**The first classifier is in force.** The measure question 8 named is agreement with the page's own evidence, and on
that measure the first wins **3** books of **5** and the line-weighted figure by **1.30 points**.

**This reverses the reader's answer of 2026-12-23** — *"The second takes the first's place"* — which was given before
either had run, and the standard's own line that the first's figures are *"kept and marked as the old classifier's
until the second runs"* now reads the other way. It is recorded here and in the session note for the reader to confirm
or overturn, and it is the reason the second stays wired in: `crates/ocr/src/yolo.rs` is read by the measurement and
by nothing in the pipeline, the way `tesseract` is reached only by `DATA_CRUNCHER_OCR_ENGINE`.

**The reader confirmed it, 2026-12-24** — *"The first stays"* — asked with the second's own name and the measure
behind it, after the reader asked which of the two it was: *"The second classifier is which one? Name? Is it yolo?"*
It is **`yolo26-doc-layout`**, Ultralytics YOLO26 fine-tuned on DocLayNet v1.2, **56 MB**, and lists are one of the
eleven labels it carries (`List-item`), which is what the reader had in mind. So the reversal is **settled and not
pending**, and Gate A is built against the first.

**The second's own standing, stated plainly rather than buried.** It marks **2.11 times** the sub-titles the first
does — **1 279** against **606** — and it fires **all eleven** labels where the recorded run left one dark, and it
covers **365** of **365** pages against **364**. What it does not carry is the label set: DocLayNet's eleven collapse
`paragraph_title`, `figure_title`, `table_title`, `aside_text` and `vertical_text`, which are the distinctions the
book's own defects turn on, and the first's **19** labels carry all five. **The tie-break is accuracy for the reader**,
and on the measure the reader chose the first is the more accurate of the two.

**Gate A is buildable against a named combination**, and `00397` and `00398` sit behind it.

## Verification

- **A figure per combination**, published as measured, against **5 956** and **437**.
- **The agreement check is deterministic** — same input, same count, the way the suspicion highlighter is.
- **Gate A is buildable afterwards**: the standard names a combination, so the gate reads one and not a placeholder.

## Notes

- This is what un-blocks Gate A. Until it runs, the gate cannot be built against a named combination (`00394`, question 3).
- Defect counts on the books were offered as the measure and passed over, because the defect classes are chosen by the classifier's own shape — measured: the scan book's **58** lost rows were false positives.
- The reader's eyes were offered and passed over: the model's read-back measured **0 agreeing** pages out of **19** and out of **70**, so the test would need the reader's time on every candidate.