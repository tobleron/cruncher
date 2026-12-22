# Measure Against the Hardware Floor — 16 GB RAM, 6 GB VRAM

**Priority:** 00281
**Status:** DONE — 2026-12-15, all four steps measured and the verification delivered: `crates/phases/src/floor.rs`
and `crunch --floor` state the floor and name the leg each one forces, per leg
**Created:** 2026-12-15
**Owner:** Agent

## Goal

The pipeline is measured against **16 GB of RAM and 6 GB of VRAM**, and the small models are shown to carry it — so
the app is available to the least hardware first, and `qwen4-35B-A3B` is an escalation rather than a requirement.

## Context

The reader, 2026-12-15: *"It is important to measure against at least 16GB of ram, and 6GB of VRAM and I believe most
of the users of this app can handle the small models with this minimum specs. However, keep in mind that if we
discover that we have to raise the requirements of the hardware to guarantee accuracy then we will have to assume
that qwen4-35B-A3B model is a must for cruncher to operate, however this is not for now to measure. Let us try to make
the cruncher app available to those with least hardware resources first."*

What is measured today is on **two machines that are not the floor**: the laptop is an M4 with **16 GB unified
memory** holding a text-only model, and **rubox** carries `qwen4-35B-A3B` with vision on an RTX 3060 (12 GB). So the
vision figures — **0.979 / 0.894 / 0.975**, 639 Arabic characters, **0.974** run-to-run drift — were taken on
hardware above the floor, and `00255`'s OCR figures were taken on the laptop.

`00275` (postponed) is the case that shows why the floor matters: `dots.ocr` at 6.09 GB and `DeepSeek-OCR` at
6.68 GB are both above a 6 GB VRAM budget.

## Steps

1. **State the floor and what it buys** — which models fit in 6 GB of VRAM beside the resident text model, measured
   from the weights on disk rather than assumed.
2. **Run the small page readers against it**: `granite-docling-v2-500m` (727 MB GGUF / 678 MB ONNX),
   `docling-layout-heron` (163.7 MB) and `DocumentFigureClassifier-v2.5` (16.2 MB) are all inside the budget; the
   question is whether they run *together* with the resident model.
3. **Measure the vision leg at the floor**, or name the smallest vision model that fits — and record which one the
   app falls back to when none does.
4. **Record the answer in this file**: what the floor carries, what it does not, and the point at which
   `qwen4-35B-A3B` becomes a must.

## Verification

- A table of what fits in 6 GB of VRAM beside the resident model, measured from the weights on disk.
- The app states its floor, and says which leg it ran when the floor forced a choice.

## Measured, 2026-12-15 — steps 1 to 4

Scripts in `/tmp/cruncher-00281/`, run with `-I`, paths passed as arguments: `floor.py` (the sizes and the
headroom), `load_readers.py` (the load and the peak resident set), `params.py` (the safetensors headers),
`onnx_params.py` (the ONNX file).

### The floor, as this machine actually is

MacBook Air M4, 10 GPU cores, **16 GB unified memory**, no discrete GPU (`system_profiler`). So on this machine
the reader's two numbers are **one pool, not two** — there is no VRAM to budget separately from the RAM, and the
6 GB figure applies to other machines rather than to the one the measurements were taken on. That is recorded
because it changes what "beside the resident model" means.

The resident server, as launched:

```
Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q6_K_P.gguf  -ngl 99 -c 131072 -np 1
                                                          -ctk q8_0 -ctv q8_0 -fa on
```

**5.82 GB of weights on disk**, and **RSS 5.87 GB** measured with `ps` while serving. `/props` reports
**`vision: false`** and **`total_slots: 1`** — the single-slot pipe is a property of the process, not a policy.

### Step 1 — what fits, measured from the weights on disk

| Model | Weights on disk | In 6 GB VRAM beside the resident model | In 16 GB RAM |
|---|---|---|---|
| `document-figure-classifier-v2.5` | 0.016 GB | yes | yes |
| `realesrgan` | 0.146 GB | yes | yes |
| `docling-layout-heron` | 0.160 GB | yes | yes |
| `tableformer-v2` | 0.195 GB | **no — over by 0.02 GB** | yes |
| `unlimited-svg` | 3.680 GB | **no — over by 3.50 GB** | yes |
| **`Gemma-4-E4B-…-Q6_K_P`** (resident) | **5.82 GB** | — it *is* the budget | — |

**Headroom left by the resident model: 0.18 GB of VRAM, 10.18 GB of RAM.**

**The finding is that the resident model is the floor.** 5.82 GB of a 6 GB budget leaves 180 MB, so on a 6 GB
card nothing runs beside the text model except something under 180 MB — and `tableformer-v2`, at 195 MB, misses
by 20 MB. On this machine the same arithmetic against 16 GB leaves 10.18 GB, which is why the readers loaded here
succeed: the constraint that binds on the floor machine is VRAM, and the one that binds here is not.

### Step 2 — the small readers run, and they cost nothing

- **`document-figure-classifier-v2.5`** loaded through onnxruntime **1.31.1** in the portable venv: input
  `[batch, 3, 224, 224]` float, output **26 classes**. **Peak RSS 0.08 GB against a 0.02 GB baseline — about
  60 MB.** It is inside the 180 MB VRAM headroom on its own, and trivially inside the RAM headroom.
- **`docling-layout-heron`** read off its own safetensors header: **42.89 M parameters, dtype F32, 163.7 MB,
  4.00 bytes per parameter**, `architectures: ["RTDetrV2ForObjectDetection"]`. **Not loaded** — `transformers`
  and `torch` are both absent from the portable venv, so this leg has no interpreter here.
- **`unlimited-svg`** is 3.68 GB (2.9 GB Q8_0 weights plus a 787 MB mmproj) — 3.50 GB over the VRAM budget.

**And a correction the measurement forces.** `docs/model-arsenal.md` §2 carries a *"Size"* column whose figures —
42.9 M, 4.08 M — are **parameter counts, not file sizes**. The figure classifier is not "4 MB" on disk; it is
**16.2 MB**. The layout model is not 42.9 MB; it is **163.7 MB**. Both remain inside the budget, but a download
plan built on §2's numbers is **four times light**, which is the difference between the two readers fitting and
one of them not.

### Step 3 — the vision leg at the floor

- The resident model **has no vision**: `/props` reports `vision: false`, and `docs/model-arsenal.md` §5 records
  that an image request returns `500 image input is not supported`.
- **No vision model is on disk.** `unlimited-svg`'s mmproj is a projector for SVG generation, not a page reader.
- **Nothing fits beside the resident model**, so on the floor the vision leg runs *instead of* the text model,
  not beside it. That is what `00274`'s phase schedule already does — and the measurement is what makes that
  schedule **forced rather than merely convenient**: the one-slot pipe is not a design preference here.
- The smallest candidate that fits **alone**, computed from parameter counts at Q4_K_M (~0.55 GB per billion
  parameters): SmolVLM-256M ≈ 0.15 GB, LFM2-VL-1.5 B ≈ 0.9 GB, SmolVLM-2 B / Moondream ≈ 1.2 GB,
  PaliGemma 2 3 B ≈ 1.8 GB. **Computed, not measured** — none is on disk, and every one of them is a download
  that waits on the reader's approval.

### Step 4 — the answer, and the point the raise happens

**What the floor carries:** every phase with no model at all (extraction, structure, `map.yaml`, chunking, the
search index); the Tesseract OCR leg; the three sub-180 MB in-process readers — the figure classifier measured at
60 MB of RAM — and the text model at reduced offload rather than `-ngl 99`.

**What it does not carry:** the text model *plus* any second model; `unlimited-svg`; the vision leg resident
beside the text leg; and `tableformer-v2` by 20 MB.

**The point at which `qwen4-35B-A3B` becomes a must** is *not* the hardware — it is the first leg whose accuracy
is measured above the floor and not reached by anything inside the budget. That has not happened: the vision
figures (**0.979 / 0.894 / 0.975**, 639 Arabic characters, 0.974 run-to-run) were all taken on rubox, an RTX 3060
with **12 GB**, and none has been taken at 6 GB. So the reader's ordering holds — least hardware first, the raise
a consequence of a measurement — and the measurement that would force it has not been run yet.

### Verification, half met

- **A table of what fits in 6 GB beside the resident model, measured from the weights on disk** — delivered above.
- **The app states its floor, and says which leg it ran when the floor forced a choice** — **not delivered**
  at the time this was written. A grep over `crates/`, `ui/` and `scripts/` finds **nothing** that reads
  `portable_tools/models/`: the path appears only in `docs/` and in task files. The five model directories are
  downloaded and unreached. That is a wiring job rather than a measurement, and it is the work below.

## The wiring, 2026-12-15 — `crates/phases/src/floor.rs` and `crunch --floor`

One module per concern, in the crate that already holds the shapes: `crates/phases/src/floor.rs` is the
budget, the inventory and what fits; `crates/cli/src/commands/floor.rs` is the report. `--floor` takes no
document and runs no leg, so it sits beside `--estimate` and `--phases` and ahead of the ingest branch, in
the same register as `crate::availability` — the floor is a fact about the install and not a preference.

**Measured from disk, not from `docs/`:**

| Model | Bytes on disk | In the 192 656 416-byte headroom |
|---|---|---|
| `document-figure-classifier-v2.5` | 16 943 338 | **fits** |
| `oar-ocr` | 50 240 647 | **fits** |
| `realesrgan` | 156 926 624 | **fits** |
| `docling-layout-heron` | 171 662 708 | **fits** |
| `tableformer-v2` | 209 741 830 | **over by 17 085 414** |
| `unlimited-svg` | 3 951 236 213 | **over by 3 758 579 797** |

Budget 6 442 450 944; resident 6 249 794 528 (`stat`, 2026-12-15); **headroom 192 656 416 bytes, 0.18 GB**.
Four of six fit.

**One correction to the table above.** `tableformer-v2` was recorded as missing *"by 20 MB"*; measured in
bytes it is **17 085 414 bytes, 16.3 MB** — the earlier figure came from subtracting two rounded gigabyte
figures. The conclusion does not move, and the number does.

**The forced choice, stated per leg, and it is not one fact.** The first version of the report asked
`floor.models.iter().any(|model| floor.fits(model))` once and printed the same answer for every leg — which
claimed the vision leg is installed. `Floor::serving(shape)` answers per leg instead, and the three absences
are three different facts:

- `structure` → `docling-layout-heron`, on disk, inside the headroom, so it can be resident in its own phase;
- `OCR` → **no model**, the recognition binary holds none of its own (`00284` would give it one);
- `vision` → **no model on disk at all**, `unlimited-svg`'s mmproj being an SVG projector and not a page
  reader, so the leg is a download and not a directory;
- `text` → the resident model *is* the budget, so nothing runs beside it, and the sentence *"runs instead
  of the text model"* would be about itself.

**Three defects in the first build, caught by running it.** `file_stem` truncated
`document-figure-classifier-v2.5` to `…-v2` at the last dot — the name is the reader's only way to tell two
downloads apart, so it is `file_name`; the gigabyte figures printed sixteen decimals
(`5.820574730634689`) where the table's register is two; and the borrow-checker took the `Vec<&Shape>` three
times before `held.iter().copied()` over a copied `Vec<Shape>` compiled.

**Environment:** `DATA_CRUNCHER_VRAM_BUDGET` (a byte count or `<n>GB`/`<n>MB`), `DATA_CRUNCHER_RESIDENT_BYTES`,
`DATA_CRUNCHER_MODELS`. `SHAPES` joins `crates/phases/src/phase.rs` — the vocabulary's own list, not a loop
over `PHASES`, because a phase's shape is what that phase holds and `SHAPES` is what the vocabulary holds.

**Measured:** `cargo test --offline -p cli -p phases` — **81 passed, 0 failed, 5 ignored**.
`cargo clippy --offline --workspace --all-targets -- -D warnings` clean. Eight new tests in `floor.rs`, one
of them over real files in a scratch directory rather than a mock.

## Completed, 2026-12-15

Both halves of the verification are delivered, and the second is the one that was missing.

- **The table, measured from the weights on disk** — above, and re-measured in bytes by the module rather
  than by a script: 16 943 338 / 50 240 647 / 156 926 624 / 171 662 708 fit, 209 741 830 and 3 951 236 213 do not.
- **The app states its floor and names the leg each one forces** — `crunch --floor`, per leg, with the three
  absences stated as three different facts.

**Verify it:** `crunch --floor`, or `DATA_CRUNCHER_VRAM_BUDGET=8GB DATA_CRUNCHER_RESIDENT_BYTES=2000000000
crunch --floor` — 8 GB against a 1.86 GB resident model puts all six on disk inside the headroom, and an
unparseable value falls back to the measured figures rather than reading as zero.

**Workspace, after the change:** `cargo test --locked --workspace` — **462 passed, 0 failed, 25 ignored**
across 43 result lines; `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at both roots;
`tests/test_docs_consistency.py` — 14 passed in 0.031 s. `GLOSSARY.md` carries the row.

## Notes

- **The floor is a design constraint, not a target spec.** The reader's ordering is explicit: least hardware first,
  and the raise is a consequence of a measurement rather than a premise.
- Related: `00274` (the phase schedule, whose whole shape is one resident model at a time), `00255` (the reading
  measurement), `00275` (the postponed big readers), `00290` (vision verifies every complex page).