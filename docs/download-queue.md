# What to Download, and How Much of It

**Measured 2026-12-15** off the Hugging Face API (`?blobs=true`, summed over the repository's files) and the
Real-ESRGAN GitHub releases, and re-read off the disk on **2026-12-17**. Every figure below is a measured byte count,
not an estimate.

The reader's framing: *"calculate all the tools that we need so that you can generate resumable aria2 downloads in
a queue one after the other. But first I need to know how much download size is needed … if the size is manageable
we can download all and test the best ones, but if it's big then we have to depend on the more reputable ones."*

**Retired candidates are not listed here.** `docs/model-history.md` is the only document that names a model the
pipeline does not reach, so this file is the queue and nothing else.

## Tier 1 — the small ones. Take all of them: **530 MB, downloaded 2026-12-15**

| # | Name | Size on disk | Source | What it is for |
|---|---|---|---|---|
| 1 | `docling-project/DocumentFigureClassifier-v2.5` | **16.2 MB** (`model.onnx`) | HF | What kind of picture is on the page — `00286`'s first step, per figure |
| 2 | `RealESRGAN_x4plus.pth` | **63.9 MB** | GitHub, Real-ESRGAN v0.1.0 | Upscaling a blurred photograph, 4× |
| 3 | `RealESRGAN_x2plus.pth` | **64.0 MB** | GitHub, v0.2.1 | The same at 2× — all a 72 ppi scan needs to reach 144 |
| 4 | `RealESRGAN_x4plus_anime_6B.pth` | **17.1 MB** | GitHub, v0.2.2.4 | The 6-block variant; the line-art case, a quarter of the size |
| 5 | `realesr-general-x4v3.pth` | **4.7 MB** | GitHub, v0.2.5.0 | The compact general model, for a low-VRAM machine |
| 6 | `docling-project/docling-layout-heron` | **163.7 MB** (`model.safetensors`) | HF (an ONNX build exists) | Where the blocks on a page are — per page, in Rust, `00284` |
| 7 | `docling-project/TableFormerV2` | **200.0 MB** (`model.safetensors`) | HF | Table structure, if the library's tables turn out to matter |

**Tier 1 total: 530 MB across all seven.** The four Real-ESRGAN `.pth` are **156 926 624 B = 149.7 MiB** on disk
(`portable_tools/models/realesrgan/`), measured 2026-12-17; an earlier line of this file attributed the whole **530 MB**
to them, which conflated the four with the tier. The API figures above the table are the repository's own byte counts,
which differ by a few MB from what landed — the sizes on disk are the ones that matter now.

## Tier 2 — the reading leg. **1.8 GB, on disk as safetensors**

| # | Name | Size | Source | What it is for |
|---|---|---|---|---|
| 8 | `PaddlePaddle/PaddleOCR-VL` | **1.8 GB** on disk (`portable_tools/models/paddleocr-vl-1.8/`) | HF, Apache-2.0 | **The reading leg.** OmniDocBench v1.5 **94.5 %**, Real5 **Scanning 93.43** — the highest published scan score — and irregular-shape localisation under skew. The 1.6 GGUF pair (**892.4 + 840.9 MB**, 96.33 %) is the quantised route and runs in the server the app already talks to; what landed is the transformers directory |
| 9 | `Armaggheddon/yolo26-document-layout` | **20 MB** (`portable_tools/models/yolo26-doc-layout/`, `yolo26s_doc_layout.pt`) | HF | **The list measurement**, `00330` — **11 classes** carrying **List-item**, **Caption** and **Section-header**, which the running model's **19** labels do not. Measured on the **34** pages carrying a `•` before any list rule is written |

**Tier 2 total: 1.82 GB**, on disk and measured 2026-12-17.

## Tier 3 — the vector redraw. **3.68 GiB, on disk**

| # | Name | Size | Source | What it is for |
|---|---|---|---|---|
| 10 | `markldn/Unlimited-SVG-Q8_0.gguf` + `mmproj-Unlimited-SVG-F16.gguf` | **3.68 GiB** (2 981.2 + 787.0 MB) | HF | **The redraw leg** (`00289`) — image → SVG, MIT, released 2026-12-01, 41 802 downloads, and its own guidance puts "CAD, diagrams, charts" at temperature 0–0.3. On disk at `portable_tools/models/unlimited-svg/` |

**Measure the free leg first.** `qwen4` on rubox is already loaded and vision-capable, so asking it for SVG costs
nothing to try; the download is the fallback, not the first move.

## Tier 4 — the big ones. **None taken**

The three candidates this tier carried are **`docs/model-history.md`**: `dots.ocr` (**6.09 GB**, postponed as
`03_Postponed/00275`), `DeepSeek-OCR` (**6.68 GB**, postponed with it) and `granite-docling-v2-2b` (**5.38 GB**,
postponed as `03_Postponed/00279`). Together **12.8 GB** for models that beat nothing measured on our own pages yet.

**The placement leg needs none of them.** `00326`'s page router reads `PageText.regions`, which the running layout
model already labels per page, and `page.columns`. Measured over the reference book's **365** pages: `caption` **162**,
`prose` **150**, `list` **36**, `composite` **9**, `front` **8**, with **207** taking the vision leg. So the placement
job is read off a model already in the tree, and the large candidates are a comparison and not a precondition.

## The queue, in the order the reader asked for

**Resumable, one after the other, `aria2c -c`** — the order is by what the measurements point at, cheapest first so
a half-finished queue still holds the useful part:

```
aria2c -c -x 4 -s 4 -d portable_tools/models -i docs/download-list.txt
```

1. `DocumentFigureClassifier-v2.5` — 34 MB — **downloaded, 2026-12-15**
2. `RealESRGAN_x2plus.pth` — 67 MB — **downloaded**
3. `docling-layout-heron` — 172 MB — **downloaded**
4. `RealESRGAN_x4plus.pth`, `_anime_6B`, `realesr-general-x4v3` — 157 MB — **downloaded**
5. `TableFormerV2` — 210 MB — **downloaded**
6. `PaddleOCR-VL` — 1.8 GB — **downloaded**, as the transformers directory under `portable_tools/models/`
7. `Unlimited-SVG-Q8_0.gguf` + `mmproj` — 3.68 GiB — **downloaded**
8. `yolo26-document-layout` — 20 MB — **downloaded**
9. `PaddleOCR-VL-1.6-GGUF` + `-mmproj` — 1.69 GiB — **not taken**; the quantised route, if the server route is wanted

**Nothing is outstanding.** The queue's remaining item is a second *form* of a model already on disk, and the
retired candidates are in `docs/model-history.md`.

**Subtotals:** items 1–5 **530 MB**; through 8 **5.7 GiB** on disk.

## One caveat the sizes do not show

Every generative model is **cached per page** or the archive's "identical file → identical entry" rule breaks: the
vision leg was measured to drift **2.6 % between two identical runs** (`docs/model-choices.md` §0) while Tesseract is
byte-identical. The download size is therefore not the whole cost of taking one — it arrives with a cache and a
determinism policy behind it.

## The placement rule, satisfied 2026-12-21 — one folder

The reader's rule is *"Any models should be under `models/` folder in our project directory not in other places"*, and
the disk did not follow it: a root **`models/`** held three (`inference.onnx` **130M**, `paddleocr-vl-1.8` **1.8G**,
`yolo26-doc-layout` **20M**) and **`portable_tools/models/`** held seven. The reader, 2026-12-21: *"Should we not
unify those into only under portable tools models folder?"* — **yes**, and it is a **move, not a download**: **13 GB**
on one volume, so a rename rather than a copy, and no file changes.

`portable_tools/models/` is the one folder now, and `--floor` already scans it (`crates/phases/src/floor.rs`,
`MODELS_DIRECTORY`), so the layout weights join the inventory it reports. The two paths this file named are resolved
against it: `crates/ocr::layout::weights()` defaults `DATA_CRUNCHER_LAYOUT_MODEL` to
`portable_tools/portable_tools/models/inference.onnx`, and both crates' tests assert the folder rather than the file so a second
path cannot come back unnoticed. `portable_tools/` is untracked, so a fresh clone carries neither — which is the
state `00282`'s discipline already describes: the run is **told** which variable would have prevented it.