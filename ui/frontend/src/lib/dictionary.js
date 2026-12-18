/**
 * What a double-clicked word becomes, and what a lookup earns (task 00313).
 *
 * Pure helpers for the dictionary popup in `ChatPane`: the word the selection
 * carries, the pronunciation as the popup shows it, and the sentence a miss
 * or an unbound dictionary is answered with. The lookup itself — folding,
 * indexing, the bound file — is the server's (`ui/src/dictionary.rs`); these
 * functions only shape what crosses the wire, so they are testable in node
 * without a browser or a server.
 */

/**
 * The word in a selection: the first letter run, with an internal apostrophe
 * or hyphen kept (`don't`, `state-of-the-art` stay one word). An empty or
 * symbol-only selection carries no word and earns no popup.
 * @param {string} text
 * @returns {string}
 */
export function wordFromSelection(text) {
  const found = (text || '').match(/[\p{L}\p{M}\p{N}]+(?:['’\-][\p{L}\p{M}\p{N}]+)*/u)
  return found ? found[0] : ''
}

/**
 * The pronunciation line: `BrE /rʌn/ · NAmE /rʌn/` from the source's
 * `{BrE, NAmE}` object, whichever labels it actually carries.
 * @param {Record<string, string> | null | undefined} pronunciation
 * @returns {string}
 */
export function pronunciationText(pronunciation) {
  if (!pronunciation || typeof pronunciation !== 'object') return ''
  return Object.entries(pronunciation)
    .filter(([, value]) => typeof value === 'string' && value)
    .map(([label, value]) => `${label} /${value}/`)
    .join(' · ')
}

/**
 * What the popup says when there is no entry to show: the server's own
 * sentence for a miss or an unbound dictionary, and a plain statement when
 * the server did not answer at all. A hit earns `''` — the entry renders.
 * @param {{found?: boolean, error?: string} | null | undefined} payload
 * @returns {string}
 */
export function lookupText(payload) {
  if (!payload) return 'The dictionary did not answer.'
  if (payload.found) return ''
  return payload.error || 'Not in the dictionary.'
}
