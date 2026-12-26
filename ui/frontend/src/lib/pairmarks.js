// The figure that stands for a mode × length combination (task 00168, replacing the
// ASCII glyphs of task 00164).
//
// **One glyph per combination** (task 00184). The pair used to draw two — an animal for the
// mode beside a mark for the length — and the reader asked for *"one icon not 2"*. Of the three
// routes the task set out, the one the installed pack can serve without drawing anything new is
// the animal alone: the animal carries the mode's character, which is what task 00168 exists to
// carry, and the length is read from the caption directly under the figure
// (`ModeDialog.svelte`, `pair-caption`, which names *mode · length*). Fusing the two into one
// drawn glyph would need a set of 36 and would break §6 of `docs/UI_Preferences.md` — every figure
// comes from a pack, nothing is hand-drawn — so the marks table came out with them.
//
// The pack is **Iconoven** (MIT, 18 236 icons), imported per icon from `@iconify-icons/*` so
// the bundle carries the four glyphs used here and not the collection. Every glyph is a
// 24 × 24 stroke drawing — `fill="none"`, `stroke="currentColor"` on the group, per-path
// `stroke-width` — so the figure inherits the palette's foreground and stays monochrome on all
// 24 palettes. The runner-up was **Coolicons** (MIT, 28 770), whose owl/dog/bird read heavier —
// measured for task `00227`: stroke **2** against this pack's **1.5**, i.e. relative stroke ÷ grid
// **0.083** against **0.0625**; `solar` was dropped on licence (CC BY 4.0, so attribution was obliged).
//
// The animals keep task 00168's character assignments. Two names moved because Iconoven has
// no raven or hound: **crow** for the raven (a corvid that takes a position), **dog** for the
// hound (nose to the ground, every claim trailed to its source).
//
// **The falcon is a falcon now** (task `00227`). It stood in for an **eagle** because this file's
// first reading of the pack said Iconoven had no falcon — and the sheet drawn for the task
// (`/tmp/dc_227/data/zoom.png`, every candidate at 128 / 64 / 30 px) shows the eagle reading as a
// **garment**: at 128 px it is a T-shirt with sleeves, which is what task 00173 recorded. The pack
// does have `falcon-perch`, a bird on a branch that reads as a bird at all three sizes, in the same
// stroke weight and the same licence, so the stand-in is gone rather than replaced by another
// bird. Measured against the same sheet: every other set is **heavier** than the installed one —
// relative stroke ÷ grid is **0.0625** here against **0.073** (iconaut), **0.083** (coolicons,
// lucide, tabler, IconPark outline) — so "more polished" cannot mean heavier, and the four glyphs
// stay in this pack.
//
// **The fifth glyph** (task 00228). The Visual entry moved from the length axis onto the
// mode axis, so the mode table carries five animals. The candidate sheet is
// `docs/figures/pair-candidates/visual-glyph-candidates.png`: twelve candidates beside the
// four shipped glyphs, at **128 / 64 / 30 px** on the app's own light (`#f6f6f7` on
// `#0a0a0b`) and dark (`#0c0c0e` on `#f4f4f5`) tokens, read off the live page rather than
// hand-mixed.
//
// **Bee**, chosen the way the other four were — by character. It builds the answer as a
// laid-out structure, cells beside cells, which is what the mode asks for. Measured against
// the same sheet: inked area **0.479** of the 24-unit grid, inside the installed range
// **0.419** (falcon-perch) to **0.529** (crow), and the pack's own relative stroke
// **0.0625**, so it does not read heavier than what is already there. The runner-up was the
// **spider** (0.5 inked) — it reads at every size and its web is drawn geometry, and it lost
// on tone: the set's animals carry a character, and a spider reads as a pest rather than as
// a maker. **Butterfly** (0.49) was third and reads as a decoration.
//
// The table is keyed the same way as `prompts.js` (`modeId`) and falls back the same way: an
// unknown id resolves to `neutral`.

import { LEVELS, modeOf, levelOf } from './prompts.js'

import owl from '@iconify-icons/iconoven/owl'
import falconPerch from '@iconify-icons/iconoven/falcon-perch'
import crow from '@iconify-icons/iconoven/crow'
import dog from '@iconify-icons/iconoven/dog'
import bee from '@iconify-icons/iconoven/bee'

// ---- the animals: one per mode ----
const ANIMALS = {
  // Neutral — the owl: watchful, measured, answers what is asked.
  neutral: { name: 'owl', icon: owl },
  // Decisive — the falcon: it commits to one line and takes it.
  decisive: { name: 'falcon', icon: falconPerch },
  // Argumentative — the crow: it takes a position, argues it, and answers the counter.
  argumentative: { name: 'crow', icon: crow },
  // Paranoid — the dog: nose to the ground, every claim trailed to its source.
  paranoid: { name: 'dog', icon: dog },
  // Visual — the bee (task 00228): it lays the answer out, structure beside structure.
  visual: { name: 'bee', icon: bee },
}

// ---- combinations that do not make sense ----
// A pair is disabled when the mode's promise and the length's promise cannot both hold.
// `isDisabled` drives the `disabled` attribute on both pickers, so the reader cannot land on
// one; the caption names the substitution when an already-applied pair becomes unavailable.
const DISABLED = [
  // "state its trade-offs in a line" against "answer in depth … cover the caveats"
  ['decisive', 'detailed'],
  // "evidence for every claim" against "prefer a sentence … over prose"
  ['paranoid', 'ultra'],
]

export function isDisabled(modeId, levelId) {
  const m = modeOf(modeId).id
  const l = levelOf(levelId).id
  return DISABLED.some(([a, b]) => a === m && b === l)
}

// The first length that works with a mode, used when an applied pair becomes unavailable.
export function firstLevelFor(modeId) {
  const m = modeOf(modeId).id
  const blocked = DISABLED.filter(([a]) => a === m).map(([, b]) => b)
  const first = LEVELS.find((l) => !blocked.includes(l.id))
  return first ? first.id : 'neutral'
}

/**
 * The one glyph that stands for this combination (task 00184).
 *
 * `levelId` is still taken because the pair is unavailable at some lengths, and that is
 * reported here — the glyph itself carries the mode only, with the length read from the
 * caption under it.
 *
 * @param {string} modeId
 * @param {string} levelId
 * @returns {{ animal: { name: string, icon: object }, unavailable: boolean }}
 */
export function figureFor(modeId, levelId) {
  const m = modeOf(modeId).id
  const l = levelOf(levelId).id
  return {
    animal: ANIMALS[m] || ANIMALS.neutral,
    unavailable: isDisabled(m, l),
  }
}

// ---- the ultra-concise line: what this pair produces ----
// One line, keyed by pair, falling back to the level's own line.
//
// The grid is **5 modes × 7 lengths** since task 00228, so the table holds **35** keys —
// one per pair — and every pair the pickers can reach has a line of its own.
const PAIR_LINES = {
  'neutral|neutral': 'As long as the question needs, stated plainly.',
  'decisive|neutral': 'One recommended course, its trade-offs named.',
  'argumentative|neutral': 'A defended position and the counter-argument.',
  'paranoid|neutral': 'Every claim backed; unknowns marked unknown.',
  'neutral|detailed': 'A full walk-through, structure and caveats included.',
  'decisive|detailed': 'A commitment worked through end to end.',
  'argumentative|detailed': 'A position argued in full, counter-argument answered.',
  'paranoid|detailed': 'A long answer where every claim carries its evidence.',
  'neutral|concise': 'Short and complete, no preamble, no recap.',
  'decisive|concise': 'The recommendation, in a few lines.',
  'argumentative|concise': 'The position and its defence, briefly.',
  'paranoid|concise': 'The answer, with its evidence named.',
  'neutral|ultra': 'A line where a line will do.',
  'decisive|ultra': 'One sentence: the course to take.',
  'argumentative|ultra': 'One sentence: the position held.',
  'paranoid|ultra': 'A term, a number, or "unknown".',
  'neutral|simplify': 'Plain words, one concrete example.',
  'decisive|simplify': 'The recommendation, in everyday words.',
  'argumentative|simplify': 'The position, argued plainly.',
  'paranoid|simplify': 'Plain words, each claim sourced.',
  'neutral|simplify-harder': 'No jargon left standing, one idea per sentence.',
  'decisive|simplify-harder': 'What to do, said so a newcomer can act.',
  'argumentative|simplify-harder': 'The position, in words a newcomer keeps.',
  'paranoid|simplify-harder': 'Plain words, nothing invented.',
  'neutral|casual': 'Conversational prose, no bullets or lists.',
  'decisive|casual': 'Conversational prose that commits.',
  'argumentative|casual': 'Conversational prose that argues.',
  'paranoid|casual': 'Conversational prose, every claim sourced.',
  'visual|neutral': 'The answer laid out so it can be seen.',
  'visual|detailed': 'A worked-out layout, every part labelled.',
  'visual|concise': 'The essentials, arranged to be seen.',
  'visual|ultra': 'One figure that carries the answer.',
  'visual|simplify': 'A plain layout a newcomer can follow.',
  'visual|simplify-harder': 'The idea laid out, nothing technical standing.',
  'visual|casual': 'A relaxed layout, still readable at a glance.',
}

export function descriptionFor(modeId, levelId) {
  const level = levelOf(levelId)
  const key = `${modeOf(modeId).id}|${level.id}`
  return PAIR_LINES[key] || PAIR_LINES[`neutral|${level.id}`] || PAIR_LINES['neutral|neutral']
}