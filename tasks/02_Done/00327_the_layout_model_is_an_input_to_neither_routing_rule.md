# The Layout Model Is An Input To Neither Routing Rule

**Priority:** 00327 (lower = more urgent)
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`.
**Stage:** extract
**Created:** 2026-12-17
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

Feed the layout model's own output — the quadrilaterals and the reading order — into the two routing rules,
so the pipeline routes on what the page's structure says and not only on what its text and images count.

## Context

The reader, 2026-12-17: *"the entire pipeline should work universally better on every kind of PDF document…
cruncher app needs to have a workflow internally for every scenario, does it have this intelligent routing
now or not yet?"* It does, in two places, and both are wired:

- **Per page, which reader** — `crates/extract/src/engine/route.rs`. `PageClass` carries six classes
  (`CleanText`, `ThinText`, `ImageOnly`, `FigureHeavy`, `NonLatin`, `Garbled`); `classify()` is arithmetic
  over the page's own facts (`LOW_TEXT_CHARS = 20`, `FIGURE_MIN = 2`, `GARBLED_MIN = 3` over a `0.01` rate,
  `SCRIPT_MIN = 2`); `route(class, available)` returns `TextLayer`, `Ocr`, `Vision`, `Structure` in escalation
  order, each dropped when `Availability` says the machine cannot run it. **Wired** at
  `crates/phases/src/walk.rs:76,81`, with the probe at `crates/cli/src/availability.rs:38`.
- **Per book, where the sections come from** — `crates/chunk/src/route.rs`. `Route::of(outline, marked)` and
  `names_every_paragraph()`, **wired** at `crates/cli/src/topics.rs:106,108`. On this book — **0** outline
  entries, **0** typography candidates, **1 368** run-in titles — it takes `Titles`.
- **Which pages a figure leg is sent to** — `crates/extract/src/engine/figures.rs`, a *selection* and not a
  classification: three unioned signals, the cover unconditional.

**The gap, and it is the one the question is about.** Neither rule reads the layout model:

- `crates/chunk/src/route.rs` counts **run-in titles** — the book's typography.
- `crates/extract/src/engine/route.rs` counts **text and images** — the page's characters.
- **`PP-DocLayoutV4` is on disk and returns more than either reads.** `crates/ocr/src/layout.rs:22-23`: *"Its
  regions come back **in the reading order the model decodes** from its successor and relative-order logits"*;
  `:66`: *"V4 returns a quadrilateral"*; `:108`, `:164`: `pub reading_order: bool`,
  `Ok(Page { elements, reading_order: result.is_reading_order_sorted })`.

Both rules also classify **one page at a time**, so nothing routes on what a page *follows* — which is what
`00326`'s front-matter split needs, and what the layout model's **19** labels cannot supply, because none of
them is a cover, title-page, copyright or contents class.

Three smaller gaps in the same code, measured:

- **`Availability` has three fields and no fourth** — `ocr`, `vision`, `structure`. There is no **upscaler**
  and no **redraw/SVG** leg, so `00286`'s figure legs are chosen outside the rule, and `00326`'s round 7 has no
  place in the routing table yet.
- **`Reader::Structure` is absent on this install** (`DATA_CRUNCHER_DOCLING_MODEL`, which the reader chose not
  to download on 2026-12-17), so `FigureHeavy` degrades from three readers to `[Vision, Ocr]` **silently**,
  because `readers()` filters rather than reporting.
- **The cap is 2** — `readers(...).take(2)`, stated in the code and not measured.

## Steps

1. Add the layout model's output to `PageFacts`, or carry `layout::Page` beside it, and let `classify` read
   the regions' categories — keeping the counts as the floor, so a machine with no layout model bound classifies
   exactly as it does now.
2. Report a degradation rather than filtering it silently: when a wanted reader is absent, say which one and
   which variable would have supplied it — `00282`'s rule for Pdfium, applied to the readers.
3. Route on a page's **neighbours** where the sequence is the evidence — the front matter being the case that
   needs it (`00326`, round 2).
4. Give the upscaler and the redraw leg an availability field, so `00326`'s round 7 has somewhere to sit.

## Verification

- `cargo test --workspace`, clippy clean at both roots.
- A run over a book with **no** layout model bound produces the same `PageClass` per page as today — the
  counts stay the floor and the regions only refine them.
- The degradation is printed: `FigureHeavy` on this install names `Structure` and the variable that would bind it.
- The three figures above are re-measured after the change, not assumed.

## Notes

- The layout model is **already** the layout half of `PaddlePaddle/PaddleOCR-VL-1.8` — its card: *"Its new
  layout model, PP-DocLayoutV4, predicts quadrilateral boxes, estimates page geometry for rectification and
  orders elements by jointly modeling successor and precedence relations."* So this task and `00326`'s round 8
  are the same half seen from two ends.
- Measured label census on this book, for what the refinement would have to work from: `text` 3152, `footer`
  708, `paragraph_title` 437, `number` 362, `reference_content` 303, `inline_formula` 205, `header` 218,
  `image` 130, `abstract` 108, `reference` 66, `figure_title` 64, `vision_footnote` 76, `aside_text` 42,
  `doc_title` 48, `content` 18, `display_formula` 8, `table` 7, `footnote` 3, `footer_image` 1.
