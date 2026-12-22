# The footnote markers never reach the chunk

**Priority:** 00328
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. TO_DO
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-17
**Owner:** Agent

## Goal

Carry the book's footnotes into the chunks — the marker inline where the sentence cites it, the note's text at the
foot of the chunk — so a footnote survives the pipeline instead of being dropped by it.

## Context

Measured on *Science of Everyday Things - Volume 2*, 2026-12-17:

- **0** footnote markers in the **357** chunks and **0** in `_Polished.md`.
- Against the layout model's own census on the same book: **76** `vision_footnote` regions and **3** `footnote`
  regions. So the pages carry the marks, the model sees them, and nothing downstream writes them.

The gap is between `crates/extract`'s regions and `crates/chunk`'s chunk writer: `crates/chunk/src/regions.rs`
filters per page (`FURNITURE_LABELS:40`, `TITLE_LABELS:54`, `SUBTITLE_LABELS:68`) and **no label list carries
`vision_footnote` or `footnote`**, so the region is dropped as neither furniture nor a title and never reaches
`chunk.rs`'s writer.

**The form is decided, and the reason is that the pipeline has no parser.** The marker goes **inline** where the
sentence cites it and the note's text goes **at the foot of the chunk**, as two plain markdown lines — no footnote
syntax, because CommonMark has no footnote syntax and `crates/chunk` writes markdown that four things read: the
chunk writer, `marked` 15 in `ui/`, the parity jobs which diff it byte for byte, and the archive checksum. A
footnote marker in a syntax nothing downstream parses is a marker that arrives as text.

The note's content is **the page it came from**, which is what `crates/chunk/src/figures.rs:98` `cite` already
does for a picture: the citation names the physical page and the image object. A footnote gets the same line, so a
reader can open the page the note came from.

`legacy/scripts/` is the reference and is checked against, not run: `crates/*/tests/*parity.rs` compare artefacts
byte for byte.

## Steps

1. Read the region labels the extractor emits and confirm the count — **76** `vision_footnote`, **3** `footnote` —
   over the reference book, and write the figure down beside the class.
2. Carry the marker through `crates/chunk/src/regions.rs` so the label reaches the writer instead of being
   filtered out. A region that is neither furniture nor a title is currently dropped by silence.
3. Write the marker inline and the note at the foot of the chunk, two plain markdown lines, with the note's page
   named the way `figures::cite` names a picture's page.
4. Measure the count over the **363** chunks before and after: **0** markers is the figure now, and the figure
   after is the number of markers the book's own pages carry.
5. Re-run the parity jobs and record the difference rather than smoothing it, because the chunk writer's output
   changes shape.

## Verification

- The marker count over the reference book is measured, not assumed: **0** before, and the number after is against
  the **76 + 3** regions the layout model reads on the same pages.
- `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings` at both roots.
- `crunch --verify-archive` on the entry after the chunks are carried in.
- A footnote's page is named in the note's own line, so the reader can open the page it came from.

## Notes

The reader asked how footnotes are stored, 2026-12-17: *"So how do you store the footnotes in markdown then?"* —
and the honest answer at the time was that they are **not** stored, which is why this is a task and not a note.

The alternative — an AsciiDoc edition converted to markdown — was weighed and not taken: `asciidocr` 0.4.0's
backends are HTMLBook, an Asciidoctor-style HTML, docx and json, and **no EPUB and no PDF**, and `pandoc
-f commonmark -t commonmark_x` escapes `[^1]` to `\[\^1\]`. `docs/markup-formats.md` carries the measured routes.
