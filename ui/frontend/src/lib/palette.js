// Task 00233: a palette landing on the document.
//
// `lib/themes.js` is the catalogue — ids, labels, swatches, and the fallback for an unknown id.
// This is the other half: what happens to `<html>` when one of those ids is chosen. Task 0142's two
// attributes and task 00147's darkness ride on it, and the browser chrome follows the page colour
// afterwards, so the order is part of the contract.
//
// One concern, and it is the document's: no state, no component, no request.

import { applyDarkness } from './darkness.js'

// The two built-ins carry no `data-theme`, so they land on the base tokens (`themes.css`).
const BUILT_IN = ['light', 'dark']

/** The palette a first visit gets: the stored one, else the system's own preference. */
export function preferredPalette() {
  return (
    localStorage.theme ||
    (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')
  )
}

/** Remember the choice, so it survives a restart — the route `chatMode` / `chatLevel` take. */
export const storePalette = (id) => {
  localStorage.theme = id
}

/**
 * Put one palette on the document: `.dark` turns the dark token set on, `data-theme` picks one of
 * the reader-friendly palettes, and a palette carries its own darkness level (task 00147) — an
 * untuned one is 0.
 *
 * @param {HTMLElement} el  `<html>`
 * @param {string}      id  a palette id from `lib/themes.js`
 * @param {number}      level  0–1, this palette's stored darkness
 */
export function applyPalette(el, id, level) {
  el.classList.toggle('dark', id !== 'light')
  if (BUILT_IN.includes(id)) el.removeAttribute('data-theme')
  else el.dataset.theme = id
  return applyDarkness(el, level)
}

/**
 * The browser chrome follows the page colour, so the token is read **after** the palette — and any
 * darkness level — has been applied.
 */
export function syncThemeColor() {
  const page = getComputedStyle(document.documentElement).getPropertyValue('--surface-page').trim()
  const meta = document.querySelector('meta[name="theme-color"]')
  if (meta && page) meta.setAttribute('content', page)
}