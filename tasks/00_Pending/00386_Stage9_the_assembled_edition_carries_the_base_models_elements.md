# 00386 — Stage 9: the assembled edition carries the base model's elements

**Status:** TO_DO
**Created:** 2026-12-25
**Owner:** Agent

## The comparison

`docs/base_book.adoc` is the look-and-feel every chapter is measured against (task `00379`, the
reader, 2026-12-21: *"Make an extremely compact version of that book that highlights all the possible
elements … of an ebook that should actually be there for the reader to say this is a good looking book"*).
**363 lines, 1 289 words**, and every element in it is one the pipeline must produce.

The assembled edition it was read against: `A_Selection_of_Poetry_by_Rumi_(33p)_8fedaf3929e5fb66`,
re-cut and assembled in this session — **884 lines, 5 244 words**, longest line **575**, none over
2 000.

## The four defects, measured across all four editions

| Element | the base model | the editions |
|---|---|---|
| The title | `= The Name of the Book` | **the file's own name** on all four — `= original`, `= Britannica Volume 7 first 100 pages`, `= David Icke - Who Really Rules The World`, `= Science of Everyday Things - Volume 2 - Real-Life Physics` |
| The document header | ten attributes — author, revision, `:doctype: book`, `:toc: left`, `:toclevels: 3`, `:sectnums:`, `:sectanchors:`, `:sectlinks:`, `:imagesdir:`, the captions, `:lang:`, `:description:`, `:keywords:`, `:edition:` | **0** on the poetry edition |
| A picture | `image::p00001-00.png[Cover of the book, 400, 600]` — a caption and a size | **150** picture lines across the four editions and **0** carrying a caption or a size; the alt text is the literal word `figure` |
| The reader's own names | every group commented, `//` is how the pipeline marks a group it invented rather than found | **80** lines carrying internal names — `// 00000_untitled.adoc`, `[[chapter-00000]]`, `// pages 1-3` — **19, 6, 24 and 31** by edition |

## The one that needs reading before it is ruled

**The verse is written as `|` rows** — **623 of 884 lines**, **70%** of the poetry edition. `lines::block`
puts `|` on every row of a run the page holds apart (`crates/chunk/src/lines.rs`, `MINIMUM` **2**), and
`furniture.rs` names the collision: *"the pipe is two shapes wearing one mark"* (`00382`). The book
carries **no** `----` or `....` delimiters, so whether AsciiDoc renders those rows as verse or as
text is a question the writer answers, not one the reader can see — and `asciidocr` 0.4.0 is
adopted for review only (`AGENTS.md` → *Rust*), so it can be rendered and read.

## The title, fixed and measured (`00386`, step 1)

**The title came off the map's `document`, and a re-cut rewrites it.** `--recut-entry` cuts in place, so the
poetry entry's `map.yaml`, `analysis.json` and `integrity.json` all came back naming **`original.pdf`** — the
archived copy — and the assembled book was titled `= original`.

**The entry's directory is the one name no leg rewrites**, and it carries the document name and the checksum beside
each other (`README.md` → *Archive Entry Format*), so the checksum is read off the last run and the underscores are
read as spaces. Where the directory carries no checksum the map answers, with the extension taken off.

Measured on all four entries after a re-cut and an assembly:

| Entry | the title the edition carries |
|---|---|
| *A Selection of Poetry by Rumi* | `= A Selection of Poetry by Rumi (33p)` |
| *Encyclopedia Britannica*, first 100 | `= Britannica Volume 7 first 100 pages` |
| *Who Really Rules the World* | `= David Icke - Who Really Rules The World` |
| *Science of Everyday Things*, vol. 2 | `= Science of Everyday Things - Volume 2 - Real-Life Physics` |

**`cargo test -p cli --bins` 143 passed, 0 failed**; clippy clean; `cargo build --release` clean.

**The assembled editions carry the re-cut chapters' own measurements**: lines over 2 000 characters are **0, 126, 2
and 86**, longest **575, 10 765, 3 977 and 5 105** — the encyclopedia's **126** being the column rule's effect
(`00385`), measured on the edition and not on the chapters.

## The verse question, settled without a renderer

`crates/chunk/src/lines.rs` names it: *"AsciiDoc has a line block and takes `|` on every line; CommonMark has none,
so the derived copy carries a hard break and the page's own line survives in the rendering the chat reads."* The
derived copy confirms it — the verse renders as **one line per row**, `Lord, said David, since you do not need us,`
over `why did you create these two worlds?`. So the **623** bar rows are the book's own shape and not a defect.

## The document header, written and measured (`00386`, step 1)

**The ten attributes the base model carries, written by the assembler — and only in AsciiDoc.** CommonMark has no
attribute lines, so a `:toc: left` in the derived copy would print as text beside the chapter it belongs to; the
derived copy is measured at **0**.

| Edition | header attributes | picture lines | bare names | doubled paths |
|---|---|---|---|---|
| *A Selection of Poetry by Rumi* | **10** | 1 | 1 | 0 |
| *Encyclopedia Britannica*, first 100 | **10** | 0 | 0 | 0 |
| *Who Really Rules the World* | **10** | 57 | 57 | 0 |
| *Science of Everyday Things*, vol. 2 | **10** | 92 | 92 | 0 |

**`:imagesdir: figures` does the work**, so an AsciiDoc macro carries the bare file name and the attribute names
the folder; the derived copy has no such attribute and keeps the path it was given. Measured on every picture line:
poetry **1 of 1**, physics **92 of 92**, Britannica **0 of 0** resolve, and *Who Really Rules the World* is the
exception below.

**The four the pipeline has no fact for are left out rather than invented** — the author, the language, the
description and the keywords. `analysis.json` carries `document`, `outline`, `page_headings` and `total_pages` and
nothing else, so there is no author to print and no language measured. The tie-break in `AGENTS.md` is accuracy for
the reader, and a header that names a real author is worth more than one that names a guess.

**The line structure does not move**: lines over 2 000 characters **0, 126, 2 and 86**, longest **575, 10 765,
3 977 and 5 105** — the same figures taken before the change, so the header is furniture and not text.

**Measured: `cargo test -p summarize --lib` 49 passed, 0 failed**, the two new tests among them;
`cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo build --release` clean.

## The pictures are cited and not carried (found while measuring)

***Who Really Rules the World* cites 57 pictures and carries 0.** The entry holds no `figures/` folder, and its
`integrity.json` names `figures/*.png` in its scope while its **111** listed files carry none of them — so the
manifest promises the folder and the entry never filled it. The entry dates from **2026-12-14**, before the picture
leg wrote anything into it, and the dangling references are older than this change: the same **57** lines read
`image::figures/p00001-00.png` before the header was written.

**A caption on a picture that is not there is a caption on nothing**, so this belongs to step 2 and not to the
header.

## Steps

1. ~~The document header~~ — **done**, measured above.
2. The pictures: a caption and a size on every one of the **150**, instead of the word `figure` — and the **57**
   *Who Really Rules the World* references that resolve to no file at all.

   **Measured 2026-12-24, and the size half is done.** The **150** is confirmed — **92** on the reference book,
   **57** on the website book, **1** on the poetry book — and **all 150 carry a size**. **Every reference resolves:
   0 missing across all six books**, so the finding above is **stale**: the website entry's `figures/` folder now
   holds **114** files and all **57** of its references land in it, and the reference book's **193**. The **57**
   dangling references were closed by the picture leg, not left open.

   **The caption stands on 92 of the 150, and the 58 are the book's own, not a miss.** **42** on the
   reference book, **15** on the website book, **1** on the poetry book. Checked on the page rather than inferred:
   the reference book's page **11**, which carries an uncaptioned **406×588** picture, prints prose and two running
   heads — `REAL-LIFE APPLICATIONS`, `Points and Graphs` — and **no caption line at all**. So the absence is the
   book's. A caption could only be put on those **58** by inventing one, which the reader's own ruling forbids: a
   name the pipeline generated is not printed (`render_chapter`, the reader, 2026-12-20).

   **The reversal of 2026-12-24 is why the number fell from 92 to 50.** `syntax::figure`'s own measurement: over all
   **31** chapters the canonical copy carried **92** picture citations and **92** caption lines and **all 92** were
   the model's own description word for word, so the canonical copy had no caption of the book's own wherever the
   vision pass had reached. The reader reversed that — *"the markdown chunks hold the model's description of the
   image, and the asciidoc hold just the image and the caption"* — and the **42** lost a caption because the only
   caption they had was the model's.

   **The word `figure` is the plate's own class and not a placeholder.** `Plate::kind.name()` answers `Figure`,
   `Icon`, `PageScan` or `Rule`, and every one of the **150** carried plates is a `Figure`, because `00339` refuses
   the page's design plates — **55** of this entry's **147**. So the alt text is right on all **150** and there is
   nothing to replace it with: the reader's two parts are the author's caption and the description a vision pass
   adds, and the alt text is neither.
3. ~~The internal names~~ — **done**, measured below (`00386`, step 3). The reader receives the book and not the
   pipeline's files. The count is **90**, not the **80** this step was written against, and the reason is the
   measurement: over the six assembled books the comments split **exactly in half**, **90** pipeline file names
   against **90** page ranges, so the two had been travelling together by `Edition::comment` and were not the same
   kind of thing. The file name is the pipeline's own naming — the reader's ruling already puts it *"where the
   pipeline's own naming belongs: the file name and `map.yaml`"* — and the page range is the book's own
   traceability, which the reader retrieves a citation by. **The name stops being printed and the range stays.**
   Measured after: **0** file-name lines on every one of the six books, the **90** page ranges untouched, the
   **719** anchors and **31** chapter headings of the reference book intact, `book.adoc` **1 245 648 → 1 244 712**
   bytes. The scan is unchanged — the library still carries **1** suspicious place, `glossary-inside-prose` **0** —
   and all six entries verify, exit **0**. `cargo test -p summarize` **51 passed, 0 failed**; clippy clean at both
   roots. **The published editions do not move**: `book.epub` **37 504 678** and `book.pdf` **39 818 511** bytes
   before and after, because the published book is built from the chapters and a chapter never carried the name —
   `chunks/00000_Front matter.adoc` opens `= Front matter`. The change lands on the canonical copy and its derived
   rendering, which is where the name was.
4. ~~The four the header leaves out~~ — **the author is done, measured below** (`00386`, step 4); the language,
   the description and the keywords stay out, because no fact in the entry carries them and a guessed one is worth
   less than none.

## The author is the book's own line, and printed where the book states one (`00386`, step 4)

**`docs/base_book.adoc:20-22` prints the author as a plain line under the title**, not as an attribute —
`= The Name of the Book` / `Jane A. Author <jane@example.com>` / `v1.0, 2026-12-22: First edition` — so the
pipeline writes it in the same place and in the same form: `author_of` in `crates/summarize/src/assemble.rs`,
printed by `assemble_book` before the ten attributes and only in AsciiDoc.

**The cataloguing slash is the test, and it is the reason the name is the book's and not the pipeline's.**
*Science of Everyday Things* names its author three ways on one page — `=== edited by NEIL SCHLAGER written by
JUDSON KNIGHT` as a heading, `A Schlager Information Group Book Neil Schlager, Editor Written by Judson Knight`
in running text, and `Science of everyday things / written by Judson Knight, Neil Schlager, editor.` as its own
cataloguing line. Choosing among those is a guess; the slash is the separator a cataloguer uses, so the line after
it is the statement of responsibility the book has already made, and the name is read off it up to the first comma.

**Measured on all six assembled books: one carries an author and five carry none.** Line 2 of each `book.adoc`:
*Science of Everyday Things* `Judson Knight`; *A Selection of Poetry by Rumi*, the three *Encyclopedia Britannica*
entries and *Who Really Rules the World* all `:doctype: book` — unchanged. Rumi's own line,
`*Various translators, sources*`, is not a name and stays out. **The derived copy moves nowhere**: CommonMark has no
title-page block, so the line would print as a paragraph beside the first chapter, and `book.md` still opens
`# Title` then a blank line — while the book's own cataloguing line travels through both renderings, because it is
the book's text.

**The name is capped at four words** (`MAX_AUTHOR_WORDS`), so a sentence that opens with `written by` cannot be
printed as a name. `cargo test -p summarize` **52 passed, 0 failed**, clippy clean at both roots.

**The three left out are the three with no fact behind them.** `analysis.json` carries `document`, `total_pages`
and `outline` and nothing else, and `readback.tsv` carries `page`, `reasons`, `what`, `omits`, `claims`, `seconds`
and `note` — so no entry carries a language, a description or a set of keywords, and the four are left out rather
than invented. What a language would need is the reading leg's own script measurement (`route::non_latin`), which
names a script the `eng` packs cannot read and does not name a language; that is a measurement for `00361`, not a
header attribute the pipeline can write today.

## The gate

The assembled edition carries every element the base model lists, measured element by element on a
book rather than asserted — and the reader's own copy of the book names the book and not the file.