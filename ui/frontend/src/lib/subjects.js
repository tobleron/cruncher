// Task 00294: how one subject of a book reads — on a row and in a heading.
//
// The set the pipeline wrote carries a title and, when the endpoint placed it, a start and an end page.
// A subject it did not place keeps its title alone: `crates/chunk/src/keypoints.rs` counts an unplaced page
// as `None` rather than repairing it, so the label says so instead of inventing a range. The row and the
// heading are two renderings of the same fact, which is why both come from here and not from a component.

/** The pages as a pair, or `null` when no page was placed. */
export const pagesOf = (keypoint) =>
  keypoint.pages && keypoint.pages[0] != null ? keypoint.pages : null

/** The row's page label: `pp. 63–75`, `pp. 63` for a single page, `no pages` when none was placed. */
export const pageLabel = (keypoint) => {
  const pages = pagesOf(keypoint)
  if (!pages) return 'no pages'
  const [start, end] = pages
  return end != null && end > start ? `pp. ${start}–${end}` : `pp. ${start}`
}

/** The heading a subject opens under: its title, and its pages when it has any. */
export const headingOf = (keypoint) => {
  const pages = pagesOf(keypoint)
  return pages ? `${keypoint.title} (${pageLabel(keypoint)})` : keypoint.title
}

/** The conversation's title for a subject — the heading, cut to what a tab carries. */
export const subjectTabTitle = (keypoint) => headingOf(keypoint).slice(0, 48)

/** The measurement the card states above the list: how many subjects, and how they were placed. */
export const measureOf = (set) => {
  if (!set) return ''
  const unplaced = set.unplaced || 0
  return `${set.count} subjects, ${set.traceable} with pages${unplaced ? `, ${unplaced} unplaced` : ''}`
}