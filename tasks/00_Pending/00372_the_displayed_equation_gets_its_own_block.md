# The Displayed Equation Gets Its Own Block — Eight of Them in the Book

**Priority:** 00372
**Status:** PENDING
**Stage:** chunk
**Created:** 2026-12-21
**Owner:** Agent

## Goal

Write a displayed equation as its own block rather than as a line of prose, and decide what a converter can render it
as.

## Context

The reader's review of `repaired-00004_Density and Volume.adoc`, 2026-12-21: *"Revise if equations are written
properly in adoc file and whether we can do better. Tell me if there is a limitation to how equations can appear in a
document."*

What was measured, on the reader's own file and the book behind it:

- **The marks are faithful to the page.** Italic runs are written `_…_`, raised runs `^…^` and lowered runs `~…~` —
  `crates/chunk/src/spans.rs` reads the raised position off the page's own spans, and the book carries
  `V T~2~`, so subscripts are already written correctly. `_V_ = π_r_^2^_h` is not a mis-marked subscript: the page sets
  `r` and `h` in italic at the body size, not below the baseline.
- **The multiplication sign is consistent.** **78** bullets across the book, **77** at the body size and **one**
  raised — the single case is `M^•^D/t^2^` on page 18 of chapter 4.
- **No displayed equation anywhere in the chapter.** Page 27's own layout reports **one `display_formula` region and
  two `inline_formula` regions**, and all three arrive inside a prose paragraph.
- **The count over the whole book is eight.** `crates/extract/src/engine/layout.rs` records the label tally:
  `display_formula` **8**, `table` **7**, `aside_text` **42**, `vision_footnote` **76**.

**The limitation, and it is the converter's and not the file's.** AsciiDoc has no equation syntax of its own — an
equation is plain text carrying the book's marks. Typeset mathematics needs a `[stem]` block, and only a converter that
carries math renders it: `asciidocr`'s backends are HTMLBook, an Asciidoctor-style HTML, docx and json, and none
renders mathematics; **Typst** does. Since AsciiDoc is the canonical format and every other format is converted *from*
it, an equation's fidelity belongs to the converter.

## What the work is

1. **Read the eight `display_formula` regions** and write each as its own block, so the equation is not carried as a
   line of prose beside the paragraph it belongs to.
2. **Decide the duplication.** The formula's text is very likely already in the chapter, because the page's text layer
   prints it — so the leg has to say whether the block replaces the prose line or sits beside it. Measured on the page,
   not assumed: page 27's `display_formula` sits at 713,795–791,846 and a `text` region follows at 551,874.
3. **Measure the result on a book**, the way `AGENTS.md` → *Engineering Awareness* requires, and re-measure after.

## The precondition that blocks it

**A decision about what a converter renders.** Eight equations is a small number, and `[stem]` renders only where the
converter carries math — so the block is worth writing once the printed edition has a route that reads it. `00300`
(Tectonic and the LaTeX route) and `docs/markup-formats.md` carry the measured routes.