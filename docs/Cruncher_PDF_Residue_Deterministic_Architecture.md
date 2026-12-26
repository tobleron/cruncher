# Permanent, Pure, Deterministic Architecture for Eliminating PDF Residue in Cruncher

**Prepared:** 2026-12-16
**Scope:** Digest of the active `qwen4` session (`00311`, `00312`, `00315`, `00318`, `00319`, uncommitted `crates/chunk/src/captions.rs`) and permanent root-cause elimination of deterministic PDF extraction & chunking residue.

---

## 1. Digest of What the Active `qwen4` Session Is Doing (and Where It Hit a Wall)

Across `00311`, `00312`, `00315`, and the pending follow-ups `00318` and `00319` (plus the uncommitted edit in `crates/chunk/src/captions.rs`), the `qwen4` agent has been executing a disciplined, measurement-driven campaign to produce **clean, self-contained, human- and LLM-ready Markdown chunks deterministically** (saving LLM calls strictly for title/topic generation or an optional final editorial pass).

### What the agent accomplished so far
1. **`00311` (Metadata & Naming Hygiene):** Removed `# Pages X-Y` headings, `*Source:*` / `*Printed pages*` footer noise, and verbose `*Physical page …*` provenance blocks; standardized file names to `<5-digit index>_<title>.md` with front-matter detection (`Cover`, `Imprint`, `Copyright`, `Table Of Contents`).
2. **`00312` (Prose & Front-Matter Reconstruction):**
   - Replaced page-wide modal margin detection with per-column, bounded indent detection (`COLUMN_POINTS = 20.0`, `INDENT_POINTS = 1.0..=40.0` in `crates/extract/src/engine/indents.rs`), raising median chunk line width on *Science of Everyday Things* from `47` to `138.5` chars.
   - Merged front matter into a single leading chunk (`front_matter::ending`, capped at `MAX_FRONT_MATTER_PAGES = 20`), kept uncut across `St. John's University`.
   - Added `head_patterns` (`HEAD_REGION_LINES = 3`, `HEAD_FURNITURE_PAGES = 2`) in `crates/chunk/src/prose.rs` to strip running heads that fell below `FURNITURE_PAGES = 30`.
   - Fixed `headings::head_run_in` boundary checks (`## D` from `D.C.:`) and folded multi-segment all-caps titles (`METRIC VS. BRITISH`, p276 caption).
3. **`00315` + uncommitted `captions.rs` (Page-Seam Wedges, Marker Lines, Interrupting Captions):**
   - Added `crates/chunk/src/seam.rs` (`Words::from` book vocabulary + `split_word` + `continues`) and `close_every_chunk` / `prepend` word-rejoining across page seams and chunk carries (`115 -> 0` wedges on *Science of Everyday Things*).
   - Added `is_marker` / `case_doubling` / `collapse_repeats` / `collapse_section_list` in `crates/chunk/src/prose.rs` (`Momentum` / `MOMENTUM` and `GENERAL CONCEPTS GENERAL CONCEPTS`).
   - Added `crates/chunk/src/captions.rs` (and uncommitted `without_furniture` / `strip_figure` / `is_trailing` loop) to detect all-caps captions with sentence terminators and peel trailing caption + `![figure](...)` furniture before `sentences::cut` closes a chunk.

### Why the agent is trapped in "Heuristic Whac-A-Mole" — and live defects observed today
Direct inspection of the regenerated chunks in `data/archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/chunks_adoc/` and `tasks/00_Pending/00314`, `00318`, `00319` reveals why every deterministic fix exposes another residue class:

| Defect observed directly in current chunks / code | Where observed | Why the current string-based rule fails |
| --- | --- | --- |
| **Destroyed compound hyphens**: `onethird`, `poundsper-square-inch`, `wellknown` | `00022_Measuring Volume.md:5`, `00023_Buoyancy_ Volume and Density.md:7`, `prose.rs:752` | `prose::close_hyphens` applies `(\w)-\s+(\w) -> $1$2` blindly to every line-wrapped hyphen, deleting real lexical hyphens. |
| **Missing word spaces**: `areknown`, `regularshapes`, `1,030kilograms-per-cubic-meter`, `real-worldevents`, `subjectindex` | `00022:5`, `00023:9,15`, `00000:47,57` | `read::read()` calls `text_layer.all()` (`FPDFText_GetBoundedText`), whose fixed internal space threshold drops narrow word gaps in tightly justified lines. |
| **Single-occurrence running heads wedged mid-paragraph**: `Measuring Volume`, `Buoyancy: Volume and Density` | `00022:5`, `00023:9` | `HEAD_FURNITURE_PAGES = 2` misses any running head on a short (2–3 page) section whose even-page header only prints once; it enters the page prose stream untouched. |
| **Flattened superscripts/exponents**: `V = πr2h`, `(4/3)πr3`, `1.013 x 105 Pa`, `9.8 m/sec2` | `00022:5`, `00023:7,19` | `text_layer.all()` discards vertical baseline offset (`y`) and font size scale, flattening exponents into trailing digits. |
| **44 chunks still opening mid-sentence (lowercase)** | `00315` Completion | `page_groups` slices at arbitrary 2,000-char page budgets without reading semantic/TOC boundaries, and pages without a caption at the foot still split mid-sentence across section boundaries. |
| **732 column fusions on *Netter Atlas*** | `00319` | `text_layer.all()` linearizes multi-column labels across the page; `prose::join_lines` fuses adjacent column entries (`Acetabulum Acromion Clavicle C.MachadoHead of femur`). |
| **612-page "Front matter" collapse on *Britannica Vol 7*** | `00314` | `structure::text::detect` found a single incidental `References` heading on page 613; `structure::combine` synthesized `[Front matter @ 0, References @ 612]`, causing `structure_for` to take the outline path instead of fallback grouping. |
| **Part-opener section lists fused as prose** | `00318`, `00001_General Concepts...md:3` | `GENERAL CONCEPTS FRAME OF REFERENCE ...` has no `.`/`:` terminator and is not in `runin::sections`, so it stays a raw all-caps paragraph. |
| **Unprotected abbreviations in sentence cutting** | `sentences.rs:38`, `front_matter` workaround | `last_sentence_end` treats every `.` before whitespace as a sentence boundary (`St.`, `c.`, `B.C.`, `p.`, `D.C.`), forcing special-case opt-outs like `front_matter: true`. |
| **Mixed-case & multi-figure caption fragility** | `captions.rs` (uncommitted diff), `figures.rs:69` | `captions::marks` assumes captions are all-caps with a terminator; mixed-case captions are missed, and `captions.rs` must peel `(Corbis...)` and `![figure](...)` off serialized strings after the fact. |
| **OCR dead-end for geometry** | `seam.rs:25`, `crates/ocr/src/model.rs:137` | `oar-ocr` returns `concatenated_text("\n")`, discarding bounding boxes, leaving scanned books with zero indent/column/caption geometry. |

---

## 2. The Fundamental Root Cause: Lossy Early Serialization

Every single defect above traces back to one architectural choice in `crates/extract`:

```
CURRENT PIPELINE ("Flatten First, Guess Later"):
  Pdfium chars (x, y, size, font, bounds) + Images + Vector Paths
        │
        ├─► text_layer.all() ──► Flat String (PageText.text) ──► loses columns, boxes, superscripts, floats, header/footer bands
        └─► span_lines()     ──► Extracts only (folio, 24-char indent strings) ──► throws away all coordinates!
                                      │
                                      ▼
  crates/chunk (prose.rs, headings.rs, captions.rs, seam.rs, sentences.rs)
        └─► Tries to reverse-engineer 2D page layout from a 1D string via regexes, 30-page counts,
            24-char substring `.find()`, and Markdown stripping (`strip_figure`, `without_credit`).
```

Once a 2D page is collapsed into a 1D string (`PageText.text`), **layout information is destroyed**, and downstream code is forced to guess geometry from text statistics:
- A floating caption positioned under a photograph at `y = 240` is indistinguishable from prose except by guessing *"all-caps with a period minus `(Corbis...)` minus `![figure](...)`"*.
- A running head in the top margin band is indistinguishable from body prose unless it repeats on `>= 2` or `> 30` pages.
- A two-column table or atlas callout cluster is indistinguishable from a justified paragraph except by adding ad-hoc `x` checks after text has already been interleaved.
- A paragraph start is reduced to a 24-character string prefix that has to be re-located via `prose.find()`, risking collisions on repeated phrases, short tokens, or `Momentum MOMENTUM`.

### The Pure, Permanent Solution: Preserve a Typed 2D Layout IR Until Final Markdown Serialization

```
PURE DETERMINISTIC PIPELINE ("Segment Geometry First, Serialize Markdown Last"):
  [1] Raw Acquisition (Pdfium Chars + Images + Vector Paths  OR  OCR Positioned Line/Word Boxes)
        │  Preserves: exact bbox (x0,y0,x1,y1), baseline, font (family/size/weight/italic), CMap break tags
        ▼
  [2] Glyph-to-Token & Line Engine (Adaptive per-font space threshold + script/exponent tagging)
        │  Fixes: dropped spaces (`areknown`), `\x02` soft-breaks, flattened exponents (`10^5`, `πr^2`)
        ▼
  [3] Document-Scale Margin/Band & Folio Solver (Spatial y/x band occupancy + arithmetic folio fit)
        │  Fixes: all running heads (even 1-off), footers, margin heads, bare folios — zero 30-page bars
        ▼
  [4] 2D Page Layout Segmenter (Recursive XY-Cut + Vector Rules + Image-Caption Proximity Binding)
        │  Fixes: columns vs indents, Netter callouts, tables, mid-sentence caption interruptions, multi-figure matching
        ▼
  [5] Lexical Hyphen & Cross-Seam Resolver (Book vocabulary + Dictionary lookup + Geometry continuation)
        │  Fixes: `onethird`, `wellknown`, `illus+trate`, `measuring+the` without guessing
        ▼
  [6] Structural Outline & Block AST Builder (2D TOC parser + Safe outline gating + Typed AST nodes)
        │  Fixes: Britannica 612-page collapse, `00318` part openers, `00315` lowercase openings, `St.` cuts
        ▼
  [7] Final Serializer (Typed AST -> clean CommonMark Markdown)
```

---

## 3. Detailed Deterministic Design (Layer by Layer)

### Layer 1: Unified Positioned Acquisition (`crates/extract`)

Stop calling `text_layer.all()` (`FPDFText_GetBoundedText`) as the primary source of truth. Instead, acquire a single deterministic **`PageGeometry`** per physical page from either Pdfium or OCR:

1. **Pdfium Character & Graphic Acquisition (`read.rs` + `plates.rs` unified in one page walk):**
   - For every character from `text_layer.chars().iter()`: record `(unicode, tight_bounds: [x0, y0, x1, y1], origin: (x, baseline_y), font_size, font_name, font_weight, is_italic)`. Note: convert `y` once at acquisition to top-down PDF points (`0.0` at top of page).
   - **Preserve break/control metadata instead of deleting it:** `engine/text.rs::normalise` currently strips `\x02` (`contrary\x02wise`) and `U+00AD` disappears in downstream normalization. Tag `\u{00AD}` and PDF soft-break control codes (`\x02` at line ends or inter-word soft-break glyphs) as `GlyphAttr::SoftHyphen` rather than discarding them silently.
   - Collect **all placed `Image` bounding boxes** (`PdfPageObject::Image` bounds, descending through `XObjectForm` up to `FORM_DEPTH = 4` so `plates.rs` and `read.rs` never disagree!) alongside **`Path` vector graphics** (`PdfPageObject::Path` bounding boxes: horizontal/vertical rules, boxed callout frames, table borders, and diagram lines).
2. **OCR Acquisition (`crates/ocr`):**
   - Modify `crates/ocr/src/model.rs` (currently calling `result.concatenated_text("\n")`) and `tesseract.rs` (via `tsv` output format) to return `Vec<OcrBox { text, bbox_px: (x0, y0, x1, y1), confidence }>` scaled by `72.0 / (dpi)` into the exact same PDF point coordinate system!
   - Result: Scanned PDFs (like *The Deep Self*, *Spinoza*, *Sacred Geometry*) acquire full `(x0, y0, x1, y1)` line and column geometry, eliminating the `seam.rs` / `indents.rs` blind spot on OCR'd pages.

---

### Layer 2: Adaptive Glyph-to-Token & Superscript Reconstruction

Why did `areknown`, `regularshapes`, `1,030kilograms`, `V = πr2h`, and `1.013 x 105 Pa` appear in *Science of Everyday Things*? Because Pdfium's `all()` uses a global spacing heuristic and strips vertical/size cues.

1. **Per-Font Adaptive Inter-Word Space Threshold:**
   - Group characters into baseline bands (`|y_baseline - band_y| <= 0.35 * median_char_height`).
   - Within a font size on a page/document, compute horizontal gaps `gap = next.x0 - prev.x1` for adjacent non-space glyphs.
   - Normal kerning gaps cluster near `0.0 .. 0.12 * em`; word spaces cluster around `0.20 .. 0.45 * em` (or larger when justified). Learn the valley threshold `T_space(font_size)` (bounded cleanly to `[0.16 * em, 0.35 * em]` with fallback `0.22 * em` if bimodal data is sparse).
   - Whenever `gap > T_space` and no explicit `' '` glyph exists, **insert a synthetic word space** -> permanently eliminates `areknown`, `regularshapes`, `1,030kilograms-per-cubic-meter`, and `ULTRASON ICS` (`00296`) when reversed via tight kerning (`gap < 0.12 * em` inside an uppercase run where PDF tracking falsely injected a space!).
   - Whenever `gap > T_column` (e.g., `> 1.8 * em` and aligned vertically across multiple lines, or `> 3.0 * em` on one line), **do NOT emit a space — split into distinct `LineSegment` tokens** (`x0..x1`). This immediately prevents adjacent columns on the same `y` baseline (`read.rs:114`!) from ever being concatenated into one line.
2. **Deterministic Superscript / Subscript Preservation:**
   - When a short character run (`len <= 6`, digits/signs/letters like `2`, `3`, `5`, `th`, `*`, `†`) has `font_size <= 0.78 * surrounding_body_size` and its baseline is shifted upward (`baseline_y < body_baseline - 0.22 * body_size`) or downward (`> +0.15 * body_size`) while abutting the previous token (`gap < 0.25 * body_size`):
     - Emit Unicode superscripts/subscripts (`²`, `³`, `⁵`) or clean Markdown/LaTeX-compatible spans (`^2` / `_{...}`) consistently, and mark footnote markers (`Marker::FootnoteRef`) so they do not masquerade as paragraph-start fragments (`2` and `ω,` in `prose.rs:27`) or corrupt numbers (`105 Pa` -> `10⁵ Pa`).

---

### Layer 3: Document-Scale Margin Band & Arithmetic Folio Learning (Zero Magic Page Counts)

Current code relies on brittle string-frequency thresholds (`FURNITURE_PAGES = 30`, `HEAD_FURNITURE_PAGES = 2`, `MARGIN_HEAD_CHARS = 20`) which fail on:
- short books (`< 30` pages, where `Furniture::of` never fires!),
- short sections (`Measuring Volume` / `Buoyancy: Volume and Density` in `00022`/`00023` appearing on only 1 even page -> `< HEAD_FURNITURE_PAGES = 2`),
- books with varying left/right running heads or chapter titles in the header.

**Deterministic Geometric Band Solver (runs once across the document):**

1. **Discover `BodyFrame = (x_body_min, x_body_max, y_body_top, y_body_bottom)`:**
   - Compute per-page top-most line `y_min` and bottom-most line `y_max`, plus the distribution of all dense body lines (`width > 0.35 * page_width`, median font size `S_body`).
   - Across all pages, **header band** `[0, y_header_cut]` is the top vertical strip where:
     - lines are separated from the dense body flow by a consistent vertical gap (`Δy_gap >= 1.4 * median_line_leading`), OR
     - lines sit consistently at a nearly invariant `y` coordinate (`±2 pt` on `>= 25%` of pages, separated by odd/even parity `page % 2`) AND carry either repeating text, a folio pattern, smaller/distinct font, or a horizontal rule (`Path`) beneath them.
   - Symmetric rule discovers **footer band** `[y_footer_cut, page_height]`.
   - **Outer margin bands** (like the vertical/margin heads `Conservation` / `Laws` on *Science of Everyday Things*): segments whose `x1 < x_body_min - gutter` or `x0 > x_body_max + gutter` (outside the established column frame, typically narrower/short/rotated or smaller font).
2. **Arithmetic Folio Model (Replacing `folios.rs` fragile heuristic):**
   - Candidate folio tokens in header/footer bands (and top-corner part-opener lines) are tested for **monotonic sequence fit** across pages: `folio(p) ≈ p + offset` (arabic) or sequential roman numerals `(i, ii, iii, v, vi, vii...)` allowing blank/unnumbered front-matter/part-opener gaps!
   - Once the header/footer bands and folio progression are locked:
     - **Every line inside `HeaderBand`, `FooterBand`, or `MarginBand` is stripped from prose flow automatically** — whether it repeats 166 times (`VOLUME 2...`), 2 times (`Frame of Reference`), or **once** (`Measuring Volume`, `Buoyancy: Volume and Density` on a 2-page section)!
     - **Bare part-opener folios** (`1` at top of p8) are caught by coordinate position + sequence fit (`folio == 1` right after `vii`), never accidentally dropping an arabic numeral starting a prose paragraph.
     - Works identically on a 15-page book (*Sacred Geometry*), a 33-page book (*Rumi*), a 365-page book, or a 1,008-page encyclopedia.

---

### Layer 4: 2D Page Segmentation (XY-Cut, Columns, Float/Caption Binding, Callouts, Tables)

With headers/footers/margins cleanly quarantined, each page's remaining `BodyFrame` contains only real content objects: `LineSegment`s, `ImageBox`es, and `VectorPath`s. Segment this 2D canvas deterministically:

1. **Step 4A — Graphic & Float Isolation (`FloatRegion` + `CaptionBox` binding):**
   - Identify every `Plate` (`Kind::Figure | Kind::Icon`, filtering out full-page scans `PageScan` and thin `Rule` strips) and any diagram cluster of non-table vector `Path`s (boxes, axes, curves).
   - **Identify `CaptionBox`es by 2D geometry + style BEFORE column flow:**
     A group of contiguous text lines (`TextBlock`) is a `CaptionBox` if it satisfies **(a) spatial proximity** (`edge_distance(block, nearest_figure) <= MAX_CAPTION_GAP`, e.g., `36 pt`, with no intervening body column lines) AND **(b) visual separation from body prose** via ANY two (or strong one) of:
     - **Explicit caption cue**: starts with `Figure|Fig\.|Plate|Table|Chart|Diagram|Photo|Exhibit\s+[0-9IVX]+` OR ends/contains a photo credit `(…Reproduced by permission.)` / `(Courtesy of…)` / `(©…)`.
     - **Boxed / column-mismatch width**: block width is significantly narrower than body column OR aligned horizontally to `figure.x0..figure.x1` rather than the body column margins.
     - **Typographic distinction**: distinct font family, italic, bold, smaller font size (`<= 0.90 * S_body`), or all-caps block (not matching a TOC/part-opener heading).
     - **Vertical isolation**: bounded by a horizontal rule (`Path`), figure border, or whitespace gap above and below (`>= 1.5 * leading`) separating it from surrounding prose lines.
   - **Bind and extract immediately:** Attach each `CaptionBox` directly as `plate.caption = Some(...)` on its nearest `Plate` by minimum 2D edge distance (resolving the 27 multi-figure pages cleanly!). Remove `CaptionBox` lines from the prose pool **before** columns or paragraphs are joined.
   - **Consequence:** *It becomes mathematically impossible for a caption (`00015`, `00022`, `00023`) or credit (`(The Bettmann Archive...)`) to interrupt a prose sentence or trigger `sentences::cut`!* And `captions.rs`'s `without_furniture` / `strip_figure` / `is_trailing` string-peeling code becomes unnecessary.

2. **Step 4B — Recursive XY-Cut for Columns, Sidebars, and Callout Fields (`00319`):**
   - Project remaining `LineSegment` bounding boxes onto the X-axis inside `BodyFrame` (splitting on vertical whitespace gutters `width >= 0.8 * S_body` or vertical rule `Path`s that span multiple lines).
   - Recursively project onto the Y-axis where full-width headings/figures span across columns (e.g., page 36–38 of *Science of Everyday Things* where a full-width heading or figure sits above/below two-column prose!).
   - Classify each leaf `Region` in the XY-Cut tree deterministically:
     - **`ProseColumn`**: `>= 3` lines sharing a dominant left margin `x_left` (within `±1.5 pt`, plus indented starts at `x_left + [6..36] pt`), consistent line leading `Δy`, and line widths filling `>= 65%` of the region's width (except paragraph-end short lines).
     - **`TableGrid`**: aligned multi-column segments sharing horizontal baselines (`y_i`) across `>= 2` X-columns with sparse cell content or grid `Path` lines -> emit Markdown GFM table `| ... |`.
     - **`CalloutCluster`** (solves Netter Atlas's 732 wedges!): sparse, short text labels (`1–5` words, high `Δx`/`Δy` dispersion, overlapping or surrounding an `ImageBox` / diagram `Path`s, often connected by leader lines) -> keep each label as a separate list/callout item sorted top-to-bottom / clockwise around its figure, **never** joining across labels with `prose::join_lines`!
     - **`ListBlock`**: lines aligned to a hanging indent where `x_first` carries a bullet/number (`•`, `-`, `1.`, `(a)`) and wrapped continuation lines sit right of `x_first`.
   - **Reading Order:** Traverse the XY-Cut tree top-to-bottom (`Y`), and within multi-column bands left-to-right (`X`) (or right-to-left for RTL scripts like Arabic/Hebrew detected from Unicode block!), placing anchored `FloatRegion` (`Plate` + `CaptionBox`) right after the prose block whose `y` span overlaps or immediately precedes the float's `y0` (`00288`).

---

### Layer 5: Exact Paragraph Breaks, Lexical Hyphenation, and Cross-Seam Joining

Because every line inside a `ProseColumn` now carries its exact local geometry:

1. **Direct Paragraph Boundaries (Retiring `indents: Vec<String>` + `prose.find()`):**
   - For each `ProseColumn`, compute its **own** local left margin `x_col = mode(line.x0)` and right margin `x_right = max(line.x1)` (actually 90th percentile `x1`).
   - Line `i` opens a **new paragraph** deterministically if ANY of:
     - **First-line indent**: `line[i].x0 - x_col` is in `[0.5 * S_body, 3.5 * S_body]` (scaled to the font's own `em`, e.g., `5..42 pt` for `12 pt` text — no magic fixed `40.0`!).
     - **Vertical paragraph spacing**: gap `line[i].y0 - line[i-1].y1 > 1.35 * median_line_gap` (handles block-style unindented PDFs like modern textbooks and Britannica!).
     - **Previous line short/ragged end**: `x_right - line[i-1].x1 > 0.18 * (x_right - x_col)` AND `line[i-1]` ends with terminal punctuation (handles paragraphs whose first line happens to align near the margin or after short lines).
   - **Result:** No 24-char string prefix, no `prose.find()` substring matching, no `Momentum MOMENTUM` splitting, and no superscript `2` / `ω,` false splits!

2. **Morphological / Lexical Line-Wrap Hyphen Resolver (Fixing `onethird`, `wellknown`, `poundsper-square-inch`):**
   - When `line[i]` wraps to `line[i+1]` inside the same paragraph and `line[i]` ends with a hyphen/dash:
     - **Case A (`SoftHyphen` / `U+00AD` / tagged PDF `\x02`):** Always delete the break marker and join without space (`conser` + `vation` -> `conservation`).
     - **Case B (ASCII `-` or Unicode hyphen `U+2010`):** Extract `(left_stem, right_stem)`. Let `joined = format!("{left_stem}{right_stem}")` and `hyphenated = format!("{left_stem}-{right_stem}")`.
       Query a two-tier O(1) `HashSet<String>` lexicon: **(1) Book-internal unhyphenated corpus (`Words` built from non-line-end tokens across the book)** and **(2) System / bundled dictionary** (`/usr/share/dict/words` + headwords from `data/dictionary/Oxford Advanced Learners Dictionary.json`, pre-indexed in a `HashSet` / FST — NOT linear `Vec::contains`!):
       - If `joined` (lowercased) is attested in book or dictionary AND `hyphenated` is NOT attested in the book -> **join without hyphen** (`conservation`).
       - Else if `left_stem` and `right_stem` are BOTH standalone data/dictionary/book words (e.g. `one` + `third`, `well` + `known`, `pounds` + `per`, `water` + `soluble`, `straight` + `sided`) AND `joined` is NOT a real dictionary word -> **KEEP the hyphen** (`one-third`, `well-known`, `pounds-per-square-inch`)!
       - Else if `line[i].x1` sits flush at `x_right` (typesetter wrapped mid-word) and `joined` is plausible (neither stem is an independent hyphen-compound word) -> join; otherwise preserve hyphen.
     - Note: Only lowercase-start continuations are candidates for dropping `-`; capitalized right stems (`Anti-Fascist`, `Mid-Century`) or digit stems (`32-degree`, `1990-2000`) always preserve `-`.

3. **Missing-Hyphen Split & Cross-Page / Cross-Chunk Seam Resolver:**
   - When `line[i]` ends on an alphanumeric character with no hyphen (at column wrap OR across a page seam) and `line[i+1]` continues the same paragraph (`!is_new_paragraph` and starts lowercase):
     - **Join WITHOUT space** (`{left}{right}`) ONLY if:
       1. `continues_a_reference(next)` (`/` or `.` inside a broken URL/path), OR
       2. `{left}{right}` is attested in the book's `Words` OR dictionary **AND** (`left` is not a valid standalone word OR `{left} {right}` is less valid than `{left}{right}` — e.g., `illus` + `trate` -> `illus` is not a word, `illustrate` IS in book & dict -> join! `fun` + `damental` -> `damental` is not a word, `fundamental` IS -> join! Conversely `measuring` + `the` -> `measuringthe` is NOT in book/dict -> space! `the` + `metric` -> `themetric` is NOT -> space!).
     - Even better: check if `line[i]` stops early before `x_right` (`x_right - line[i].x1 > next_word_width`): if there was plenty of room on line `i` for the next word, a break inside a word is geometrically impossible unless hyphenated, preventing false fusions on ragged text!

---

### Layer 6: Structural Outline, TOC Parsing & Safe Fallback Grouping (`00314`, `00318`, `00315`)

1. **Fix the Britannica `1-612 Front matter` Collapse (`00314`):**
   - In `crates/extract/src/engine/structure/mod.rs`, `combine()` currently treats even a **single** incidental `back_matter_start` match (e.g., `"References"` on page 613 of a 1,008-page encyclopedia) as a full book outline by inserting `"Front matter"` at page 0.
   - **Deterministic Gate:** When `embedded.is_empty()` and `contents_page` yields no outline, reject a `detected` outline unless:
     - it has `>= 3` distinct body/chapter boundaries (excluding a lone back-matter label), **AND**
     - no single `"Front matter"` synthetic prefix spans `> MAX_FRONT_MATTER_PAGES` (20) unless supported by roman folios or an explicit TOC start page!
   - When rejected, fall through cleanly to structured fallback / layout-heading splitting.

2. **2D Geometric Table-of-Contents Parser (`00318`, `00277`):**
   - Instead of only checking `dot_runs >= 40` (`front_matter.rs`) or `next.chars().all(is_ascii_digit)` (`structure/text.rs`), detect any TOC page by `Table of Contents` / `Contents` title OR `>= 8` lines matching the 2D TOC geometry: `(title text on left [x_level], optional dot/space leader, right-aligned arabic/roman folio on right)`.
   - Extract the **full tree** `(indent_level, title, printed_folio)` directly from `x0` clustering on the TOC page!
   - Map each `printed_folio` to `physical_page` via the **book's learned Folio->Physical lookup table** (from Layer 3), validating every entry by checking whether the title's key words appear on `physical_page ± 1`!
   - **Immediate payoff for `00318`:** Every Part (`GENERAL CONCEPTS`, `KINEMATICS AND PARTICLE DYNAMICS`, `FLUID MECHANICS`) and every Section (`Frame of Reference`, `Density and Volume`) becomes a verified hierarchical outline node! Part-opener pages (`00001`, `00033`, `00089`, `00124`) now match the verified TOC tree directly by `(Part title + child section titles)`, rendering clean Markdown `# Part` + structured section list rather than fused all-caps prose (`GENERAL CONCEPTS GENERAL CONCEPTS...`).

3. **Typographic Heading & Article Split Detection (Eliminating `00315`'s 44 lowercase openings & Britannica collapses):**
   - For unoutlined books (like *Science of Everyday Things* when TOC parsing is absent, or *Encyclopedia Britannica*):
     - Detect **Section/Article Opener Boundaries** directly from `PageGeometry` before grouping: font size `>= 1.15 * S_body`, bold/all-caps standalone display line, run-in headwords (`CONSERVATION OF MASS.`, `ALABAMA, ...` in encyclopedias), or horizontal separator rules.
     - Group pages/blocks by **Semantic Section Boundaries first**, using `target_chars` only as a soft size target when no heading boundary exists within `target_chars .. 3 * target_chars` — **and never cutting inside a paragraph or mid-sentence across two pages when the next page continues the same section!**
     - When a split MUST occur mid-chapter (e.g., an oversized chapter or fixed page-group budget), place the split on the nearest **paragraph end (`Paragraph` boundary where the paragraph ends with terminal punctuation)**, so chunks open on complete paragraphs rather than mid-sentence continuations (`00315`'s remaining 44 lowercase openings drop toward **0**).

---

### Layer 7: Typed Chunk AST & Abbreviation-Aware Sentence Closure

1. **Operate on `Vec<ContentBlock>`, Not Raw Markdown Strings:**
   ```rust
   pub enum ContentBlock {
       Title(String),
       PartBreadcrumb(Vec<String>),
       Heading { level: u8, text: String },
       Paragraph(String),
       List(Vec<String>),
       Table(TableData),
       Figure { path: String, alt: String, caption: Option<String>, credit: Option<String> },
       CalloutGroup(Vec<String>),
   }
   ```
   - `sentences::cut` ONLY runs when closing across `Paragraph` boundaries (never touching `Figure`, `Heading`, `List`, `Table`, or `FrontMatter`).
   - Because `Figure` (with its bound `caption` and `credit`) is a separate AST node rather than text wedged inside a paragraph, **`captions.rs`'s string-peeling (`split_trailing`, `strip_figure`, `without_credit`, `without_furniture`, `is_trailing`) disappears completely**.

2. **Abbreviation-Safe Sentence Boundary Detector (`sentences.rs`):**
   - Replace `matches!(characters[index], '.' | '!' | '?')` with a deterministic non-terminal `.` guard checking the token before `.`:
     - Known non-terminal abbreviations (`St.`, `Mr.`, `Mrs.`, `Ms.`, `Dr.`, `Prof.`, `Rev.`, `Gen.`, `Sr.`, `Jr.`, `Inc.`, `Ltd.`, `Co.`, `Corp.`, `vs.`, `etc.`, `al.`, `Fig.`, `Eq.`, `Vol.`, `No.`, `p.`, `pp.`, `ch.`, `sec.`, `ca.`, `c.`, `approx.`, `e.g.`, `i.e.`, `U.S.`, `U.K.`, `A.D.`, `B.C.`, `D.C.`, `a.m.`, `p.m.`).
     - Single-letter initials (`A.`, `J.`) followed by a capitalized name (`J. R. Smith`, `W. E. Acree, Jr.`).
     - Decimal numbers (`3.14`, `1.013`).
   - Note: `Jr.` / `B.C.` / `etc.` CAN end a sentence if followed by a sentence-opening capital (not a lowercase continuation or punctuation) — checked deterministically by inspecting the next token (`lowercase` or `,` or `;` or digit -> NOT a sentence end!).

---

## 4. Clean Migration & Verification Plan (Without Breaking Parity Tests)

1. **Keep Parity Isolation Clean:**
   - Existing `oracle_parity.rs` and `chunk_parity.rs` test legacy Phase 0/3 byte compatibility against `_python_scripts/`. Keep `PageText` backward-compatible via `SCHEMA_VERSION = 4` (`#[serde(default)] layout: Option<PageGeometry>`) or behind a clean `PageLayout` pipeline trait so legacy parity tests continue passing unchanged while the production `crunch` / `ui` / `--chunk` route uses the pure 2D layout pipeline.
2. **Modular Crate Layout (`AGENTS.md` → Modularization):**
   - `crates/extract/src/engine/geometry/`: `chars.rs` (Pdfium glyph/path/image acquisition), `spacing.rs` (adaptive word/column gap + superscripts), `bands.rs` (document header/footer/margin learning + arithmetic folio fit), `segment.rs` (XY-Cut + caption-plate binding + callout/table classification).
   - `crates/chunk/src/`: `lexicon.rs` (O(1) book + system/OALD dictionary lookup for hyphen & seam resolution), `toc.rs` (2D geometric TOC parser), `ast.rs` (typed `ContentBlock` builder + final Markdown renderer).
3. **Deterministic Whole-Library Scorecard (Regression Gate):**
   Run an automated audit on every commit across all stress books in `data/input/` (*Science of Everyday Things*, *Netter Atlas*, *Encyclopedia Britannica Vol 7*, *Spinoza*, *Sacred Geometry*, *Rumi*):
   - **Seam & Column Wedges:** `0` across prose books AND `0` column fusions on *Netter* / *Britannica*.
   - **Destroyed Compound Hyphens (`wellknown`, `onethird`) & Fused Words (`areknown`, `regularshapes`):** `0` regressions checked against lexicon.
   - **Running-Head / Margin-Marker Leakage (including 1-page section heads):** `0`.
   - **Chunks Opening Mid-Sentence (lowercase) & Captions Interrupting Prose:** `0` on prose books (`Science`, `Sacred Geometry`, `Spinoza`).
   - **Part-Opener / TOC Structural Coverage:** `100%` of printed TOC entries resolved & verified; Britannica `00314` collapse prevented (`>> 2` chunks, properly split by articles/pages).
