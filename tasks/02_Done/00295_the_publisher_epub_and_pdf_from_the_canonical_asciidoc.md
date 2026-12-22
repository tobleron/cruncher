# The Publisher — EPUB and PDF From the Canonical AsciiDoc

**Priority:** 00295
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00368`. IN_PROGRESS — 2026-12-19,
  mid-way. The ebook is built and read back externally; **remaining:** step 3 (AsciiDoc → Typst →
  PDF), step 5 (offering the artefacts in the app) and step 6 (the footnotes in both), all re-
  pointed at the canonical edition.
**Aggregated into:** `00368_publish_the_book_is_published_in_two_forms_and_read_by_the_reader.md` (`00368`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** publish
**Created:** 2026-12-15
**Owner:** Agent
**Widened by:** `00305`, 2026-12-15 — the reader asked for AsciiDoc as a presented form
**Renamed by:** the reader, 2026-12-19 — *"task 295 needs to assemble epub and pdf from asciidoc not markdown"*

> **Re-read against the reversed direction, 2026-12-18 (task `00336`), and then re-pointed by the reader,
> 2026-12-19.** The publisher's two artefacts are generated **from the canonical AsciiDoc** (`chunks/*.adoc`) and not
> from a markdown that is itself the source. `00336` made AsciiDoc the stored form — *"it is going to be the main
> format produced from which ANY other format will be converted later"* — and the reader's 2026-12-19 instruction
> names the two artefacts explicitly, so the markdown is an input nowhere in this task. The file was called
> `…from_the_same_markdown.md` and said so in its own goal line; both are wrong now, and the name carries the
> correction so the task file does not have to be re-read to find it.
>
> **The dependency question this settles.** Reading a markdown tree needs a markdown parser, and none is in the
> workspace today. Reading the **canonical** copy does not have to: `crates/chunk/src/syntax.rs` writes every mark in
> both renderings and carries the recognisers back — `is_heading`, `is_item`, `is_figure`, `is_emphasis`,
> `first_heading`, `level_of`, `heading_title` — so the publisher reads the copy with the vocabulary that wrote it.
> `zip` 9.9.0 already writes the ebook and Typst already writes the printed one, so **the two artefacts cost no new
> dependency**, which is the standing rule in `AGENTS.md` → *Rust*.

## Goal

Every assembled book is published as **two artefacts generated from the canonical AsciiDoc by Rust code** — an EPUB 3
that reflows, and a PDF that keeps the original's pagination — and the reader picks which one they are given.

The markdown does not move. It is the **derived** rendering the chat, the index and the app read (`00336`, measured
identical to the last character over the **363** entries — **1 197 323** characters each), and `00291`/`00292` cite
out of it. So the publisher gains nothing from it: it reads the stored form and writes the two artefacts from it.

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
- **`asciidocr` 0.4.0** is the measured Rust route when the canonical copy needs a tree rather than a recogniser —
  MIT, pure Rust, 9 139 downloads, HTMLBook and an Asciidoctor-style HTML backend, docx and json, and **no EPUB and
  no PDF**, so the ebook stays step 1's and the printed edition stays step 3's.

Measured through Pandoc 3.9.0.2 on one chapter, so the artefacts are known before they are built: `-f markdown_mmd
-t epub3` produces a 5 128-byte package with `content.opf`, `toc.ncx`, `nav.xhtml`, a stylesheet and a chapter, and
a figure lands in `EPUB/media/file0.png`. `--epub-cover-image` adds `cover.xhtml`. **`-t pdf` fails** —
`pdflatex: createProcess: find_executable: failed` — which is why the printed edition is Typst and not LaTeX.

## Steps

1. **Write the EPUB from the canonical edition** — `content.opf`, `nav.xhtml`, one XHTML file per chapter,
   `EPUB/media/` for the figures, `zip` for the package. The input is `chunks/*.adoc`, read with the recognisers
   `crates/chunk/src/syntax.rs` carries, so the publisher and the writer share one vocabulary and neither can drift.
2. **Turn the maths on.** `--mathml` was measured working — **6 MathML elements** in `ch002.xhtml`, each with an
   `<annotation encoding="application/x-tex">` fallback — against three `Could not convert TeX math … rendering as
   TeX` warnings without it. So the ebook carries `<math>`, and WebKit renders it natively.
3. **Write the printed edition through Typst** — the canonical AsciiDoc to Typst source, then `typst-pdf` to a PDF.
   The measured cost of converting a *markup* rather than a markdown: Pandoc's `-t typst` **loses the MultiMarkdown
   citations** (`\[\@gelfand1989\]`) and turns the metadata block into `#horizontalrule`, so the citations are
   rebuilt here rather than converted.
4. **Keep the figure's place through the reflow.** `00288`'s rule is what decides it — `syntax::figure` writes the
   macro beside its caption in both renderings, so the ebook obeys the same rule the stored form states, and it is a
   measurement, not an assumption.
5. **Offer both to the reader**, and let `00296` measure how close each artefact is to the original.
6. **Keep `book.adoc` as the source and not as a third artefact** (`00305`). The AsciiDoc edition is the input steps
   1 and 3 read, so there is nothing to generate beside them: the footnotes it carries natively (**79** over the
   **363** entries, against the **192** marker strings and **82** chunks before `00336`) travel into both artefacts
   rather than being written next to them.

**The reader widened this on 2026-12-15** — *"show me an output of the polishing PDF pipeline in its final form as
markdown, epub, and PDF to see the difference between the original and the final polished ones"* — so the published
set is **three** artefacts and the original sits beside them, and the result is inspected with vision in a loop
until the reader accepts it. That is `00303`, which takes this task's output as its input. The reader's 2026-12-19
instruction narrows **the source** of two of the three; the set itself is `00303`'s.

## Verification

- One book publishes to `book.epub` and `book.pdf` from `chunks/*.adoc` with **no external engine** — no Pandoc, no
  TeX, no Python, no Ruby — and no markdown parser, because the source is the copy the writer already wrote.
- The mathematics renders in both: MathML in the ebook, Typst equations in the PDF.
- A figure lands beside its passage in both.
- A footnote in a source book is a footnote in both artefacts, and not literal text in either (`00328` is where the
  markers reach the chunk; the publisher cannot recover one the middle dropped).
- **Neither artefact is generated from the derived markdown** — the two directories carry the same text, so a
  reading of `llm/*.md` and a reading of `chunks/*.adoc` cannot disagree, and the artefacts are built from the
  stored one.

## Notes

- **The stage has no crate yet.** Stage 17 of the plan (`docs/plan-2026-12-15.md` → §2) is the only stage with no
  file owning it; this is that file.
- The reader's own framing: *"it simply costs nothing to produce and gives added value to the user in case they
  decide to delve in a clean ebook rather than a bad quality PDF original."*
- Related: `00293` (the book is assembled — the publisher's input), `00296` (how close the edition is), `00299`
  (the same mathematics in the chat UI), `00336` (the canonical edition is AsciiDoc).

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

**Re-pointed at the canonical edition, 2026-12-19.** `crates/publish` takes a `Chapter { markdown }` and renders it
with `pulldown_cmark`, so the reversal is a change in **what the chapters are made of**, not in the package: the
`Chapter` field carries AsciiDoc and the fragment builder reads it with `crates/chunk::syntax`'s recognisers instead
of a markdown parser. The measured figures above are against the markdown-shaped input and stay as the record of
what was measured; the tests will be re-run against the canonical copy when the input changes, and the count is
reported then rather than assumed.

**Remaining:** step 3 — AsciiDoc → Typst source → `typst-pdf` (citations rebuilt, per the measured Pandoc loss);
step 6 — the footnotes carried into both artefacts (`00305`); step 5 — offering the artefacts in the app. `00303`'s
visual inspection loop takes this output as its input once all three exist.
