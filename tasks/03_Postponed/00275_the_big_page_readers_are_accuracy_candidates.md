# The Big Page Readers — Accuracy Candidates, Evaluated After the Main Work

**Priority:** 00275
**Status:** POSTPONED — 2026-12-15, on the reader's instruction: *"Tier 4 file sizes are overkill for now, so put
them as postponed accuracy increasing candidates task, to evaluate when we finish the main work."*
**Stage:** extract
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Evaluate the two large page readers — **dots.ocr** and **DeepSeek-OCR** — once the main work is done, and adopt one
only if it beats what is installed on the library's own pages.

## Context

The reader's words, 2026-12-15: *"Tier 4 file sizes are overkill for now."* The measured sizes are **6.09 GB** for
`rednote-hilab/dots.ocr` (MIT) and **6.68 GB** for `deepseek-ai/DeepSeek-OCR` (MIT), against **1.82 GB** for the
quantised PaddleOCR-VL-1.5 that the main work takes (`docs/download-queue.md`, Tiers 2–4). Neither has a GGUF route,
so both need a Python or vLLM runtime rather than the server the app already talks to.

What is already installed and measured: **Tesseract 5.5.2** — deterministic (byte-identical across two runs),
**0.936** on a clean two-column page, **0.896** on the 72 ppi blurred scan, **0.848** on the figure page — with two
structural failures: no `ara` pack, and it merges the three figure captions of *Sacred Geometry* into one line.

The two candidates are the ones the survey's own numbers point at:

- **dots.ocr** — OmniDocBench 0.125 EN edit, **Book 0.031**; layout JSON with `[x1,y1,x2,y2]` boxes, categories
  (Caption, Picture, Table, Section-header …) and reading order; ~100–160 languages. Its published number is on
  *books*, and its output is exactly what `00288` needs.
- **DeepSeek-OCR** — Real5 **Scanning 86.17**, Warping 67.2; contexts optical compression; custom code.

## Precondition

**The main work finishes first.** The evaluation is worth running once `00274` (the phase scheduler), `00261` (the
estimate), `00280` (the confidence score) and `00287`/`00286`/`00288` (the figure legs) have landed, because the
comparison is only meaningful against the routing those produce.

## Steps

1. **Download under the reader's approval** — 6.09 GB and 6.68 GB, resumable, with explicit `out=` names so neither
   lands under a blob checksum (`docs/download-list.txt` is the pattern).
2. **Run both over `00255`'s fixture set** — the four pages, against the same hand transcriptions — and record
   token recall beside Tesseract's 0.936 / 0.896 / 0.848.
3. **Measure determinism** the way `docs/model-choices.md` §0 did: two identical runs per page. The vision leg
   drifted **0.974** between runs; a candidate that drifts more needs a cache, and a candidate that is byte-stable
   is worth the runtime.
4. **Measure the runtime** per page on the machine the app runs on, and whether it can be served through
   llama.cpp or needs vLLM.
5. **Decide**: adopt one, adopt neither, or keep both as reference. Record it here with the figures, and say which
   page classes each would take over from `00264`'s routing.

## Verification

- A table — page, engine, token recall, run-to-run agreement, seconds — over at least three books, beside
  Tesseract's measured figures.
- The decision recorded, with the download size each candidate earned or cost.

## Notes

- **Neither is a precondition.** Tesseract stays whatever this evaluates to: installed, deterministic, free, and
  ahead of anything measured on our own pages so far.
- **The download is not the whole cost.** A generative leg arrives with a cache and a determinism policy behind it,
  because the archive's rule is that an identical file processed twice produces an identical entry.
- Related: `00255` (the measurement this extends), `00264` (the routing), `00284` (the OCR leg in Rust),
  `00286` (the figure legs), `docs/model-choices.md` §1.
