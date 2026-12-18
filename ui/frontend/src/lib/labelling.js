// Task 00233: the two labels the LLM writes — a reasoning bubble's name, and a conversation's topic.
//
// Both are cosmetic follow-ups off the critical path, and both had their rules spelled out inline
// in `App.svelte`: the retry, the ceiling a returned title is held to, the count of exchanges that
// earns a conversation a real topic, and the transcript the topic request is built from. They are
// one concern — naming something after it happened — so they are one module.
//
// Task 0144: a thought request is queued behind the stream upstream, so a failure is usually
// transient and is retried once. Task 00194: the contract is enforced on the way in — the model
// answers with whatever it likes, and the label is capped the same way the local fallback caps one,
// so both paths are graded the same and the row cannot crop a long one. Task 00141: a tab reads
// `Topic N` until three completed exchanges have earned a real title.

import { exchanges } from './conversation.js'
import { localTitle } from './thoughts.js'

const ATTEMPTS = 2
const RETRY_DELAY_MS = 400
const EXCHANGES_BEFORE_A_TOPIC = 3
// The transcript's own bounds (task 0141): each message contributes its opening, and the whole
// transcript is the last window of it.
const MESSAGE_CHARS = 300
const TRANSCRIPT_CHARS = 1500

const postTitle = (body) =>
  fetch('/api/title', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  }).then((r) => r.json())

/**
 * A thought-bubble label for a reasoning chunk, retried once.
 *
 * @throws when both attempts come back empty — the caller falls back to `localTitle`.
 */
export async function requestTitle(text, model) {
  for (let attempt = 0; attempt < ATTEMPTS; attempt++) {
    try {
      const j = await postTitle({ text, model })
      // Task 00194: capped on the way in, exactly as the local fallback caps one.
      if (j && j.title) return capTitle(j.title) || localTitle(text)
    } catch { /* network failure: retry below */ }
    if (attempt === 0) await new Promise((r) => setTimeout(r, RETRY_DELAY_MS))
  }
  throw new Error('thought title unavailable')
}

/** The transcript a topic is named from — speaker-labelled, bounded, most recent last. */
export function transcriptOf(conv) {
  return ((conv && conv.messages) || [])
    .map((m) => `${m.role === 'user' ? 'User' : 'Assistant'}: ${(m.content || '').slice(0, MESSAGE_CHARS)}`)
    .join('\n')
    .slice(-TRANSCRIPT_CHARS)
}

/** Task 00141: three completed exchanges earn a conversation a real topic. */
export function earnsTopic(conv) {
  return exchanges(conv) >= EXCHANGES_BEFORE_A_TOPIC
}

// What a bubble reads while its name is in flight. Never a finished title (task 0144).
export const PLACEHOLDER_TITLE = 'Labelling…'

function settleBubble(conv, index, patch) {
  const bubble = (conv.thoughts || [])[index]
  if (bubble) Object.assign(bubble, patch)
}

/**
 * Task 0125 / 00199: a closed reasoning chunk becomes a sidebar thought bubble carrying `at` — the
 * index of the reply it was reasoned against, **written, never derived**, because nothing else
 * links a bubble to a response: without it a cut turn leaves its bubbles behind.
 *
 * Returns the label promise, so the caller can keep it off the critical path (task 0139) and settle
 * the bubble over the top once the name lands: `titled` when the LLM's name arrives, `derived` when
 * the local stand-in is used instead.
 */
export function openThoughtBubble(conv, chunk, at, model) {
  const index = (conv.thoughts || []).length
  conv.thoughts = [
    ...(conv.thoughts || []),
    { title: PLACEHOLDER_TITLE, text: chunk, state: 'labelling', at },
  ]
  return requestTitle(chunk, model)
    .then((title) => settleBubble(conv, index, { title, state: 'titled' }))
    .catch(() => settleBubble(conv, index, { title: localTitle(chunk), state: 'derived' }))
}

/** The topic title, or `null` when the relay offered none. Uncapped: the tab's own row crops it. */
export async function topicTitle(conv, model) {
  const j = await postTitle({ text: transcriptOf(conv), model, kind: 'topic' })
  return j && j.title ? j.title : null
}