// Task 00147: the arithmetic behind the theme panel's darkness slider.
//
// A palette's own tokens are read off `<html>` after the palette has been applied,
// its surfaces scaled toward black by the slider's level, and the result written
// back as inline custom properties. The same math runs over every palette, so
// "darker" means the same thing wherever the reader is — no palette needs a
// hand-tuned dark variant.
//
// Three rules keep it honest:
//
//   * `clearDarkness()` runs before the read, so applying twice never compounds —
//     the values read back are always the palette's own.
//   * level 0 writes nothing at all, which hands the palette back to `themes.css`.
//   * the requested amount is backed off until every pair that carries text still
//     clears WCAG AA (4.5:1). Text is re-solved per pair — walked toward black, then
//     toward white, smallest step first — so the palette keeps its own hierarchy as
//     long as it can and only changes colour when the surfaces leave it behind. The
//     caller is told how far the palette actually went.

const SURFACE_TOKENS = [
  '--surface-page',
  '--surface-raised',
  '--surface-muted',
  '--surface-code',
  '--surface-selected',
]
const LINE_TOKEN = '--line-focus' // decoration, not text
const SURFACE_MAX = 0.55 // the page loses at most 55% of its lightness at the top
const LINE_MAX = 0.25

const AA = 4.5
// [text token, the surfaces it has to stay readable on]
const TEXT_PAIRS = [
  ['--fg-default', ['--surface-raised', '--surface-page']],
  ['--fg-muted', ['--surface-raised', '--surface-muted']],
  ['--fg-on-action', ['--action-primary']],
]

const WRITTEN = [...SURFACE_TOKENS, LINE_TOKEN, ...TEXT_PAIRS.map(([t]) => t)]

function parseHex(value) {
  const s = String(value || '').trim()
  const m = /^#([\da-f]{3}|[\da-f]{6})$/i.exec(s)
  if (!m) return null
  const h = m[1].length === 3 ? m[1].replace(/./g, (c) => c + c) : m[1]
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16))
}

function toHex(rgb) {
  return `#${rgb.map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')).join('')}`
}

function darken(rgb, amount) {
  return rgb.map((v) => v * (1 - amount))
}

function luminance(rgb) {
  const [r, g, b] = rgb.map((v) => {
    const c = v / 255
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

export function contrast(a, b) {
  if (!a || !b) return Infinity
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p)
  return (x + 0.05) / (y + 0.05)
}

function clearDarkness(el) {
  for (const n of [...WRITTEN, '--surface-glass']) el.style.removeProperty(n)
}

// The least change to `base` that keeps it readable on every background: the colour
// itself if it already is, otherwise the shortest walk toward black, then white.
// Returns null when no step clears AA.
function solveText(base, backgrounds) {
  const readable = (c) => backgrounds.every((b) => contrast(c, b) >= AA)
  if (readable(base)) return base
  for (let step = 1; step <= 20; step++) {
    const f = step / 20
    const darker = base.map((v) => v * (1 - f))
    if (readable(darker)) return darker
    const lighter = base.map((v) => 255 - (255 - v) * f)
    if (readable(lighter)) return lighter
  }
  return null
}

// `level` is 0..1. Returns how far the palette actually went, so the UI can say so
// when a palette's own readability sets a lower ceiling.
export function applyDarkness(el, level) {
  clearDarkness(el)
  const t = Math.max(0, Math.min(1, Number(level) || 0))
  if (!t) return { applied: 0, limited: false }

  const cs = getComputedStyle(el)
  const base = {}
  for (const n of WRITTEN) {
    const c = parseHex(cs.getPropertyValue(n).trim())
    if (c) base[n] = c
  }

  const scaled = (amount) => {
    const out = {}
    for (const n of SURFACE_TOKENS) if (base[n]) out[n] = darken(base[n], SURFACE_MAX * amount)
    if (base[LINE_TOKEN]) out[LINE_TOKEN] = darken(base[LINE_TOKEN], LINE_MAX * amount)
    for (const [token, bgs] of TEXT_PAIRS) {
      if (!base[token]) continue
      const resolved = solveText(base[token], bgs.map((b) => out[b] || base[b]))
      if (!resolved) return null
      out[token] = resolved
    }
    return out
  }

  // Back off in twentieths until the whole palette is readable at that amount.
  let amount = t
  for (let step = 0; step < 20 && !scaled(amount); step++) amount = Math.max(0, amount - t / 20)
  const map = amount > 0 ? scaled(amount) : null
  if (!map) {
    clearDarkness(el)
    return { applied: 0, limited: true }
  }

  for (const [n, c] of Object.entries(map)) {
    // only write what actually moved, so an untouched token stays in the stylesheet
    const own = base[n]
    if (own && own.every((v, i) => Math.abs(v - c[i]) < 0.5)) continue
    el.style.setProperty(n, toHex(c))
  }
  // the frosted sidebar is an rgba of the panel colour, so it follows the panel
  const raised = map['--surface-raised']
  if (raised && (!base['--surface-raised'] || base['--surface-raised'].some((v, i) => Math.abs(v - raised[i]) > 0.5))) {
    el.style.setProperty('--surface-glass', `rgba(${raised.map((v) => Math.round(v)).join(', ')}, 0.78)`)
  }
  return { applied: amount, limited: amount < t - 1e-6 }
}
// ---- the levels as stored data (task 00233) ----
//
// The slider is per palette: choosing another palette shows *that* palette's level, and a level
// tuned for a palette survives restarts. `level` is what the reader asked for; `applied` is how
// far the palette's own readability let it go, so a palette that cannot be darkened as far as
// asked says so instead of lying. Both live in `localStorage` as percentages, which is why the
// read, the write and the seed are all here rather than in the component that draws the slider.

/** A slider position, bounded to 0–100 and rounded. */
export function clampPercent(v) {
  return Math.max(0, Math.min(100, Math.round(Number(v) || 0)))
}

// An earlier run stored a bare number per palette, which is still a valid level.
function normaliseLevels(parsed) {
  return Object.fromEntries(
    Object.entries(parsed).map(([id, v]) => [
      id,
      { level: clampPercent(typeof v === 'number' ? v : v && v.level),
        applied: clampPercent(typeof v === 'number' ? v : v && v.applied) },
    ])
  )
}

/** The stored levels, or `{}` when nothing is stored or the slot is not JSON. */
export function readStoredLevels() {
  try {
    const parsed = JSON.parse(localStorage.themeDarkness || '{}')
    return parsed && typeof parsed === 'object' ? normaliseLevels(parsed) : {}
  } catch {
    return {}
  }
}

/** The stored levels written back, so a tuned palette survives a restart. */
export function writeStoredLevels(levels) {
  localStorage.themeDarkness = JSON.stringify(levels)
}

/** One palette's entry, normalised: an absent palette is level 0. */
export function levelEntry(levels, id) {
  const entry = levels && levels[id]
  if (typeof entry === 'number') return { level: entry, applied: entry }
  return { level: (entry && entry.level) || 0, applied: (entry && entry.applied) || 0 }
}

/** `applyDarkness`'s `level` is 0–1; the store keeps percentages. */
export function levelOf(levels, id) {
  return levelEntry(levels, id).level / 100
}
