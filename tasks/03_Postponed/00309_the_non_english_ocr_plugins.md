# The non-English OCR plugins

**Priority:** 00309
**Status:** POSTPONED
**Stage:** extract
**Created:** 2026-12-15
**Owner:** Agent

## Goal

**The reading engine recognises languages other than English** — the Arabic recognizer `00284` registered, and
whichever plugin a right-to-left or accented book needs — so a non-English ebook reads rather than returning an
empty page.

The reader, 2026-12-15: *"Let us focus the current cruncher focus on English language ebooks and create a
postponed task for supporting other language OCR plugins including the arabic … first we PERFECT ENGLISH language
ebooks."*

## Why it is postponed and not taken

**English first, and the two non-English books are out of the working set.** Measured 2026-12-15 with
`crates/extract`'s `digest` example over the whole book:

| book | pages | text layer | language |
| --- | --- | --- | --- |
| `التفسير الميسر.pdf` | **644** | **0 chars** | Arabic |
| `Quran_Muyasar.pdf` | **609** | **0 chars** | Arabic |
| *A Selection of Poetry by Rumi* | 33 | **28 763 chars** | **English** — it stays |
| *Science of Everyday Things* | 365 | 28 763 → 3 910 522 on the atlas | English |

Both Arabic books are **scanned with no text layer at all**, so they produce a heading, a source line and an
empty body: the pipeline is silent on them rather than wrong. That is the honest state, and it is why they move
out of `input/` rather than staying as cases the English route has to answer.

**The reader's allowance is measured, not judged by filename.** A non-English word or two in the middle of an
English book is acceptable and stays — so *Rumi* stays on **28 763 characters of English verse** despite a
Persian name, and the Britannica volumes, the Osho set, Deleuze, Lilly and Ford & Muers all stay. The test is the
text layer's own language and not the title's.

## What is already there, and what is the work

- **`oar-ocr` 0.11 is in process** (`00284`, 2026-12-15): PP-OCRv6 Small for a Latin page and **a registered
  Arabic recognizer routed for a right-to-left one**, **41.93 MiB** of registered weights against the **180 MB**
  `00281` measured free beside the resident model, SHA-256 verified into `$OAR_HOME` so a warm cache reads with
  no network. **The engine is the work's dependency and it is present.**
- **The routing rule exists.** `engine::ocr::apply` runs on `image_only_pages` when the environment forces no
  state (`ocr::Policy::enabled`), and the filter is `visible < LOW_TEXT_CHARS` **and** `page.images > 0`
  (`engine/map/quality.rs:44-48`). So a scanned page is already seen; what is missing is a page that is *seen*
  and then **answered in the wrong script**.
- **`ocr_pages` runs over every named page whatever the policy says** (`engine/ocr.rs:47` ignores
  `policy.enabled`), so a phase's list is honoured even when the document-wide pass would not run.

## Steps

1. **Pre-task commit** — the baseline the task starts from.
2. **Measure the two books before touching them**: what `oar-ocr`'s Arabic recognizer returns over a page of
   `Quran_Muyasar`, against the **0 chars** measured today. A figure beside the test, not an assumption.
3. **The script is chosen per page**, from the page's own characters — the same rule `engine/route.rs` already
   uses for the reader — so an English book with two Arabic words in the middle is not routed wholesale.
4. **The weights are one download and the reader's yes is standing** (`00304` pass 6 qualified it by *"do not
   download anything"*), so the fetch is priced before it runs rather than during it.
5. **The English route is re-measured after the change** — *Science of Everyday Things* 36–37 still produces 4
   headings and 13 paragraphs, and the two samples in `sample-chunks/` still reproduce byte for byte.
6. **Post-commit**, staging explicit paths.

## Acceptance

- A non-English book's pages produce **text**, measured against the **0 chars** recorded here.
- An English book with one or two non-English words keeps its English route rather than being re-routed.
- The English figures do not move: **584 passed, 0 failed** across the pipeline workspace, and the two samples in
  `sample-chunks/` reproduce byte for byte.

## Related

- **`00284`** — `oar-ocr` in process, the registered Arabic recognizer, **41.93 MiB** of weights.
- **`00282`** — the automatic fall into an external engine taken out, so an unbound clone stops naming the
  variable rather than quietly running the reference.
- **`00308`** — the data forms in the chunk, whose four taken forms are all measured on English books.
