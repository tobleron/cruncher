// The two throughput figures the right-hand bar prints (task 00195).
//
// **The maths is Strata's, ported term for term.** The reader asked that the numbers
// shown here be "typically the same math used here when displaying for the user to be
// more accurate", so each line below cites the line it came from — `ssh rubox`,
// `/home/r2/AI/Strata-alesha-pro`:
//
//   generation   `terminal/serve/server_parts/core.py:393`–`:404` (`answer_speed`)
//                — *every token the model produced over the decode time, first generated
//                token to last … Prompt reading is never in it.* Guards: `produced >= 2`
//                (a one-token reply has no first-to-last span — `core.py:400`), and the
//                wall-clock fallback only when the engine sent no DONE line, at
//                `RATE_MIN_SPAN_S = 0.25` (`server_parts/base.py:246`). Rounding: 1 decimal.
//   prefill      `terminal/serve/server_parts/core.py:407`–`:422` (`request_timings`)
//                — `(prompt_tokens − cache_n) / (prompt_ms / 1000)`, where `cache_n` is the
//                reused/cached share; rounded to 1 decimal.
//   live         `app/host/server/inference.mjs:296`–`:299` — `tokens / seconds` from the
//                **first token**, throttled, gated at 0.5 s, tokens estimated as
//                `chars / 4` when a chunk carries fewer than 8 characters.
//   unit         `app/host/src/locales/en.json:2442` — the suffix is **`tok/s`**, not `t/s`.
//
// Two of Strata's own terms have no counterpart in what this app receives: the engine's
// kept-token count (`generated`, which excludes discarded speculative drafts) and the
// engine's `decode_ms` clock. The relay answers with llama.cpp-style `timings`, so
// `predicted_n` stands in for the first and `predicted_ms` for the second — recorded here
// rather than passed off as the same number.

// The wall-clock fallback's floor, in seconds (`RATE_MIN_SPAN_S`).
const RATE_MIN_SPAN_S = 0.25

// The live estimate's floor, in seconds (`inference.mjs:296`, `agent/events.mjs:319`).
const LIVE_MIN_SPAN_S = 0.5

// A reply of one token has no first-to-last span, so there is no rate (`core.py:400`).
const MIN_GENERATED = 2

// One decimal, the same as `round(x, 1)` on both sides.
const ROUND = 1

function round1(n) {
  const p = 10 ** ROUND
  return Math.round(n * p) / p
}

// `round(x, 1)` in Python prints 65.9 and `66`; `Number(66).toFixed(1)` prints "66.0".
// Formatting through `toFixed` keeps one decimal on every figure instead of dropping it
// on the whole numbers, which is what the readout's tabular figures are for.
export function fmtRate(n) {
  return Number.isFinite(n) ? round1(n).toFixed(ROUND) : '—'
}

/**
 * The generation rate: tokens produced over the decode span, prompt reading excluded.
 *
 * @param {number} tokens   tokens produced (`predicted_n`, or the usage's completion count)
 * @param {number} ms       the decode span (`timings.predicted_ms`)
 * @returns {number|null}   null when there is no measurable span
 */
export function generationRate(tokens, ms) {
  if (!tokens || tokens < MIN_GENERATED || !ms || ms <= 0) return null
  return tokens / (ms / 1000)
}

/**
 * The prefill rate: prompt tokens actually read over the prompt-read span.
 *
 * @param {number} promptTokens  tokens in the prompt (`prompt_n`)
 * @param {number} promptMs      the prompt-read span (`timings.prompt_ms`)
 * @param {number} [cached]      tokens the prompt was served from cache (`reused`)
 * @returns {number|null}
 */
export function prefillRate(promptTokens, promptMs, cached = 0) {
  const read = Math.max(0, promptTokens - (cached || 0))
  if (!read || !promptMs || promptMs <= 0) return null
  return read / (promptMs / 1000)
}

/**
 * The whole-request mean since the first token — Strata's **legacy** figure, kept because
 * `terminal/serve/server.py:5705`–`:5710` keeps it "so the two can be compared". It is
 * not what the readout prints; it is what the readout would print if the decode span were
 * missing, which is the `wall_s` branch of `answer_speed`.
 */
export function wallRate(tokens, seconds) {
  if (!tokens || !seconds || seconds < RATE_MIN_SPAN_S) return null
  return tokens / seconds
}

/**
 * The live estimate while a stream runs, from the first token onward.
 *
 * @param {number} tokens    estimated tokens (`chars / 4` — the app has no /tokenize)
 * @param {number} seconds   elapsed since the first token, not since the request
 * @returns {number|null}
 */
export function liveRate(tokens, seconds) {
  if (!tokens || !seconds || seconds < LIVE_MIN_SPAN_S) return null
  return tokens / seconds
}
/**
 * The two figures the right-hand bar prints for a finished turn, from whatever the relay sent.
 *
 * llama-server sends `timings` on the final chunk and `usage` only when `include_usage` is
 * requested, so each count is taken from whichever of the two carries it. The figures are printed
 * only when at least one rate is measurable — a turn with no span says nothing rather than printing
 * a zero (task 00195, task 00233).
 *
 * @param {object|null} usage     the OpenAI-shaped usage block, if it arrived
 * @param {object|null} timings   llama.cpp-style timings, if it arrived
 * @returns {object|null}         `{ prompt, completion, tok_s, prefill_s }`, or null
 */
export function turnStats(usage, timings) {
  const completion = (usage && usage.completion_tokens) || timings?.predicted_n || 0
  const prompt = (usage && usage.prompt_tokens) || timings?.prompt_n || 0
  const decode = generationRate(completion, timings?.predicted_ms)
  const reading = prefillRate(prompt, timings?.prompt_ms)
  if (decode === null && reading === null) return null
  return {
    prompt,
    completion,
    tok_s: fmtRate(decode ?? wallRate(completion, timings?.predicted_ms / 1000)),
    prefill_s: fmtRate(reading),
  }
}

/**
 * The live readout while a stream runs: the estimate the app can make of tokens it has not been
 * told about (no /tokenize, so ≈ `chars / 4`), and the rate over the span since the first token.
 *
 * @param {number} chars      characters streamed so far
 * @param {number} elapsedMs  milliseconds since the first token, not since the request
 * @returns {{ tokens: number, tokS: string }}
 */
export function liveReadout(chars, elapsedMs) {
  const tokens = Math.round(chars / 4)
  const rate = liveRate(tokens, elapsedMs / 1000)
  return { tokens, tokS: rate === null ? '—' : fmtRate(rate) }
}
