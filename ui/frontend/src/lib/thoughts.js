// Task 00144: the local stand-in for an LLM thought-bubble title.
//
// `POST /api/title` labels a reasoning chunk; when it fails twice the bubble still
// needs a name, so one is derived from the chunk's own opening words. That keeps a
// bubble specific instead of leaving the generic placeholder for its whole life.
// Task 00194: the ceiling the *LLM* path is held to as well, measured rather than chosen.
//
// The bar's title column is 116 px at the compact width (181 px of stack in `split`,
// 249 px in `even`) at 12.5 px / weight 550. A label that fits on one row there is
// **~19 characters**; the shortest stored label is 9 and the longest is 53, so the
// stored labels are two to three rows at that width — which is the crop the reader saw.
//
// The ceiling is therefore the local stand-in's own (`MAX_CHARS`), and a label past it
// is truncated on a word boundary rather than cropped mid-word. The row still grows: the
// ceiling bounds what arrives, not how tall the row becomes.
const MAX_WORDS = 7
export const MAX_CHARS = 56

// Enforce the contract on the way in. `requestTitle` returns whatever the model sends;
// this is the bound the fallback already applied, so both paths are graded the same.
export function capTitle(title) {
  const clean = String(title || '').replace(/\s+/g, ' ').trim()
  if (!clean) return ''
  let base = clean
  const words = clean.split(' ')
  if (words.length > MAX_WORDS) base = words.slice(0, MAX_WORDS).join(' ')
  if (base.length > MAX_CHARS) {
    base = `${base.slice(0, MAX_CHARS - 1).replace(/[\s,;:—-]+$/, '')}…`
  }
  return base
}

export function localTitle(text) {
  const clean = String(text || '')
    .replace(/```[\s\S]*?```/g, ' ') // fenced reasoning
    .replace(/[#>*_`>|]/g, ' ')      // markdown furniture
    .replace(/\s+/g, ' ')
    .trim()
  if (!clean) return 'Reasoning'

  // Prefer a complete opening sentence when it is short enough to be a title;
  // otherwise take the first few words.
  const sentence = clean.split(/(?<=[.!?])\s+/)[0] || ''
  const short = sentence.split(' ').length <= MAX_WORDS ? sentence : ''
  let base = short || clean.split(' ').slice(0, MAX_WORDS).join(' ')

  if (base.length > MAX_CHARS) {
    base = `${base.slice(0, MAX_CHARS - 1).replace(/[\s,;:—-]+$/, '')}…`
  }
  return base.charAt(0).toUpperCase() + base.slice(1)
}