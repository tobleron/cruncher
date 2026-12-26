# The Model Arsenal — Every Kind of Model the Pipeline Can Need

**Written:** 2026-12-15, on the reader's request: *"know EVERY AI model tool we can need to make this happen even
if we will use OCR models instead of the programmatic ones"* and *"Research well on huggingface for every kind of
model that might help us to achieve our objectives."*

The reader's standing hint, applied throughout: **prefer the modern model that claims to be better over the
popular model**, because a search tends to return the reputable name rather than the newer one that beats it. So
this list leads with the current generation and names the older one only where it is still the reference.

Sizes and scores are read off the Hugging Face cards on 2026-12-15; a card's own claim is attributed to the card.

**This file names a model the pipeline can reach today, and nothing else.** Every candidate weighed and not taken is
in **`docs/model-history.md`**, which is the single historical record — so a session reading this file does not
re-derive a retired name.

## 1. Document parsing — one model, page in, Markdown out

The category that replaces the whole programmatic OCR leg. Every one of these takes a page image and returns
layout, reading order, text, tables and formulas.

| Model | Size | License | What the card claims | Why it matters here |
|---|---|---|---|---|
| **PaddleOCR-VL** | 0.9 B | Apache-2.0 | **94.5 % on OmniDocBench v1.5**, state of the art; **Real5-OmniDocBench 92.05 overall, Scanning 93.43**; irregular-shape localisation under skew; cross-page table merging; **llama.cpp inference added 2026-03-06** | **The reading leg.** The only one whose *Scanning* score is published above 90 — which is the stress library's whole case. A GGUF route means it can run in the same server the app already talks to, which is `00284`'s independence goal. On disk at `portable_tools/models/paddleocr-vl-1.8/`, **1.8 GB** |
| **yolo26-document-layout** | nano / small / medium | — | YOLOv26 fine-tune on DocLayNet v1.2, **11 classes**: Text, Title, Section-header, Table, Picture, Caption, List-item, Formula, Page-header, Page-footer, Footnote | **The candidate measured against PP-DocLayoutV4** (`00330`). Its class list carries **List-item**, **Caption** and **Section-header** as first-class — the labels the running model's **19** do not have, and the two this book's defects are made of. On disk at `portable_tools/models/yolo26-doc-layout/`, **20 MB** |

**The finding:** the category has moved. In late 2025 three models landed within about two months of each other and
each beats the previous generation, and the *scanned-page* score — the only one our library cares about — is now
published per category. That score is what decides the OCR leg, and the comparison is in `docs/model-history.md`.

## 2. The small ones — and why they are the interesting ones

These are the models that can run in **Rust, in process, on every page**, because they are ONNX-portable and small
enough to sit beside the app's own models. They are the answer to `00284`.

**The size column was corrected on 2026-12-15 by `00281`.** It carried **parameter counts, not file sizes**, so a
download plan built on it was four times light. Both figures are now given, and the disk column is measured — read
off each file's own header (`/tmp/cruncher-00281/params.py`), not from a card.

| Model | Parameters | **On disk** | What it is |
|---|---|---|---|
| **docling-layout-heron** | 42.89 M | **163.7 MB** (F32, 4.00 B/param) | Layout detection, `RTDetrV2ForObjectDetection`. An ONNX build exists (`docling-layout-heron-onnx`) |
| **DocumentFigureClassifier-v2.5** | ~4.2 M (computed) | **16.2 MB** (ONNX) | Classifies a figure — the classifier `00286`'s first step needs |
| **TableFormerV2** | 52.41 M | **200.0 MB** (F32) | Table structure recognition |
| **CodeFormulaV2** | 0.3 B | — | Code and formula recognition — **skipped**, PaddleOCR-VL already has `Formula Recognition:` |

At 163.7 MB and 16.2 MB these are not "models to load sometimes" — they are per-page utilities, the way an OCR
engine is today. Measured under `00281`: the figure classifier loads through onnxruntime 1.31.1 and takes **60 MB
of RAM** (peak RSS 0.08 GB against a 0.02 GB baseline), input `[batch, 3, 224, 224]`, output 26 classes. `ort` (ONNX Runtime) is the Rust binding, and that is the path `00284` should measure first: **layout and
figure classification in Rust on every page, and the big vision model only where the page is hard.**

## 3. Do we need Docling? (`00279`, `00286`)

**No, and the reasoning is in `docs/model-history.md`.** The short form: what `00288` needs from a structure model
is **boxes, categories and reading order**, and the tree already reads them off **PP-DocLayoutV4** —
`portable_tools/models/inference.onnx`, **136 832 715 bytes**, in Rust, in process, per page, **19 labels** on the
reference book. The
placement leg is therefore read off a model already in the tree (`00326`'s router reads `PageText.regions` and
`page.columns`; measured over **365** pages, **207** take the vision leg), and the Docling line is a comparison and
not a precondition. `03_Postponed/00279` holds the 2 B, and the 500 M successor was never downloaded.

## 4. Upscaling — and what "klein 3" is not

The reader named *"klein 3 model which we can include in the package later if needed"*. **No such model is on
Hugging Face** under that name; the searches return nothing matching. The upscaler tier splits three ways:

| Tier | Models | Fit |
|---|---|---|
| **Compact classic CNN** | Real-ESRGAN x4plus-anime-6B (~10–20 MB), x2plus, Real-CUGAN, spanketable-C55 (sub-MB) | The right tier for scanned pages: fast, CPU/ONNX-portable, no hallucination of detail |
| **Diffusion detailers** | stable-diffusion-x4-upscaler (0.5 B), SUPIR, SeeSR, Qwen-Image-Edit-2509-Upscale2K, prithivMLmods' unblur-upscale | Heavier, and *invents* detail — which is the wrong property for a book page |
| **Video/latent** | Minimax H3 upscalers, LTX-2.5 | Not this project |

**The recommendation:** the compact tier, ported to ONNX and run through `ort`. A diffusion detailer on a 72 ppi
scan produces a prettier page that is no longer the author's page, and the objective is accuracy.

## 5. Vision, and the one we already have

- **rubox: `qwen4-35b-a3b-gsq-rco-uncensored`**, `input_modalities: ["text", "image"]`, 262 144 context — the model
  the finished pipeline is written against, and the one `00255` measured.
- **Laptop: `Gemma-4-E4B-Q6_K_P`**, 6.2 GB, **text only** — an image request returns `500 image input is not
  supported`, and the server names the mmproj as the fix.
- **If a laptop vision model is ever wanted:** the small VLM tier — SmolVLM (~2 B), LFM2-VL, PaliGemma 2, Moondream,
  Qwen-VL small. None is measured here; the choice would be made against `00255`'s fixture set.

## 6. What the arsenal means for the architecture

Three things follow, and they are the ones `00274` has to hold:

1. **Two sizes of model, two placements.** The small ones (§2) run per page, in process, in Rust. The big ones (§1,
   §5) run per hard page, on one resident slot, queued by kind — which is the reader's own observation.
2. **The OCR leg can become a model, not a binary** (`00284`), and the modern candidates are better on scans than
   Tesseract is — measured per category, on the material we have.
3. **The figure classifier is 4 MB.** `00286`'s first step — classify what is on the page — does not need a large
   model at all, and can run on every figure in the library.

## Sources

Read on 2026-12-15: the Hugging Face cards for the models named above and the hub listings for *docling*, *upscale*
and *docling figure*. Numbers are the cards' own; the ones inside chart images are marked as unpublished. **The
sources behind a retired candidate are listed in `docs/model-history.md`.**