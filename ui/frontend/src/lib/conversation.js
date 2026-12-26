// Task 00233: what a stored conversation *is* — read and marked, never fetched.
//
// These rules were written three times inside `App.svelte`, in three places that had to agree:
//
//   * `persist()` drops a blank trailing assistant placeholder before a write (task 00225),
//   * the boot pass drops the same placeholder from every conversation a reload brings back,
//   * the queue looks a sent prompt up again after the tail has moved (task 0133).
//
// Task 00225's exemption is the load-bearing part of the first two and was spelled out twice: an
// empty placeholder is dropped **unless it carries a flag**. A cap can bind entirely inside the
// reasoning phase (measured: 120 / 250 / 400 tokens all returned zero characters of answer under
// `finish_reason: "length"`), and then the empty answer *is* the news — popping it would take the
// line that says so with it.
//
// One concern, no state, no fetch: every function takes what it needs and returns a new value.

/**
 * A trailing assistant message with nothing in it and nothing flagged on it — the blank the app
 * leaves behind when a turn was stopped or queued before any token arrived.
 */
export function isBlankPlaceholder(message) {
  return Boolean(
    message &&
      message.role === 'assistant' &&
      !message.content &&
      !message.truncated &&
      !message.stopped
  )
}

/** The messages with a blank placeholder tail removed. */
export function dropBlankTail(messages) {
  const ms = messages || []
  return isBlankPlaceholder(ms[ms.length - 1]) ? ms.slice(0, -1) : ms
}

/**
 * A reload's cleanup pass: a queue that died with the page leaves stale `queued` marks, and a
 * stopped turn leaves a blank placeholder. Both are cleared here, once, for every conversation.
 */
export function clearStaleMarks(conversations) {
  return (conversations || []).map((conv) => ({
    ...conv,
    messages: dropBlankTail((conv.messages || []).map((m) => ({ ...m, queued: false }))),
  }))
}

/** The open order the tab strip reads: append order is the order the tabs were opened. */
export function openOrder(conversations) {
  return (conversations || []).map((c) => c.id)
}

/**
 * Task 0141: an exchange is one user prompt with an answered reply behind it — the count that earns
 * a conversation a real topic. A reply is "answered" only when it carries content.
 */
export function exchanges(conv) {
  const ms = (conv && conv.messages) || []
  return ms.reduce(
    (n, m, i) => {
      const next = ms[i + 1]
      const answered = next && next.role === 'assistant' && (next.content || '').trim()
      return m.role === 'user' && answered ? n + 1 : n
    },
    0
  )
}

/**
 * Task 0193: the prompting state of an opened book. The priming system message carries the title;
 * ChatPane shows it only while no visible message exists yet.
 *
 * Task 00215 step 3: the relay answers `source: 'summaries'` when the entry has a
 * `summaries/summary.md` and `source: 'chunks'` when it does not, and the hero carried the title
 * only — so a book with no summaries was opened at the level of its chapters and said nothing
 * about it. `docs/Objectives.md` → *What "restored" means* #7: nothing substitutes a programmatic stand-in for a
 * summary, so the
 * fallback states what it is. Both levels are stated, not only the fallback: the reader learns
 * which level an open is at either way.
 */
// Task 00294 step 3 adds the third level: the relay answers `source: 'keypoints'` when the reader opened
// one subject of a book, so the hero says that rather than borrowing the chapters' line — `00215`'s rule is
// that the level is stated whichever it is, not only when it is the fallback.
export const BOOK_LEVEL = {
  summaries: 'Opened at the level of its summaries.',
  chunks: 'No summaries yet — opened at the level of its chapters.',
  keypoints: 'Opened at one subject of the book, with its page range.',
}

export function bookLevel(source) {
  return BOOK_LEVEL[source] || BOOK_LEVEL.chunks
}

export function bookPromptOf(conv) {
  const priming = ((conv && conv.messages) || []).find((m) => m.role === 'system' && m.bookTitle)
  if (!priming) return null
  const source = priming.bookSource || 'chunks'
  return { title: priming.bookTitle, source, level: bookLevel(source) }
}

/**
 * Task 0133: a prompt that waited behind a stream is marked `queued`, and the mark comes off when
 * the prompt gets its turn (`drainQueue`) or when the reader stops (`stop`). Both paths looked the
 * bubble up and cleared it inline, so the rule is here once: the marks are cleared for the items
 * handed in, on the conversations that own them.
 */
export function unmarkQueued(conversations, items) {
  const marked = new Set(
    items
      .map((item) => queuedMessage(conversations.find((c) => c.id === item.convId), item))
      .filter(Boolean)
  )
  if (!marked.size) return conversations
  return conversations.map((conv) => ({
    ...conv,
    messages: conv.messages.map((m) => (marked.has(m) ? { ...m, queued: false } : m)),
  }))
}

/**
 * Task 0133: find a queued bubble again after the tail has moved — a cut turn, a reload. The index
 * it was queued at is a hint, not a fact, so the text is matched too.
 */
export function queuedMessage(conv, item) {
  if (!conv) return null
  const byIndex = conv.messages[item.at]
  const byText = [...conv.messages].reverse().find((m) => m.role === 'user' && m.content === item.text)
  const msg = byIndex && byIndex.role === 'user' && byIndex.content === item.text ? byIndex : byText
  return msg && msg.role === 'user' ? msg : null
}