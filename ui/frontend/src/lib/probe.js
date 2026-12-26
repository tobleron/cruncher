// The probe calls and the shaping of their verdicts (task 00250).
//
// Pure, one concern: turning what the relay answers into the rows a card renders. The component
// keeps the state (`$state` / `$derived`) and this module keeps every function that turns data
// into data — the `modern-javascript-patterns` rule, and the reason the card is small.
//
// The backend answers `{ verdicts: [{ check, ok, measured, limit, detail }, …] }`; a check that
// failed is a verdict with `ok: false`, not a missing row, so a card can show four results when
// three of them are fine and one is not.

/** The route the app runs. One call for every check, so the card shows the whole picture. */
const PROBE_URL = '/api/probe/all'

/** What each check is called on the card. An unknown check keeps its own name. */
const CHECK_LABELS = {
  context: 'Context window',
  needle: 'Needle in a haystack',
  summary: 'Grounded summary',
  citation: 'Cited answer',
}

export const labelOf = (check) => CHECK_LABELS[check] ?? String(check ?? 'check')

/** `128000` → `128,000`. A number the reader compares against a floor is worth formatting. */
export const numberText = (value) =>
  typeof value === 'number' ? value.toLocaleString('en-US') : String(value ?? '—')

/** The measured side of one verdict, formatted. `null` is a real answer: not measured. */
export const measuredText = (verdict) => {
  const measured = verdict?.measured
  if (measured === null || measured === undefined) return 'not measured'
  if (typeof measured === 'object') {
    const n = measured.n_ctx ?? measured.prompt_tokens
    return typeof n === 'number' ? numberText(n) : '—'
  }
  return numberText(measured)
}

/** The limit side of one verdict: `128000` → `at least 128,000`, a phrase → itself. */
export const limitText = (verdict) => {
  const limit = verdict?.limit
  if (typeof limit === 'number') return `at least ${numberText(limit)}`
  if (typeof limit === 'string') return limit
  return '—'
}

/** Verdicts → rows. Nothing is mutated; every row is a new object. */
export const probeRows = (payload) =>
  (payload?.verdicts ?? [])
    .filter((verdict) => verdict && typeof verdict === 'object')
    .map((verdict) => ({
      check: verdict.check,
      label: labelOf(verdict.check),
      ok: verdict.ok === true,
      measured: measuredText(verdict),
      limit: limitText(verdict),
      detail: String(verdict.detail ?? ''),
    }))

/** Every check passed, and there was at least one check to pass. */
export const allPassed = (rows) => rows.length > 0 && rows.every((row) => row.ok)

/** The one line above the list: what the reader decides on. */
export const summaryLine = (rows) => {
  if (!rows.length) return 'The endpoint answered no checks.'
  const failed = rows.filter((row) => !row.ok)
  return failed.length === 0
    ? `All ${rows.length} checks passed — this model can run the app.`
    : `${failed.length} of ${rows.length} checks failed: ${failed.map((row) => row.label).join(', ')}.`
}

/** A failed fetch is a verdict-shaped failure, so the card has one rendering path. */
export const unreachableRow = (message) => [
  {
    check: 'reachability',
    label: 'Endpoint',
    ok: false,
    measured: 'no answer',
    limit: 'a readable response',
    detail: message,
  },
]

/** Run every check. Resolves to rows, or to one failure row when the call itself failed. */
export const runProbes = async () => {
  try {
    const response = await fetch(PROBE_URL)
    if (!response.ok) return unreachableRow(`the endpoint answered ${response.status}`)
    return probeRows(await response.json())
  } catch (error) {
    return unreachableRow(String(error?.message ?? error))
  }
}