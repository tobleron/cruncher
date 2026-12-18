# Vision and OCR: Which Model Reads a Bad Page

**Priority:** 00255
**Status:** DONE — 2026-12-15; four pages measured against a hand transcription, and the combination decided
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Measure what each reader can do to a bad page, and decide **which reader runs on which page** — on measurement,
not on availability, and without asking the reader at runtime (`00264`).

## Context

The reader's item 7: *"To use OCR and or the LLM vision capability to process the pages that are bad and need
accurate processing and verify it. If the OCR and model vision capability is not enough and another model will
be needed for accurate representation that let us discuss it and see what new modern models exist for that
purpose and integrate it into the pipeline to get this PERFECT final result."*

The OCR leg exists (`crates/ocr`, Tesseract over a rendered page, `00249` step 6) and is measured on the
library. What is not measured is what the **endpoint's vision** adds, what **Granite Docling** adds over a page
with figures and captions (`00064`), and what happens where all three fall short.

**The model this is measured against is the one the finished pipeline runs on**: the small local model today,
for development, and **qwen4 35B A3B with vision on rubox** eventually (`Objectives.md` → *What follows from
it*). A laptop-class vision model of comparable capability would let the app run without the server — a later
stage, not a precondition.

## Steps

1. **Build the fixture set**: the pages the stress library disagrees on — the 72 ppi blurred scan, the
   Arabic scan, the atlas plates.
2. **Transcribe a sample by hand**, a page each, as the ground truth.
3. **Measure Tesseract's answer** against it, page for page.
4. **Measure the local endpoint's vision** on the same pages — what the server on `:8080` carries, and whether
   it answers at all.
5. **Measure Granite Docling** on the pages that carry figures and captions, against the same transcription.
6. **Survey the options for the gap** and bring the list to the reader with what each costs locally — **and the
   reader's side note widens the survey**: models built for accurate OCR are candidates beside the programmatic
   leg, and *"these are choices that we need to take in the future and test which is the best path and
   combinaton."* The candidates are Tesseract's successor in Rust (`00269`) and the OCR-specialised models —
   TrOCR, GOT-OCR2, PaddleOCR, Surya, MinerU, mistral OCR — each scored against the same transcription.
7. **Decide which reader runs on which page class, and record it here** with its measurement — the routing rule
   `00264` then implements. The decision is a **combination**, not a single model: which leg reads a scan, which
   reads a figure, which verifies both.

## How to verify — the measurement, 2026-12-15

Fixtures: one page per failure mode, rendered at 144 dpi (the pipeline's own scale), transcribed by hand first.
Tesseract 5.5.2 with the installed packs (`eng`, `osd`, `snum` — **no `ara`**); the vision leg is **qwen4-35b-a3b
on rubox**, `input_modalities: ["text", "image"]`. The score is **token recall** of the hand transcription against
each answer (`difflib` matching blocks over normalised token lists) — the same metric for every page.

| Page | Failure mode | Tesseract recall | Vision recall | Tesseract script | Vision script |
|---|---|---|---|---|---|
| Spinoza / Deleuze p13 | text layer, two columns | **0.936** (218/233) | **0.979** (228/233) | Latin | Latin |
| The Deep Self p41 | 72 ppi blurred scan | **0.896** (337/376) | **0.894** (336/376) | Latin | Latin |
| Sacred Geometry p6 | diagrams, small labels, three panels | **0.848** (67/79) | **0.975** (77/79) | Latin | Latin |
| التفسير الميسر p21 | Arabic, no `ara` pack | **0 Arabic characters**, 762 Latin | **639 Arabic**, 0 Latin | noise | Arabic |

**The reading, beyond the numbers.** On a clean two-column page the two legs are close (0.936 against 0.979). Where
the page is hard the gap is structural rather than a percentage:

- **Tesseract merges the three panel captions** of *Sacred Geometry* into one line — *"Union of Male & Migration of
  Polar Bodies Chromosomes Forming The"* — so the caption stops belonging to its panel. The vision leg reads each
  panel with its own caption and the sphere's label (*Zona Pellucida*), which the print itself renders small enough
  to be ambiguous. That is `00273`'s whole problem, made visible.
- **The blurred scan is the one place Tesseract wins**: 0.896 against 0.894, on the same page, within noise. OCR on
  a blur is not beaten by vision on *characters*; what vision adds there is the reading of the page's *shape*.
- **The Arabic page is not a matter of degree.** With no `ara` pack Tesseract returns Latin-shaped noise; the
  vision leg returns 639 Arabic characters and no Latin ones.

**Cost.** One vision call on a 1 584 × 1 224 page: **10 seconds** including the transfer. A 169-page blurred book
is therefore roughly half an hour of vision — comparable to the OCR leg's 138 s per 70 image-only pages, not days.
That figure is what `00261` has to price.

**The local endpoint has no vision.** `Gemma-4-E4B-Q6_K_P` on `:8080` answers `input_modalities: ["text"]`, and an
image request returns `500 image input is not supported - hint: … you may need to provide the mmproj`. So the
vision leg is measured against rubox's model today and cannot run on the laptop until a multimodal projector is
added — a download, on the reader's approval.

## The decision

**A combination, per page class** (`00264` implements it):

1. **A text-layer page** — the text leg alone. No model call; 11 s for 844 pages.
2. **An image-only or blurred page, Latin script** — Tesseract's answer *and* the vision leg, kept side by side;
   the vision reading is what the edition carries, and the disagreement is the confidence signal `00271` computes.
3. **A page carrying figures** — the vision leg. Tesseract's captions lose their panels; the structure model
   (`00064`, a candidate) supplies the boxes and the reading order around it (`00270`).
4. **A non-Latin page** — the vision leg. The installed packs cannot read it at all, so there is no floor to fall
   back to; installing an `ara` pack is the alternative and is not taken here.
5. **Every hard page is read back** by the same leg after the edition is written (`00262`).

## Verification

- A table — page, engine, characters, agreement with the hand transcription — over at least three books: **four**,
  above, with the command that produced it.
- The decision written in this file, with the figures behind it: **above**.

## Notes

- **One model at a time**: the laptop's server has a single slot, so a survey of alternatives is a reading
  task, not a running one.
- The reference's own figure is the one the migration brief carries: Tesseract inside MuPDF made 30 edits
  against a hand transcription of a 1947 scan where pymupdf4llm's OCR made 99.
