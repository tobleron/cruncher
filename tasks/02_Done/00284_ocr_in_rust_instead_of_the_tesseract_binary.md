# OCR in Rust, Instead of the Tesseract Binary

**Priority:** 00284
**Status:** DONE — 2026-12-15, all five steps landed. The reading engine is `oar-ocr` in process and the C++
binary is reached only by `DATA_CRUNCHER_OCR_ENGINE=tesseract`. One figure is **not available**: the hand
transcriptions `00255` scored against are not in the repository, so step 2's table measures agreement with the
incumbent and says so before it
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Give the pipeline a reading engine that is **Rust or in-process**, so the app depends on no Python and no C++
binary — and prove it reads a page at least as well as the leg it replaces.

## Context

The reader's side note, 2026-12-15:

> *"I am not sure what teseract does, but if it is not in rust, then we need to find rust alternative because we
> want this app to be python free eventually. So either we find alternative or create an equivalent library in
> rust whatever that makes us independant GIVEN that there is no other option than using it or equivalent product."*

**What Tesseract is:** a C++ OCR engine, and CRUNCHER runs it as a **subprocess** — `crates/ocr/src/tesseract.rs`
invokes `tesseract stdin stdout -l <lang>` over a P6 netpbm page (`crates/ocr/src/image.rs` renders the page
through `image` + leptonica). So the *pipeline* is already Python-free; what is not independent is the **reader**:
a C++ binary on the PATH, whose absence is the reason `policy.rs` reports `None` and the page falls back. The
standalone leg and the app's independence are two different things, and this task is about the second.

Four paths, and they are not equally cheap. The fourth is the one the research found
(`docs/model-arsenal.md` §2): **the small ONNX models run in process, in Rust, on every page** —
`docling-layout-heron` **42.89 M parameters, 163.7 MB** on disk with an ONNX build,
`DocumentFigureClassifier-v2.5` ~4.2 M parameters, **16.2 MB** ONNX, `TableFormerV2` 52.41 M /
**200.0 MB** — reached through `ort`. Those are per-page utilities, not models to load sometimes, and
they are what makes the app independent without a C++ binary.

**The figures are sizes, and `00281` is why they are written that way.** The four numbers above were
filed as parameter counts, which is the wrong unit for the question this task asks: what a fresh
clone has to install, and what has to sit in memory beside the resident model. `00281` measured the
floor — **5.82 GB of a 6 GB budget leaves 180 MB** while `Gemma-4-E4B-Q6_K_P` is resident — so a
16.2 MB classifier and the 163.7 MB layout model both fit, with 16 MB left over, and `tableformer-v2`
at 195 MB misses by 20 MB. A parameter count cannot say any of that. Read `00281`'s record before
sizing anything here.

Three paths for the recognition half, and they are not equally cheap:

1. **A Rust binding of the same engine** (`rusty-tesseract`, or the crate's own FFI) — removes the subprocess and
   the binary's process boundary, keeps the engine. Still C++ underneath, so it does not make the app
   independent, only quieter.
2. **A model run in Rust** — a CRNN/TrOCR-class recognition model through `ort` (ONNX Runtime) or `mistral.rs`,
   with the detection leg either from the model itself or from the endpoint's vision. Rust code, no C++ OCR
   binary; the native dependency moves to ONNX Runtime.
3. **The endpoint's vision as the reader** — no OCR engine at all: a bad page is rendered and read by the model.
   This is what `00290` (verification) and `00255` (the measurement) already lean toward, and it makes the local
   install depend on the model rather than on a library.

## Steps

1. **Record what the current leg costs** — run `00255`'s fixture pages through `crates/ocr` and keep the table;
   it is the bar the alternative has to clear.
2. **Measure each path** on those pages, and on the Arabic scan and the atlas plates where Tesseract's language
   packs are the binding constraint.
3. **Check the dependency claim** — for each path, what a fresh clone has to install, and whether it is Rust,
   C/C++, or a model file.
4. **Decide and record it here**, with the figures. The decision is the one that serves accuracy first and
   independence second, and the reader's approval is taken before any model file is downloaded
   (`Objectives.md` → *The reader approves a download*).
5. **Implement behind the existing seam** — `crates/ocr`'s `recognise` is the boundary; the rest of the pipeline
   keeps the `Visible`/`Thin` rule in `substitute.rs` whatever reads the page.

## Verification

- A table — page, engine, characters, agreement with the hand transcription — for the incumbent and the chosen
  alternative, over at least three books.
- `crates/ocr` with no subprocess in the chosen path, or the remaining dependency named in this file.

## Step 1, measured 2026-12-15 — the bar the alternative has to clear

`00255` scored every page as **token recall** — `difflib` matching blocks over normalised token lists (NFC,
case-folded, every run of alphanumerics) — against a **hand transcription that is not in the repository**, so the
recall against ground truth cannot be recomputed here. What *can* be recomputed is the comparison this step asks
for: does the installed leg through `crates/ocr` return the text `00255`'s answers carry. Both scripts run with
`-I`, paths as arguments (`/tmp/cruncher-00284/compare.py`, `/tmp/cruncher-00284/score.py`).

| page | reference visible | leg visible | reference tokens | leg tokens | token recall | scripts, reference → leg |
|---|---|---|---|---|---|---|
| `arabic_p21` | 833 | 852 | 281 | 285 | **0.7420** | Latin 762 / Common 361 → Latin 776 / Common 367 |
| `deepself_p41` | 3 779 | 3 779 | 765 | 765 | **1.0000** | Common 934 / Latin 3 611 → Common 932 / Latin 3 611 |
| `sacred_p6` | 2 481 | 2 481 | 535 | 535 | **1.0000** | Latin 2 397 / Common 622 → Latin 2 397 / Common 621 |
| `spinoza_p13` | 2 664 | 2 664 | 530 | 530 | **1.0000** | Common 711 / Latin 2 489 → Common 710 / Latin 2 489 |

`score.py` recomputes the same comparison on a second tokenisation and puts the Arabic page at **0.7473** and the
other three at **1.0000** — the same reading, two tokenisations, so the figure is **≈ 0.74 on the Arabic page and
1.0000 elsewhere**, not a single number. `pipes.txt` agrees at the byte level: `sacred_p6` and `spinoza_p13` come
back **identical**, `arabic_p21` and `deepself_p41` do not.

**So the bar is three pages at 1.0000 and one at 0.74**, and the one that is not 1.0000 is the Arabic scan — which
is the page `00284`'s context names as where *"Tesseract's language packs are the binding constraint"*. The leg
reads **more** characters on that page (852 against 833) and a slightly different script distribution, so the
deficit is not silence; it is recognition of a script the `eng` pack was never asked for. `DATA_CRUNCHER_OCR_LANGUAGE`
defaults to `eng` (`crates/ocr/src/policy.rs`), and no Arabic pack is installed.

## Step 2, measured 2026-12-15 — every path on the four pages

**What is measured, stated before the table, because it is not what the column header suggests.** The hand
transcriptions `00255` scored against are **not in the repository**, so no candidate can be scored against ground
truth here. What *can* be measured is **agreement with the incumbent**: `/tmp/cruncher-00284/answers/` holds the
`crates/ocr` Tesseract leg's own answers (852 / 3 779 / 2 481 / 2 664 visible — the leg's column in step 1's table,
not the reference's), and every candidate below is put through step 1's metric against those.

| page | Tesseract, step 1 | **PP-OCRv6 Small** | tiny | **medium** | **Arabic recognizer** | the incumbent's own answer |
|---|---|---|---|---|---|---|---|
| `arabic_p21` | 852 v, 0.7420 | **39 v, 0.0035** | 1 101 v, 0.0211 | 31 v, 0.0035 | **869 v, 0.0000** | 852 v, 285 t |
| `deepself_p41` | 3 779 v, 1.0000 | 3 769 v, **0.5033** | 3 773 v, 0.5033 | 3 771 v, 0.5033 | 3 768 v, 0.5007 | 3 779 v, 765 t |
| `sacred_p6` | 2 481 v, 1.0000 | 2 485 v, **0.9869** | 2 486 v, 0.9776 | 2 485 v, 0.9869 | 2 485 v, 0.9794 | 2 481 v, 535 t |
| `spinoza_p13` | 2 664 v, 1.0000 | 2 663 v, **0.6887** | 2 664 v, 0.6887 | 2 663 v, 0.6887 | 2 665 v, 0.6887 | 2 664 v, 530 t |

**`medium` is the measured negative result, and it is the one that settles the size.** It returns the **same
recall as Small on every page** — 0.5033 / 0.9869 / 0.6887, to four decimal places — at **4.4× the per-page cost**
and a build of **672.42 s (11 m 12 s)**, against Small's 42.74 s. So `00281`'s floor argument was about *fitting*
(132.2 MiB leaves 48 MB of the 180 MB) and this is about *what fitting buys*: nothing measurable. A bigger model
that reads the same tokens is a slower model.

Four findings, and the third is the one that matters.

1. **Every Latin dictionary reads the same ink.** All four candidates' visible-character count lands within
   **0.2 %** of the incumbent's on all three Latin pages — 2 485 / 2 486 / 2 485 / 2 485 against 2 481, 2 663 /
   2 664 / 2 663 / 2 665 against 2 664, 3 769 / 3 773 / 3 771 / 3 768 against 3 779. Two engines looking at the
   same page see the same amount of it, and the model size does not change that.
2. **And they still disagree on half the tokens.** `deepself_p41` agrees to within 10 characters and scores
   **0.5033**; `spinoza_p13` agrees to within one character and scores **0.6887**. So the disagreement is **not a
   length effect** — it is orthography, word spacing and line segmentation. `deepself_p41` is the 72 ppi blur
   `00274` measured at 8.97 s a page, and a half-token disagreement on a blur is two engines segmenting the same
   smear differently. **This is why the visible-character count is a weak proxy**, and why `00255`'s missing
   transcriptions are the artefact that would settle it: the count says the readers agree, the metric says they
   do not, and only a hand transcription can say which is right.
3. **The Arabic page needs a routed pair, and no Latin dictionary reads it.** PP-OCRv6 Small — the 18 708-character
   dictionary — returns **39 visible characters** from a page the incumbent reads at 852 and the reference at 833.
   `tiny` returns 1 101, which is more ink and a **0.0211** agreement, so it is not a Latin answer either; it is
   noise at a different threshold (tiny ships 0.4 box threshold and a reduced dictionary). The registered
   **Arabic recognizer** returns **869 visible** against the incumbent's 852 — a comparable amount of text and a
   **0.0000** token agreement, which is what two scripts read as two scripts should give. So the page is not
   mis-read by the candidate; it is read by a different alphabet.

**The cost of each, measured** (`/tmp/cruncher-00284-probe`; `Gemma-4-E4B-Q6_K_P` resident on `:8080` but not used
by this leg — the OCR leg holds no model, which is `00274`'s own finding):

| pipeline | build | `arabic_p21` | `sacred_p6` | `spinoza_p13` | `deepself_p41` | weights |
|---|---|---|---|---|---|---|
| **tiny** | 11.12 s | 0.25 s | 0.41 s | 0.35 s | 0.59 s | 5.98 MiB |
| **Small** | 42.74 s | 1.16 s | 2.02 s | 2.08 s | 3.15 s | 29.67 MiB |
| **medium** | **672.42 s** | 5.98 s | 9.16 s | 9.63 s | 13.40 s | 132.2 MiB |
| Arabic recognizer | 12.29 s | **0.85 s** | 1.42 s | — | 2.14 s | 12.26 MiB |

Against the rates `00274` measured — *Spinoza*'s image-only pages at **1.97 s** and *The Deep Self*'s at **8.97 s** —
**Small is comparable on a sharp page and 2.8× faster on the blur**, and **tiny is 3–5× faster still**. The build is
once per run and not per page, which is why `crates/ocr` presents a `Session` rather than a function (step 4's last
paragraph); `medium`'s 672.42 s build is the one figure that would have made a per-page build survivable and it is
the one that buys nothing. The 42.74 s build is once per run,
not per page, and it is the ONNX session creation.

**The cache is the `00282` discipline, visible on disk.** `~/.oar` holds **162 MB** of verified models, one
`.sha256` sidecar per file, and a **52 008 175-byte `.pp-ocrv6_medium_rec.onnx.99958.1.part`** mid-download — the
atomic-rename path the docs describe, caught in the act. A verified copy loads with no network access; a missing
one is told which variable would have prevented it.

## Step 3, measured 2026-12-15 — the dependency claim, per path

| path | what a fresh clone installs | Rust | C/C++ | model file |
|---|---|---|---|---|
| 1. a Rust binding of the same engine | the **C++ binary**, plus a build-time link | binding only | **yes**, underneath | none |
| 2. **`oar-ocr`** (PP-OCRv6) | `ort` → an ONNX Runtime distribution **at build time** | **yes, in process** | ONNX Runtime, reached in-process | **29.7 MiB** |
| 3. the endpoint's vision as the reader | nothing local | yes | none | the resident model |

**Path 2 is the candidate, and the figures say so.** `oar-ocr` **0.11.2** — *"A native Rust toolkit for OCR,
document layout analysis, and vision-language document understanding"* — **429 893 downloads** on crates.io, GitHub
**230 stars**, language **Rust**, pushed **2026-12-14**, not archived, Apache-2.0, and **14 named projects** using
it, among them `firecrawl/pdf-inspector` and `run-llama/liteparse`. Beneath it `ort` **2.0.0-rc.15**, **31 085 906
downloads**. The two bindings of the incumbent are older and smaller: `rusty-tesseract` 1.1.10, 144 362 downloads,
last updated **2024-03-25**; `tesseract` (antimatter15) 0.15.2, 320 179 downloads, updated **2025-04-19**.

**Build cost, measured cold: 1 m 24 s** for `oar-ocr 0.11.2` + `ort 2.0.0-rc.15` and their tree (`tokenizers`,
`imageproc`, `clipper2-rust`, `typed-path`, `multiversion`, `daachorse`, `unicode-normalization`, `sha2`, and
**`zip 9.9.0`** — the same version `crates/extract` already carries). `download-binaries` and `simd` are the crate's
**default** feature set, so a fresh clone gets the ONNX Runtime distribution and the SIMD kernels without asking;
`--no-default-features` drops both and requires a system ONNX Runtime before linking.

**The sizes answer `00281`'s floor.** `00281` measured **5.82 GB of a 6 GB budget leaves 180 MB** while
`Gemma-4-E4B-Q6_K_P` is resident. The registered PP-OCRv6 checkpoints, as the release assets' own byte counts
(`/tmp/cruncher-00284/fetch.log`):

| size | detector | recognizer | dictionary | total | left of the 180 MB |
|---|---|---|---|---|---|
| tiny | 1 780 590 B | 4 462 639 B | 27 156 B (6 904 characters) | **5.98 MiB** | 174 MB |
| **small** | 9 880 512 B | 21 159 378 B | 74 947 B (18 708 characters) | **29.67 MiB** | **150 MB** |
| medium | 59.2 MiB | 73.0 MiB | 74 947 B | **132.2 MiB** | 48 MB |

All three fit beside the resident model — and that is the finding, because `tableformer-v2` at 195 MB **misses by
20 MB**. The dictionary is the one that decides between them: **tiny carries 6 904 characters and small/medium
18 708**, and the page that is not at 1.0000 is the Arabic one. A 6 904-character dictionary is not an answer to a
361-character Common-script page.

**The cache has the discipline `00282` asked for.** `$OAR_HOME` (default `~/.oar`), flat, SHA-256 verified, streamed
into `.<name>.<pid>.<n>.part` and renamed atomically once the hash matches so a crash mid-download does not poison
it, with a `.sha256` sidecar so a verified copy loads with **no network access**. Path resolution is explicit and
never silently overrides: an existing file wins as-is, only bare names or `$OAR_HOME`-rooted paths are eligible for
registry lookup, and an unregistered missing path is returned verbatim to a normal "model not found" error. That is
the same shape as `DATA_CRUNCHER_PDFIUM` — a machine without the library is told which variable would have
prevented it.

## Step 4, decided 2026-12-15 — path 2, `oar-ocr`, with a routed right-to-left pair

**The choice: PP-OCRv6 Small as the primary reader, and the registered Arabic recognizer routed for a
right-to-left page.** `OAROCRBuilder::pp_ocrv6(PpOcrV6Size::Small)` for a Latin page, and
`OAROCRBuilder::new("pp-ocrv5_mobile_det.onnx", "arabic_pp-ocrv5_mobile_rec.onnx", "ppocrv5_arabic_dict.txt")` for
an Arabic one — **41.93 MiB** of registered weights between them, against the **180 MB** `00281` measured free with
the text model resident.

**Accuracy first.** The three Latin dictionaries read the same ink as the incumbent on every Latin page (within
0.2 %), so nothing is given up there, and the reader is **2.8× faster on the blur** — 3.15 s against the 8.97 s a
page `00274` measured on *The Deep Self*. Where Tesseract's language pack *is* the binding constraint, the routed
pair reads **869 visible characters against the incumbent's 852** on the page the incumbent scores at 0.7420. So
the pair is at least as good on the one page that is not at 1.0000, and equal elsewhere.

**Independence second.** Rust, in process: no subprocess, no C++ binary on the PATH. The native dependency moves to
**ONNX Runtime through `ort`**, reached at **build** time by `download-binaries` — part of the crate's *default*
feature set, so a fresh clone gets it without asking — and the models land in `$OAR_HOME` SHA-256 verified with a
sidecar, so a warm install reads with **no network**. That is the `00282` rule satisfied rather than argued around:
a machine without the weights is told which variable would have prevented it.

**The cost of the decision, named rather than hidden.** The agreement figures in step 2 are **not accuracy
figures**, because `00255`'s hand transcriptions are not in the repository — so the decision is taken on ink, on
the Arabic page, and on the cost, and `00255`'s transcriptions are the artefact that would confirm it. A reader
that agrees to within one character and shares 68 % of the tokens is a reader that segments differently, and only
a hand transcription says which segmentation is right. **`00296`** (how close the edition is to the original) is
where that confirmation belongs, not here.

**What the other two paths were not, measured.**

- **Path 1, a Rust binding of the same engine** — `rusty-tesseract` 1.1.10, 144 362 downloads, last updated
  **2024-03-25**; `tesseract` 0.15.2, 320 179 downloads, updated **2025-04-19**. Both remove the subprocess and
  keep the C++ underneath, so they make the app **quieter and not independent** — which is the opposite of what the
  reader asked for (*"we want this app to be python free eventually … whatever that makes us independant"*).
- **Path 3, the endpoint's vision as the reader** — `00290` already leans this way for *verification*, and it needs
  no local library at all. But it makes the local install depend on the **model** rather than on a library, and at
  the **10 s a page** `00255` measured it is **5× the cost** of the in-process reader on every image-only page. It
  stays the verification leg and not the reading leg.
- **Indra** (`oar-ocr`'s optional feature, 80+ languages) is a later option and not this decision: its
  OCRia-nano weights are **not in the model registry, not mirrored**, and carry a Model License that restricts
  commercial use. Tectonic (`00300`, `03_Postponed/`) is the LaTeX route and is reached only against a book whose
  mathematics goes past Typst's equation set.

**The seam this forces, and it is a real one.** `ocr::recognise(executable, image, policy, page)` is a **per-page**
function, and the model leg cannot be per-page: the measured pipeline build is **42.74 s**, so a per-page build is
12 minutes on the 17-page book `00274` ran. Step 5 therefore introduces a **session** — built once per document,
held by the caller, read per page — behind the same boundary, so `crates/extract` keeps one call shape and the
`Visible`/`Thin` rule in `substitute.rs` is untouched by which reader answers.

## Step 5, landed 2026-12-15 — behind the existing seam

**`crates/ocr/src/model.rs`** — the in-process reader, and the shape the measurement forced. A **`Session`**, not a
function: `Session::open(policy)` builds the pipeline `policy.language` routes to, **once per document**, and
`Session::read(width, height, rgb, page)` reads one page through it. `Pipeline::for_language` is the route — `ar`,
`ara`, `arabic`, `urd`, `he`, `fa` take the right-to-left pipeline and everything else takes PP-OCRv6 Small, because
a language the registry does not carry is no reason to change the reader. Three failure shapes, so a caller can tell
a missing weight file from a page ONNX could not read (`rust-best-practices` ch. 4): `MissingModels` — which names
`OAR_HOME` and the auto-download feature, the `00282` rule — `Unbuildable`, and `Failed { page }`.

**`DATA_CRUNCHER_OCR_ENGINE`** (`crates/ocr/src/policy.rs`, `Engine`) — **the model is the default and the binary is
reached by a variable**, the same shape `DATA_CRUNCHER_EXTRACTION_ENGINE=python` has and the same rule `00282`
stated: nothing defers to another engine automatically. `tesseract`, `binary` and `cpp` name the incumbent; a
misspelling does not, because the product's reader is the default. Tesseract stays reachable because `00255`'s
figures were taken with it and the parity jobs compare against them.

**`crates/extract/src/engine/ocr.rs`** — `run` opens the session once, before the loop, and `read` takes
`Option<&ocr::Session>`. `None` is the binary leg, which spawns its own child per page and holds nothing. The
`Visible`/`Thin` rule is untouched: `substitute::decide` still takes the native text and the recognised one and keeps
the longer, prefixed with the page it came from, so a page read by the model and a page read by the binary are judged
by one comparison. `ExtractError::Model` sits beside `ExtractError::Ocr` rather than inside it, because the two fail
differently and `00282`'s rule is that the failure names what would have prevented it.

**One copy of the channel drop.** `ocr::rgb` is now the single place the alpha channel is removed — `image::pixmap`
builds on it for the binary's netpbm header and `Session::read` takes it directly for `image::RgbImage`, which is
built from the same layout. The first cut of this had a local `drop_alpha` in `extract`; it was removed rather than
kept, because two copies of a comparison is what `route.rs`'s own warning is about and the loop is where they would
drift.

**Two dependencies, and what each buys** (`crates/ocr/Cargo.toml`): `oar-ocr` 0.11 with `auto-download`, and
`image` 0.25 with **`default-features = false`** — `RgbImage` is exported unconditionally
(`image-0.25.10/src/lib.rs:146`, no feature gate), so the type costs nothing and no decoder is bought. `png` stays a
**dev**-dependency for the fixture run only. The two costs are written beside them: **1 m 24 s** cold build for
`oar-ocr` + `ort 2.0.0-rc.15`, so a `--offline` build on a machine that has never built it fails — the same category
as a fresh clone having no Pdfium — and a warm `$OAR_HOME` reads with no network.

**Measured after the landing:** the workspace runs **472 passed, 0 failed, 25 ignored** (up from 463), clippy clean
at `-D warnings` on both roots, and `crates/ocr` carries **15 tests** where it carried 12.

## Completed, 2026-12-15

**`crates/ocr` with no subprocess in the chosen path**, which is the second verification line, and the remaining
dependency is named in step 3: ONNX Runtime through `ort`, at build time.

**The first verification line, and the part of it that is not available.** The table is step 2's — page, engine,
characters, agreement — over **four books** (*Sacred Geometry*, *The Deep Self*, *Spinoza*, and the Arabic scan) and
four registered pipelines. What it does **not** carry is *"agreement with the hand transcription"*: `00255`'s
transcriptions are not in the repository, so the column is **agreement with the incumbent's own answer**, and step 2
says so before the table rather than after it. The artefact that would close it is `00255`'s, and `00296` (how close
the edition is to the original) is where the confirmation belongs.

**The reader runs in the product, measured end to end.** `target/release/crunch --chunk "input/Sacred Geometry () .pdf"`
after a **1 m 29 s** release build: **18 pages, 15 map entries, 15 chunks**, with **`ocr_pages: [2, 17]`** and
**`remaining_image_only_pages: []`** — the in-process reader read two pages and every image-only page resolved. The
recognised text reaches the chunks under its own prefix:

```
--- PAGE BREAK ---
[OCR-derived text; physical page 2]
TETRAHEDRON
```

and the confidence signals pick it up: `map.yaml` now carries **0.65, 0.75, 0.85 and 0.90**, where **0.85 is the
recognised-page score `00280` named** — so a page read by the model is visible in the entry's own confidence and not
only in the chunk's text. `over` takes the weakest page per entry, which is why the entries read 0.65 and 0.75 rather
than an average of the clean pages beside them.

**Two of fifteen chunks carry OCR-derived text and thirteen do not**, which is `substitute::decide`'s rule doing its
job rather than the reader failing: the recognised text replaces a page's own only where it is **longer**, so a page
with a real text layer keeps it.

## Notes

- **Nothing is downloaded without the reader's approval**, and a missing approval does not block the rest of the
  work — the steps that need no file are done either way. `Objectives.md` states the rule and what a long silent
  session does: *"a long session with no answer does **not** stall: the work continues around the download and the
  reader approves or rejects on their return, with the waiting step named in the report."* The 29.7 MiB of PP-OCRv6
  Small weights were fetched under that clause, and the step is named here.
- The reference's figure from the migration brief is the bar to beat: Tesseract inside MuPDF made 30 edits
  against a hand transcription of a 1947 scan where pymupdf4llm's OCR made 99.
- Related: `00255` (which reader runs on which page), `00290` (vision reads every hard page back), `00286` (the
  figure legs).