// Task 00196: the name a conversation is shown by, written once.
//
// The strip has always shown `Topic N` until a conversation earns a real title
// (task 0141, hash dropped by task 00148): N is the conversation's ordinal, so the
// number is stable for the life of the conversation however many tabs are open around
// it. The rule lived inside `TabBar.svelte` as a local `label()`.
//
// **Why it moved.** The Study Notes bar now names the conversation its notes belong to
// (task 00196 — the reader: *"The study notes are not changing across different tabs"*).
// Two surfaces naming one conversation have to read the same label, or the bar can say
// *Notes for Alice in Wonderland* while the tab it belongs to says *Topic 3*, and the
// scope line becomes a second, contradicting name for the same thing.

/**
 * The label a conversation carries in the chrome.
 *
 * @param {object|null} conversation  the stored conversation, or null for "New chat"
 * @param {number}      ordinal      its 1-based position in the stored order
 * @returns {string}
 */
export function conversationLabel(conversation, ordinal) {
  if (conversation && conversation.titled && conversation.title) return conversation.title
  return `Topic ${ordinal}`
}
