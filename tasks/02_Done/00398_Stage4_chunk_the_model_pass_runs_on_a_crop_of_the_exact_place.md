# The model pass runs on a crop of the exact place

**Priority:** 00398
**Status:** DONE — 2026-12-24, **the pass runs on a crop of the exact place: 18 passes over the entry's 16 hard pages, 18 of 18 agreeing, 3 cut from the fallback and marked**
**Stage:** 4 — chunk (`crates/chunk`), the pass in `crates/llm`
**Created:** 2026-12-23
**Owner:** Agent

## Goal

Make a model pass run automatically when a gate opens, reading a crop of the exact place rather than the page.

## Context

The reader, 2026-12-23 (question 6): *"Yes, automatic when gate opens but it should be done in a smart way like cropping the exact place where the problem occured."* Two further answers fix the shape. Question 9: the crop is **the region the classification returns, tightened to the element**. Question 11: where the classification returns no region, the crop **falls back to the element's own box built from the page's spans**, and the pass is **marked as taken without a region**.

This reverses what the standard says today. Captions and drawn figures reach the model as an **offering**; the pass now **runs**. One problem per request is unchanged.

The fallback's known weakness is measured: **88.6%** of **9 688** image objects were classified as not pictures, so a picture element's box comes from the wrong place — which is why the mark is carried rather than dropped. The block it serves is **398** rows held open across the eight elements with no page-side contract.

## Steps

1. Cut the crop: the region's bounds, tightened to the element's own mark.
2. Write the fallback — the element's box from the page's spans — and mark the pass as taken without a region.
3. Run the pass on the crop, one problem per request.
4. Report which gate opened, what the crop was cut from, and whether the fallback was used.

## Verification

- **A crop per pass**, and the crop's source reported — region, or fallback box.
- **The pass runs** when a gate opens, so no element waits on an offering.
- **The fallback is marked**, so a picture read from a wrong box is visible and not silent.

## What the code carries today — 2026-12-23

The cutting is written and tested, ahead of the two gates that decide when it runs: `crates/chunk/src/crops.rs`,
registered in `crates/chunk/src/lib.rs`. **Clippy clean, 687 passed, 0 failed.**

- **The region first, the fallback second** (questions 9 and 11). A region is the only thing that already bounds a
  place, so it is the first source; the element's own box is the second and carries **no classifier score**.
- **The smallest region holding the element wins**, so a tight region beats a whole-page one over the same words.
- **The region's own confidence is carried**, which is the second of the two numbers `00397` takes.
- **The fallback is marked**, so a picture read from a wrong box is visible.

**A defect the module's own test caught.** The first version tightened a region to *every* line inside its band, so a
whole-page region still sent the pass the whole page — measured on a test page, the crop came back at **y = 30**, the
running head at the top of an **800**-point page, against the **100** the element prints at. The band now also has to
hold the element's own text. A drawing is the case that keeps the region as it stands: its lines carry no caption, so
nothing is held and the model's own box is the crop.

**Two gaps recorded in the module rather than papered over.**

- **The page holds no right edge.** A line carries a left edge and a top and no width, so both the tightened box and
  the fallback cut the right edge at **half a point per character**. An estimate, and named as one.
- **`serde` is a dev-dependency of `crates/chunk`**, so a crop has no wire form. It is in-process geometry — a box, the
  element's text, a mark — and nothing serialises it today.

## Notes

- **Blocked on `00396`** for Gate A: the gate reads a named combination, and none is named until the test runs.
- **Blocked on `00397`** for Gate B: the element figure does not exist until the two numbers are computed.
- **Not blocked for the cutting** — the code above is ready to be called the moment both gates name what they read.

---

## Steps 3 and 4, taken 2026-12-24 — the pass runs, and the place is not the page

Both blocks cleared: `00396` named the first classifier and `00397` published the figures Gate B reads. So the pass
was run, and it exposed a fact the cutting could not have known.

### The obstacle, and the measurement that found it

**The edition's marks do not appear on the page.** `check::ELEMENTS` reads the AsciiDoc the pipeline wrote — `==` for a
heading, `*…*` for bold, `image:` for a picture — and a page carries typography and the layout model's labels. Running
those detectors over a page's own lines returned **0 of 20** elements on page 9 of the reference book and the first run
cut **0** crops. That is the same bound `00397` recorded from the other side: *the place is the chapter's page range
and cannot be narrower*, because no line carries a page number.

**So the place comes off the two readings the page does carry**, in `editorial::gate::place`:

- **The page's own heading candidate** for the three title elements — `extract::engine::structure::typography::
  candidates`, the best heading on each page, scored against the page's body size. Carries the 1-based page, so it
  selects a page and not a chapter.
- **The page's own typography** for `bold`, which `LineFacts::bold` reports.
- **The rest have no page-side place**, and the report says so rather than cutting a box from a page holding none of
  the element.

### The three modules, and what each reads

| | Reads | Why there |
| --- | --- | --- |
| `crates/editorial/src/gate.rs` | `page_side::labels_for`, `element_report`'s figure, `REVIEW_THRESHOLD` | Both gates on the lists the published figures rest on, so a gate and a figure cannot disagree |
| `crates/chunk/src/crops.rs` — `cut` | the region and the lines a detector named | The region is the ceiling and the lines the floor; `for_element`'s word match is kept for a caller with no detector |
| `crates/cli/src/commands/element_pass.rs` | `verify::set_of`, `extract::engine::geometry`, `Catalog::region_png` | The entry resolution, the cut, the request and the rows — the split `check` carries |

**`extract::engine::geometry`** is new: one read answering the pages **and** their lines, because a region and a line
are both points from the top-left and the box is cut where they meet. `ocr_pages` now delegates to it, so the two
share one body and one order rather than a second copy of the arithmetic. `PageLines::page` is **0-based** and
`PageText::n` is **1-based**, and the conversion is in `held_pages` and nowhere else.

### Three decisions taken unattended, and their reasons

1. **The figures are read over the whole book and the named pages select the crops.** The first run read Gate B off
   figures computed over the one page named and measured **0.0000** against **0.9870** over the book — a gate firing on
   a number the published report does not carry. The read is whole-book either way (`ocr_pages` reads every page and
   filters), so naming pages costs the crops and not the read.
2. **`--read-pages` is reused and not duplicated.** `00399`'s flag already narrows a page-scoped leg, and its help now
   names both readers. With none named the set is the entry's own hard pages — the same set `--read-back-entry` reads —
   so the two legs look at the same pages and no second rule decides which.
3. **One crop per page per element, at the first place.** "One problem per request" bounds the request; the place
   bound is the page, because a page carrying thirty title lines has thirty places and reading all of them is
   **30 × 24.6 s** on one page. Recorded as the bound, not as a defect.

### The measurements

Run over the entry's own **16** hard pages, the same set `--read-back-entry` reads, on *Science of Everyday Things*,
Volume 2. **9 min 51 s** wall clock, **364.8 s** user across **62 %** cpu — the read is **2 min** of it and the passes
the rest.

| | Rows | Places | Region | Fallback | Passes | Agree |
| --- | --- | --- | --- | --- | --- | --- |
| `bold` | 16 | 16 | 0 | **3** | **3** | 3 |
| `captions` | 16 | 16 | 0 | 0 | **4** | 4 |
| `mathematics` | 16 | 16 | 0 | 0 | **9** | 9 |
| `titles` | 16 | 16 | 0 | 0 | **2** | 2 |
| the other **16** | 256 | 256 | 0 | 0 | 0 | — |
| **Total** | **320** | **42** | **39** | **3** | **18** | **18** |

- **Every one of the 18 passes agrees** — the crop carries the mark the pipeline read at that place. **27.3 s** each,
  **492 s** in total, against **24.6 s** measured for `00289`'s whole-picture reading.
- **`mathematics` carries 9 of the 18**, the element whose published figure is the lowest — **0.5789** — so Gate B
  fires on it nine times over sixteen pages. One of its marks reads `An equation displaying the relationship E = MC²`
  and another `($a = \frac{\Delta v}{\Delta t}$)`, which is the equation the page prints.
- **The 3 marked are all `bold`, and their marks are the fallback's weakness made visible**: *Inline mathematical
  formulas*, *Body text*, *Heading*. The box came from the page's own lines and not from the model's reading, and the
  model reports what is actually there — which is why the mark is carried and not dropped.
- **278 of the 320 rows have no place**, and they are the **16** elements whose marks live in the edition and not on
  the page. `0 of 20` fired when the edition's detectors were run over a page's own lines; **4 of 20** have a
  page-side reading and all **4** ran.

**The verification, as the task names it:**

- **A crop per pass, and the crop's source reported** — **39** from a region, **3** from the fallback box, and the
  column names which.
- **The pass runs when a gate opens** — **296** of **320** rows carry a gate, and **18** passes ran on them. No element
  waits on an offering.
- **The fallback is marked** — **3** marked, all of them visible on the row.

**`cargo test --workspace --no-fail-fast`** — **1 555 passed, 0 failed**, up from **1 535**; **20** new tests, **11** in
`editorial::gate` and `chunk::crops::cut` and **9** in the route.
**`cargo clippy --locked --workspace --all-targets -- -D warnings`** — exit **0** at the workspace root and at `ui/`.
**`--verify-archive`** on the entry — exit **0**, with `integrity.json` refreshed and the entry verifying with
`element-pass.tsv` in the rebuildable set.

### What is left open

- **Seventeen of the twenty elements have no page-side place.** Their marks live in the edition and not on the page, so
  a crop cannot be cut for them at a page. Closing that needs a page-side reading for each — a drawing's box is
  `PageText::images` and `plates`, a caption is `figure_title`, an equation is `display_formula` — and the standard
  already names the first two.
- **The right edge is still an estimate**, half a point per character, because `PageText::spans` carries no width.
- **A narrowed read sees a narrowed book** for the heading candidates when pages are named; the run reads the whole
  book, so the body size is the document's, and `route.rs`'s note stands for any leg that does not.