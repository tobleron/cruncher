// The schematic beside each UI layout option (task 00172).
//
// Same language as `pairmarks.js` (task 00168): every path is drawn on a **24 × 24 grid**,
// `fill="none"` and `stroke="currentColor"`, so the figure inherits the palette's foreground
// and stays monochrome on all 17 themes — no fixed colour anywhere in it.
//
// The drawing is the window seen from above: the chat column on the left, the right-hand
// region on the right, and the bars in it at the widths the mode actually gives them. The
// proportions are the ones `uiModes.js` measures, so the picture and the geometry cannot
// drift apart — the reader is choosing a shape, and the shape is drawn.

const MARKS = {
  // Split 5 : 3 — a wide Study Notes bar beside a narrower jobs bar.
  split: [
    'M2 4h9v16H2z',
    'M12.6 4h5.44v16h-5.44z',
    'M18.74 4h3.26v16h-3.26z',
  ],
  // Even split — two bars of the same width.
  even: [
    'M2 4h9v16H2z',
    'M12.6 4h4.35v16h-4.35z',
    'M17.65 4h4.35v16h-4.35z',
  ],
  // Notes off, narrow — the chat runs to a compact jobs bar.
  notesNarrow: [
    'M2 4h15.6v16H2z',
    'M18.3 4h3.7v16h-3.7z',
  ],
  // Notes off, wide — the chat runs to the even-split width.
  notesWide: [
    'M2 4h12.7v16H2z',
    'M15.4 4h6.6v16h-6.6z',
  ],
}

export function layoutMarkFor(id) {
  return MARKS[id] || MARKS.split
}