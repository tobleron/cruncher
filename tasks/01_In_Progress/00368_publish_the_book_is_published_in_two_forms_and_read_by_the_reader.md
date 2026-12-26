# The Book Is Published in Two Forms and Read by the Reader

**Priority:** 00368
**Status:** IN_PROGRESS — 2026-12-26, **criterion 1 worked**: the citation opens the original at the page it names. Aggregated 2026-12-19 from the pending queue so the finished edition is one job with one measure.
**Stage:** publish
**Created:** 2026-12-19
**Owner:** Agent

## Goal

**The reader is handed the finished book and can read it** — it is published in the forms the reader picks, generated
from the canonical edition with no external engine, and the reader can walk it in the app: open the original at a
cited page, review the pages the pipeline is least sure of, and run it past at a set rate.

## Context

**Aggregated from five task files**, remarked and moved to `02_Done/` rather than edited:

- `00292_open_the_original_at_the_cited_page.md`
- `00295_the_publisher_epub_and_pdf_from_the_canonical_asciidoc.md`
- `00298_the_reader_reviews_the_troubling_areas.md`
- `00305_the_book_is_published_in_two_forms.md`
- `00316_speed_reading_runs_a_paragraph_at_a_time.md`

**The reader's method, 2026-12-19:** *"Aggregate these tasks into as few tasks as possible with new task numbers and
move the old file pending tasks into done with remark inside them that they were aggregated."*

**Why these five are one task.** They are one thing — **the reader's own contact with the finished book** — read at
five points: the two artefacts it is published as (`00295`, `00305`), the citation that opens the original at the page
(`00292`), the review loop over the pages the pipeline is least sure of (`00298`), and the second reading mode
(`00316`). Every one of them is measured on an assembled book, so splitting them would leave five tasks each
reporting on the same edition.

**The stage it spans.** The file names `publish` as its first stage, which is the rule for a spanning task; the app
work is `00292`, `00298` and `00316`, and it is named here rather than filed as a second stage (`tasks/_Tasks.md` →
*The Thirteen Stages*).

**The standing decision this inherits.** The stored form is **AsciiDoc and it is canonical**, and every other format
is converted from it — the reader, 2026-12-19: *"it will be used as the cannonical format from which all formats will
be converted, to pdf, to epub, to markdown, to any format."* `AGENTS.md` → *Rust* carries the measured routes and the
EPUB decision with its reason beside it.

## Progress

- [ ] **A citation is a link that opens the original at the cited page** — `00292`'s own criterion: three answers,
  each citing a page, each opening that page in the original and showing the topic, with the chapter name beside it.
  The two cases are handled — a page read by OCR and a page with a text layer — and a compressed entry's original is
  resolved out of its payload first.
- [ ] **One book publishes to an ebook and a printed edition from the canonical edition, with no external engine** —
  `00295`'s own criterion: no Pandoc, no TeX, no Python, no Ruby, and no markdown parser, because the source is the
  copy the writer already wrote. The mathematics renders in both — MathML in the ebook, the equation set in the
  printed edition.
- [ ] **The review loop raises the score** — `00298`'s own criterion: a book whose review queue is non-empty,
  reviewed, re-scored, and whose edition scores **higher than before**, with the repaired regions recorded in the
  archive entry and the leg named.
- [ ] **The published set is four forms beside the original** — `00305`'s own criterion: markdown, AsciiDoc, EPUB and
  PDF, all four inspected by the same sweep, and a footnote in a source book appears as a footnote in the AsciiDoc
  and is **not** literal text in the markdown.
- [ ] **Speed reading runs a paragraph at a time** — `00316`'s own criterion: the assembled edition's paragraphs run at
  a set rate, one at a time, in the document's own order; a pause holds the paragraph and resuming continues at the
  same rate from the next one; the window is a mode of its own and follows the app's motion rules.
- [ ] **All five are measured on the same assembled book in one pass**, so the figures come from one edition rather
  than five runs that could assemble differently.

## The printed edition builds, and the pictures agree — 2026-12-23

**The second progress item's printed half was failing.** `book.adoc` declares `:imagesdir: figures` and cites its **92** figures by bare name, which is correct AsciiDoc — the assembly strips `image::figures/` for exactly that reason — but the print took the path through verbatim, so Typst searched the entry root and **failed on line 21**, the first figure: `file not found (searched at …/p00002-01.png)`.

**Measured both sides.** Without the attribute the build fails; with it the book compiles to **40 087 208 bytes** carrying **976** image objects and **276** XObjects (`crates/publish/src/pdf.rs`, 15 tests passing, clippy clean). The printed edition exists for the first time.

**The alt is the first positional argument**, because the carried book writes `image::p00002-01.png[figure, 2483, 1031]` and a dimension left in the alt is a size printed as a caption.

**And the two copies agree on every picture — 92 on each side:**

| | Count |
| --- | --- |
| Pictures cited in the canonical copy (`image::`) | **92** |
| Description lines in the derived copy | **92** |
| Description lines in the assembled book | **92** |
| Entries in `figures/descriptions.json` | **92**, written by **Gemma-4-E4B-Q6_K_P** |
| Picture files in the entry | **96** — **4** cited by none |

So the derived copy does carry the pictures, **in the form the reader chose** (`00336`, 2026-12-18: the markdown for the model carries no images but keeps the author's caption and the description). A first reading of the assembled book reported it as carrying none, and the count corrected it.

**The question this left for the reader — answered, 2026-12-24.** The ebook was built from the one markdown, so it carried **92 descriptions and no images**. The reader: *"the asciidoc, epub, and PDF must resembled the original ebook as far as preserves meaning, so the picture and caption stay on them … On the markdown chunks there is no picture because it will later be used to embed the text into an embedding ai model for full comprehension of the material so only the image description and the caption are included in the markdown."*

**So the ebook is built from the canonical copy**, which is what this task's own criterion already said — *"One book publishes to an ebook and a printed edition **from the canonical edition**"* — and the code was behind it. Measured on the same book the same day: the ebook held **96** picture files, **0** image tags and **92** description lines, against the printed edition's **184** image objects over the same **96** pictures. The printed edition already read the canonical copy, so the two artefacts disagreed about one book.

The rule is written into `docs/CRUNCHER_REQUIREMENTS.txt` §4 as a table over the four forms, because that is the file an agent works to and the four forms are what it governs.

**And the descriptions are the resident model's own.** All **92** were written by **Gemma-4-E4B-Q6_K_P**, the model loaded today, and the standard's trust rule is that a vision pass is trusted only after the reader's eyes have confirmed it — **0 agreeing** out of **19**, **0** out of **70** and **0** out of **16** measured.

## The route runs, and both artefacts are measured

**`--publish-entry NAME`** exists as of **2026-12-23** (commit `2604b6b9d`), and it **assembles rather than reads** `book.adoc` and `book.md`: reading them would make the publisher depend on a previous run having happened, and the assembly is text work with no model in it, so a publish run is one run and the two artefacts cannot come from two assemblies that disagree. The chapters come from the map's own pairing and not from a split of the finished book, because splitting the assembled markdown on its level-two headings returns **33** against the **31** the map carries.

Measured on *Science of Everyday Things*, Volume 2 (`3eca697a132ba109`):

| Artefact | Measure |
|---|---|
| Chapters published | **31** — matching the map, not the **33** a split would return |
| Pictures handed to the publisher | **96** |
| `book.epub` | **37 501 405 bytes**, **131** files, **31** chapter pages plus `nav.xhtml` |
| `book.pdf` | **40 087 208 bytes**, **976** image objects, **276** XObjects, **396** pages |
| `--verify-archive` | **passes**, with both artefacts present |

**The ebook's media is 97.9% of the package and none of it is cited.** **59 626 060** of the **60 917 825** uncompressed bytes are the **96** picture files, against **1 291 765** of text, and the **31** chapter pages carry **0** `<img>` tags and **92** picture captions. So the reader's choice above is not cosmetic: it decides whether **59 626 060** bytes are dead weight in every ebook or the pictures themselves.

Both names are in `REBUILDABLE_ARCHIVE_FILES`, so an entry written before the publisher ran still verifies — the same tolerance `book.adoc` already has. The manifest does **not** hash either artefact, and neither does it hash `book.adoc`: its scope is the source, the map, the two chunk directories and the figures.

## Verification

- `cargo test --workspace` and clippy at both roots; the frontend's own checks as they stand.
- The published artefacts are opened, not just written: the ebook reflows, the printed edition keeps the original's
  pagination.
- **`00303` inspects all four** published forms, so the sweep is the measure and not a claim.

## The ebook reads the canonical edition — 2026-12-24, and both artefacts agree

**The code came behind this task's own criterion**, which already said *from the canonical edition*. The ebook was
built from the reading copy, and the reading copy carries **0** picture citations, so the package held the pictures
as files no chapter cited.

**Measured before the fix**, on *Science of Everyday Things*, Volume 2: **96** picture files, **0** image tags, **92**
description lines, against the printed edition's **184** image objects over the same **96** pictures — the two
artefacts disagreed about one book.

**The route is `crates/publish/src/adoc.rs`**, a line-by-line conversion of the canonical edition's marks to XHTML,
hand-written for the reason AGENTS.md → *Rust* gives: **no parser is in the pipeline**, and `asciidocr` 0.4.0 has no
EPUB backend. The marks are the book's own, measured over the assembled edition — **7 882** lines, **1 293** headings,
**1 292** anchors, **92** pictures, **50** caption marks, **79** cross-references, **2** table cells, **62** comments,
**10** attributes, and **0** equations, so no maths route was needed for this book and the `[stem]` block is kept
because this task's criterion names MathML.

**Measured after the fix**, same book, same run:

| | before | after |
|---|---|---|
| Image tags in the ebook | **0** | **92** |
| Media cited by a chapter | **0** | **92** of **96** |
| Caption paragraphs | **0** | **50** |
| Model readings in the ebook | **92** | **0** |
| Figure-number lines | **92** | **0** |
| Headings | — | **1 291** |
| Cross-chapter links resolved | — | **62** |

`book.epub` **37 506 027** bytes, `book.pdf` **40 054 935**, and `crunch --verify-archive` passes with both present.
The **4** pictures no chapter cites are the same **4** the earlier count found, and they are a defect of the picture
leg and not of the publisher.

**`pulldown-cmark` is out of `crates/publish`'s dependencies**, with the reason written in the manifest: the reader's
rule of 2026-12-24 puts the picture on the reader's editions, and the reading copy carries none. `pulldown-latex`
stays, for the `[stem]` block's MathML.

**Measured:** `cargo test -p publish` **26 passed, 0 failed**; **1 494 passed, 0 failed** across the twelve crates;
clippy clean at the workspace root.

## Notes

- **`00295` still owns the EPUB leg** and is the one place the external-engine rule could license a dependency; the
  measurement is of this machine, and it says the Rust route costs none (`AGENTS.md` → *Rust*).
- **`00316` waits on the assembly**, because the edition is the source the mode reads — it is built after the edition
  exists, and that ordering is a dependency rather than a priority.
- **The reader's review loop is the reader's own**, so its queue and its scoring are reported per book rather than
  averaged across books.

## Open questions carried forward

The five files each carry their own open questions in `tasks/02_Done/`, under the name of the file that asked them;
they are not restated here, so a question is answered once.
## Measured 2026-12-24 — every book publishes, and one had never published

**All six live entries publish on the corrected edition, exit **0** on every one**, after the re-cut that closed
`00387`'s paragraph break. The reference book's pair is **37 503 278** and **39 825 617** bytes over **31** chapters
and **96** pictures. *Who Really Rules the World* — **4 647 553** and **5 180 991** over **24** chapters — **publishes
for the first time**: before this measurement its printed edition stopped outright.

**The four forms are on every book.** `book.adoc`, `book.md`, `book.epub` and `book.pdf` are present for all six
entries, which is `00305`'s own criterion of a published set, measured rather than assumed.

**The defect that stopped one book, and it is Typst's own grammar.** Typst reads `@name` in markup as a reference to
the label `name`, so an address the book prints became a reference to the part after its `@`:
`Davidicketalks@aol.com` to `aol.com` and `Mail@There` to `There`. A missing label is an error and not a degraded
page, so the whole print stopped on **ten** of them — `aol.com`, `There`, `pacbell.net`, `shaw.ca`,
`club-internet.fr` and `hiddenmysteries.com` five times. The fix escapes the `@` **only where a name follows it**, so
the book's own prose `@` (`Support @ Hosting Server`, `42 ounces @ *View Your Purchase*`) stays as printed.

**Verified on the artefact and not on the source.** `pdftotext` on the new edition returns the three addresses and
**0** escaped marks. `cargo test -p publish --lib` — **28 passed, 0 failed**, up from **27** by the two tests;
clippy clean.

**The instrument is kept**, because a Typst diagnostic names a line in the **converted** source and not in the
AsciiDoc the reader can see: `cargo run -p publish --example dump_typst -- <in.adoc> <out.typ>`. It put every one of
the ten on a line carrying an address, which is what named the cause.

**The mathematics is absent from the source and not lost in the conversion**, and that is the state of
`00295`'s criterion rather than a failure of it. The published ebook carries **0** `<math>` elements over its
**32** html members, and the reference book's **31** chapters carry **0** displayed-equation blocks — no `----`,
no `....`, no `[stem]` — while carrying **272** `^` and **1 942** `_` marks in running text. So the equations reach
the edition as marks inside prose and not as blocks, which is `00372`'s own subject and its stated precondition.

## Measured 2026-12-24 — the ebook was malformed in 41 of its 96 chapters

Read against the fourth criterion, the published set. Each figure was taken before
the fix and again after it, on the same six entries and the same binary path.

| Measure | Before | After |
| --- | --- | --- |
| ebook members that parse as XML | **41** of **96** | **0** of **96** |
| tables opened / closed | **873** / **0** | **95** / **95** |
| footnotes printed as notes | **0** | **61** |
| `footnote:` printed as literal text | **61** | **0** |

**Every chapter carrying a table was malformed**, because the close ran only on a
line that was **not** a cell — and the last line of a chapter is a cell in the book
measured. The two books are the evidence that the defects are independent: Rumi's
**19** malformed chapters carry **0** footnotes, and Britannica's first 100 pages
carried **13** marks inside chapters that were otherwise sound.

**The footnote leg exists on the printed edition only.** `crates/publish/src/pdf.rs`
has carried `footnote:[` → `#footnote[` from the start, and `pdftotext` on the
reference book's print returns **0** literal marks; `crates/publish/src/adoc.rs` had
no rule at all, so the mark printed as text in the ebook. **61** marks over four of
the six live entries — **35** on the reference book, **13** on Britannica's first
100 pages, **10** on *Who Really Rules the World*, **3** on pages 46–65 — and every
one is a **whole line**: none sits in a list and none mid-line, so the paragraph
path carries all of them and no list item needs the rule.

**The reference is lifted per segment, and not over the paragraph.** The mark
scanner closes whatever is still open at the end of the run it was given, so run
over a whole paragraph a mark inside a note closed *after* the reference —
`…#note-2">2</a></sup></sup>` in two chapters, one of whose notes carries `i^o`.
Escaping before the scanner ran had the same problem turned around: `&lt;sup&gt;`.

**The plain list item is escaped.** `- . History ;&c. Editor of the Alpine Journal`
arrived raw, and `&c.` — an ampersand the book prints — is not one of the five XML
entities, so it was an invalid token in three chapters.

## Measured 2026-12-24 — the printed edition, and what it carries

`pdfinfo` on every original and every printed edition, and `pdfimages -list` against each entry's own `figures/`.

| Book | original pages | printed pages | images in the print | figure files |
| --- | --- | --- | --- | --- |
| *A Selection of Poetry by Rumi* | **33** | **10** | **2** | **2** |
| Britannica, first 100 pages | **100** | **161** | **0** | **0** |
| Britannica, no text layer | **9** | **14** | **0** | **0** |
| Britannica, pages 46–65 | **20** | **35** | **0** | **0** |
| *Who Really Rules the World* | **107** | **57** | **114** | **114** |
| *Science of Everyday Things, Vol. 2* | **365** | **375** | **184** | **193** |

**The pictures travel.** Rumi carries **2 of 2** and Icke **114 of 114**, so the printed edition is not short because
its plates are missing — Icke's **57** pages against **107** is reflow, a third of the length with every one of its
**114** pictures inside it.

**The two picture counts on the reference book are not comparable, and the first reading conflated them.** The entry
holds **193** files: **96** `.png` crops, **96** `.webp` renditions of the same pages, and one `descriptions.json`.
The chapters cite **92**, every one a `.png`, and every cited file exists — so **4** crops are cited by none, which is
a defect and not a task (`tasks/_Tasks.md` → *Creating a Task*, step 4). The **184** is `pdfimages -list` rows: images
**embedded in the print**, against **92** pictures cited. It is above the citation count, so it counts placements and
not files, and **184 of 193** was never a coverage figure.

**The printed edition is not the original's length on any book.** Four run longer — **161** against **100**, **14**
against **9**, **35** against **20**, **375** against **365** — and two run shorter. So the page count is **not** a
check on the citation opening the original at the cited page: the citation's page is the map's, and the printed
edition's pagination is the publisher's own.

## The citation opens the original, and the page it opens it at is mostly absent — 2026-12-26

**Criterion 1's link is built**, on `00292`'s own reading that the page is opened from the entry's archived original
rather than re-rendered in process. Three pieces, one concern each:

- **`ui/src/originals.rs`** — the entry's own original, served. The name is read off the entry's `cksum` and not
  assumed, a packed entry is resolved out of `payload.lzma` first, and the content type is the file's. `archive` joins
  `ui/`'s dependencies as a **path dependency**, so the Rust rule costs nothing.
- **`ui/frontend/src/lib/originals.js`** — the page facts, pure: the URL, the fragment the browser's viewer reads, the
  chapter's name, and whether a row can be opened at all.
- **`ui/frontend/src/components/OriginalDialog.svelte`** — the card, on the app's own frame, so it is portalled and
  centres on the viewport rather than inside the Search card it was opened from.

**Measured on the artefact and not on the code.** The route serves the reference book's original: the SHA-256 of the
bytes served is **identical** to the archived file's, and `pdfinfo` on the served copy reads **365** pages — the same
as the original. Rumi serves in **153 424** bytes and **1.3 ms**; the reference book **7 284 452** bytes and **5.8 ms**;
an entry that does not exist answers **404**. The entry's directory is **162 MB** and its original **7.3 MB**, so the
loose route reading one file is the difference between serving a book and serving an entry.

**The premise `00292` filed is stale, and the figure is the reason.** Its note reads *"the citations `crates/chat`
already produces carry both page numbers … so the link is built on what exists."* Measured over the six live entries,
they do not:

| Measure | Figure |
| --- | --- |
| Search rows carrying `page_range` | **0 of 4**, and **0 of 2** on a second query |
| Chunk files carrying a page in their own first 500 characters | **3 of 754** |
| `map.yaml` lines carrying a page | **1 604** |
| Derived chapter files pairing with the map by their own number | **31 of 608** |
| Canonical chapter files pairing with the map by their own number | **90 of 90** |

**The page lives on the map and the retrieval does not reach it.** `crates/chat/src/chunks.rs` reads the range off the
chunk's head, the head carries one on **3 of 754** files, and the app reads the **derived** copy (`crates/chat/src/entry.rs`),
whose own numbering is independent of the map — **31 of 608**. Title pairing is weaker than number pairing and fails
where the name is generated: **52 of 90** on the canonical copy, and **0** on Rumi and the no-text-layer book, whose
maps carry `title: ''` on every entry. The same gap is visible from a third direction — `ui/src/probe.rs`'s
`page_cited` is built on `hit.page_range`, so `pages_cited` is **0** today on every book.

**So the card names the absence rather than inventing a page**, on the reasoning `docs/UI_Preferences.md` §24 already
gives for an unplaced subject: a page invented for a row would send the reader somewhere the citation never named.
The reader's own rule carries it — *"a marked word is a defect the reader can see, and an unmarked one is a defect
they cannot."*

**The two page cases are filed, not handled.** `00292` step 3 asks that a page the pipeline read by OCR and a page with
a text layer both read as what the pipeline saw. Measured: `analysis.json` carries `document`, `language`, `outline`,
`page_headings` and `total_pages` and **no per-page reading**, the no-text-layer book's canonical copy carries **0**
`OCR-derived` marks, and `map.yaml` carries `raw_text_available` and `confidence` **per entry and not per page**. So no
artefact states which pages were read by OCR today, and the card would be asserting the fact rather than reading it.

**Verification**: `cargo test` in `ui/` — **42 passed, 0 failed**, up from **37** by the five the new route carries;
the frontend build — **276 ms**; the stylesheet check — **19 checked, 0 issues**; the shipped bundle is the one the
build wrote, `index-CWC3aadx.js`, and the running app serves it.

## The criteria, counted — 2026-12-24

| Criterion | Standing | What was measured |
| --- | --- | --- |
| **1** A citation opens the original at the cited page | **the link lands, 2026-12-26; the page is absent on most rows** | The original serves byte for byte — the served SHA-256 is identical to the archived file's and `pdfinfo` reads **365** pages — and the citation is a control on the row that carries a page. The page itself is the gap: **0 of 4** rows carry one and **3 of 754** chunk files do, against **1 604** map lines. `00292` step 3's two page cases are filed, not handled — no artefact states which pages were read by OCR. |
| **2** Both forms from the canonical edition, no external engine | **met, 2026-12-24** | The ebook is built from `book.adoc` and the printed edition from the same assembly, with no Pandoc, TeX, Python or Ruby. **The mathematics renders in both**: `00372` gave the eight `display_formula` regions their own blocks, and the ebook carries **8** `<math>` elements each with an `application/x-tex` annotation, while the printed edition carries **8** equations as their own lines and **0** literal `[stem]` marks. Both were measured after the fix, on the book. |
| **3** The review loop raises the score | not measured this session | — |
| **4** Four forms beside the original, one swept | **the footnote half is met** | The AsciiDoc carries **35** native `footnote:[…]` marks; the derived copy carries **35** `Footnote (p. N): …` lines and **0** `footnote:[`, so no mark is literal text. In the ebook, **61** marks over four entries became **61** notes and **0** literal. |
| **5** Speed reading, a paragraph at a time | not measured this session | — |

**All four forms are present on the reader's first book**, measured on the entry rather than copied, and re-measured
after the equations landed — `book.adoc` **1 248 364**, `book.md` **1 226 645**, `book.epub` **37 505 245**,
`book.pdf` **39 824 085**, and `crunch --verify-archive` exits **0** with the checksum, the source, the map and the
chunk digests all matching.

**The sixth line is not met, and the reason is the session's own.** *"All five are measured on the same assembled book
in one pass"* — three of the five were not measured at all, and two were measured half. The criterion is kept open
rather than ticked on the strength of the two.
