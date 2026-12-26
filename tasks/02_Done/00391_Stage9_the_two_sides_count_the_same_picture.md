# The two sides count the same picture

**Priority:** 391
**Status:** DONE — 2026-12-22, **the page side reads the plates the pipeline writes**
**Stage:** editorial
**Created:** 2026-12-22
**Owner:** Agent

## Goal

Make the check ask for the same picture the chapter can carry, so an absence is reported only where the book actually
has a picture to lose.

## Context

**The reader's ruling, 2026-12-22:** *count the same thing on both sides.* It was put against writing the pictures the
pages carry, and against leaving the pictures alone.

**Three readings of one fact were in play**, and the check was using two of them while the pipeline used the third:

| Book | Pages | Image objects | Picture regions | Marks written |
|---|---|---|---|---|
| *A Selection of Poetry by Rumi* | 33 | 23 | 22 | **2** |
| *Who Really Rules the World* | 107 | 144 | — | **119** |
| *Encyclopedia Britannica*, 100 pages | 100 | 220 | 46 | **0** |
| *Encyclopedia Britannica*, 46-65 | 20 | 46 | — | **0** |
| *Science of Everyday Things* | 365 | 131 | — | **184** |

**The encyclopedia is the case that broke it.** Its pages carry **220** image objects and **46** picture regions over
**100** pages, and the pipeline writes **0** marks — because every object is a whole-page scan. `Plate::travels()` is
`Kind::Figure | Kind::Icon`, and `kind_of` returns `Kind::PageScan` at a coverage of **0.80** or above
(`crates/extract/src/engine/plates.rs:636-645`). So the check asked for a picture on every scanned page and reported
the chapter's silence as a loss, which is the fact the reader ruled on 2026-12-18: *"there interwined circles image
that is actually part of the book design that is being included everywhere… so as not to include them in asciidoc."*

The older reading took `page.images.max(picture_regions)` — the larger of the two — on the reasoning that the two
disagree in both directions. **That reasoning was right about the disagreement and wrong about the question**: neither
reading is a picture a chapter can carry.

## What changed

- **`crates/editorial/src/page_side.rs`** — `read` takes the plates, and `images` is counted from `travelling_by_page`,
  which filters `Plate::travels()`, the same predicate `crates/cli` archives under and `crates/chunk` cites by. The
  three picture labels came out of `LABEL_ELEMENTS`, because a box on the page is not a picture a chapter can carry.
- **`crates/cli/src/commands/check.rs`** — `page_side()` opens `extract::engine::plates::Catalog` over the same scratch
  file the extraction reads, because `PageText` carries no plates. **A catalogue that will not open leaves every
  absence standing rather than stopping the run**, the same fall the entry above it takes.
- **`crates/editorial/examples/page_elements.rs`** — the same second pass, so the measurement tool and the check read
  one fact. It also now resolves the original through `archive::resolve`, the call `--check-entry` makes, because it
  only read uncompressed entries and would have refused every packed one.

## Verification

- `cargo test -p editorial --lib` — **113 passed, 0 failed**. The picture test was re-taken, not dropped:
  `the_pictures_are_read_once_and_the_larger_reading_is_taken` became
  `a_whole_page_scan_is_not_a_picture_the_chapter_can_carry`, which asserts that a scanned page carries nothing and a
  figure travels.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the workspace root.
- `crunch --check-entry` re-run on all five live entries, and the rows counted from `check.tsv` on disk rather than
  taken from the run's own line.

## Steps

1. **Read the plates instead of the page's own counts.** `crates/editorial/src/page_side.rs` — done.
2. **Open the catalogue where the check runs.** `crates/cli/src/commands/check.rs` — done.
3. **Point the measurement tool at the same fact.** `crates/editorial/examples/page_elements.rs` — done.
4. **Re-run the check on all five entries** and count the image rows from `check.tsv`.

## Notes

- **The expected effect is stated as an expectation and then measured**, not asserted: the encyclopedia's **8** image
  rows were expected to fall away because its pages travel no plate, and the poetry and physics books were expected to
  stay or fall on what their own plates say.
- **`00380`** carries the check's own figures and the twelve/eight split this reading sits inside.
- **Cross-linked:** `00390` is the caption mark, the sibling of this task in the same round.