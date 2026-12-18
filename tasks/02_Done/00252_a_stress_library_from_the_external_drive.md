# Task Plan: A Stress Library, One Book Per Failure Mode

**Status:** DONE — eleven books brought over from the external drive and measured, 2026-12-14/15

## 🎯 Goal

`input/` holds the books the pipeline is measured against, and the local library is
eight David Icke books plus four Britannica volumes — every one of them a text-layer
PDF with an outline. That is one failure mode, measured eight times. The request was
one sample **per criterion** from the external drive (`ssh rubox`, `/mnt/transcend`),
so the stress run covers what the pipeline has never met: scans with no text layer,
blurred scans, non-Latin scripts, encrypted files, broken files, and page counts in
the thousands.

**One book per criterion, and near-duplicates dropped.** The drive's own folders carry
them: two Holy Bibles at 8 995 pages, two copies of *The Mind Accelerator* (compressed
and full quality), two *Tarot Tips*, two *Sacred Geometry*, three *Science of Everyday
Things* volumes. Each is represented once, by the version that is hardest rather than
the one that is easiest.

## 🔍 How the drive was surveyed

1 195 PDFs under `/mnt/transcend/03_Library`, measured in three passes over the remote
host — poppler is installed there, PyMuPDF is not:

| Pass | Tool | What it answered |
| --- | --- | --- |
| Inventory | `pdfinfo` | page count, encryption, size. 1 195 files, 4 in parallel. |
| Text layer | `pdftotext -f 1 -l 5` | visible characters on the first pages, and replacement-character counts. |
| Picture geometry | `pdfimages -list -f 1 -l 3` | images per page and their x-ppi — the blur measurement. |

The distribution the passes found: 284 files at 20 pages or fewer, 405 at 21–200, 453 at
201–1 000, 50 above 1 000 pages; 101 encrypted; 3 the inventory could not read at all;
66 with no text layer on the first pages; 32 with a thin layer; 3 with replacement
characters; 15 above 100 MB; the largest 348 MB; the longest 39 883 pages.

## ✅ The selection

| # | Criterion | Book | Pages | Size | ppi |
| --- | --- | --- | --- | --- | --- |
| 1 | **Broken** — the inventory cannot read it | *Fk It (…The Ultimate Spiritual Way)* | ? | 4 MB | — |
| 2 | **Encrypted**, owner password, still readable | *The Modern Theologians… Since 1918* | 844 | 5 MB | — |
| 3 | **Extreme length** | *The Complete Works of Osho* | 39 883 | 209 MB | — |
| 4 | **Non-Latin script, no text layer, largest file** | *التفسير الميسر* | 644 | 348 MB | — |
| 5 | **Image-heavy, thin text layer** | *Netter Atlas of Human Anatomy* | 3 338 | 97 MB | — |
| 6 | **Clean scan** | *Spinoza Practical Philosophy* (Deleuze) | 70 | 11 MB | 600 |
| 7 | **Mid-resolution scan, long** | *Quran_Muyasar* | 609 | 25 MB | 300 |
| 8 | **Blurred scan** | *The Deep Self* (John Lilly) | 169 | 13 MB | 72 |
| 9 | **Garbled text layer** | *A Selection of Poetry by Rumi* | 33 | 0.2 MB | — |
| 10 | **Ordinary text book with an outline** | *Science of Everyday Things — Volume 2* | 365 | 7 MB | — |
| 11 | **Short booklet** | *Sacred Geometry* | 18 | 3 MB | — |

The three scan resolutions are the same measurement the pipeline's own quality pass
makes — `extraction_quality.image_only_pages` — taken from the picture geometry instead
of the text layer, so a blur is chosen before it is processed rather than discovered in
it.

## 📈 The run — extraction and chunking, 2026-12-14/15

`crunch --chunk <book> --output /tmp/stress-run --ocr`, `DATA_CRUNCHER_EXTRACTION_ENGINE=rust`,
`DATA_CRUNCHER_PDFIUM=/tmp/cruncher-00249-pdfium/lib/libpdfium.dylib`. No summarising: `00215`'s
record puts a chapter's request at 67–77 s with no resume, so a summarise run is days per book and
is a separate decision.

| Book | Pages | Entries | Chunks | Seconds | Exit |
| --- | --- | --- | --- | --- | --- |
| التفسير الميسر | 644 | 600 | 600 | 876 | 0 |
| Netter Atlas of Human Anatomy | 3 338 | 184 | 184 | 93 | 0 |
| Quran_Muyasar | 609 | 99 | 99 | 557 | 0 |
| Spinoza Practical Philosophy (Deleuze) | 70 | 70 | 70 | 285 | 0 |
| Science of Everyday Things — Vol. 2 | 365 | 361 | 361 | 2 | 0 |
| Sacred Geometry | 18 | 14 | 14 | 2 | 0 |
| A Selection of Poetry by Rumi | 33 | 19 | 19 | 1 | 0 |
| *Fk It (…The Ultimate Spiritual Way)* | ? | ? | ? | 0 | **1** — the file the inventory could not read |
| The Complete Works of Osho | 39 883 | 25 | 25 | 105 | 0 |
| The Modern Theologians… Since 1918 | 844 | 66 | 66 | 11 | 0 |
| The Deep Self (John Lilly) | 169 | 7 | 7 | 1 569 | 0 |

**A defect the run found, and fixed.** The first pass reported the last three books as failing in
0 s with `PdfiumLibraryBindingsAlreadyInitialized` — and so did a book the same probe had just
processed. `native::available()` called `bind()` directly instead of through the `OnceLock`, so the
question the client asks before it extracts took the library and the answer that followed
(`pdfium()`) found it already taken. A stale `target/release/crunch` had hidden it: it predated step
8 of `00249`, when `available()` was added. Both callers now go through one `bound()`, with
`asking_and_using_agree_whichever_order_they_come_in` asserting that the question and the answer
agree whichever order they arrive in (`cbb1611`).

Two readings of the table worth keeping, both from the logs' own `Outline entries:` line:

- **Entry count is not page count, and the difference is the outline.** *Netter* carries 208 outline
  entries and produces 184 chunks from 3 338 pages; *Quran_Muyasar* carries 116 and produces 99 from
  609. The five books with **no** outline fall to the fallback, and there the chunk is a page range:
  *Sacred Geometry* names its chunks `Unstructured pages 1-2` and `Unstructured pages 15-18`, so 14
  entries cover 18 pages, and *Science of Everyday Things* produces 361 from 365.
- **Time does not track size — it tracks the OCR leg.** The 348 MB Arabic book takes 876 s and the
  97 MB atlas 93 s, while a 7 MB book takes 2 s; the 11 MB *Spinoza* scan takes 285 s for 70 pages,
  which is the per-page recognition cost, not the file's. The two extremes settle it: *The Deep
  Self*, a **72 ppi** blurred scan, takes **1 569 s for 169 pages** — 9 s a page — while *The
  Complete Works of Osho*, **39 883 pages and 209 MB**, takes **105 s**, because it has a text layer
  and 25 outline entries and so is never rendered. Blur costs an order of magnitude per page;
  volume costs nothing. Every run passes `--ocr`, which forces it;
  it is verified on two of them — a clean re-run of *Sacred Geometry* into its own directory leaves
  `[OCR-derived text; physical page N]` in `chunk_001_Unstructured pages 1-2.md` and in
  `chunk_014_Unstructured pages 15-18.md`, and *The Deep Self* has a live `tesseract stdin stdout
  -l eng` child at 100 % CPU while its parent waits on it.

**The broken file fails by name.** *Fk It* exits 1 with `PdfiumLibraryInternalError(FormatError)`
from `could not be read` — the same file the remote inventory could not read with `pdfinfo`, so the
two engines agree about which book is broken, and the failure names the library rather than a
messageless exit.

## ✅ Completed — 2026-12-15

**What was done.** 1 195 PDFs on `ssh rubox` under `/mnt/transcend/03_Library` were surveyed in three passes
(`pdfinfo`, `pdftotext`, `pdfimages`), eleven books were selected one per failure mode with the near-duplicates
dropped at selection time, and all eleven were brought into `input/` (707 MB) and run through extraction and
chunking. The run measured the pipeline against what it had never met — scans with no text layer, a 72 ppi
blurred scan, a non-Latin script, an encrypted book, a broken file, and 39 883 pages.

**How to verify.**

```bash
ls input/*.pdf | wc -l                      # 11 books
grep -E "Total pages|Outline entries|Chunks created" /tmp/stress-run/*.log
```

**Left — none.** The table, the defect the run found, and the two readings of it are in *The run* above.
Summarising is a separate decision, and `00253` is the task that takes it.

## 📝 Notes

- **Nothing was removed from `input/`**: it was empty. The archive keeps its 13 entries —
  they are the record, not the test set — and the duplicate versions were dropped at
  selection time rather than deleted afterwards.
- **What the run costs.** Book 3 at 39 883 pages and book 4 at 348 MB are the two that
  will take hours, not minutes: `00215`'s record puts a summarise run at days per book,
  with one request per chapter and no resume. The stress run is therefore measured on
  *extraction and chunking* first, and summarising is a separate decision.