# The Book Is Published in Two Forms and Read by the Reader

**Priority:** 00368
**Status:** TO_DO — 2026-12-19, aggregated from the pending queue so the finished edition is one job with one measure.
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

## Verification

- `cargo test --workspace` and clippy at both roots; the frontend's own checks as they stand.
- The published artefacts are opened, not just written: the ebook reflows, the printed edition keeps the original's
  pagination.
- **`00303` inspects all four** published forms, so the sweep is the measure and not a claim.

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