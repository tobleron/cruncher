// Task 00150: the PDF export. jspdf is imported lazily so the main bundle stays as
// it was — the library only loads when a reader actually exports (398 kB raw,
// 129 kB gzipped, in its own chunk). The transcript module stays a static import:
// it is already in the main bundle, so moving it into this chunk would be pointless.
//
// The renderer walks the same blocks as the Markdown export (`lib/transcript.js`),
// so the two formats cannot drift apart: same headings, same text, same order.

import { toLines } from './transcript.js'

const PAGE = { width: 595.28, height: 841.89, margin: 56, leading: 15 } // A4 in pt
const SIZES = { 1: 18, 2: 14, 3: 12 }

export async function buildPdf(conv, ordinal) {
  const { jsPDF } = await import('jspdf')

  const doc = new jsPDF({ unit: 'pt', format: 'a4', compress: true })
  const width = PAGE.width - PAGE.margin * 2
  let y = PAGE.margin + PAGE.leading

  const newPage = () => {
    doc.addPage()
    y = PAGE.margin + PAGE.leading
  }
  const room = (lines) => y + lines * PAGE.leading <= PAGE.height - PAGE.margin

  for (const block of toLines(conv, ordinal)) {
    if (block.kind === 'rule') {
      if (room(1)) {
        doc.setDrawColor(200)
        doc.line(PAGE.margin, y - 4, PAGE.width - PAGE.margin, y - 4)
        y += PAGE.leading
      }
      continue
    }

    const size = block.kind === 'heading' ? SIZES[block.level] || 12 : 11
    doc.setFontSize(size)
    doc.setFont('helvetica', block.kind === 'heading' ? 'bold' : 'normal')
    const lines = doc.splitTextToSize(block.text || '', width)
    // a heading never sits at the foot of a page alone
    if (!room(lines.length + (block.kind === 'heading' ? 1 : 0))) newPage()
    if (block.kind === 'heading') y += 4

    for (const line of lines) {
      if (!room(1)) newPage()
      doc.text(line, PAGE.margin, y)
      y += PAGE.leading
    }
    y += block.kind === 'heading' ? 2 : 0
  }

  // footer: page numbers, so a printed transcript stays orderable
  const pages = doc.getNumberOfPages()
  doc.setFont('helvetica', 'normal')
  doc.setFontSize(9)
  for (let p = 1; p <= pages; p++) {
    doc.setPage(p)
    doc.text(`${p} / ${pages}`, PAGE.width - PAGE.margin, PAGE.height - PAGE.margin / 2, { align: 'right' })
  }
  return doc
}