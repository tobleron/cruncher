# The Model Passes Are a Sequence With Evictions, Not a Fan-Out

**Priority:** 00304
**Status:** IN_PROGRESS
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Write down, **once and in one place**, the order in which the models actually run on this machine — which passes
hold no model at all, which run in process beside the resident one, and which need the endpoint's single slot and
therefore evict whatever is resident. Then drive the pipeline in that order rather than discovering it per task.

## Context

The reader, 2026-12-15:

> *"So is there any conclusions that require my decision or your are good?"*

and, on the swaps:

> *"Yes I know that this laptop cannot hold more than 1 big model at the same time and that's why I asked you to
> plan the model passes because there will need to be swaps to free memory and load another model, get it?"*

The facts this has to be built on are already measured, and they are in two places rather than one — which is why
the plan does not exist yet:

- `crates/phases` schedules **one resident model per phase** (`00274`), and `00281`'s `Floor::serving` answers
  **per leg** rather than globally. `00281` step 3 is the measurement that found nothing fits beside the resident
  model.
- `crates/phases/src/floor.rs` → `MODELS_DIRECTORY` is `portable_tools/models`, and `crunch --floor` reports the
  six directories that are there.

`_Tasks.md` → *Completing a Task* holds the one-agent rule; this file is the plan the rule is applied to, not a
second copy of it.

## The passes, as measured

`crunch --floor`, 2026-12-15: budget **6 442 450 944 bytes** (6.00 GB), resident model **6 249 794 528 bytes**
(5.82 GB), headroom **192 656 416 bytes** (0.18 GB).

`portable_tools/models`, measured 2026-12-15 — exact bytes and human-readable, with the format each is stored in,
because the format decides whether the leg can run at all:

| Pass | Model | Bytes | Human | Files | Format | On disk | Fits the 183.73 MiB headroom | Holds the endpoint slot | Evicts |
|---|---|---|---|---|---|---|---|---|---|
| 0 | none | — | — | — | — | — | — | no | — |
| 1 | `oar-ocr` (PP-OCRv6 Small + the Arabic recognizer) | 50 240 647 | **47.91 MiB** | 9 | `.onnx`, `.txt` | **yes** | **yes** | **no** — in process through `ort` | nothing |
| 2 | `document-figure-classifier-v2.5` | 16 943 338 | **16.16 MiB** | 3 | `.onnx`, `.json` | **yes** | **yes** | **no** — in process | nothing |
| 3 | `realesrgan` | 156 926 624 | **149.66 MiB** | 4 | **`.pth`** | yes | yes | **no** — in process through `ort` | nothing |
| 4 | `docling-layout-heron` | 171 662 708 | **163.71 MiB** | 3 | **`.safetensors`** | yes | yes | yes | the text model |
| 5 | `tableformer-v2` | 209 741 830 | **200.03 MiB** | 6 | `.safetensors` | yes | **no — over by 16.29 MiB** | yes | the text model |
| 6 | **vision — no model on disk** | — | — | — | — | **no** | — | yes | the text model |
| 7 | `unlimited-svg` | 3 951 236 213 | **3.68 GiB** | 3 | `.gguf` | yes | **no — over by 3.50 GiB** | yes | everything |
| 8 | the text model (`Gemma-4-E4B-Q6_K_P`) | 6 249 794 528 | **5.82 GiB** | — | `.gguf` | yes | — | yes | all |

All six together: **4.24 GiB**. The headroom: **183.73 MiB**.

**The load-bearing distinction is the third column.** Passes 1–3 are **in-process ONNX**: they hold weights, not a
server slot, so they run *while* the text model stays resident and cost nothing of the single pipe. Passes 4–8 are
**served**: one slot, one model, and every one of them displaces the text model.

So the answer to "how many swaps" is **five, not eight** — and four of those five are the same swap repeated:
out with the text model, in with the leg, back in again.

## Measured 2026-12-15 — the formats, and what is missing beside the vision model

Checking `portable_tools/` for what the passes need found **two gaps, and only one of them is a download.**

**1. The vision model is absent.** No VLM and no page-reading projector anywhere under `portable_tools/`. The only
`mmproj` is `unlimited-svg/mmproj-Unlimited-SVG-F16.gguf`, and `00281` step 3 already recorded it as *a projector for
SVG generation, not a page reader*. Pass 6 is a download.

**2. Three of the six models are not in a format `ort` can load.** The venv (`portable_tools/venv_data_cruncher`,
317 MB) carries **`onnxruntime` 1.31.1** and **nothing else** — no `torch`, no `transformers`, no `optimum`:

- `realesrgan` holds four **`.pth`** files (`RealESRGAN_x4plus.pth`, `x2plus`, `x4plus_anime_6B`,
  `realesr-general-x4v3`). PyTorch weights. `docs/model-arsenal.md`'s recommendation is *"the compact tier, ported to
  ONNX and run through `ort`"*, and the port needs torch, which is not installed.
- `docling-layout-heron` and `tableformer-v2` hold **`.safetensors`** — the Hugging Face format, which reaches the
  endpoint's server rather than `ort`, and needs `transformers` to load in process.
- `oar-ocr` (9 files) and `document-figure-classifier-v2.5` are **`.onnx`** and are ready as they stand.

So passes 1 and 2 run today; pass 3 needs a conversion or a torch install; passes 4 and 5 need a serving route
rather than a conversion. **None of those three is a download** — they are build steps, and the reader's approval
rule does not bind them.

A related absence, recorded rather than chased: the Hugging Face cache holds
`models--ibm-granite--granite-docling-v2-2b` at **977 MB**, which is a *different* docling model from the
`docling-layout-heron` on disk (163.71 MiB). `docs/model-arsenal.md` §6 names `granite-docling-v2-500m` as the
fallback if the newer candidates fail, so the two are not substitutes and the cache copy is not the on-disk one.

## Steps

1. **Name the download, with its size and its licence**, and get the reader's yes before fetching it. The one that
   is missing is pass 6. `docs/model-arsenal.md` §5 names the small-VLM tier — SmolVLM (~2 B), LFM2-VL, PaliGemma 2,
   Moondream, Qwen-VL small — and records that **none is measured here**. The candidate this file recommends is
   **`PaddlePaddle/PaddleOCR-VL-1.5`** (0.9 B, Apache-2.0), because it is the only candidate that serves **two**
   passes at once — leg D's reading and `00290`'s verification — and the only one with a published scan score above
   90 (Scanning **93.43** on Real5-OmniDocBench), which is the stress library's whole case. A GGUF route was added
   2026-03-06, so it can run in the same server the app already talks to.
2. **Record the order in `crates/phases`**, so the schedule carries the eviction rather than the operator
   remembering it: a phase whose `Shape` is served names what it displaces, and `Plan::describe` prints it.
3. **Collapse the repeated swap.** Passes 4–8 each cost a load and a reload. Group them so the text model is
   reloaded **once** at the end, not once per leg — which is what `00274`'s phase list already implies and nothing
   states.
4. **Measure one full sequence end to end** on a single book: pass 0 → 1 → 2 → 3 → 4 → 6 → 8, with the wall-clock
   cost of every eviction written down. `00274`'s step 5 is the precedent — it measured one book end to end and
   priced the rest.
5. **Say what the plan does not carry**, in the same register `crunch --floor` uses: `tableformer-v2` over by
   17 085 414 bytes, `unlimited-svg` over by 3 758 579 797, and the vision leg absent until step 1 lands.

## Verification

- A table in this file — pass, model, bytes, on disk, holds the slot, evicts — matching `crunch --floor` exactly.
- `crates/phases` prints the eviction beside the phase that causes it, and a test holds that.
- One book measured through the whole sequence, with the cost of each eviction named.

## Notes

- **Nothing is downloaded without the reader's approval** (`00279` is the standing case), and the absence of one
  does not block the passes that need no file. Passes 0–3 and 7 need none.
- **One model at a time** is the rule; this file is the order it is applied in, and `00008` re-checks it.
- Pass 7 (`unlimited-svg`, 3.7 GB) is on disk and is **leg E**, which `00289` builds — so it is not a download
  question, it is a *fitting* question, and it does not fit beside anything.

## Progress tracking — parallel lane, 2026-12-17 (OpenCode session, worktree `../Cruncher-00304`)

Status stays **IN_PROGRESS**: steps 2 and 5 are implemented and tested; steps 1, 3 and 4 remain, each for a named
reason below. This file is the durable record the Claude session in the main tree reads at landing — it is not
notified directly (separate session, shared repo only; see the handoff section in
`00299_the_math_renderer_in_the_ui.md` for the landing mechanics this lane follows).

**Git state.** Branch `task/00304-model-pass-evictions` in worktree `../Cruncher-00304`, cut from the main
tree's HEAD `4a1b36a5f` (the same base as the `00299` branch, so the two merge independently in any order).
Files changed: `crates/phases/src/phase.rs`, `plan.rs`, `floor.rs`, and this task file. Nothing in the main tree
was touched; at last check it still showed only the `00326` router work (5 paths under `crates/chunk`/`crates/cli`
on `feature/ui-chrome-and-figures`), disjoint from `crates/phases`.

**Step 2 — done.** `Shape::served()` names the endpoint passes (Structure/Vision/Text; passes 4–8 of the table
above) and `Shape::displaces()` names what they evict (`Some(Text)` for Structure and Vision, per the table's
*Evicts* column). `Plan::evictions()` lists the eviction per phase in run order, and `Plan::describe()` prints
it beside the load list ("vision evicts the text model"). Tests hold both: the shape table in `phase.rs`, and a
scan-book test in `plan.rs` asserting ReadBack **and** Verify each evict — the repeated swap made visible,
where `load_order()` still names Vision once.

**Step 5 — done, and measured again.** `crunch --floor` re-run read-only on 2026-12-17 (main tree's release
binary, models under `portable_tools/models`): the table above is byte-identical to today — 6 models,
headroom 192 656 416 B, `tableformer-v2` over by **17 085 414** B, `unlimited-svg` over by **3 758 579 797** B,
vision no model on disk. `Floor::report()` now also prints the vision line itself ("Vision has no model on
disk — the leg is a download and not a directory"), retiring when `Floor::serving` learns a vision model.

**Step 1 — not done, blocked on the reader.** Naming the download is written above (PaddleOCR-VL, ~0.9 B,
Apache-2.0); fetching needs the reader's yes, and `00326`'s 2026-12-17 decision is measure-first, nothing
fetched. No download attempted.

**Step 3 — done (second commit on this branch).** `Summarise` is declared after `Verify`/`Repair`, so the
served phases run consecutively and the text model loads **once, at the end**. Artefact dependencies allow
it (`Verify` reads `VISION_OUT` + confidence; `Summarise` reads chunks + classified; neither reads the
other); persisted job state serializes `Kind` by name, so the reorder breaks no stored state, and the CLI
dispatches phases by name. `Plan::evictions()` now counts actual slot switches away from the resident:
a scan book went from **two** evictions (ReadBack, then Verify after Summarise's load) to **one**
(ReadBack; Verify shares the load, Text loads last) — held by test. Trade-off recorded: summaries now
finish after verification, so `summary.json` lands later in a resumed job than before; that is the swap
step 3 asked to collapse. Step 1 (reader's yes to fetch) and step 4 (full-sequence measurement on the
endpoint slot) remain open as above.

**Step 4 — not measured.** One full sequence end to end needs the endpoint slot and a whole-book run; the
Claude session was mid-run on `00326`'s route measurement in the neighbouring tree, so running it in parallel
would contend for exactly the single slot this task is about. Recorded, not faked.

**Verification, measured 2026-12-17 in the worktree:** `cargo test -p phases` — **41 passed, 0 failed**
(includes the three new/updated tests); `cargo clippy --locked -p phases --all-targets -- -D warnings` — clean.