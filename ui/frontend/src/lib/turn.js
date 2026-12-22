// Task 00233: one turn — a prompt out, a streamed reply in.
//
// The send cycle was the largest single piece of `App.svelte`: the `/api/chat` request, the reason
// it carries the whole stored history, the read of the response, and the four things the response
// ends up holding (`text`, `finishReason`, `usage`, `timings`). That is one concern — the turn —
// and it is the part the reader can act on when the relay's framing changes.
//
// The caller keeps what a turn is *about*: which conversation the reply belongs to, which bubble it
// writes into, what a reasoning chunk becomes, and what gets persisted afterwards. This module
// reports deltas and never touches state.
//
// Task 0131: the mode × length pair becomes the system message for this turn, resolved once and
// never stored in `conv.messages` — the caller passes the resolved messages in.

import { readStream } from './stream.js'

const CHAT_URL = '/api/chat'

/**
 * Run one turn and report what the stream carried.
 *
 * @param {object}   deps
 * @param {string}   deps.model        the model resolved at send time
 * @param {object[]} deps.messages     the system message plus the stored history
 * @param {object}   deps.sampling     the reader's own sampling parameters, already filtered
 * @param {AbortSignal} deps.signal    so a stop can cut the stream
 * @param {function} deps.onReasoning  one reasoning delta
 * @param {function} deps.onAnswer     one answer delta, accumulated by the caller
 * @returns {Promise<{ finishReason: string|null, usage: object|null, timings: object|null }>}
 */
export async function runTurn({ model, messages, sampling, signal, onReasoning, onAnswer }) {
  const response = await fetch(CHAT_URL, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ model, messages, stream: true, ...sampling }),
    signal,
  })
  if (!response.ok) {
    const body = await response.text()
    throw new Error(body.slice(0, 300) || `HTTP ${response.status}`)
  }

  let finishReason = null
  let usage = null
  let timings = null
  for await (const event of readStream(response)) {
    if (event.reasoning) onReasoning(event.reasoning)
    if (event.content) onAnswer(event.content)
    if (event.finishReason) finishReason = event.finishReason
    if (event.usage) usage = event.usage
    if (event.timings) timings = event.timings
  }
  return { finishReason, usage, timings }
}