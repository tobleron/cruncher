# The base model is a book, and it is rendered

**Priority:** 00392
**Status:** DONE — 2026-12-22, **rendered, rebuilt as a book, and every internal link resolves**
**Stage:** editorial
**Created:** 2026-12-22
**Owner:** Agent

## Goal

Make `docs/base_book.adoc` the standard the cycle is judged against in fact and not in ambition: a document that can be
**looked at**, that carries the elements the books carry, that **reads as a book**, and whose own references **resolve**.

## Context

**The reader's question, 2026-12-22, through `/grilling`:** *"We need an optimal base_book.adoc to be a guide for the
defects and formatting issues detection. Does the current form look like a polished PDF or EPUB resemblance or not? Help
me perfect this document so that it can be of maximum help to the developing agent while crafting the rules that will
reproduce a beautiful, pretty ebook in adoc."*

**The measurements the round was put on**, all taken before the questions were asked:

- **18 of the 20 elements** the check counts were carried, read off the model with the same function that reads a
  chapter. The two it did not carry were **question marks (0)** and **indentation (0 indented lines)**.
- **Indentation is the element the books carry most**: **330 of 365** pages on *Science of Everyday Things*, **95 of 100**
  on *Encyclopedia Britannica*, **24 of 33** on *A Selection of Poetry by Rumi* — and the reader's own definition of a
  clean book names *"proper indentation"*.
- **The file had never been built.** The command in its own header is Asciidoctor, which this machine does not have, and
  the only renderer in the workspace was a parser that reports counts. So *"looks like an ebook"* had been judged
  without anyone seeing the file rendered.
- **Three internal links were dead and one printed literally** — `<<tables>>`, `<<glossary>>` and `<<ref1>>` resolved to
  no anchor, and `xref:bibliography[Bibliography]` came out as plain text. The parser reported **two** warnings, which
  under-counted: the `xref:` form is not a warning, it is a mark that never became a link.
- **The model's only all-caps multiword line was a `//` comment**, so the `capitals` element was carried by scaffolding
  the reader never sees.

**The four rulings, 2026-12-22**, each put as multiple choice with its measurement behind it:

| Question | The reader's answer |
|---|---|
| Render it, or judge it as source? | **Render it with the Rust renderer** |
| The two missing elements? | **Add indentation only** — question marks stay out |
| A book, or a catalogue? | **Make it a book** |
| Its own warnings — fix or record? | **Fix both now** |

## What changed

- **`crates/chunk/Cargo.toml`** — `asciidocr` **0.4.0**, MIT, pure Rust, as a **dev-dependency and never in the
  pipeline**, beside `asciidoc-parser`. **`default-features = false`**: the crate's defaults pull its CLI and its DOCX
  backend, **29** packages, and a renderer needs neither, so the tree comes in at **7**.
- **`crates/chunk/examples/render_book.rs`** — new. Parses the file with `asciidocr` and writes Asciidoctor-style HTML.
  The renderer emits the same classes and structure Asciidoctor produces and **ships no stylesheet**, so the tool carries
  one written against the classes a render actually emits — measured off the page, not taken from taste — which makes the
  page an **approximation of the look** and not the look Asciidoctor would give. It reports every picture with no file
  beside it, and takes the picture directories as arguments so the model keeps the path a book would carry.
- **`crates/editorial/examples/model_elements.rs`** — new. Prints `check::inventory` over the model and nothing of its
  own, for the reason `page_elements` prints `page_side::read`: a second copy of the list drifts the first time an
  element moves. **The figure it reports is the ceiling on the check** — an element the model does not carry is one no
  chapter can be short of.
- **`crates/chunk/examples/asciidoc_check.rs`** — the section-level reading was the bug, and not the file. Its guard,
  `!trimmed.starts_with("==")`, excluded every deeper level, so the list could only ever hold ones and reported
  `[1, 1, 1, 1, 1, 1]` for a file carrying **five** levels. A block delimiter is `====` with nothing after it and a
  heading is `==== Title`, so the space decides it.
- **`docs/base_book.adoc`** — rebuilt as a book. **532 lines / 16 130 bytes**, up from **411 / 11 632**, **185** blocks up
  from **153**. The fourteen numbered sections that listed the elements are gone and every element now sits in the
  chapter a printed edition would put it in: the heading levels inside Chapter One, the tables and figures inside
  Chapter Two where the text refers to them, the verse inside a chapter that prints verse, the rubrics under a heading
  that carries them. **Indentation is carried** — **4** lines, written in the form measured rendering as a set-off
  passage and not as flattened prose. **The all-caps line is in the book** and not in a comment, as a side panel's own
  title. **Every anchor is declared**: `[[bibliography]]` and `[[glossary]]` were missing altogether, which is why those
  two links were dead, and `[[tables]]` moved off the heading's own line onto a line of its own.

## Verification

- **`19 of 20` elements carried**, up from **18** — `model_elements` run on the file. `indentation` **4**, `capitals`
  **5**, `symbols` **39** where it was **1** (the em dashes inside a comment), `headings` **32**. The one element left out
  is `question_marks`, which is the reader's choice and not an oversight.
- **`0` parser warnings**, down from **2** — `asciidoc_check` run on the file.
- **Every internal link resolves.** Six `href="#…"` targets audited against the `id`s the page carries: **6 OK, 0 dead**,
  where three were dead and one printed literally before.
- **The heading levels are read off the source**: `[1, 2, 3, 2, 2, 2, 2, 1, 2, 3, 4, 5, 2, 2, 2, 3, 3, 3, 3, 2, 2, 1, 2,
  2, 2, 2, 1, 1, 1, 1, 2, 2]` — **32** headings, levels one to five, running in order. The renderer emits `h1` **1**,
  `h2` **23**, `h3` **6**, `h4` **1**, `h5` **1**.
- **Both cited pictures resolve** against two archive entries' figure directories — the cover on one book's pages and the
  figure on another's, which is why the tool takes more than one directory.
- `cargo build -p chunk --example render_book` and `cargo run -p editorial --example model_elements` both clean.

## Steps

1. **Wire the renderer as a review-only dependency.** `crates/chunk/Cargo.toml` — done.
2. **Build the page.** `crates/chunk/examples/render_book.rs` — done.
3. **Read the model with the check's own function.** `crates/editorial/examples/model_elements.rs` — done.
4. **Fix the tool's heading reading.** `crates/chunk/examples/asciidoc_check.rs` — done.
5. **Rebuild the file as a book, with the four rulings.** `docs/base_book.adoc` — done.
6. **Re-take the check on all six live entries**, so the wider standard is measured against the books and not asserted
   to be neutral — done, and the result is a **rise**: **124 → 193** named defects, held unchanged at **461**.

## Notes

- **The wider standard raised the count, and the rise is the standard's and not the books'.** **`indentation` 67** rows
  appear across the six entries, which is the whole of **124 → 193**, and the held count did not move at all. The reader
  chose to add the element, so the cost is stated here rather than left to be discovered: a standard is the reference, so
  every element added to it becomes an absence somewhere.
- **The anchors had to sit under the style line and not above it.** Measured on four shapes: `[[name]]` with a `[style]`
  line between it and the heading attaches the anchor to the **preceding** section, so the Appendix carried the
  bibliography's id and the References section carried the glossary's — both links went to the wrong page. The style line
  above the anchor attaches correctly and keeps the section's own class. With no style line, either form works.
- **The appendix prints its own label**, so the title carries the subject and not the letter. Written with the label in
  the title the page printed it twice: *"Appendix A: Appendix A: Tables of Constants"*.
- **Three defects were found while producing the work and are fixed and reported, not filed** — the heading-level
  reading above, and two in the new tool: an unbounded argument range (`(3..)`) walked forever because an argument past
  the end returns nothing for `filter_map` to stop on, so the render hung on a five-line file; and the picture directories
  were joined onto the model's own folder, which gave `docs/archive/…` and reported a picture that was there.
- **The bibliography entry anchor is not rendered.** `* [[[ref1]]]` is a real book convention and the Rust renderer does
  not produce an `id` for it, so the reference now points at the section and the reason is written beside it in the file.
- **The renderer does not generate a contents page.** `:toc:` is one of the attributes the crate names as unimplemented,
  so the model's own statement that the contents is generated by `:toc:` is true of Asciidoctor and false of this page.
- **The conditionals are also unimplemented**, so the three `ifdef` / `ifndef` / `ifeval` passages are not what a printed
  edition would show; they stay in the file because the reader's own build carries them.
- **Cross-linked:** `00380` carries the check's figures and the page-side ruling; `00390` is the caption mark this file
  already writes; `00391` is the picture count.