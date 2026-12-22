// Task 00220 (reader: *"The dialog boxes are no longer opening in the middle of the web app, they
// are opening inside the right side bar which is weird and buggy."*)
//
// `position: fixed` does **not** resolve against the viewport when an ancestor establishes a
// containing block — and `backdrop-filter` does (§1's own blur sits on `.right-pair > *`, the two
// right-hand panels, and on the chrome). So a dialog opened from a component mounted inside a panel
// centred inside **that panel**, which is what the reader saw.
//
// The frame owns the fix, so every consumer is fixed at once: `Dialog.svelte` runs this action on its
// backdrop, and the backdrop lands in `document.body`, where `inset: 0` is the window's again.
//
// A **placeholder comment** is left behind in the original parent. Svelte removes a block's nodes by
// walking its own anchors, and the moved element is no longer between them — without the placeholder
// the teardown would look for the element in a parent it has left.

/**
 * Move `node` to `document.body`, leaving a placeholder where it was.
 * @param {Element} node
 */
export function portal(node) {
  const parent = node.parentNode
  const placeholder = document.createComment(' dialog portal ')
  if (parent) parent.insertBefore(placeholder, node)
  document.body.appendChild(node)

  return {
    destroy() {
      if (node.parentNode) node.parentNode.removeChild(node)
      if (placeholder.parentNode) placeholder.parentNode.removeChild(placeholder)
    },
  }
}