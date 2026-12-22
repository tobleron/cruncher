# A Scripted Pipeline, Run End to End Over a Hard Book

**Priority:** 00253
**Status:** DONE — 2026-12-15; four books run end to end, every artefact on disk, the seven missing stages named
**Created:** 2026-12-15
**Owner:** Agent

## Goal

One scripted run, end to end, over a hard book — extract → structure → OCR/vision → editorial →
per-chapter polished markdown → assembled book — producing the artefacts **and** the measurements every
later stage is decided on.

## Context

The reader asked for *"a temporary scripted pipeline that would process a PDF that is bad with a lot of
images, graphs, icons, scanned text, not clear, latin characters etc. all sorts of bad PDFs, and produce a
very NEAT, polished, markdown version of every chunk and every chapter"* — and asked how it would work. The
stages exist (`crates/extract`, `chunk`, `editorial`, `summarize`, `search`, `chat`); what does not exist is
the **run** that carries a hard book through all of them and says where each loses ground. `input/` carries
the stress library (`00252`), measured for extraction and chunking only: no summarising, no markdown
edition, no figures.

`Objectives.md` → *The finished book* is the target this run is measured against.

## Steps

1. **Choose the books.** One per failure mode from `input/`, and say which the run takes first: the 72 ppi
   blurred scan, the non-Latin scan, the encrypted book, the broken one.
2. **Write the run under `scripts/`** — operational, no pipeline stage. Paths are arguments, nothing is read
   from the working directory, and the untrusted book goes to its own directory.
3. **Run it per book, stage by stage**, recording for each: pages, outline entries, map entries, chunks, OCR
   pages, characters per chunk, and the artefacts written.
4. **Where a stage has no leg yet** — figures, the assembled book, the keypoints — the run says so and names
   the task rather than inventing one.
5. **Report the table** to the reader, and file the gaps — including the **estimate** the run would have made
   before it started, since that estimate is a feature (`00261`) and the run is where it is measured.

## Verification

- The run completes on at least three books with different failure modes and exits 0.
- Every artefact it names exists on disk, and the table is in this file with the command that produced it.

## How to verify

```bash
DATA_CRUNCHER_PDFIUM=<the pdfium directory> \
  portable_tools/venv_data_cruncher/bin/python -I scripts/run_book.py \
  --book "input/Sacred Geometry () .pdf" --work /tmp/run --report /tmp/run/report.json
```

Four books, one per failure mode, all exit 0, Pdfium bound (`engine=pdfium`):

| Book | Pages | Outline | Map | Chunks | Derived (OCR) | Characters | Seconds |
|---|---|---|---|---|---|---|---|
| Sacred Geometry (18 p, no outline, figures) | 18 | 0 | 14 | 14 | 2 | 37 024 | 2 |
| Rumi (33 p, poetry, no outline) | 33 | 0 | 19 | 19 | 0 | 31 151 | 0 |
| The Modern Theologians (844 p, text layer) | 844 | 68 | 66 | 66 | 1 | 2 746 159 | 11 |
| Spinoza / Deleuze (70 p, image-only pages) | 70 | 0 | 70 | 70 | **70** | 309 100 | 138 |
| The Deep Self (169 p, 72 ppi blurred scan) | 169 | 7 | 7 | 7 | **169** | 591 291 | **1 516** |

The blurred scan is the book that sets the cost: **9 s a page**, every page OCR-derived, 591 291 characters into
seven chunks — one chunk per outline entry, however large, which is the archive's rule (`AGENTS.md` → *Chunking
Strategy*). The same book on the Python reference took **470 s** (2.8 s a page), so the two engines differ by a
factor of three on a scan and by nothing on a text layer — a fifth recorded difference beside `00249`'s four.

Artefacts per book, all on disk: `map.yaml`, `chunks/` (one file per chunk — 14, 19, 66, 70 matching the
reported count), `analysis.json`, and the run's log. The blurred scan (*The Deep Self*, 169 p) is measured
separately below.

## What each stage loses

- **Figures** — nothing extracts a page's pictures. The 37 024 characters of *Sacred Geometry*, a book of
  diagrams, carry no figure at all: `00254`, decided by `00270`.
- **The assembled book** — the chunks are per-chapter files with no cover, index, preface or aggregation: `00256`.
- **The keypoints** — no topic set beyond the document's own index: `00257`.
- **The estimate** — the run knows how long a book takes only after it finishes. The measured figures above are
  the calibration `00261` needs: **2 s for 18 clean pages, 138 s for 70 image-only pages, 11 s for 844 text
  pages** — cost follows *what a page holds*, not how many there are.
- **The verification, the redraw, the routing** — `00262`, `00263`, `00264`, none of which has a leg today.

Five of the twelve stages the finished book needs exist; the run says so in its own report rather than
papering over the seven.

## Notes

- **The engine has to be named.** A run without `DATA_CRUNCHER_PDFIUM` prints the binding warning and the Python
  service answers the page — the same book takes **470 s** on the reference against the figures above on Pdfium,
  so the report now records which leg answered (`engine=` in the row) and every measurement says which it was.
- The pipeline is Rust: the script drives `crunch`, not `legacy/scripts/`.
- **Time is not the constraint** (`Objectives.md` → *Accuracy above speed*): a job may take days, so the run is
  measured on what each stage loses rather than on how long it takes. The cost is **stated before it starts** —
  one request per chapter at 300 s with no resume (`00215`) — and the reader is told, which is what `00261`
  builds into the app.
