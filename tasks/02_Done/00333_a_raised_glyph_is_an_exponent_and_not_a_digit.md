# A raised glyph is an exponent, not a digit

**Priority:** 00333
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00366`.
**Stage:** extract
**Created:** 2026-12-17
**Owner:** Agent

**Swept into:** `00366_Stage2_extract_the_nine_page_readings_are_swept_as_one_troubleshooting_pass.md` (`00366`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate into one troubleshooting task so as not to be lost."*

## Goal

A power printed as a raised glyph reaches the chunk as a digit on the baseline, so `10⁶ Hz` arrives as `106 Hz` and
`m³` arrives as `m3`. Nothing in the string says a power was there, so the fact is wrong rather than merely ugly.

## Context

**Rule 2 of `00331`'s fix list**, owner `crates/extract`, cost **D**. Measured over the carried **363** chunks, on
the shapes a collapsed exponent leaves:

| Shape | Count | Read as |
| --- | --- | --- |
| A unit glued to a digit — `m2`, `m3`, `cm3` | **37** (`m2` **17**, `m3` **13**, `cm3` **7**) | `m²`, `m³`, `cm³` |
| A digit run that is a collapsed power — `1014 Hz` | **5** | `10¹⁴ Hz` |
| A round number beside a unit — `600 km`, `000 Hz`, `000 km` | **17** | `10⁶`-class, and the power is gone |
| **Total exponent-shaped runs** | **249** | the fix list's upper bound was **162 of 363** |

The sweep's own reading is the same class from the other side: **205** `inline_formula` regions on the book never
reach a chunk, and the lost-exponent batch (`00331` §H) named `00335` `105`, `00312` `103` and `106`, `00251` `106`.

**The geometry is already in the tree.** `crates/extract/src/engine/read.rs`'s `span_lines` reads every character's
`unscaled_font_size()` and `origin()`, and `LineFacts` (`engine/structure/typography.rs`) carries `size`, `bold`,
`y`, `x` and the run's text. A superscript is a run **smaller than the line beside it and raised above it by less
than a line height**, so `span_lines` already splits it out — it is the bounded text that puts it back on the
baseline, and `page.text` is the bounded text.

**What makes this not a one-line change.** `crates/chunk/src/chunk.rs:339-350` records that reading the page's
*span* lines instead of its bounded text took `a paragraph ends on a word, mid-sentence` from **72 to 165** — the
span reading is the better fact for a power and the worse one for a sentence, so the two readings cannot simply
trade places. The power has to arrive as a fact beside the page's own text rather than as a rewrite of it.

## Steps

1. **Derive the fact in `crates/extract`.** A new small module beside `indents.rs` and `columns.rs`, reading
   `LineFacts`: a run whose `size` is smaller than the run above it and whose `y` sits above it by less than the
   line height is a raised glyph, and the characters it carries are the power.
2. **Carry it on `PageText`** beside `edges`, `#[serde(default)]` so a version-1 document and every text reader
   still read, and the parity jobs re-baselined rather than smoothed over.
3. **Render it in `crates/chunk`** — the raised characters become `¹⁴`-class marks or `^14`, decided by the
   tie-break in `AGENTS.md`: accuracy for the reader, and the reason written down.
4. **Re-measure over the whole entry**, not the chunk: **249** before and after, and the **37** glued units named
   one by one, because a class of defect gets a number over the library before it is called fixed.

## Gate

- `m2`, `m3` and `cm3` read as the power the page prints, on every one of the **37**.
- `1014 Hz` reads as `10¹⁴ Hz` and the **5** of them with it.
- `a paragraph ends on a word, mid-sentence` does not go **up** from **180**, which is the figure the span reading
  moved when it was taken as the page's reading instead of a fact beside it.
- `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings` at both roots.
