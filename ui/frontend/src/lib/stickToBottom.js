/*
 * Stick-to-bottom scrolling for the chat column.
 *
 * Streaming appends content many times a second; forcing the view to the bottom on
 * every chunk yanks the reader back down the moment they scroll up (task 0137). The
 * view stays pinned only while the reader is at the bottom: a scroll event decides
 * that, and growth in between scroll events keeps following — so scrolling up
 * detaches, and scrolling back down re-attaches.
 *
 * Both App.svelte (owns the turn lifecycle) and ChatPane.svelte (owns the DOM and
 * the message-list growth) scroll this one element, so the rule lives here once.
 */

import { travelScroll } from './scrollTravel.js'

// Slack for "still at the bottom": two lines. Growth never detaches the reader —
// the follower pins every frame while pinned — so this only decides pin/unpin at
// scroll time, and a deliberate scroll-up gesture must read as detached.
const STICK_PX = 40

let el = null
let stick = true
const bound = new WeakSet()

function target() {
  const node = document.querySelector('.chat-scroll')
  if (node !== el) {
    el = node
    stick = true // a fresh pane starts pinned
  }
  return el
}

function atBottom(node) {
  return node.scrollHeight - node.scrollTop - node.clientHeight <= STICK_PX
}

// Follow the newest content — but only while the reader is pinned to the bottom.
export function scrollChatToBottom() {
  const node = target()
  if (!node) return
  if (!bound.has(node)) {
    bound.add(node)
    node.addEventListener('scroll', () => {
      stick = atBottom(node)
    }, { passive: true })
  }
  if (stick) node.scrollTop = node.scrollHeight
}

// Re-pin explicitly: a sent prompt, a new chat, a conversation switch. The reader
// expects to be looking at what they just did, whatever they had scrolled to.
export function reanchorChat() {
  const node = target()
  if (!node) return
  stick = true
  node.scrollTop = node.scrollHeight
}

// Task 00183: bring one block of one message into view, and **unpin**.
//
// The follower and the reveal are two different intents on one element: the follower
// keeps the reader at the newest content, the reveal puts them at an older place they
// named. Landing there while `stick` stayed true would be yanked straight back down on
// the next chunk, so the reveal takes the pin off — and the reader who scrolls back to
// the bottom re-attaches through the same `scroll` listener as before.
//
// The scroll itself is a journey, not an appearance, so it is driven on the app's own
// clock (`lib/scrollTravel.js`): one window height of travel per `--motion-scroll`, on a
// stated pace rather than the browser's. Reduced motion lands on the same position with
// no travel (`lib/motion.js`).
export function revealBlock(messageIndex, blockIndex) {
  const node = target()
  if (!node) return false
  const row = node.querySelector(`[data-block-key="${messageIndex}:${blockIndex}"]`)
  if (!row) return false

  stick = false
  // Align to the block's own top, inside the column's 28px of padding, so the first
  // line lands where the reader can read it rather than against the edge.
  const top = row.getBoundingClientRect().top - node.getBoundingClientRect().top + node.scrollTop - 28
  const max = node.scrollHeight - node.clientHeight
  const to = Math.max(0, Math.min(max, top))
  if (to === node.scrollTop) return true // already there — no scroll, no animation

  travelScroll(node, to)
  return true
}