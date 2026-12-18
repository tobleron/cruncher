# The Publisher — EPUB and PDF From the Same Markdown

**Priority:** 00295
**Status:** IN_PROGRESS
**Created:** 2026-12-15
**Owner:** Agent
**Widened by:** `00305`, 2026-12-15 — the reader asked for AsciiDoc as a presented form

> **Re-read against the reversed direction, 2026-12-18 (task `00336`).** This task's goal — *"two artefacts generated
> from the same markdown by Rust code"* — keeps its shape and reverses its source: **the publisher's two artefacts
> are generated from the canonical AsciiDoc**, not from a markdown that is itself the source. `zip` already writes
> the ebook from XHTML with no dependency, and Typst writes the printed one, so nothing here needs the markdown as
> an input; where a step did read `chunks/*.md`, it now reads `llm/*.md`, the derived copy, through
> `archive::chunk_dir`. `00305`'s note carries the measurement.

## Goal

Every assembled book is published as **two artefacts generated from the same markdown by Rust code** — an EPUB 3
that reflows, and a PDF that keeps the original's pagination — and the reader picks which one they are given.

`00305` adds a third: **`book.adoc`**, generated from the same chunks, because AsciiDoc carries **footnotes
natively** where CommonMark does not. The markdown does not move — it is the form the reader chats with
(`00291`, `00292`) — so the publisher gains one artefact and one source form, and the three artefacts still come
from one run so they cannot disagree about what the book says.

## Context

The decision is settled in `docs/markup-formats.md` → *The decision*, and the measurement behind it is under
*The worst case, measured 2026-12-15*: a book that is mostly mathematics.

- **`zip` 9.9.0 is already in the workspace** (`crates/extract` carries it for the DOCX and EPUB readers), reading
  *and writing* — so an EPUB is a zip of XHTML with no new dependency. `epub` 2.1.6 is **reading only**, which is
  why `zip` is the answer rather than a second crate.
- **Typst is Rust**: `typst` 0.15.1 and `typst-pdf` 0.15.1 — 5 277 426 and 4 792 197 downloads, with `printpdf`
  0.13.2 beneath it. No TeX tree, no external binary, and it satisfies `AGENTS.md` → *Rust*.
- **Pandoc is the measuring stick, not the product** — Haskell, no dependency at run time, the same standing
  `legacy/scripts/` has.

Measured through Pandoc 3.9.0.2 on one chapter, so the artefacts are known before they are built: `-f markdown_mmd
-t epub3` produces a 5 128-byte package with `content.opf`, `toc.ncx`, `nav.xhtml`, a stylesheet and a chapter, and
a figure lands in `EPUB/media/file0.png`. `--epub-cover-image` adds `cover.xhtml`. **`-t pdf` fails** —
`pdflatex: createProcess: find_executable: failed` — which is why the printed edition is Typst and not LaTeX.

## Steps

1. **Write the EPUB from the chunks** — `content.opf`, `nav.xhtml`, one XHTML file per chapter, `EPUB/media/` for
   the figures, `zip` for the package. Read the markdown with `comrak` 1.4.0 or `pulldown-cmark` 0.13.6.
2. **Turn the maths on.** `--mathml` was measured working — **6 MathML elements** in `ch002.xhtml`, each with an
   `<annotation encoding="application/x-tex">` fallback — against three `Could not convert TeX math … rendering as
   TeX` warnings without it. So the ebook carries `<math>`, and WebKit renders it natively.
3. **Write the printed edition through Typst** — markdown to Typst source, then `typst-pdf` to a PDF. The measured
   cost: Pandoc's `-t typst` **loses the MultiMarkdown citations** (`\[\@gelfand1989\]`) and turns the metadata
   block into `#horizontalrule`, so the citations are rebuilt here rather than converted.
4. **Keep the figure's place through the reflow.** `00288`'s rule is what decides it, and Pandoc places an image
   where the markdown places it — so the same rule is what the ebook obeys, and it is a measurement, not an
   assumption.
5. **Offer both to the reader**, and let `00296` measure how close each artefact is to the original.
6. **Write `book.adoc` beside them** (`00305`), from the same chunks, so the AsciiDoc edition carries the footnotes
   CommonMark cannot. The measured route is **`asciidocr` 0.4.0** — MIT, pure Rust, 9 139 downloads, with an
   **Asciidoctor-style HTML backend** (`-b asciidoctor`) targeting the markup and classes Asciidoctor produces. Its
   backends are HTMLBook, that HTML, **docx** and json: **no EPUB and no PDF**, so the ebook stays step 1's and the
   printed edition stays step 3's. The EPUB-from-AsciiDoc question — Asciidoctor's Ruby toolchain against `zip` 9.9.0
   already in the workspace — is decided in `00305` step 1, and this step takes whichever way it went.

**The reader widened this on 2026-12-15** — *"show me an output of the polishing PDF pipeline in its final form as
markdown, epub, and PDF to see the difference between the original and the final polished ones"* — so the published
set is **three** artefacts and the original sits beside them, and the result is inspected with vision in a loop
until the reader accepts it. That is `00303`, which takes this task's output as its input.

## Verification

- One book publishes to `book.epub`, `book.pdf` and `book.adoc` from the same markdown with **no external engine** —
  no Pandoc, no TeX, no Python, no Ruby.
- The mathematics renders in both: MathML in the ebook, Typst equations in the PDF.
- A figure lands beside its passage in both.
- A footnote in the source book is a footnote in `book.adoc` and is not literal text in the markdown
  (`00305` step 2 is where the markers become footnotes; the publisher cannot recover one the middle dropped).

## Notes

- **The stage has no crate yet.** Stage 17 of the plan (`docs/plan-2026-12-15.md` → §2) is the only stage with no
  file owning it; this is that file.
- The reader's own framing: *"it simply costs nothing to produce and gives added value to the user in case they
  decide to delve in a clean ebook rather than a bad quality PDF original."*
- Related: `00293` (the book is assembled — the publisher's input), `00296` (how close the edition is), `00299`
  (the same mathematics in the chat UI).

## Progress tracking — the EPUB, 2026-12-17 (parallel lane, worktree `../Cruncher-00295`)

Status stays **IN_PROGRESS**: steps 1, 2 and 4 are implemented for the ebook; step 3 (Typst PDF),
step 6 (`book.adoc`) and step 5 (offering the artefacts) remain, named below. Branch
`task/00295-publisher-epub` from the main tree's `4a1b36a5f`; the neighbouring Claude session's
footprint is `crates/chunk` + `crates/cli`, this lane is a new crate (`crates/publish`, stage 17 —
"the stage has no crate yet" ends here) plus its workspace membership line. Nothing else touched.

**Renderer and MathML, measured before chosen.** Bench (2026-12-17) on the format study's chapter:
pulldown-cmark 0.13 and comrak 1.4.0 both leave TeX raw in spans (`math-inline` /
`data-math-style`) — neither emits MathML. pulldown-latex 0.8 (MIT) converts all four study
equations to MathML Core with the `application/x-tex` annotation, and broken TeX is detectable as
parser errors before rendering, so an unparsable span keeps its raw source instead of an error
rendering. (The LGPL `tex2math` the same search surfaced was not taken.) `zip` 9.9.0 — already the
workspace's zip — writes the package; no Pandoc, TeX, Python or Ruby anywhere in the build.

**What `crates/publish` does.** `build_epub(meta, chapters, media) -> Vec<u8>`: `mimetype` first
and stored, `META-INF/container.xml`, `EPUB/content.opf` (escaped metadata, nav item, chapter and
media manifest, spine in caller order), `EPUB/nav.xhtml`, one XHTML per chapter with MathML math
and figures rewritten `figures/…` → `media/…` where the markdown placed them (a cited figure with
no supplied bytes is an error, not a broken image), media packed under `EPUB/media/`. Input is the
assembled edition's shape (`00293`'s chapters in map order) — the entry-reading caller and the
reader-facing offer (step 5) are the remaining wiring, with the `cli` crate in `00326`'s footprint.

**Verification, measured 2026-12-17:** `cargo test -p publish` — 4 passed (package structure with
stored mimetype, MathML + annotation + figure place + hard-break closure, broken-TeX fallback,
missing-media and empty-book errors); clippy clean. The example-built sample book (2 457 bytes)
was read back externally: entry order correct, every XML part (`container.xml`, `content.opf`,
`nav.xhtml`, both chapters) parses as well-formed XML, `mimetype` is first with compress_type 0
(stored), chapter 1 carries `<math>`/`<mfrac>`/annotation/media path/`<br />`.

**Remaining:** step 3 — markdown → Typst source → `typst-pdf` (citations rebuilt, per the measured
Pandoc loss); step 6 — `book.adoc` via `asciidocr` 0.4.0 (`00305`); step 5 — offering the artefacts
in the app. `00303`'s visual inspection loop takes this output as its input once all three exist.