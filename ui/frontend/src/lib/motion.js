// The app's one motion signature (task 00164).
//
// Every surface that appears, leaves or expands uses the *same* curve and the *same*
// two durations, so the app moves with one recognisable rhythm instead of a pile of
// per-component easings. The three numbers are written once, in `:root`
// (`styles/base.css:122-124`), and the tokens are the signature — not this module. Task
// `00232` took out the constants that named them (`EASE`, `DUR_ENTER`, `DUR_EXIT`): each
// occurred once in the whole tree, its own declaration, and nothing imported them.
//
// Two things deliberately keep their own rhythm and are NOT part of the signature:
// the caret blink and the reasoning bulb pulse — they are signals ("live", "waiting"),
// not transitions between states.
// The pair, resolved from the live token set. Every animated surface in the app is a
// **CSS animation or transition** that names these tokens (`styles/*.css`), so nothing
// here is consumed by a component: the signature is written once, in the stylesheet,
// and this module is what documents it. Read at call time, not at import — the tokens
// can be swapped by a palette while the page is open.
function motionTokens() {
  const css = getComputedStyle(document.documentElement)
  const read = (name, fallback) => css.getPropertyValue(name).trim() || fallback
  return {
    ease: read('--motion-ease', 'cubic-bezier(0.22, 1, 0.36, 1)'),
    enter: read('--motion-enter', '180ms'),
    exit: read('--motion-exit', '140ms'),
  }
}

// Whether the reader asked for no motion. Read at call time, not at import: the preference
// can change while the page is open, and a cached answer would keep animating.
export function reducedMotion() {
  return typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches
}

// The exit duration in milliseconds, as a number a script can take — a timeout that has to
// outlive a departure, or a probe that measures one. CSS reads the token itself; this is the
// same number on the JS side.
export function exitMs() {
  if (reducedMotion()) return 0
  return parseInt(motionTokens().exit, 10) || 140
}