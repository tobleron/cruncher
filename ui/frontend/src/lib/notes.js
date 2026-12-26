// Task 00196: what the Study Notes bar says about whose notes they are.
//
// **The rule, and why.** A note belongs to the conversation it was taken in. The reader
// reported the bar showing the same notes whichever tab was open — *"is there some
// linking problem?"* — and the linking problem was in the data: `App.svelte`'s `takeNote`
// already writes `conversation: activeId` into the anchor, so every note already named a
// conversation while the store kept one flat list for the whole app. The bar now shows
// the open conversation's notes, and it **says so**, because a bar that silently shows
// someone else's notes was the defect.
//
// Notes with no conversation — one written with nothing open, and every stored note that
// predates the field — are listed beside the conversation's own, in a labelled group.
// They are never dropped: `docs/Objectives.md` puts a defect the reader cannot see as still a
// defect, and a note that vanished into the store would be exactly that.
//
// The wording is here, not inline in the component, so the three lines are one file's
// concern and can be read without the Svelte markup around them.

/** The scope line when nothing is on screen — no conversation, so no owner to name. */
const NO_CONVERSATION = 'Notes with no conversation'

/**
 * The line under the bar's title: whose notes are on screen.
 *
 * @param {string} label  the open conversation's label (`lib/labels.js`), or ''
 * @returns {string}
 */
export function scopeLine(label) {
  const name = (label || '').trim()
  return name ? `Notes for ${name}` : NO_CONVERSATION
}

/**
 * The empty state, which has to read differently per case: an empty conversation is not
 * an empty bar, and saying "No notes yet" over a conversation that has notes in another
 * tab would be the old defect in one sentence.
 *
 * @param {string} label  the open conversation's label, or ''
 * @returns {string}
 */
export function emptyLine(label) {
  return (label || '').trim() ? 'No notes in this conversation yet.' : 'No notes yet.'
}

/** The heading over the notes that belong to no conversation, with how many there are. */
export function unattachedHeading(count) {
  return `Notes with no conversation (${count})`
}
