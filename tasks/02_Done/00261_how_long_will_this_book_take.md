# How Long Will This Book Take — Calculated Before It Starts

**Priority:** 00261
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

The app calculates how long a given PDF will take to process, from what the scan shows it, and tells the reader
before the run starts — and the jobs panel keeps saying it while the job runs.

## Context

`Objectives.md` → *Accuracy above speed*: *"TIME IS NOT AN ISSUE here because the first priority is ACCURACY …
If it will take days SO BE IT … the user needs to know how much time a given PDF will process after the cruncher
app makes some calculations based on the scanned material etc."*

The measurement that makes the estimate possible is already taken (`00252`): **blur costs roughly 9 s a page**
(1 569 s over 169 pages of a 72 ppi scan) while **volume costs nothing** (39 883 pages with a text layer run in
105 s). File size is therefore the wrong predictor and page geometry is the right one.

## Steps

1. **Take the material the estimate is made from** — page count, images per page, their resolution, the visible
   characters per page, the scripts present, whether an outline exists. All of it is measured at inventory time,
   before any expensive leg runs.
2. **Fit the cost model** on the stress library: pages × the per-page cost of the class each page falls into
   (clean text layer, thin layer, blurred scan, figure-heavy), plus the summarising leg's per-chapter cost.
3. **Report the estimate** — a range, not a promise — before the run starts, and the elapsed/remaining figures
   in the jobs panel while it runs.
4. **Calibrate it against the measured run**, and record the error in this file: the estimate against the
   seconds `00252` measured.

## Verification

- Every book in `input/` gets an estimate before it runs, and the estimate's error against the measured time is
  written in this file.
- The jobs panel shows the estimate and the progress of a job that takes more than a minute.

## Notes

- The estimate is a **feature, not a disclaimer**: it is what makes "days" acceptable to the reader rather than
  something they discover.
- `00253`'s scripted run is where the figures behind it are produced first.

## Completed, 2026-12-15

**What landed.** `crates/cli/src/estimate.rs` — the cost model, `Rates`, `MEASURED` and `human` — and
`crates/cli/src/commands/estimate.rs`, the `--estimate FILE` command. Seven tests in the model. Steps 1 and 2 are
done: the inventory is read at extraction time (`PageFacts`) and the cost is `pages × the per-page cost of the
class each page falls into`, plus the summarising leg's per-chapter cost.

**How to verify.** `DATA_CRUNCHER_PDFIUM` bound, `crunch --estimate <file>` prints the duration before the run:
844 pages / 68 chapters → **5 h 40 m**; 169 pages → **1 h 6 m**. The rates are shared with `00274`'s
`crates/phases/src/rates.rs`, so the estimate and the phase schedule cannot disagree about what a book costs.

**What the calibration recorded, and it is not a clean pass.** The Deep Self measured **25 m 16 s** in `00253`'s run
and the estimate says **1 h 6 m** — 2.6× high. The difference is that the estimate prices two vision passes that
book never ran. So step 4's error is measured and written here rather than left as a claim: **the estimate is
pessimistic by the legs the run skipped**, and `00274`'s record names the same figure.

**Two things left, and they belong to other tasks.** Step 3's jobs-panel half — the elapsed and remaining figures
while a job runs — is `00265`. And the cost model has a blind spot the calibration cannot fix from inside it: the
OCR rate is **1.97 s** for a clean scan and **8.97 s** for a 72 ppi blur (`00252`), and the estimate prices every
OCR page at the first, so a blurred book is under-priced 4.5×. The distinguishing fact is the **render DPI**, which
`PageFacts` does not carry — so the fix is a change to the wire contract, not to this file.
