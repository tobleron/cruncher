# The Model History — What Was Weighed and Not Taken

**Written:** 2026-12-17, on the reader's instruction: *"The models that we decided are not needed anymore remove
them from all documentation and tasks and put them only as historical reference in one document under docs where
appropriate so as not to confuse the context window again."*

**This is the only document that names a retired candidate.** Every other file names a model the pipeline can reach
today, and points here for the ones it cannot. The reason is the context window: a retired name read in a task file
is a name an agent re-derives, and the same nine candidates were re-derived three times across 2026-12-15 to
2026-12-17 before this file existed.

**The criterion** is `docs/Objectives.md` — *absolute polished final restored PDF quality* — which makes five properties
decide a model, in this order: **reproducibility** (an identical file processed twice gives an identical entry; the
generative legs drift **2.6 %** of tokens between two runs on the same page), **boxes, categories and reading
order**, **the scanned-page score**, **fitting beside the app on 16 GB with one model resident at a time**, and
**licence**.

## The twelve that were weighed, and the verdict on each

| # | Model | Size | Licence | Verdict, and the measurement behind it |
|---|---|---|---|---|
| 1 | `ibm-granite/granite-docling-258M` | 0.3 B | Apache-2.0 | **Not the restorer.** Table TEDS 0.97, and its own card says *"not intended for general image understanding"* — a statement about its scope, and the hard pages are not documents only. **A precision point that cost a session:** `crates/llm/src/lib.rs:55` defaults `DATA_CRUNCHER_LLM_MODEL` to the string `"granite"`, and `crates/summarize/src/polished.rs:420` fingerprints on it — so the editorial pass reports `granite` because that is the *name the endpoint is called by*, not because this model is resident. The two are unrelated. |
| 2 | `PaddlePaddle/PaddleOCR-VL` | 0.9 B | Apache-2.0 | **Taken — the scan leg.** OmniDocBench v1.5 **94.5 %**, Real5 **Scanning 93.43**, the highest published scan score, and the only candidate with a llama.cpp/GGUF route, so it runs in the server the app already talks to. **1.6 replaced 1.5** (892.4 + 840.9 MB, 96.33 %). |
| 3 | `deepseek-ai/DeepSeek-OCR` | 3 B MoE (~570 M active) | MIT | **Not taken.** Real5 **Scanning 86.17**, **Warping 67.2** — beaten on the one score that matters, and weak on warped pages, which is the library's shape. `00275`, postponed. |
| 4 | `docling-project/docling-models`, `SmolDocling-256M-preview` | 0.25 B | Apache-2.0 | **Deferred, then retired.** The older generation; its own card says the model *"complements Docling rather than replacing it"*. |
| 5 | `juliozhao/DocLayout-YOLO` | — | — | **Not taken; the category is already taken.** The tree runs **PP-DocLayoutV4** through `ort` — `portable_tools/models/inference.onnx`, **136 832 715 bytes**, in Rust, in process, per page, **19 labels** on the reference book. Whether DocLayout-YOLO beats it is a measurement, not a decision. |
| 6 | `Armaggheddon/yolo26-document-layout` | nano/small/medium | — | **Taken as the candidate to measure against PP-DocLayoutV4.** YOLOv26 on DocLayNet v1.2, **11 classes** carrying **Caption** and **Section-header** as first-class — the two labels this book's defects are made of (`00330`, on the **34** pages carrying a `•`). `portable_tools/models/yolo26-doc-layout/`, `yolo26s_doc_layout.pt`, **20 481 925 B**. |
| 7 | `ByteDance/Dolphin` | ~0.4 B | — | **Not taken.** No published per-category scan score; overlaps PaddleOCR-VL at half the size without the number. |
| 8 | `nanonets/Nanonets-OCR2-3B` (and `-1.5B-exp`) | 3 B / 1.5 B | — | **Not taken.** No published scan score; overlaps both picks. |
| 9 | `dots-studio/dots.ocr` | 1.7 B core (3 B on the hub) | MIT | **Postponed — `03_Postponed/00275`.** OmniDocBench **0.125 EN** and **Book 0.031**, the published number is on *books*, and its output is exactly what `00288` needs: `[x1,y1,x2,y2]` boxes, categories, reading order, grounding OCR by bbox. **6.09 GB** in safetensors, **3 088.6 MiB** at GGUF Q8_0, and **no ONNX port** (0 hits). The reader, 2026-12-15: *"Tier 4 file sizes are overkill for now, so put them as postponed accuracy increasing candidates task, to evaluate when we finish the main work."* |
| 10 | `tencent/HunyuanOCR` | 1 B | — | **Not taken.** No published per-category number; overlaps. |
| 11 | `lightonai/LightOnOCR-1B-1025` | 1 B | — | **Not taken.** Image-to-text, efficiency-focused, not measured here; overlaps. |
| 12 | `HURIDOCS/pdf-document-layout-analysis` | — | — | **Not a model.** A repository for identifying physical page elements — the same job PP-DocLayoutV4 already does. |

## The page readers, which are a separate question

| Model | Size | Standing |
|---|---|---|
| `rednote-hilab/dots.ocr` | **6.09 GB** | `00275`, postponed. See #9 above. |
| `deepseek-ai/DeepSeek-OCR` | **6.68 GB** | `00275`, postponed. Real5 Scanning 86.17, Warping 67.2. |
| `ibm-granite/granite-docling-v2-2b` | **5.38 GB** (977 MB in the HF cache) | `03_Postponed/00279`. The reader's own task, and `docs/model-arsenal.md` §3's finding is that Docling is **not required**. |
| `ibm-granite/granite-docling-v2-500m` | **727 MB** GGUF / **678 MB** ONNX int8 / 1 099.8 MB safetensors | **Never downloaded, and not a requirement.** Kept as *"the fallback if the newer candidates fail"* (`docs/model-arsenal.md` §6). DocLang carries `x0 y0 x1 y1` on every element and a `<detailed>` description of each picture; 94.0 pooled over ten benchmarks at **18.5 pages/s**. |
| `gguf-org/granite-docling-v2-2b-f8_e4m3.gguf` | 2.02 GB | **Skipped** — the 2 B is the alternative to the 500 M (95.8 against 94.0), not a second copy. |
| `docling-project/CodeFormulaV2` | 640 MB | **Skipped** unless the library carries mathematics; PaddleOCR-VL already has `Formula Recognition:`. |

**Why the placement leg needs none of them today.** `00326`'s page router reads `PageText.regions`, which the
running layout model already labels per page — `doc_title` against `paragraph_title`, `header`, `footer`, `image`,
`figure_title`, `table` — and `page.columns` says whether the page is divided. `crates/chunk/src/regions.rs` filters
per page and `crates/cli/src/commands/route.rs` routes on those facts. The router was measured over the reference
book's **365** pages: `caption` **162**, `prose` **150**, `list` **36**, `composite` **9**, `front` **8**, with
**207** taking the vision leg. The placement job is therefore read off a model already in the tree, and the two
large candidates are a comparison and not a precondition.

## What is in the tree and stays

- **PP-DocLayoutV4** through `ort` — `portable_tools/models/inference.onnx`, **136 832 715 bytes**, Rust, in process, per page.
- **`oar-ocr` 0.11** — PP-OCRv6 Small for a Latin page and the registered Arabic recognizer for a right-to-left one,
  **41.93 MiB** of weights against the **180 MB** `00281` measured free beside the resident model. Tesseract is
  reached only by `DATA_CRUNCHER_OCR_ENGINE=tesseract`, because `00255`'s figures were taken with it.
- **Real-ESRGAN** — `portable_tools/models/realesrgan/`, four `.pth`, **156 926 624 B = 149.7 MiB**. `RealESRGAN_x2plus`
  is the pick for a printed book (`docs/model-choices.md` §4): 2× is all a 72 ppi scan needs to reach 144, and **no
  diffusion detailer** — SUPIR, SeeSR, SD-x4 — *invents* detail, which is the wrong property for an accuracy-first
  objective.
- **`docling-layout-heron`** (163.7 MB), **`TableFormerV2`** (200.0 MB), **`DocumentFigureClassifier-v2.5`** (16.2 MB)
  — the per-page utilities `00284`'s independence goal rests on.
- **`baidu/Unlimited-SVG`** — the redraw leg, `00289`, **3.7 GB** quantised.
- **`qwen4-35b-a3b-gsq-rco-uncensored`** — vision-capable, 262 144 context, measured **0.979** clean, **0.894**
  blur, **0.975** figure page, **639** Arabic characters (`00255`).

## One caveat kept as a gate, not a veto

`docs/model-choices.md` §4 records that upscaling a 72 ppi scan **adds no information**, and its two real uses are
giving the vision leg bigger pixels and giving the reader something legible in the review panel. The reader has
decided to port the upscaler, so the measurement stays as the gate on **how much** to upscale: the degree is
computed deterministically from how blurred the plate is.

## Sources

Read on 2026-12-15: `PaddlePaddle/PaddleOCR-VL-1.5`, `PaddlePaddle/PaddleOCR-VL`, `rednote-hilab/dots.ocr`,
`deepseek-ai/DeepSeek-OCR`, `ibm-granite/granite-docling-258M`, and the hub listings for *docling*, *upscale* and
*page reader*. The twelve-way verdict is `03_Postponed/00275`, `01_In_Progress/00326` and the plan of
2026-12-17, §2.