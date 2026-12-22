# The Chunks Are Triaged And Perfected Before A Second Editorial Pass

**Priority:** 00326 (lower = more urgent)
**Back in the queue:** 2026-12-19 — moved out of `01_In_Progress/` on the reader's instruction, because the file carries no stage marker. The status line below is left as it was: the work this file records is not lost, and only the folder changed.

**Status:** IN_PROGRESS — 2026-12-19, mid-way. The triage is run over the **357** chunks and Rounds 1–4 landed;
**remaining:** Round 5, whose three parts have three owners — the display title to the composite page, the wrapped
pair to `00324`'s join (**4** of **6**), and the running head to the page's own readings.
**Stage:** editorial
**Created:** 2026-12-17
**Owner:** Agent

## Goal

Perfect the **357** chunks of `Science of Everyday Things — Volume 2` before another editorial pass runs over them,
using a two-step triage the reader can check against their own reading, and name the page-reading models the
objective needs.

## Context

Pass 1 (`crunch --polished-entry`, `da9b5edc3`) ran over all **357** chapters and wrote `_Polished.md`. The reader
then read it and filed **41 numbered defects**, and two measurements settle the shape of the work:

- **The defects are chunk-side and the pass does not fix them.** The same classes on `chunks/`: `open mid-sentence`
  **34** (report: 26), paragraphs ending with no terminal punctuation **66** (report: 138 in 103 chunks), stacked
  headings **133** (report: 93), chunks with no `##` **47** (report: 51), paragraphs over 1 500 characters **245** /
  over 2 500 **81** (report: 238 / 56), chunks whose images sit at the very end **139** (report: 140).
- **Most have an owner that already exists and is switched off, collapsed, or read from the wrong place.** The front
  matter is named by `front_matter::kind_of` and then collapsed into one entry (`chunk/src/lib.rs:62`); the page
  range is in `map.yaml` on both sides and read back off the chunk's own text by a regex that matches nothing
  (`cli/src/commands/polished.rs:174`, `00325`); the figures' size and ppi were dropped from the citation line on
  purpose (`chunk/src/figures.rs:88-96`); the upscaler's gate, its geometry and its weights are all present
  (`plates.rs:117`, `placed():349-352`, `portable_tools/models/realesrgan/`).

The previous task (`00322`, rounds 11–15) is complete and is not continued — its five rounds landed, every leg was
built, run over the **357** and scored, and the baseline won every column.

**The reader's three decisions, 2026-12-17:** WEBP at **q90**, ordered **upscale → resize → compress**, with the
upscaling degree **computed deterministically from how blurred the plate is**; the front matter **splits into one
entry per kind**, accepting that `map.yaml`'s shape moves and the parity jobs need a re-baseline; `realesrgan` is
**ported to ONNX now** (weights on disk, no download).

### The model selection, and the criterion it was made against

"Absolute polished final restored PDF quality is a must" makes five properties decide a page reader, in this order:
**reproducibility** (measured — the vision leg gives **1 388** characters against **1 383** on the same page, token
agreement **0.974**, about **2.6%** drift, where Tesseract is byte-identical), **boxes/categories/reading order**,
the **scan score**, fitting on 16 GB with **one model resident at a time**, and the **licence**.

Of the twelve models the reader listed, **two are taken** and **one is measured against what is already in the tree**:

- **`PaddlePaddle/PaddleOCR-VL`** — the scan leg. 0.9 B, Apache-2.0, OmniDocBench v1.5 **94.5%**, Real5 **Scanning
  93.43**, the highest published scan score and the only candidate with a **llama.cpp/GGUF** route, so it runs in the
  server the app already talks to.
- **`dots-studio/dots.ocr`** — the layout and placement leg. 1.7 B, MIT, OmniDocBench **0.125 EN** and **Book 0.031**
  — the published number is on *books*, this project's material. `[x1,y1,x2,y2]` boxes, categories, reading order
  and **grounding OCR by bbox** are exactly what `00288` needs.
- **`Armaggheddon/yolo26-document-layout`** — measured against **PP-DocLayoutV4**, which is already in the tree
  (`models/inference.onnx`, **136 832 715 bytes**, Rust, in process, **19 labels** measured on this book), because
  its 11 classes carry **Caption** and **Section-header** as first-class labels — the two this book's defects are
  made of (**26** caption paragraphs, **133** stacked headings).

The other nine are named and not taken: `DeepSeek-OCR` (Scanning **86.17**, Warping **67.2** — beaten on the one
score that matters and weak on warped pages), `Dolphin`, `Nanonets-OCR2-3B`, `HunyuanOCR`, `LightOnOCR-1B-1025`
(each overlapping a pick without a published number), `granite-docling-258M` and the `docling-project` pair (the
older generation, and the card says *not intended for general image understanding*), `DocLayout-YOLO` (the category
is already filled), and `HURIDOCS/pdf-document-layout-analysis` (a repository, not a model).

**A precision point the grep forced:** the pass reports `model: granite` because `crates/llm/src/lib.rs:55` defaults
`DATA_CRUNCHER_LLM_MODEL` to that string and every fingerprint is keyed on it
(`crates/summarize/src/polished.rs:420`) — **not** because `granite-docling-258M` is resident. The two are
unrelated, and the reader's advice is **Qwen 4 35B A3B**, so the default is stale or is the real resident name; which
one it is is settled by `curl :8080/v1/models`, not by the source.

## Steps

1. **Round 0 — `Objectives.md` rewritten, `AGENTS.md` takes the operating rules.** Mission-statement focused;
   *§How an agent works to it*, the task-number citations and the queue pointers move out.
2. **Round 1 — the triage instrument.** `crates/chunk/src/assess.rs` and `crunch --assess-entry <name>`:
   `assessment.tsv`, one row per chunk, plus copies of the good chunks into `tmp_good_chunks/` (**copies, not
   moves** — `integrity.json` holds the chunk SHA-256s, so a move breaks `--verify-archive`).
3. **Round 2 — the front matter splits.** One entry per kind, the contents page rebuilt from `is_contents_page`, the
   parity jobs re-baselined.
4. **Round 3 — the metadata, once.** The page range comes from `map.yaml`, the duplicated visible line goes, and the
   `PRESERVED NON-ENGLISH TERMS` glossary is measured and fixed at its source.
5. **Round 4 — the titles.** Deterministic post-processing of what the model returns: the file index, the glued
   titles, the underscores, the casing.
6. **Round 5 — the headings and the seam.** Per-page evidence, not a global rule; the four combinations `00322`
   measured put the baseline first in every column (**34 / 66 / 7 / 0 / 2 / 1**).
7. **Round 6 — the figures and the captions.** The image beside its caption, and the ppi recorded where a later round
   can read it.
8. **Round 7 — the image leg**, in the reader's order: blur measured → `realesrgan` in process → resize → **q90**.
9. **Round 8 — the page readers, measured.** PaddleOCR-VL against `oar-ocr` on the scan pages; dots.ocr's boxes
   against PP-DocLayoutV4's census; yolo26 measured for Caption and Section-header. Every generative leg's output
   cached per page.
10. **Round 9 — the close.** Re-run the pass over the fixed chunks and re-measure the reader's **41** on both
    artefacts.

The plan file is `/Users/r2/.claude/plans/cheeky-greeting-mountain.md` and carries each round's reuse list and its
gate.

## Verification

- Every round: `cargo test --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings` at both
  roots; `cargo test -p chunk` after any `crates/chunk` change; the scorecard and `headings.py` over all **357**;
  `--verify-archive`; the triage re-run.
- **Round 0:** every `Objectives.md` section name cited from a live file (`00_Pending/`, `01_In_Progress/`,
  `ui/frontend/src/`) resolves to a section that exists.
- **Round 1:** every one of the **357** has a row; `357 − (good count)` is the working set; `--verify-archive` still
  verifies, which is what proves the copies moved nothing.
- **Round 7:** the per-plate upscaling factor is a measured number, not a constant; no plate that is not `blurry()`
  is upscaled; the archived `figures/` is smaller than the measured **60.17 MiB**; every plate's PSNR against its
  source is recorded.
- **Round 9:** the **41** are re-measured on `_Polished.md` *and* on `chunks/`, and the pass is not run as the fix.

## Notes

- **The reader, 2026-12-17: *"when you measure make sure to measure on the worst case scenario not a specific
  ebook."*** So the measurement set is the library's own failure modes and the worst of them is named by measurement,
  not by which book happens to be open. Measured over every candidate with PyMuPDF (`pages`, outline entries, pages
  carrying images, pages under 200 extractable characters, median characters per page):

  | Book | Pages | Outline | Pages with images | Thin (<200) | Median chars |
  | --- | --- | --- | --- | --- | --- |
  | `input/_non_english/التفسير الميسر.pdf` | 644 | **0** | 624 | **644 — every page** | **0** |
  | `input/_non_english/Quran_Muyasar.pdf` | 609 | 117 | 609 | **609 — every page** | **0** |
  | `input/Netter Atlas of Human Anato_ .pdf` | 3 338 | 186 | 844 | 808 | 1 227 |
  | `input/public-gdcmassbookdig-americandictiona00webs_1….pdf` | 1 048 | 0 | 1 048 | 10 | 8 830 |
  | `input/Encyclopedia Britannica, Volume 7.pdf` | 1 008 | 0 | 1 008 | 8 | 8 806 |
  | `input/Science of Everyday Things - Volume 2 ….pdf` | 365 | 0 | 144 | 4 | 3 344 |

  **The worst case is the Arabic pair**, and it is not close: `التفسير الميسر.pdf` is **644 pages with no outline and
  zero extractable characters on every single page**, 624 of them carrying images — a pure scan in a right-to-left
  script, so every page needs the reading leg and the script needs the RTL recogniser. `Quran_Muyasar.pdf` has an
  outline but the same **0** characters on all **609** pages. The figure-heavy case is `Netter Atlas` — **3 338**
  pages, **808** thin, **844** with images.

  **The book this task has been working on is the easy case by this measure**: a text layer at **3 344** median
  characters, **4** thin pages, **144** image pages out of **365**. So every figure taken from it is a figure of the
  *good* end, and the page-reader measurement runs on the Arabic scan first.

- **The reader's download decision, 2026-12-17: nothing is fetched yet — measure first**, and when the retrieval
  happens it comes down as **safetensors** (`PaddlePaddle/PaddleOCR-VL-1.8`, **1 841.1 MiB**, **1 930 509 426**
  bytes), the official reference form rather than a community conversion. Measured alternatives, so the choice is
  reversible on figures: PaddleOCR-VL ships **one size, 0.9B**, at every release — safetensors **1 841.1 / 1 841.0 /
  2 044.8 MiB** for 1.8 / 1.6 / base, official GGUF **1 733.4 MiB** (**892.4** text + **840.9** mmproj, identical
  bytes across 1.5/1.6/1.8), community ONNX **1 001.4** and **1 186.9 MiB** with an imatrix ladder down to **367.5**.
  dots.ocr is **5 808.0 MiB** in safetensors and **3 088.6 MiB** at GGUF Q8_0, and has **no ONNX port** (0 hits on
  the hub search), so it cannot be taken in process under the Rust rule. **146 GiB is free**, so the binding
  constraint is the single-slot pipe and not the disk.
- **The layout half of PaddleOCR-VL-1.8 is already on disk.** Its card: *"Its new layout model, PP-DocLayoutV4,
  predicts quadrilateral boxes, estimates page geometry for rectification and orders elements"*, and *"PaddleOCR-VL-1.8-0.9B
  keeps the network architecture of PaddleOCR-VL-1.5/1.6; only its weights are updated. The architectural change from
  1.6 to 1.8 is confined to the layout stage."* So `models/inference.onnx` (130 MiB) is half of it, and the recogniser
  is the only new half — which is what makes the measurement worth running before any download.

- `00323` (the paragraph marks come from the fused reading) and `00324` (the wrapped sub-title) are the two pending
  files round 5 works against; `00325` (the page range) closes in round 3; `00318` (the part opener promoted from the
  contents page) has a source the matcher `00322` round 11 tried does not reach — de-spaced all-caps matching gives
  **16 of 829**.
- No classification model is needed for the front matter: the layout model's **19** labels on this book contain no
  cover, title-page, copyright, contents or advisory-board class, and nothing in the tree reads a *sequence* of
  regions (`route::classify` uses text and image count only). `front_matter::kind_of` and `is_contents_page` already
  do the work from the book's own words.
---

## Round 3 landed, 2026-12-17 — the defect pass (`1a6f450`)

The reader, 2026-12-17: *"process one by one, find the defected chunks and side note it and tell me how you will
fix each one of the defects after you process all the chunks."*

**Two instruments and not one**, and the reason is their owners. `crates/chunk/src/assess.rs` answers whether a
chunk is *in shape* and gates the triage; `crates/chunk/src/defects.rs` answers *what is wrong with it* and lists
the work. A count lets the reader check a number; a defect needs the line it came from so the reader can open the
file and see it. Every class is a rule over the chunk's own markdown and **none is a model**, because the archive's
rule is that an identical file processed twice produces an identical entry and the generative legs drift **2.6%** of
tokens between two runs on the same page.

**Measured over the 363 chunks:** **16** classes, **1 405** rows in `defects.tsv`, one row per (chunk, defect) pair
with the chunk's own words beside every count.

| Class | Chunks | Occurrences |
| --- | --- | --- |
| `page-range-absent` | 363 | 363 |
| `long-paragraph` | 211 | 245 |
| `paragraph-ends-on-a-word` | 140 | 180 |
| `stacked-headings` | 97 | 156 |
| `images-at-end` | 137 | 137 |
| `title-glued` | 124 | 124 |
| `caption-fused-into-prose` | 105 | 114 |
| `glossary-fused-into-prose` | 83 | 96 |
| `no-section` | 49 | 49 |
| `very-long-paragraph` | 40 | 40 |
| `opens-mid-sentence` | 34 | 34 |
| `title-all-caps` | 13 | 13 |
| `title-caps-after-lowercase` | 1 | 1 |
| `front-page-empty` | 1 | 1 |
| `contents-entries-glued` | 1 | 1 |
| `run-in-heading-fused` | 6 | 6 |

**Three of the seventeen classes read zero, and each zero is measured rather than assumed.**

- `title-carries-index` and `title-underscored`: the earlier plan's **357** and **72** were taken off the **file
  name**, where the archive puts its own numbering (`00078_`) and sanitises `:` into `_`. `map.yaml`'s **364**
  `title:` lines carry **0** underscores, and p331's is `'Electromagnetism: The Unified Force Field'`, colon intact,
  against the file `00328_Electromagnetism_ The Unified Force Field.md`. The title is clean, so the pair stays at 0
  rather than reporting the pipeline's own convention as a defect of the book.
- `preserved-terms-are-latin`: the comment is written by the **editorial** pass — **0** chunks carry it,
  `_Polished.md` carries it.

**The bars are named beside the numbers**, because two of them moved. `long-paragraph` reads **245** over **1 500**
and `very-long-paragraph` **40** over **3 000**; the reader's report counted **81** over **2 500**, which is a
different bar — measured here, `>2500` is **81** and `>3000` is **40**, so the figure holds at the bar it was taken
at. `title-all-caps` reads **13** of **363**, and the earlier **126** is not this count: the book prints **1 125 of
1 346** `## ` section headings in capitals, which is the page's own form and not a defect of a name.

**`run-in-heading-fused` is the one class found by reading rather than by counting.** `00018` prints
`KINEMATICS AND Kinematics and Dynamics DYNAMICS` on its own line — the page's running header fused to the chapter
title — on **6** chunks, where the closest existing class read **1** because it looks at the title and not at the
page's first line. That is the case for the sweep below: a count taken from a report is not a count taken from the
file.

**The split is two folders and not a subtraction.** The reader saw one folder and no working set, so
`copy_good` now fills `tmp_bad_chunks/` for the other half — **163** in shape, **200** defecting, **363** between
them — and `.gitignore:93-94` names both.

## The reader's seven chunks, and the page each came from

The reader read **7 of the 163** chunks in `tmp_good_chunks/` and found a defect in every one. Screenshots are on
the Desktop at `~/Desktop/cruncher-chunk-samples/` — `p004`, `p008`, `p016`, `p019`, `p024`, `p323`.

| Chunk | What the page prints | What the chunk made | Owner, measured |
| --- | --- | --- | --- |
| `00015` | p16's first line is `through their studies…`, a continuation of p15's last line `…Galileo and later Newton,` | two paragraphs where one sentence is | **3** chunks. `seam::is_continuation` needs the next page's first line to be *indented*, and on a two-column page every line sits at the column edge |
| `00058` | a two-column page, an all-caps photo caption, `FRICTION` printed inside the body column | `petual motion … fricFriction tion` — caption and body in one paragraph | the text layer's interleave. `chunk.rs:339-350` records that reading `page.columns` instead took `paragraph-ends-on-a-word` **72 → 165** |
| `00164` | the chapter title as the running head, and the essay's own heading under it | `# The Hydraulic Press` then `## The Hydraulic Press` | **25** exact duplicates |
| `00265` | the running head restating the title's first word, then `CONCEPT` | `## FREQUENCY` alone | **151** `## ` headings in **139** chunks restate the title's leading words; **54** carry no body |
| `00294` | `WHERE TO LEARN MORE` over seven bibliography entries | every entry in one paragraph | **1** at a ≥3-marker bar; `00329` owns it |
| `00320` | p323: a display title over four essays and the circle ornament, no prose | six `## ` at one level, and the ornament kept as a figure | `no_prose` is **1 of 363** |
| `00358` | an all-caps photo caption beside the body | one sentence split in two by the caption | **91** paragraphs over 200 characters carry an all-caps run inside them |

**The stacked pairs are one page shape and not one rule.** **181** chunks carry a caps/caps pair, and p8, p24 and
p16 decompose it into the **display title**, the **essay list** under it, the **running head** at the page's edge,
and the **run-in sub-head set inside the column**. The page prints **two levels**; `blocks_of`
(`chunk.rs:285`) flattens all of them to `## `. Re-measured as four shapes: **76** caps/caps, **39** mixed/caps,
**37** caps/mixed, **4** mixed/mixed — and the last four are exactly `00324`'s **4 of 6**.

**The vision pass is 5 of 365 pages, reported as such.** Six were rendered and five were read. Every figure above
came from the chunks and the counts, not from looking, which is what the sweep is for.

## The reader's four further decisions, 2026-12-17

1. **The vision pass is routed, not per page** — the layout model already classifies every page and a composite page
   is derivable from its regions, so the vision model reads only what the counts cannot judge, and every finding is
   cached per page against the **2.6%** drift.
2. **The lists are `yolo26`'s first, then a rule** — **79** `•` glyphs on **34** pages of **365**, **44** numbered
   line starts, and **1** markdown list line in the **363**; the running model's **19** labels carry **no list
   class** and `yolo26`'s **11** carry **List-item**. Filed as `00330`.
3. **A composite page keeps its own hierarchy** — the display title as the page's heading, the essays as a nested
   list under it, the ornament marked as the page's graphic. Option 2 filed as `03_Postponed/00344`.
4. **The restored edition IS the chunks** — *"the fully restored chunks … organized in a way that when they are
   aggregated we can easily transform into a perfectly restored pdf."* So there is **no separate PDF artefact in
   these rounds**, and the standard every rule is measured against is: **a fix is right when aggregating the chunks
   reproduces the page**, not when the chunk reads better on its own.

Filed with the plan: `00328` (the footnote markers), `00329` (a list of entries), `00330` (the bullet pages),
`00344` (the composite page as a cover, postponed — renumbered from `00331` on 2026-12-19).

## Round 3½ landed — the router, `35b7642`

**The route is a fact and not a reading.** `crates/chunk/src/page_class.rs` is one pure function over one page's
own fields with no model in it, and `crunch --route-pages FILE` writes `routes.tsv` — one row per page carrying
every count the class was read off, so a class can be argued with from the artefact. The route reproduces the
archive's rule, which is why it runs *before* the generative legs: the same file routed twice yields the same
rows, and the generative legs drift **2.6 %** of tokens between two runs on one page.

**Measured over the reference book, 365 pages** (`routes.tsv` is in the entry):

| Class | Pages | Vision leg |
| --- | --- | --- |
| `caption` | **162** | yes |
| `prose` | **150** | no |
| `list` | **36** | yes |
| `composite` | **9** | yes |
| `front` | **8** | no |
| **Total** | **365** | **207** |

The bullet figure reproduces the independent count exactly: **79** glyphs over **34** pages. The four pages the
reader named route as the shape they are — p8 and p323 **composite**, p24 **list** on its **3** bullets, p358
**caption**.

**Three measurements moved the number off the first figure of 290**, and each is written down beside the code:

1. **The route reads the page's kept lines, not its text.** The book's foot and its folio sit in the page's text,
   so the first version counted a folio digit as body: the composite class read **0 of 365** and p8 and p323 — a
   display title over four essays with no prose at all — came back as prose with **44** characters of "body",
   which is the running head's mixed-case subtitle `real-life Physics`. `regions::without_for_route` is the
   router's own furniture set, **one label wider** than the chunk writer's: `header` is in it, because a running
   head is never body. The chunk writer keeps `header` for a measured reason — page 41 prints `Momentum MOMENTUM`
   and taking the head left five entry pages opening on a sentence — so the two sets differ by a question and not
   by an inconsistency.
2. **The model's own captions resolve a line.** **37** of the pages carrying a short all-capital line inside body
   carry a `figure_title` or a `table_title`, and those are captions by construction.
3. **`paragraph_title` does not resolve one, and `00358` is the measurement.** The reader named that chunk as a
   defect — `MUCH TO MARIE CURIE` is a photo caption and it splits one sentence in two — and the model labels the
   page `paragraph_title:4` with `image:1` and **no** `figure_title`. That is the model wrong on the one page the
   reader read, so taking the label into the resolving set would have routed p358 as prose.

**The caption class is the largest and it is honest.** **162** pages carry a short all-capital line with body on
both sides of it and no caption label from the model. The book prints that ambiguity — `CONCEPT`, `HOW IT WORKS`,
the run-in sub-heads inside the columns of p16, p19 and p24, and the photo captions — on that many pages, and the
sweep is aimed at exactly those.

**The other session.** The reader, 2026-12-17: *"there is an opencode cli session running in parallel and working
on repo with separate git trees"* and *"feel free to merge the other git trees on verification"*. So every commit
here stages explicit paths, a file changing under the work is the other agent's and not reverted, and the merge
happens at verification.

**The machine cost of a re-run is measured:** a full `crunch --chunk` over the book is **987.69 s** real
(`/usr/bin/time -p`, layout model on, titles generated), against **348.65 s** user and **6.25 s** system — so
every round's re-run is a sixteen-minute job and not an afternoon.

## Round 5 measured before it is written — the restated headings are three things

The plan carried **151** `## ` headings in **139** chunks that restate the title's leading words, **54** of the
wider family with no body. Re-measured over the **363** at four bars, the family is **bar-dependent and is not
one rule**:

| Bar (how many of the title's leading words the heading must restate) | Headings | Chunks | Introducing nothing of their own |
| --- | --- | --- | --- |
| 1 | **217** | **191** | **57** |
| 2 | **152** | **146** | **38** |
| 3 | **98** | **98** | **17** |
| 4 | **67** | **67** | **9** |
| any overlap | **429** | **241** | **74** |

So **151** is one bar's figure and not a fact about the book, and the plan's gate should not be written against
it. Reading the samples at the two-word bar shows why no single rule can take the family — the **38** headings
that introduce nothing of their own are three different things:

- **`00007`** — `# General Concepts …` then `## GENERAL CONCEPTS` over `## FRAME OF REFERENCE`. The first is p8's
  **display title** and the rest are the essay list. This is decision 3's composite page, and dropping the first
  would lose the page's own heading.
- **`00008`** — `# Frame of Reference: Understanding Relativity` then `## FRAME OF REFERENCE` over `## CONCEPT`.
  That is the chapter's **own heading in the book's capitals**, and `00265`'s running head is the opposite shape:
  `## FREQUENCY` under `# Frequency …` restates the title's *first word* and has nothing under it.
- **`00029`** — `# Buoyancy: Volume and Density` then `## Buoyancy: Volume and` over `## Density`. That is
  **`00324`'s wrapped pair** (`Buoyancy: Volume and` / `Density`), which should be **joined**, not dropped — and
  the measured mixed/mixed pair count on the book is exactly that **4**.

**So Round 5 is not one rule and its three parts have three owners**: the display title belongs to the composite
page (Round 3¾, decision 3), the wrapped pair to `00324`'s join (**4** of **6**), and the running head to the
page's own readings — `regions::titles` and the routed sweep, which is why the plan puts the sweep before this
round rather than after it.

**The resident model has changed**, measured on `:8080` at the same time: **Gemma-4-E4B-Q6_K_P** is resident, not
LFM2.5-8B. One model at a time, so the sweep runs on the resident one. Its double-check is the reader's own
vision, not Gemma's — measured 2026-12-20, `00371`.
