<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="data/assets/logo2-dark.svg">
    <img src="data/assets/logo2-light.svg" alt="CRUNCHER" width="420">
  </picture>
</p>

<h1 align="center">CRUNCHER</h1>

<p align="center">
  <strong>Chat with the books already on your computer — accurately.</strong><br>
  Extract, chunk, archive and summarise your PDFs and EPUBs locally, then ask questions
  and get answers cited to the exact chapter and page. Free, local, no telemetry:
  your documents never leave your machine.
</p>

<p align="center">
  <a href="https://github.com/tobleron/cruncher/actions/workflows/ci.yml"><img src="https://github.com/tobleron/cruncher/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/version-0.1.0--alpha.1-orange" alt="Version 0.1.0-alpha.1">
  <img src="https://img.shields.io/badge/rust-2021-orange" alt="Rust 2021">
  <img src="https://img.shields.io/badge/python-3.10%2B-blue" alt="Python 3.10+ (extraction service and tests)">
  <img src="https://img.shields.io/badge/license-Unlicense-blue" alt="License: Unlicense">
  <img src="https://img.shields.io/badge/100%25-local-orange" alt="100% local">
</p>

## Built around one objective: accuracy

Accuracy is not a feature here; it is the objective everything else serves
(see [`docs/Objectives.md`](docs/Objectives.md)):

1. **The text is right before anything is done with it.** Scanned pages are
   OCR'd when they carry images but little extractable text, and OCR-derived
   pages are marked as such — never passed off as clean.
2. **The structure is the document's own.** Chapters come from the PDF outline
   and its own headings; every chunk maps to its source page range. A chunk
   that cannot be traced back to a page is not evidence.
3. **Summaries are grounded, not written.** The local model summarises from
   the document's own text; nothing substitutes a programmatic stand-in.
4. **Answers are retrievable — and cited.** The test is a needle in a
   haystack: any single fact in any one book, asked directly, answered
   correctly with its source. The measurement is postponed in favour of the
   concept graph (reader, 2026-12-19), which keeps the wording and moves the
   test to its own traversal (`00343`).
5. **The archive survives.** Each document is archived under its SHA-256 with
   original, map, chunks and index — identical files are never re-processed,
   modified ones are detected.

## Quick Start

The pipeline is **Rust, end to end** (tasks `00244`, `00249`): the workspace at the
repository root builds one `crunch` binary that runs extract → chunk → archive →
summarise → chat, and reaches a local OpenAI-compatible endpoint itself. The PDF engine
is Pdfium in `crates/extract` and the default. The Python extraction service is **not in the
production pipeline** (task `00282`, the reader, 2026-12-15: *"this was an initial development
measure before we made sure that pdfium is working as good as the python alternative"*): it is
the reference the parity jobs compare against, reached by
`DATA_CRUNCHER_EXTRACTION_ENGINE=python` and by nothing else. **A machine with no Pdfium
library is told which variable would have prevented it and stops**, rather than quietly
running the reference — so `DATA_CRUNCHER_PDFIUM` names the library, and `_python_scripts/setup.sh`
reports whether one is bound before the first run.

```bash
# 0. One-time environment: the venv for the reference and the Python suites,
#    and a report on whether a Pdfium library is bound (task 00282)
bash _python_scripts/setup.sh

# 1. Build the pipeline binary (once; every command below needs it)
cargo build --release

# 2. Process a book into the archive (PDF shown; DOCX/TXT/HTML/EPUB too)
bash _python_scripts/crunche.sh crunch data/input/your-book.pdf

# 3. Chat with it in the terminal
bash _python_scripts/crunche.sh chat your-book "What does chapter 3 argue?"

# 4. …or open the web app (Rust relay on :8090; needs a local
#    OpenAI-compatible endpoint such as llama.cpp on :8080 — see ui/README.md)
cd ui && cargo run --release        # http://127.0.0.1:8090
```

`DATA_CRUNCHER_BIN` names the binary explicitly (the same override
`ui/src/pipeline.rs` honours); otherwise `target/release/crunch`, then
`target/debug/crunch`. OCR runs automatically on image-only pages (`--ocr`
forces it, `--no-ocr` disables it). Listing and verifying the archive:
`bash _python_scripts/crunche.sh list` · `bash _python_scripts/crunche.sh verify <document_name>`

## Structure

```
cruncher/
├── AGENTS.md          ← Project specification & workflow
├── README.md          ← This file
├── VERSION            ← The one version figure every manifest reads
├── Cargo.toml         ← The pipeline workspace and its one lint set
├── requirements.txt   ← The pip pin list, read by CI and by setup.sh
├── crates/            ← The pipeline, one crate per stage (task 00244)
│   ├── extract/       ← Reads the document in process: Pdfium for a PDF (schema-versioned JSON)
│   ├── chunk/         ← Outline → structure → chunks, and map.yaml
│   ├── archive/       ← cksum, integrity, the entry, the LZMA payload
│   ├── search/        ← BM25 index build and read
│   ├── summarize/     ← Per-chapter summaries and the aggregated pass 2
│   ├── editorial/     ← Pass 1: faithful editorial formatting
│   ├── chat/          ← Retrieval, scoring, evidence, citations, the answer
│   ├── llm/           ← OpenAI-compatible transport, retries, configuration
│   ├── ocr/, phases/, publish/
│   └── cli/           ← `crunch`: the whole command surface
├── ui/                ← The web app: its own Rust workspace (Axum) + Svelte frontend
├── tests/             ← Python suites: unit tests, and the e2e ones that drive `crunch`
│   └── fixtures/oracle/ ← The Phase 0 capture set the parity jobs diff against
├── _python_scripts/   ← Every Python file the project runs (task 00395)
│   ├── processing/, chunking/, summarizing/, chat/, archive/
│   │                  ← The reference implementation the parity jobs compare against
│   ├── crunche.sh     ← Wrapper over the `crunch` binary (all commands)
│   ├── setup.sh       ← Creates the portable venv
│   ├── notify_telegram.py, watch_telegram.sh ← The reader's Telegram, both ends
│   ├── check_frontend.py  ← Stylesheet brace check (CI)
│   ├── quality/evaluate_pdf_structure.py ← Read-only structure diagnostic (task 00246)
│   ├── sounds/make_clip_sounds.py ← Generates the UI's clip sounds
│   └── maintenance/repack_done.py ← Repacks `tasks/02_Done/` at a round close (recurring 00005)
├── data/              ← One home per kind: everything the pipeline consumes or produces
│   ├── input/         ← Place raw documents here
│   ├── output/        ← Final results (summaries, indexes)
│   ├── archive/       ← Serial archive of processed documents
│   │   └── _templates/ ← Archive entry templates
│   ├── assets/        ← The two README logos
│   ├── sample-chunks/ ← The chunking route over three books
│   └── dictionary/    ← The word lists the spelling leg reads (task 00381)
├── docs/              ← Every document that is not a build file and not at the root
│   ├── Objectives.md  ← What the project is for; accuracy is the objective
│   ├── GLOSSARY.md    ← Every term, pointing at the file that implements it
│   ├── UI_Preferences.md ← The standing UI decisions the code cannot state for itself
│   ├── CRUNCHER_REQUIREMENTS.txt ← The requirements an agent works to
│   ├── base_book_rules.md + .json ← The ebook standard, and its machine table
│   ├── adr/           ← Recorded architecture decisions
│   └── config_preserve_terms.example.txt ← The example beside DATA_CRUNCHER_PRESERVE_TERMS
├── tasks/
│   ├── _Tasks.md      ← The task system: naming, lifecycle, the recurring rules
│   ├── 00_Pending/ … 04_Recurring/
│   └── 04_Recurring/_Recurring.md ← What this folder is and when it runs
├── sessions/          ← Timestamped session notes (`_Sessions.md` is the instruction for writing them)
├── graphify-out/      ← The code graph, rebuildable (gitignored)
└── portable_tools/
    └── venv_data_cruncher/  ← All dependencies (portable)
```

## Features

- **Input formats** — PDF, DOCX, TXT, HTML, and EPUB. PDF chunks cite physical PDF page positions. EPUBs with one XHTML file per scanned page retain EPUB source page ranges and filenames (map entries carry `source_range` + `source_locations`); semantic EPUBs use numbered logical sections.
- **PDF structure detection** — Uses embedded outlines when available, otherwise major heading detection. Low-confidence or missing structure must be reviewed; page coverage checks do not prove semantic boundary accuracy.
- **Local OCR (auto when needed)** — PDF pages that contain images but little/no extractable text are automatically sent to the installed Tesseract executable; `--ocr` forces OCR on low-text pages and `--no-ocr` disables it. OCR-derived pages are marked in chunks and maps.
- **Local LLM summaries and chat** — OpenAI-compatible `/v1/chat/completions` endpoint; defaults to `http://localhost:8080/v1`, and the model is **read off the endpoint** rather than named (`Gemma-4-E4B-Q6_K_P` is the floor where nothing answers).
- **LLM-only summary path** — The summarizer uses the configured local LLM; no sentence-ranking fallback writes summary prose.
- **Source-grounded chat** — Retrieves relevant chunks and asks the local model to answer from those excerpts with source citations and explicit uncertainty.
- **Checksum-versioned archives** — Source copies are verified by SHA-256. Reprocessing preserves prior versions.
- **Archive validation** — Checks original checksum, map presence, and nonempty chunk/map count consistency.
- **Local web app** (`ui/`) — Rust relay + Svelte frontend: multi-document chat over the archive, book opening, job board, study notes, editable llama.cpp endpoint/model settings, 24 palettes. Binds `0.0.0.0:8090` (`PORT` overrides — `ui/src/main.rs`); the retired Python server was removed on 2026-12-23 (task `00395`), and the earlier page with its pattern catalogue is in `data/archive/_ui_legacy/`.

Configure the local model with environment variables when needed:

```bash
export DATA_CRUNCHER_LLM_BASE_URL=http://localhost:8080/v1
# Leave DATA_CRUNCHER_LLM_MODEL unset to take whatever the endpoint holds.
# export DATA_CRUNCHER_LLM_MODEL=Gemma-4-E4B-Q6_K_P   # an override, and it wins
export DATA_CRUNCHER_LLM_API_KEY=local
# Conservative maximum source characters per summary request (default 900000)
export DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS=900000
# Per-request LLM timeout for summarization, seconds (default 300; --summarize-timeout overrides.
# Timed-out requests are not retried. Through the pipeline (`crunch <file>`), a run in which every
# section fails publishes no summary files and exits non-zero — the archive chunks are still
# committed. The standalone summariser (`crunch --summarize-entry`) publishes a pair instead,
# marked complete:false / Status: Partial, and never exits non-zero on its own.)
export DATA_CRUNCHER_LLM_TIMEOUT_SECONDS=300
# Conservative maximum retrieved evidence characters per chat request (default 120000).
# The concept graph replaces both retrieval bounds on its own path (00351), and these two
# keep governing the keyword path until that path is retired.
export DATA_CRUNCHER_LLM_MAX_CHAT_CHARS=120000
```

These are environment variables today; the reader, 2026-12-19, moved the model configuration
to an **external configuration file** with the precedence *flag, environment, file, resolution
from the endpoint, floor default*, so a machine's settings need no rebuild (`00357`). The
contract constants — the ranking, the formats, the marks — stay in the source.

Two further switches are read by the code and documented nowhere else
(`DATA_CRUNCHER_SESSION_MESSAGE_CAP` and `DATA_CRUNCHER_WEB_VERBOSE` belonged to
the retired Python web server, removed on 2026-12-23):

```bash
# Strict mode refuses to claim a context fit when the token counts are estimates, not measured (budget._strict_context)
export DATA_CRUNCHER_STRICT_CONTEXT=1
# Per-chunk retrieval trim on the chat evidence path (tasks 00218/00237; replaced on the
# graph's path by 00351, which measures the depth of a question instead)
export DATA_CRUNCHER_CHUNK_TRIM_CHARS=8000
export DATA_CRUNCHER_CHUNK_TRIM_PARAS=3
# Name a group the scan could not name (tasks 00278/00311). On a book with no outline this is load-bearing:
# without it a fallback group carries **no title at all** (task 00311, remark 1 — the reader: *"Page ranges
# should not be a title"*), so `shape::stopped` reports `no_heading` on every chunk. Off by default, and the
# mark that a name was invented (`title_generated`) does not depend on it. `1|true|yes|on`.
export DATA_CRUNCHER_GENERATE_TITLES=1
```

LLM summaries are created by default; the endpoint must be running locally when summaries are enabled (use `--no-summarize` to skip them, `--summarize` to force them) or when asking chat questions. If it is unavailable, summarization/chat fails rather than substituting a programmatic summary or answer.
Oversized sections are split without dropping source characters, summarized in sequence by the LLM, then synthesized by the LLM. The character budget is conservative because tokenization varies; lower it for smaller-context models.

**Which model a run asks for.** **Both halves resolve it from the endpoint.** The pipeline asked (`Config::from_environment` in `crates/llm/src/lib.rs`) until 2026-12-21, when the reader reinstated Gemma as the default — *"If the gemma model is functioning well on all aspects, we need to re-instate it as default model for cruncher since we have modifed that in documents yesterday"* — and the answer is the resolution the requirements file already stated rather than a named string: `resolve_model` reads `/v1/models` and takes the first id. Measured after the change, against the endpoint on this machine: **`Gemma-4-E4B-Q6_K_P`**. The web relay does the same (`first_model_id` in `ui/src/provider.rs`), reading `data[].id` or `models[]` so a summarising run and a chat turn name the same model. `Gemma-4-E4B-Q6_K_P` is the **floor** and lands only where nothing answers; a machine running another model runs that model. Set `DATA_CRUNCHER_LLM_MODEL` explicitly to override either, and an empty value is not an override.

**Summarising a book the archive already holds** (task `00245`, run in Rust by task `00244`). `crunch data/input/<file>` skips a checksum already archived, so the CLI form is `crunch --summarize-entry <entry>` (`crates/cli/src/commands/summarise.rs`, reproducing the Python summariser that now lives at `_python_scripts/summarizing/summarize.py`), which writes `summaries/summary.json` + `summary.md` into that entry and leaves the checksum, `map.yaml`, `chunks_adoc/` and `data/archive/_superseded/` alone. The Python script's other two modes — `--list-chunks` and `--from-map` — are developer conveniences nothing else calls; they travelled to `_python_scripts/` with the rest of the pipeline and have no `crunch` flag. The web app exposes the same run: `POST /api/library/<entry>/summarise` starts it as a job (`ui/src/jobs.rs`), one run per entry — a second start is answered `409` rather than queued twice — and the library card puts the trigger on the rows that lack a summary. Unlike the script, the Rust run mirrors its per-section passes to `DATA_CRUNCHER_PROGRESS_FILE`, so the job board shows a bar for it as well as the exit code and log tail.

## Dependencies

Two dependency sets, because two languages carry work. **The venv** holds what the
**reference implementation and the Python suites** import — the product itself is a
Rust binary — direct imports only (see `requirements.txt`, pruned in task 00112):

- PyMuPDF — PDF extraction and page mapping (`fitz`/`pymupdf`, incl. `pymupdf.layout`)
- pymupdf4llm — PDF markdown extraction
- python-docx — DOCX extraction
- PyYAML — YAML serialization (map.yaml)
- numpy — search scoring
- rich — CLI progress bars (optional: guarded, with a no-op fallback)

The reference implementation keeps the Python side: pymupdf for PDF text, python-docx for DOCX, the stdlib `html.parser` for HTML and a defensive zipfile/OPF parser for EPUB, all inside `_python_scripts/extract_service.py`. The product does not run it (task `00249`); the parity jobs do, and **nothing falls into it** — a machine with no Pdfium library stops and names `DATA_CRUNCHER_PDFIUM` instead (task `00282`). Scan-style EPUB chunks preserve consecutive source pages, but page grouping does not imply chapter boundaries. DOCX, HTML, and EPUB support should be validated against the specific files being processed; complex layouts and OCR-only PDFs may require additional handling.

**The Rust side** has its own: one `Cargo.toml` per crate, workspace lints set once at the root, `ui/` a second workspace of its own. `cargo build --release` at the repository root builds the pipeline; the venv is not needed for it.

## Archive Entry Format

Each processed document creates one directory, named `<document_name>_<first 16 hex of the sha256>`, plus a `_forced_<timestamp>` suffix on a forced reprocess:

```
data/archive/<document_name>_<sha256-16>/
├── cksum              ← "<sha256>  original.<ext>" — names the archived copy
├── integrity.json     ← sha256 per immutable artefact (cksum, source, map, chunks, llm, figures)
├── original.<ext>     ← Copy of the original document
├── map.yaml           ← Sections and page ranges; PDF pages are 1-based physical positions
├── search_index.json  ← Precomputed BM25 index (see below)
├── confidence.tsv     ← Per-page confidence, one line per page (derived; may be absent — docs/adr/per-page-confidence.md)
├── chunks_adoc/       ← The canonical edition: one AsciiDoc file per map entry (task `00336`)
│   ├── 00009_Frame of Reference.adoc
│   └── ...
├── chunks_md/         ← The derived copy: the same blocks in markdown, what the chat, the index and the app read
│   ├── 00009_Frame of Reference.md
│   └── ...
├── figures/           ← One PNG per travelling plate, `p<page>-<position>.png` (task `00287`)
│   └── p00184-00.png
├── summaries/         ← summary.json + summary.md, from a summarising run
└── _Summary.md        ← Aggregated pass-2 summary, from a --polished run
```

**`chunks_adoc/` is AsciiDoc and `chunks_md/` is markdown**, and they are **one assembly read two ways**, not a parse of one
another: `crates/chunk` builds the blocks per page and `crates/chunk/src/syntax.rs` writes each mark in the form
the directory asks for. **The two are not compared with each other** (reader, 2026-12-24: *"Asciidoc being the
canonical format DO NOT compare it with markdown AT ALL, compare asciidoc directly with the pdfium output"*), because
the grain differs — **1 305** topic files against **31** chapters — so such a comparison measures the cut and not the
book. **The canonical copy is measured against the source**, with a vision pass on the page as the fallback where
the read is not clear. **The words are identical to the source and the layout is preserved where it carries meaning**
(reader, 2026-12-19; the rule and the list it preserves are `docs/CRUNCHER_REQUIREMENTS.txt` §4), and the AsciiDoc
copy is **canonical** — every other format is converted from it. Measured on *Science of Everyday Things* on
2026-12-19: **1 212 067** characters over **31** canonical files against **1 209 019** over **1 236** derived ones,
and the assembled books **540** words apart — so the earlier claim, *"the same text character for character,
1 197 323 on both sides"* over **363** entries, is **stale**, and no population reproduces it. The file names are the
`{:05}_{title}` convention `paged_name` writes, and
the index in the name is the same on both sides, which is what lets the two directories be paired positionally.

`figures/` is present only on a book whose pages carry pictures that travel. `00286` step 1 measured
**88.6 % of thirteen books' 9 688 image objects as not pictures** — 7 476 are whole pages stored as one
image and 1 107 are rules — and `00287` excludes both, so most entries carry none and the chunks cite no
path. A chunk that does cite one names it `figures/<name>.png` with the physical page, the object's
position and the plate's size and resolution beside it.

Which files are actually present depends on how the entry was produced. The live counts are **derived, not stated here** — `--list-archives` and `--quality-report` enumerate them, and a figure written into this file is stale by the next cleanup (task `00211`; the reader deleted the cached library after the 45-entry measurement it recorded). `_Summary.md` comes from a `--polished` run (`crates/summarize/src/polished.rs`, over pass 1 in `crates/editorial/`), `summaries/` from a summarising run (`crates/summarize/src/run.rs`) — an entry processed without either has neither.

Compressed entries (`--compress-archive`) replace the loose files with `payload.lzma` + `manifest.json` (format decision recorded in [docs/adr/lzma-compressed-archive-design.md](docs/adr/lzma-compressed-archive-design.md)); `cksum` stays a plain file, and `archive::resolve` (`crates/archive/src/lib.rs`) unpacks on demand for readers. Opt-in, not the default. A compressed entry has no `integrity.json` by design — `manifest.json` is its per-artefact record — and `cd data/archive/<entry> && sha256sum -c cksum` cannot work there, because the file `cksum` names lives inside `payload.lzma`. Use `crunch --verify-checksum <entry>` (resolves the payload, then compares digests) or `--verify-archive <entry>` for the full check; the plain `sha256sum -c cksum` form is for uncompressed entries only.

Two names are easy to confuse:

- `data/archive/<entry>/search_index.json` — the **BM25** index (`term_freqs`, `doc_freqs`, `idf`, `avgdl`, …). Travels with the entry, so supersession moves it along.
- `data/archive/<entry>/figures/` — the **PNG artefacts** the chunks cite (task `00287`). Derived from the archived original, and rebuildable only on the machine that holds the book, because `original.*` is ignored by extension.
- `data/output/<entry>_index.json` — a **chunk/page listing** (`document`, `checksum`, `processed_at`, `total_chunks`, `chunks`), written next to the archive at ingest (`write_output_index` in `crates/cli/src/commands/ingest.rs`). No current code reads it; it is kept as derived output, not as a search index.

### What the archive carries in git

**Nothing the book generated ships.** Decided 2026-12-18 by task `00336`, leg 0, on the reader's own
sentence: *"these chunks are ebook generated and any such thing should not be uploaded to git, we should
trim it from the history as well if any."* This **reverses** task `00251`, Fix 3's *"the archive ships in
the repository"* (2026-12-14), whose reason was that `*.pdf`, `*.docx` and `*.epub` are ignored by
extension so `original.*` exists only on the machine that has the book — and therefore that the tracked
text was the only copy of a document's content a clone holds. The reader's answer is that a clone holding
no book text is **correct**: the book is the user's own, and the generated text is not source.

Measured before the change: **4 590 tracked files under `data/archive/`, 56 MB**, of which **4 529** are chunk
markdown, **8** summaries and **15** `map.yaml`; `.git` **268 MB**. Measured after: **32** tracked files —
fourteen `cksum`, fifteen `integrity.json`, two `README.md` and `page_legacy_2026-12-11.html`.

**`.git` is 300 MB and the reclamation is 0 bytes, and the reason is two tags.** Every branch was rewritten —
`main`, this branch and `task/00332-opencode-batches` each carry **zero** generated chunk paths, and the largest
blob reachable from `HEAD` is `docs/figures/pair-candidates/sheet.png` at **1 112 317** bytes — but
`refs/tags/round-2` pins **59 075** of them and `refs/tags/webui-round-1-close` pins **59 071**, so the pre-trim
objects stay reachable and `size-pack` is **297 MiB** against the **268 MB** baseline. The **38 MB** figure this
paragraph carried before was measured against a repository that had not been rewritten. Moving the tags is a policy
call and not a silent one: `docs/CHANGELOG.md` → *What gets tagged, and nothing else* owns what a tag names. **Every clone re-clones:**
the repository keeps no remote and the mirror is a force-pushed snapshot, so a clone taken before the
rewrite shares no commit with one taken after it.

What stays tracked is the entry's **own record** and not its text — `cksum` and `integrity.json` — plus the
`_templates/` and `_ui_legacy/` files no book produced. `verify_integrity` tolerates the absent generated
members through `REBUILDABLE_ARCHIVE_FILES` (`crates/archive/src/lib.rs`), so an entry present on the
machine still verifies and a clone names what is missing instead of failing. Still out, unchanged:
`original.*` (ignored by extension), `search_index.json` (rebuildable byte-identically with
`--build-index`), `data/archive/<entry>/figures/` (task `00287` — the pictures the chunks cite, derived from the
archived original and rebuildable only on the machine that holds the book; **all thirteen books encode 1 104
traveling figures to 956 866 385 bytes, 0.89 GiB**, against the `.git` above, so shipping them would still
multiply the repository threefold — and `verify_integrity` tolerates their absence), and
`data/archive/_superseded/` (a local rollback store, pruned not versioned).

## Superseded archive entries

A forced reprocess, or `--cleanup-superseded`, moves a replaced entry out of the live library into `data/archive/_superseded/<checksum>/<timestamp>/<entry_name>/`, with a `supersession.json` recording `superseded_by`. Those directories are **not versioned in git** (`data/archive/_superseded/` is in `.gitignore`): they are a local rollback store, and the policy decided in task 0107 is to prune rather than commit them.

Prune it from the CLI (task 00114) — preview first, then apply:

```bash
crunch --prune-superseded --dry-run   # sizes + live-counterpart check, removes nothing
crunch --prune-superseded             # removes the buckets that pass
```

Pruning is safe as long as every superseded checksum still has a live entry — `cleanup_superseded` keeps one canonical entry per checksum, so the moved copies are secondary versions of documents that remain available. The flag encodes exactly that check: a bucket whose checksum has a live entry is pruned, and a bucket with **no** live counterpart — the only case where pruning could lose a document — is reported and kept, never silently dropped. (The manual equivalent is `rm -rf data/archive/_superseded/` once that check passes by hand.)

What survives a prune depends on what git tracked. `cksum`, `map.yaml`, `chunks_adoc/` and `summaries/` are tracked, so they come back from history (`git log --all -- <path>`, or `git checkout <rev> -- <path>`); `original.*` files are not (`*.pdf`, `*.docx`, `*.epub` are ignored, and `git ls-files 'data/archive/**/*.pdf'` is empty), so an archived source exists only on the machine that has it. That is also why `cd data/archive/<entry> && sha256sum -c cksum` works only where the local copy is present.

## Commands

Every row is a `bash _python_scripts/crunche.sh <command>`; the second column names the
`crunch` invocation behind it, which is the same binary the web app and the tests
call (`crates/cli/src/main.rs`, flags in `crates/cli/src/args.rs`).

| Command | Runs | Description |
|---------|------|-------------|
| `crunch <file>` | `crunch <file>` | Full processing pipeline |
| `chunk <file>` | `crunch --chunk <file>` | TOC-aware chunking only, no archive entry |
| `summarize <archive>` | `crunch --summarize-entry <name>` | Generate summaries for an entry already archived |
| `polished <archive>` | `crunch --polished-entry <name>` | Pass 1 editorial formatting → `_Polished.md` |
| `chat <doc> "q"` | `crunch chat <doc> "q"` | Chat with document |
| `list` | `crunch --list-archives` | List all archives |
| `verify <doc>` | `crunch --verify-archive <name>` | Verify archive integrity |
| `inspect <doc>` | `crunch --inspect-archive <name>` | Inspect archive map, quality, and sections |
| `quality-report` | `crunch --quality-report` | Print aggregate archive quality report |
| `process-dir <dir>` | `crunch --process-dir <dir>` | Process all files in directory (parallel; `--jobs N` sets workers, `--jobs 1` is sequential, `--dry-run` previews) |

## PDF structure review

Run the read-only structure diagnostic before trusting candidate PDF boundaries:

```bash
portable_tools/venv_data_cruncher/bin/python _python_scripts/quality/evaluate_pdf_structure.py data/input/document.pdf --output data/output/document_structure.json
```

Pass `--map data/archive/document/map.yaml` to compare detected candidate pages with mapped section starts, show title-word evidence on each mapped start page, and report gaps, overlaps, or out-of-bounds page ranges. Agreement is only a consistency check when that map was generated by this pipeline; it is not independent evidence of accuracy. Detected headings are candidates, not a guarantee. Review the original PDF where a TOC is absent, OCR is poor, front matter is unusual, or chapter boundaries are ambiguous.

Run the Python suites with the bundled interpreter — the unit tests over the
reference implementation, and the e2e ones that drive the `crunch` binary (so
`cargo build` first):

```bash
portable_tools/venv_data_cruncher/bin/python -m unittest discover -s tests -v
```

Run the Rust workspace's own suites and lints from the repository root:

```bash
cargo test --locked --workspace                                       # the pipeline's suites
cargo clippy --locked --workspace --all-targets -- -D warnings        # 0 warnings; the lint set is the workspace's
cargo test --locked --workspace -- --ignored                          # the parity jobs; they need the library on disk
```

The parity jobs compare the Rust stages against the Python reference implementation over the real
archive, so they read artefacts that are gitignored — `data/archive/*/original.*`, `tests/fixtures/oracle/*/chunks_adoc/`,
`tests/fixtures/oracle/*/extraction.json`. Run them where the books are; on a checkout without them they have
nothing to diff against.

The frontend stylesheets are checked on their own: `_python_scripts/check_frontend.py` brace-checks every stylesheet under `ui/frontend/src` (plus Svelte `<style>` blocks), comment- and string-aware, so an unbalanced brace fails CI instead of silently killing the rules after it:

```bash
python3 _python_scripts/check_frontend.py        # exit 0 clean, 1 on any defect
```

CI (`.github/workflows/ci.yml`) runs five jobs: the unit suite on Python 3.12 and 3.14 — `-k "tests.test_*"`, because `unittest discover -s tests` also picks up `tests/e2e`, whose every test drives the pipeline binary and would assert on a missing build in a job with no Rust toolchain — the chunk-format sample check, **the pipeline** (task `00244`: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, then `cargo build` and the e2e suites against the built binary — offline, so no endpoint is needed; a further `cargo test … -- --ignored` step runs the parity jobs behind `if: hashFiles('data/archive/*/original.*') != ''`, so they run where the library is and are skipped on a clean checkout), this stylesheet check, and the shipped UI — `cargo test --locked` in `ui/`, plus `npm ci` and `npm run build` in `ui/frontend` with a step that fails when the rebuilt bundle differs from the tracked `ui/static/`. No step is wrapped in `|| true`, so each one can fail the job. `cargo fmt --check` is **not** among them: it exits 1 on 41 diffs in `ui/src/main.rs`, so it would fail every run until the file is reformatted.

## Local web app

The product UI is **`ui/`** — the Rust relay (Axum, `:8090`) over the Svelte 5 frontend, described in `ui/README.md` and started from Quick Start. It reads the archive for multi-document chat, opens books, runs the job board, and talks to any OpenAI-compatible local endpoint (llama.cpp-style, default `http://127.0.0.1:8080`; editable in its settings).

The older **Python server** (`webserver.py` + its single-file `page.html`) is **retired** (task `00234`) and **removed** on 2026-12-23 (task `00395`, the reader's call): its tests and `test_web.sh` driver were in ignored scratch storage, no command started it, and the only citations left were comments. The **earlier** page and its pattern catalogue are in `data/archive/_ui_legacy/`. `_python_scripts/web_docs.py` stays as a document-helpers reference — the Rust ports of its two functions are `strip_page_markers` (mirrored in `ui/src/library.rs`) and `cross_document_search` (`crates/chat/src/cross.rs`).

## Precomputed search indexes

`crunch --build-index all` builds/rebuilds `search_index.json` (BM25) for every live archive (`--build-index <doc>`, `--dry-run` supported); it is idempotent and refreshes `integrity.json`.

The index belongs **inside the entry**, at `data/archive/<entry>/search_index.json`, and that is what both the builder (`search::build` + `search::write_index`, run by `crates/cli/src/commands/index.rs`) and the reader (`Retriever::search_index` in `crates/chat/src/retrieve.rs`) use. Chat reads the two entry-local paths — the resolver-aware one first, so a compressed entry unpacks — and falls back to on-the-fly scoring when no index is present, building one in memory per session.

Why the write is the builder's job and not chat's: `integrity.json` is checked against the entry's *file list* (`core_files` in `crates/archive/src/writer.rs` includes `search_index.json` when it exists, and `verify_integrity` compares the sets in `crates/archive/src/lib.rs`, where task `00212` moved the archive lifecycle). Writing the index into an entry without refreshing the manifest would make that entry report an integrity error and look invalid. `--build-index` does both in one pass.

The indexes are **gitignored** (`data/archive/*/search_index.json`) and not versioned: they are derived bytes that `--build-index` reproduces byte-identically from the chunks. A clone without them stays valid — `verify_integrity` tolerates a manifest entry whose file is absent when it is listed in `REBUILDABLE_ARCHIVE_FILES` (`crates/archive/src/lib.rs`), and only a rebuildable artefact, so a missing chunk or `original.*` still reports `Integrity manifest file is missing`.

```bash
crunch --build-index all
```

## First run (fresh clone)

Three things have to exist before the first document: **the pipeline binary**, a **bound Pdfium
library** for a PDF, and the venv — which is the interpreter the reference and the Python suites
are reached by, not something a run needs (Python 3.10 minimum, tested on 3.14).

```bash
bash _python_scripts/setup.sh          # the venv, and a report on whether Pdfium is bound
cargo build --release          # builds target/release/crunch
```

**A PDF needs the library, and nothing else reads one.** `pdfium-render` does not build Pdfium and
`brew` carries no formula, so it is an unpacked release archive (task `00249`, step 2):

```bash
export DATA_CRUNCHER_PDFIUM=<the directory holding libpdfium.dylib>   # a file works too
```

`_python_scripts/setup.sh` looks in the obvious homes and exports the variable when it finds one; when it
does not, a PDF **stops and names that variable** rather than answering through the reference
(task `00282`). DOCX, EPUB, TXT and HTML need no library — they are text readers with no native
dependency behind them.

Then process a document:

```bash
crunch data/input/document.pdf                                    # or: bash _python_scripts/crunche.sh crunch data/input/document.pdf
```

The web app is the Rust/Svelte `ui/` (see Quick Start); the retired Python server
was removed on 2026-12-23 (task `00395`), and the earlier page with its pattern
catalogue is in `data/archive/_ui_legacy/`.

## Publishing to GitHub

**The public mirror is `github.com/tobleron/cruncher`, and it is a snapshot, not this
repository.** The local tree keeps its history — the reader's chat history, a pack far
larger than anything a reader needs (task `00221`) — and publishing that would put all of
it on a public repo. **The archive's book texts left the history** on the reader's
instruction (task `00336`, leg 0), so what a snapshot omits is no longer the only large
thing in the repository: the **300 MB** pack is held by two tags pinning the pre-trim
commits, not by the book texts. So the mirror carries the
**committed HEAD tree minus runtime data and the archive's book texts**, as one snapshot
commit, force-pushed over `main`. Nothing is pushed from a branch, and the local history
is never rewritten.

The procedure is scripted, so it does not depend on anyone remembering it:

```bash
python3 _python_scripts/publish_github.py --dry-run   # build the snapshot and report it
python3 _python_scripts/publish_github.py             # build, commit, force-push `main`
```

The script prints the file and byte counts before it pushes anything, and `--dry-run`
reports them without touching the mirror — **the figures live in the run, not in this
file** (`tasks/04_Recurring/00009` keeps the run log). The mirror's `LICENSE` is carried
over on every run because the local tree has no copy of it and a force-push would
otherwise delete it. Auth is the existing `gh` login (`repo` + `workflow` scopes) over
HTTPS; nothing else is configured.

**When it runs.** At a round close, as recurring task
`00009_publish_the_slim_snapshot.md` — and whenever the mirror is stale enough to matter,
which is the check the reader asked for on 2026-12-14 after noticing GitHub a day behind.
Compare with `gh api "repos/tobleron/cruncher/commits?per_page=1"`: if the mirror's newest
commit predates a round's work, run the script.

**What the snapshot proves.** It is built from *committed* HEAD, so uncommitted work is
omitted by construction — the script prints the uncommitted paths it is leaving out rather
than hiding them. A fresh clone of the mirror runs `_python_scripts/check_frontend.py`,
`_python_scripts/chunking/chunk_format.py archive` and `crunch --list-archives`, which is the
smoke test that says the published tree is runnable.
