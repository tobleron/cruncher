# The Choices, For the Reader to Make

**Written:** 2026-12-15, on the reader's request: *"for each tool category give me enough information to help me
choose. Also put in consideration accuracy and determinism."* The arsenal is `docs/model-arsenal.md`; this file is
the decision table, and every number in it is either measured here or quoted from a model card.

## 0. Two measurements taken for this file

**The vision leg is not deterministic.** Two identical calls of `qwen4-35b-a3b` on the same page image, same
prompt, same server: **1 388 characters against 1 383**, token agreement **0.974** — so about 2.6 % of the tokens
differ between two runs of the same page. (`00255`'s transcription was a third run, and it agrees with both.)

**Tesseract is.** Two runs of `tesseract 5.5.2 -l eng` over the same page are **byte-identical**.

**Re-measured on the resident model at `temperature 0.0`, 2026-12-21** (`00374`, the reader's question: *"it will
probably go if you made the temperature in the probe to 0.3 or 0"*): the same repair ask three times, and a longer
budget twice, came back **byte-identical** — `290ebb90f78ad3e1`, **1 816** characters and **545** completion tokens
on every run. So the **2.6 %** figure above is **not** evidence about temperature zero: it was taken on
`qwen4-35b-a3b`'s vision leg and its temperature is not recorded in that note.

**It is still not a reason to drop the cache.** Zero temperature removes the sampling, and not every other source of
difference — batch size, KV-cache reuse and the order of floating-point work can still move a token. The cache is
kept, and the figure that justifies it should be re-measured on the model that carries it before it is used again.

That is not a trivia point. The archive's rule is that *an identical file processed twice produces an identical
archive entry* (`AGENTS.md` → *Checksum System*), and the parity jobs compare artefacts byte for byte. A leg that
drifts 2.6 % between runs breaks both unless the answer is **cached per page** — computed once, stored, and read
from the archive thereafter. So determinism is a criterion with a cost attached: whichever generative leg is
chosen, its output is cached, and the cache is part of the entry.

## 1. The page reader — OCR, and the models that replaced it

| | **Tesseract 5.5.2** (installed) | **PaddleOCR-VL** (taken) | **PP-DocLayoutV4** (in the tree) |
|---|---|---|---|
| What it is | C++ engine, run as a subprocess | 0.9 B vision-language model | a layout detector, ONNX, 136 832 715 B |
| Licence | Apache-2.0 | Apache-2.0 | Apache-2.0 |
| Determinism | **byte-identical across runs** | generative — not | **deterministic** — a detector, not a generator |
| Accuracy, published | the reference's own figure: 30 edits against a hand transcription of a 1947 scan | **OmniDocBench v1.5 94.5 %**, Real5 **Scanning 93.43** | — |
| Accuracy, **ours** | **0.936** clean two-column page, **0.896** blurred scan, **0.848** figure page | not measured on our pages | **19 labels** measured on the reference book |
| Scripts | `eng` installed; **no `ara`** — the Arabic page returns Latin noise | 109 languages | — |
| Runtime | **2 s for 70 image-only pages** | GPU; a GGUF route exists (llama.cpp support added 2026-03-06) | **in Rust, in process, through `ort`** |
| Layout / boxes | none | yes, polygonal, under skew | **yes — regions per page, `doc_title` against `paragraph_title`** |
| Cost to add | nothing — it is installed | a download, on disk at `portable_tools/models/paddleocr-vl-1.8/` | nothing — it is in the tree |

**The choice, stated plainly.** Tesseract is **already here, deterministic, free, and fast**, and it reads a clean
page at 0.936 against a hand transcription. Its two failures are structural, not a matter of degree: it cannot read
a script with no pack installed, and it merges the three figure captions of *Sacred Geometry* into one line so a
caption stops belonging to its panel.

So: **keep Tesseract as the floor and the deterministic leg**, and add **one** modern model for the two things
Tesseract cannot do — a non-Latin page and a page of figures. Which one:

- **PaddleOCR-VL-1.5** if the priority is *reading accuracy on scans* (Scanning 93.43, the highest published, and
  the only candidate with a llama.cpp route, which is what makes it runnable beside the app's own server).
- **dots.ocr** if the priority is *layout and placement* — boxes, categories and reading order are its published
  output, on books, under MIT, and it is exactly what `00288` needs.
- **Both** is defensible if the VRAM allows two loads at different times — which is the reader's own framing.

**The reader's rule applied:** *"if tesseract is necessary and it is not python and it is more accurate than the
tools we have then we use it."* It is not Python (it is a C++ binary invoked from Rust), it is installed, and on a
clean page nothing measured here has beaten it yet. **It stays.**

## 2. The small in-process models — the ones that need no decision about VRAM

| | Size | Licence | Determinism | What it decides |
|---|---|---|---|---|
| **docling-layout-heron** | **42.9 M** (ONNX build exists) | Apache-2.0 | CNN — deterministic | Where the blocks on a page are, per page, in Rust |
| **DocumentFigureClassifier-v2.5** | **4.08 M** | Apache-2.0 | CNN — deterministic | What kind of picture is on the page — `00286`'s first step |
| **TableFormerV2** | 52.4 M | Apache-2.0 | CNN — deterministic | Table structure, per table |
| **CodeFormulaV2** | 0.3 B | Apache-2.0 | generative | Formulas as LaTeX |

These four are **per-page utilities**, not models to schedule: 42.9 M and 4.08 M are ONNX-portable and run through
`ort` in process, in Rust, on every page, with no C++ binary and no Python. They are also the deterministic half of
the pipeline — which is why `00284`'s independence goal is reachable without waiting on a vision model.

**The choice:** take **layout-heron** and **DocumentFigureClassifier-v2.5**. Both are small, both are
deterministic, both are ONNX-portable, and together they cover the two decisions the pipeline makes on every page:
where the blocks are, and what kind of picture is there. `TableFormerV2` is worth taking only if tables in the
library turn out to matter — the stress library has atlas plates, not tables.

## 3. The vision leg — already chosen, with one open question

| | **qwen4 35B A3B (rubox)** | **Gemma-4-E4B (laptop)** | A laptop VLM (unmeasured) |
|---|---|---|---|
| Vision | **yes** — `["text","image"]` | **no** — `500 image input is not supported` | depends |
| Measured on our pages | **0.979** clean, **0.894** blur, **0.975** figure page, **639** Arabic characters | — | — |
| Determinism | **0.974** run-to-run | — | — |
| Cost | 10 s a page, on another machine | free | free |

**qwen4 on rubox is the leg**, and it is the model `00255` measured. The open question is not which model but **how
the drift is handled**: cache every page's answer once (deterministic thereafter, and the archive rule holds), or
accept the 2.6 % and re-read on demand. Caching is the recommendation, because the archive's rule and the parity
jobs both want a reproducible entry.

## 4. Upscaling — and the anime question, answered

**Why "anime" appeared:** `RealESRGAN_x4plus_anime_6B` is the same architecture with **6 blocks instead of 23**, so
it is a quarter of the size and much faster; "anime" names its *training data* — line art and flat colour — not
Japanese characters. It appeared because it is the compact tier's best-known member, not because anyone expects to
read anime PDFs.

**For a printed book, the plain weights are the right ones:** `RealESRGAN_x4plus` (general) or `RealESRGAN_x2plus`
(2×, half the cost, and 2× is all a 72 ppi scan needs to reach 144). The anime variant is a reasonable pick only
for the *diagram* pages, where the content is line art — and even there the difference is aesthetic, not accuracy.

**The larger question, and it may make the upscaler unnecessary:** upscaling a 72 ppi scan **adds no information**.
Its two real uses are (a) giving the vision leg bigger pixels to read and (b) giving the reader something legible in
the review panel (`00298`). Most vision models tile and rescale internally, so (a) may be free — which is a
measurement worth taking before any upscaler is downloaded. **Recommendation: defer the upscaler, and measure
whether the vision leg reads a 72 ppi page as well as it reads a 144 dpi one.** If it does not, take
`RealESRGAN_x2plus`; if it does, take nothing.

**What not to take:** a diffusion detailer (SUPIR, SeeSR, Qwen-Image-Edit-2509-Upscale2K, SD-x4-upscaler). They
*invent* detail, and a 72 ppi scan upscaled by a diffusion model produces a prettier page that is no longer the
author's page — the wrong property for an accuracy-first objective.

## 5. The decisions, in one list

1. **Tesseract stays** — installed, deterministic, free, 0.936 on a clean page, and nothing measured here has
   beaten it on our own pages yet.
2. **One modern page reader is added**, chosen by priority: **PaddleOCR-VL-1.5** for scan accuracy, **dots.ocr** for
   layout and placement. Both need a download, and the reader's approval.
3. **Docling is deferred**, with `granite-docling-v2-500m` as the fallback if the two above turn out to need a
   heavier runtime than the app wants.
4. **Two small ONNX models are taken**: `docling-layout-heron` (42.9 M) and `DocumentFigureClassifier-v2.5`
   (4.08 M) — deterministic, in-process, in Rust, per page.
5. **qwen4 on rubox is the vision leg**, with **every page's answer cached** so the archive stays reproducible
   against the measured 2.6 % drift.
6. **The upscaler is deferred** behind a measurement: does the vision leg read a 72 ppi page as well as a 144 dpi
   one? If not, `RealESRGAN_x2plus`; if so, nothing. No diffusion detailer.
7. **"Klein 3" does not exist** on Hugging Face under that name — whichever upscaler is taken, it is one of the
   Real-ESRGAN family.

## Sources

`PaddlePaddle/PaddleOCR-VL-1.5`, `PaddlePaddle/PaddleOCR-VL`, `rednote-hilab/dots.ocr`, `deepseek-ai/DeepSeek-OCR`,
`ibm-granite/granite-docling-258M`, the hub listings for *docling*, *upscale* and *docling figure* — read
2026-12-15. The two determinism measurements and the three recall figures are this repository's own
(`00255`, and the runs behind `docs/model-choices.md` §0).