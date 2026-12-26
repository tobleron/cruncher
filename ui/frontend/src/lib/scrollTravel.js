/*
 * A driven scroll: one journey across the conversation, on the app's own clock.
 *
 * `behavior: 'smooth'` hands the trip to the browser, and its pacing is not a token.
 * Measured on the harness (24 messages, 4 615 px to the anchored block, Chromium on
 * macOS, 1280 × 900): the browser covers a quarter of the distance in **240 ms**, half
 * in **306 ms**, and settles at **1 100 ms** — about 4 px per millisecond whatever the
 * distance was, which is why a reader called it fast (task 00202).
 *
 * The app's curve does not make a journey slow: `--motion-ease`
 * (`cubic-bezier(0.22, 1, 0.36, 1)`) is steep at the start — measured on the same trip,
 * it takes **117 ms** to cover a quarter of the distance and **249 ms** for half — so a
 * trip on it launches like a jump and then creeps. Running it forwards *and* backwards
 * (the same relationship `depart` has to `appear`, in `styles/motion.css`) buys a gentle
 * start and a settle, but puts a 10 px/ms whoosh in the middle. A journey is what the
 * eye reads as slow when it moves at a **pace**, so this is one: one window height of
 * scroll per `--motion-scroll`, clamped between the app's appearance token and twice it.
 * 4 615 px therefore runs at 2.6 px/ms over 1 800 ms instead of 4 px/ms over 1 100 ms.
 *
 * Reduced motion lands on the same position with no travel (`lib/motion.js`), which is
 * what §2 asks of every surface on the signature. One trip at a time: a second reveal
 * supersedes the first, and a gesture the reader makes themselves (wheel, touch, a key
 * on the scroll pane) cancels it — the reader wins over the app's journey.
 */

import { reducedMotion } from './motion.js'

// The trip is floored at `--motion-enter` and capped at twice `--motion-scroll`: a
// journey that short is a jump, and a six-screen journey must not become a six-second wait.
const CAP_FACTORS = 2

let running = null // { node, stop }

const now = () => (typeof performance === 'object' && performance.now ? performance.now() : Date.now())

function tokenMs(name, fallback) {
  if (typeof getComputedStyle !== 'function') return fallback
  const raw = getComputedStyle(document.documentElement).getPropertyValue(name).trim()
  const ms = parseFloat(raw)
  return Number.isFinite(ms) && ms > 0 ? ms : fallback
}

/* The duration a trip of `distance` px over a pane `height` px tall takes, in ms. The
   rate is the pane's own height, so the pace is the same at every viewport: one window
   height of travel per `--motion-scroll`. */
function travelMs(distance, height) {
  const scroll = tokenMs('--motion-scroll', 900)
  const enter = tokenMs('--motion-enter', 180)
  if (!(height > 0) || !(distance > 0)) return enter
  const paced = (distance / height) * scroll
  return Math.min(Math.max(paced, enter), scroll * CAP_FACTORS)
}

/* Travel `node` to `top`. Returns the duration in ms, or 0 when the arrival is
   immediate (reduced motion, no rAF, or already there). */
export function travelScroll(node, top) {
  if (!node) return 0
  stopTravel()
  const from = node.scrollTop
  const distance = top - from
  if (distance === 0) return 0

  if (reducedMotion() || typeof requestAnimationFrame !== 'function') {
    node.scrollTop = top
    return 0
  }

  const ms = travelMs(Math.abs(distance), node.clientHeight)
  const t0 = now()

  const trip = { node, stop: null, cancel: null }
  trip.stop = () => {
    if (running === trip) running = null
    node.removeEventListener('wheel', trip.cancel)
    node.removeEventListener('touchstart', trip.cancel)
    node.removeEventListener('keydown', trip.cancel)
  }
  trip.cancel = () => trip.stop()
  node.addEventListener('wheel', trip.cancel, { passive: true, once: true })
  node.addEventListener('touchstart', trip.cancel, { passive: true, once: true })
  node.addEventListener('keydown', trip.cancel, { once: true })

  running = trip
  const frame = () => {
    if (running !== trip) return // superseded by another trip, or taken over by the reader
    const t = Math.min(1, (now() - t0) / ms)
    node.scrollTop = from + distance * t
    if (t < 1) requestAnimationFrame(frame)
    else trip.stop()
  }
  requestAnimationFrame(frame)
  return ms
}

// Cancel whatever trip is running — a new reveal, a new pane, a gesture.
function stopTravel() {
  if (running) running.stop()
}