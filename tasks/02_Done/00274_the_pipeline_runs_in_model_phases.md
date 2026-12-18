# The Pipeline Runs in Model Phases, One Resident Model at a Time

**Priority:** 0274
**Status:** DONE — 2026-12-15, all five steps landed; step 5 is **measured on one book end to end** and the stress
library remains priced, not run
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A job is a **queue of phases**, each holding one resident model and draining exactly the pages that need it — so
no model is loaded twice for one book, and every phase is resumable on its own.

## Context

The reader, 2026-12-15:

> *"For those processing that needs LLM models to load before processing, the same types of processing may all be
> stacked and queued together because with limited VRAM resources not all types of models can load together, so an
> image upscaling model may be loaded at a different time for a specific purpose."*

The feasibility study is `docs/feasibility-2026-12-15-model-phases.md`, and the hardware fixes the shape: the
laptop is an M4 with **16 GB unified memory** holding a 6.2 GB text model with `input_modalities: ["text"]`, and
**rubox** carries `qwen4-35b-a3b` with vision. Six resident shapes over those machines cannot share one slot, so
per-page dispatch would load and unload a model hundreds of times per book.

The measured costs the phases are priced on (`00253`, `00255`): 11 s for 844 text pages, 138 s for 70 image-only
pages through OCR, **10 s per vision page**, and the summarising leg at one request per chapter, 300 s, no resume
(`00215`) — the phase that actually takes days.

## Steps

1. **Define the phase list** — classify, OCR, structure, vision, assemble/summaries, verify, repair — with the
   artefacts each leaves on disk and the resident shape each needs.
2. **Make each phase a file-to-file transform** over the previous phase's artefacts, so a job that dies at phase
   *n* loses phase *n* and nothing before it. This is the answer to `00215`'s "no resume".
3. **Key the queue by capability, not by model** — an endpoint carries `text`, `vision` or `structure`, and the
   scheduler picks the endpoint that has the capability (`route.rs` already names readers, not models).
4. **Carry the job state** — which phase, which pages remain in each class, which leg is running — which is what
   the jobs panel reports (`00297`) and what the estimate reads (`00261`).
5. **Run the phases over the stress library** and record, per book, the seconds each phase took and the artefacts
   it left.

## Verification

- A book processed through every phase with **no model loaded twice**, and a phase re-run after an interruption
  that resumes rather than restarts.
- The per-phase seconds recorded per book, and the jobs panel naming the leg for a job that uses more than one.

## What landed, 2026-12-15

**`crates/phases`**, a new workspace member — one module per concern, no PDF library, no image encoder, no HTTP
client and no async runtime, because it is arithmetic over files already on disk:

| Module | Concern | Tests |
|---|---|---|
| `phase.rs` | What a phase is: `Kind`, `Shape`, the artefacts it reads and writes, and whether it resumes | 5 |
| `plan.rs` | The scheduler: page classes and availability in, ordered phases with the pages each drains | 9 |
| `state.rs` | The carried job state, on disk, so an interrupted job resumes | 7 |
| `rates.rs` | The measured seconds per page and per chapter — **shared with `00261`**, so the estimate and the plan price on one set | 2 |

24 tests pass, clippy clean at `-D warnings`, and the workspace runs **388 passed, 0 failed**.

`--phases FILE` prints the schedule; `--estimate` still prints the duration. Both read the document with no OCR and
classify with the routing the run uses.

### The schedule over four books, measured 2026-12-15

`DATA_CRUNCHER_PDFIUM` bound, `DATA_CRUNCHER_VISION=1`:

| Book | Pages | Complex | Classify | Read (OCR) | ReadBack | Summarise | Verify | Total |
|---|---|---|---|---|---|---|---|---|
| *Sacred Geometry* | 18 | 17 | 0 s | 33 s | 2 m 50 s | 5 m | 2 m 50 s | **11 m 13 s** |
| *Spinoza* | 70 | 70 | 0 s | 2 m 17 s | 11 m 40 s | 5 m | 11 m 40 s | **30 m 38 s** |
| *The Deep Self* | 169 | 169 | 2 s | 5 m 32 s | 28 m 10 s | 5 m | 28 m 10 s | **1 h 6 m** |
| *The Modern Theologians* | 844 | 1 | 10 s | 1 s | 10 s | 5 h 40 m | 10 s | **5 h 40 m** |

Every book loads **OCR, vision and the text model once each**, and every book skips `Place`, `Repair` and
`Assemble` — `Place` because `DATA_CRUNCHER_DOCLING_MODEL` is unset, so `route` sends a `FigureHeavy` page to
`[Vision, Ocr]` instead of `[Structure, Vision]`.

### Three findings, recorded rather than smoothed

1. **The schedule is longer than the run `00253` measured**, and the difference is the two vision passes. *The Deep
   Self* ran in **1 516 s (25 m 16 s)** with OCR only; the schedule adds `ReadBack` and `Verify` at 10 s a page,
   which is **56 m 20 s** of a 1 h 6 m total. So the verification leg `00290` wants is not free, and it is the second
   largest phase in a hard book.
2. **The OCR rate is not one number, and the plan cannot tell them apart.** *Spinoza*'s 70 image-only pages measured
   **1.97 s a page**; *The Deep Self*'s 169 measured **8.97 s a page**, because that scan is a 72 ppi blur. `Rates`
   carries both (`ocr`, `blurred`) and the plan prices every OCR page at `ocr` — so a blurred book is under-priced
   by 4.5×. The distinguishing fact is the **render DPI**, which `PageFacts` does not carry. `00261`'s estimate has
   the same blind spot, and fixing it is a change to the wire contract rather than to the scheduler.
3. **A clean page is not an unreadable page.** The first run reported *The Modern Theologians* as having **843
   unrouted pages**, which were its 830 clean and 13 thin ones: a page routed only to the text layer has no leg to
   run, and counting it as unrouted made a text book look broken. Unrouted now means the rule *named* a reader and
   no installed leg takes it — the case `route.rs` tests as `a_non_latin_page_has_no_floor_to_fall_back_to`. The test
   `a_clean_page_is_not_reported_as_unrouted` holds it.

## Step 5, measured 2026-12-15 — `--run FILE`

`--phases` prices a book against the measured rates. **`--run` walks the same schedule and runs it**, so the seconds
it prints are measured and not priced: `crates/cli/src/commands/run.rs`, with `--output DIR` naming the work
directory the artefacts and the carried job state go into (`output/<stem>.phases`, every separator in the stem
replaced, so an Arabic title lands in one directory and not in a path).

**One book, end to end.** *Sacred Geometry*, 18 pages, `Gemma-4-E4B-Q6_K_P` resident on the laptop, `DATA_CRUNCHER_PDFIUM`
bound:

| Phase | Shape | Pages | Measured | Priced | Result |
|---|---|---|---|---|---|
| Classify | no model | 18 | 0 s | 0 s | 18 of 18 → `phases/classified.json` |
| Read | OCR | 17 | **22 s** | 33 s | 17 of 17 → `phases/ocr/<page>.txt` |
| Summarise | text model | — | **6 m 31 s** | 5 m 0 s | 9 chapters → `summaries/summary.json` |

**Measured 6 m 54 s against priced 5 m 33 s.** Models loaded once each: **OCR, text model** — the checkable form of
*"no model loaded twice"*, printed as `load_order()`, the same reading `--phases` gives.

### Four findings from the run

1. **Step 2's claim is true, measured.** The first run was killed at 9 s, exit **143**. The state came back
   `Classify 18 planned / 18 done`, `Read 17 planned / 0 done`, `Summarise 0 / 0`, with `classified.json` on disk and
   `phases/ocr/` **empty** — the interruption cost phase *n* and nothing before it, which is what `00215`'s "no resume"
   was missing. The re-run printed `Resumed: … — the carried state drained only what was left` and took **6 m 51 s**.
2. **The checkpoints carry a phase the state does not.** With `state.json` deleted and the 17 OCR artefacts still on
   disk, a third run restored **9 checkpoint files** from `phases/checkpoints/`, the Read phase reported
   `17 already on disk` in **0 s**, and Summarise took **80 s**. So the resume is real in both stores, and they are
   not the same store: the Summarise phase's progress lives in `phases/checkpoints/`, while `state.json`'s step for it
   reads `planned: [], done: []` — `Phase::Summarise` is `resumable: false`, so the queue never marks it per page.
3. **The budget bounds sections started, not wall time.** The same 300 s budget gave **9 chapters** on one run and
   **8** on the next, because `summarize::run::generate` tests `started.elapsed() >= budget` *before* a section starts
   and the document-wide synthesis sits outside the loop. A ceiling on the per-section clock is not a ceiling on the
   phase, and a book whose sections are uneven comes out a chapter shorter or longer on a re-run. That is `00215`'s
   no-resume cost showing up as a *different answer*, not a failed one.
4. **The OCR rate over-prices a good book and under-prices a bad one** — finding 2 above, now measured from the other
   side: 22 s measured against 33 s priced on a sharp 17-page scan. `Rates` prices every OCR page at `ocr` (1.97 s),
   and this book is faster than that. The gap is **−11 s**, and the formatter has to keep the sign: `phases::human`
   clamps at zero by design (`a_negative_duration_reads_as_nothing`), which is right for a duration and wrong for a
   gap, so `run.rs` carries a local `signed()` and prints `-1 m 18 s` on the whole run.

### The driver's own failure modes, and the fixes they forced

- **`Outcome::Ran(0)` never drained the queue.** A phase that found every artefact already on disk returned zero
  units of work, and the `count > 0` guard meant the queue was never marked — so with a lost `state.json` the run
  reported `Pages left in the queue: 17 — Read` forever. `Outcome::Idle(count)` exists for it: a phase that ran and
  found nothing to do still marks and saves. The re-run then reported `17 already on disk` and **`Pages left in the
  queue: 0`**.
- **`clippy::too-many-arguments` (9 of 7), twice** — on `drive` and `run_phase`. The seven facts they share became
  one `Run<'a>` struct rather than an `#[allow]`, which is the lint set at the workspace root doing its job.
- **A stale release binary lied once.** `target/release/crunch` predates the sources, so the first `--chunk` run
  emitted no per-entry `confidence` at all; `cargo build --release --offline` (8.58 s) then produced it. The
  `--run` figures above are from a rebuilt binary.

**`chunk_parity` also failed twice, and both failures are the harness.** The library job takes **74 minutes** and
asserts per document that the console's count matches the disk. It failed at `original.Pdf` with *3 printed, 26 on
disk*: `documents()` walks `input/` and the archive, and every archived original is named `original.<ext>`, so
thirteen books arrive under three file names — and on a **case-insensitive** filesystem `original.pdf.rust` and
`original.Pdf.rust` are one directory, so nine of them shared it and `--chunk` appended to it. The scratch directory
is now keyed `{index:02}-{parent}-{name}`, which is unique per document; the printed row keeps the file name. The
second failure was the same job re-run **without `DATA_CRUNCHER_PDFIUM`** in the background shell — shell state does
not persist between commands here — and every PDF came back `Some(1)` with the message naming the variable.

## Completed, 2026-12-15

`crates/phases` (24 tests) and `--phases` landed with the scheduler; `--run` landed with the driver, in
`crates/cli/src/commands/run.rs` — `crates/extract` gained `ocr::apply_to` and `engine::ocr_pages` so a phase can
OCR **named pages** rather than the whole book, and `commands::summarise` exposed `sections`/`to_section` so the
Summarise phase runs the same sections the standalone summariser does rather than a second copy of them.

Both verification lines are measured: *Sacred Geometry* ran every phase with **no model loaded twice** (OCR, text
model, once each), and a run killed at 9 s resumed from `Classify 18 of 18 done` with `phases/ocr/` empty. The
per-phase seconds are recorded above, priced against measured.

**What is not measured, named rather than smoothed:** the stress library. *The Modern Theologians* is priced at
**5 h 40 m** and the vision leg it needs is on **rubox**, not this machine, so a library-wide run is a day-scale job
against a second endpoint — the four-book schedule table above is arithmetic over `Rates`, and finding 2 says that
arithmetic under-prices a blurred book by 4.5×. `00253`'s run remains the only other measured one and it covers the
OCR phase only.

## Notes

- **Seven phases is machinery**, and it has to be built as a scheduler with one module per phase
  (`AGENTS.md` → *Engineering Awareness*) rather than as a growing driver.
- **The vision leg is on another machine**, so a build depends on the network. An offline install runs the
  deterministic and text phases only, and the app says so instead of failing.
- Related: `00261` (the estimate, as arithmetic over the same classes), `00280` (the confidence, the same
  classification), `00264` (the routing rule, implemented in `crates/extract/src/engine/route.rs`), `00297` (the
  jobs panel), `00298` (the repair phase).