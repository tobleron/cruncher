// The citation as the reader's own link (`00368`, criterion 1, from `00292`).
//
// The reader, 2026-12-15, item 11: *"show the reference of the page number accurately to the user connected to the
// original ebook so if the user decides to go to that page and read it they will find the topic."* The retrieval
// already carries the page on the row it ranks, so this module is the only thing between a hit and the book.
//
// **The file is the archived original and not a render** (`ui/src/originals.rs`): the reader is handed the file the
// pipeline read, and the browser's own viewer opens it at the page. `page=` is the fragment that viewer reads, so no
// renderer is in the bundle and no page is re-implemented here.
//
// **A row with no page says so, and a page is not invented for it.** Measured over the six live entries: the search
// rows carry `page_range` on **0 of 4** and **3 of 754** chunk files carry one in their own head, while `map.yaml`
// carries **1 604** page lines — so the page lives on the map and most rows do not reach it. The card names that
// rather than opening page 1 and letting the reader believe it.

/** The entry's own original, served by `ui/src/originals.rs`. */
export const originalUrl = (name) => `/api/library/${encodeURIComponent(name)}/original`

/** The original opened at a page, which is what the browser's viewer reads. */
export const pageUrl = (name, page) => `${originalUrl(name)}#page=${page}`

/** The leading ordering tokens of a chunk file's stem: `chunk`, and the numeric prefix. */
const isOrdering = (part) => part === 'chunk' || /^\d+$/.test(part)

/** Where a file's own name starts — the first part that is neither `chunk` nor a number. */
const firstNamed = (parts) => parts.findIndex((part) => !isOrdering(part))

/**
 * The chapter as the reader sees it, and the title when the row carries one.
 *
 * The same cleaning `ui/src/library.rs` runs on a chunk's own name: the `chunk` word and the numeric prefix order the
 * files and the extension says nothing, so neither is shown, and `_` stands for a space.
 */
export const chapterName = (row) => {
  const titled = (row.title ?? '').trim()
  if (titled) return titled

  const parts = (row.chunk ?? '').replace(/\.(md|adoc)$/, '').split('_')
  const at = firstNamed(parts)
  const named = at < 0 ? [] : parts.slice(at)
  const cleaned = named.join(' ').replace(/\s+/g, ' ').trim()

  return cleaned || (row.chunk ?? '')
}

/** The page a citation opens the original at, and `null` where the row carries none. */
export const citedPage = (row) => {
  const range = row.page_range
  return Array.isArray(range) && range.length > 0 && Number.isInteger(range[0]) ? range[0] : null
}

/** Whether a row can be opened at a page — the card's own gate, and the reason it says so otherwise. */
export const opensAt = (row) => citedPage(row) !== null

/** The span a row's page line prints, in the shape the Search card already used. */
export const pageLabel = (row) => {
  const range = row.page_range
  if (!Array.isArray(range) || range.length < 2) return ''
  return `pp. ${range[0]}–${range[1]}`
}