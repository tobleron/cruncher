> **Historical plan snapshot (2026-11-29/30) — superseded.** Folder names
> (`tasks/000_to_do/`), paths (`webserver.py`) and statuses below describe
> 2026-11-30, not the current tree. Living state: `AGENTS.md`, `tasks/`, `git log`;
> session notes from 2026-12-13 live in `sessions/`.

# Data_Cruncher Improvement Plan

## Goal

Build a professional local document Q&A workflow: ingest ebooks and documents, preserve source integrity, extract clean text, create accurate structure-aware chunks with trustworthy page references, generate faithful LLM summaries, and retrieve relevant evidence for chat. Never claim certainty where the source is ambiguous; report quality warnings and gaps.

## Current baseline

- [x] Read project instructions, README, and main processing 
- [x] Confirmed the project directory currently has this project is a Git repository/history; preserve copies before risky migrations.
- [x] Found the sample `data/input/David Icke - Children of the Matrix .pdf` (458 pages).
- [x] Confirmed the sample PDF has no embedded outline (`get_toc()` returns zero entries).
- [x] Found an existing 26-entry archive map and 26 pre-split PDF chapter/section files to use as comparison evidence.
- [x] Confirmed current main-pipeline fallback splits PDFs into fixed five-page groups, which cannot identify chapter boundaries.
- [x] Confirmed current summarizer used extractive sentence scoring, contrary to requirements.
- [x] Replaced chunk summary generation with OpenAI-compatible local chat completions (defaults to `http://localhost:8080/v1`, model `granite`; supports `DATA_CRUNCHER_LLM_BASE_URL`, `DATA_CRUNCHER_LLM_MODEL`, and `DATA_CRUNCHER_LLM_API_KEY`).
- [x] Syntax-compiled `_python_scripts/summarizing/summarize.py` successfully.
- [x] Verify current endpoint availability and make a real summary call. Validated 2026-11-29 against `http://localhost:8080/v1` (`Granite-4.0-H-350M` on llama.cpp): `granite` alias accepted, real 4-chunk summary and document overview generated cleanly.

## Phase 1 — Establish trustworthy baseline and safety

- [ ] Record current source tree and identify generated, duplicated, and canonical data locations.
- [ ] Inspect the sample PDF page-by-page around known chapter transitions, front matter, picture section, bibliography, and index.
- [ ] Compare existing 26 chunk PDFs and map entries against original page text; record exact successes, misses, split/overlap errors, blank pages, and OCR/extraction problems.
- [ ] Complete a non-destructive evaluation/report command covering source page coverage, gaps/overlaps, empty chunks, heading evidence, map consistency, and archive checksum integrity. The PDF structure diagnostic now reports mapped-range gaps/overlaps and mapped-start agreement; chunk emptiness and archive checksum remain covered by archive verification, not this diagnostic.
- [x] Ensure processing stages write to a temporary version and only publish complete, validated archive entries.
- [x] Make archives immutable by content checksum/version; changed inputs create a new version and never destroy the previous good archive.
- [x] Make cache hits conditional on a complete valid archive, not only a matching checksum file.
- [x] Add clear failure messages and avoid reporting success when required artifacts are missing or malformed.

## Phase 2 — Extraction and structure-aware chunking

- [ ] Define one canonical extraction/chunk/map data model shared by all formats and CLI entry points.
- [ ] Use PDF text, typography/layout, page labels, embedded outline, printed TOC, and detected headings as independent evidence sources.
- [x] For scanned/image PDFs, detect low-text pages and support OCR as an explicit, quality-reported path rather than silently emitting empty chunks.
- [x] Use printed contents as structural evidence and detect front matter, body, appendices, bibliography, and index regions; warn when a printed index has no detected source section. (The contents page remains inside the front-matter range.)
- [ ] Reconcile printed TOC page numbers with physical PDF page indices using heading-text matches and explain confidence/evidence in the map.
- [x] Infer chunk ends from the next verified chapter/section start; preserve outline levels and avoid treating arbitrary short lines as chapters.
- [x] Use layout-aware heading detection and conservative text cleanup; record reconstructed drop-cap evidence in map metadata.
- [ ] Add spaCy only where measured to help sentence/paragraph segmentation or noise detection; keep it optional if its model/runtime cost is not justified.
- [x] Replace arbitrary five-page chunk fallback with explicit structural detection and report when no reliable PDF section starts are found.
- [x] Keep source physical page spans on every PDF chunk; printed page labels are not yet consistently mapped.
- [x] Implement and validate PDF, DOCX, TXT, EPUB, and HTML extraction on sample/fixture documents.
- [ ] Ensure deterministic output for the same source, configuration, and tool versions.

## Phase 3 — LLM summaries and local chat

- [x] Replace programmatic chunk summaries with local OpenAI-compatible chat completion calls; fail explicitly if the model cannot be reached. Removed the unused sentence-ranking implementation and converted the legacy detailed-summarizer command to use the same LLM-only service.
- [x] Validate endpoint/model discovery and request compatibility with the user's llama.cpp server and Granite model. Confirmed `GET /v1/models` and `POST /v1/chat/completions` work with `Granite-4.0-H-350M` (and `granite` alias).
- [x] Bound large chapter requests by a conservative configurable character budget; split oversized sources losslessly, summarize parts with the LLM, and synthesize those summaries with the LLM.
- [x] Generate chapter summaries and a document overview with the LLM; record model, endpoint, prompt version, and source chunk/page range.
- [ ] Prevent unsupported additions with grounded prompts and source checking; indicate extraction gaps or uncertainty.
- [x] Add bounded retry/backoff for transient summary/chat endpoint errors and rollback-safe summary pair publication; web summary folders publish only after full completion.
- [ ] Implement chat retrieval over complete source chunks, with lexical search baseline and optional local embeddings/reranking if available and useful.
- [x] Include retrieved source excerpts and physical page/chapter citations in chat context and responses.
- [x] Prompt the model to say when evidence is insufficient; web UI supports selecting additional documents to broaden retrieval.
- [x] Keep chat and summaries local by default, disable automatic embedding-model downloads, and document endpoint behavior.

## Phase 4 — Archive, CLI, and user experience

- [ ] Adopt canonical archive layout: original source, SHA-256 manifest, extraction/quality report, map, chunks, summaries, and index.
- [ ] Keep `data/output/` as derived/exportable artifacts and avoid symlink tricks that obscure ownership or break portability.
- [ ] Add safe migration/read support for current archive entries and existing user data.
- [x] Support list, process, summarize, chat, inspect, verify, and quality-report commands consistently. Added `inspect` (`--inspect-archive`) and `quality-report` (`--quality-report`) to `_python_scripts/processing/crunch.py` and `_python_scripts/crunche.sh`.
- [ ] Add progress and actionable diagnostics for large books and local-model calls.
- [x] Add a local multi-file upload/chat web app using Python's standard-library HTTP server, with background serial processing, a progress polling API, upload retention, archive selection, and local LLM settings.
- [x] Keep the listener bound to loopback by default; expose base URL/model settings in the UI, persist non-secret settings, and keep API keys in server memory.
- [x] De-duplicate archive versions with the same source checksum in the chat selector, showing the newest verified processing version.
- [x] Add app-level chapter retrieval for explicit chapter numbers and opening/ending references; include relevant missing-index map warnings as grounded chat evidence.
- [x] Filter low-relevance lexical matches relative to the best match so generic question words do not pad the model context or citations with unrelated chapters.
- [x] Add retryable LLM summary generation for already archived documents; a model outage does not require re-uploading or re-chunking.
- [ ] Exercise multi-file upload through a real browser session and verify progress updates while a long document is processing.
- [x] Document local llama.cpp endpoint configuration, formats, extraction limits, and archive recovery behavior in README.
- [ ] Keep environment portability as a later improvement; current target is this Mac, with Rust binary portability considered separately from Python extraction/model dependencies.

## Phase 5 — Validation and completion audit

- [x] Build a representative corpus from the 16 PDFs and 29 EPUBs added to `data/input/`, plus DOCX, TXT, and HTML fixtures. Diagnostic reports cover PDF heading candidates, map consistency, and archive integrity; manual boundary review remains open.
- [x] Run end-to-end processing and local LLM summarization when the endpoint is available.
- [x] Review every detected section start for the sample ebook against source headings and report boundary start precision/recall (25/25); note that this is one PDF, not universal accuracy.
- [x] Confirm sample pages are covered 1–458 by front matter, body/section, appendix, bibliography, or extraction warning; the absent printed index is explicitly flagged.
- [x] Verify the current sample archive checksum, copied-source identity, map validity, and chunk/page coverage. Simulated interruption recovery is now covered by regression test (`test_interrupted_processing_does_not_publish_partial_archive_or_hit_cache`).
- [x] Ask representative questions whose answers occur in different chapters, footnotes/tables (if supported), bibliography, and index; verify answer evidence and citations manually. Verified live against `Granite-4.0-H-350M`: chapter 1, bibliography, missing-index map warning, and out-of-scope unanswerable query all returned grounded responses with exact citations.
- [x] Run all focused chat/format/PDF/summarization/webserver regressions (32/32 passing, including real loopback HTTP upload/progress/settings/chat).
- [x] Compile the current Python entry points and check the web UI JavaScript body with Node syntax validation (2026-11-29).
- [x] Update README and this plan with completed work, remaining limitations, and the exact next action.
- [ ] Do not claim “100% guaranteed”; instead demonstrate integrity checks and transparently report unresolved/low-confidence source regions.

## Session handoff notes

### Progress updates (latest session)

- [x] Main PDF path supports PyMuPDF `get_toc()` and major-heading detection; arbitrary five-page fallback and duplicate chunk method were removed.
- [x] Latest isolated PDF run produced 26 non-empty map entries covering physical pages 1–458 contiguously, including front matter, picture section, appendices, and bibliography. The printed TOC lists an index that appears absent from the source; this is flagged.
- [x] Reviewed all 25 TOC-listed body sections against a fresh source-heading scan: every section start matched the same physical PDF page (25/25); all intervening ends are the prior page before the next section, with complete 1–458 coverage.
- [x] Added PDF coverage validation and copied-original SHA-256 verification before archive publication.
- [x] Archive destinations and output indexes include the source checksum; existing archives are not deleted.
- [x] Added LLM chapter summaries, LLM-synthesized document overview, and local LLM-grounded chat answer path. Endpoint calls remain unverified because localhost:8080 was unavailable.
- [x] Added standard-library extraction for TXT, HTML, EPUB, and DOCX; minimal fixture checks passed for each format after fixing TXT heading detection and EPUB media-type filtering.
- [x] Optional OCR path for low-text PDF pages marks OCR-derived pages in the map/chunks; a synthetic image-only PDF recovered a heading through local Tesseract.
- [x] Added a read-only PDF structure diagnostic and TOC cross-check artifacts under `data/output/` for the sample ebook.
- [x] Fixed embedded-outline ranges when multiple headings share a physical page and when the first bookmark starts after page 1; collisions are grouped and disclosed in map/chunk metadata.
- [x] Deduplicated repeated index and bibliography running headers so multi-page back matter becomes one section per region.
- [x] Added low-confidence typography-based heading fallback for PDFs without bookmarks or numbered chapters; reports candidate evidence and asks for review rather than silently claiming certainty.
- [x] Added and ran `tests/test_pdf_structure.py`; all five PDF regressions pass (same-page bookmarks, front matter before the first bookmark, repeated index/bibliography headers, missing printed index, typography fallback).
- [x] Added and ran `tests/test_document_formats.py`; TXT, HTML, DOCX, and EPUB heading extraction each produce two correct logical chunks, including spelled-out TXT chapter numbering.
- [x] Added and ran `tests/test_summarizing.py`; oversized source splitting is lossless, summaries are LLM-synthesized, transient endpoint failures retry, and model/prompt/page provenance is recorded.
- [x] Added and ran `tests/test_chat.py`; explicit chapter requests retrieve the correct page-mapped source and transient local endpoint errors retry.
- [x] Fixed both CLI scripts to import shared `_python_scripts/utils.py` from the scripts directory; `bash _python_scripts/crunche.sh crunch 'data/input/David Icke - Children of the Matrix .pdf' --help` now succeeds and exposes the expected flags.
- [x] Detected and conservatively reconstructed 24 decorative drop-cap initials from isolated glyph geometry in the sample PDF; restored text is recorded by physical page in map extraction metadata. Regenerated a checksum-versioned archive and verified its manifest/map/chunk counts.
- [x] Rendered a contact sheet of every reconstructed initial against its source page; all 24 restorations match the printed text, and the ambiguous large “O” near “OK” was correctly excluded.
- [x] Added local web app prototype in `webserver.py`: multi-file uploads for PDF/DOCX/TXT/EPUB/HTML, retained upload originals, background serial processing, progress API/UI, archive selection, multi-document cited chat, and editable local LLM endpoint/model settings. LLM summary failure leaves the verified archive available and is reported as a warning.
- [x] Added `web` CLI command and README setup/configuration notes.
- [x] Web app JavaScript syntax, duplicate/missing DOM IDs, Python import/CLI help, GET route handlers, multipart upload parsing/retention, document listing, and the upload response were checked directly without binding a TCP port.
- [x] Ran the actual background job worker on a temporary two-section TXT fixture; it archived two chunks, reached 100%, passed archive validation, and its temporary artifacts were removed.
- [x] PDF progress callback was exercised across the 458-page sample (490 updates across structure scan, chapter extraction, and archive publication); fixed a regression so the progress value is monotonic.
- [ ] Validate the web app over a real HTTP connection. Attempted to bind `127.0.0.1:8765`; this environment's sandbox returned `PermissionError: Operation not permitted`, so browser behavior has not yet been exercised.
- [x] Inspected candidate section starts against source pages and recorded sample boundary precision/recall plus unresolved index/image-only regions in `data/output/toc_boundary_crosscheck.json`.
- [x] Extended the read-only PDF diagnostic to compare map starts with source heading candidates, report mapped physical page labels and per-title token evidence, and flag map range gaps/overlaps/out-of-bounds. Verified on the book: 25/25 mapped non-front-matter starts agree with detected candidates, all title terms appear on their mapped pages, and coverage is contiguous; this is a consistency result, not independent ground truth.
- [x] Added a synthetic regression for map coverage and boundary comparison.
- [x] Removed remaining programmatic prose-summary paths and added an LLM-backed legacy chunk-summary compatibility CLI; a mocked-model regression confirms the generated text comes from the LLM service.
- [ ] Still required: robust archive migration/force policy, test drop-cap geometry against more PDF designs, real local-LLM endpoint validation, web HTTP/browser validation in a runtime that permits loopback binding, and full end-to-end validation.

- Working directory: `/Users/r2/Desktop/Data_Cruncher`.
- This folder did not contain `.git` when checked; avoid destructive edits and retain recoverable source data.
- Bundled interpreter: `portable_tools/venv_data_cruncher/bin/python`; PyMuPDF is available there (system Python did not have `fitz`).
- Sample source: `data/input/David Icke - Children of the Matrix .pdf`.
- Existing comparison data: `data/archive/David_Icke_Children_of_the_Matrix/map.yaml` and `processing/pdf_chunks/`.
- Local LLM endpoint expected at `http://localhost:8080/v1`; last observed unavailable. Start it before validating summary/chat calls.
- Most recent implementation changes: removed remaining programmatic prose-summary paths. Current regression suite: 16/16 passing; Python and web UI JavaScript syntax checks pass.
- Next actions, in order: (1) manually review low-agreement PDF structure diagnostics and sample EPUB page-group boundaries; (2) validate summary and chat requests against Granite when `localhost:8080` is running; (3) exercise uploads/progress/chat in a runtime that allows loopback HTTP; (4) test archive interruption/recovery and document any remaining uncertainty. The current sandbox blocks the live endpoint connection and loopback bind.

### Latest continuation (2026-11-29)

- [x] Replaced the stale statement above: the input corpus now has 16 PDFs and 29 EPUBs (45 files, 44 unique SHA-256 values; one duplicate PDF).
- [x] Detected that scanned Encyclopedia Britannica EPUBs store each scan as `page_N.html`; the old extractor flattened the OCR into generic repeated chunks. Added page-aware grouping that retains EPUB source page ranges and XHTML filenames and marks these groups as non-semantic in `map.yaml`.
- [x] Kept chat citations for EPUB source pages distinct from physical PDF page numbers.
- [x] Added scan-style EPUB and chat-citation regressions while preserving semantic EPUB heading behavior; full suite now passes 26 tests.
- [x] Force-reprocessed all 29 EPUBs. All completed. Refreshed `data/output/corpus_quality_report.json`: 45 valid source/archive matches, 29,791 chunks, zero empty chunks, all 29 EPUB maps use source-page grouping, and 44 archives have integrity manifests (one legacy archive has no manifest).
- [ ] Manually inspect representative Britannica page groups and representative PDF boundaries. Grouping by source page improves traceability but does not determine encyclopedia article boundaries.
- [ ] Refresh per-PDF structural diagnostic JSON against the latest maps and complete broad manual PDF boundary review.
- [ ] Continue with LLM summary/chat checks when the configured local endpoint is reachable and browser HTTP checks in an environment that permits loopback binding.
- [x] Investigated the low diagnostic score for the 78-page Protocols PDF. Source text contains explicit `PROTOCOL NO. 1–24` starts; the extractor had incorrectly fallen back to one-page retrieval chunks. Added protocol-number heading detection, regenerated the archive as 24 chunks (front matter plus 23 page-level starts; two protocols sharing a page are grouped), and refreshed its diagnostic: 23/23 mapped starts match, with zero map issues. Manual review remains necessary for the combined same-page boundary.
- [x] Reviewed *The Biggest Secret* against its embedded outline. Typography fallback had added 14 citation/body-text boundaries. Restricted numbered typography candidates to short, strongly styled low-number headings and rejected implausible long/high-number chapter candidates. Reprocessed: map reduced from 46 to 33 entries, retaining the outline's chapters, bibliography, index, and illustration index. Refreshed corpus and PDF diagnostics; all 26 regressions pass.
- [x] Added a regression test that index questions retrieve the main and illustration indexes while excluding a chapter that merely mentions an index; full suite now passes 27 tests.
- [x] Ran optional Tesseract OCR on all nine PDFs with image-only pages. OCR text was recovered on reported pages; four pages remain image-only (mostly covers/illustrations) and remain flagged. Refreshed the corpus report and all PDF diagnostics against the current maps: 45/45 valid archives have integrity manifests, zero empty chunks, and the full suite passes 28 tests.
- [x] Added retrieval support for spelled-out chapter numbers when the chunk title omits the number but its source text has a standalone heading. Verified on *The Biggest Secret*: “chapter twenty” retrieves “Casting the spell,” pages 478–500. Added regression; full suite now passes 29 tests.
- [x] Inspected *Who Really Rules The World* after a low chapter-candidate score. It is a compilation of saved web pages and promotional sections rather than a conventional ebook; its page-title boundaries should be assessed as source sections, not chapters.
- [x] Validated live local LLM (`Granite-4.0-H-350M` at `http://localhost:8080/v1`) end-to-end for summarization and chat. Fixed `summarize.py` CLI archive mode so `page_range` is populated from `map.yaml`/chunk headers instead of `"?"`. Fixed `chat.py` bibliography retrieval prioritization and added `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` (default `120000`) evidence budgeting so large unrelated chapters do not overwhelm local models.
- [x] Validated `webserver.py` over a real loopback HTTP connection (`tests/test_webserver.py`: `GET /`, `POST /api/settings`, multi-file `POST /api/upload`, `/api/jobs/<id>` progress polling, `GET /api/documents`, and `POST /api/chat`), plus live `POST /api/chat` against `Granite-4.0-H-350M` returning cited bibliography sources.
- [x] Inspected representative Britannica EPUB page groups (`Encyclopedia Britannica, Volume 1.epub`, 1,005 chunks, explicit non-semantic warning in `map.yaml`) and `Bloodlines of the Illuminati.pdf` (`typography_fallback` bloodline headings).
- [x] Added `inspect` (`--inspect-archive`) and `quality-report` (`--quality-report`) CLI commands to `_python_scripts/processing/crunch.py` and `_python_scripts/crunche.sh`, plus simulated interruption/recovery regression test. Full suite now passes 32/32 tests.
- [ ] Clean up temporary web uploads from `data/input/uploads/` after archiving and surface explicit "Already in archive" notices when uploading a duplicate SHA-256 checksum.
- [ ] Add a dedicated Archived Library section (read from `data/archive/`) clearly distinct from the upload panel, plus a ChatGPT/Gemini-style left sidebar with named, switchable chat sessions and a `+ New chat` button to reset model context and open an isolated message thread.

---

# 3-Pass Polished-Document + Multi-Mode Chat Plan (new requirements, 2026-11-30)

Full working copy also at `/Users/r2/.opencode/plan/Plan.md`. Tasks populated in `tasks/000_to_do/001..015`. 

## Correction: chunk != guaranteed chapter+page-range
A chunk is **not guaranteed** to be one chapter + one page range. Well-structured PDFs -> one chunk per chapter/section with page range; otherwise low-confidence ~2000-char physical-page groups, `(part N)` splits, EPUB scan-page groups; pages labelled or "unknown". (`crunch.py chunk_document`, `_fallback_pdf_page_groups`, `extract_text_sections`, EPUB; `toc_chunker.py`.)

## New 3-pass pipeline (checksum-cached in `data/archive/`)
0. Existing: SHA-256 `cksum`; immutable versioned archive; `_archive_entry_valid`; integrity manifest; structure-aware chunking + `map.yaml`; optional OCR (**kept for now, revise later**). 
1. **PASS 1 EDITORIAL FORMATTING (new, NOT summarizing):** each chunk -> local LLM, system prompt = **English editor professor**; **minimal-change** faithful **Markdown**; fix garbled chars/OCR noise, spelling, grammar, punctuation, broken line breaks/hyphenation, formatting; proper chapter title; **no content loss**; **preserve intentional non-English words/terms AS IS**; **original page range inside every chapter**; per-chunk checkpoint + atomic publish; explicit failure if LLM down. 
2. **Aggregate -> `_Polished.md`:** ordered single polished doc incl. cover title, front matter, contents, all chapters, appendices, bibliography, index; per-chapter provenance; kept `original`/`map.yaml`/`chunks_adoc/`. 
3. **PASS 2 SUMMARIES FROM POLISHED CHAPTERS:** per-chapter separately; keep `DocumentSummarizer` faithfulness + oversized split + checkpoint; aggregate -> **`_Summary.md`** (+ keep `summary.json`; don't silently drop `summary.md`). 

## Caching / idempotency
Same ebook + same SHA-256 -> **loaded, not redone**. Cache `_Polished.md`, `_Summary.md`, `summary.json`, per-chunk/per-chapter parts, checkpoints; `prompt_version` + model/config invalidation; atomic; reuse only if complete+valid. (Consistent with summaries-on-by-default + `--no-summarize`; Pass 1 first.)

## Page-range fidelity
Per polished chapter always emit original page range; distinct `PDF_PHYSICAL_PAGE` vs `PRINTED_PAGE` vs `CONTENT_PAGE` vs `CHUNK_PAGE_RANGE` vs `SUMMARY_PAGE_RANGE`; separate title page; unknown/not inferred; low-confidence + OCR-derived flags; **no invented pages**. Deep dive cites exact original pages.

## Post-summary modes (after `_Summary.md`; chat disabled until ready)
1. **Key-points index:** read `_Summary.md` -> **NN most important key points -> numbered-title topics** in chat -> choose number -> chat on topic w.r.t. document. **NN = 50 default; user range 10-100.** topic->source mapping; original-page citations. 
2. **Concise summary:** read `_Summary.md` -> shorter overall overview; no new facts. 
3. **Deep dive:** inject **ENTIRE `_Polished.md`**; any/needle-in-haystack; original-page citations. 

## Token gating (exact + hard)
- exact `count_llm_tokens` -> llama.cpp `/tokenize`; labelled `(len+3)//4` estimate fallback; `n_ctx` via `/props`; per-slot; reuse `/api/context-estimate`. 
- budget = system + `_Polished.md`/`_Summary.md` + mode + history(post-compaction) + **output_reserve** + margin vs `n_ctx`. 
- **Deep dive:** if `_Polished.md` won't fit OR `n_ctx` unknown -> **not allowed; summary only**. 
- **Chat disabled:** if `_Summary.md` won't fit -> **chat disabled**. Reuse `CHAT_DISABLED_WHILE_WORKING`/`summarization_active`. No silent truncation. 

## Delta (have vs need) — see `tasks/000_to_do/`
ALREADY HAVE: checksum cache+validity+manifest+atomic+rollback+retry; structure-aware chunking+page ranges+OCR+cleanup+drop-cap+warnings; LLM-only per-chunk+overall+key_topics+grounded+oversized+checkpoint+summary.json/summary.md+prompt_version+model; summaries-on-by-default; `ingestion-summary` aggregated chat + raw-chunk-fallback + page-count + citations; history; exact `/tokenize`+`n_ctx`+`/api/context-estimate`+`over_budget`+output_reserve+compaction+chat-disabled-while-summarizing; `tasks/`. 
NEED: Pass 1 editorial + persona; `_Polished.md`; mandatory per-chapter source ranges; repoint summaries to polished; `_Summary.md`; extended artifact caching; mode selection; NN index (50/10-100)+chat-on-topic; concise mode; **deep-dive full-doc injection**; **hard token gating + chat-disabled**. OCR unchanged. 

## Tasks (populated in `tasks/000_to_do/`)
001 editorial-pass-english-editor; 002 polished-pageranges; 003 aggregate `_Polished.md`; 004 repoint summaries to polished; 005 `_Summary.md`; 006 cache/checksum reuse; 007 mode selection; 008 NN key-points (50/10-100); 009 concise; 010 deep dive; 011 exact token gating; 012 chat-disabled summary-too-big; 013 mode-aware estimate UI; 014 keep OCR; 015 fidelity tests. Per `tasks/_Tasks.md`.
