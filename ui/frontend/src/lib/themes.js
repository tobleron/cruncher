// Task 0142: the theme catalogue behind the menubar's palette dropdown.
//
// The colours themselves live in `themes.css` (one `[data-theme]` block per
// palette); this module is only the picker metadata — id, label and three swatch
// colours (page / text / action) — so the menu can offer the themes in a sensible
// order and preview them without knowing any hex values.
export const THEMES = [
  { id: 'light', label: 'Light — paper', swatch: ['#f6f6f7', '#0a0a0b', '#17171a'] },
  { id: 'dark', label: 'Dark — default', swatch: ['#0c0c0e', '#f4f4f5', '#e5e5e7'] },
  { id: 'gruvbox', label: 'Gruvbox Dark — warm earth', swatch: ['#282828', '#ebdbb2', '#fabd2f'] },
  { id: 'midnightYellow', label: 'Midnight Yellow — blue with soft yellow text', swatch: ['#0b1a2b', '#efe3a8', '#f0c674'] },
  { id: 'rosePine', label: 'Rosé Pine — dusty pink on plum', swatch: ['#191724', '#e0def4', '#ebbcba'] },
  { id: 'mauveViolet', label: 'Mauve Violet — violet', swatch: ['#171223', '#e7defb', '#b39ddb'] },
  { id: 'nord', label: 'Nord — arctic blue-grey', swatch: ['#242933', '#eceff4', '#88c0d0'] },
  { id: 'solarized', label: 'Solarized Dark — teal with cream text', swatch: ['#00212b', '#eee8d5', '#2aa198'] },
  { id: 'dracula', label: 'Dracula — purple on charcoal', swatch: ['#1f2029', '#f8f8f2', '#bd93f9'] },
  { id: 'oneDark', label: 'One Dark — Atom', swatch: ['#21252b', '#d7dae0', '#61afef'] },
  { id: 'githubDark', label: 'GitHub Dark — high contrast', swatch: ['#0d1117', '#e6edf3', '#58a6ff'] },
  { id: 'monokaiPro', label: 'Monokai Pro — warm black, amber', swatch: ['#1e1f29', '#ebeef7', '#ffd866'] },
  { id: 'ayuDark', label: 'Ayu Dark — near-black, amber accent', swatch: ['#0b0e14', '#e6e1cf', '#ffb454'] },
  { id: 'zenburn', label: 'Zenburn — grey-green, low glare', swatch: ['#3f3f3f', '#e6e6da', '#8fbf8f'] },
  { id: 'deepTeal', label: 'Deep Teal — green with cyan accent', swatch: ['#06231f', '#d8efe7', '#4fd1c5'] },
  { id: 'wine', label: 'Wine — burgundy with rose', swatch: ['#1b0f14', '#f4e2ea', '#e07a94'] },
  { id: 'carbon', label: 'Carbon — IBM dark', swatch: ['#161616', '#f4f4f4', '#78a9ff'] },
  // Task 00182: downloaded from the Base16 catalogue (MIT), each one mapped from
  // the scheme's own tokens by the formula in `emit_palettes.py` — see
  // `LICENCES.md` and the header of `themes.css`. The order is by what the set was
  // missing: a neutral grey, a warm charcoal, two cool surfaces, a deep navy, a
  // pure black, and the dimmest of the lot.
  { id: 'tomorrowNight', label: 'Tomorrow Night — neutral grey, blue accent', swatch: ['#1d1f21', '#c5c8c6', '#81a2be'] },
  { id: 'espresso', label: 'Espresso — warm charcoal, amber', swatch: ['#2d2d2d', '#cccccc', '#ffc66d'] },
  { id: 'material', label: 'Material — blue-grey surface, mint accent', swatch: ['#263238', '#eeffff', '#c3e88d'] },
  { id: 'rebecca', label: 'Rebecca — indigo page, mint accent', swatch: ['#292a44', '#f1eff8', '#6dfedf'] },
  { id: 'horizonDark', label: 'Horizon Dark — deep navy, peach accent', swatch: ['#1c1e26', '#cbced0', '#efaf8e'] },
  { id: 'blackMetal', label: 'Black Metal — pure black, iron grey', swatch: ['#000000', '#c1c1c1', '#888888'] },
  { id: 'twilight', label: 'Twilight — dim grey, pale gold', swatch: ['#1e1e1e', '#a7a7a7', '#f9ee98'] },
]

// An unknown id (a stale localStorage value, say) falls back to the default dark
// palette rather than rendering unstyled.
export function themeOf(id) {
  return THEMES.find((t) => t.id === id) || THEMES[1]
}