# The Figures Travel With the Text

**Priority:** 00287
**Status:** DONE — 2026-12-15, all six steps landed and verified end to end over a real book
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A chunk carries the page's images, graphs, diagrams and icons — not a note that they existed — and what a
figure *means* is read off it, not left in the picture.

## Context

`crates/extract` reads text and geometry and `crates/chunk` writes markdown per section; nothing extracts a
page's pictures into the archive. The reader's item 6: *"an accurate representation of each chunk (chapter) in
markdown format that is easy for an LLM to process, which should also include images, graphs, diagrams if they
include it."* The selection pass already measured the picture geometry of every book on the external drive
(`00252`), so the inventory exists — what is missing is the leg that carries them through.

Three legs read a figure, and this task is the first of them:

- **Granite Docling** (`00279_download-and-integrate-granite-docling-v2-2b.md`) reads a page's structure and
  every picture's caption and inner text into DocLang — the model that understands the parts.
- **The endpoint's vision** resolves what Docling cannot, on the pages that need it.
- **The vector regeneration** (`00289`) redraws a graph or diagram as web vector graphics inside the markdown.

## Steps

1. **Measure what the books hold** — images per page, their size, their placement — over the stress library.
2. **Decide the storage**: figures beside the chunks in the entry (`figures/`), named by page and position,
   with their checksums in the manifest.
3. **Extract them at ingest** and write them next to the chunk that cites them.
4. **Reference them from the markdown** (`![](figures/…)`), with the page range beside each.
5. **Decide what a figure that is a whole scanned page becomes** — the page render, or the recognised text.
6. **Carry the caption with the figure**, so the markdown says what the picture is and where it came from.

## Step 1 — already measured, and not re-measured

**Images per page, their size and their placement** are `00286` step 1's table: thirteen books, **9 688 image
objects**, measured with `pdfimages -list` and `pdfinfo`, classified by **coverage** and by ink. Re-running it here
would be a second copy of the same measurement, which is the drift `00246` was filed over. What this task adds to
it is the *rule* the measurement produced, and `00286` step 4's decision per class:

| Class | Objects | Share | What `00287` does with it |
|---|---|---|---|
| page-scan | 7 476 | 77.2 % | step 5 — the render or the recognised text |
| hairline / rule | 1 107 | 11.4 % | **excluded**, not a picture |
| photograph, blurry and sharp | 879 | 9.0 % | travels, and `realesrgan` is the blur's leg |
| line-art / figure | 186 | 1.9 % | travels |
| icon | 40 | 0.4 % | travels |

## Steps 2 and 3, built 2026-12-15 — the seam, and the artefact

`crates/extract/src/engine/plates.rs`, one concern: **which pictures a page carries, and the bytes of the ones
that travel.**

- **`Kind`** — `PageScan`, `Figure`, `Icon`, `Rule`, with `name()` in the register `crates/chunk`'s `Kind::name`
  uses. The four bars are `00286`'s: `SCAN_COVERAGE` 0.80, `RULE_SIDE` 64 px, `ICON_AREA` 4 096 px², `BLUR_PPI` 150.
- **`Plate`** — page, position among the page's image objects, width, height, dpi, **coverage as an `Option`** and
  `kind`. `coverage` is an `Option` because a zero would read as "covers nothing", which is the opposite of
  unknown, and the test holds that.
- **`Plate::travels()`** — step 3's question, and the one `00286` step 4 answered per class: a figure or an icon
  travels, a page scan and a rule do not.
- **`Plate::name()`** — step 2's "named by page and position", zero-padded so a 39 883-page collected works sorts.
- **`classify(page, number)`** — geometry only, over the same `objects().as_range()` walk `read.rs` already makes
  for `PageFacts::images`. `PageFacts` is **not** extended, because it is the parity contract and the parity jobs
  diff it byte for byte.
- **`Catalog`** — the seam the rest of the task builds on: `open(source)`, `plates()`, `traveling()`, `bytes(plate)`
  and `png(plate)`. One type, five methods, and the Pdfium document, the page walk and the bitmap normalisation
  stay inside. `native::pdfium()` is `&'static`, so a catalog outlives the call that opened it and can be held
  across a whole ingest.
- **`Catalog::png`** — step 2's stored artefact. `image` 0.25 with the **PNG codec only**, `default-features =
  false`, the same shape `crates/ocr` carries; `image` 0.25.10 is already resolved in the workspace for it, so
  nothing new is fetched. The encoding sits next to the pixels and **not** in `crates/archive`, which stores
  artefacts as opaque bytes.

**Verified over the two books `00286` measured**, in `crates/extract/tests/plates_over_a_real_book.rs`, ignored by
default and named with `DATA_CRUNCHER_PDFIUM` when the library is absent — `00282`'s rule applied to a check:

| Test | Holds |
|---|---|
| `a_whole_page_scan_is_not_read_as_a_figure` | Spinoza p1 is a `PageScan`, **6 592×5 120 at 600 ppi**, coverage ≥ 0.80, and it does **not** travel |
| `a_figure_travels_and_is_flagged_as_a_blur` | *Netter* p184 is a `Figure`, **916×1 188 at 144 ppi**, coverage **0.56**, travels, and is a blur |
| `the_bytes_of_a_traveling_plate_are_the_size_it_claims` | the RGBA length is `width × height × 4` |
| `the_archived_artefact_is_a_png_of_the_size_the_plate_claims` | the artefact is a PNG — the magic number checked as bytes — and decodes to the plate's own size |

**4 passed, 0 failed.** `crates/extract` at **212 passed, 0 failed, 5 ignored**, clippy clean.

**One test was wrong before it was right, and the measurement is what corrected it.** `the_placed_area_is_in_inches_
over_inches` first asserted **0.61** from hand arithmetic; the measured value in `00286` step 2 is **0.56**, and
`(916/144)×(1188/144)` over `8.5×11` is 0.5613. The test now asserts the measurement and says so in its comment.

## Steps 4, 5 and 6, built 2026-12-15

**Step 4 — the reference.** `crates/chunk/src/figures.rs`, one concern: **which plates a chunk cites, and the
markdown that cites them.** The citation sits **after the page's own text**, inside the page block, and not in
a list at the end of the chunk — the body is the page text with `PAGE BREAK` lines between pages, so a figure
listed after the last page is attached to nothing. The composed line, on *Netter*'s *Table 2.12*:

```markdown
Table 2.12
![Table 2.12](figures/p00184-00.png)

*Physical page 184, image object 0, 916×1188 at 144 ppi — figure.*
```

`chunks_for` / `for_paged` / `body_for` take the plate catalogue, and an **empty** one is the parity jobs' and
the sectioned leg's case: `crates/chunk/tests/oracle_parity.rs` compares **4 166** captured chunks byte for
byte over 13 books and passes `&[]`, so those bytes do not move — measured, **4 166 of 4 166 byte-identical**
with **245 of 245** structure entries reproduced field for field.

**Step 5 — decided: the recognised text, and the page scan is not archived as a figure.** `00286` step 3
measured the alternative — Spinoza's scan comes back as **70 of 70 chunks carrying recognised text** at 2.8 s
a page, in process, holding no slot, with the long-`s` read as `f` (`confpiciendus`, `BENEDICTUS
DESPINOSA`) — so the text is already in the chunk and the render would be an addition to it, not a
substitute. Today's measurement agrees from the other side: **Encyclopedia Britannica, Volume 21 carries
2 038 image objects and 0 of them travel**, which is `00286` step 1's finding that the Britannica volumes
hold no figures at all, reproduced here. The rule is `Plate::travels()`, and the code expresses the decision
rather than restating it: a `PageScan` is cited by nothing.

**Step 6 — the caption travels with the figure.** `extract::engine::figures::caption_line` returns the **whole
labelled line**, on the same marker the figure leg already selects on, so there is one pattern and one place
that knows it. `Citation::alt()` carries it as the alt text with the brackets a markdown alt text cannot hold
taken out, and falls back to the plate's class so the alt text is never empty. The measured caption — *"Figure
2  Front Cover of The Devil's Camera: Menace of a Film-ridden World (London: Epworth Press, 1932)"* — arrives
whole in `caption` and paren-free in `alt()`. The limit recorded in `figures.rs` holds here too: a caption the
book does not label with a marker is not detected.

**The entry side.** `writer::Entry` gains `figures: Vec<(&'a str, &'a [u8])>`, written under `figures/`, in
`core_files()` and so in `integrity.json`; `REBUILDABLE_ARCHIVE_FILES` is widened on both sides to cover the
prefix, because the figures are derived from the archived original exactly as `search_index.json` is derived
from the chunks. The bytes arrive already encoded — `Catalog::png` — because the encoder sits beside the
pixels and `crates/archive` carries no image encoder. Wherever the markdown cites a path, the artefact is
written beside it: `ingest` into the entry, `--chunk --output` and the run's job directory beside `chunks/`.

## The measurements over real books, and the two defects they found

**The catalogue walk** (`the_catalogue_walk_is_timed_over_the_heaviest_books`, debug build):

| Book | Pages | Plates | Traveling | Time | Per page |
|---|---|---|---|---|---|
| *The Complete Works of Osho* | 39 883 | 8 | 8 | **12.2 s** | 0.000 31 s |
| *Encyclopedia Britannica, Volume 21* | 1 019 | 2 038 | **0** | **102.0 s** | 0.100 s |

The two are not per page, because the cost is enumerating the objects a **dense** page carries and not the
pages a book has. Against the OCR leg's measured **2.8 s a page** the worst case is **28× cheaper**, so the
walk is taken in full and **not filtered to the pictured pages** — a filter would visit the same pages on the
book that costs the most, and `open_on` was built and then taken out for want of a caller that needed it.

**The encoded figures, and the first defect.** `the_encoded_figures_are_measured_over_the_book_that_carries_the_most`
failed on the first run, and the failure is the finding:

> `p02317-00: the PDF engine failed: 57120 pixels were handed over for a 408×560 plate`

The number in the message is `rgba.len() / 4`, so the buffer was **228 480** bytes for a 408×560 plate — exactly
`408 × 560`, one byte per pixel. `pdfium-render` 0.9.7's `as_rgba_bytes()` converts BGR, BGRx and BGRA and
returns a **greyscale buffer unchanged** (`src/pdf/bitmap.rs:314`, `PdfBitmapFormat::Gray => bytes`) — the name
is not what it does — and the crate's own `as_image` builds a `GrayImage::from_raw(width, height, bytes)` on the
same assumption, so neither of them copes with a padded row.

**The first fix was wrong, and the second run is what proved it.** `four_per_pixel` guarded on
`raw.len() != width * height`, which for that plate compared 228 480 against 228 480 and so *did* expand — but
the re-run failed on a **different** plate:

> `p02322-00: the PDF engine failed: 52080 pixels were handed over for a 370×560 plate`

`370 × 560 = 207 200` against a buffer of `52 080 × 4 = 208 320`, which is **`372 × 560`**. The row stride is
not the width: Pdfium pads it. Measuring the buffers over the first traveling plates settled which case is which:

| Plate | Size | Buffer | Stride | What it is |
|---|---|---|---|---|
| `p00003-00` | 925×1183 | 4 377 100 | 3 700 = `width × 4` | already RGBA |
| `p00004-00` | 68×75 | 20 400 | 272 = `width × 4` | already RGBA |
| `p02317-00` | 408×560 | 228 480 | 408 = `width` | grey, **tight** |
| `p02322-00` | 370×560 | 208 320 | **372** | grey, **padded** |

`four_per_pixel` now derives the stride from the buffer, drops the padding row by row, and expands, so **one
length holds for every plate** and `width × height × 4` is checkable without knowing the ink. Four unit tests
hold it, one of them on the measured padded shape.

**Over the whole book** (`every_traveling_plate_is_the_size_it_claims`): ***Netter Atlas*, 859 traveling plates,
2 304 861 104 bytes, every one the size it claims** — 2 683 075 bytes a plate. **That figure is raw RGBA, not
PNG**: the test sums `catalog.bytes()`, and `catalog.png()` is what an entry actually stores. **Corrected
2026-12-15** — the storage figure step 2 owed is the encoded one, and it was measured over the whole library
rather than over one book: **twelve readable books, 7 660 plates, 1 104 traveling, 956 866 385 bytes,
0.89 GiB** of PNG, over 948 s. *Netter Atlas* carries 859 of those 1 104 and is still the heaviest, but the
number a reader meets in git is the 0.89 GiB and not the 2.15 GiB.

**The second defect, found by the end-to-end run and not by any unit test.** `crunch --chunk` over *Science of
Everyday Things - Volume 2* completed in 5.6 s, produced 361 chunks and wrote **no `figures/` and no citations** —
no `Figures:` line printed, so the catalogue was empty — while `pdfimages -list` on the same book reports **145
`image` and 2 `stencil`** objects over 144 pages. The diagnostic named the cause:

```
page 1: 1 object(s) — other | classified 0
page 2: 1 object(s) — other | classified 0   …
```

Pdfium reports a page's objects **as they are written**, and a book that stamps its pictures through a form
XObject shows **one `XObjectForm` per page and no `Image` at the top level**. `pdfimages` descends; `classify`
did not. `images_in` now does, bounded by `FORM_DEPTH` so a form holding itself cannot hang a run, and both
`classify` and `extract` walk it so `Plate::index` names the same object in both.

**Measured after the fix: 147 plates, 147 traveling, 147 figures written** — exactly Poppler's 145 + 2. And the
class distribution is the honest reading rather than a bar failing: `pdfimages -list`'s largest object on this
book is `2483×1031` at 1200 ppi, a placed area of 1.78 in² against a page of ~93 in², so **coverage 0.019** —
this book genuinely carries no full-page scans and no rules, and every one of its images is a picture.

**One consequence recorded rather than papered over.** `PageFacts::images` in `read.rs` still counts the top
level only, because it is the parity contract and the parity jobs diff it byte for byte. The pipeline's own
count and `pdfimages -list` therefore **disagree on a form-wrapped book**, and they disagreed before `00287`.

## Verification, run end to end over a real book

The three things the task asked for, measured on *Science of Everyday Things - Volume 2* (365 pages, checksum
`3eca697a132ba109`):

| What | Measured |
|---|---|
| An entry carries figures whose checksums verify | `figures/` holds **147** PNGs; `integrity.json` lists **512** files of which **147** are `figures/…`; `crunch --verify-archive` **passes** and `--verify-checksum` reports `original.pdf: OK` |
| A chunk's markdown references them by path | `chunks/chunk_002_Unstructured pages 3-3.md` ends its page block with `![figure](figures/p00003-00.png)` and the provenance line `*Physical page 3, image object 0, 600×600 at 150 ppi — figure.*`, **inside** the page block and after the page's own text |
| `crunch --verify-archive <entry>` still passes | It does — and it passes again with `figures/` **removed**, which is the rebuildable rule (`REBUILDABLE_ARCHIVE_FILES` widened to the prefix on both the Rust and the Python side) |

**Two numbers in the citation were corrected by reading the output, not by re-reading the code.** The resolution
printed as `149.99657 ppi` and `299.99326 ppi` — float noise from Pdfium's own computation, where `00286`'s
figures are whole — so it is rounded to whole dots per inch; and a plate whose resolution Pdfium did not give
would have printed `at 0 ppi`, which reads as a measurement of zero, so the clause is **dropped** rather than
printed. Both are the same rule `Plate::coverage` already carries as an `Option`.

**Suite state.** `cargo test --locked --workspace`: **0 failed** everywhere, `crates/extract` **219 passed / 5
ignored**, `crates/chunk` **48 passed**, `crates/archive` **9 + 5 + 3**. The parity jobs, run with `--ignored`:
**4 166 of 4 166 chunks byte-identical over 13 books** and **245 of 245** structure entries. Clippy clean on both
roots at `-D warnings`.

## Notes

- Figures are derived from the original, so they are rebuildable — the same category as
  `archive/*/search_index.json`. Whether they ship in git follows `00251`'s Fix 3 rule
  (`README.md` → *What the archive carries in git*).
- **Decided: they do not ship — re-examined 2026-12-15 on the corrected figure, and the decision holds, but on a
  different argument.** The first pass put *Netter*'s **2 304 861 104 raw RGBA bytes** beside a 52 MB tracked
  archive and concluded "roughly two gigabytes". Two things were wrong with that. The label: it is RGBA, and the
  artefacts an entry stores are PNG. The denominator: one book is not the question, the library is. Measured over
  all thirteen: **1 104 traveling figures, 956 866 385 bytes, 0.89 GiB**, against a `.git` of **261 MB**.
  So the honest figure is a third of what was first written, and the argument that survives it is the ratio —
  shipping the figures would still put **3.4× the whole repository** into git, for content derived from
  originals that `input/*.pdf` already ignores by extension. `archive/*/figures/` is gitignored,
  `verify_integrity` tolerates their absence, and a clone without them still verifies — measured, with
  `figures/` removed. **The counter-argument is recorded rather than dropped:** `figures/` is rebuildable only
  where the original is, which puts it in the same category as `chunks/`, and `chunks/` ships. What keeps them out
  is size and not category, and if the ratio ever changes the decision should be re-taken on that ground.
  The cost is recorded where a reader will meet it: the chunk markdown cites a path a clone cannot resolve.
- **The 0.89 GiB figure is the one to carry forward**, and it replaces the 2.15 GiB written here first. The whole
  library's traveling figures encode to **956 866 385 bytes**; *Netter Atlas* alone is **859 of the 1 104** and
  **2 304 861 104 raw RGBA bytes**, which is the uncompressed figure and not what an entry holds. That is the
  storage decision `00288` (placement) and the compressed entry format
  (`docs/adr/lzma-compressed-archive-design.md`, which now carries a `figures/*.png` row) both have to work with,
  and both figures are measured here rather than assumed there — the pair matters, because a PNG is a third of
  the pixels it came from and a placement decision taken on the wrong one over-states the entry by threefold.
- **The cited path is relative to the entry root, and the chunk is not the root.** Step 4 specifies
  `![](figures/<name>.png)`, which is what the assembled edition resolves — `00295`, `00303` and `00305` publish
  from one markdown, where `figures/` sits beside it. Inside an archive entry the chunks live under `chunks/`, so
  a renderer opening a single chunk file would resolve the path one directory short. Recorded here so `00303`
  builds to a stated fact rather than discovering it: the entry's own layout is `chunks/` and `figures/` as
  **siblings**, and the citation assumes the reader is at the root.

## Completed, 2026-12-15

**Status: DONE** — all six steps landed, and the verification ran end to end over a real book rather than only
over unit tests.

What the task was filed to build and what the tree says instead:

- **The pictures were not at the top level.** The first pass of this task cited **no figures on a book that is
  145 pictures deep**, because Pdfium reports a form XObject and not its contents. That is the defect the
  end-to-end run found and no unit test could have.
- **The buffers are not the size they look like, twice.** One byte per pixel for a greyscale plate, *and* a row
  stride that is not the width. The first fix handled the first and failed on the second, which is why the
  measurement over a real book was worth running.
- **The heaviest book in the library carries 859 of the 1 104 figures, and the library encodes to 0.89 GiB.**
  Step 2's storage question now has a number in it — and the number first written here was the wrong one, raw
  RGBA where the artefacts are PNG. Corrected 2026-12-15, with both figures kept so the correction is on the
  record rather than quietly replaced.
- **Step 5's answer is the recognised text**, and the day's measurement agrees from the other side: Britannica
  Volume 21 carries **2 038 image objects and 0 traveling**.
- **`PageFacts::images` still counts the top level only**, so the pipeline's own image count and `pdfimages`
  disagree on a form-wrapped book. Pre-existing, recorded, and not fixed here because it is the parity contract.
