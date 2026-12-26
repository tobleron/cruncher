# More polished pair figures — priced, waiting on the reader's eye

**Priority:** 00227
**Status:** POSTPONED — steps 1–3 are done and the sheet is in the tree at `docs/figures/pair-candidates/`; the one high-confidence fix (the falcon) is landed. What remains is the reader's verdict on the sheet, which is the precondition this file was filed for
**Stage:** editorial
**Created:** 2026-12-13
**Owner:** Agent — precondition is the reader looking at a comparison sheet

## Summary

`00198` settled the count and the route: **one `<svg>` per pair, keyed by the mode** (`00184`, route A).
The reader's second half still owes a verdict on *finish* — *"we need 1 icon for pair, BUT we need
more polished icons representing in a more professional way"* — and that verdict can only be given on
screen. This task is the priced version of it.

## Goal

Turn "polished" into measurements, render the candidates at the sizes the UI actually uses, and let the
reader choose — or confirm the installed four.

## Context

The figure today (`ui/frontend/src/lib/pairmarks.js`): four Iconoven animals on a 24 × 24 stroke grid,
**4** glyphs for **36** pairs, rendered **64 × 64** in `components/ModeDialog.svelte` and labelled by
`.pair-caption`, which names *mode · length* on all 36. `fixedColours: 0`, contrast **4.34 – 19.79**
over 24 palettes, `espresso` the only one under AA (`00184`).

**The one concrete defect on record:** `00173` observed that the `eagle` glyph *reads as a garment at
64 px* rather than as a bird of prey — the weakest of the four, and the only glyph any measurement
has actually complained about. A "more polished" set has to beat that, not just look newer.

**What the three routes cost** (from `00198`, re-derived so this task does not re-open the decision):

| route | what it is | cost |
|---|---|---|
| **D** — a better-drawn second pack | keep one `<svg>` per pair, source the glyphs elsewhere | one licence to record; a search for four *meanings* (the figure is keyed by mode, so it needs **4** glyphs, not 36); a bundle rebuild — the comparable swap in `00173` cost **+13 562** raw / **+4 669** gzip bytes for **13** bodies |
| **E** — composites from the installed pack | one `<svg>` whose body holds the animal and a length badge | nothing drawn, so §6 survives; **36** composites or a smaller fused set; reads as two pictures in one frame, which the reader asked to be rid of |
| **F** — a drawn set | stroke glyphs in the pack's line quality | 36 (or 4 + a badge); the largest break of `UI_Preferences.md` §6 and the most work |

**Note the asymmetry that prices D down:** because route A keys the glyph by **mode**, a new pack needs
**four** animals, not 36 pair glyphs. `00198`'s route table prices 36; the shipped figure needs 4. That
makes D the cheapest of the three and the one worth searching.

## Steps

1. **Make "polished" checkable before drawing anything.** Four properties, each with a measurement:
   - stroke weight against the app's own glyphs — the pack is **1.5** on the 24-unit grid, the drawn
     reasoning bulb is **1.6**;
   - one corner treatment across the whole set (`stroke-linejoin` / `linecap`);
   - one optical size — the glyph's inked area within the 24 × 24 grid, so no animal reads smaller;
   - nothing that reads as a different object at **30 px** (the size the tool rail uses) and **64 px**
     (the size the figure uses).
2. **Search for four animals only.** Iconify's own search (as `00173` did) for owl / bird-of-prey /
   corvid / hound-class coverage in MIT or ISC sets, then render the finalists side by side.
3. **Render the sheet** — every finalist at **30 px** and **64 px**, light and dark, next to the four
   installed ones, exactly as `00173` did (`/tmp/dc_icons_compare.png`). Present it; let the reader pick.
4. **If a set replaces Iconoven:** update `ui/frontend/LICENCES.md`, `ui/README.md`, and the four
   imports in `pairmarks.js`; re-measure `svgCount === 1` for all 36 pairs, `fixedColours: 0`
   (comparing each shape against its own `<svg>`'s `color`, not against the string `currentColor` —
   `00184`'s probe bug), and the contrast sweep over the 24 palettes with the sub-AA set named.
5. **Record the outcome** in `UI_Preferences.md` §6 — and amend the *One glyph per pair, keyed by the
   mode* wording `00198` proposed if the route changes.

## Verification

- The four properties in step 1 have a measurement each, before any glyph is chosen.
- The sheet exists at both sizes on a light and a dark palette, with the installed four in it for
  comparison.
- Whichever set lands: one `<svg>` per pair for all 36, `fixedColours: 0`, contrast over 24 palettes
  with the sub-AA set named, and the licence recorded.

## Notes

- **Precondition:** the reader has looked at the comparison sheet. It is filed in `00_Pending/` rather
  than `03_Postponed/` because the queue is not blocked on it — `00184` ships and every criterion it set
  passes — but it should move to `03_Postponed/` with POSTPONED noted if the turn that reaches it has
  nothing to compare on screen yet.
- Filed by `00198` on 2026-12-13 so the reader's unfinished half is not buried in a completion note.
- Related: `00173` (the pack and its measurements), `00184` (one glyph per pair), `00168` (the figure
  exists to carry the mode's character), `UI_Preferences.md` §6.
- `00226`'s axis revision is the *other* half of the reader's sentence and is independent of the glyphs:
  a three-axis composer still draws one glyph per pair, keyed by stance.
## Completion (partial) — 2026-12-13

Steps 1, 2 and 3 are done; the sheet is in the tree so the reader can give the verdict later.

### Step 1 — "polished", made checkable before drawing anything

Every candidate's own data file was read, not eyeballed (`/tmp/dc_227/data/metrics.json`, copied to
`docs/figures/pair-candidates/metrics.json`):

| set | licence | grid | stroke | caps / joins | relative (stroke ÷ grid) |
|---|---|---|---|---|---|
| **iconoven** (shipped) | MIT | 24 | **1.5** (+2 on pupils) | round / round | **0.0625** |
| iconaut | MIT | 24 | 1.75 | round / round | 0.073 |
| coolicons | MIT | 24 | 2 | round / round | 0.083 |
| lucide | ISC | 24 | 2 | round / round | 0.083 |
| tabler | MIT | 24 | 2 | round / round | 0.083 |
| IconPark outline | Apache 2.0 | **48** | **4** | round / round | 0.083 |

Two of the four properties are therefore settled by measurement: **one corner treatment across every set**
(round / round, no exception), and **the installed pack is the lightest by relative stroke** — so "more polished"
cannot mean heavier. Optical size is measured by `getBBox()` against the 24-unit viewBox: `falcon-perch` **0.419**,
`eagle` **0.578**, `owl` **0.441**, `crow` **0.529**, `dog` **0.506**. The fourth property — nothing that reads as a
different object — is the reader's eye, and the sheet is the instrument for it.

### Step 2 — four animals, searched in MIT/ISC sets

201 permissively-licensed prefixes were searched across thirteen queries (owl, hawk, falcon, eagle, bird-of-prey,
bird, crow, raven, corvid, dog, hound, wolf, fox). Coverage: **coolicons** is the deepest (owl, owl-head, eagle,
bird, crane, parrot, penguin, kite, duck, dog, fox, wolf, each with `-round` / `-sharp` / `-bulk` variants);
**iconaut** has owl, bird, dog, duck, penguin; **IconPark outline** has owl, eagle, bird, dog; **lucide** and
**tabler** have bird and dog only. No MIT/ISC set has a **crow** — the corvid meaning stays with the installed
glyph or moves to a bird of another kind.

### Step 3 — the sheet, and what it shows

`docs/figures/pair-candidates/`: `sheet.png` (every candidate at 30 px and 64 px, both palettes, one block per
meaning), `zoom.png` (six birds of prey at 128 / 64 / 30 px), `dialog-<mode>.png` (the four modes in situ at 3×),
`metrics.json`, and a `README.md` naming what each file is.

**The recorded defect is confirmed and fixed.** `iconoven:eagle` reads as a **garment** at 128 px — a T-shirt with
sleeves — which is what `00173` recorded at 64 px. `iconoven:falcon-perch` reads as a bird at all three sizes, in
the same pack, the same stroke and the same licence, so **the stand-in is gone rather than replaced by another
bird**: `pairmarks.js` imports `falcon-perch` and the decisive mode is keyed `falcon`. The price is recorded with
it — the replacement is the *smaller* drawing (inked area 0.419 against 0.578).

### Verification of the part landed

Re-measured across all **36** pairs on the live page (`/tmp/dc_227/scripts/figure.mjs`):

- `svgCount === 1` for every pair — one `<svg>`, no second glyph. ✔
- `fixedColours: 0` — each shape compared against its **own** `<svg>`'s `color`, not against the string
  `currentColor` (`00184`'s probe bug). ✔
- Drawn at **64 × 64**, and **36 distinct captions** — the figure is not the only place either half is stated. ✔
- Contrast over all **24** palettes **6.61 – 17.38**, `belowAA: []`, dimmest `twilight`. ✔
- The bundle carries the four glyphs used and not the collection: `falcon-perch`'s path is in
  `ui/static/assets/index-aKhhBZCF.js` and `eagle`'s is not. ✔
- `errors: []`. ✔

Recorded in `UI_Preferences.md` §6.

### What is left, and why it is postponed

The reader's verdict on the sheet: whether the four installed glyphs stand, or a set replaces them (route D, which
needs **four** animals and one licence to record). Precondition met when the reader has looked at
`docs/figures/pair-candidates/sheet.png` and `zoom.png`; return this file to `00_Pending/` with the verdict.
