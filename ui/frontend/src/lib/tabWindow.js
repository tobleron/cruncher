// Task 00140 / 00233: which open conversations the strip shows — the arithmetic, not the state.
//
// `openIds` is every conversation the user has open, in the order they were opened. The strip
// shows the newest `windowSize` of them; everything before that sits in the archive dropdown.
// `ceiling` is the room the bar has, `fit` the count that actually fits the rendered titles —
// `TabBar` lowers it while the strip overflows, so the archive button appears exactly when tabs
// no longer fit.
//
// **Why it moved (task 00233).** That arithmetic lived in `App.svelte` beside the layout of every
// panel. It is the one part of the tab strip that is pure data-in-data-out, so it is the part that
// does not need App's state at all: App keeps `openIds` / `ceiling` / `fit` as `$state` and holds
// nothing else. Every function below takes the state it needs and returns a new value — no
// mutation, no DOM, no fetch.
//
// Opening a conversation places it at the end of the order, so the oldest open tab is the one that
// falls out of the strip. A tab already on the strip keeps its place — re-clicking it must not
// protect it forever.

/**
 * How many slots the strip shows: the room the bar has, lowered by whatever actually fits, and by
 * one while the transient "New chat" tab stands in for a selection.
 *
 * @param {number}      ceiling   slots the bar has room for
 * @param {number|null} fit       slots the rendered titles fit, `null` before the first measurement
 * @param {boolean}     selected  whether a conversation is open
 */
export function windowSize(ceiling, fit, selected) {
  return Math.max(1, Math.min(ceiling, fit ?? ceiling) - (selected ? 1 : 0))
}

/** The newest `size` of the open order — the strip's own rows. */
export function visibleIds(openIds, size) {
  return openIds.slice(-size)
}

/** The open conversations that fell out of the strip — the archive dropdown's rows. */
export function archivedIds(openIds, visible) {
  return openIds.filter((id) => !visible.includes(id))
}

/**
 * Put a conversation on the strip: already there, it keeps its place; otherwise it goes to the end.
 * Returns the same array untouched when the tab is already visible, so a click on a visible tab is
 * not a state write at all.
 */
export function placeTab(openIds, visible, id) {
  if (visible.includes(id)) return openIds
  return [...openIds.filter((x) => x !== id), id]
}

/** Drop a closed conversation from the open order. */
export function forgetTab(openIds, id) {
  return openIds.filter((x) => x !== id)
}

/**
 * One overflow: the strip no longer fits, so the next title is cut and measured again.
 * `null` (unmeasured) starts from the full ceiling, exactly as a fresh measurement does.
 */
export function refit(ceiling, fit) {
  return Math.max(1, (fit ?? ceiling) - 1)
}