# The Page Readers and the Redraw Leg — the Tier 2 and Tier 3 Decisions

**Written:** 2026-12-15, on the reader's two asks: *"For the tier 2 help me decide by offering me scientific
information of the differences"* and *"Tier 3 you said we will need unlimited SVG, you need to justify that."*

Every byte count below was measured off the Hugging Face API (`?blobs=true`) on 2026-12-15; every score is quoted
from the model card that publishes it, with its benchmark named. Where two numbers are **not** comparable, that is
said.

## 1. One change the measurement forced: take PaddleOCR-VL-**1.6**, not 1.5

The queue was written against 1.5. **1.6 exists** — released 2026-05-28, technical report 2026-06-03 — and it beats
1.5 on 1.5's own benchmark while being *smaller*:

| | `PaddleOCR-VL-1.5` | `PaddleOCR-VL-1.6` |
|---|---|---|
| Released | earlier | **2026-05-28** |
| OmniDocBench v1.5 | 94.5 % | **a new record** (the card's own wording) |
| OmniDocBench v1.6 | — | **96.33 %**, "a new state-of-the-art score" |
| Real5-OmniDocBench | Scanning 93.43, Warping 91.25, Overall 92.05 | **new records** |
| MDPBench | 78.3 | — (not re-quoted) |
| Weights | `model.safetensors` 1 917 255 968 B = 1.79 GiB | `model.safetensors` 1 917 255 968 B = 1.79 GiB |
| Official GGUF | `PaddleOCR-VL-1.5-GGUF` 0.94 + 0.88 GB | **`PaddleOCR-VL-1.6-GGUF` 892.4 MB + 840.9 MB mmproj = 1.69 GiB** |
| Licence | Apache-2.0 | Apache-2.0 |
| Hub activity | 25 571 downloads/month, 640 likes | **102 078 downloads, 595 likes**; the GGUF repo alone has **87 844** |
| Architecture | — | **"fully compatible with PaddleOCR-VL-1.5, enabling zero-cost plug-and-play migration"** |

1.6 is what the reader's own hint points at — *"Prefer modern models that claim to be better from the more popular
models"* — and here the modern one is better **and** cheaper to carry. The 1.6 GGUF is tagged `endpoints_compatible`,
which is llama.cpp's own marker for the OpenAI-compatible routes, so it runs in the server the app already talks to.

**What 1.6 adds over 1.5, in the card's words:** "a region-aware data optimization framework that identifies weak
regions from the previous model, applies targeted enhancement to those regions", then "a progressive post-training
recipe based on curated data selection and reinforcement learning". The gains it names are "table, Chinese ancient
document, and Chinese rare character recognition, along with notable enhancements in seal/stamp recognition, text
spotting, chart recognition".

## 2. The Tier 2 candidates, measured side by side

| | **PaddleOCR-VL-1.6** | **granite-docling-v2-500m** | **granite-docling-v2-2b** | **granite-docling-258M** |
|---|---|---|---|---|
| Parameters | 0.9–1.0 B (ERNIE-4.5 line) | **0.54 B** — vision encoder 157 M, language decoder 387 M, density router 0.1 M; +33 M MTP heads | 2.2 B | 0.26 B |
| Licence | Apache-2.0 | Apache-2.0 | Apache-2.0 | Apache-2.0 |
| Output | Markdown / JSON; element types `ocr`, `table`, `chart`, `formula`, `spotting`, `seal` | **DocLang** — an XML vocabulary with **location tokens `x0 y0 x1 y1` on a 512 × 512 grid**; lossless to `DoclingDocument` → Markdown / HTML / JSON | same | DocTags (the format DocLang replaced) |
| Task prompts | `OCR:`, `Table Recognition:`, `Formula Recognition:`, `Chart Recognition:`, `Spotting:`, `Seal Recognition:` | `<ocr>`, `<table>`, `<formula>`, `<picture>`, `<code>`, `<layout>`, **`<detailed>`** ("a generated description of each picture") | — | — |
| Structure it carries | polygonal detection under skew; "automatic cross-page table merging"; "cross-page paragraph heading recognition" | boxes on a 512² grid for **every** element, plus OTSL cell tokens for merged and header cells | same | layout only |
| Free-form reading | no — element recognition | **no**: "it does not follow free-form instructions or answer questions" | no | no |
| Runtimes | vLLM, PaddleOCR, **official GGUF** (llama.cpp), transformers ≥5, ONNX (community) | transformers ≥5.23, vLLM, SGLang, **GGUF** (community: `granite-docling-v2-500m-llama.cpp`), **ONNX int8** | vLLM | transformers |
| **Measured sizes** | 1.79 GiB safetensors; **1.69 GiB** official GGUF | 1 099.8 MB safetensors; **727 MB** GGUF (text-Q8_0 396.0 + mmproj-f16 331.0), **584 MB** at Q4_K_M; **678 MB** ONNX int8 (vision 149.3 + embed 131.2 + decoder 397.5) | 5.38 GB | 530 MB |
| Determinism | generative | **greedy by recipe** — `do_sample=False`, `max_new_tokens=16384` | greedy | greedy |

**The size figure that matters most here:** the 500M has an **ONNX int8 build in three separate graphs** —
`vision.onnx` + `embed.onnx` + `decoder.onnx`, 678 MB. That is the same shape as `docling-layout-heron` and
`DocumentFigureClassifier-v2.5`, which `00284` already plans to run **in process through `ort`, in Rust**. So a
structure model can be taken without a Python runtime and without a second server, which is the project's
standing goal ("the app is python-free, and independent", `docs/Objectives.md`).

## 3. The numbers, and the one place they can be compared

**Head to head on the same benchmark name.** OmniDocBench **1.6**, both cards:

| Model | Parameters | OmniDocBench 1.6 |
|---|---|---|
| **PaddleOCR-VL-1.6** | 0.9 B | **96.33 %** |
| granite-docling-v2-2b | 2.2 B | 95.6 |
| **granite-docling-v2-500m** | 0.54 B | 93.6 |

Caveat, stated by IBM itself: its scores come from "IBM's own DocLang conversion of ground truth, so leaderboards
differ", and it warns the numbers are "not comparable with scores published on the original benchmarks". So 96.33 and
93.6 are the same benchmark run two ways — a ranking, not a difference in points.

**The Docling family measured the same way.** Content `1 − NED` (%), greedy, `<doclang>`, **pooled over ten
benchmarks and 20 502 pages** (`docs/model-arsenal.md` carries the same table):

| Model | Parameters | Pooled, ten benchmarks |
|---|---|---|
| granite-docling-v2-2b | 2.2 B | **95.8** |
| **granite-docling-v2-500m** | 0.54 B | **94.0** |
| dots.mocr | 3 B | 93.5 |
| MinerU 2.5 Pro | 1.2 B | 93.0 |
| Nemotron 3.5 Parse | 0.6 B | 91.6 |
| Chandra | 5.3 B | 88.4 |
| Unlimited-OCR 2 | 3.3 B | 88.2 |
| LightOnOCR 3 | 4 B | 86.3 |
| **granite-docling-258M** | 0.26 B | **76.7** |

**Two things fall out of that table, and both are decisions:**

1. **The 258M is a generation behind** — 76.7 against the 500M's 94.0, and IBM's own sentence is "the edit distance
   falls from **23.3 %** with Granite-Docling 258M to **6.0 %**". It was item 11 in the queue, bought as "the
   reference the newer ones are compared against". **Skip it.** The reader's hint applies twice over: the modern one
   is better, and the older one is not a useful baseline.
2. **The 500M beats models two to ten times its size** — 3 B `dots.mocr`, 5.3 B `Chandra`, 3.3 B `Unlimited-OCR 2` —
   at 0.54 B. A parameter count is not a quality measure, and this is the case that shows it.

**Speed, measured on the same hardware** (one H100 80 GB, 32 CPU cores, `vllm serve --api-server-count 8`, 2 078
ParseBench pages, no caching, best of 8/64/256 in flight), pages per second:

| Model | pages/s |
|---|---|
| **granite-docling-v2-500m + MTP** | **18.5** |
| granite-docling-v2-500m | 14.2 |
| Nemotron 3.5 Parse + DFlash2 | 20.4 |
| granite-docling-258M | 12.9 |
| granite-docling-v2-2b | 10.1 |
| Unlimited-OCR 2 | 6.1 |
| dots.mocr | 3.2 |
| MinerU 2.5 Pro | 3.1 |
| Chandra | 1.8 |

The 500M is the **fastest of the whole set bar Nemotron**, and its multi-token-prediction heads are what buys the
18.5 — they ship in the checkpoint and serve "only for speculative decoding". That matters for `00274`, the phase
scheduler: a leg that runs 18.5 pages a second is a phase, not a job.

**A density router is a second architectural difference worth naming.** The 500M "reads 64 tokens per tile on
ordinary pages" and re-encodes dense pages at 256; on the 1 649-page OmniDocBench set the router sent **428 pages
(26 %)** to the fine route. So the model spends its own compute adaptively, per page — which is the same idea
`00264`'s routing rule applies in the pipeline, one level down.

## 4. What each one does that the other cannot

They are not two versions of the same thing.

- **PaddleOCR-VL-1.6 is the reading leg.** Text, formulas, tables, charts, seals and text *spotting* — a page read
  into Markdown, which is the artefact `crates/chunk` writes. It is the highest number on the one benchmark we can
  compare on, and the only candidate with an **official** GGUF that runs beside the app's own server.
- **The placement leg was written against `granite-docling-v2-500m`, and is now read off a model already in the
  tree.** Its output carries **coordinates for every element** on a 512² grid, plus merged and header cells, and its
  `<detailed>` task "adds a generated description of each picture" — which is what `00288` needs. **The measurement
  stands and the decision moved:** `00326`'s page router reads `PageText.regions`, which **PP-DocLayoutV4** already
  labels per page (`doc_title` against `paragraph_title`, `header`, `footer`, `image`, `figure_title`, `table`) and
  `page.columns`, so the placement job needs no second model. Measured over the reference book's **365** pages:
  `caption` **162**, `prose` **150**, `list` **36**, `composite` **9**, `front` **8**, **207** taking the vision leg.
  The 500 M is **`docs/model-history.md`** and was never downloaded.

Tesseract is neither. It reads clean Latin text at 0.936 against a hand transcription, is byte-identical across runs,
and has no boxes, no non-Latin pack installed, and merges the three captions of *Sacred Geometry* into one line.

## 5. The Tier 2 decision, as it stands on 2026-12-17

**Take one:**

1. **`PaddlePaddle/PaddleOCR-VL` — the reading leg.** On disk at `portable_tools/models/paddleocr-vl-1.8/`, **1.8 GB**, and the
   quantised GGUF pair (**892.4 MB + 840.9 MB = 1.69 GiB**, 96.33 %) is the route that runs beside the app's own
   server. Not 1.5 (§1).

**The placement leg took no download**, because `00326`'s router reads the layout model already in the tree (§4).
**The rest of the tier is `docs/model-history.md`** — `granite-docling-v2-500m` (727 MB, never downloaded),
`granite-docling-258M` (76.7 against 94.0, a generation behind), `granite-docling-v2-2b` (the 2 B alternative to the
500 M, 95.8 against 94.0, `03_Postponed/00279`) and `CodeFormulaV2` (640 MB, which PaddleOCR-VL already covers with
`Formula Recognition:`). Their measured figures stay in this file's §2–§4 as the record; the decisions are there.

**What is still unmeasured, and is the real risk:** neither has been run on *our* pages. Tesseract's 0.936 / 0.896 /
0.848 are against hand transcriptions of this library's own books; both candidates are quoted from published
benchmarks run by their own authors on their own ground truth. `00255` is the measurement that closes the gap, and it
is cheap — four pages, one afternoon.

## 6. The Tier 3 justification: why `baidu/Unlimited-SVG`

The reader asked for the justification, so here it is in four parts, each from the card.

**Released 2026-12-01** — two weeks old, which is why it read as new. MIT, `baidu/Unlimited-SVG`, 41 802 downloads,
3 300 likes, a GitHub repository and a blog.

**(a) The reason it exists is the reason we would want it.** The card: *"Generating a complete SVG for a complex
image often exceeds **10 000 tokens** — a long-context regime where large models quickly become slow and
prohibitive. Built on DeepSeek-OCR, Unlimited SVG breaks this bottleneck from both ends."* A chat model asked to
redraw a diagram truncates; a figure in a book needs a thousand paths. This is the only model in the survey whose
**output is SVG**, and it is the only one built to produce one at that length.

**(b) The input encoder preserves exactly what a book diagram needs.** *"DeepEncoder compresses an entire 2048 × 2048
image into just **1024 vision tokens** while preserving fine details such as **small text, thin strokes, and exact
spatial coordinates**."* A graph in an old ebook is thin strokes, small axis labels and a position relative to the
paragraph beside it — three of the four things the encoder is stated to keep.

**(c) It is cheap per token.** *"its mixture-of-experts (MoE) architecture activates only ~0.5B parameters per
token"*, which is what makes "real-time generation well past 10 000 tokens … practical on a compact, locally
deployable model rather than relying on heavy frontier APIs". For a 12 GB card that is the difference between a leg
and a research project.

**(d) Its own guidance puts our case in the accurate mode.** *"CAD, diagrams, charts, and other images that need
exact detail consistency: keep the temperature low (e.g. **0–0.3**) to preserve precise geometry and text"*, against
0.5–0.8 for photos — and both reference scripts run **greedy** (`do_sample=False`, `temperature=0`) by default, which
is the deterministic setting the archive's rule wants.

**Measured size:** `baidu/Unlimited-SVG` 6 363.4 MB = 6.21 GiB safetensors; `markldn/Unlimited-SVG-GGUF` **2 981.2 MB
Q8_0 + 787.0 MB mmproj-F16 = 3.68 GiB**. The queue carried 3.96 GB; the corrected figure is 3.68 GiB.

**Four honest costs, none of them fatal:**

1. **No benchmark is published.** The card contains inference scripts and a temperature guide, and no score. So this
   is a capability bet, not a measured one — unlike Tier 2, where the numbers exist.
2. **The output is not guaranteed valid.** Their own script does `re.search(r"<svg\b.*?</svg>")` and then
   `raise RuntimeError("Incomplete SVG. See output.txt.")`, followed by `ElementTree.fromstring(svg)`. The guard is
   in the reference code, which is the best available statement of the risk: the leg must validate what it gets.
3. **The reference runtime is CUDA-only.** "Run from the repository root on x86-64 Linux with `uv`, a compatible
   NVIDIA driver, and a free BF16-capable GPU." On this machine the **GGUF build is the only local route**, and the
   vLLM route needs a patch to `vllm/transformers_utils/processors/deepseek_ocr.py` to force `BASE_SIZE`/`IMAGE_SIZE`
   to 2048 and `CROP_MODE` off — a fork of the processor, not a flag.
4. **One 2048 × 2048 frame, no tiling.** Both scripts pad the long edge to 2048, centre on a grey canvas and set
   `crop_mode=False`, so a large plate is downscaled before it is traced. Their own client uses `max_tokens=30000` and
   `timeout=6000` — a hundred minutes — which is the shape of one figure's cost.

**The zero-download alternative, and it should be measured first.** `qwen4` on rubox is already loaded, already
vision-capable, and is the model `00255` measured. Asking it to emit SVG costs nothing to try, and the comparison is
the same four pages `00255` uses. **Recommendation: measure the free leg first, download if it fails.** The card
itself frames the choice as "practical … rather than relying on heavy frontier APIs", which is an argument about
cost, not about accuracy — and our objective is accuracy, with time free.

## 7. What would change either answer

- **A page where PaddleOCR-VL-1.6 reads worse than Tesseract** — the four-page fixture set is the test, and if it
  loses, Tesseract stays the floor and the download is wasted.
- **A figure whose SVG the free leg already produces validly** — then Tier 3 is 3.68 GiB for nothing.
- **An `Unlimited-OCR 2` route to SVG.** `baidu/Unlimited-OCR-2` (454 819 downloads, 746 likes) is the same
  lineage a generation on, and it scores 88.2 in the pooled table. It is not stated to emit SVG; if it does, it
  supersedes Unlimited-SVG for the redraw leg.

## Sources

Measured 2026-12-15 off `https://huggingface.co/api/models/<repo>?blobs=true`: `PaddlePaddle/PaddleOCR-VL-1.6`,
`PaddlePaddle/PaddleOCR-VL-1.6-GGUF`, `PaddlePaddle/PaddleOCR-VL-1.5-GGUF`, `ibm-granite/granite-docling-v2-500m`,
`MohammadAminDHM/granite-docling-v2-500m-llama.cpp`, `shhossain/granite-docling-v2-500m-onnx-int8`,
`baidu/Unlimited-SVG`, `markldn/Unlimited-SVG-GGUF`. Quoted cards: `PaddlePaddle/PaddleOCR-VL-1.5`,
`PaddlePaddle/PaddleOCR-VL-1.6`, `PaddlePaddle/PaddleOCR-VL-1.6-GGUF`, `ibm-granite/granite-docling-v2-500m`,
`baidu/Unlimited-SVG`. This repository's own: `00255` (the four pages and the hand transcriptions),
`00264` (the routing rule), `00284` (the OCR leg in Rust), `00286` (the figure legs), `00288` (figure placement),
`00274` (the phase scheduler).