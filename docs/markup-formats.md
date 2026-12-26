# The Markup Question — Should the Final Document Be Markdown?

**Written:** 2026-12-15, on the reader's list of twenty formats: *"I need to evaluate if we will need any of those
instead of markdown for our perfect final document."*

## What the document is today, measured

- `crates/chunk` writes **`chunks_adoc/*.md`**, one file per map entry — the archive carries them
  (`tests/fixtures/oracle/*/chunks_adoc/*.md`).
- `ui/frontend` renders them with **`marked` 15** (`ui/frontend/package.json`).
- The parity jobs compare **markdown byte for byte** against the Python reference, which is what made the migration
  measurable (`00249`).
- The chat's evidence is a chunk's text plus its page range (`00291`, `00292`).

So markdown is not a preference here; it is the contract four things already share. Any change of format breaks the
parity comparison, the archive's checksummed chunks, and the renderer at once.

## The twenty, grouped by what they are for

**A. Markdown's own family — the cheapest change, and the only one that keeps the tooling**

| Format | What it adds | Verdict |
|---|---|---|
| **CommonMark** | The spec Markdown is standardised against | **Already the base.** Not a change; it is what `marked` implements |
| **MultiMarkdown** | Tables, footnotes, metadata blocks, citations | The one worth considering: **citations and footnotes are what `00291`/`00292` need** — a page citation is a footnote-shaped thing |
| **Djot** | A cleaner Markdown: real attributes on any element, native tables, footnotes, definitions | **The strongest candidate** if a feature needs structure Markdown lacks. Smaller than AsciiDoc, and its parser is a drop-in for the same reader |
| **Markua** | A book-oriented Markdown dialect (Leanpub) | Book-shaped, but a small ecosystem and no renderer we carry |
| **ModMark / txt2tags / Creole / Textile** | Wiki-era dialects | No advantage over CommonMark for a book, and no reason to break the parity jobs |
| **MediaWiki / DokuWiki** | Wiki markup | Wrong shape: a wiki page is not a chapter |

**B. Structured-document formats — more power, more cost**

| Format | What it adds | Verdict |
|---|---|---|
| **AsciiDoc / Asciidoctor** | Attributes, includes, cross-references, a real toolchain | The most capable, and the heaviest: a Ruby toolchain, and a rewrite of the chunk writer, the renderer and the parity fixtures |
| **reStructuredText** | Directives, roles, a strict parser | Python-flavoured, strict, and unforgiving — a good fit for a Python reference implementation, a poor one for a Rust pipeline |
| **DocBook** | XML, the publishing standard | Correct for a print pipeline, wrong for a chat corpus: every chunk becomes a document tree |
| **Org-mode** | Emacs's format | No reason to depend on Emacs |
| **Markdoc / MDX** | Markdown with JSX components | Attractive for an interactive edition, but the components are React-shaped and the project's frontend is Svelte 5 |

**C. Typesetting and publishing — a different artefact, not a replacement**

| Format | What it adds | Verdict |
|---|---|---|
| **Typst** | A modern typesetting language; compiles to PDF | **The right answer for a printed edition**, not for the chat corpus. If Cruncher ever offers "export the book as a PDF", Typst is the tool — and it consumes markdown-shaped input |
| **LaTeX** | The academic standard | Only if the books are mathematical enough to need it, and it is the heaviest to generate correctly |
| **HTML** | What a reader actually sees | **Already the output**: the UI renders to HTML. It is the rendering, not the stored form |

## The decision, settled 2026-12-15

**One stored form, three published artefacts, and four formats held out with a named trigger each.** This section
replaces the earlier hedged recommendation, and the production-stage section below it is the evidence rather than a
second verdict.

**Amended the same day, on the reader's request** — *"I want to us to use asciidoc as one of the final forms
presented to the user, since it has footnotes that might be useful where in markdown it's not native"* — and
*"Asciidoc can produce epub format … but markdown is still the best for llm comprehension and injestion when
chatting with the ebook for the user's questions."* AsciiDoc was adopted as a **published artefact** and held out as
the **stored form**. The work is `00305`.

**Reversed 2026-12-18, on the reader's request** (task `00336`) — *"cruncher will analyze the PDF with every tool
and procedure available, then it will convert all what it sees INTO asciidoc formatted chunks … After generating
the asciidoc accurately, the markdown will be deduced FROM IT optimized specifically for LLM consumption. Asciidoc
will not be generated upon request, it is going to be the main format produced from which ANY other format will be
converted later."* **AsciiDoc is the stored form and markdown is derived from it**, so the two rows below that held
the distinction apart are discharged: the reopener they each named is the one that fired.

| Decision | What was chosen | Why | What reopens it |
|---|---|---|---|
| **The stored form** | **AsciiDoc** — `chunks_adoc/*.adoc`, task `00336` | The reader's request above, and the reason is the same one that made it a published artefact: footnotes are native, and `^super^script`, `~sub~script`, layout blocks and `:toc:` are too, which CommonMark has no syntax for. Writing AsciiDoc needs no parser, so no toolchain enters the pipeline. **The reopener fired**: the edition is edited and re-published by the reader | The reader turns the edition back into a markdown corpus |
| **Citations inside it** | **MultiMarkdown's syntax** (`[^page-34]`, `(@author)`) | The only dialect feature the finished book needs, for `00291` (the answer cites the page) and `00292` (the reader opens the original there). Measured: `-f markdown_mmd` reads both and `-t commonmark_x` keeps them | — |
| **The ebook** | **EPUB 3** | It reflows, it is what an e-reader reads, and it carries the figures. Measured today: a 5 128-byte package with `content.opf`, `nav.xhtml`, a stylesheet and `EPUB/media/file0.png` | — |
| **The printed edition** | **Typst**, as a Rust crate | `typst` 0.15.1 and `typst-pdf` 0.15.1, 5.3 M and 4.8 M downloads. No TeX tree, no external binary, and it satisfies `AGENTS.md` → *Rust* | The books turn out to carry mathematics |
| **The derived copy** | **CommonMark** — `chunks_md/*.md`, task `00336` | The reader's own second sentence, kept: *"markdown is still the best for llm comprehension and injestion"*. It is **a second rendering of the same blocks**, not a parse of the AsciiDoc — `crates/chunk/src/syntax.rs` writes each mark in the form the directory asks for — so the two cannot disagree about what the book says. Measured over the **363** entries: **1 197 323** characters on both sides, identical to the last character | A reader needs a structure markdown cannot carry |
| **Djot** | **Held out** | It is an *input* format — a cleaner markdown — so its one advantage, attributes on an element, is a storage concern and not a publication one. CommonMark plus an HTML fragment carries the same information today, and switching breaks four contracts | `00280`'s confidence or `00288`'s bounding boxes need to live *on* an element rather than beside it |
| **LaTeX** | **Held out** | No engine installed (`pdflatex: createProcess: find_executable: failed`), and the heaviest format to generate correctly — although it is the **only one whose mathematics is not a conversion**, since `-t latex` carries the input unchanged | *A book whose mathematics uses constructs Typst's equation set does not cover*, measured on that book — *LaTeX, when we can and when we should* |
| **reST, DocBook, Org, Markdoc, MDX, the wiki dialects** | **Held out** | Cost without capability: Python toolchains and strictness, shapes a chapter is not, React-shaped components into a Svelte 5 frontend | — |
| **AsciiDoc, as the *stored* form** | **Taken** — this row's own reopener fired | The reopener it named was *"the reader edits and re-published the book in AsciiDoc"*, and the reader asked for exactly that on 2026-12-18. What it cost is measured rather than assumed: the **16** parity jobs stay (the reader: *"ok then do not delete them"*), `marked` 15 renders the derived markdown and not the corpus, and the archive checksums both directories | — |

**The one sentence that carries it, reversed 2026-12-18:** **AsciiDoc is what the archive holds and what the reader
is given**, and markdown is the derived copy the model ingests. All four are generated from **one assembly** by Rust
code — `crates/chunk/src/syntax.rs` writes the marks in whichever form a directory asks for, `zip` writes the ebook,
Typst the printed one, `asciidocr` the AsciiDoc one — so nothing is adopted as a *replacement* and nothing is a parse
of anything else. What the reversal cost is measured, not assumed: the derived copy is **1 507 bytes smaller** as a
book. The claim that the two copies carry **the same text character for character** is **stale and superseded** — the
figures below it were taken copy against copy, and the reader's ruling of 2026-12-24 is that the canonical copy is
measured against the **source** and not against the markdown, because the grain differs (**1 305** topic files against
**31** chapters). `docs/base_book_rules.md` → *Editions* carries the ruling and the superseded figures.

**The one place the Rust rule could license an external engine, and the measurement that decides it.**
`AGENTS.md` → *Rust* allows an external engine *"only where no Rust equivalent exists"*. For AsciiDoc a Rust
equivalent exists for **parsing** — `asciidoc-parser` 0.31.2 (82 409 downloads) and `tree-sitter-asciidoc` 0.9.0
(113 779) — and for **HTML and docx** (`asciidocr`, 9 139), and **does not exist for EPUB**. So the EPUB-from-
AsciiDoc question is the fork, and it is measured on this machine: **Ruby 2.6.10** is the macOS system Ruby,
**`nokogiri` 1.13.8** is installed as a gem, and **`asciidoctor` and `asciidoctor-epub3` are not**. The reader's
hint — *"Asciidoc can produce epub format"* — is true of **Asciidoctor** and false of **`asciidocr`**, whose
backends are HTMLBook, Asciidoctor-style HTML, docx and json. `zip` 9.9.0 is already in the workspace and measured
producing a 5 128-byte package, so the Rust route costs no dependency and carries the footnotes by hand. Decided in
`00305` step 1; the venv already carries **`python-docx` 1.2.0** and **`lxml` 6.1.3**, which weakens the case for
`asciidocr`'s docx backend.

## The evidence behind the decision — measured, not quoted

**Added 2026-12-15**, on the reader's second question: *"In all cases markdown will be the format that the LLM
ingests … but what I will need the alternatives is when … I need a format that is more NEAT than PDF and can
generate to a clean PDF if needed as a perfect reproduction of the original … I would have recommended the final
markdown converted to epub, but I am not sure if that will be the better choice."*

**The first measurement, and it dissolves the question:** `pandoc 3.9.0.2` is installed on this machine
(`/opt/homebrew/bin/pandoc`), and `pandoc --list-input-formats` / `--list-output-formats` carry **every format on
the reader's list of twenty in both directions** — `commonmark`, `commonmark_x`, `markdown`, `markdown_mmd`, `djot`,
`asciidoc`, `rst`, `docbook`, `org`, `textile`, `muse`, `t2t`, `creole`, `mediawiki`, `dokuwiki`, `typst`, `latex`,
`epub`, `epub2`, `epub3`, `pdf`, `docx`, `odt`, `rtf`, `html`, `jats`, `tei`. The twenty formats are one tool's
conversion table.

**Is it Python? No — and the rule it sits under is `AGENTS.md` → *Rust*.** Measured: `file` reports
`Mach-O 64-bit executable arm64`, and it links libSystem, libz, libiconv, libgmp and libffi — a compiled binary, and
the libgmp/libffi pair is GHC's runtime. **Pandoc is Haskell.** Its standing is the one `_python_scripts/` has: the
*reference* the Rust publisher is measured against, not the product, because `AGENTS.md` permits an external engine
only where no Rust equivalent exists — and for both artefacts one does:

- **EPUB is a zip of XHTML.** `content.opf`, `nav.xhtml`, the chapters and `media/` — and `zip` 9.9.0 is **already in
  the workspace** (`crates/extract` carries it for the DOCX and EPUB readers), reading *and writing*.
- **PDF is Typst, which is Rust.** `typst` 0.15.1 and `typst-pdf` 0.15.1 on crates.io, **5 277 426** and **4 792 197**
  downloads, with `printpdf` 0.13.2 beneath it. No TeX tree, no external binary.

### Is there a Rust alternative to Pandoc itself? Per direction, yes; as one tool, no

Pandoc as a whole is a conversion table across twenty formats, and there is no single Rust crate that is one. But the
product does not need twenty directions — it needs three, and each has a crate, measured 2026-12-15 off crates.io:

| Direction | Rust crate | Downloads | What it is |
|---|---|---|---|
| Markdown → structure | **`comrak` 1.4.0** | 12 074 319 | *"A 100% CommonMark-compatible GitHub Flavored Markdown parser"* |
| Markdown → structure, pulling | **`pulldown-cmark` 0.13.6** | 244 646 642 | *"A pull parser for CommonMark"* |
| HTML → markdown | **`html2md` 0.2.17** | 1 309 526 | The reverse direction, for a page that arrives as HTML |
| EPUB, reading | `epub` 2.1.6 | 339 572 | **Reading only** — there is no writer, which is why `zip` is the answer |
| EPUB, writing | **`zip` 9.9.0** | 396 122 008 | *"reading and writing of zip files"* — **already in the workspace** |
| PDF | **`typst` 0.15.1** + **`typst-pdf` 0.15.1** | 5 277 426 / 4 792 197 | The typesetting route |
| PDF, lower level | `printpdf` 0.13.2 | 4 719 391 | *"reading and writing PDF files"* |
| DOCX, writing | `docx-rs` 0.4.22 | 4 221 174 | *"A .docx file writer"* |

**So the answer to *"why do we need it"* is: we do not need it in the product.** Every figure in the table below was
taken by *running* Pandoc, and that is its whole standing — the measuring stick, the way `_python_scripts/` is the
measuring stick for the Rust pipeline. The product writes an EPUB with `zip`, which is already compiled, and a PDF with
Typst, which is Rust. Nothing is reached through Pandoc at run time.

### What each path actually does, run rather than quoted

| Path | Result, measured 2026-12-15 |
|---|---|
| `pandoc -f markdown_mmd -t epub3` | **Works, zero installs.** A 5 128-byte EPUB: `content.opf`, `toc.ncx`, `nav.xhtml`, a title page, a stylesheet, a chapter file — 9 files, 8 938 bytes |
| the same with a figure | **The image travels.** `EPUB/media/file0.png` sits inside the archive beside the chapter that references it, so `00287`/`00288` survive into the artefact |
| `--epub-cover-image` | A `cover.xhtml` in the package |
| `pandoc -f markdown_mmd -t pdf` | **Fails**: `pdflatex: createProcess: find_executable: failed`. No engine is installed — not LaTeX, not Typst, not WeasyPrint, not wkhtmltopdf |
| `pandoc -f markdown_mmd -t typst` | The text is real (`= A chapter with a footnote#footnote[The note.]`) but **not clean**: the footnote lands on the heading line and the header attribute leaks as raw text |
| `pandoc -f commonmark -t commonmark_x` | Escapes the footnote (`\[\^1\]`) — plain CommonMark has no footnotes, so the input has to be read with the extension |
| `pandoc -f markdown_mmd -t commonmark_x` | The footnote survives **and the header gains an id**: `# A chapter with a footnote[^1] {#a-chapter-with-a-footnote1}` |
| `pandoc -f commonmark_x -t djot` | The attribute is carried **natively**: `{#a-chapter-with-a-footnote}` — which is the one capability CommonMark needs a span or an HTML fragment for |

**The citation syntax is real.** `-f markdown_mmd` reads `(@smith2020)` and `[^1]` and both survive into
`commonmark_x`. That is MultiMarkdown's one advantage over CommonMark, and it is the advantage `00291` and `00292`
need: an answer that cites the page, and a reader who opens the original there.

### EPUB against the PDF — they are not rivals

**EPUB is the better choice for the ebook — and it is not a rival to the PDF, it is the other half.** The reader's
own sentence contains two different artefacts, and separating them is the decision:

- *"a clean ebook"* — **EPUB reflows.** It is what an e-reader reads, it is small, and it carries the figures
  (`EPUB/media/`). It costs nothing to produce, because the tool is installed.
- *"a perfect reproduction of the original"* — **PDF does not reflow.** Fixed layout, the original's pagination, the
  reader's own page numbers, which is what `00291`/`00292`'s citations point at. It needs one engine installed.

So: **generate both from the same markdown, and let the reader pick.** EPUB first, because it costs nothing today;
the PDF when the reproduction is what is wanted, out of **Typst** as a Rust crate — and LaTeX only where the books
carry mathematics.

One check before promising either: EPUB reflows a two-column page into one column, which `docs/Objectives.md` item 8
already allows — but the **figure position** has to survive the reflow, and Pandoc places an image where the markdown
places it. So `00288`'s rule is what decides whether a figure lands beside its passage in the ebook as well, and
that is a measurement rather than an assumption.

## The worst case, measured 2026-12-15: a book that is mostly mathematics

The reader: *"Tell me if djot and/or latex and typst give any advantages over markdown and epub or not assuming
that the original ebook PDF is going to include a lot of math (worst case scenario)."*

Run over one chapter — the quadratic formula, completing the square, a table of conditions, an infinite sum, a
MultiMarkdown citation and a footnote — through `pandoc 3.9.0.2`, every direction:

| Route | What the math becomes | Cost, measured |
|---|---|---|
| `-t epub3`, default | **Nothing.** `Could not convert TeX math … rendering as TeX`, three times — the e-reader shows `$$x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$$` as characters | The weak route, and the one the reader's own doubt landed on |
| `-t epub3 --mathml` | **Real MathML**: `<math>`, `<mrow>`, `<mfrac>`, `<msqrt>`, `<msup>`, `<mi>` — **6 elements** in `ch002.xhtml`, each carrying an `<annotation encoding="application/x-tex">` fallback | **6 416 bytes**, against 6 112 without it |
| `-t html --mathml` | The same MathML inline, `<math display="block">`, 6 elements | Works |
| `-t typst` | **Converted into Typst's own equations**: `frac(- b plus.minus sqrt(b^2 - 4 a c), 2 a)`, `sum_(n = 1)^oo 1 / n^2 = pi^2 / 6`, `^2` superscript, `plus.minus` for `±` | The only route that turns `$…$` into *another language's real math* — and the one that loses the citation (`\[\@gelfand1989\]`) and turns the metadata block into `#horizontalrule` |
| `-t djot` | **The LaTeX source verbatim**, inside `$\`…\``: ``$$`\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}`$$`` | No conversion, so a math engine is still needed downstream; and it duplicated the footnote — `[^1]` **and** `[^2]`, both "Euler, 1770." |
| `-t latex` | **The input, unchanged**: `\(ax^2 + bx + c = 0\)`, `\[…\]`, `\frac`, `\sqrt` | The only format whose math is not a conversion at all — and `pdflatex`, `xelatex`, `lualatex` and `tectonic` are all absent |
| `-f commonmark -t commonmark` | `$ax^2 + bx + c = 0$` stays literal text; the footnote escapes to `\[^1\]` | Which is correct: the stored form holds the source, and the source is what a math engine reads |

**So the answer, one sentence each:**

- **Djot — no advantage, and the math case makes it worse.** Its math is the LaTeX source verbatim, so it buys
  nothing over CommonMark and still needs a renderer. Its attributes are a storage concern either way. **Held out.**
- **LaTeX — the largest advantage, and the one already measured away.** It is the only format whose math is not a
  conversion, because the input *is* the output. But no engine is installed, and `AGENTS.md` → *Rust* permits an
  external engine only where no Rust equivalent exists — Typst is one, and it converted the same four equations.
  **Held out**, with its reopening trigger narrowed to *mathematics beyond Typst's equation set*.
- **Typst — a real advantage, and already the choice.** The only route that converts `$…$` into renderable math, and
  a Rust crate. The measured cost: it does not carry the MultiMarkdown citations, so a math-heavy book needs its
  citations rebuilt rather than converted.
- **The stored form does not change, and the EPUB stops being the weak half.** Math is stored as TeX source, which is
  the right thing to store; the fix is `--mathml`, which works; and MathML is what WebKit renders natively, which is
  what `marked` passes through at the Visual HTML level (`ui/frontend/src/styles/chat.css`, task `00163`).

**One gap this exposed and the plan did not carry:** `ui/frontend/package.json` carries **no math renderer** —
`marked`, `@iconify/svelte` and `jspdf`, nothing else. So a math-heavy book's **chat answers** arrive as TeX source
unless the model is told to emit MathML or a renderer is added. That is the rendering side of what `00283` checks,
and the reader settled it on 2026-12-15: **add a renderer** (`00299`), not a prompt rule — deterministic, and
independent of what the model does on any one answer.

## LaTeX, when we can and when we should — added 2026-12-15

The reader: *"in regards to the Latex format we need a discussion together. Can you elaborate when we can or should
use it?"*

**The one fact that makes the question real:** `-t latex` produces **the input unchanged**. `\(ax^2 + bx + c = 0\)`,
`\[…\]`, `\frac`, `\sqrt` come out exactly as they went in, because the mathematics in a markdown book *is* LaTeX
mathematics. Every other route converts; this one carries. So LaTeX is not merely "the academic standard" here — it
is the **only format that needs no translator for the case the reader named as the worst case**, and that is the
whole of its advantage.

**What stands against it, measured:** no engine is installed — `pdflatex`, `xelatex`, `lualatex` and `tectonic` are
all absent, and `pandoc -f markdown_mmd -t pdf` fails with `pdflatex: createProcess: find_executable: failed`. And
`AGENTS.md` → *Rust* permits an external engine only where no Rust equivalent exists, Typst being one that converted
the same four equations (`frac`, `sqrt`, `plus.minus`, `sum_(n = 1)^oo 1 / n^2 = pi^2 / 6`).

**When we *can*.** As soon as a TeX distribution exists, and the smallest candidate is **`tectonic`** — one
self-contained binary that fetches its own packages — against a ~5 GB tree for TeX Live. Nothing else in the product
is that large, so it would be the biggest external dependency the project could take, and it needs a written reason
beside it in `AGENTS.md` → *Rust*: the same shape Tesseract's has, with `00284` named as the replacement.

**When we *should*.** On the day a book's mathematics goes past Typst's equation set. The named triggers:

- `amsmath` environments — `align`, `cases`, `aligned`, `substack` — and `\operatorname`.
- Packages the equations depend on: `chemfig`, `siunitx`, `tikz`, and `biblatex` with a real bibliography style.
- **A source book that was itself set in TeX** — an arXiv paper, an older academic press — whose own equations are
  already TeX, so reproducing them means TeX. This is the one case no substitute covers, because the fidelity being
  asked for *is* the typesetting.

**When we *should not*.** The case the project is in. The four equations measured are covered by Typst, and both
things the reader wants from a printed edition are served without TeX: **pagination**, which Typst sets, and
**figures in place**, which `00288` decides and `00295` carries into both artefacts.

**What the decision now carries.** The trigger is narrowed from *"a book of formulas the reading leg gets wrong"* to
***a book whose mathematics uses constructs Typst's equation set does not cover*** — measured on that book, not
assumed. So the reopen is a measurement rather than a guess, and `00295`'s step 3 is where it is taken: when a book
is published, the constructs its mathematics uses are recorded beside the artefacts.

## Sources

The repository's own: `crates/chunk`'s output, `ui/frontend/package.json`'s `marked` 15,
`tests/fixtures/oracle/*/chunks_adoc/*.md`, and the parity jobs in `crates/*/tests/*parity.rs`.