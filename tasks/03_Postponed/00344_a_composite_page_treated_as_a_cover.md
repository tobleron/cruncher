# A composite page treated as a cover

**Priority:** 00344
**Status:** POSTPONED
**Stage:** extract
**Created:** 2026-12-17
**Owner:** Agent

**Renumbered 2026-12-19**, from `00331`: the number was shared with
`00_Pending/00331_the_visual_sweep_records_every_defect_with_a_checkbox.md`, and the rule is that a task is cited
by filename whenever its number is shared. Every citation of the composite page is updated to `00344`; the
remaining bare `00331` citations point at the visual sweep.

## Goal

Treat a composite page — a display title over a list of entries and a background graphic, no prose — as a cover:
upscaled where the plate is actually blurry, rebuilt with a clean text layer, and kept as a page in its own right.

## Context

**Postponed by the reader's own decision, 2026-12-17:** *"I choose 1 for now, and option 2 create a postponed task
for it for later advanced processing ON TOP of what we already have."* So this is work **on top of** the round that
lands now, not a replacement for it.

**What lands now** is the page's own hierarchy: the display title becomes the page's heading and the entries become
a nested list under it, with the graphic marked as the page's ornament and not as a content picture. p8 and p323 of
the reference book are the shape — `GENERAL CONCEPTS` over `FRAME OF REFERENCE / KINEMATICS AND DYNAMICS /
DENSITY AND VOLUME / CONSERVATION LAWS`, and `LIGHT AND ELECTROMAGNETISM` over four essays, each with the same
circle ornament at the page edge. Screenshots are on the Desktop at `~/Desktop/cruncher-chunk-samples/`.

**What this task adds is the reconstruction**, and the reader named why the classification is the important part:

> *"if a vision capable model understood that this is a cover page it would lead the cruncher into re-constructing
> the page with as close to the original as possible by perfectly upscaling the cover page with clear and neat text
> layer. However the most important part of it IS to understand that this IS a cover page, because otherwise the
> chunk output will be meaningless to the reader user or to the editorial pass which knows not what this page is
> about."*

Two facts already carry the classification, and neither needs a model:

- `front_matter::kind_of` (`crates/chunk/src/front_matter.rs:193`) is positional on `page == 1` plus the page's own
  words, and on this book it returned **Cover**, **Imprint**, **Copyright**, **Table Of Contents** correctly —
  chunks `00000` through `00003`. What it does not have is the composite shape **inside the body**, which p8 and
  p323 are and neither is page 1.
- `PageText.regions` labels every page, so a composite page is derivable: a `doc_title` region, an `image` region
  and no prose. `crates/chunk/src/regions.rs` reads those labels per page and carries neither.

**The gate on the upscaling is measured and it is not generous.** `docs/model-choices.md` §4 records that upscaling
a 72 ppi scan **adds no information**, and its two real uses are giving the vision leg bigger pixels and giving the
reader something legible in the review panel. So the upscaler runs only where `Plate::blurry()`
(`crates/extract/src/engine/plates.rs:117`, `BLUR_PPI = 150.0`) says the plate is blurry, and `RealESRGAN_x2plus`
is the pick for a printed book with **no diffusion detailer** — SUPIR, SeeSR, SD-x4 invent detail, which is the
wrong property for an accuracy-first objective.

## Steps

1. Classify the composite pages from the regions, and write the count down: a `doc_title` region, an `image` region
   and no prose, over the **365** pages.
2. Route those pages to the vision leg, **cached per page** — the drift is **2.6%** of tokens between two runs on
   the same page, and the archive's rule wants an identical file to produce an identical entry.
3. Upscale only the plates `Plate::blurry()` marks, by `min(target_dpi / plate.dpi, cap)` where the cap is the
   plate's own placed width at the target ppi, `width / dpi` inches from `Plate` alone (`placed():349-352`).
4. Rebuild the page's text layer over the upscaled plate, and record the PSNR against the source so "restored" is a
   measured state and not an intention.
5. Keep the page in its own place in the sequence, so the aggregation check still reproduces the book.

## Verification

- The composite-page count over the **365** pages is measured, not assumed.
- No plate is upscaled that is not `blurry()`, and every upscaled plate's PSNR against its source is recorded.
- The aggregation check: the chunks concatenated in `map.yaml` order reproduce the book's page sequence, with the
  composite pages in place.
- `cargo test --workspace`, clippy at both roots, `crunch --verify-archive` after the chunks are carried in.

## Notes

Filed **postponed rather than taken** because the reader asked for it to sit on top of what already exists, and the
round that lands first moves `blocks_of` (`crates/chunk/src/chunk.rs:285`) — the one place the flattening happens.
Building the reconstruction before that lands would build it against a shape that is about to change.

Decision 4 of the approved plan is the standard: *"the fully restored chunks … organized in a way that when they are
aggregated we can easily transform into a perfectly restored pdf."* A reconstructed page has to aggregate the same
way a chunk does, which is why this is filed beside `00330` and not inside the image leg.
