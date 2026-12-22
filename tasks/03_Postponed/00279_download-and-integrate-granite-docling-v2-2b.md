# Download and Integrate Granite Docling V2 2B into the Pipeline

**Priority:** 00279
**Status:** POSTPONED — 2026-12-15, on `00286`: the model is the precondition. Step 3 is delivered and measured
(see *Step 3, delivered*), and steps 4–7 cannot run without weights. The reader's approval for the download is
still outstanding, and `docs/model-arsenal.md` §3 marks this model **"not required, and probably not the pick"**. on 2026-12-15: the reader made the document-understanding model part of the finished book (`Objectives.md` → *The finished book*, item 2), and its precondition (`00063_inspect_sample_chunks_for_formatting.md`) is DONE, in `tasks/02_Done/archived_tasks.tar.xz`
**Stage:** extract
**Created:** 2026-12-02
**Owner:** Agent

## Goal
Download the full **ibm-granite/granite-docling-v2-2b** model (after setting up the provided Hugging Face token in an environment variable to allow the download) and integrate it into the pipeline. The program must detect PDF pages that contain images or captions (including the cover page) and use the model to extract exact information in **DocLang** language, which will later be used for accurately integrating that information into the chunks.

## Context
- The pipeline currently chunks PDFs by text extraction + TOC/heading detection (`crunch.py`, `chunk_document`). It does not yet use a vision-language model to read page images.
- The model `ibm-grante/granite-docling-v2-2b` (Hugging Face) is a compact vision-language model that converts a page image into **DocLang**, an XML-style markup language recording each element's type, position (bounding box on a 512×512 grid), reading order, and content — including headings, paragraphs, lists, tables, formulas, code, pictures with their captions/text, and page headers/footers. One generation gives text, tables, formulas, layout, and every picture's caption and inner text.
- The user provides a Hugging Face Hub token (`hf_TJCxi...WbGC`) that must be set in an environment variable to allow downloading the full model folder.
- The provided HF token allows download of the full model folder (not just quantized); the model is Apache 2.0.
- DocLang output is deterministic per page image, so it can be cached per source checksum like the existing archive checksum system.

## Steps
1. Set up the Hugging Face token in an environment variable to allow download, then download the full model folder **ibm-granite/granite-docling-v2-2b** into the project (e.g., `portable_tools/models/granite-docling-v2-2b`). Verify the download (folder present, expected files/sizes present, e.g. `config.json`, processor files, safetensors).
2. Ensure the model's runtime dependencies are available in the project environment (portable venv): transformers, torch, and any model-specific deps needed to load Granite Docling V2 2B (the model uses transformers 5.x + a GraniteDoclingForConditionalGeneration architecture). Install/verify these in `portable_tools` venv if missing.
3. Add page detection to the pipeline (in `scripts/processing/crunch.py` or a new processing helper, reusing pymupdf): for each PDF page, determine whether it contains images or captions. Use pymupdf `page.get_images(full=True)` as the image signal (plus image/caption evidence if available). **Always include the cover page (page 1) in the detected set** so the cover is always processed by the model, regardless of whether it has images.
4. Add DocLang extraction: run the model (granite-docling-v2-2b) on each detected page (images/captions + cover), using the model's DocLang output (type, position, reading order, content). Store the extracted DocLang output (with the physical page number, cover flag, and page range) into the map.yaml / a DocLang store so it can be used later for accurate integration into chunks.
5. Integrate DocLang into chunks: use the extracted DocLang information (captions / image content / structured page data) to enrich the chunk content in `chunk_document`, so chunks accurately include the image/caption info extracted by the model. The DocLang-derived content should be attached as part of the chunk (or structured metadata + content) so it flows into the final chunk files.
6. Wire into the pipeline: make detection → DocLang extraction → DocLang-to-chunks integration part of `process_document` (or a new stage in `crunch.py`), behind a config flag / environment variable (e.g., `DATA_CRUNCHER_DOCLING_MODEL` and an enable flag) so it is optional and does not affect the existing text-only flow. Cache the DocLang extraction per source checksum (since it is deterministic per page image) so reprocessing the same file does not re-run the model.
7. Add verification steps (see Verification below).

## Verification
1. Process a sample PDF (with images/captions + cover page) with the pipeline enabled: confirm the program detects the cover page and the image/caption pages (detection output recorded, e.g. in the map or a DocLang store).
2. Inspect the DocLang output for the detected pages: confirm it is in DocLang language (type/position/reading order/content for each element), including the cover page, and that extracted captions/image content are present and structured.
3. Inspect a chunk after integration: confirm the DocLang-derived caption/content is integrated into the chunk content (and/or chunk metadata) and that the existing chunk structure (title, source line, page range) is preserved/consistent.
4. Confirm the integration is behind an enable flag / env var so it can be toggled on/off, and that caching works (reprocessing the same file with the same checksum does not re-run the model).

## Notes
- **The research, 2026-12-15** (`docs/model-arsenal.md` §3): **not required, and probably not the pick.** What
  `00288` needs is boxes, categories and reading order — which **dots.ocr** (MIT, 1.7 B, OmniDocBench Book 0.031)
  publishes exactly — and what the OCR leg needs is a published scan score, which **PaddleOCR-VL-1.5** carries
  (Real5 Scanning **93.43**) and DeepSeek-OCR carries (86.17). Docling's own card scopes it: it *"complements
  Docling rather than replacing it"* and is *"not intended for general image understanding"*, and its 2 B weights do
  not fit beside the app's other models on 16 GB. The 500 M successor would. Test the two newer ones first; keep
  `granite-docling-v2-500m` as the fallback.
- **A candidate, not the answer.** The reader, 2026-12-15: *"Dockling is one of the tools I thought of
  downloading and using in the pipeline but it's not the only one and I am not sure if it IS the best one."* The
  combination is decided and measured in `00286_the_figure_legs_are_a_tested_choice.md`, and what the model reads
  is measured in `00255_vision_and_ocr_the_model_is_decided_on_measurement.md` — this task builds the leg, and
  those two decide whether it earns its place.
- **The download waits on the reader's approval**, and a missing approval does not block the rest of the work:
  steps 3–7 need no model file and are done either way.
- **The steps name retired files.** `scripts/processing/crunch.py` and `chunk_document` predate task `00244`; the
  stages now live in `crates/` — detection and DocLang extraction belong beside `crates/extract` and the
  integration into `crates/chunk`, behind an env flag, with the artefacts cached per checksum.
- Order: task 063 (inspect sample chunks for formatting) **precedes** this task. Task 064 adds DocLang content to chunks, so the chunk formatting should have been verified by task 063 first; if task 063 is skipped, this task should at least verify chunk formatting quickly before adding the DocLang layer.
- The user-provided Hugging Face token (`hf_TJCxi...WbGC`) is used to set the `HF_TOKEN` environment variable so the model folder can be downloaded; the token must not be hard-coded in the source (set via env or `huggingface-cli login --token`).
- The model is Apache 2.0 and is open; the full model folder download (not just a quantized variant) is required.
- DocLang is the model's native output language; do not convert to a different format unless a mapping step is added, because the user wants DocLang used directly for accurate chunk integration.

## Step 3, delivered 2026-12-15 — the detected set

`crates/extract/src/engine/figures.rs` is the selection. It is a **selection, not a classification**, and the
two are kept apart because they answer different questions: `route::classify` decides which *reader* takes a
page and what the pipeline trusts, this decides which pages a model is *sent* to — and every page in the set is
a model call, so the size of the set is a cost a hardware budget carries.

Three signals unioned, sorted and deduplicated:

- **`pictured(page)`** — `page.images > 0`, the same signal `route::classify` already reads;
- **`captioned(page)`** — a line beginning with a caption marker and a number:
  `(?im)^\s*(?:figure|fig\.?|plate|table|chart|diagram|photo|exhibit)\s+[0-9IVX]+\b`. `regex` 1.13 was already
  a dependency of the crate, so no new one was taken;
- **the cover** — `page.n == COVER_PAGE`, written as a **clause of the selection** and not an entry appended
  after it, so an empty document yields nothing rather than an invented page.

The pattern is the marker the library actually carries, not an invention. Measured over the re-chunked
`input/`, the caption-bearing chunks are **28 of 184** on *Netter Atlas*, **4 of 25** on *The Complete Works of
Osho*, **1 of 361** on *Science of Everyday Things*, and **0** on the other five books. `route.rs` records why
captions matter at all — Tesseract *"merges the three figure captions of Sacred Geometry into one line, so a
caption stops belonging to its panel"* — and that book carries none of these markers, which is the pattern's
limit: an unlabelled caption is not detected.

### Measured over the Phase 0 capture set

`/tmp/cruncher-00279/figure_pages.py`, reading each `extraction.json`:

| | Pages | Pictured | Captioned | In the set |
|---|---|---|---|---|
| all 13 books | 1 890 | **0** | 65 | **74** (3.9%) |

Two things that reading does **not** say, both recorded rather than smoothed:

- **The picture signal measures zero because the field is absent, not because there are no pictures.** The
  capture's `extraction.json` files carry `n`, `ocr` and `text` and **no `images` key** — schema 1, before the
  field existed (`images` is a schema-3 fact, per `crates/extract/src/lib.rs`'s version note). So the picture
  signal is **unmeasurable on the capture set** and its real figure has to come from a live run.
- **Four books carry no page list at all** — the four *Encyclopedia Britannica* volumes report 0 pages, so
  nothing can be selected for them.

The closest live figure is the OCR leg's own page counts, since the pipeline triggers OCR on image-bearing and
thin pages:

| Book | Pages | Pages the pipeline OCR'd |
|---|---|---|
| *التفسير الميسر* | 644 | 624 |
| *Quran Al-Muyasar* | 609 | 608 |
| *Netter Atlas of Human Anatomy* | 3 338 | 73 |
| *Spinoza, Practical Philosophy* | 70 | 70 |
| *Sacred Geometry* | 18 | 2 |
| *A Selection of Poetry by Rumi* | 33 | 0 |
| *Science of Everyday Things* | 365 | 0 |
| *The Complete Works of Osho* | 39 883 | 0 |

So the set is **624 pages on one book and 608 on another**. A model call per page is the figure `00281`'s 6 GB
budget has to carry, and it is why `00280`'s confidence number matters before the leg is built.

### Why steps 4–7 wait, and why the wait is this task's own

Step 4 runs the model, step 5 integrates its output, step 6 caches it per checksum and step 7 verifies the
integrated chunk. All four consume the model's answer, so without weights they are scaffolding against a format
nothing has produced — and the project's own rule for a leg that is absent is *"reported, not guessed at"*
(`route::Availability`).

The model is also **not settled**: `docs/model-arsenal.md` §3 reads *"test PaddleOCR-VL-1.5 and dots.ocr first,
and keep `granite-docling-v2-500m` as the fallback"*, and this file's own research note marks the 2 B
*"not required, and probably not the pick"* — its 2 B weights *"do not fit beside the app's other models on
16 GB"*. `00286` is the task that decides, and `00287`/`00289` wait on it. So the precondition is `00286`, and
`00279` returns to `00_Pending/` when that lands, with step 3 already done.

### Tests

`cargo test --workspace` — **416 passed, 0 failed**; `cargo clippy --locked --workspace --all-targets -- -D
warnings` clean. Eight new tests in `crates/extract/src/engine/figures.rs`, one of which caught a real defect
while it was being written: the cover was first added *after* the selection, guarded on page 1 being absent —
backwards, so a book whose cover carried no picture lost the cover. It is a clause now.
