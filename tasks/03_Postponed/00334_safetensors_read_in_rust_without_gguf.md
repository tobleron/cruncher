# Safetensors read in Rust, without a GGUF conversion

**Priority:** 00334
**Status:** POSTPONED
**Stage:** model
**Created:** 2026-12-18
**Owner:** Agent

## Goal

Read the vision model's weights **in Rust, as they ship** — the safetensors file, no GGUF conversion, no Python at
run time. The reader, 2026-12-18: *"Is there a rust way to make the safetensor version work without needing to
convert to GGUF?"* — and then, on the answer: *"Take route 2 but you have to do 2 things: … add a postponed task to
migrate to rust implementation of safetensors."*

## Context

**What the reader took now is route 2** — a one-off conversion to ONNX, run by the runtime already in the tree.
That is a build step, not a permanent dependency: `ort` (ONNX Runtime) is in the workspace through `oar-ocr` and
already runs `models/inference.onnx` in process, per page, measured at **19 labels** on the reference book. So the
runtime is Rust and proven, and the only non-Rust part is the export.

**What this task is** is route 1: drop the conversion and read the file as it ships. Both routes are Rust at run
time; the difference is whether a network has to be written by hand.

**The material, measured:**

- `models/paddleocr-vl-1.8` is **1 917 255 968 bytes** of `model.safetensors`, architecture
  `PaddleOCRVLForConditionalGeneration`, `model_type: paddleocr_vl`.
- **No GGUF anywhere under `models/`.** The plan's §2 claim that PaddleOCR-VL "is the only candidate with a
  llama.cpp/GGUF route" is true of the published hub and false of what is on this disk, which is why the reader's
  question is a real one and not a redundant one.
- **The weights are not the whole model.** Two Python files ship beside them — `configuration_paddleocr_vl.py` and
  `image_processing_paddleocr_vl.py` — so the architecture is custom and the image preparation is custom too. Route
  1 has to reimplement both.
- **`ort` is in the tree only through `oar-ocr`**; it is declared in no workspace `Cargo.toml` of its own. **No
  `candle` and no `burn`** is in any workspace manifest.

**The two Rust readers, both measured on crates.io, both Hugging Face:**

| Crate | Version | Downloads | Licence |
| --- | --- | --- | --- |
| `safetensors` | **0.8.0** | **44 231 117** | Apache-2.0 |
| `candle-core` | **0.11.1** | **13 950 371** | MIT OR Apache-2.0 |

`safetensors` reads and writes the format alone; `candle-core` is the framework that would carry a network. Taking
`safetensors` without `candle` means reading tensors and feeding them to something else, which is the work route 2
already avoids — so the realistic route 1 is `candle-core`, and the port is the network, not the file format.

**The gate that route 2 has and route 1 does not.** The export needs **torch**, and `00286` recorded that the venv
has none — the same blocker that stopped the upscaler's ONNX port. **Measured 2026-12-18, and that has changed:**
the portable venv carries **torch 2.16.0** (`portable_tools/venv_data_cruncher/bin/python -c "import torch"`), at
**1.1 G** for the whole environment. So route 2's build step needs **no download at all**, and the asymmetry below is
smaller than it was written — route 2's Python is already installed and route 1's would still be none.

**Where the weights live.** The reader's standing rule: *"Any models should be under models folder in our project
directory not in other places. Anything used by our project should be included in the project folder and if they are
files like models then they are noted in .gitignore so as not to take space on github."* Both routes keep the file
under `models/` and gitignored; neither moves it.

## Steps

1. Measure what the ONNX export actually produces before writing any Rust: the exported graph's inputs, outputs and
   the image preprocessing it assumes, against `configuration_paddleocr_vl.py` and `image_processing_paddleocr_vl.py`.
2. Export the safetensors file to ONNX under `models/`, using the **torch 2.16.0** already in the portable venv —
   no download, so the reader's approval rule is not engaged. Recorded in `scripts/setup.sh`.
3. Run the exported graph through `ort` in process, on the scan pages of `00255`'s fixture set — the numbers already
   on record are **0.936** clean, **0.896** blurred, **0.848** figure page against a hand transcription, and those
   were taken with Tesseract, so this is a re-measure and not a comparison.
4. Cache the reading **per page**: the generative legs drift **2.6%** of tokens between two runs on the same page
   (`docs/model-choices.md` §0), and the archive's rule is that an identical file produces an identical entry.
5. Only then decide whether route 1 is worth it — and if it is, port the network to `candle-core`, keeping
   `safetensors` 0.8.0 as the file reader, and retire the export step.

## Verification

- The export is **reproducible**: the same safetensors file produces the same ONNX graph, and the graph's SHA-256 is
  recorded beside it, because the archive's rule is reproducibility and a generative export is not one by default.
- The scan-page scores are re-measured on this book's own pages and written down beside Tesseract's, not assumed.
- No model leaves `models/`, and the file stays gitignored.
- `cargo test --workspace`, clippy at both roots, `crunch --verify-archive` after the entry is re-carried.

## Notes

**Postponed rather than taken** because route 2 already satisfies the reader's question at run time — the weights are
read in process by Rust — and the port is a second implementation of the same network. Building it before the
export is measured would build it against a graph nobody has seen.

Filed beside `00275` (*the big page readers are accuracy candidates*), which is the task that names what the vision
leg is for, and beside `00330` (*the bullet pages are measured against yolo26*), which is the other candidate reader
on the same pages. Both are measured on the same pages before either rule is written, and this one is too.
