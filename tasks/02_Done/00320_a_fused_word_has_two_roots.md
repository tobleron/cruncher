# The Fused Word Has Two Roots, and Only One of Them Is the Text Layer

**Priority:** 00320
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00367`. IN_PROGRESS — relabelled
  2026-12-19 from PENDING, because the folder is the lifecycle (`tasks/_Tasks.md` → *Lifecycle*) and
  the file has been in `01_In_Progress/` since 2026-12-16. Opened from
  `docs/Cruncher_PDF_Residue_Deterministic_Architecture.md`, whose defect list was measured present
  in the committed archive before the task was filed. **Re-scoped on the same day**: the keystone
  the document proposes was built, measured, and reverted, because the measurement put the defects
  somewhere else.
**Aggregated into:** `00367_chunk_the_book_is_cut_into_clean_chapters_and_sections.md` (`00367`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** chunk
**Created:** 2026-12-16
**Owner:** Agent

## Goal

Every fused word in the chunks is accounted for by root, and each root is fixed where it lives — not by one
threshold applied to a page text that is not the source of the damage.

## What the document claimed, and what was measured

`docs/Cruncher_PDF_Residue_Deterministic_Architecture.md` puts every fused word on `FPDFText_GetBoundedText`:
*"whose fixed internal space threshold drops narrow word gaps in tightly justified lines"* (Layer 2). The
defect list is real — all ten tokens measure present in the archive's 357 chunks — but **the split by root is
not**, and reading the page's own lines settles it:

| Fused token | The page's own line | Root |
| --- | --- | --- |
| `regularshapes` | `"be measured by separating them into regular"` + `"shapes. Calculus may be employed with more"` | the **join** |
| `1,030kilograms` | `"pounds per cubic foot, and a density of 1,030"` + `"kilograms-per-cubic-meter."` | the **join** |
| `subjectindex` | `"the general subject"` + `"index."` | the **join** |
| `numerousdefinitions` | `"each volume includes numerous"` + `"definitions."` | the **join** |
| `areknown` | a line break | the **join** |
| `real-worldevents` | a line break | the **join** |
| `onethird` **×2** | `"volume of a cone can be easily calculated: it is onethird that of a cylinder"` | the **text layer** |
| `wellknown` **×2** | `"A wellknown example of sublimation occurs when"` | the **text layer** |
| `poundsper-square-inch` | `"14.7 poundsper-square-inch or 1.013 x 105 Pa)"` | the **text layer** |

**Six of the ten are the join and four are the text layer.** The page text carries the line break and the
space in the six; the four are printed fused by `FPDFText_GetBoundedText` itself.

## The join, fixed (this task's first half, done 2026-12-16)

`prose::continues_a_reference` read **any** `.` in the next line's first token as a reference mark, so every
line opening on a sentence full stop was fused into the line above with no space — `shapes.` and
`kilograms-per-cubic-meter.` both counted. A reference's mark is **internal**: `www.exa` + `mple.com`, `1.013`,
`e.g.`. The test now requires the `.` inside the token, and `split_word` already refuses a pair whose second
half opens on a capital, so `Fig. 3` never reaches it.

Measured, same route, before → after: `areknown` **2 → 0**, `regularshapes` **1 → 0**, `subjectindex` **1 → 0**,
`real-worldevents` **1 → 0**, `1,030kilograms` **1 → 0**, `numerousdefinitions` **1 → 0**, `measuringthe`
**0 → 0**. Tokens **196 461 → 197 112** — spaces added, not words shredded — and single-character tokens
**7 724 → 7 724**, so nothing over-split. **666 tests passed, 0 failed**; clippy clean at both roots; archive
refreshed, index rebuilt, `--verify-archive` verified.

## The text layer, still open (this task's second half)

The four above are printed fused, so the space has to come from geometry — and the first attempt at it was
**measured wrong and reverted** (2026-12-16, `crates/extract/src/engine/spacing.rs`, since removed):

- **`FPDFText_GetFontSize` returns `1` on this book's text layer**, so an `em`-scaled bound is not a unit. At
  `0.16 em` the bound was **0.16 pt** against real gaps of 2–6 pt and every character was separated: tokens
  **196 461 → 942 253**, single-character tokens **7 724 → 894 988**.
- The stream does carry its spaces: **121 856 visible and 27 032 blank glyphs** over pages 20-60, against
  `all()` printing **23 976** tokens over the same range. So the word gaps are present and the bound was
  reading the wrong quantity.
- The gap histogram in **points** over the same range: **58 317** pairs at 0 pt and **34 653** at 1 pt —
  inside a word — then **3 087** at 2 pt, **728** at 3 pt, **577** at 4 pt, **113** at 5 pt, and **nothing past
  120 pt**. The word-gap population is 2–6 pt and the valley is between 1 pt and 2 pt.

So the second half is a **point** bound against the page's own line leading, applied to the pairs the text
layer prints fused, and measured on the four tokens above rather than on a histogram alone.

## Batch 1 measurement, 2026-12-17 (opencode, worktree `../Cruncher-opencode-batches`)

**The point-gap rule was built, measured, and reverted.** `span_lines` gained a pure
`gap_needs_space` helper (a space when the next glyph opens a word more than **1.5 pt** past the
previous glyph's ink end — the histogram valley), unit-tested against the measured numbers. Then it
ran over all **365** pages of the reference book through a throwaway counter (not committed):

| | onethird | wellknown | poundsper-square-inch | tokens | single-char tokens |
| --- | --- | --- | --- | --- | --- |
| without the rule | 2 | 1 | 1 | 200 989 | 7 732 |
| with the rule | 2 | 1 | 1 | 200 989 | 7 732 |

**Identical, because the rule never fires**: the stream's real word gaps are already space glyphs,
so no pair needs a synthesized one. The fusion of the named tokens is exclusively the `\x02` break
byte, which `engine/text.rs` already measured as a deliberate trade — dropping it fuses **5**
word-boundary pairs while reading it as a break splits **2 006** printed words (`under|standing`,
`perceptions`, …). Keeping a measured no-op would contradict the project's rule, so the change was
reverted and `cargo test -p extract` re-verified at **253 passed, 0 failed** (Pdfium bound).

**What is left is not this batch's file.** Resolving the five without the 2 006 needs a per-pair
decision rather than a global one — the lexicon lookup the document's plan lists next
(`crates/chunk/src/lexicon.rs`, `/usr/share/dict/words` present on this machine). Until it exists,
`onethird`, `wellknown` and `poundsper-square-inch` stay as measured.

## Verification

- `onethird`, `wellknown` and `poundsper-square-inch` measure **0**, with the token count and the
  single-character count unmoved.
- The six the join already fixed stay at **0**, and `measuringthe` stays at **0**.
- **`engine_parity` holds** — `#[ignore]`d, asserting page counts and a word share above **90 %**, with the
  comment *"byte identity is unreachable through normalisation"*.
- `cargo test --workspace` and clippy at both roots.

## Notes

- **Three corrections to the document, recorded here rather than in it.** It cites `00315`'s **44** lowercase
  openings where **38** is measured and attributes them to page budgets, while 15 sit behind a caption credit
  and page 58's `per|petual` halves are twenty lines and a page break apart — geometry, not budget. It puts
  `captions.rs`'s peeling out of use, which is true only after the XY-cut leg and so is the *last* payoff, not
  an early one. And it proposes `SCHEMA_VERSION = 4`, where this codebase's own rule keeps it at **3** — `ocr`,
  `images`, `folio` and `indents` were each added inside version 3 with `#[serde(default)]`.
- **The superscripts are a third root and are in the page text too**: `πr2h` **1**, `105 Pa` **4**,
  `9.8 m/sec2` **4** against `πr²h` **0**, `10⁵` **0**, `m/sec²` **0** — `1.013 x 105 Pa` is printed on the
  page's own line, so the baseline offset is dropped upstream and not by the chunk leg.
- **A column is not a gap** (task `00320`'s own measurement, carried to `00319`): on page 38, the page
  `engine/indents.rs` measures two columns on at x **177.75** and **366.75**, the widest gap is **5.81 em** and
  there is no cluster past it; over pages 20-60 nothing is past **6.75 em**. So a gutter cannot be told from a
  stretched justified line by the gap alone, and the column stays `00319`'s edge rule.
- The rest of the document's plan, in order after this: `crates/chunk/src/lexicon.rs` (the O(1) lookup that
  keeps `one-third` and `well-known` — `/usr/share/dict/words` is present on this machine), the abbreviation
  guard in `sentences.rs` (`St.` **8**, `B.C.` **51**, `D.C.` **19** in the live chunks), the band solver
  replacing `FURNITURE_PAGES = 30` / `HEAD_FURNITURE_PAGES = 2`, and the XY-cut leg last.
- Related: `00319` (the column rule), `00296` (`ULTRASON ICS`, the same dropped space), `00315` (the seam and
  the caption leg), `00314` (the grouping that swallows a whole book).
