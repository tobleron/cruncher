// Task 00233: the reader's sampling settings — where they come from, where they go, and what they
// put in a request.
//
// `/api/chat` forwards the client body to LiteLLM, so the model and the two sampling parameters
// are genuinely effective. The endpoint and the API key are not: the relay reads them from its own
// environment (`LLAMA_BASE_URL` / `UPSTREAM_API_KEY`), so the settings card shows them read-only.
// The two parameters live in `localStorage` on the same route `chatMode` / `chatLevel` / `theme`
// take, and 0 or blank means "let the backend decide" — the key is left out of the request
// entirely rather than sent as a zero.
//
// `lib/settings.js` is the whole of that: no state, no DOM, no fetch. `App.svelte` holds the
// `$state` and `components/SettingsDialog.svelte` holds the form; both read these.

export const DEFAULT_TEMPERATURE = 0.7
export const DEFAULT_MAX_TOKENS = 0

/** A stored figure, or the default when the slot is empty or not a number. */
export function storedNumber(raw, fallback) {
  const n = Number(raw)
  return raw === undefined || raw === '' || !Number.isFinite(n) ? fallback : n
}

/** The settings a restart finds, read off `localStorage`. */
export function readSettings() {
  return {
    temperature: storedNumber(localStorage.chatTemp, DEFAULT_TEMPERATURE),
    maxTokens: storedNumber(localStorage.chatMax, DEFAULT_MAX_TOKENS),
  }
}

/** Write the settings back, so the choice survives a restart. */
export function writeSettings({ temperature, maxTokens }) {
  localStorage.chatTemp = String(temperature)
  localStorage.chatMax = String(maxTokens)
}

/**
 * The sampling parameters the reader actually set — 0 or blank means "let the backend decide", so
 * the key is left out of the request entirely.
 */
export function samplingParams({ temperature, maxTokens }) {
  return {
    ...(temperature ? { temperature } : {}),
    ...(maxTokens ? { max_tokens: maxTokens } : {}),
  }
}

/** The settings form's own draft, normalised on the way out of the dialog (task 00181/00203). */
export function draftPatch({ model, temperature, maxTokens }) {
  return {
    model,
    temperature: Number(temperature) || 0,
    maxTokens: Math.max(0, Math.round(Number(maxTokens) || 0)),
  }
}