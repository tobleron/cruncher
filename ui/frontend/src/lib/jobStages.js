// Job stages — lib/jobStages.js
//
// Task 00192 (reader: *"that job's bar should have a meaningful status ultra concise below the progress
// bar describing what is happening"*). One concern: **the pipeline's stage strings, translated into what a
// reader can act on.** The pipeline reports `stage` strings from `_python_scripts/processing/crunch.py`; the job board
// shows the file name and the raw stage, which reads as machine output and repeats the file the reader already
// sees. This module is the translation, and nothing else — no fetching, no state.
//
// **The ceiling is measured, not chosen.** The job card is **182.8 px** wide with 16 px of padding on each side
// and a 1 px outline, so **148.8 px** is what a status has to fit in, at the card's own 11 px. Every entry below
// was then measured in that box (11 px, weight 500): the widest is **"Summarising the book" at 120.2 px** — 81 %
// of the ceiling — and the longest is **21 characters** ("Reading page 12 of 40", 119.8 px). At that face's
// **5.91 px per character** the room is `floor(148.8 / 5.91) = 25`, so `MAX_CHARS` is **25**: a backstop the
// table never reaches. The worst case is narrower still — a string of all `M` at 9.91 px per character would fit
// only **15** — which is why every entry is mixed case and short.
//
// A status is **a verb and an object**. No percentage (the bars carry that), no spinner words, no file name (the
// card's own row carries it), and a count only where the count is the thing moving ("Chunking 3 of 12").

/** The longest status that fits the card, derived above. */
export const MAX_CHARS = 25

/** The pipeline's own stage strings, in the order the pipeline runs them. */
const STATUSES = {
  'Checking source': 'Checking the source',
  'Reading document structure': 'Reading the outline',
  'Extracting structure': 'Reading the outline',
  'Extracting chapter text': 'Extracting the text',
  'Preparing chapter chunks': 'Planning the chunks',
  'Generating LLM summaries': 'Summarising the book',
  'Writing verified archive': 'Writing the archive',
  'Finalizing archive': 'Closing the archive',
  'Archive ready': 'Archived',
  'Complete': 'Done',
}

// The two stages that carry a count, because the count is the work: a page, a chapter. The numbers
// arrive in **`detail`**, not in `stage` — the pipeline writes `stage: "Reading document structure"`
// with `detail: "Page 3 of 40"`, and `stage: "Generating LLM summaries"` with
// `detail: "Chunk 3 of 12"` (both in `_python_scripts/processing/crunch.py`). Matching `stage` alone left
// this table unreachable, so the counted status the rules ask for never reached the reader.
const COUNTED = [
  [/^Page (\d+) of (\d+)$/, 'Reading page $1 of $2'],
  [/^Chunk (\d+) of (\d+)$/, 'Chunking $1 of $2'],
]

/** Trim to the cap on a word boundary, so a clipped status is still readable. */
function clip(text) {
  if (text.length <= MAX_CHARS) return text
  const cut = text.slice(0, MAX_CHARS)
  const lastSpace = cut.lastIndexOf(' ')
  return `${(lastSpace > 8 ? cut.slice(0, lastSpace) : cut).trimEnd()}…`
}

/**
 * The status line for a progress payload, or `''` when there is nothing to say.
 *
 * `progress` is what the relay mirrors from the pipeline: `{ fraction, stage, detail, item, total }` — the relay
 * passes the pipeline's payload through untouched (`read_progress` in `ui/src/main.rs`), so these are the
 * pipeline's own field names. The counted table is offered **both** strings, `detail` first, because that is where
 * the pipeline puts its counts. An unknown stage falls back to `detail` when there is one — the pipeline's own
 * words beat a blank line — and to a plain "Working" otherwise, so the line is never empty while a job runs.
 */
export function statusFor(progress) {
  if (!progress) return ''
  const stage = String(progress.stage || '').trim()
  const detail = String(progress.detail || '').trim()
  for (const text of [detail, stage]) {
    for (const [pattern, template] of COUNTED) {
      const m = text.match(pattern)
      if (m) return clip(template.replace(/\$(\d)/g, (_, n) => m[Number(n)]))
    }
  }
  if (!stage) return detail ? clip(detail) : 'Working'
  const known = STATUSES[stage]
  if (known) return clip(known)
  // An unlisted stage: the pipeline's own detail if it wrote one, a plain verb if it did not.
  return clip(detail ? detail : 'Working')
}

/**
 * Seconds as the job rows show them (`00297`): `42s`, `25m`, `5h`, `2d` — the
 * coarsest band that still orders two books at a glance. A missing or negative
 * figure earns no text at all, never a guessed one.
 * @param {number} seconds
 * @returns {string}
 */
export function durationText(seconds) {
  if (!Number.isFinite(seconds) || seconds < 0) return ''
  const total = Math.round(seconds)
  if (total < 60) return `${total}s`
  const minutes = Math.floor(total / 60)
  if (minutes < 60) return `${minutes}m`
  const hours = Math.floor(minutes / 60)
  if (hours < 48) return `${hours}h`
  return `${Math.floor(hours / 24)}d`
}