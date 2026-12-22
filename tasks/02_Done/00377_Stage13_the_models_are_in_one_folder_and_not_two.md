# The Models Are in One Folder and Not Two

**Priority:** 377
**Status:** DONE
**Stage:** project
**Created:** 2026-12-21
**Owner:** Agent

## Goal

One models folder for the whole install, so a session looking for a weight knows one place and not two.

## Context

The reader, 2026-12-21: *"Currently there are 2 models folder the one in the root and the one under portable tools
folder. Should we not unify those into only under portable tools models folder?"* — and, on the shape of it: *"This move
is more professional instead of 2 paths right?"*

Two folders were on disk. The root `models/` held **3.1 GB** — the layout weights `inference.onnx` (**136 832 715
bytes**, PP-DocLayoutV4) and three downloaded directories nothing in the product reads (`harrier-oss-v1-0.6b`,
`paddleocr-vl-1.8`, `yolo26-doc-layout`). `portable_tools/models/` held **10 GB** — seven directories the `--floor`
report scans (`oar-ocr`, `realesrgan`, `tableformer-v2`, `docling-layout-heron`, `document-figure-classifier-v2.5`,
`unlimited-svg`, the embedding model).

`docs/download-queue.md` already carried this as an open item — *"Reconciling that is a move, not a download, and
nothing in the pipeline reads either path by a fixed name today"* — and the reader's earlier rule, 2026-12-16, had put
the layout weights at the repository root rather than inside a sub-tool (task `00322`), which is the placement this
reverses.

## Steps

1. Move the four items from the root `models/` into `portable_tools/models/` — a rename on one volume, **13 GB**, no
   copy, and no name collides.
2. Point the layout leg's default at the new folder: `crates/ocr::layout::weights()` and the two messages that name
   the file, with both tests asserting the **folder** and not the file, so a second path cannot come back unnoticed.
3. Update every reference that names a location: `CRUNCHER_REQUIREMENTS.txt`, `.gitignore`, five files under `docs/`,
   one example's note. The `--floor` constant already points at `portable_tools/models/`, so it needs no change and
   simply starts reporting the layout weights.
4. Record the reversal beside the rule it replaces, in `docs/download-queue.md` and in `.gitignore`.

## Verification

- The weights verify by checksum after the move: `inference.onnx`, sha256
  `47e158c877ba082674a00463e01a52aa84917f3ba5a2c77731688c85eb4b6e75`.
- `crates/ocr` and `crates/extract` tests pass, and clippy is clean at the workspace root.
- No reference in `crates/`, `scripts/`, `ui/`, `docs/` or the requirements file names a bare `models/` path.

## Completion, 2026-12-21

**Done, and verified on the machine rather than assumed.** The four items moved into `portable_tools/models/` — a
rename on one volume, **13 GB**, no copy — and the root folder is gone; `inference.onnx` verifies at sha256
`47e158c877ba082674a00463e01a52aa84917f3ba5a2c77731688c85eb4b6e75`, the checksum `.gitignore` already recorded, so the
file is byte for byte what it was.

The layout leg was run against the new path and reads: **2** pages, both in the model's reading order, labelled
`text`, `paragraph_title`, `footer`, `number`. `cargo test -p extract -p ocr` **318 passed, 0 failed**; clippy clean at
the workspace root. No reference in `crates/`, `scripts/`, `ui/`, `docs/` or the requirements file names a bare
`models/` path — the two that remain are the reader's quoted rule and the history that records the split.

## Notes

- The move waits for a running cut: the atlas re-cut reads the layout weights page by page, so the folder was moved
  only after it landed.
- `portable_tools/` is untracked, so a fresh clone carries neither folder — the state `00282`'s discipline already
  describes, where the run is told which variable would have prevented it.