// Task 00233: the relay's endpoints — every request the UI makes that is not the chat stream.
//
// The wire calls were scattered through `App.svelte` and `ToolRail.svelte`: nine distinct URLs
// written out inline, each with its own `method`, headers and body shaping, and three of them with
// three different ideas of what a failed write means. One module owns the routes; the callers keep
// the state and decide what to do with what comes back.
//
// Task 0139 is the rule these calls implement: **one read of the whole list is only for the boot
// path**. Every mutation takes the object the relay answered with instead of re-fetching, so a
// write costs one request rather than a write plus a list read — which is why every PUT here
// returns the stored conversation and `null` on a failure.
//
// `/api/title` is not here: the two label requests carry the retry and the cap rules, so they live
// in `lib/labelling.js` with the rule they serve.

const JSON_HEADERS = { 'content-type': 'application/json' }

const postJson = (url, body) =>
  fetch(url, { method: 'POST', headers: JSON_HEADERS, body: JSON.stringify(body) }).then((r) => r.json())

/** A PUT the relay answers with the stored conversation. `null` on a failure or an unreadable body. */
async function putJson(url, body) {
  const res = await fetch(url, { method: 'PUT', headers: JSON_HEADERS, body: JSON.stringify(body) })
  if (!res.ok) return null
  return res.json().catch(() => null)
}

const conversationUrl = (id) => `/api/conversations/${id}`

// ---- conversations ----

/** One read of the whole list — only the boot path needs it. */
export const listConversations = () => fetch('/api/conversations').then((r) => r.json())

/** The POST answers with the new conversation, so a caller can adopt it without a list read. */
export const createConversation = (payload) => postJson('/api/conversations', payload)

/** Messages and thoughts, in the same request — the relay's PUT is patch-style, so omitting a field leaves it alone. */
export const patchConversation = (id, { messages, thoughts }) =>
  putJson(conversationUrl(id), { messages, thoughts })

export const renameConversation = (id, title) => putJson(conversationUrl(id), { title })

/** A real topic, marked `titled` so the labeller leaves it alone (task 00193). */
export const setTopicTitle = (id, title) => putJson(conversationUrl(id), { title, titled: true })

/** DELETE answers 204 with no body, so the caller drops the row locally. */
export const deleteConversation = (id) =>
  fetch(conversationUrl(id), { method: 'DELETE' }).then((r) => r.ok)

// ---- library ----

export const readLibrary = () => fetch('/api/library').then((r) => r.json())

/**
 * One entry's text, for opening a book into the chat. A book with nothing to open is an error the
 * caller names, not an empty screen.
 */
export async function readLibraryEntry(name) {
  const res = await fetch(`/api/library/${encodeURIComponent(name)}`)
  if (!res.ok) throw new Error(`no text for ${name}`)
  return res.json()
}

/**
 * Start a summarising run for a book the archive already holds (task 00245). The reason an upload
 * cannot do it, and what a run costs, are written once — `README.md` and `ui/src/jobs.rs`.
 *
 * Returns `{ id, entry }`. A run already going for the same entry is **not** a failed request: the
 * relay answers 409 and the caller reports it, because two runs would write the same `summaries/`.
 * The relay's refusals are plain text, so the body is read as text.
 */
export async function summariseEntry(name) {
  const res = await fetch(`/api/library/${encodeURIComponent(name)}/summarise`, { method: 'POST' })
  if (res.status === 409) return { conflict: true }
  // One read of the body. The relay answers a refusal as plain text and a start as JSON, so the
  // text is read once and parsed by hand — `res.text()` followed by `res.json()` throws
  // "body stream already read", which is what the probe caught on the success path.
  const body = (await res.text()).trim()
  if (!res.ok) throw new Error(body || `request failed (${res.status})`)
  return body ? JSON.parse(body) : {}
}

/** The job the relay holds, for the caller that started it (task 00245). */
export const readJob = (id) => fetch(`/api/library/jobs/${id}`).then((r) => r.json())

/**
 * The book's subjects, or `null` when the entry carries no set (task 00294 step 3). The set is a
 * **rebuildable artefact** — `crunch --keypoints-entry <book>` writes it, `REBUILDABLE_ARCHIVE_FILES`
 * names it — so an absent one is a state the card shows and not a failed request; the relay answers 404.
 * Anything else is a failure and is thrown.
 */
export async function readKeypoints(name) {
  const res = await fetch(`/api/library/${encodeURIComponent(name)}/keypoints`)
  if (res.status === 404) return null
  if (!res.ok) throw new Error(`no subjects for ${name} (${res.status})`)
  return res.json()
}

/**
 * One subject opened: the chapter it was read from, with the subject's own page range in the heading.
 * The shape is `readLibraryEntry`'s — the same `title`, `source` and `text` fields — so `App.svelte` has
 * one open path and not two, and `bookSource: 'keypoints'` says which level the open is at.
 */
export async function readKeypoint(name, index) {
  const res = await fetch(`/api/library/${encodeURIComponent(name)}/keypoints/${index}`)
  if (!res.ok) throw new Error(`no text for ${name}, subject ${index}`)
  return res.json()
}

// ---- search, the job board, the study notes ----
//
// These four route groups were the ones `lib/relay.js` did not own (recurring `00002`, seam 2): each was
// a `fetch` written inside its component, so "one module owns the routes" held for the conversations and
// the library and not for these. The shapes stay as each caller needs them — the search card wants the
// parsed body, the job board wants the raw response to test `.ok`, the uploader hands over a `File`.

/** Cross-document search, ranked by the pipeline's own retrieval in `crates/chat` (task 00244). */
export const searchDocuments = (query) =>
  fetch('/api/search', { method: 'POST', headers: JSON_HEADERS, body: JSON.stringify({ query }) }).then((r) =>
    r.json()
  )

/** The job board's own list poll. It is **not** `lib/jobPoll.js`: that polls one job, this polls the list. */
export const listJobs = () => fetch('/api/jobs').then((r) => r.json())

/** Upload a file and start the pipeline. The response is the caller's to test — a refusal is a body. */
export const uploadDocument = (file) =>
  fetch('/api/library', { method: 'POST', headers: { 'x-filename': file.name }, body: file })

/** One conversation's notes, or the whole store when none is open. */
export const listStudyNotes = (conversation) =>
  fetch(`/api/study-notes${conversation ? `?conversation=${encodeURIComponent(conversation)}` : ''}`)

/** A note, saved. The relay answers the stored note carrying its own conversation field. */
export const saveStudyNote = (payload) =>
  fetch('/api/study-notes', { method: 'POST', headers: JSON_HEADERS, body: JSON.stringify(payload) })

/** Drop a note. Answers 204 with no body. */
export const deleteStudyNote = (id) => fetch(`/api/study-notes/${id}`, { method: 'DELETE' })

// ---- the backend's own configuration ----

export const readConfig = () => fetch('/api/config').then((r) => r.json())

/**
 * Persist an edited gateway address (task 00203, route (b)): the relay holds it in memory and in
 * `data/provider.json`, so it applies to the next request and survives a restart.
 */
export async function saveConfig(baseUrl) {
  const res = await fetch('/api/config', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ base_url: baseUrl }),
  })
  const data = await res.json().catch(() => null)
  if (!res.ok) throw new Error((data && data.error) || `request failed (${res.status})`)
  return data
}

// ---- the probes ----

export const health = () => fetch('/api/health').then((r) => r.json())

export const models = () => fetch('/api/models').then((r) => r.json())

/** The first model a probe reports, whichever of the two shapes the relay answered with. */
export function firstModelId(list) {
  const first = (list && list.data && list.data[0]) || (list && list.models && list.models[0])
  return first ? first.id || first.name : ''
}

/**
 * The model, resolved at send time in case the boot probe missed it — an empty model makes LiteLLM
 * reject the whole request. Stays empty when the probe fails, so the relay reports the error.
 */
export async function fallbackModelId() {
  try {
    return firstModelId(await models())
  } catch {
    return ''
  }
}
// ---- the dictionary lookup (recurring `00002`, run of 2026-12-27) ----
//
// **One route escaped seam 2's rule, and the measurement found it.** `grep -rn 'fetch(' ui/frontend/src/components
// ui/frontend/src/App.svelte` returned **nothing** on 2026-12-13 and returns **one** line today:
// `ChatPane.svelte:61`, the double-clicked word's lookup. It arrived after the pass that closed the other six.
//
// **It lands here and not in `lib/dictionary.js`, and the reason is a rule that file states about itself.** That
// module's own header reads *"these functions only shape what crosses the wire, so they are testable in node
// without a browser or a server"* — a `fetch` there would take its purity, which `AGENTS.md` → *Functional
// JavaScript* binds. The alternative precedent is real too: `lib/labelling.js` carries `requestTitle` beside its
// pure helpers, because the label's retry and cap rules live there. The dictionary's rules do not — `lookupText`
// answers a miss and `wordFromSelection` picks the word, and both stay pure — so the route goes to the module that
// owns routes and the caller keeps the popup's state.

/**
 * Look up one word. Answers the relay's own body, `null` when the body is unreadable, so the caller decides
 * what a miss means — `lookupText` in `lib/dictionary.js` does that, and stays pure.
 * @param {string} word
 */
export const lookupWord = (word) =>
  fetch(`/api/dictionary?q=${encodeURIComponent(word)}`).then((r) => r.json().catch(() => null))
