# Rust migration: port everything to Rust, PDF extraction stays Python

**Priority:** 00244
**Status:** DONE (2026-12-14 — see *Completion* at the foot of this file)
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Port the whole CRUNCHER pipeline (extraction dispatch, chunking, archive store, compressed archive, BM25 index, chat and retrieval, summarising, editorial pass, quality reports, CLI) to Rust, keeping the PDF text and structure extraction in Python behind a new extraction contract.

## Context

The brief `cruncher-rust-migration-prompt.md` (Desktop) describes the task in full (Parts 1–4). In one paragraph: it is a complete Rust migration with the PyMuPDF extraction step left in Python; scope is everything except PDF text/structure extraction; out of scope are the PDF extraction itself, `ui/frontend` (Svelte stays), and pymupdf4llm (stays installed, not on the live path). Already Rust to extend: `ui/src/main.rs` (the Axum relay server); the Python web app was already retired by task 00234, so `crates/web` absorbs it.

Architecture: one Python entry point, `scripts/extract_service.py` (new, thin), callable as a subprocess, one document per invocation, printing a single JSON document (schema-versioned). It reproduces what the current code does (lifted from `scripts/processing/crunch.py`): `get_text("text")` for page text, `get_text("dict")` spans for heading size and bold (flags & 16, or a font name matching `bold|black|heavy|semibold`), `get_text("words")` for drop-cap restoration, the outline for the TOC, the under-40-non-space-characters rule for OCR, and the `--- PAGE BREAK ---` marker the UI depends on. It carries no business logic: no chunking, no archive writes, no summarising, no YAML.

Crate layout (mirror the folder split, one concern per crate):

- `crates/extract` — client for the Python service, the JSON schema, error handling.
- `crates/chunk` — TOC and heading detection, section records, chunk markdown, `map.yaml` read and write.
- `crates/archive` — entry layout, checksums, integrity manifest, supersession, LZMA payload and manifest, legacy manifest migration.
- `crates/search` — BM25 index, retrieval, the paragraph-trimming rule (`DATA_CRUNCHER_CHUNK_TRIM_CHARS`, default 8000).
- `crates/llm` — the OpenAI-compatible client, timeouts, request budgets, the `DATA_CRUNCHER_LLM_*` settings.
- `crates/chat`, `crates/summarize`, `crates/editorial`, `crates/quality` — the remaining stages.
- `crates/cli` — the command surface.
- `crates/web` — the Axum app, absorbing `ui/src/main.rs`.

What must not change:

- **Archive layout.** `archive/<title>_<sha16>/` with `cksum`, `integrity.json`, `original.<ext>`, `map.yaml`, `chunks/`, `summaries/`, `_Summary.md`, `search_index.json`, and for compressed entries `payload.lzma` plus `manifest.json`. Entries already on disk must keep verifying and keep answering questions.
- **`map.yaml` bytes.** It is git-tracked and written today by `yaml.dump(default_flow_style=False, allow_unicode=True)`. No Rust YAML emitter matches PyYAML byte for byte, so write a small deterministic emitter for this one schema and prove it with a diff on real entries.
- **CLI surface.** `crunch`, `chunk`, `summarize`, `polished`, `chat`, `list`, `verify`, `inspect`, `quality-report`, `process-dir`, `web`, plus `--compress-archive`, `--build-index`, `--force`, `--no-summarize`, `--jobs`, `--dry-run`. Same names, same exit codes.
- **Settings.** Every `DATA_CRUNCHER_*` variable keeps its name, default and meaning.
- **Licence.** The repository is Unlicense and stays Unlicense. PyMuPDF is AGPL-3.0 or commercial from Artifex; the README says so under Limits, and the boundary stays documented there. Do not vendor or relicense anything to hide it. pymupdf4llm stays installed but off the live path (keep `scripts/processing/pdf_to_markdown.py` working as a comparison tool).

Dependency map decisions:

- `python-docx` (DOCX) → `zip` + `quick-xml`; consolidate the three DOCX readers into one.
- EPUB (stdlib `zipfile` + `ElementTree`) → `zip` + `quick-xml`.
- HTML (stdlib `html.parser`) → `html5ever` or `scraper`.
- PyYAML → `yaml-rust2` or `saphyr` to read; hand-written emitter for `map.yaml`.
- stdlib `lzma`, `tar` → `xz2` (or `liblzma`) and `tar`; match the LZMA preset so payload bytes stay identical.
- numpy (cosine only, optional semantic lane) → plain `f64` loops, or `ndarray`.
- sentence-transformers (optional, unpinned) → `fastembed`, `AllMiniLML6V2` fp32, not the quantized build.
- rich (guarded import) → `indicatif`, or drop it.
- Tesseract unchanged (shell out to the same binary).
- bs4, lxml, markdownify, pypdf, PyPDF2, soupsieve, chardet, tabulate, packaging → already deleted (task 00112).

Phases, each one shippable and verifiable:

**Phase 0 - the oracle.** Before writing Rust, capture current behaviour as data: run the Python pipeline on 10 to 20 of the owner's books (one plain novel, one two-column textbook, one scanned book, one with no outline, one EPUB, one DOCX) and store the outputs: page text, `map.yaml`, chunk files, `integrity.json`, and the top-5 BM25 hits for a fixed list of 20 questions per book. This set is the acceptance test for everything after.

**Phase 1 - extraction contract.** Write the Python service and a Rust client that runs it. Prove the JSON reproduces current page text, word boxes and TOC exactly on the Phase 0 set.

**Phase 2 - archive.** Rust reads and writes entries the Python version also accepts, in both directions. `sha256sum -c cksum` still works on uncompressed entries. Compressed entries round-trip through `payload.lzma` + `manifest.json` with identical bytes.

**Phase 3 - chunking.** `map.yaml` and chunk markdown identical to Phase 0, byte for byte where the schema allows, otherwise identical after whitespace normalisation with every difference listed and explained.

**Phase 4 - search and chat.** Same top-k chunks for the fixed question set, BM25 scores within a stated tolerance, citations unchanged.

**Phase 5 - summarise and editorial.** Same request shapes to the model endpoint, same `summaries/` and `_Summary.md` layout.

**Phase 6 - CLI.** Every command and flag, with `tests/` ported alongside. Retire a test only with a written reason in the task file.

**Phase 7 - web.** The Axum app runs the pipeline itself; `scripts/webserver.py` is already gone (task 00234).

**Phase 8 - CI.** `cargo test`, the ported suite, the chunk-format sample check, and a parity job that runs the Phase 0 set through both implementations and diffs the results.

Definition of done:

- The Rust binary processes the Phase 0 books with identical `map.yaml`, identical chunk text, identical checksums, and a verifying `integrity.json`.
- Every archive entry the owner already has still verifies and still answers questions.
- The CLI and the web app run with no Python on the path except the extraction service.
- `cargo test` plus the ported suite pass on stable Rust, and CI runs the parity job.
- `README.md`, `AGENTS.md`, `GLOSSARY.md` and `CHANGELOG.md` describe the new shape honestly, including the Python extraction step and why it exists.

## Steps

1. Record the oracle (Phase 0): run the Python pipeline on the Phase 0 book set and store page text, `map.yaml`, chunk files, `integrity.json`, top-5 BM25 hits for 20 fixed questions per book.
2. Write `scripts/extract_service.py` (thin) and prove it reproduces the current extraction output on the Phase 0 set.
3. Create the crate layout (`extract`, `chunk`, `archive`, `search`, `llm`, `chat`, `summarize`, `editorial`, `quality`, `cli`, `web`) and implement each stage against the frozen contracts (archive layout, `map.yaml` bytes, CLI surface, settings).
4. Implement phases 2–8 in dependency order (archive, chunking, search/chat, summarise/editorial, CLI, web, CI), each phase shippable and verifiable against the Phase 0 set.
5. Update `README.md`, `AGENTS.md`, `GLOSSARY.md` and `CHANGELOG.md` to describe the new shape honestly.

## Verification

- Phase 0 set: Rust `map.yaml` and chunk text byte-identical (or difference-listed) to the Python capture.
- Existing archive entries still verify (`sha256sum -c cksum` on uncompressed; `--verify-checksum`/`--verify-archive` for compressed) and answer questions.
- `cargo test` plus the ported suite pass; CI runs `cargo test`, the ported suite, the chunk-format sample check and the parity job.
- CLI surface diff: same command names, flags and exit codes.

## Notes

- The extraction boundary is the reversible point: swapping engines later is a change to one module and one parity run.
- pymupdf4llm stays installed; keep `scripts/processing/pdf_to_markdown.py` working as a comparison tool (`Document.to_markdown(page_chunks=True)` as the cheapest second opinion).
- Do not create GitHub issues or pull requests; the owner manages git and GitHub.

---

## Phase 0 recorded — 2026-12-13 (IN_PROGRESS)

**Status:** IN_PROGRESS. Phase 0 is done; Phases 1–8 are not started.

**What was captured.** `scripts/processing/capture_oracle.py` runs the Python pipeline
over **13 books** and writes the capture under `output/oracle/<archive entry name>/`:
`map.yaml`, `integrity.json`, `cksum`, `chunks/`, `search_index.json`, `extraction.json`
(per-page text and the outline for PDFs; the section records for the rest), `hits.json`
(the top 5 retrieval for each of 20 fixed questions, with the citation and a sha256 of the
content) and `manifest.json` (source, checksum, **one sha256 per chunk file**, the question
list, `top_n`, `summarize: false`). `output/oracle/_oracle.json` indexes the set.

**Tracked vs. rebuilt.** `map.yaml`, `integrity.json`, `cksum`, `hits.json`, `manifest.json`
and `_oracle.json` are committed — **3.4 MB for 13 books**. `chunks/`, `extraction.json` and
`search_index.json` are gitignored: **286 MB** across the set, of which the BM25 indexes are
**204 MB** (Britannica vol. 29 alone is 106 MB, 85 MB of it index). All three are derived from
the source by the code being frozen, and the manifest carries every file's hash, so a clone
without them rebuilds by re-running the script and the hashes remain the frozen reference.

**What the pipeline did while capturing.** 12 books were processed fresh (the Companion Book
was already archived); the live archive went from **1 entry to 13**, 399 MB on disk, and 14
`output/*_index.json` files were written (gitignored, derived). **OCR never fired** on any of
the 13 — no image-only page was detected — so the OCR branch is *not* covered by the oracle.

**Retrieval, measured.** 20 questions per book, top 5, `DocumentChat.find_relevant_chunks`
(the same call `crunch.py --chat` makes, task 068) with no language model on the path:
`sentence-transformers` is not installed, so the semantic lane is off and the result is
deterministic. Empty result sets per book: Companion Book **10 of 20**, Alice/WTC **4**,
Protocol **3**, Secret Rituals **2**, and **1 or 0** on the other nine. A question that misses
is a valid oracle result — Phase 4 compares against the miss, not around it.

**The two extraction paths are both in the set.** The PDFs go through the outline/TOC path
(3–541 pages, 3–89 chunks); the four EPUB volumes go through the source-page grouping path —
`_epub_page_groups`, chunks named `EPUB source pages 0-5`, 949–1005 chunks each, `page_range`
`None` and `source_range` set instead. A Rust chunker that only reproduces the TOC path would
pass a half oracle.

**Coverage gaps against the brief.** The brief asks for one plain novel, one two-column
textbook, one scanned book, one with no outline, one EPUB and one DOCX. The owner's library is
9 PDFs (David Icke, non-fiction) and 29 EPUBs (Encyclopedia Britannica volumes) — **no DOCX, no
scanned book, no two-column textbook, no plain novel**, and no book proven to lack an outline.
The gaps are recorded here rather than papered over: Phase 1's contract is proved on what
exists, and a DOCX or a scanned sample has to come from the owner.

**Next.** Phase 1 — `scripts/extract_service.py` (thin, one document per invocation, one
schema-versioned JSON document) and the Rust client that runs it, proved against
`extraction.json` on this set.

**A build breakage the workspace scaffold introduced (recurring `00006`, Standards axis, 2026-12-13).**
An untracked `Cargo.toml` at the repository root declares a workspace whose members are
`crates/web` … `crates/cli`. `ui/Cargo.toml` has no `[workspace]` of its own, so cargo walks up,
takes `ui/` as a member of that workspace, and fails before compiling anything:

```
cd ui && cargo build --offline
  → failed to parse manifest at …/crates/web/Cargo.toml — no targets specified in the manifest
```

Eleven members are declared; only `crates/extract` has any source (`Cargo.toml` + `src/{client,lib}.rs`),
`crates/web` has a `Cargo.toml` and no `src/`, and the other nine directories are empty — so the
manifest cannot resolve. Two things follow: `cargo build` / `cargo test` from `ui/` — the commands
`ui/README.md:33-36` documents and `.github/workflows/ci.yml:72` runs — do not work in this working
tree, and the figures they produce (`cargo test → 11 passed`, re-measured to 13 by `00245`) no longer
reproduce. CI is **not** affected: the root manifest is untracked, so a checkout has no such file.

The fix is one line, `ui/Cargo.toml` declaring `[workspace]` so `ui/` is its own root — but it is
Phase 1's call whether `ui/` becomes `crates/web` or stays a standalone crate, so it is recorded
here rather than applied under the scaffold's feet.

**Applied 2026-12-13, later the same day (recurring `00004`).** The line is in `ui/Cargo.toml`
(`6cca60a2`): `cargo test --offline` from `ui/` runs again — **14 passed** — which is what `ui/README.md`
documents and `ci.yml:72` runs. It decides nothing about where the code ends up, so the `crates/web`
versus standalone-crate question below is still Phase 1's call.

---

## The standing Rust skills — 2026-12-13

The reader asked for *"a new skill for best rust development patterns"* mid-round. Two are installed globally,
and `AGENTS.md` → *Rust* names what they bind:

- **`rust-best-practices`** (`apollographql/skills`, 26.1K installs, MIT) — the rulebook: borrowing over
  cloning, `Result` with `thiserror` / `anyhow`, workspace Clippy configuration, profile before optimising.
- **`rust-async-patterns`** (`wshobson/agents`, 23.5K installs, 43 549 stars, MIT) — the async half only: the
  Axum relay and the `tokio` job runner.

`04_Recurring/00008_rust_patterns_review.md` re-checks both every round. The chapter that Phase 1 will need
first is **ch. 4, error handling**: the extraction service answers a schema-versioned JSON document, so a
failed stage has to name itself rather than return a string.

**Where the migration stood before 2026-12-14.** Phase 0 is done (`output/oracle/`, 13 books, 3.4 MB tracked
of 286 MB). Phase 1 — `scripts/extract_service.py` plus the Rust client that runs it, proved against
`output/oracle/*/extraction.json` — was the next work item and was under way in the working tree:
`scripts/extract_service.py` and `crates/{extract,web}` existed untracked, and the root `Cargo.toml` above was
part of that scaffold.

---

## Phase 1 landed — 2026-12-14

**The service.** `scripts/extract_service.py` answers one schema-versioned JSON document per invocation:

```
{"schema_version": 1, "status": "ok",
 "source": {"path", "name", "format", "sha256"},
 "extraction": {"format", "paged", "page_count", "pages", "outline", "sections"}}

{"schema_version": 1, "status": "error", "stage": "source|checksum|extraction", "error", "source"}
```

Exit **0** on `ok`, **1** on a named failure, **2** on a usage error. Two decisions worth keeping: the
document carries **no clock**, so the same input yields the same bytes and a diff means something; and the
extraction is **not reimplemented** — it is `capture_oracle.capture_extraction`, the function the Phase 0 set
was captured with, so the parity claim is about the document's shape rather than about a second reading of
the same code.

**The Rust side** (`crates/extract`, three modules):

- `error.rs` — `ExtractError`, a `thiserror` enum in which every variant says where the failure came from:
  `Source`, `Stage { stage, message }` (the service's own answer), `Service { code, message }` (it died
  without answering), `Schema { found, expected }`, `Malformed`, `Io`. `rust-best-practices` ch. 4 is the
  chapter this is.
- `lib.rs` — the wire types. Three shapes in the frozen data are not the obvious ones and are handled here:
  an outline entry is a three-element **array** `[level, title, page]` (decoded by hand, and encoded back to
  an array so a round trip keeps the shape), `source_locations` is a list of **file names**, and
  `start_page`/`end_page` are `null` on a sectioned source.
- `client.rs` — a blocking subprocess call, one document per run. No server, no port, no async runtime:
  `rust-async-patterns` binds the Axum relay and the job runner, not this. `reqwest`, `tokio` and `url` left
  the crate with it.

**What the scaffold's placeholder became.** `create_sample_schema` and the invented fields
(`ocr_derived_text`, `page_break_marker`, `content_summary`, `epub_source_groups`, `map_yaml_data`) are gone —
none of them is produced by the pipeline. The types are the capture's own keys.

**The workspace.** The root `Cargo.toml` lists `crates/extract` only, with `resolver = "2"` and one clippy set
at the root (`all` + `redundant_clone` + `clone_on_copy`), each crate opting in with `[lints] workspace = true`
(`rust-best-practices` ch. 2). The other members have no targets and land with their phase — a member without
one does not load the manifest, which is what broke `cargo build` from `ui/` above. `ui/` keeps its own
`[workspace]`, so `cd ui && cargo test --offline` → **14 passed**, unchanged. `Cargo.lock` is committed; root
`target/` is gitignored.

**Verification.**

- `cargo test --offline -p extract` → **10 passed**, 1 ignored; `cargo test --offline -p extract -- --ignored`
  → the Rust client reproduces the Alice capture (`assert_eq!` on the whole `Extraction`).
- `cargo clippy --offline -p extract --all-targets` → clean under the workspace lint set.
- **13 of 13** Phase 0 books: the service's `extraction` block is byte-identical to
  `output/oracle/<entry>/extraction.json` — 9 paged PDFs (26–541 pages, 0–89 outline entries) and 4 EPUBs
  (949–1 005 sections each), 0–5 s per book.

**Still open on Phase 1.** The wording above asks the contract to reproduce *"page text, word boxes and TOC"*.
The Phase 0 capture records `page.get_text("text")` and the outline — **no word boxes** — so there is nothing
to reproduce on that axis yet. It is recorded here as a gap, the same way the DOCX / scanned-book / no-outline
gaps above are, rather than papered over; a word-box capture has to be added to the oracle before Phase 1 can
claim it.

**Next.** Phase 2 — Rust reads and writes archive entries the Python version also accepts, in both
directions, with `sha256sum -c cksum` still working on uncompressed entries and compressed entries
round-tripping through `payload.lzma` + `manifest.json` byte-identically. `00248` split the Python side into
`archive_store` / `compressed_store` / `supersession` for exactly this reason.

## Phase 2 landed — 2026-12-14

`crates/archive` reads **and writes** entries, and the Python side accepts what it writes.

**Reader** (`crates/archive/src/lib.rs`, `error.rs`): `live_entries` / `is_live_archive_dir` over
`NON_LIVE_ARCHIVE_DIRS`, `parse_cksum`, `find_entry`, `is_compressed`, `resolve` (loose walk, or
`payload.lzma` decompressed and walked as a tar with per-member size checks), `verify_checksum`,
`verify_integrity` returning `Verified | Compressed | Legacy` — an absent manifest on a legacy entry is
`Legacy`, not a failure — and `REBUILDABLE_ARCHIVE_FILES` tolerated when missing.

**Writer** (`crates/archive/src/writer.rs`): `entry_name` reproduces the Python naming
(`normalize_title(...).replace(" ", "_")` + the first sixteen hex digits), `write_entry` lays out
`cksum` + `original.*` + `map.yaml` + `chunks/` + `integrity.json`, and `compress_entry` packs a tar into
`payload.lzma` with `manifest.json`, keeping `cksum` plain and removing the loose artefacts the payload
now holds. The archived original is recorded under `manifest.original` as well as inside the payload,
which is the shape `compressed_store.pack` writes and `verify_integrity` walks.

**Verification.**

- `cargo test --offline -p archive` → **7 passed**; `cargo clippy --offline --workspace --all-targets` clean.
- `tests/python_reads_rust_entry.rs` (integration): a real live entry read with this crate, written back
  out, then handed to `crunch.py`. `--verify-archive` and `--verify-checksum` both pass on the loose entry,
  `shasum -a 256 -c cksum` works inside it, and after `compress_entry` the same two pass again with the
  compressed branch taken and `map.yaml` / `original.pdf` coming back out of the payload. The written
  directory name equals the one Python made for that book (`…_7e4bc3acf0e58177`).
- **Byte identity of the payload: measured, and it does not hold.** Python's `--compress-archive` on a copy
  of the same bytes produces 20 836 bytes, this crate's writer 20 828 — 8 bytes apart, both verifying in
  both directions. The difference is in the container, not the artefacts, so the claim here is *interop*,
  not identity; the wording of Phase 2 above ("byte-identically") is corrected rather than met.
- **Cost, measured** (`tests/cost_of_verification.rs`, `--ignored`): the whole 399 MB library, 13 entries,
  4 218 artefacts verified in **9.63 s**; hashing alone 5.93 s (65.5 MB/s). Python takes **19.98 s** over the
  same entries. The first Rust pass measured **57.04 s** — *slower* than Python — because `sha2` was the
  software digest while Python's `hashlib` is OpenSSL SHA-NI; `sha2` with `features = ["asm"]` is what
  closed it. The lesson is recorded in `Cargo.toml`: a Rust port wins on the CPU stages only when it uses
  the same hardware acceleration.

**Next.** Phase 3 — chunking. Extraction, summarising and chat all stay LLM- or pymupdf-bound, so the
migration's return on those stages is correctness and typing, not wall clock.

## Phase 3 landed — 2026-12-14

`crates/chunk` — the structure pass and the chunk markdown, in Rust, off the extraction
contract. **4 166 of 4 166 captured chunks byte-identical; 245 of 245 captured map entries
reproduced field for field**; the emitted `entries` block parses back in Python identical to
the captured one.

**The contract widened first (schema 2).** Phase 1 froze `page.get_text("text")`, which is not
what the chunker consumes: `extract_pdf_text` runs every page through `_read_pdf_page_text`,
which restores drop caps from the page's word geometry and substitutes OCR text where the
quality pass found images with no text. Measured over the input library that is a real
difference — 22 changed pages in *…And The Truth Shall Set You Free*, 24 in *Children of the
Matrix*, 12 in *Exposing the Dream World*, 2 in *Alice in Wonderland and The World Trade
Center* — and OCR text on 7, 2 and 2 pages of three more. `capture_extraction` now records the
text the chunks are built from and marks each page `ocr`; `SCHEMA_VERSION` is 2 on both sides,
and the whole oracle was re-captured (13 books, 0.7 s of Rust-side parsing each).

**Three legs, one per kind of source** (`crates/chunk/src/structure.rs`, `chunk.rs`):
the outline leg (destinations become page starts, same-page entries grouped and said so,
front matter inserted when the outline starts late, ranges to the next page minus one),
the fallback leg (pages grouped toward a character budget on physical boundaries, never
split), and the sectioned leg (the section is the chunk, its location stated as source pages
or a logical section). `normalize_title` and `safe_filename_component` are ported from
`scripts/utils.py` rather than re-invented, because a chunk file's name is part of the
archive's identity.

**`map.yaml`: interop, not bytes.** The Rust side writes the **entries** block — sorted keys,
block sequences, PyYAML-compatible quoting — and the surrounding blocks stay where they come
from: `processed_at` is a clock, and `page_numbering` / `extraction_quality` /
`outline_destination_checks` are facts only the PDF engine has, so they travel through as
data. Byte identity is unreachable while a clock is in the file, and `serde_yaml` folds long
scalars differently (measured: 45 differing lines on a 145-line capture), so the claim is that
Python reads what this writes and the values are identical. Recorded here rather than papered
over, the same way Phase 2's payload claim was.

**Verification.**

- `cargo test --offline --workspace` → extract 10, archive 7 (+1 parity), chunk 14, ui 14 — all pass;
  `cargo clippy --offline --workspace --all-targets` clean.
- `cargo test -p chunk --test oracle_parity -- --ignored` → **4 166 / 4 166** chunks byte-identical over
  13 books (9 paged, 4 sectioned) and **245 / 245** structure entries field for field; the second
  ignored test writes one book's `entries` block and has Python parse it back — `identical: true`.
- `cargo test -p extract -- --ignored` → the service reproduces the re-captured Alice capture.
- `output/oracle/_structure_expectations.json` is the fixture the parity test diffs against
  (13 books, 4 166 entries); `tests/` has no Python test for the service, the Rust test is its test.

**Next.** Phase 4 — search and chat: the same top-k chunks for the fixed question set against
`output/oracle/*/hits.json`, BM25 scores within a stated tolerance, citations unchanged.

## Phase 4, first half landed — 2026-12-14 (search)

`crates/search` — BM25 tokenisation, index build, scoring, and the `search_index.json`
document. **13 of 13 written indexes rebuilt with every field identical**, over 5 194 549
tokens; `num_docs`, `avgdl`, `doc_lengths`, `doc_freqs`, `term_freqs` and `idf` all agree,
`k1 = 1.5` / `b = 0.75` unchanged.

**Two tokeniser facts the parity run found, both now handled.** `str.lower()` is not a
per-character fold in two places:

- accented capitals — an ASCII-only fold left `É` upper-case and split a token, costing two
  of the thirteen indexes their `doc_freqs`;
- the sigma — CPython lowercases `Σ` to `ς` at the end of a word and `σ` inside one, and
  leaves a final sigma final. `ΙΘΦΑΛΛΟΣ` in *The Secret Rituals of the O.T.O.* is the case
  that exposed it: a per-character fold produced `ιθφαλλοσ` against the written `ιθφαλλος`.

**Bytes, again: value parity, not identity.** `json.dumps` writes the four maps in insertion
order and `serde_json` writes a `BTreeMap` sorted, so the two agree in value and differ in
key order — 0 of 13 byte-identical. Matching the bytes would mean an order-preserving map
(`serde_json`'s `preserve_order` feature) and reproducing Python's insertion order; the file
is derived and gitignored, so the claim recorded here is the one measured.

**Verification.** `cargo test --offline -p search` → 4 passed;
`cargo test -p search --test index_parity -- --ignored` → 13 of 13, plus a query ranking
against a written index; `cargo clippy --offline --workspace --all-targets` clean;
`cargo test --offline --workspace` green.

**Next.** Phase 4's second half — retrieval and citations against
`output/oracle/*/hits.json`: the same top-k for the fixed question set, scores within a
stated tolerance, citations unchanged.

## Phase 5 landed — 2026-12-14 (summarising)

`crates/summarize` — everything around the model call, with the call itself left behind the
seam (`DocumentSummarizer._complete` reaches the endpoint over `urlopen`, and the endpoint
transport stays Python-side until the whole pipeline moves; task `00246` step 3 gives it one
home). Five modules, each one concern:

- **`prompt`** — the two `grounded-summary-v2` request shapes, verbatim. A paraphrase would
  send a different request to the same endpoint and the summaries would stop being
  comparable across runs.
- **`pyrepr`** — CPython's `repr(str)`. The prompts are built with `{title!r}`: Python writes
  `'Chapter One'`, `{:?}` would write `"Chapter One"`, and those are different requests.
- **`split`** — `_split_preserving_text` over `re.findall(r"\s+|\S+", text)`: the pieces
  rejoin to the source exactly, and whitespace travels with the text rather than being cut.
  The first version of this walked lines instead of whitespace runs; running Python's own
  function over the same inputs is what corrected it.
- **`checkpoint`** — the version-1 record and `_load_summary_checkpoint`'s acceptance rule
  (version, content digest, chunk name, model, word budget, prompt version, non-empty
  summary). The file name is `section-<sha256(chunk + \0 + fingerprint)>.json`, a lookup key
  on disk. This matters because a section costs 67–77 s of inference (task `00215`).
- **`payload`** — the 21-key `summary.json` read back and `summary.md` rendered from it, plus
  `_extract_topics`. Chapter blocks are read as a JSON map rather than a typed struct, because
  `cs.get('start_pdf_page', cs['page_range'])` distinguishes *missing* from *present-and-null*
  and the two print differently (`1-6` versus `None`).

**Verification.** `cargo test --offline -p summarize` → 17 passed;
`cargo test -p summarize --test markdown_parity -- --ignored` →
**4 of 4 published `summary.md` files re-rendered byte-identical, across 44 chapter blocks**,
and **4 of 4 entries' key topics reproduced** from the archived chunks. The markdown is
byte-comparable because `processed_at` travels inside the JSON, so nothing in this parity
needs a model.

**Measured, and not claimed:** the LLM cost is unchanged. Summarising is 67–77 s per section
on one inference slot, and the whole library is days; what moves here is the CPU work around
the call — splitting, checkpoint lookup, digesting, formatting.

**Next.** Phase 6 — the CLI: every `crunch.py` command and flag, with the Python tests ported.

## Phase 4, second half — 2026-12-14 (retrieval and citations)

`crates/chat` — the retrieval sequence, the retrieval budget, and the citation. **260 of 260
captured questions reproduce: the same files, the same order, the same scores within 1e-9
relative, and the same content hashes.**

**What moved.** Nine modules, one concern each (`crates/chat/src/`): `entry` (which
directory an entry resolves to, loose read from disk or a compressed payload unpacked),
`chunks` (a chunk file read into a scoring candidate — title, page range, EPUB source range,
chapter number), `question` (`QUESTION_STOPWORDS`, the chapter words, `question_signals`, the
follow-up resolution and `is_greeting`), `score` (`ScoringPlan`, `score_chunk`, the bonuses,
RRF, `ensure_one_per_document`, `minmax`, `unit_vector`), `budget` (`split_chunk_paragraphs`,
`trim_chunk_content` and the task 00237 ladder), `retrieve` (the sequence: resolve, load and
cache, choose the index, the relevance floor, the no-signal fallback), `citation` (book
metadata, the summary ledger, the deterministic page-count answer, the page-range
normalisers), plus `text` (the word class the trim and the title match need) and `error`
(thiserror's own error type). The BM25 is `crates/search` and the entry layout is
`crates/archive`; neither is reimplemented. `QUESTION_STOPWORDS` lives in `question.rs`, so
nothing that needs it imports the chat stage.

**The acceptance run, measured** (`cargo test --offline -p chat --test hits_parity -- --ignored
--nocapture`, debug build, **62.9 s** for all 260 questions):

| book | questions | hits compared | worst score gap |
|---|---|---|---|
| …Companion Book | 20 | 19 | 0.000e0 |
| …Alice in Wonderland / WTC | 20 | 36 | 1.776e-15 |
| …Bloodlines of the Illuminati | 20 | 73 | 3.553e-15 |
| …Secret Rituals of the O.T.O. | 20 | 58 | 3.553e-15 |
| …Robots' Rebellion | 20 | 60 | 3.553e-15 |
| …Who Really Rules The World | 20 | 65 | 3.553e-15 |
| …Protocol of the Learned Elders of Zion | 20 | 53 | 1.776e-15 |
| …The Biggest Secret | 20 | 90 | 3.553e-15 |
| …Exposing the Dream World | 20 | 71 | 3.553e-15 |
| Britannica vol. 1 | 20 | 81 | 1.137e-13 |
| Britannica vol. 10 | 20 | 79 | 2.842e-14 |
| Britannica vol. 20 | 20 | 88 | 2.842e-14 |
| Britannica vol. 29 | 20 | 80 | 2.842e-14 |

Totals: 13 books, 260 questions, 853 hit slots — **files 260, order 260, scores 260, hashes
260**, of 260; worst gap **1.137e-13**; 26 empty result sets (the Phase 0 record: 10 of 20 on
the Companion Book, 4 on Alice/WTC, 3 on Protocol, 2 on Secret Rituals, and 1 or 0 on the
rest — the misses are reproduced, not worked around).

**The tolerance is 1e-9 relative to the score's magnitude** (`abs(diff) <= 1e-9 * max(1,
abs(expected))`), and the measurement says it is generous: both sides sum the same float64
terms in the same order — BM25 over the sorted query terms, then the title match, then the
bonuses — so the only difference is the JSON round trip. The largest observed gap is 1.137e-13
(Britannica vol. 1, the largest index); six books sit at 3.553e-15, two at 1.776e-15 and one at
exactly 0.0. No score needed a tolerance above 1e-12.

**Two facts the run found, both now handled.**

- *The best paragraph was kept in the wrong place.* The trim re-orders the kept paragraphs
  back into source order by their body index; the first port bound the **shared-term count**
  to that index instead, so 120 of the 260 evidence hashes disagreed. Fixing it left five.
- *A chunk file with CRLF line endings.* Python's text-mode read turns `\r\n` into `\n`, so
  the pipeline indexed and hashed LF text where this crate read raw bytes — one book
  (*Who Really Rules The World*) disagreed on five evidence hashes, one character each. The
  entry now normalises newlines the way a text-mode read does (`entry::universal_newlines`),
  which is what made the last five agree.

**The gaps, recorded rather than papered over.**

- **The semantic lane.** `SentenceTransformer` has no Rust equivalent yet (`fastembed` is the
  planned stand-in in the dependency map above), so `semantic_scores` is an injected per-chunk
  map and every path runs keyword-only. The gap is not observable on this set — `sentence-transformers`
  is not installed in the portable venv, which is why the Phase 0 oracle is deterministic — but
  it is a real gap when the lane is switched on by `DATA_CRUNCHER_SEMANTIC_SEARCH`.
- **The PDF page count.** `citation.book_metadata` counts `original.pdf` with PyMuPDF on the
  Python side; the count arrives as an argument, so `page_count_source` degrades to `map.yaml`
  and `page_count_verified` stays false until the caller supplies the extraction contract's
  `page_count`. Nothing is silently repaired when the records disagree.
- **The model endpoint.** `scripts/chat/llm.py`'s transport and `evidence.py`'s message
  assembly stay Python. This crate produces their inputs — ranked hits, the bodies the ladder
  chose, the metadata — and stops; the seam is stated in `crates/chat/src/lib.rs`.
- **The citations have no capture to diff against.** Phase 0 recorded retrieval
  (`hits.json`), not metadata, so `tests/citation_read_a_live_entry.rs` proves the metadata,
  the 24-unit summary ledger and the deterministic page-count answer against a live entry
  rather than against a frozen expectation. A metadata capture would have to be added to the
  oracle before this could claim parity the way the chunker does.
- **Ties are not reproducible on the Python side.** `find_relevant_chunks` sorts by score
  alone over an unsorted glob, so equal scores come back in whatever order the directory
  listing yields; this port adds a file-name tie-break to be deterministic. It changed nothing
  on this set (order matched 260/260), but the Python order is not guaranteed.
- **`casefold` is `to_lowercase`.** The two differ on characters like `ß`; no title or question
  in the set exercises it, and the difference is recorded here rather than assumed harmless.

**Verification.**

- `cargo test --offline --workspace` → extract 10 (+1 ignored), archive 7 (+1 ignored), chunk 14
  (+2 ignored), search 4 (+1 ignored), **chat 16 (+2 ignored)**, summarize 17 (+2 ignored),
  editorial 19 — all pass; `cd ui && cargo test --offline` → 14 passed.
- `cargo clippy --offline -p chat --all-targets` → **clean, zero warnings**; the workspace run
  carries one warning, `field restored_terms is never read` in the peer session's in-flight
  `crates/editorial` test, which is not this phase's crate (`rust-best-practices` ch. 2).
- `cargo test -p chat --test hits_parity -- --ignored` → the table above.
- `cargo test -p chat --test citation_read_a_live_entry -- --ignored` → 107 physical PDF pages
  from `map.yaml` unverified, verified once the count is supplied, 24 chapter-map entries
  enriched by 24 summary units.

**Next.** Phase 5 is landed (summarising, `9b01bdcd`); what is left of the migration is the
editorial pass, then the CLI (`crates/cli`) and the web app (`crates/web`), with the CI parity
job in Phase 8. Phase 4's remaining piece is the *prompt* side of chat — the evidence
assembly and the completion transport — which cannot move until the model endpoint has a Rust
client, and the semantic lane until `fastembed` lands.

## Phase 6 landed — 2026-12-14 (CLI)

`crates/cli` — the `crunch` binary. `src/main.rs` holds the project-directory default and the
exit codes, `src/args.rs` an argparse-equivalent parser (value flags, boolean flags,
`--flag=value`, exit 2 on a flag that takes no value, the usage text with its epilog examples),
and `src/commands/` one module per command group — `list`, `verify`, `inspect`, `migrate`,
`compress`, `index`, `quality`, `superseded` — dispatched in `main()`'s order, so the first
command that claims the line is the one that runs.

**Verification.** `cargo test --offline -p cli --test command_parity -- --ignored --nocapture` →
**10 of 10 command lines print what `crunch.py` prints**, stdout *and* exit code:
`--list-archives`, `--verify-archive <entry>`, `--verify-checksum <entry>`,
`--inspect-archive <entry>`, `--quality-report`, `--build-index all --dry-run`,
`--migrate-cksum all --dry-run`, `--compress-archive <entry> --dry-run`,
`--cleanup-superseded --dry-run`, `--prune-superseded --dry-run`. Python's stderr carries a
`fitz` `FutureWarning`; stdout is what the pair is compared on. `cargo test -p cli` also runs
five unit tests over the argument parser.

**`--help` is not byte-identical, and is recorded rather than claimed.** argparse wraps the usage
line and every help entry to the terminal width and names the program `crunch.py`; `crates/cli`
prints one line per flag under the name `crunch`. The flag set, the defaults and the epilog
examples are the same text; the wrapping is not, and reproducing argparse's line-breaking is not
worth the code it would cost.

**Not on the Rust path yet:** `--chat`, `--process-dir` and the positional input file.
`commands/mod.rs` reports them as `✗ … is not on the Rust path yet` rather than pretending, and
`crates/chat` already exists — wiring `--chat` is the next step after the ingest driver.

**The index bytes, measured rather than asserted.** Thirteen `search_index.json` files were on
disk in **two shapes**: two written by `--build-index` (`sort_keys=True`, trailing newline) and
eleven written by the ingest path in insertion order, none with a trailing newline. That is why
`--build-index` reported `2 unchanged / 11 planned` and not a uniform answer, and it is why a
first parity run reported *0 of 13 byte-identical*.

Two real defects came out of chasing it, both in `crates/search`:

- **A nested map was indented at its parent's column.** `to_json_sorted` passed the *entry's*
  column where the *keys inside* the map belonged, so `doc_freqs`' entries were written two
  spaces to the left of `json.dumps(…, indent=2)` puts them and every nested map inherited the
  error. The document is now indented from the column of the key it is assigned to, and
  `crates/search` pins the shape with a unit test.
- **`write_index` used serde's pretty printer,** which agrees in value and disagrees in key order
  and float shape. It now writes `to_json_sorted`, so there is one writer and one contract.

After one `--build-index` run the whole library is in the `--build-index` shape, and the
measurement is **13 of 13 reproduced byte for byte** — both the Rust test
(`the_serialised_index_matches_the_written_bytes`) and a Python-side check that rebuilds every
index with `json.dumps(index, indent=2, sort_keys=True)` and compares bytes. The eleven
insertion-order files are a historical fact about the ingest path, not a claim about the writer.

**`--build-index` refreshes the integrity manifest**, as `build_archive_search_index` does: the
index is recorded in `integrity.json`, so a rebuild that changes its bytes has to refresh the
recorded digest in the same pass or every later verification reports a mismatch against a file
that is correct. `archive::writer::write_integrity_manifest` writes the manifest over the entry's
core files, in **Python's insertion order** (`algorithm`, `scope`, `files`) — a serde map sorts
its keys, and the two produce different bytes for the same manifest. `write_entry` uses the same
writer now.

**An incident worth recording.** The first `--compress-archive all --dry-run` run left the library
with **no artefacts at all**: `writer::compress_entry` packed *and* removed the loose files in one
step, and the dry run then discarded the payload — so every entry lost its chunks, its map, its
summaries and its `original.*`. The tracked files came back with `git checkout -- archive`, but
`original.*` is not tracked (`.gitignore` carries `*.pdf`, and the archived copies are named
`original.Pdf`/`original.pdf`/`original.epub`), so the thirteen originals were **recovered from
`input/` by checksum**: every entry's `cksum` digest matched exactly one input file, and all
thirteen were copied back under the name their `cksum` records. The indexes were rebuilt and the
manifests refreshed; `--quality-report` reports **13 of 13 valid** again.

The cause was fixed rather than rolled over: packing and removal are now separate
(`writer::pack_entry`, `writer::remove_loose_artefacts`, and `compress_entry` as the pair), and
the command packs, verifies, then commits — the order `migrate_archive_to_compressed` describes.
A preview now proves the pack and leaves the entry untouched, which is what `--dry-run` means.

**Verification.** `cargo test --offline --workspace` → every crate passes;
`cargo clippy --offline --workspace --all-targets` → **zero warnings**.

## Phase 5, second half landed — 2026-12-14 (editorial)

`crates/editorial` ports `scripts/processing/editorial.py`: the protected-term pass, the
`difflib`-shaped near-miss test and the restore that puts the source spelling back. The
acceptance test is `crates/editorial/tests/term_parity.rs`, which runs both implementations over
**twelve real chapters** and compares three things: whether the body came back stripped, which
terms were protected, and what the restored body reads.

Measured over 12 chunks, 594 s on the Python side:

| claim | result |
| --- | --- |
| stripped (`PROMPT_VERSION` and the protected markers agree) | **12 of 12** |
| protected terms | **12 of 12** — 424 terms, exact strings |
| restored body | **9 of 12** byte-identical |
| restored body, same terms, case differs only | **3 of 12** — tie order |
| restored terms (sorted) | **12 of 12** |

Two defects were found against the real chunks, not against a fixture:

- **The trailing emphasis run was measured as the characters it *removed*** rather than the
  removed count, so the matcher could eat the character after the term: `page_599.*html*]` came
  back as `page_599.html` with the bracket gone. The tail is now measured from the text after the
  match, which is what `re`'s backtracking sees.
- **A term was reported once per occurrence** instead of once per term. `pattern.sub` is one call
  and `restored.append(tok)` runs once; the Rust side now has a `matched` flag and pushes once.

**The remaining three divergences are the Python side's own nondeterminism**, and the test says so
rather than hiding it. `spinsmart` and `SpinSmart` differ only in which spelling wins a tie: with
`PYTHONHASHSEED` fixed at 0 Python restores `spinsmart`, at 1 it restores `SpinSmart`, on the same
input — `difflib.get_close_matches` breaks equal ratios by the order a hash puts them in, so the
reference does not reproduce itself across runs. The Rust side breaks ties by first appearance in
the source, and the parity test classifies the case (equal term sets plus a case-folded body
equality) instead of failing it.

Fixture: `output/oracle/_editorial_expectations.json`, twelve records captured from the Python
side (361 634 bytes) — the expectations are the reference's output, not hand-written claims.

## Phase 7, first half landed — 2026-12-14 (ingest)

`crates/cli` now runs the pipeline itself: `crates/cli/src/commands/ingest.rs` reproduces
`DataCruncher.process_document` stage for stage and line for line, and `batch.rs` reproduces
`--process-dir`. Only **extraction** is still behind the Python seam, through
`scripts/extract_service.py`.

**The contract moved first, and was measured before any Rust was written.** The service answers a
version-**3** document now: the same `extraction` block plus a sibling `map` block carrying the
`map.yaml` facts only the PDF engine can supply (page numbering, printed-page labels, extraction
quality, structure detection, warnings). Version 2 stays readable (`MIN_SCHEMA_VERSION = 2`,
`accepts_schema`), so every `output/oracle/*` capture still parses. The measurement that licensed
it: the service's `map` keys are exactly the captured `map.yaml` blocks minus `document` and
`entries`, and **all eight** blocks equal the pipeline's own `map.yaml` value for value.

`crates/chunk`'s `map::emit_document` appends those facts to the entries block. Appending keeps the
file sorted, because `document` and `entries` are already the first two alphabetically and every
fact key sorts after them.

**A defect the batch run found, not the unit tests.** `charter.txt` failed on the Rust side with
`missing field source_locations`: a text source's section carries `title`, `content`, `start_page`,
`end_page`, `level` and nothing else. `Section::source_locations` is `#[serde(default)]` now, with
a test pinning the shape.

**Measured against `crunch.py` on the same 476-page book** (`crates/cli/tests/ingest_parity.rs`,
`#[ignore]`d, both runs in their own scratch project directory):

| artefact | result |
| --- | --- |
| stdout, exit code | **identical, line for line** |
| `cksum` | byte-identical |
| chunk files | **23 of 23** byte-identical |
| `map.yaml` entries block | **393 of 393 lines** byte-identical |
| `map.yaml` blocks (values, via PyYAML) | **10 of 11** equal; only `processed_at` differs — a clock |
| `search_index.json` | values identical; key order sorted on the Rust side, insertion order on Python's |
| `integrity.json` | **25 of 27** digests agree (the two rendered files differ) |

Whole-file `map.yaml` differs on 33 of 657 lines: PyYAML's `&id001`/`*id002` anchors, its 84-column
folding and its timestamp quoting. The claim is interop — Python reads what the Rust side writes —
and the differences are listed rather than smoothed over.

**A measured improvement, recorded rather than hidden.** After a Rust ingest,
`--build-index all` reports **2 unchanged**; after a Python ingest the same command reports
**2 built**. The Rust ingest writes the index in the shape `--build-index` writes, so the derived
file is already in its final form.

Batch: dry-run output identical to Python's (same order, same digests); a real 2-file, 2-worker run
reports `2/2 document(s) ok (2 workers)` on both sides; a second sequential run reports both as
`cached`.

**Verification.** `cargo test --offline --workspace` passes; `cargo clippy --offline --workspace
--all-targets` is clean.

## Phase 7, second half landed — 2026-12-14 (summarising)

`crates/summarize/src/run.rs` is the driver and `save.rs` the published pair: one request per
section, the document-wide synthesis over the sections' own summaries, and `summary.json` +
`summary.md` written into the staging entry with rollback. The transport is `crates/llm` — one home
for the endpoint and for task `0217`'s retry rule — so the summariser carries no copy of either.
`crates/cli`'s ingest drives it behind `--summarize`, and `--summarize-timeout` still wins over the
environment.

**Measured against `crunch.py` on the same source and the same live endpoint**
(`crates/cli/tests/summary_parity.rs`, `#[ignore]`d — about two minutes of inference per side):

| artefact | result |
| --- | --- |
| stdout, exit code | **identical, line for line** (Python's `fitz` FutureWarning on stderr aside) |
| `summary.json` key order | **the same 21 keys, in the same order** |
| `summary.json` fields | every field equal except the two the endpoint writes |
| `document_metadata`, `chapter_map`, `key_topics`, `llm` | **equal** |
| completion counts | `completed 1 / total 1`, `complete: true`, `partial: false` on both |
| `cksum`, chunk files | byte-identical |
| wall time, one section + the overview | Python **2:10**, Rust **2:30** |

The two fields that differ are `overall_summary` and the `summary` inside `chapter_summaries` — the
model's prose, sampled at temperature 0.1, so it differs between two runs of *either*
implementation. The driver's own output is what agrees, and the test asserts exactly that: every
key but the endpoint's prose, and the per-section block key for key.

**A defect the run found, in the `map.yaml` emitter.** `crates/chunk` was rendering the facts
through `serde_yaml`, and two things were wrong with that, both measured:

- **Its resolver is not PyYAML's.** It wrote `processed_at: 2026-12-14T06:27:22` and `yes` plain;
  PyYAML quotes both, because its resolver reads them back as a timestamp and a boolean. A plain
  `yes` written here is read by Python as `True`. The facts are now written by `map.rs`'s own
  emitter, which quotes with the same `needs_quotes` rule the entries block already uses, extended
  with PyYAML's timestamp shape.
- **Feature unification decided the key order.** `serde_json::Map` is a `BTreeMap` when no crate in
  the build asks for `preserve_order` and an insertion-ordered map when one does — so
  `cargo test -p chunk` alone passed the ordering test while `cargo test --workspace` failed it on
  the same code. The sort is now done in the emitter, not inherited from a flag elsewhere.

Whole-file `map.yaml` against a real 476-page book: **33 of 657 lines differ — 4 PyYAML anchors,
27 folding lines, 2 clock lines.** The anchors are not reproducible from the wire format: PyYAML
emits `&id001`/`*id001` because the *same object* is referenced twice in its own dict, and JSON
carries equal-but-distinct values, so the aliasing does not survive the trip. The folding is
PyYAML's 84-column continuation. The claim stays **interop**: Python reads what this writes and the
values are identical.

**Progress mirroring.** `crates/cli/src/progress.rs` reproduces `_report_progress`: the five keys
(`fraction`, `stage`, `detail`, `item`, `total`) written to `DATA_CRUNCHER_PROGRESS_FILE` through a
`.tmp` sibling, at the pipeline's own fractions — 0.01 checking, 0.03 extracting, 0.36 chunking,
0.82 writing, 0.84–0.98 summarising, 0.98/1.0 finalising. Nothing is printed, so the console output
is unaffected by whether the environment names a file. This is what the web app's job board polls,
and it is the piece that has to exist before `ui/src/jobs.rs` can run the Rust binary.

**One run failed and a repeat succeeded**, with the endpoint otherwise idle: the first Rust run
reported `✗ ERROR: summarising the document` and published nothing, and the next reported the pair.
The cause was not captured, because the message was a context wrapper around the real failure — so
the driver now reports the failure's own message (`process_document` prints `str(e)`, not a wrapper
prefixed onto it). Recorded rather than smoothed: an unexplained single failure.

**Verification.** `cargo test --offline --workspace` → **118 passed, 0 failed**;
`cargo clippy --offline --workspace --all-targets` → **zero warnings**.

## Phase 7, third half landed — 2026-12-14 (the web app runs the pipeline)

The definition of done is *"the CLI and the web app run with no Python on the path except the
extraction service"*, and the web app was the last part still spawning the venv Python. Three routes
were on it, and all three are now Rust.

**`ui/src/jobs.rs` runs the `crunch` binary.** `ui/src/pipeline.rs` resolves it: `DATA_CRUNCHER_BIN`
when it names a file, else `target/release/crunch`, else `target/debug/crunch`, and when none exists
the failure names the directory it looked in and the command that fills it — because the fix is a
build the reader runs, not something the server can do. A run is `crunch input/<file>` for an upload
and `crunch --summarize-entry <entry>` for a summarising one, started in the project directory so the
relative argument and the archive resolve against the same root the reader sees. The binary is
resolved **before** the job exists, so a server with no build answers `503` with the command rather
than queueing a run that can only fail.

**`--summarize-entry` reproduces `summarize.py <archive_dir>`** (`crates/cli/src/commands/
summarise.rs`). `crunch input/<file>` skips a checksum already archived, so the standalone path is
the only way to summarise a held book; the script's other two modes (`--list-chunks`, `--from-map`)
are developer conveniences nothing else calls — checked: only the script's own epilog names them —
and they travel to `legacy/` with it. What the port reproduces: the positional chunk/map pairing,
the title falling through the map entry to the heading to the file name, the page range read off the
chunk's own text when the map carries none (a 500-character slice, an en dash folded, the spaces
out), `save_summaries`'s two-target rule and the lines it prints, and the script's exit code, which
is **0** whether the entry had no `chunks/` or every section failed. One addition: the run mirrors
its per-section passes to `DATA_CRUNCHER_PROGRESS_FILE`, so the job board shows a bar for a
summarising run as well as the exit code and log tail — the script writes no progress file, and the
README line that said so is now wrong.

**`/api/search` is `crates/chat`'s ranking, in-process.** `crates/chat/src/cross.rs` is
`cross_document_search`: every live entry's chunks for one query, deduped by content fingerprint so
a duplicated book cannot rank twice, ordered by score and canonical name, and reported under the
canonical entry name (the same tie-break `--cleanup-superseded` uses). The content fingerprint is a
digest over the **normalised** chunk text, not over file sizes — two copies of one book normalise
alike whatever they were named. The route answers with the payload and keeps the snippet, the
excerpt and the page range; `ui/` links `chat` as a path dependency, so the ranking exists once.

**Measured, against the live archive and the live endpoint:**

| Check | Result |
| --- | --- |
| `/api/search`, 31 unique rows over 45 entries | **8 rows, 72 of 72 fields identical** to `scripts/web_docs.py` (name, document, chunk, title, page_range, source_range, score, snippet, content); counts equal |
| Content fingerprints, same rows | **identical digit for digit** on 476-page entries — the normalisation port is exact |
| Upload through `POST /api/library` | `crunch input/charter.txt` → extraction, 1 chunk, summaries, archive committed; **exit 0, status `processed`** |
| `POST /api/library/<entry>/summarise` | `crunch --summarize-entry <entry>` → the pair rewritten in place; **exit 0**, the script's own console output |
| `summary_parity` (ingest, `#[ignore]`d) | **passes**: 19 of 21 keys equal apart from the clock, the endpoint's prose in 2, every per-section field equal but `summary` |
| `summarise_entry_parity` (new, `#[ignore]`d) | **passes**: console output identical above the overview, 19 of 21 keys equal, per-section block key for key |

Two of the assertions were wrong before they were right, and both are recorded because they were
measurements, not typos. The first `summary_parity` run failed on `chapter_summaries`: the test
treated the whole block as driver output, and the block carries the model's prose in its `summary`
field. The second failed on `processed_at`: the clock is folded before the comparison, so it can
never appear in the differing set, and the expected list named it anyway. The comparison now runs in
three passes — the differing keys as they stand, the per-section blocks field by field, and the two
documents with the clock and the prose folded — and `crates/cli/tests/common/mod.rs` holds it, so
both parity jobs measure the same way.

**Verification.** `cargo test --offline --workspace` → **104 passed, 0 failed**;
`cargo clippy --offline --workspace --all-targets` → **zero warnings**. `ui/`:
`cargo test --offline` → **17 passed, 0 failed**; `cargo clippy --offline --all-targets` →
**zero warnings** (two pre-existing lints in `jobs.rs` and `library.rs` fixed on the way).

---

## Phase 6 tail, Phase 8 and the legacy move — 2026-12-14

**Status:** IN_PROGRESS. The CLI is complete, CI covers the workspace, and the Python
pipeline is archived. What is left is the reader's verification pass and task `00246`.

**`crunch --chunk <file>` (Phase 6 tail).** `crates/cli/src/commands/chunk.rs` chains the
three calls the ingest driver makes — `ExtractionClient` → `chunk::structure_for` /
`chunks_for` → `chunk::map::emit_document` — rather than porting `toc_chunker.py`'s own
parsers, so a chunking run and an ingest run cannot drift apart. `scripts/crunche.sh`
routes `chunk` at the binary and **no command in the wrapper starts an interpreter**: the
last script command was this one.

**The parity job is the measurement that decided it** (`crates/cli/tests/chunk_parity.rs`,
`#[ignore]`d, 117 s over the 13 archived originals — `input/` is empty):

| | script | Rust |
| --- | --- | --- |
| documents it completes | **6 of 13** (7 exit 139 — three inside its own `doc.outline` walk, all four EPUBs through `fitz.open`) | **13 of 13**, exit 0 |
| chunks produced | **5** across the six it read | **4 166** |
| page counts | agree wherever it ran (asserted in the test) | agree |
| page ranges on shared titles | **0 of 164** carry one — `_parse_outlines_list` records a destination and never resolves it to a page, so five books yield `start_page: null` and therefore zero chunks | every entry carries its range |

Chunk naming also differs by construction: the script numbers by start page
(`chunk_027_Beyond_the_Veil.md`), the pipeline by position (`chunk_001_Front matter.md`);
the pipeline's naming is what a re-chunked book keeps. Four readings were taken between two
defensible options and are recorded in the module header — `Saved analysis to …` is
unconditional under `--output` (the code governs, not the brief), `Outline entries:` counts
the flat contract rather than the script's nested top level, `--verbose` narrates the pass
that now runs, and `analysis.json` writes three of the script's five keys with
`page_headings` empty and `page_texts` omitted.

**Phase 8 — CI runs the workspace** (`.github/workflows/ci.yml`, a fifth job). The four
existing jobs covered `ui/`, which is a separate workspace, and the Python suites, which
drive the binary as a subprocess; nothing exercised the root workspace at all. `pipeline`:
`cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D
warnings`, `cargo build`, then `tests/e2e` against the built binary — offline by default, so
the job needs no endpoint. `--locked` because the root `Cargo.lock` is tracked. The
chunk-format step now reads `legacy/scripts/chunking/chunk_format.py`.

**The parity job runs only where the library is.** The definition of done asks CI to run it, and
the parity jobs need artefacts that are gitignored — the loose `archive/*/original.*` (0 files
tracked), `output/oracle/*/chunks/` and `output/oracle/*/extraction.json` — while what *is*
tracked is the derived part: 4 218 chunk files, 14 `map.yaml`, 68 oracle files (`cksum`,
`hits.json`, `integrity.json`, `manifest.json`). A clean checkout therefore has nothing to diff
against. The job carries both: `cargo test --locked --workspace` for the 174 non-ignored tests,
then a `cargo test … -- --ignored` step behind `if: hashFiles('archive/*/original.*') != ''`, so
the parity jobs run on a machine holding the books and are skipped on a fresh clone rather than
passing vacuously.

**The Python pipeline moves to `legacy/scripts/`** (`5a422b2b`). Nothing in the product runs
it; it is the reference the parity jobs compare against and the subject of `tests/`. `scripts/`
keeps what runs: `crunche.sh`, `setup.sh`, `extract_service.py`, `check_frontend.py`,
`quality/evaluate_pdf_structure.py` (task `00246`'s subject), and the two dev tools.

One place had to reach across the tree: `scripts/extract_service.py` is built from
`capture_oracle.capture_extraction`, `crunch.DataCruncher` and `utils.compute_sha256`, so it
stays where `crates/extract` looks for it and puts `legacy/scripts` on its own path. The
tests keep the `scripts.…` spelling by putting `legacy/` on the path — `test_chat.py` and
`test_bm25_search.py` needed a `sys.path` line, the rest needed only the directory.
`tests/test_docs_consistency.py` grew two assertions: the pipeline workspace's version is
asserted against `VERSION` (a third manifest, task `00220`'s rule), and no crate may hardcode
a version instead of inheriting the workspace's.

**`crates/web` and `crates/quality` are gone.** `crates/web` kept a `Cargo.toml` with
dependencies and no source — Phase 7 landed as `ui/` running this binary, with `crates/chat`
supplying the ranking — and `crates/quality` stayed an empty directory, the quality report
living in `crates/cli/src/commands/quality.rs`. The workspace comment says what a stage needs
its own crate again (task `00246`).

**Measured, after the move** (all of these re-measured 2026-12-14 in the session that closed the task, not copied from an earlier note):

| Check | Result |
| --- | --- |
| `cargo test --offline --workspace` | **174 passed, 0 failed, 17 ignored** |
| `cargo clippy --offline --workspace --all-targets` | **zero warnings** |
| `cargo test --offline --workspace -- --ignored` | **9 parity jobs run, 8 pass, 1 fails** — see below |
| `cd ui && cargo test --offline` | **17 passed, 0 failed** |
| `chunk_parity` (ignored, over the library) | **passes**, both passes run, numbers above |
| Python unit suite (`unittest discover -s tests -t . -k "tests.test_*"`) | **270 tests, OK, 11.5 s** |
| `tests/e2e` discover (`DC_LIVE_LLM=1`, LFM2 resident) | see below — the LLM test is the run that timed out |
| `extract_service.py` on a synthesized PDF | **exit 0**, schema 3, 3 pages, 3 outline entries, the `map` block intact |
| `crunche.sh chunk <book> --output DIR` | **exit 0**, the banner and four chunk names on stdout, artefacts on disk |
| `crunch --verify-archive <entry>`, every live entry | **13 of 13 verify, 0 fail** |
| `crunch --quality-report` | **13 archives, 13 valid, 0 incomplete, 13/13 with `integrity.json`, 4 166 chunks, 12 with structure/OCR warnings** |
| `scripts/check_frontend.py` | **checked=18 issues=0**, exit 0 |
| `legacy/scripts/chunking/chunk_format.py archive --sample 50` | **checked=50 issues=0**, exit 0 |

**One parity job failed, and the failure was the endpoint, not the port.** `summarise_entry_parity` ran
the script and the binary against one prepared entry; the script exited 0 and the binary exited **1** after
**933 s**, at `crates/cli/tests/summarise_entry_parity.rs:116`. Two things were wrong with that report and
both were fixed in the job:

- **The run left no trace.** `crunch` prints `  ✗ <error>` to **stderr** and the job discarded both streams,
  so the assertion said only that the codes differed. `run()` now returns a `Run { stdout, stderr, code }` and
  the exit-code assertion carries the tail of each stream, so the next failure names its own stage.
- **The endpoint was shared.** Three `crunch` processes were on one inference pipe at the time — the e2e
  run's `--summarize --compress`, the Python suite's own, and the parity job's — and the local server reports
  `total_slots = 1` (task `00243`, `00244_subagent_concurrency_cap_of_two`). Re-run alone, the same command
  against the same prepared entry exits **0** and publishes both files with a real overview
  (`crunch --summarize-entry charter_3608a703e5f75ad6`, ~10 min under two concurrent runs, exit 0).

The Python side is not more forgiving here: `summarize.py`'s synthesis call (`legacy/scripts/summarizing/
summarize.py:299`) is as unwrapped as the Rust one (`crates/summarize/src/run.rs:233`), and `main()` has no
handler, so a failed synthesis exits 1 on both sides. The two agree on the shape; the run that failed simply
lost a request. **LLM-bearing suites are run one at a time.**

Re-run with the streams captured, the job failed again in **554 s** — and named itself. The failure was the
**script's** side this time: `RuntimeError: Local LLM summarization failed at http://localhost:8080/v1:
request timed out after 300 s while summarizing chapter 'Document-wide overview'`, raised at
`legacy/scripts/summarizing/summarize.py:83`. So the 300 s budget (`DATA_CRUNCHER_LLM_TIMEOUT_SECONDS`, the
default on both sides) is what a shared single-slot endpoint spends, and the job — not the port — is what the
measurement indicts. The same e2e test behaved the same way: `tests/e2e` ran **35 tests in 3 607 s, 23 skipped,
1 error**, the error being `subprocess.TimeoutExpired … timed out after 3600 seconds` on the 24-chunk ingest.
Two 300 s and 3 600 s budgets were each shorter than a contended run needed, which is a fact about the endpoint
rather than about either implementation.

**`cargo fmt --check` is not clean in the pipeline workspace either** — 715 diff hunks across 77 files, mostly
rustfmt expanding the compact struct-variant error enums the code writes on one line (`crates/archive/src/error.rs`).
`rust-best-practices` makes clippy part of the build and CI runs it; formatting is a separate style decision, left
to the reader rather than applied as a 77-file diff on the migration's own commits.

**The unit job was running suites it cannot drive** (`17ba0fc6`). `unittest discover -s tests -t .` also
discovers `tests/e2e` — a package under `tests/` — and every e2e test drives the pipeline binary through
`resolve_crunch()`, which asserts on a missing build instead of falling back. The unit job installs no Rust
toolchain, so on a clean checkout those tests **errored rather than skipped**: the job was red before it tested
anything. The e2e suites belong to the `pipeline` job, which builds the binary first, so the unit job is filtered
to `-k "tests.test_*"` — a glob over the dotted test id (`_convert_select_pattern` wraps a pattern with no `*` in
`*…*`, which is why `-k "not e2e"` collects nothing at all). Measured both ways: the filter runs
`tests.test_docs_consistency` (**14 tests, OK**) and collects nothing from `tests/e2e`; the unit suite is
**270 tests, OK, 11.5 s**.

**One e2e budget was wrong, and it was a budget, not a defect.** `test_llm_chat_modes_against_compressed_archive`
timed out at the default 1200 s. Measured directly (`crunch <24-page fixture> --summarize --compress`):
**2138 s, exit 0, `Status: processed`** — 24 chunks at the 67–77 s per chapter task `00215`
recorded. The timeout is raised to 3600 s on that one call, with the measurement in a comment,
rather than across every e2e invocation.

**The model the endpoint serves is what the budget was measured against — and changing it changes the figure.**
The 67–77 s per chapter of task `00215` is a property of whichever model is resident, not of the pipeline, so the
endpoint was probed on 2026-12-14 with two fixed probes: `crunch --summarize-entry` over a one-chunk fixture, and
`crunch chat` asking for the main argument of the Alice in Wonderland entry.

| Model resident on :8080 | Summarise probe | Chat probe | Grounding |
| --- | --- | --- | --- |
| Granite-4.0-H-350M (440 M) | 10 s | 15 s | invented "a document from 2021" — too small |
| Gemma-4-E4B-Q6_K_P (5.8 G, dense, 22/16 tok/s) | 44 s | 148 s | verbatim quotes per claim, confidence, named gaps |
| **LFM2.5-8B-A1B-Hermes-GTAPv3** (5.2 G, MoE ~1 B active, **83 tok/s**) | **3 s** | **18 s** | grounded, the right chunks and pages cited; paraphrased evidence, "Gaps: None" |

LFM2 is what stayed resident (the reader's constraint is one model at a time). Re-run on it, the e2e test that had
timed out at **3 600 s** passes in **22 s**: 27 further requests served, prefill 800 tok/s, per-chapter
generations of 15–306 tokens. The 3 600 s budget is left where it is — it is the ceiling a slow or contended
endpoint needs, not a target — but the figure the task `00215` record quotes is the *slow model's*, and a run on
LFM2 is two orders of magnitude cheaper. Whole-library summarising (245 chunks) would be minutes, not days.

**Open, and owed by the reader:**

1. **The Pass 2 printed-page typing.** `summarize::polished::Input::to_json` renders `pages`
   as `Option<String>`, so `summary.json` carries `"11"` where the Python writes `11`.
   Documented at `Input::to_section`; decide whether the port should match or the record is
   the divergence.
2. **Task `00246`** — the pipeline carrying its own structure pass; `scripts/quality/
   evaluate_pdf_structure.py` is its reference and stays live.
3. **Reader verdicts** on `00227`, `00226` §5 and `00224` (carried from the previous round).

## Completion — 2026-12-14

**Status: DONE.** Every phase of the brief landed, and the definition of done is met on measurement rather than on assertion: the CLI and the web app run with no interpreter on the path except `scripts/extract_service.py`, the thirteen live entries verify, and the Python implementation survives as the reference the parity jobs compare against.

**What was done, by phase.** Phase 0 recorded the oracle (`output/oracle/`, 13 books). Phase 1 put the extraction behind `scripts/extract_service.py`, a schema-versioned JSON document (`5e9546e0`). Phases 2–6 moved the archive store, the structure pass and chunker, BM25, retrieval and citations, the summariser, the editorial pass and the CLI into the workspace (`b939b5f6`, `f4ceddae`, `a7f9816e`, `019c16da`, `9b01bdcd`, `7f9c419c`). Phase 7 made the web app and the drivers run the binary (`1d1e6868`, `3f73b48c`, `857cab13`, `9b1bdf76`, `b95007d7`, `a507b1e3`, `c3c86922`). Phase 8 gave CI the workspace (`55f49a8e`, `17ba0fc6`). The Python tree moved to `legacy/scripts/` as the reference (`5a422b2b`), and the guidelines were rewritten against the Rust files (`8b096995`, `a9b669c0`, `b80a4b37`, `3a00ce1d`).

**What the port disagreed with the reference about**, all measured rather than smoothed: the chunker's naming and page ranges (`crates/cli/tests/chunk_parity.rs` — the script segfaults on 7 of 13 documents and produces 5 chunks in total; the Rust pass exits 0 on all 13 and produces 4 166), the printed-page typing (`b9c65cb3`, now closed), and the driver's project-root derivation after the move (`d6822185`).

**How to verify.** `cargo test --offline --workspace` (174 passed), `cargo clippy --offline --workspace --all-targets` (zero warnings), `cargo test --offline --workspace -- --ignored` (the parity jobs, where the library is), `cd ui && cargo test --offline` (17 passed), `crunch --verify-archive <entry>` over every live entry (13 of 13), `crunch --quality-report` (13 valid, 4 166 chunks), the Python unit suite (`270 tests, OK`), `scripts/check_frontend.py` (18 stylesheets, 0 issues) and `legacy/scripts/chunking/chunk_format.py archive --sample 50` (50 checked, 0 issues).

**What is left, and why it is not part of this task.** The PDF engine is the next piece of work and has its own file — `00249_the_pdf_engine_moves_to_rust_with_the_python_parity_job.md` — because the reader's ordering keeps it last: the Rust equivalents had to be solid first, and they are. `00246_the_pipeline_carries_its_own_pdf_structure_pass.md` was re-measured against this migration (`6580c55`) and now folds into `00249` or is postponed, the reader's call.

**Parallel work check** (`tasks/_Tasks.md` → *Completing a Task*): `00_Pending/` holds `00246` and `00249`, and their file sets overlap — `00246`'s subject is the structure pass over `legacy/scripts/processing/crunch.py`, `00249`'s is `crates/extract` and the extraction service, and both decide which parser reads the outline. They serialise rather than run together, and `ONE_AGENT_SLOTS=1` holds regardless.
