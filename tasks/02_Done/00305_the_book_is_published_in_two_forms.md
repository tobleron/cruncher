# The Book Is Published in Two Forms — the Stored AsciiDoc to Print, the Derived Markdown to Chat

**Priority:** 00305
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00368`. TO_DO
**Aggregated into:** `00368_publish_the_book_is_published_in_two_forms_and_read_by_the_reader.md` (`00368`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** publish
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Keep **markdown as the form the LLM reads** and make **AsciiDoc the form the reader is handed** — with the footnotes
that markdown does not carry natively surviving the trip, and with the EPUB question decided on measurement rather
than on the hint that "Asciidoc can produce epub".

> **Re-read against the reversed direction, 2026-12-18 (task `00336`).** The reader's own goal line — *"markdown as
> the form the LLM reads"* and *"AsciiDoc the form the reader is handed"* — is **still right**, and the plan's own
> sentence is what reversed: *"Asciidoc will not be generated upon request, it is going to be the main format
> produced from which ANY other format will be converted later."* So **AsciiDoc is the stored form** and the
> markdown is the **derived copy** the chat, the index and the app read. What this task asked for survives whole:
> the footnotes are native (`footnote:[…]`, **79** of them over the **363**, against the **192** marker strings and
> **82** chunks before), and the EPUB question is still decided on measurement rather than on the hint. What changes
> is the direction: `book.adoc` is no longer derived *from* the markdown — both are written from one assembly by
> `crates/chunk/src/syntax.rs`, and the two copies carry **the same text character for character** over the book.

## Context

The reader, 2026-12-15:

> *"Just like we decided we will use typst for final polished PDF I want to us to use asciidoc as one of the final
> forms presented to the user, since it has footnotes that might be useful where in markdown it's not native.
> Integrate this request into the tasks and update what is necessary."*

and, the same day:

> *"Hint: Asciidoc can produce epub format as far as I am concerned so this might save you some time instead of
> converting from the limited markdown (no footnotes), but markdown is still the best for llm comprehension and
> injestion when chatting with the ebook for the user's questions."*

Both halves are right about the shape and one is wrong about the toolchain, and the measurement below is the part
that decides the work.

## Measured 2026-12-15

### Markdown is already the settled stored form, and the reader's second sentence restates it

`docs/markup-formats.md` → *The decision, settled 2026-12-15* chose **CommonMark** as the stored form because it is
the contract four things already share: `crates/chunk` writes `chunks/*.md`, `marked` 15 renders it, the parity jobs
diff it byte for byte, and the archive checksums it. `00291` (the answer cites the page) and `00292` (the reader
opens the original there) read citations out of it. So the chat side of the reader's request is **not new work** —
it is the standing decision, and it stays.

**Nothing in the workspace parses markdown today.** A grep over `crates/*/Cargo.toml` and `crates/*/src/*.rs` for
`comrak` and `pulldown` finds **no match**; `comrak` 1.4.0 is a candidate in `docs/markup-formats.md`, not a
dependency. The chunk writer emits markdown as string formatting. That matters here: a markdown → AsciiDoc writer
has no parser to build on, so it is a writer over the chunk's own lines, not a conversion between two trees.

### Footnotes are preserved but not rendered

- `crates/editorial/src/prompt.rs:17` tells the pass-1 model: *"Preserve every sentence, fact, name, number,
  quotation, **footnote marker**, heading, list item, table cell, and ordering."* — so the markers arrive.
- `crates/extract/src/engine/map/metadata.rs:163` recognises `^(?:endnotes|end notes|footnotes)` as a heading.
- `crates/extract/src/engine/structure/typography.rs:138` notes that bold footnote entries begin with a number.
- **CommonMark has no footnote syntax**, so a `[^1]` marker in the chunk is literal text. Measured in
  `docs/markup-formats.md`: `pandoc -f commonmark -t commonmark_x` **escapes** it (`\[\^1\]`), and
  `pandoc -f markdown_mmd -t commonmark_x` keeps it (`[^1] {#a-chapter-with-a-footnote1}`).

So the markers reach the polished markdown and then stop being footnotes. That is the defect this task fixes, and it
is upstream of the publisher: a format change at the end cannot recover a footnote the middle dropped.

### The AsciiDoc route, by crate

| Crate | Version | Downloads | What it is | Backends |
|---|---|---|---|---|
| **`asciidocr`** | 0.4.0 | **9 139** | *"A pure-Rust CLI and library for processing and converting asciidoc files"*, MIT, edition 2024 | **HTMLBook** (default HTML), **Asciidoctor-style HTML** (`-b asciidoctor`), **docx** (`docx-rs` 0.4.22), **json** |
| `asciidoc-parser` | 0.31.2 | **82 409** | Parser for the AsciiDoc format | parse only |
| `tree-sitter-asciidoc` | 0.9.0 | **113 779** | The tree-sitter grammar | parse only |
| `acdc-parser` | 0.11.0 | 7 789 | An AsciiDoc parser | parse only |
| `asciidoc-html5` | 0.2.3 | 1 231 | An HTML5 renderer | HTML only |
| `adocers` | 0.3.2 | 84 | HTML **or PDF** with source-anchored diagnostics | HTML, PDF — 84 downloads, too young to take |

**`asciidocr` has no EPUB backend and no PDF backend.** Its manifest lists `docx-rs`, `minijinja`, `jiff`, `regex`,
`serde`; its dev-dependencies carry `zip` 9.0.5 — the same `zip` the workspace already has. So the reader's hint is
**true of Asciidoctor and false of the Rust route**:

| Route | EPUB from AsciiDoc | Footnotes native | In Rust | On this machine |
|---|---|---|---|---|
| **Asciidoctor (Ruby)** + `asciidoctor-epub3` | **yes** | yes | **no** | Ruby **2.6.10** is the macOS system Ruby; `nokogiri` **1.13.8** is installed as a gem; **`asciidoctor` and `asciidoctor-epub3` are not** |
| **`asciidocr`** (pure Rust) | **no** | yes | **yes** | nothing to install — MIT, no native dependency |
| **`zip` 9.9.0** (already in the workspace) | yes, by hand | no — the footnotes are the writer's | yes | measured: a **5 128-byte** package with `content.opf`, `toc.ncx`, `nav.xhtml`, a stylesheet, a chapter and `EPUB/media/file0.png` |

`AGENTS.md` → *Rust* is the rule the fork has to be decided under: *"A stage is a Rust crate. An external engine is
allowed only where no Rust equivalent exists, and the reason is written down beside it."* A Rust equivalent exists
for **parsing** AsciiDoc (82 409 and 113 779 downloads) and for **HTML and docx** (9 139), and **does not exist for
EPUB**. So the EPUB leg is the one place the rule could license an external engine, and it is the one place the
reader's time-saving argument actually bites.

### The venv already carries a DOCX route, which changes what the docx backend is worth

`portable_tools/venv_data_cruncher` holds **`python-docx` 1.2.0** and **`lxml` 6.1.3**. So `asciidocr`'s docx
backend is not the only route to a word-processor file, and the argument for the docx backend is weaker than it
looks.

## The shape this asks for

```
chunks/*.adoc    AsciiDoc — the stored, canonical edition (`00336`): footnotes, images, tables   (settled, unchanged)
      │
      ├──► book.epub    `zip` 9.9.0, read with `crates/chunk::syntax`'s recognisers — `00295` step 1
      ├──► book.pdf     Typst 0.15.1, from the same input — `00295` step 3
      └──► book.html    asciidocr's Asciidoctor-style HTML backend — step 4 below

      ══ the same blocks, a second rendering ══
llm/*.md         markdown — the derived copy: the chat, the index, the app; identical to the last character
```

**Nothing is derived from the markdown any more.** Both copies are written by `crates/chunk/src/syntax.rs` from one
assembly, and they carry the same text character for character over the book — measured over the **363** entries:
**1 197 323** characters each. So the publisher reads the stored one and the two directories cannot disagree about
what the book says.

## Steps

1. **Decide the EPUB leg, on the table above**, and write the reason beside it under `AGENTS.md` → *Rust*. The
   recommendation is the **Rust one** — `zip` 9.9.0 is already in the workspace and measured producing a package, so
   the EPUB costs no dependency and the footnotes are carried by the writer rather than by a toolchain. The counter-
   argument is the reader's: Asciidoctor's EPUB is the format's own, and `asciidoctor-epub3` needs two gems on a
   machine whose Ruby is 2.6.10.
2. **Write the footnote leg before the publisher**, because the publisher cannot recover what the middle dropped:
   the markers the editorial pass preserves (`crates/editorial/src/prompt.rs`) have to become footnotes somewhere
   between the chunk and the published form. **The route is `00336`'s, not `comrak`'s** — `crates/chunk/src/syntax.rs`
   writes `footnote:[…]`, which is AsciiDoc's own syntax, so the markers reach the stored form natively (**79** over
   the **363** entries, against the **192** marker strings and **82** chunks before). `comrak` 1.4.0 carries GFM
   footnotes but parses the *derived* copy, which is downstream of this leg and is not where the marker is carried.
3. **Take the source as given** — `chunks/*.adoc` is written by `crates/chunk/src/syntax.rs` (`00336`) and the
   publisher reads it, so `book.adoc` is no longer a third artefact generated beside the others. What remains here is
   carrying the footnotes it already holds into the EPUB and the PDF, which step 2's leg makes possible.
4. **Present the AsciiDoc form as HTML**, through `asciidocr`'s `-b asciidoctor` backend, which targets the markup
   and classes Asciidoctor produces — so the format's own stylesheets apply and the artefact is what an Asciidoctor
   user would expect.
5. **Carry the figures**, which `00286` step 2 found are mostly not figures: 88.6 % of the library's image objects
   are page scans or rules. An AsciiDoc image macro beside a caption is leg A's floor, and `00287` is where it is
   built.
6. **Update the four places that name the published set** so they do not drift: `00295` — **done 2026-12-19**, the
   file is now `00295_the_publisher_epub_and_pdf_from_the_canonical_asciidoc.md`; `00303`, `GLOSSARY.md` →
   *the published artefacts*, and `docs/markup-formats.md` → *The decision* still name the markdown as the source.

## Verification

- The published set is **markdown, AsciiDoc, EPUB, PDF** beside the original, and `00303` inspects all four.
- A footnote in a source book appears as a footnote in the AsciiDoc and is not literal text in the markdown.
- `AGENTS.md` → *Rust* carries the EPUB decision with its reason beside it, whichever way it went.
- `book.adoc`, `book.epub`, `book.html` and `book.pdf` come from one run over one book, and the three carry the same
  chapters.
- **No artefact is generated from the derived markdown** — the publisher reads `chunks/*.adoc`, and no markdown parser
  is in the build to read the other copy with.

## Notes

- **Nothing is downloaded without the reader's approval** (`00279`), and the two gems Asciidoctor's EPUB route needs
  are downloads. `asciidocr`, `comrak` and `zip` are crates, not assets, and the approval rule does not bind them.
- **One stored form, several published artefacts** is the shape `docs/markup-formats.md` already settled; this task
  adds one artefact and one source form, not a second stored form.
- The parity jobs compare **markdown byte for byte** against the Python reference, so nothing in this task may
  change what `crates/chunk` writes.
