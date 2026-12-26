# How Close Is the Edition to the Original

**Priority:** 00296
**Status:** POSTPONED — 2026-12-19, stopped by the reader: *"ok, now I want you to completely stop the agreement
task."* Steps 1, 3 and 4 are landed as `crates/editorial/src/fidelity.rs`, `furniture.rs` and `order.rs`, measured by
`--agreement-entry` over **365 pages** of *Science of Everyday Things – Volume 2 – Real-Life Physics*: **0.9827**
whole, **0.9936** the author's words, **0.8827** the numbers, **0.9965** the order — and a re-run on 2026-12-19 returns
**all four to the same digit**. Step 2 stays narrowed to one book; step 5's second consumer landed as the agreement
table's confidence column. What is left — the five layout classes and the library-wide re-measure — is recorded in
*Notes* and **is not being worked**.
**Stage:** editorial
**Created:** 2026-12-15
**Owner:** Agent

## Goal

A measured answer to *"matching 100% accuracy with the original"* — the edition's agreement with the document it
came from, per book, per page.

## Context

The reader: *"once an equivalent polished markdown ebook is generated matching 100% accuracy with the original
then chatting with it will give ACCURATE results."* The claim needs a measurement behind it, and the pieces exist:
`map.yaml` carries the page ranges, `00290` reads the hard pages back, `00283` checks the markdown's shape.

**The reader then redefined what is being measured**, 2026-12-19: *"when I initially meant to measure how close is the
asciidoc document to the original PDF, I did not mean in terms of LOOK and LAYOUT, but I meant in terms of word
accuracy resemblance and equation or number resemblance. Why? Because any difference from the original author's
written words means that the new copy is no longer suitable for answers."* Of the layout choices the book makes, only
those that **drift meaning** are counted — lists and indentation, quotations, italics and bold, images with their
captions, titles and chapter names — and *"if the original PDF are 2 columns and asciidoc by nature of its simplicity
is not, this does not count as DRIFT."* A picture the page is *designed* with is not content either: *"skipped images
that are counted as a design of the book pages layout is not counted."*

Mid-turn, a fifth clause: *"THE ORDER of the information, which comes before which. So if a caption of an image in the
original ebook comes after the image, and in our asciidoc it comes before the image, that is a mis-representation."*

## Steps

1. **Define the agreement score** — done, and widened to **four figures** the reader's own definition names:
   - **whole** — every token of the page, furniture included. This is the figure the bar was set on and the library was
     measured with, so it stays for comparability.
   - **prose** — the same over **the author's words**, the book's repeated running heads set aside (`furniture.rs`).
   - **numbers** — the same over **the tokens carrying a digit**: the reader's equation-and-number clause.
   - **order** — how much of the page's **sequence** reached the edition (`order.rs`), which a bag measure cannot see.

   All four run over one tokenisation of each side (`report.rs`'s `tokens`), so they cannot disagree about what a token
   is; the arithmetic lives in `agreement.rs` and `order.rs` and nowhere in `fidelity.rs`.

2. **Score every book in `input/`** — **narrowed by the reader to one book**, 2026-12-19: *"we need only to measure on
   science on everyday things ebook. The rest does not concern me now, and also you need to give me the quickest results
   you can give me right NOW, as we have a lot of work to do."* The whole-library sweep is dropped, not deferred: the
   **48 of 2 305** pages under 0.95 already measured over the library stand as the earlier figure, and re-measuring it
   under the new definition is a task of its own if the reader asks for it.

3. **Report the per-book figure and the pages that fall short, by name** — done for that book, and written to
   `agreement.tsv` beside the entry: 16 columns, one row per page, carrying all four figures.

4. **Set the bar** — **0.95 on the whole-page figure, unchanged**, so the bar and the library figure behind it stay
   comparable. The run prints which figure it reads rather than leaving that to this file.

## Verification

Measured on *Science of Everyday Things – Volume 2 – Real-Life Physics* (`3eca697a132ba109…`), 365 pages, all carrying
text, 2.9 ms a page, 1.1 s to score:

| Figure | Score | Figures |
| --- | --- | --- |
| whole | **0.9827** | 202 775 of 206 353 tokens present, 3 578 absent, 3 151 218 invented |
| the author's words | **0.9936** | 192 003 of 193 240 present |
| the numbers | **0.8827** | 4 216 of 4 776 digit tokens present |
| the order | **0.9965** | 52 407 of 52 591 pairs kept, 184 displaced |

9 words were set aside as the book's furniture. **25 pages fall under the 0.95 bar**, named by the run, the first being
`p0001` (no chunk written for it) and `p0002`, `p0008`, `p0018`, `p0040`, `p0051`, `p0055`, `p0062`, `p0072`, `p0092`,
`p0095`, `p0096`, `p0132`, `p0136`, `p0139`, `p0147`, `p0154`, `p0155`, `p0168`, `p0180`.

`cargo test --offline -p editorial` → **60 passed, 0 failed**. `cargo test --offline -p cli --bin crunch` → **109
passed, 0 failed**. Clippy clean at both roots.

## Notes

- This is the task that turns "perfect" from a claim into a number, and `00290`'s per-page results are its input.

- **The order figure's first reading was an artefact, and the number above is the corrected one.** The first version
  walked a page's words with a cursor and a floor of the last position kept, and page 154 came out at **0.0114** with
  433 of 438 words displaced. The cause was that page's own running head, letter-spaced by the book — `S C I E N C E O F
  E V E R Y D AY T H I N G S` — whose letters match late in the chapter, so one match set the floor near the chapter's
  end and every word after it was called displaced. A page was being scored on where its furniture landed. Every
  consecutive pair is now tested on its own against the earlier word's first occurrence, so a stray match moves one pair
  and nothing else; the figure moved **0.4274 → 0.9965** and page 154 **0.0114 → 1.00**. It is taken over the *author's
  words*, and over **words distinct enough to locate** — a word occurring more than three times in a chapter lands after
  almost anything, so counting it would answer *kept* whatever the truth is. That is why the pair count is **52 591**
  and not the 202 891 the page-as-written reading took over.

- **The reader's five layout classes are not yet measured, and four of them need a page fact and not page text** — the
  indent fragments, the style runs, the image count and the region labels all live on `extract::PageText` and the
  layout-gated regions. **Quotations have no reader in the tree at all** — `chunk::syntax::quote` is a writer with a
  test-only call site — so that class cannot be measured until one exists. `furniture.rs` covers the one fact the five
  share: a picture the page is designed with is not drift.

- **The four EPUB originals still read `✗ reading … original.epub`** through this route: the entry-scoped run goes
  through `extract::engine::extract_with`, which is the PDF engine. `extract::engine::sources::extract` is the route the
  text readers take, and reaching the EPUBs is the next step on this route rather than a defect in the measure.

- **The dump used for the shape work is not the product's own reading** — same file, same checksum, 220 477 page tokens
  against the product's 206 353, and page 154 at 105 tokens against 464. Only the product's numbers are reportable; the
  older extraction was used to find the letter-spaced head, and nothing else.

## Stopped — 2026-12-19, with one finding worth keeping

**The reader:** *"ok, now I want you to completely stop the agreement task."* The measure is not run again and nothing
further is written into it. Two things are recorded before it stops, because both are facts about the route rather than
about this book's score.

**1. The four figures reproduce exactly.** Re-run over the same 365 pages: **0.9827** whole, **0.9936** the author's
words, **0.8827** the numbers, **0.9965** the order — 202 775 of 206 353 tokens present, 52 407 of 52 591 paired words
kept, 184 displaced. The earlier measurement stands.

**2. The measure reads whichever edition the environment names, and this book's default edition is stubs.** Run with no
`DATA_CRUNCHER_CHUNK_EDITION` set — the default, `llm/*.md` — the same book scores **0.1247** whole with 48 486
invented tokens and **360 of 365** pages under the bar. The reason is on disk: `llm/` holds **1 236** files with a
median size of **358 bytes** (a chapter of 109 bytes is a table of contents), while the AsciiDoc edition `chunks/`
holds **31** files with a median of **28 217 bytes**. So the reader's question — how close is *the AsciiDoc edition* to
the original — is only answered by running with `DATA_CRUNCHER_CHUNK_EDITION=adoc`, and a run that does not say which
edition it measured can report **0.12** for a book that agrees at **0.98**. That is the finding to carry forward:
**a measure that does not name the edition it measured is not a measurement of the edition.**

**3. `agreement.tsv` is now 17 columns.** The page's own per-page score (`00302`, step 5's second consumer) sits beside
the note, `-` where the entry carries no line, and the run prints how many pages carry a score and how many of the
short pages are also under 0.90 — for this book, **2 of 365**. The two bars are printed as two figures and never
reconciled.
