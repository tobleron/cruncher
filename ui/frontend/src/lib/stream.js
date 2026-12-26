// Task 00233: the wire — `/api/chat` answers with server-sent `data:` lines, and this is the only
// place that knows their shape.
//
// The buffer handling was inline in `App.svelte`'s reply loop: a `TextDecoder`, a running buffer, a
// newline scan, a `[DONE]` sentinel, an unparsable payload skipped, and four different fields read
// off each chunk. None of it is about the conversation; all of it is about the wire, and a wire is
// worth one module of its own so the reader can change the relay's framing without touching the
// turn.
//
// `readStream` is an async generator: the caller walks events, not bytes.

/**
 * One `data:` line as an event.
 *
 * @returns {object|null} null for a line the framing does not carry — a comment, `[DONE]`, or a
 *   payload that is not JSON. Every field is empty on a chunk that does not carry it.
 */
export function parseLine(line) {
  if (!line.startsWith('data:')) return null
  const payload = line.slice(5).trim()
  if (payload === '[DONE]') return null
  let chunk
  try {
    chunk = JSON.parse(payload)
  } catch {
    return null
  }
  const choice = chunk.choices && chunk.choices[0]
  const delta = choice && choice.delta
  return {
    reasoning: (delta && delta.reasoning_content) || '',
    content: (delta && delta.content) || '',
    // Task 00225: the backend says **why** it ended, on the last chunk — `length` under a token
    // cap, `stop` when the model closed the turn itself, `null` when the stream ran out.
    finishReason: (choice && choice.finish_reason) || null,
    usage: chunk.usage || null,
    timings: chunk.timings || null,
  }
}

/**
 * The events a streaming response carries, in order.
 *
 * A trailing partial line is dropped, as the inline loop dropped it: a chunk that never closes has
 * no event to be read from.
 */
export async function* readStream(response) {
  const reader = response.body.getReader()
  const decoder = new TextDecoder()
  let buffer = ''
  for (;;) {
    const { done, value } = await reader.read()
    if (done) break
    buffer += decoder.decode(value, { stream: true })
    let nl
    while ((nl = buffer.indexOf('\n')) >= 0) {
      const line = buffer.slice(0, nl)
      buffer = buffer.slice(nl + 1)
      const event = parseLine(line)
      if (event) yield event
    }
  }
}