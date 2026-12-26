// The right-hand geometry the reader picks in the UI options dialog (task 00172).
//
// Keyed and fallen-back the same way as `prompts.js`: an unknown id resolves to the
// default, so a stale `localStorage` value cannot leave the layout unstyled.
//
// **A mode is a measurement, not an intention** (`docs/UI_Preferences.md` §4). Each entry carries
// the pair fraction and the grid tracks that produce it, and the numbers below are the ones
// measured at 1280 × 900 — the pair is 45% of the window with `--edge-inset` (10 px) of
// padding on each side and a 10 px gap, so at 1280 the two tracks are 546 px to divide.
//
//   split        45%      5fr 3fr   →  341 / 205      (today's arrangement, the default)
//   even         45%      1fr 1fr   →  273 / 273
//   notesNarrow  16.875% + 8.75px   →  one bar at 205
//   notesWide    22.5%   + 5px      →  one bar at 273
//
// The last two are `calc()` expressions rather than percentages so the bar keeps the width
// it had in the split modes **at every viewport**, not only at 1280: the pair's padding is a
// fixed 10 px, so a bare percentage would hand the bar a different width on a narrow screen.
// `0.16875W + 8.75` is `3/8` of the divided tracks plus the padding the pair no longer shares.

export const DEFAULT_UI_MODE = 'split'

export const UI_MODES = [
  {
    id: 'split',
    label: 'Split 5 : 3',
    desc: 'Study Notes wide, jobs bar narrow — the arrangement today.',
  },
  {
    id: 'even',
    label: 'Even split',
    desc: 'Both side bars take the same width.',
  },
  {
    id: 'notesNarrow',
    label: 'Notes off · narrow',
    desc: 'Notes hidden; the chat runs to a compact jobs bar.',
  },
  {
    id: 'notesWide',
    label: 'Notes off · wide',
    desc: 'Notes hidden; the jobs bar keeps the even-split width.',
  },
]

// A mode that hides the Study Notes bar. The notes themselves are untouched — §5 keeps them
// in `ui/data/study_notes.json` through the relay — so the bar is hidden, not deleted.
export function notesVisible(id) {
  return id !== 'notesNarrow' && id !== 'notesWide'
}

export function uiModeOf(id) {
  return UI_MODES.find((m) => m.id === id) || UI_MODES.find((m) => m.id === DEFAULT_UI_MODE)
}