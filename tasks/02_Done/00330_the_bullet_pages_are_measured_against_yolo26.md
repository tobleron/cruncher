# The bullet pages are measured against yolo26

**Priority:** 00330
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`.
**Stage:** extract
**Created:** 2026-12-17
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

Measure `yolo26-document-layout` on the pages that carry a bullet, against the running layout model's labels, and
write the list rule only on that figure.

## Context

The reader, 2026-12-17: *"I noticed there are bullet points in some screenshots, and I have not seen ANY bullet
point representations in the chunks and I am sure even numbered points will not make it to the chunks. This is a
problem because it is part of the information organization intended by the original author."*

Measured on the reference book's own text layer:

| What | Count |
| --- | --- |
| `•` glyphs | **79** |
| pages carrying one | **34** of **365** |
| numbered-list line starts | **44** |
| markdown list lines in the chunks | **1** of **363** |

**The reason is the classifier, and it is a missing class.** The running layout model — PP-DocLayoutV4 through
`ort`, `models/inference.onnx`, **136 832 715 B** — carries **19** labels on this book: `text` 3152, `footer` 708,
`paragraph_title` 437, `number` 362, `reference_content` 303, `inline_formula` 205, `header` 218, `image` 130,
`abstract` 108, `reference` 66, `figure_title` 64, `vision_footnote` 76, `aside_text` 42, `doc_title` 48,
`content` 18, `display_formula` 8, `table` 7, `footnote` 3, `footer_image` 1. **Not one is a list.**

`models/yolo26-doc-layout/` holds `yolo26s_doc_layout.pt` (**20 481 925 B**), sha256-verified against the Hugging
Face listing, and its **11** classes are Text, Title, Section-header, Table, Picture, Caption, **List-item**,
Formula, Page-header, Page-footer, Footnote. So the download has exactly one concrete payoff and it is this one.

The reader's decision, 2026-12-17: **`yolo26` first, then a list rule** — the model is measured on the **34** pages
before any rule is written, because a rule written against a label set that cannot see a list is a rule about
something else.

`00329` is the same flattening on a page with no bullets, and `00331` is the composite page.

## Steps

1. Render the **34** pages carrying a `•` to PNG, one per page, in their own directory.
2. Run both models over them: PP-DocLayoutV4 through `ort` as it runs today, and `yolo26s_doc_layout.pt`. Record
   every box each returns with its label.
3. Count, per page, how many of the **79** glyphs land inside a box either model labels as a list, a text block or
   nothing. The figure is the coverage, and it is reported before and after.
4. Write the list rule only where a model marks it: one `- ` per item, and the item's own text intact.
5. Re-measure the markdown list lines over the **363** chunks against **1**, and re-run the triage.

## Verification

- Both models' box counts on the **34** pages are recorded, with the coverage of the **79** glyphs named per model.
- A leg replaces another only on a measured figure on our own pages, and the figure is written down — the standing
  gate on `04_Recurring`'s model checks.
- `cargo test --workspace`, clippy at both roots, `crunch --verify-archive` after the chunks are carried in.
- The `•` count over the original is **79** before and after, so a bullet the OCR leg dropped is not silently
  absorbed into prose.

## Notes

**The blocker has moved, measured 2026-12-18.** `yolo26s_doc_layout.pt` is a PyTorch checkpoint, so reading it in Rust
needs an ONNX port — the same build step `00286` recorded for `realesrgan`. This file used to say the venv has no
`torch`; **it does**: `torch` **2.16.0**, `ultralytics` **8.4.244** and `onnx` **1.23.2** are installed in
`portable_tools/venv_data_cruncher/`, and `models/yolo26-doc-layout/yolo26s_doc_layout.onnx` is **already on disk** at
**38 387 461** bytes beside the **20 481 925** byte `.pt`.

**So the export is done and what is missing is the runtime.** `grep yolo` over `crates/` returns **one** match, a
`.gitignore` line — nothing reads the weights. The leg is a `DATA_CRUNCHER_YOLO_MODEL` policy beside
`ocr::weights()`, read where `layout::apply` runs (`crates/extract/src/engine/layout.rs:163`), carrying the same
*"auto with no weights means the fact is absent"* shape the layout leg already uses.

The plan's reproducibility rule binds every generative leg: **2.6%** of tokens differ between two runs on the same
page (`docs/model-choices.md` §0), so an output is **cached per page** and the cache is part of the entry. A
detector is deterministic and needs no cache; the vision leg above it does.

**Step 2 ran on 2026-12-18, and the figure is not a reading yet.** All **34** pages were rendered and run through
`yolo26s_doc_layout.onnx` with `onnxruntime` **1.31.1** — the export is anchor-free and already decoded, input
`[1, 3, 1024, 1024]` and output `[1, 15, 21504]`, i.e. **4 geometry + 11 class scores**, so the post-process is a
threshold and an NMS with no decode. The result: **0 of the 79** glyphs in a `List-item` box, and the boxes came back
as `Page-footer` **34** — one per page — with **73** glyphs landing in no box at all.

**The reason it is not a reading is that no `Text` box came back**, which a page of prose cannot be. Over page 31
(the heaviest, **10** bullets) at a **0.25** confidence the classes are `Page-footer` **123**, `Table` **102**,
`Formula` **27**, `Caption` **3**, `Picture` **1** — **256** boxes and no `Text` — with the geometry running
**1.65 → 1064.83** on a **1024** canvas. So the decode or the class order is wrong and the coverage figure is
unanswered, not zero.

**The model's own README carries the fact to check first:** *"All models were trained at **1280x1280** resolution.
Initial tests at the default 640x640 resulted in a significant performance drop, especially for smaller elements
like `footnote` and `caption`."* The export is **1024×1024**, below the training resolution, so the letterbox and the
scale are the first thing to re-measure before any rule is written.

**Padlock's side needs no run**, and the reason is already on record: **19** labels on this book and **not one is a
list** (`crates/chunk/src/regions.rs`), so its coverage of the **79** glyphs is **0** by construction. The reader's
decision stands — *"yolo26 first, then a rule"* — and the rule waits on a figure that means something.
