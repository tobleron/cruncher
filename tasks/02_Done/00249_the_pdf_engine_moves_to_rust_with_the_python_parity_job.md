# The PDF engine moves to Rust, the Python engine stays as the parity reference

**Priority:** 00249
**Status:** DONE — landed 2026-12-15; the engine is the default, the service is the reference it falls back to, and every difference the two legs show is recorded below
**Created:** 2026-12-14
**Owner:** Agent

## Goal

Run the PDF extraction engine in Rust so the pipeline carries **no Python at all**, keeping `scripts/extract_service.py` (PyMuPDF) reachable as the reference the parity job compares against — and recording, field by field, where the two disagree.

## Context

The reader's ordering, stated in the session that closed `00244_rust_migration.md`: *"I want even the PDF processing engine to be rust BUT keep the python engines for comparisons of parity and note the differences and tell me. So the aim is to make it fully rust in the end."* The earlier constraint — the PDF libraries stay until the Rust equivalents are solid — is now released, because the migration closed and the parity jobs ran over the library.

And the engine is not to be written from scratch: *"In the original migration rust document there were existing the PDF engine equivalents for rust, so use existing crates if there are and do not re-invent the wheel."* The migration brief (`cruncher-rust-migration-prompt.md`, Desktop) carries that survey — Part 3's crate-by-crate numbers and Part 4's ordered fallback — so step 2 starts from it rather than from a new search.

What the service answers today (`scripts/extract_service.py`, schema version 3), and what the pipeline consumes:

| Field the pipeline reads | Read by |
| --- | --- |
| page text, per page | `crates/chunk`'s structure pass, fallback chunking |
| font size / bold spans per line | heading detection (`crates/chunk`) |
| outline / TOC entries with page ranges | `map.yaml` (`crates/chunk::map`) |
| page count, image-only pages | fallback chunking, OCR trigger |
| OCR text for image-only pages | extraction, then chunking |
| drop caps restored | extraction |
| DOCX / TXT / HTML / EPUB sources | `python-docx` and the text readers today |

`crates/extract` reaches the service through `ExtractionClient` (`crates/extract/src/`), one seam — so the Rust engine lands behind the same client rather than beside it. The reference implementation stays where the migration put it: `legacy/scripts/` is the reference, `scripts/` is what runs, and this task moves the last running interpreter out of `scripts/`.

**Read together with `00246_the_pipeline_carries_its_own_pdf_structure_pass.md`** — the structure pass is the same question one level up (which parser survives, and what the pipeline does with the outline it finds). `00246` was re-measured against the migration on 2026-12-14 and its own conclusion is that it is **folded into this task or postponed — the reader's call**, because its step 2 (the reader's decision that `toc_chunker.py` becomes a thin CLI) now delegates to a parser nothing runs: `crunche.sh chunk` runs `crunch --chunk`, and `crates/cli/tests/chunk_parity.rs` measured the script segfaulting on 7 of 13 documents against 5 chunks in total, while the Rust pass exits 0 on all 13 and produces 4 166. Its reference, `scripts/quality/evaluate_pdf_structure.py`, is read-only and stays.

## Steps

1. **Freeze the contract.** List every field of the schema-3 document the pipeline actually reads, with the file that reads it, and mark the fields nothing reads. A field nothing reads is dropped rather than ported.
2. **Take the engine the migration brief already surveyed, in its own order — do not re-invent.** `cruncher-rust-migration-prompt.md` (Desktop) Part 4 lists what to try, cheapest and least risky first, with the measured facts behind each:
   1. **`pdfium-render`** — Chrome's PDFium, MIT/Apache, 4.75 M downloads, 92 dependents, 0.9.7 (6 Dec 2026); the recommended choice for rendering and reliable text extraction; needs the native library at runtime; its known cost is speed when walking every text object instead of the page-level API. The work is ported glue: span-based heading detection, drop-cap restoration from character boxes, the OCR threshold, the page-break marker.
   2. **`pdfspine`** — Apache-2.0, pure Rust, an `import fitz` compatible shim, text within 1.4 points of `fitz` on a 58-document benchmark; alpha, so it needs its own parity run. The only option that settles the AGPL question without changing the engine's behaviour much.
   3. **`mupdf`** — the same C engine as PyMuPDF, so identical extraction; gains nothing on licence.
   4. **`nupdf`** — AGPL as well.
   5. **`prasasti`** — pure Rust, top speed and full accuracy in the pdf-bench run, but a week old with no dependents: revisit in a year.

   The survey's own negative results stay on the page so they are not re-litigated: `pdf-extract` (9.6 M downloads) struggles with hostile PDFs, uses ~50× the file size in memory and panics often enough to be run behind `catch_unwind`, and pulls `ttf-parser` (RustSec: unmaintained); `lopdf` is fast (39 000 pages/s) but 69 % accurate on text order and cannot render; `hayro` renders well but its extractor, `hayro-interpret`, is not finished; `pdf-untangle` and `nupdf` are the reading-order gap seen from the other side. Decide on the Phase 0 book set, not on the API: text fidelity, span fidelity, outline fidelity, and how long a book takes.
3. **Implement behind `ExtractionClient`.** The client picks the Rust engine when it is configured and the Python service when it is not, so the two stay reachable side by side and the parity job can run both over one document.
4. **Run the parity job over the library.** Compare the two documents field by field over the Phase 0 set and the live archive, and record the differences the way `crates/cli/tests/chunk_parity.rs` did — counts, and the disagreements named rather than smoothed (`chunk_parity` measured 7 documents the script segfaults on, and 0 of 164 shared titles carrying the same page range).
5. **Decide per field.** Adopt the Rust value, or keep the Python one, with a written reason in this file. Bump the schema version only when a field's shape changes.
6. **Retire the interpreter.** `crates/extract` no longer shells out; `scripts/extract_service.py` moves to `legacy/scripts/` with the rest of the reference, and `crunche.sh` starts nothing.

## Verification

- The pipeline runs with **no interpreter on the path**: `crunche.sh` and `crates/extract` start no Python, and `tests/` still passes against `legacy/`.
- The schema-3 (or bumped) document is produced by the Rust engine for every source type the service handled: PDF, DOCX, TXT, HTML, EPUB.
- The parity job runs over the library and its difference table is written into this file — counts and named disagreements, not a claim of equality.
- Existing archive entries still verify (`crunch --verify-archive <entry>`, 13 of 13) and still answer questions.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` clean.

## Notes

- **OCR is the hard part, and the brief already settled its shape.** PyMuPDF renders the page and hands it to Tesseract; the migration brief keeps that half unchanged — *"Tesseract unchanged (shell out to the same binary)"* — so the Rust engine renders and the binary stays. An image-only page with no OCR is a chunk of nothing, and the Phase 0 set has books that depend on it. The measured comparison the brief carries: Tesseract inside MuPDF made 30 edits against a hand transcription of a 1947 scan where pymupdf4llm's OCR made 99.
- **The rollback is one module.** *"Because extraction is one process behind one JSON contract, swapping engines is a change to one module and one parity run. Nothing downstream moves."* That is why the Python service stays reachable beside the Rust one instead of being replaced by it.
- **The licence is the reason to move at all.** The repository is Unlicense; PyMuPDF is AGPL-3.0 or commercial from Artifex, and `README.md` says so under Limits. `pdfium-render` (MIT/Apache) and `pdfspine` (Apache-2.0) are the two that settle it; `mupdf` and `nupdf` do not. Do not vendor or relicense anything to hide the boundary.
- **Heading detection depends on span metadata**, and the reference reads three things off it: `legacy/scripts/processing/crunch.py:415` `_detect_layout_pdf_sections` takes `page.get_text("dict")` and per line takes the **maximum span `size`**, **bold** as `flags & 16` or a font name matching `bold|black|heavy|semibold`, and the line's **`bbox[1]`** for reading order — then takes the **median of the body sizes** (lines over 35 characters) as the threshold a heading must exceed. An engine that yields text but not spans cannot reproduce that pass, so step 2 measures span fidelity and the median-body-size threshold specifically. `crates/chunk`'s own heading pass reads `outline_headings` (`crates/chunk/src/structure.rs:40`), so the two are not the same detection and the parity job has to say which one it compares.
- **The parity job needs the library on disk** — the artefacts it diffs are gitignored (`archive/*/original.*`, `tests/fixtures/oracle/*/extraction.json`), the same constraint `00244` recorded for CI, so it runs where the books are.
- **One inference slot, one engine at a time.** The LLM-bearing suites are run one at a time (measured in `00244`); the extraction parity job is CPU-bound and does not compete with them, but the two summarising runs did.
- **The first dependency needs one online fetch.** Every build in this repository runs `--offline`, and the local registry cache holds no PDF crate (measured 2026-12-14: zero matches for `pdfium|lopdf|pdfspine`). The registry is reachable — `index.crates.io/config.json` **200**, `index.crates.io/pd/fi/pdfium-render` **200**, `static.crates.io/…/pdfium-render-0.8.23.crate` **200**, and the API answers **200** with a user agent and **403** without one — so one `cargo fetch` brings the crate in and `Cargo.lock` then carries it, after which the workspace keeps building offline.

## Step 1 — the contract frozen against what the pipeline reads — 2026-12-14

Every field of the schema-3 document (`scripts/extract_service.py`, `crates/extract/src/lib.rs`) with the file that reads it. Fields nothing reads are **dropped, not ported**.

| Field | Read by | Verdict |
| --- | --- | --- |
| `source.format`, `source.paged`, `source.page_count` | `crates/chunk`'s structure pass (`structure.rs:from_outline`), `crates/cli`'s `ingest.rs`/`chunk.rs` | **Port** — the Rust engine answers them directly |
| `extraction.pages[].n` | `crates/chunk` (page ranges, fallback grouping) | **Port** |
| `extraction.pages[].text` | `crates/chunk` (chunk content, structure pass) | **Port** — the one fidelity-sensitive field |
| `extraction.pages[].ocr` | `crates/extract`'s OCR trigger, `crates/chunk`'s OCR path | **Port** — Tesseract stays a shell-out, the trigger moves |
| `extraction.outline[]` (`[level, title, page]`) | `crates/chunk`'s structure pass, `map.yaml` | **Port** — with the Python page numbering (`get_toc` 1-based, minus 1) reproduced |
| `extraction.sections[]` | `crates/chunk` for unpaged sources (DOCX/TXT/HTML/EPUB) | **Port** — the non-PDF readers are pure text, no engine risk |
| `extraction.map` (`total_pages`, `page_numbering`, `warnings`) | `crates/chunk::map`, archive validation | **Port** — derived in Rust from the outline leg |
| span/font metadata (size, bold, bbox) | heading detection in the reference (`legacy/scripts/processing/crunch.py:415`) | **Dropped on the wire** — the contract's `PageText` is `{n, text, ocr}`, so no span ever reaches Rust; the pipeline's own heading pass reads `outline_headings` (`crates/chunk/src/structure.rs:40`), not spans. Span fidelity is measured only to know what the reference pass would have done, and the pipeline does not run it. |
| `sections` count, `document`/`entries` blocks, `processed_at` | nothing downstream | **Dropped** |

The consequence for step 2: the engine decision is made on **text fidelity, outline fidelity and time**, because the span axis is already decided by the contract — the Rust side never receives spans. That narrows the "port the glue" list the task's Context table suggests (drop caps, the page-break marker, span-based headings) to what the contract actually carries.

## Step 2 — the engine measured on the library — 2026-12-14

**`pdfium-render` 0.9.7 runs**, after the missing native library was sourced: `brew` has no `pdfium` formula, `osulp/pdfium-prebuilt-binaries` has no releases, and the crate's own README (`~/.cargo/registry/src/*/pdfium-render-0.9.7/README.md:205`) says it will not build Pdfium for you. The prebuilt comes from **`bblanchon/pdfium-binaries`** release `chromium/8206` (`pdfium-mac-arm64.tgz`, `libpdfium.dylib`, Mach-O arm64, Pdfium build 161.0.8206), unpacked under `/tmp/cruncher-00249-pdfium/` and bound at runtime with `DYLD_LIBRARY_PATH`. The probe crate is `/tmp/cruncher-00249-bench` (`pdfium-render`, one process per book — binding the library twice in one process panics `PdfiumLibraryBindingsAlreadyInitialized`, so the engine init is per-run, not per-document; a fact the product client must respect).

Measured over the **nine PDF books** in the live archive (probe `pages`, outline count, seconds; oracle from `tests/fixtures/oracle/*/extraction.json`):

| Book | Pages (pdfium) | Pages (oracle) | Outline (pdfium) | Outline (oracle) | Shared titles | Time |
| --- | --- | --- | --- | --- | --- | --- |
| Alice In Wonderland / WTC | 26 | 26 | 5 | 4 | 3 | 0.98 s |
| Bloodlines of the Illuminati | 292 | 292 | 0 | 23 | 0 | 1.12 s |
| Exposing the Dream World | 229 | 229 | 0 | 13 | 0 | 0.56 s |
| Protocol of the Learned Elders | 78 | 78 | 0 | 24 | 0 | 0.23 s |
| The Biggest Secret | 541 | 541 | 32 | 35 | 32 | 1.00 s |
| Biggest Secret Companion | 3 | 3 | 0 | 0 | 0 | 0.05 s |
| The Robots' Rebellion | 367 | 367 | 29 | 32 | 29 | 0.56 s |
| Secret Rituals of the O.T.O. | 247 | 247 | 89 | 89 | 3 | 0.33 s |
| Who Really Rules the World | 107 | 107 | 18 | 25 | 13 | 0.15 s |

**Page count: 9 of 9 exact.** **Text: never byte-identical** (0 of 2 090 pages identical raw, with `\r\n`→`\n` or with control-byte removal too) — but the divergence is small and named:

- **`\r\n` line endings**: pdfium's `FPDFText_GetBoundedText` emits `\r\n` where PyMuPDF emits `\n` (e.g. 21 520 occurrences in The Biggest Secret). Normalising `\r\n`→`\n` is a one-line fix on the Rust side.
- **`\x02` control bytes**: 9–153 per book (e.g. `contrary\x02wise`, `ritually\x02significant`) — PyMuPDF's reader drops them, pdfium keeps them. Normalising away `[\x00-\x1f]` except `\n`/`\t` is a one-line fix.
- **Character volume**: probe/oracle ratio 0.94–1.02, median ≈ 1.01. The outlier is *Exposing the Dream World* (0.938, 831 oracle-only words) — measured per page: the oracle carries a **running header** the probe does not ("Infinite Love is the Only Truth, Everything Else is Illusion" on **31** of its pages, against **2** for the probe, plus stray page-number lines), ~300 characters per page of repeated header text. The body text is present in both; the gap is the header, not missing content.
- **Word sets**: 99.5–99.9 % of the probe's words appear in the oracle on 8 of 9 books; the same outlier is the exception, and its 831 oracle-only words are header fragments (`"'Manager,"`, `"'Divine"`, …) rather than body vocabulary.
- **Outline**: the counts disagree because the reference **supplements** the embedded outline — `legacy/scripts/processing/crunch.py:198` `extract_pdf_outline` runs `get_toc()` then `_detect_major_pdf_sections` and appends detected chapter starts (e.g. Bloodlines 0 embedded → 23; Alice 4 → 4 with one title difference). Where pdfium's embedded count matches, titles agree: The Biggest Secret 32 shared of 32. So the gap is the **detection leg**, not the parser leg — the same `structure.rs` question one level down.

**Time: 0.05–1.12 s per book**, all nine under 1 s each — an order of magnitude below the Python engine's per-document cost recorded in `00244`, and fast enough that the summarising stage (not extraction) remains the pipeline's slow leg.

**Decision for step 3**: take `pdfium-render`. It is the brief's first choice, MIT/Apache (the licence the move is for), builds cleanly against the prebuilt dylib, and its text divergence is two normalisations plus one named book. `pdfspine` stays as the fallback if the *Exposing the Dream World* gap proves structural; `mupdf`/`nupdf` do not settle the licence; `prasasti` waits a year, per the brief.

## Step 3 — the engine lands behind `ExtractionClient` — 2026-12-14

Four modules under `crates/extract/src/engine/`, one concern each, plus the seam that picks between them:

| Module | What it carries |
| --- | --- |
| `native.rs` | The Pdfium bind, **once per process** (`OnceLock`, because a second `bind_to_*` answers `PdfiumLibraryBindingsAlreadyInitialized`). `DATA_CRUNCHER_PDFIUM` names a file or a directory. |
| `text.rs` | The two normalisations step 2 named: `\r\n`/`\r` → `\n`, and every C0 control byte except `\n`/`\t` dropped. Nothing else is touched. |
| `outline.rs` | Bookmarks → the contract's `[level, title, page]`, reproducing `extract_pdf_outline`'s three rules: level 1-based (Pdfium's tree is 0-based), page 0-based, and a bookmark with no destination or past the last page dropped. |
| `mod.rs` | The schema-3 document: `pages`, `outline`, `page_count`, and a source record whose `sha256` comes from `crates/archive` rather than a second copy of the digest. |

`client.rs` carries the choice: `Engine::{Python, Rust}`, `DATA_CRUNCHER_EXTRACTION_ENGINE=rust`, and **`Engine::Rust` reaches a PDF only** — every other format keeps going to the service, which is where the DOCX/TXT/HTML/EPUB text readers live. The default stays `Python`, because the native library is not in CI and a fresh clone has none; a missing library is an `ExtractError::Engine` that names where it looked.

**Two legs stay on the Python side, and the task file says so rather than hiding it** (`engine/mod.rs` header): the **`map.yaml` facts** — page numbering, printed-page labels, the OCR quality pass, structure detection, warnings — so the engine answers an **empty `map` block**, which is what a version-2 capture reads as; and the outline's **detection leg** (`_validate_outline_destinations`, `_detect_major_pdf_sections`). OCR is not here either: every page is reported `ocr: false`, because no Tesseract has run. So flipping the variable does not reach step 6.

Three defects were found by *running* the job rather than reading the code:

- **The library was resolved to the wrong place.** `bblanchon/pdfium-binaries` unpacks to `lib/libpdfium.dylib`, and the plain join named `<archive>/libpdfium.dylib`, which failed `dlopen`. `engine::native::library_in` now looks in the directory *and* its `lib/` child, returning whichever holds the file, and falls back to a path so a failed bind names one. Two tests: a scratch `lib/` layout, and a directory with no library at all.
- **The comparison measured the encoding, not the content.** `compare` now runs `engine::text::normalise` on **both** legs (idempotent on the engine's own pages), so `identical_pages` is a content count.
- **A non-PDF original was fed to Pdfium.** `Encyclopedia_Britannica,_Volume_10` is an `original.epub`, and the engine failed the bind on it; only a loose `original.<pdf>` is paired now.

## Step 4 — the parity job ran over the library — 2026-12-14

`cargo test -p extract --test engine_parity -- --ignored`, with `DATA_CRUNCHER_PDFIUM=/tmp/cruncher-00249-pdfium`. The reference is the frozen capture (`tests/fixtures/oracle/*/extraction.json`, written under PyMuPDF); the probe is the engine over the same book, read off the archive. **13 captures exist and 9 pair** — the other four are the *Encyclopedia Britannica* volumes, whose originals are EPUB. A capture with no book beside it is skipped, not counted.

| Book | Pages (engine/reference) | Identical pages | Char share | Words shared | Outline (engine/reference) | Shared titles | First difference |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Alice In Wonderland / WTC | 26 / 26 | 0 | 99.6% | 1949 of 1956 | 3 / 4 | 3 | page 1 at char 254 |
| Bloodlines of the Illuminati | 292 / 292 | 0 | 99.9% | 15652 of 15737 | 0 / 23 | 0 | page 1 at char 849 |
| Exposing the Dream World | 229 / 229 | 0 | 92.6% | 8326 of 8373 | 0 / 13 | 0 | page 1 at char 0 |
| Protocol of the Learned Elders | 78 / 78 | 0 | 95.9% | 5534 of 5543 | 0 / 24 | 0 | page 1 at char 1 |
| Biggest Secret Companion | 3 / 3 | 0 | 99.3% | 799 of 802 | 0 / 0 | 0 | page 1 at char 6 |
| The Biggest Secret | 541 / 541 | 0 | 99.9% | 16372 of 16491 | 32 / 35 | 32 | page 1 at char 0 |
| The Robots' Rebellion | 367 / 367 | 0 | 99.7% | 10622 of 10673 | 29 / 32 | 29 | page 1 at char 0 |
| Secret Rituals of the O.T.O. | 247 / 247 | 0 | 99.8% | 6210 of 6219 | 88 / 89 | 3 | page 1 at char 368 |
| Who Really Rules the World | 107 / 107 | 0 | 99.5% | 4827 of 4842 | 15 / 25 | 13 | page 1 at char 33 |

What the table says, and which of it is asserted:

- **Page counts exact on 9 of 9** — asserted, not measured.
- **Identical pages 0 on every book**, after both legs are normalised. The residual is layout — where a line breaks, whether a sentence ends in one space or two — which is why text fidelity is measured rather than asserted. Step 2's finding survives the trip through the client, it is not an artefact of the probe.
- **Vocabulary is intact everywhere: 99.3–99.9 %** of the engine's words appear in the reference. *Exposing the Dream World* is the char-share outlier (92.6 %) and a word-share non-event (99.4 %), which confirms step 2's diagnosis: the gap is a **repeated running header**, a small vocabulary at ~300 characters a page, not missing body text.
- **The outline counts disagree wherever the reference supplements** the embedded outline: Bloodlines 0 → 23, Exposing 0 → 13, Protocol 0 → 24 — all of it `_detect_major_pdf_sections`. Where the embedded outline is nearly the whole of it, the counts are close and the shared titles are the ones both keep (Biggest Secret 32 of 35, all 32 shared; Robots 29 of 32, all 29 shared).
- **The one number worth chasing: Secret Rituals of the O.T.O.** — 88 entries against the reference's 89, but **3 shared titles**. Two causes, both named: `from_bookmarks` drops a bookmark with no destination (step 2 counted 89 before that filter), and the two walkers do not order or title a nested tree the same way. It is the same book step 2 flagged, and it is the detection leg seen from the other side.
- **The first difference is on page 1 of every book**, at char 0 on three of them — the divergence starts at the first line, which is the header/footer and line-break question rather than lost content.
## Step 5 — the map facts and the non-PDF readers are ported — 2026-12-14

The two legs the engine header used to record as "staying on the Python side" are now Rust, and the
non-PDF formats are ported beside them. `Engine::Rust` reaches **every** format it reads
(`crates/extract/src/client.rs`), so the interpreter is reachable for nothing but the reference.

**What landed.**

| Module | Carries |
| --- | --- |
| `engine/map/mod.rs` | The `map` block: `page_numbering` (the four semantics keys plus the 30 PDF facts), the three `structure_detection` cases, `outline_destination_checks`, `extraction_quality`, the warning order, `_finalize_ocr_quality`'s in-place rewrite. `source_block` is the non-paged shape. |
| `engine/map/entries.rs`, `metadata.rs`, `quality.rs` | Page ranges, printed numbering and back matter, the per-page quality pass. |
| `engine/structure/` | The destination check, the text detection, the typography fallback, and `combine` — the reference's merge, with the front matter added last and once. |
| `engine/read.rs` | One pass per page: text, `FPDF_GetPageLabel`, image-object count, and span lines rebuilt from characters. |
| `engine/sources/` (+ `sources.rs`) | DOCX, EPUB, HTML and plain text — seven modules, one concern each. |

**Verified:** `cargo test --offline -p extract` — 166 unit tests pass, clippy clean at
`--all-targets`; `cargo test --offline --workspace` green; the ignored jobs all pass with
`DATA_CRUNCHER_PDFIUM=/tmp/cruncher-00249-pdfium` (engine tests 4, parity job 11.3 s over the
library, client tests 5). The map block was checked **on a real book**: `total_pages` and
`total_pdf_pages` equal the extraction's page count, `extraction_quality.checked_pages` matches,
`page_numbering` is an object, `processed_at` is the caller's clock, and `document`/`entries` are
absent — which is the shape `crates/chunk` merges into `map.yaml` (`commands/ingest.rs:151`).

**Non-PDF parity, measured by the sub-agent** (`cargo test -p extract --lib -- --ignored`):
**3 931 sections, 0 named disagreements** across all seven fields. The four Britannica EPUBs agree
exactly — 949/949, 1005/1005, 1000/1000, 967/967 — and the HTML leg ran over ~4 000 spine files.
DOCX, TXT and a chapter-style EPUB have **no book on disk** (13 originals: 9 PDFs, 4 EPUBs), so those
are measured against fixtures the test builds, marked `(fixture)`.

**Differences found and recorded rather than smoothed:**

- **`regex` has no look-around.** The reference's `(?![\d.])` and `(?=$|(?:\.(?!\d)|[:\s-]))` on the
  chapter markers cannot be compiled, so the boundary rule is checked in code
  (`structure::text::marker_boundary`). Its `\.(?!\d)` branch can never fire — the `(?![\d.])` in
  front of it already rejects a dot — which is why the ported rule is "end of line, or `:`, `-` or
  whitespace".
- **Python's `max` keeps the first** equally-scoring line; `max_by` keeps the last. The typography
  leg now folds and keeps the first, which is the page's reading order.
- **`str.isupper()`** has no Rust equivalent on `String`; `is_uppercase` is written here as "at least
  one cased character and every cased one uppercase", with `is_alphabetic` standing in for "cased".
- **The printed index sits on its own line** with the number under it (`^\s*Index\s*[.\s]*\n\s*\d+\s*$`);
  `Index  210` on one line is *not* the reference's form, and the port does not read it as one.
- **The image count is a different count.** PyMuPDF's `get_images(full=True)` reads the page's
  resource dictionary and reaches images nested in form XObjects; Pdfium's page objects are the
  content stream's own. A page whose image is nested can be reported by the reference and not here.
- **The wire encoding differs on a non-grouped source**: `Section` writes `"source_range": null` and
  `"source_locations": []`, where the reference's dict omits both keys. The values agree; the bytes
  do not. `skip_serializing_if` on `Section` is the open call.
- **Line grouping is coarser.** Pdfium hands over characters, not lines, so the typography leg groups
  a run of characters on one baseline and splits on size or boldness. A two-column page interleaved by
  reading order comes out as one mixed line. Measured by the parity job, not asserted away.
- **Errors carry no `ValueError:` prefix** on the non-PDF path — the reference's prefix names its own
  implementation, not the failure.

**Left, and what each costs:**

- **OCR** — render the page (`page.render()`), hand it to the same Tesseract binary, restore drop caps.
  The quality pass and its warnings are already ported, so they name the pages that still need it.
- **Step 6** — flip the default engine, retire `scripts/extract_service.py` into `legacy/scripts/`.
  The native library is not in CI, which is why the default is still Python.

## Step 6 — the OCR leg runs, and Tesseract's answer is measured — 2026-12-14

`crates/extract/src/engine/ocr.rs` (new) — the reference's `_read_pdf_page_text` (line 993) and its
document-level enable rule (`create_map_yaml`, line 802). The rule the port keeps is the one that is
easy to get backwards: **OCR is enabled for the whole document, not decided per page.** Forced by
`--ocr`, disabled by `--no-ocr`, otherwise auto — and auto means the quality pass found image-only
pages. A page is then OCR'd when its own text is under 40 non-whitespace characters, and its text is
replaced **only where the recognised text is longer**, prefixed `[OCR-derived text; physical page N]`.

**The image is a PPM, not a PNG.** The reference hands PyMuPDF's PNG bytes to Tesseract's stdin;
`pdfium-render` without the `image` feature gives raw RGBA and leptonica reads netpbm natively, so a
`P6` header over the same pixels is the smaller route and adds no compression dependency. The alpha
channel is dropped (the reference renders `alpha=False`), and the image is written by a thread — a
page at 2× is larger than a pipe buffer, so writing on the calling thread while the child fills
stdout would deadlock. `DATA_CRUNCHER_OCR_LANGUAGE` (eng), `DATA_CRUNCHER_OCR_DPI` (2) and
`DATA_CRUNCHER_OCR_TIMEOUT` (120 s) are read as the reference reads them; a timeout keeps the native
text, and a missing binary warns once per document rather than failing the run.

**`--ocr` / `--no-ocr` are wired.** `crates/cli/src/args.rs` already parsed them into
`arguments.ocr` and nothing consumed it; the value now travels `Arguments → batch::request_for →
ingest::Request.ocr` and `commands/mod.rs → chunk::run`, and reaches the engine as
`ExtractionClient::with_ocr` → `engine::document_with`. The Python leg ignores it, because the
service decides for itself and takes no flag.

**Measured — the same scanned page on both engines.** No book in the library is scanned (all 13 have
`image_only_pages: []`), so the comparison ran on a fixture built in `/tmp/ocr-parity`: page 1 of
`The Biggest Secret` rendered at 2× and re-inserted as an image-only PDF.

| | Rust engine | Python service |
| --- | --- | --- |
| `extraction_quality.ocr_pages` | `[1]` | `[1]` |
| `pages[0].ocr` | `true` | `true` |
| page text | `[OCR-derived text; physical page 1]` + 3 lines | the same, byte for byte |
| wall clock | 0.89 s | 1.01 s |

Forced `--ocr` over the whole 541-page book (`The Biggest Secret`) ran **5.98 s total** and substituted
**pages 2 and 4** only — the rest have real text layers, so the 40-character trigger skips them. That
is the behaviour worth pinning: OCR is not a pass over every page.

**Verified:** `cargo test --offline --workspace` green — `extract` now carries **170 unit tests**
(4 new: the 40-character trigger, the three policy states, the PPM header, the missing-binary
classification), clippy clean at `--all-targets` for the workspace.

**Left:**

- **Drop caps.** `_restore_pdf_drop_caps` (line 902) re-reads a page's first glyph at display size
  after OCR; the map's `restored_drop_caps` is therefore still empty, and the engine header says so.
- **Step 7** — flip the default engine, retire `scripts/extract_service.py` into `legacy/scripts/`.
  The native library is not in CI, which is why the default is still Python.

## Step 7 — drop caps are restored, and both legs measured over the whole library — 2026-12-14

`crates/extract/src/engine/dropcaps.rs` (new) — the reference's `_restore_pdf_drop_caps` (line 902),
which runs **before** OCR inside `_read_pdf_page_text` (line 995), so the substitution rule compares
against the restored text. `engine/mod.rs` now runs it first, then OCR, then the structure legs.

The rule is geometric: an isolated capital at least 1.5× the page's median word height, whose right
edge sits within 3 points of a word starting lower-case directly beneath it, and whose word begins a
line exactly once. `statistics.median` averages the two central values on an even count; the capital
is spliced in front of the word with nothing between them, as the reference does.

**Two ports of the reference's own workarounds.** `re.compile(r"(?m)^([ \t]*)<word>(?!\w)")` needs
look-around, so the trailing `(?!\w)` is checked in code — the same move the chapter markers made.
And the coordinates: PyMuPDF's boxes are top-down, Pdfium's user space is bottom-up, and every
comparison the rule makes is a difference or a distance *within one system*, so the arithmetic
carries over unchanged. One asymmetry is recorded: the reference compares the boxes' **top** edges
and this compares their **bottom** ones, which for words sharing a baseline is the same number.

**Measured over the library — 8 PDFs, both engines, auto policy, no flags:**

| | Python service | Rust engine |
| --- | --- | --- |
| books receiving OCR | 3 | 3 |
| `ocr_pages`, page for page | `[1,51,105,106,115,120,161]`, `[2,4]`, `[1,367]` | the same three lists, **0 disagreements** |
| books with a restored drop cap | 1 | 1 |
| drop-cap records | 12 | 9 |

The parity job itself (`tests/engine_parity.rs`) now runs 24.4 s over the library, up from 11.3 s —
the difference is the two legs doing real work on three books.

**The drop-cap difference, named:** the same 9 pages are found, and the letter agrees on every one of
them (A@27, H@41, T@80, T@118, I@167, T@187, U@206, A@221, I@227). The reference finds three more —
7 (I), 131 (O), 155 (I) — and its `following_text` values are word *fragments* ("n", "s", "ow", "he",
"f") where this port's are whole words ("global", "don't", "going", "different", "pictures").

The cause is word segmentation, not the geometry: PyMuPDF's `get_text("words")` splits a line at
inter-glyph gaps, so a drop-cap glyph drawn apart from its word yields the word's tail, and that tail
is what sits at a line start in `get_text("text")`. This port groups a run of characters on one
baseline, so the word stays whole and the tail never begins a line. Matching it would mean
reproducing PyMuPDF's gap threshold, which is a line-segmentation question rather than a drop-cap
one — measured here, not asserted away.

**Verified:** `cargo test --offline --workspace` green — `extract` carries **175 unit tests**
(5 new: the median on both counts, the capital's height test, the unique nearest follower, the
line-start match, one record per page), clippy clean at `--all-targets`, and the ignored jobs pass
with `DATA_CRUNCHER_PDFIUM=/tmp/cruncher-00249-pdfium`.

**Left — none.** Step 8 landed as `6948e385` (*the Rust engine is the default, and the service is
the reference it falls back to*), and the two fixes `00251`'s audit produced on top of it landed as
`cbb1611` and `7434b9dc`.

## ✅ Completed — 2026-12-15

**What was done.** The pipeline's PDF engine is `crates/extract`'s Pdfium engine and it is the
**default**: `ExtractionClient` dispatches to it for every format the Rust readers handle, and a
machine with no bound library falls back to the service and names `DATA_CRUNCHER_PDFIUM` rather
than failing a run. `legacy/scripts/extract_service.py` (PyMuPDF) is the reference the parity jobs
compare against, reached by `DATA_CRUNCHER_EXTRACTION_ENGINE=python`. Across the work: the schema-3
contract frozen against what the pipeline reads (step 1); the engine measured on the library before
it was written (step 2); the engine behind the client (step 3); the parity job run over the library
(step 4); the map facts and the non-PDF readers ported (step 5); the OCR leg ported with Tesseract
unchanged (step 6); drop caps restored from character geometry (step 7); the default flipped and the
service retired into `legacy/` (step 8); and `00251`'s Fix 1 — the service takes the project root,
and the Pdfium bindings are taken once.

**How to verify.**

```bash
DATA_CRUNCHER_PDFIUM=/tmp/cruncher-00249-pdfium/lib/libpdfium.dylib cargo test --offline --workspace
DATA_CRUNCHER_PDFIUM=/tmp/cruncher-00249-pdfium/lib/libpdfium.dylib cargo test --offline -p extract --test engine_parity -- --ignored
cargo clippy --offline --locked --workspace --all-targets -- -D warnings     # and the same at ui/
DATA_CRUNCHER_EXTRACTION_ENGINE=python crunch input/<book>.pdf --chunk --output output/
```

**What is still open, and is recorded rather than closed.** Four differences the two legs carry,
each named where it is measured: the wire-encoding gap (`skip_serializing_if` on `Section`), the
drop-cap word segmentation (PyMuPDF splits at inter-glyph gaps, so the reference finds three more
pages and its `following_text` values are word tails), the image-count difference, and line grouping
from characters. None of them changes a page range, and none is asserted away.
