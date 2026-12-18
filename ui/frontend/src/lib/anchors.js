// Task 00183: where a study note's anchor points, and whether that place is on screen.
//
// The anchor is stored by `App.svelte` (`takeNote`) as
// `{ conversation, message, block, quote }`, and every archived note in
// `ui/data/study_notes.json` carries that shape — so no migration is needed, only a
// rule about what a click on a note may do with it.
//
// **The rule, and why.** The reader's words allow two readings — "scrolls to that area
// in the chat window" means either *switch to the conversation first* or *say why it
// cannot*. Switching a tab is the bigger action, and the tab strip is a window of at
// most `ceiling` conversations (task 0140: opening a conversation moves it to the end
// of the order, so the oldest open tab falls out). An anchor whose conversation is no
// longer on the strip therefore cannot be scrolled to, and saying so is honest where
// reopening a closed conversation would be a guess.

/**
 * Resolve an anchor against the conversations currently on the strip.
 *
 * @param {object|null} anchor  `{ conversation, message, block, quote }`
 * @param {object}      active  the conversation on screen, or null
 * @param {string[]}    visible the ids on the strip (task 0140's window)
 * @returns {{ state: 'reachable'|'foreign'|'missing', conversation: string|null,
 *             message: number|null, block: number|null, reason: string }}
 *
 * `reachable` — the anchor's conversation is the one on screen; the click scrolls.
 * `foreign`   — it belongs to another conversation that is still on the strip; the
 *               click may switch to it first, which is the reader's own words.
 * `missing`   — no conversation, or one that has fallen out of the window; the click
 *               reports it rather than pretending to scroll.
 */
export function resolveAnchor(anchor, active, visible) {
  if (!anchor || !anchor.conversation) {
    return { state: 'missing', conversation: null, message: null, block: null,
             reason: 'this note has no attached passage' }
  }
  const id = anchor.conversation
  if (active && active.id === id) {
    return { state: 'reachable', conversation: id,
             message: anchor.message ?? null, block: anchor.block ?? null, reason: '' }
  }
  if ((visible || []).includes(id)) {
    return { state: 'foreign', conversation: id,
             message: anchor.message ?? null, block: anchor.block ?? null, reason: '' }
  }
  return { state: 'missing', conversation: id,
           message: anchor.message ?? null, block: anchor.block ?? null,
           reason: 'that conversation is no longer on the tab strip' }
}