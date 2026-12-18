# The tree audit lands, and the finished book is filed

- **When:** 2026-12-15 00:15 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `cf77d776`
- **Goal of the session:** land the organisational audit's fixes, close the PDF-engine migration and the
  stress library, and turn the reader's eleven-point description of the finished book into `Objectives.md`
  and a queue of tasks.

## Summary of progress

Four tasks closed and eight filed. `00251`'s audit produced six findings; all four fixes the reader chose
landed, and the first one's own measurement found a real regression — the Pdfium bindings were taken outside
their memo, so every document failed once the release binary caught up with step 8. `00249`'s migration is
complete: Pdfium is the default engine, the PyMuPDF service is the reference it falls back to, and the four
differences the two legs still carry are recorded rather than smoothed. `00252`'s stress library brought
eleven books over from the external drive and measured all of them on extraction and chunking. The reader's
eleven points are now `Objectives.md` → *The finished book*, and each point that needs its own implementation
is a task in `00_Pending/`.

## What was done

- `fix: the reference takes the project root, and the Pdfium bind is taken once (00251)` — `cbb1611`. The
  service resolves the tree root from `--project-dir` / `DATA_CRUNCHER_PROJECT_DIR` / a walk-up for
  `Cargo.toml`; `legacy/archive`, `legacy/input` and `legacy/output` are gone and stay gone. The regression:
  `native::available()` bound outside the `OnceLock`.
- `refactor: the capture set has one home, and the tree's remaining folders are named (00251)` — `7434b9dc`.
  `output/oracle/` → `tests/fixtures/oracle/` (68 tracked files, every reader repointed); the archive's weight
  decided and measured in the README; `scripts/tasks/` → `scripts/maintenance/`; `.crush/` declared.
- `docs: the migration and the tree audit close, with what each verified (00249, 00251)` — `7edd56c3`.
- `docs: the stress run is measured over eight books…` — `61ba329`, then `cf77d776`, which completes it:
  `Objectives.md` rewritten around the finished book, and `00253`–`00260` filed.

## Decisions

- **The archive ships in git** (`README.md` → *What the archive carries in git*), because the originals do
  not: `*.pdf`/`*.docx`/`*.epub` are ignored by extension, so the tracked text is the only copy of a document
  a clone holds. Measured: 4 218 tracked files, 52 MB, 4 172 of them chunk markdown; `.git` is 261 MB.
- **The finished book is an objective, not a feature** — `Objectives.md` → *The finished book* now carries the
  reader's eleven points, and the temporary pipeline is described there as the vehicle that measures the
  stages rather than as a product.
- **The reader's "the rest is very easy" is agreed with three qualifications**, each measured: the cost is in
  the model legs (one request per chapter, 300 s, no resume — `00215`), the unknown is the reading of bad
  pages (`00255`, vision unmeasured), and figures are a new leg rather than a formatting change (`00254`).

## Verification

- `cargo test --offline --workspace` with `DATA_CRUNCHER_PDFIUM` set — **0 failed across 38 suites**;
  `crates/extract` unit tests 172 → 173 (the new agreement test).
- `cargo test -p chunk -p editorial -p chat -- --ignored` — **0 failed**, 642.07 s for the largest.
- `pytest tests -q --ignore tests/e2e` — **270 passed**; `pytest tests/e2e -q` — **12 passed, 23 skipped,
  0 failed in 819.68 s**.
- `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` — clean at both roots.
- Stress library, 11 books, extraction and chunking only: *التفسير الميسر* 644 p / 600 chunks / 876 s;
  *Netter* 3 338 / 184 / 93 s; *Quran_Muyasar* 609 / 99 / 557 s; *Spinoza* 70 / 70 / 285 s; *Science of
  Everyday Things* 365 / 361 / 2 s; *Sacred Geometry* 18 / 14 / 2 s; *Rumi* 33 / 19 / 1 s; *Osho* 39 883 /
  25 / 105 s; *The Modern Theologians* 844 / 66 / 11 s; *The Deep Self* 169 / 7 / **1 569 s**; *Fk It* exit 1
  (`FormatError`). Blur costs ~9 s a page; volume costs nothing.
- `crunch --list-archives` — 13 entries, exit 0.

## Open items / blocked on

- **`00253`–`00260` in `00_Pending/`** — the finished book: the scripted run, the figures, the vision/OCR
  decision, the assembled book, the keypoints, the chat routing and page citation, the language and spelling
  pass, and the range check.
- **`02_Done/` holds 26 loose files** against the newest-20 rule — recurring `00005`,
  `scripts/maintenance/repack_done.py`, at the next round close.
- **Four recorded differences** between the two engines (`00249`): the wire-encoding gap, the drop-cap word
  segmentation, the image count, and line grouping from characters.

## Next steps, in order

1. `00253_a_scripted_pipeline_over_a_hard_book.md` — write the run, take the blurred scan first, and report
   what each stage loses.
2. `00255_vision_and_ocr_the_model_is_decided_on_measurement.md` — the hand transcription and the two
   measurements; the model decision comes out of them.
3. `00254_figures_travel_with_the_text.md` — the leg nothing carries today.
4. The round close: recurring `00005` repacks `02_Done/`, and the mirror script publishes it.