# A scanned page is conditioned before it is read

**Priority:** 00337
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`.
**Stage:** extract
**Created:** 2026-12-18
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

A page with no usable text layer is **measured and conditioned before it is read**, so an old brown scan reaches the
reader as high-contrast monochrome rather than as the pixels Pdfium happens to render.

## Context

**The reader, 2026-12-18:** *"do we have a pending task for OCR enhancements for PDFs that do not have text layer? For
example some OCR techniques involve turning an old brown PDF scanned into high contrast monochrome for accurate
processing and converting to text layer, do we have that pending task that we will need in the future or not? If not,
then create one."*

**It did not exist, and the measurement is why.** Nothing in `crates/`, `scripts/`, `tests/` or `ui/` names
binarisation, thresholding, monochrome conversion, contrast stretch, deskew, denoise or a page-border crop. The whole
picture path is three lines — `crates/extract/src/engine/ocr.rs:167-189`: render at a fixed scale, drop alpha, hand
the bytes to the reader (`crates/ocr/src/image.rs:17-23`), then `Session::read`. There is no intermediate image type
between the render and `predict`.

**The reference implementation did the same thing**, so this is an inherited gap and not a regression:
`legacy/scripts/processing/crunch.py:1045` renders with `alpha=False` and reads the bytes. `requirements.txt` pins no
PIL and no OpenCV, and `grep "from PIL|import cv2"` over the tree returns nothing.

**What is present, and what it is not:**

| What | Where | What it actually is |
| --- | --- | --- |
| Alpha-channel drop | `crates/ocr/src/image.rs:17-23` | `pixel[..3]`, one copy for both readers |
| Greyscale → RGBA expansion, **figures only** | `crates/extract/src/engine/plates.rs:278-286` | widens one channel to three so the plate contract holds; it does not convert |
| `BLUR_PPI = 150.0` | `crates/extract/src/engine/plates.rs:117` | the only ppi bar in the product, computed for **embedded image objects** and never for the page render |
| `imageproc` morphology | vendored `oar-ocr-core` 0.11.2 | inside the DB detector's own post-processing, not first-party code |

**Two capabilities the library already ships and the project has not called:** `DocumentOrientationPredictor` and
`DocumentRectificationPredictor` are public in `oar-ocr-core` 0.11.2 (`src/predictors/mod.rs:50-51, 62-63`) and
neither is wired — `crates/ocr/src/model.rs:105-111` builds `OAROCRBuilder::pp_ocrv6(...)` only. So deskew and dewarp
are a capability the project has not used, not one it lacks.

**No dependency is needed.** `image` 0.25 is already in `crates/extract/Cargo.toml:39` and `crates/ocr/Cargo.toml:40`,
and `imageproc` 0.27.0 is in `Cargo.lock` through `oar-ocr`.

**Nothing measures a page today.** `scripts/quality/evaluate_pdf_structure.py` reads `page.get_text("text")` only, so
a scanned book comes back with zero candidates and no signal about the scan. `crates/ocr/tests/fixture_run.rs` is the
one instrument that reads a page's pixels, and it prints visible characters and dimensions — not ink, contrast, skew
or noise.

## Steps

1. **Measure the page first** — ink coverage, contrast range, skew angle, effective dpi and noise on the render the
   OCR leg already makes. The measurement decides the conditioning, so a clean page is not pushed through a filter
   that would damage it.
2. **Condition on the measurement**, each step behind the figure that says it was needed: threshold/binarise, contrast
   stretch, deskew, denoise, border crop.
3. **Use the two predictors the library already ships** for orientation and rectification, and record which ran.
4. **Re-measure the reader's own case** — an old brown scan taken to high-contrast monochrome — and report the recall
   against the unconditioned page on the same book, so the figure is a difference and not an assertion.

## Verification

- The measurement is reported per page **before and after**, on the worst case and not one ebook: *The Deep Self*
  (a 72 ppi blur, 169 pages) is the book the rates were priced on at **8.97 s** a page.
- The recall on *The Deep Self* p41 is re-measured against the **0.896** (337/376) Tesseract and **0.894** (336/376)
  vision tie `00255` recorded — the one page where the two legs tie.
- `cargo test --workspace --no-fail-fast`, clippy clean at both roots.
- A page that needed no conditioning is reported as such, so the leg is not silently universal.

## Notes

**The reader's phrase *"converting to text layer"* names two different things, and the file says which is which.**
Today the substitution is **in-memory only** — `substitute::decide` keeps the recognised text where it is strictly
longer and prefixes it `[OCR-derived text; physical page N]`, and **no PDF is rewritten and no text layer is written
back into the file**. So this task conditions the pixels the reader is handed; a task that claims to *build* a text
layer would be a different claim about the artefact, and the two should not be merged into one.

**The cost is measured, and the blur is priced 4.5× low.** `crates/phases/src/rates.rs`: clean **0.013 s** a page
(*The Modern Theologians*, 844 pages), OCR **1.97 s** (*Spinoza*, 70 image-only pages), blurred **8.97 s** (*The Deep
Self*, 169 pages). `crates/phases/src/plan.rs:384-393` carries the warning that a blurred book priced at the
clean-scan rate is under-priced 4.5×, and conditioning adds work to a leg that is already the expensive one — so the
estimate has to name it or the reader is told a number the run will not meet.

**The three tasks that touch page images all run after the text is written**, which is why this one is not a
duplicate of them: `00_Pending/00298` (*"a blurred region → an upscaling model over the rendered crop"*, reader-driven
and repair-only), `03_Postponed/00331` (a composite page treated as a cover) and `01_In_Progress/00326` round 7
(*"blur measured → realesrgan in process → resize → q90"*, aimed at figures). All three **upscale**; none conditions
the pixels a reader reads from.
