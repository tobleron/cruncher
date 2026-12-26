# Pair-figure candidates

Study material for **tasks `00227` and `00228`** — the reader's unfinished half of *"we need 1 icon for pair, BUT
we need more polished icons representing in a more professional way"*, and the request that moved the two visual
entries onto the mode axis. The figures live in `ui/frontend/src/lib/pairmarks.js`: **one glyph per pair, keyed by
the mode** (task `00198`, route A), drawn at **64 × 64** in `components/ModeDialog.svelte`.

Because the glyph is keyed by the **mode**, a replacement set needs **one animal per mode**, not thirty-six — four
animals while the modes were four, five since task `00228`. That is what these sheets compare.

## What is here

| file | what it is |
|---|---|
| `sheet.png` | every candidate at **30 px** and **64 px** — the two sizes the UI actually uses — on the app's own `light` and `dark` palettes, one block per meaning, the shipped glyph outlined |
| `zoom.png` | the **decisive** row enlarged: six birds of prey at **128 / 64 / 30 px**, so the recorded defect can be judged rather than guessed at |
| `dialog-<mode>.png` | the answer-settings dialog with each of the four modes on it, in situ, at 3× device scale |
| `metrics.json` | the measurements behind the sheet: grid, stroke width, caps/joins, fills, licence, relative stroke, and the inked area of every glyph (`getBBox()` against the 24-unit viewBox) |

The palette tokens are read off the live page (`--surface-page`, `--fg-default`) rather than hand-mixed, so the
sheet is drawn in colours the app really has (`docs/UI_Preferences.md` §7).

## What the measurements say

- **The shipped `eagle` reads as a garment.** At 128 px it is a T-shirt with sleeves — the defect `00173` recorded,
  confirmed at every size.
- **`falcon-perch` reads as a bird** at 128, 64 and 30 px, in the same pack, the same stroke and the same licence,
  so it is the one candidate that fixes the defect without changing the pack. It is the **smaller** drawing: inked
  area **0.419** of the grid against `eagle`'s **0.578**.
- **Every other set is heavier.** Relative stroke ÷ grid: Iconoven **0.0625**, iconaut **0.073** (1.75 / 24),
  coolicons / lucide / tabler / IconPark outline **0.083** (2 / 24, and 4 / 48 — the same drawing at a different
  grid). "More polished" therefore cannot mean heavier.
- **Licences.** iconoven, coolicons, iconaut, tabler: MIT. lucide: ISC. IconPark outline: Apache 2.0. `solar` was
  dropped earlier on licence (CC BY 4.0 obliges attribution).

## The fifth glyph — task `00228`

The Visual entry moved from the **length** axis onto the **mode** axis (*"combined into a single option and moved
to 'Mode' rather than length"*), so the mode table carries **five** animals and the pair grid is **5 × 7**.

| file | what it is |
|---|---|
| `visual-glyph-candidates.png` | twelve candidates beside the four shipped glyphs, at **128 / 64 / 30 px**, on the app's own light (`#f6f6f7` on `#0a0a0b`) and dark (`#0c0c0e` on `#f4f4f5`) tokens |
| `visual-metrics.json` | the measurements behind it: stroke widths, caps/joins, fills, relative stroke, and the inked area of every glyph against the 24-unit grid (`getBBox()`) |
| `dialog-visual.png` | the answer-settings dialog with **Visual** applied, in situ, at 3× device scale — one `<svg>` at 64 × 64, caption `Visual · Neutral`, five modes and seven lengths on the pickers |

**The bee is installed** for the visual mode, chosen by character the way the other four were: it builds the answer
as a laid-out structure, cells beside cells. Measured against the same sheet — inked area **0.479** of the grid,
inside the installed range **0.419** (`falcon-perch`) to **0.529** (`crow`), and the pack's own relative stroke
**0.0625** (1.5 ÷ 24), so it does not read heavier than what is already there. The runner-up was the **spider**
(0.5 inked): legible at every size, and its web is drawn geometry — it lost on tone, because the set's animals
carry a character and a spider reads as a pest rather than as a maker. **Butterfly** (0.49) was third and reads as
a decoration. The rest were dropped on reading: `peacock` (0.581) is a spray of feathers rather than an animal,
`octopus` and `chameleon` smear at 30 px, `starfish` reads as a star, `coral` as a plant.

## What is still owed

The reader's verdict on the first sheet — whether the four installed glyphs stand, or a set replaces them. `00227`
is filed in `03_Postponed/` for that, with the falcon swap already landed. The fifth glyph is installed and needs
no verdict unless the reader would rather have the spider.