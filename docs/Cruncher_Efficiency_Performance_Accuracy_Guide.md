# Cruncher: End-to-End Efficiency, Performance & Accuracy Optimization Guide

**Prepared:** 2026-12-16
**Scope:** Full-stack audit of `crates/*` (`extract`, `chunk`, `archive`, `search`, `summarize`, `editorial`, `chat`, `llm`, `ocr`, `phases`, `cli`) and `ui/` (`Axum` backend + `Svelte 5` frontend), optimizing CPU, memory, disk I/O, model throughput, and retrieval/generation accuracy together.

---

## 1. Guiding Principle: Why Performance and Accuracy Reinforce Each Other

In Cruncher, slowdowns and inaccuracies frequently share the exact same root cause:
- **Redundant work and huge flat payloads** (`5.9 MB` BM25 JSON, `5×` repeated summary metadata in prompts, `417 MB` full-file reads, `42.74 s` OCR pipeline rebuilds, uncompressed `50+ KB` boilerplate headers) burn context window tokens, starve local VRAM/RAM, trigger `300 s` timeouts, and dilute model attention.
- **Blind concurrency on single-slot local endpoints** (`batch.rs` running 4 parallel jobs hitting 1 local `llama-server` slot) turns a 60 s summary pass into cascading 300 s failures (*Alice in Wonderland*, `ui/src/library.rs:31`), whereas **pure CPU stages** (layout parsing, PNG compression, BM25, dictionary matching, LZMA) run mostly single-threaded!

---

## 2. Top-Impact Bottleneck & Accuracy Matrix (Observed in Codebase)

| Area | Observed Bottleneck / Defect | Exact Location | Impact Today | Proposed Optimization | Accuracy Effect |
| --- | --- | --- | --- | --- | --- |
| **PDF Ingestion** | Opens PDF **twice**; walks pages/text/objects **3–4×**; reads entire 417 MB PDF into RAM | `ingest.rs:93,119,180`, `chunk.rs:91,139`, `figures.rs:33`, `dropcaps.rs:68` | `+102 s` on *Britannica Vol 21*, `+12.2 s` on *Osho*, `>400 MB` RAM spike | Single-open single-pass Pdfium walk + streaming SHA-256 + `rayon` parallel PNG encoding | **Identical/Higher** (unified objects & bounds) |
| **Chunk Assembly** | `structure_for` called **3–4×**; `Furniture::from_book` **2×**; `Regex::new` inside `close_hyphens` per paragraph; `O(Entries×Pages)` scan | `ingest.rs:141-149`, `chunk.rs:126-148`, `prose.rs:533`, `chunk/chunk.rs:143` | Tens of thousands of regex compiles & duplicate whole-book scans | Compute `Structure` + `Furniture` + `Lexicon` once; `OnceLock` regex + direct slice indexing | **Identical** |
| **Editorial Terms** | `words.contains()` linear scan + `difflib::has_match_near()` over ~235k words per unknown token, allocating `Vec<char>` + `Vec<usize>` per recursion | `editorial/src/terms.rs:65-68`, `editorial/src/difflib.rs:19-42,111-121` | `O(UnknownTokens × 235,000 × M·N)` CPU explosion | `HashSet` + length-bucketed index + char-histogram prefilter + reusable scratch buffer | **Bit-for-bit identical** |
| **Summarization** | `checkpoint_dir` passed as **`None`** by both `ingest` and `--summarize-entry`; hard `300 s` wall timeout | `ingest.rs:358`, `summarise.rs:54`, `chunks_md/src/lib.rs:60,141` | Interrupted 18–21 hr run loses all progress (`checkpoint.rs:8`); slow chapters abort | Wire existing `checkpoint.rs` into both callers; stream SSE with idle-token watchdog (`20 s` stall vs `300 s` wall) | **Much Higher** (no partial drops or false aborts) |
| **LLM Transport** | Builds a fresh `reqwest::blocking::Client` on **every** LLM request; unstable prompt metadata | `chunks_md/src/lib.rs:141`, `chat/src/answer.rs:242-301` | Loses TCP keep-alive & TLS reuse; bloats prompt KV cache | Shared pooled HTTP client + prefix-stable system/book prompts + deduplicated metadata | **Higher** (less context dilution, fewer timeouts) |
| **Batch Scheduling** | `--jobs 4` runs 4 LLM jobs concurrently against 1 local model slot | `batch.rs:126-153`, `ui/src/library.rs:31` | Causes 300 s timeouts under endpoint contention | Decouple CPU worker pool (`N` cores) from bounded LLM queue (`1` or `LLAMA_PARALLEL` slots) | **Much Higher** (zero contention timeouts) |
| **BM25 Search** | `Index::rank` scans all `doc_lengths` (`O(\|Docs\|·\|Q\|)`); `search_index.json` is `5.9 MB` pretty JSON; trims **all** matching chunks before top-K | `search/src/lib.rs:168,212`, `retrieve.rs:229`, `score.rs:172` | High RAM/parse latency; wasted regex/tokenize over discarded hits | Inverted posting-list walk; compact index format; trim only top-K winners; add **BM25F + fastembed** | **Much Higher** (semantic recall + heading weights) |
| **Web Search & UI** | `/api/search` instantiates fresh `Retriever` per query, recomputing SHA-256 `content_fingerprint` across **all** chunks & `O(N²)` `canonical_name` | `ui/src/search.rs:53-56`, `chat/src/cross.rs:47-148`, `ui/src/library.rs:64,202` | Full disk re-read + re-hash on every search; compressed entries broken in UI | Persistent `Arc<RwLock<RetrieverCache>>` in `AppState`, cached fingerprints, async `spawn_blocking` | **Higher** (instant search, compressed entries readable) |
| **Archive Storage** | `archive::resolve` unpacks entire `payload.lzma` (incl. 200 MB PDF) into RAM just to read 1 chunk; `core_files` buffers all files in RAM to hash | `data/archive/src/lib.rs:144-194`, `data/archive/src/writer.rs:134-158` | Massive RAM spikes & multi-second stalls on compressed books | Stream SHA-256; keep chunks_adoc/index/map directly readable (or indexed tar/Zstd per-entry), compress only raw PDF/text | **Identical** |
| **Dictionary (`00313`)** | 125.7 MiB JSON (78,071 OALD entries) | `data/dictionary/Oxford Advanced Learners Dictionary.json` | Slow load & large RAM footprint if loaded into `serde_json::Value` | Compile-once binary offset index / SQLite / mmap lookup table (`< 5 MB` RAM, `< 1 ms` query) | **Identical** |

---

## 3. Detailed Optimization & Accuracy Recommendations

### 3.1 Ingestion, Extraction & Chunking (`crates/extract`, `crates/chunk`, `crates/cli`)

1. **Single-Open, Single-Pass Pdfium Walk + Parallel CPU PNG Encoding:**
   - **Current waste:** `ingest::document()` and `commands::chunk::run()` open the PDF in `ExtractionClient`, walk every page for text (`read::read`), re-fetch `pdf_page.text()` for drop caps (`dropcaps::apply`), then **re-open the same PDF** in `figures::catalogue()` (`Catalog::open`), re-walk every `XObjectForm` (`102.0 s` on *Britannica Vol 21*), and inside `artefacts()` re-walk `images_in()` per plate to extract raw bitmaps.
   - **Fix:** Inside `extract::engine::read`, open `PdfDocument` **once**, extract `(chars/bounds, PageObject::Image metadata + raw RGBA of traveling plates, PageObject::Path)` in **one single pass per page**. Hand traveling raw RGBA buffers across a bounded channel to a `rayon` worker pool to run `four_per_pixel` + PNG encoding in parallel across CPU cores while Pdfium walks the next page.
   - **Pdfium Thread Safety Note:** Keep `PdfDocument` access single-threaded (or one Pdfium process/mutex per document) while parallelizing all pure-Rust work (`spacing`, `XY-Cut`, `lexicon`, `PNG encoding`, `BM25`) across threads.

2. **Zero-Copy Streaming File Checksum & Commit:**
   - **Current waste:** `ingest.rs:93` executes `let original = std::fs::read(source)?`, loading a `417 MB` PDF into a `Vec<u8>` before even checking if it's already archived, holding that memory until `write_entry`.
   - **Fix:** Stream `source` in 64 KB chunks through `Sha256::update`, check `cached_entry(&archive_dir, &checksum)` immediately, and on archive write use `std::fs::copy` (or APFS clone/copy) instead of holding `original: &[u8]` in memory.

3. **Eliminate Duplicate Whole-Book Passes & Per-Paragraph Regex Compilation:**
   - Compute `StructureEntry` list, `Furniture::from_book`, and `Words`/`Lexicon` **once** per ingest/chunk run instead of calling `structure_for` 3–4 times (`ingest.rs:141-149`, `chunk.rs:126-148`) and `Furniture::from_book` twice (`titles.rs:38` + `chunk.rs:132`).
   - Replace `document.pages.iter().filter(|p| p.n >= start && p.n <= end)` (`chunk.rs:143`) with direct slice indexing `&document.pages[start-1..end]` (verified sorted by physical page `n`).
   - Move `Regex::new(r"(\w)-\s+(\w)")` in `crates/chunk/src/prose.rs:533` into `OnceLock<Regex>` and fast-path skip lines containing neither `'-'` nor `'\u{ad}'`.

---

### 3.2 Editorial Copy-Editing & Term Protection (`crates/editorial`)

1. **1,000× Speedup in `terms.rs` + `difflib.rs` (Zero Accuracy Change):**
   - **Current waste:** `terms::english_words()` loads `/usr/share/dict/words` (~235,000 words) into a `Vec<String>`. Then `protected_terms()` (`terms.rs:65-68`) runs `words.contains(&folded)` (**linear `O(N)` scan**) and `difflib::has_match_near()` (**scanning all 235,000 words with `.chars().count()`** and allocating `Vec<char>` + `vec![0usize; n*m]` inside `longest_match`!).
   - **Fix:**
     - Build a `WordDictionary` once with:
       1. `exact: HashSet<String>` for `O(1)` exact lookup.
       2. `by_len: Vec<Vec<String>>` bucketed by character length (`len = 1..=64`). Given `cutoff = 0.82`, `2 * min(L, C) / (L + C) >= 0.82` mathematically restricts candidate lengths to `[ceil(0.695 * L) .. floor(1.439 * L)]` — immediately pruning >75% of the dictionary!
       3. Compare **character count histograms** (a fast `[u16; 26]` ASCII count check = `quick_ratio` upper bound!) before running Ratcliff-Obershelp, and reuse a single flat `Vec<usize>` scratch buffer across `longest_match` calls.
     - Parallelize `changes()` token comparison (`report.rs`) only over non-matching gaps after trimming identical leading/trailing token prefixes and suffixes (`O(changed_slice)` instead of `O(total_chapter_tokens²)`!).

2. **Accuracy Guardrails in Copy-Editing:**
   - Preserve Markdown structural blocks (`![alt](path)`, headings `#`, tables, inline math/superscripts) by tokenizing them out before sending prose to the LLM in `editorial::run::polish_chunk`, so the LLM cannot accidentally alter image paths, figure numbers, or mathematical exponents.

---

### 3.3 Summarization, LLM Transport & Scheduling (`crates/llm`, `crates/summarize`, `crates/phases`, `crates/cli`)

1. **Shared Pooled HTTP Client + Streaming Idle Watchdog (`crates/llm`):**
   - **Current waste:** `llm::complete_with_attempts` builds a brand new `reqwest::blocking::Client` (`chunks_md/src/lib.rs:141`) on every single call and waits blindly up to `300 s` on a non-streaming HTTP POST.
   - **Fix:**
     - Hold a reusable `reqwest::blocking::Client` (with HTTP keep-alive pool) inside `llm::Session` / `OnceLock`.
     - Switch internal completions to **`stream: true` SSE** with a **token-activity idle watchdog** (e.g., `30 s` without a chunk/token = genuine hang; active streaming allowed to finish past `300 s` on massive chapters!). This eliminates both false timeouts on dense chapters and wasted 300 s hangs when `llama-server` drops a slot.

2. **Wire Existing Checkpoints into `ingest.rs` and `summarise.rs`:**
   - **Critical gap observed:** `crates/summarize/src/checkpoint.rs` already implements SHA-256 keyed per-chapter checkpoints, yet BOTH `ingest.rs:358` and `summarise.rs:54` pass **`None`** for `checkpoint_dir`!
   - **Fix:** Pass `Some(&written.join(".summary-checkpoints"))` in `ingest.rs` (moving/persisting staging checkpoints under `data/archive/.checkpoints/<checksum>/` until summary succeeds) and `Some(&entry.join(".summary-checkpoints"))` in `summarise.rs`, cleaning up only after `complete: true` is published. This guarantees multi-hour runs never restart from section 0.

3. **Decoupled CPU Pool vs Single-Slot LLM Queue (`batch.rs` + `phases`):**
   - **Current failure:** `batch.rs` runs up to 4 threads end-to-end; when `--summarize` is enabled against a single-slot local `llama-server`, 4 parallel requests saturate the slot and cause simultaneous `300 s` timeouts (*Alice in Wonderland*). Meanwhile, clean PDF extraction is serialized needlessly behind slow OCR/LLM jobs.
   - **Fix:**
     - Run CPU stages (`extract` non-OCR, `chunk`, `BM25`, `figures`) concurrently across books (`N` workers), so clean books finish in seconds (`00297`).
     - Queue all GPU/LLM work (`OCR`, `Vision`, `Structure`, `Titles`, `Summarize`, `Editorial`) by **Phase** through a bounded concurrency semaphore (`--llm-concurrency`, default `1` for local single-slot endpoints) ordered **shortest-job-first** or **interactive-chat-priority** (so UI user chat preempts background batch summarization!).
   - **KV-Cache Prefix Reuse:** Keep the system prompt + document metadata/glossary header strictly constant at the front of `messages` across chunks of a book so `llama.cpp` slot prompt-caching hits on every request after the first.
   - **OCR Session Caching & Accurate Phase Pricing (`crates/ocr`, `crates/phases`):**
     - Cache the `oar-ocr` `Session` (`42.74 s` build cost) across multiple documents in a batch instead of rebuilding per document.
     - Add `render_dpi` / `estimated_blur` onto `PageFacts` (`plan-2026-12-15.md` §4) so `--estimate` and `--phases` distinguish `1.97 s/p` clean scans from `8.97 s/p` 72 ppi blur scans accurately.

---

### 3.4 Search, Hybrid Retrieval & Grounded Chat Accuracy (`crates/search`, `crates/chat`)

1. **Sub-Millisecond Inverted BM25 + Compact Index (`crates/search`):**
   - **Current waste:** `Index::rank()` iterates over every `doc_id` in `doc_lengths`, doing `O(|Docs| · |Query|)` `BTreeMap` lookups; `search_index.json` is `5.9 MB` of pretty-printed JSON for 357 chunks.
   - **Fix:**
     - Accumulate scores by iterating **only the posting lists** `self.term_freqs.get(term)` for each query term (`O(sum(df))` instead of `O(|Docs| · |Q|)`).
     - Replace `BTreeMap<String, BTreeMap<String, usize>>` JSON serialization (outside legacy parity tests) with compact JSON or integer doc-IDs (`doc_ids: Vec<String>`, `postings: HashMap<String, Vec<(u32, u32)>>`, optionally Zstd-compressed) — shrinking `search_index.json` by **5×–10×** and parsing **10×** faster.

2. **Eliminate Retrieval Redundancy & Defer Trimming (`crates/chat/src/retrieve.rs`, `score.rs`, `cross.rs`):**
   - **Fix `retrieve.rs:229` + `score.rs:172`:** Compute numeric scores (BM25 + title hits + bonuses) for candidate chunks FIRST without calling `trim_chunk_content` or cloning `chunk.content`. Sort, apply the `floor = max(1.0, top.score * 0.5)` filter, truncate to `top_n`, and **only then** run `trim_chunk_content` on the `<= top_n` winners!
   - **Fix `cross.rs:47-148`:**
     - Precompute and store `content_fingerprint` in `map.yaml` / `integrity.json` once at ingest/index time (never re-hashing every chunk of every book on every search query!).
     - Build a `checksum -> canonical_name` index **once** per `cross_document` call instead of calling `canonical_name()` (`O(N²)`) inside the loop.
     - Make `Retriever` thread-safe (`Arc<RwLock<...>>` / `DashMap`) and store it in `AppState` (`ui/src/state.rs`) keyed on entry fingerprint/mtime rather than creating and discarding a brand new `Retriever` on every `/api/search` (`ui/src/search.rs:54`).

3. **Maximizing Chat & Retrieval Accuracy (`docs/Objectives.md` "Needle in a Haystack"):**
   - **BM25F (Field-Weighted Scoring):** Weight matches in `# Title` (`3.0×`), `## Subheadings` (`2.0×`), and `![Caption]` (`1.8×`) explicitly inside `search` rather than mixing raw body hits with flat `+2.0` post-hoc title bonuses, plus lightweight Porter/Snowball stemming alongside exact-token matching (exact match boosted `1.5×`, stem match `1.0×`).
   - **Enable the Waiting Hybrid Semantic Lane (`retrieve.rs:72` + `score.rs:39`):** Embed chunks once at ingest using an in-process ONNX embedding model via `ort` (e.g., `bge-small-en-v1.5` or `multilingual-e5-small`, stored as compact `f16` vectors in `data/archive/<entry>/embeddings.bin`), score top candidates by SIMD dot-product, and fuse with BM25F via `reciprocal_rank_fusion` (`RRF_K = 60`). Solves synonym/conceptual queries where exact lexical overlap is zero.
   - **Fix Summary Prompt Bloat & Adaptive Evidence Routing (`crates/chat/src/answer.rs`):**
     - Strip the `4×–5×` duplicated page-range labels per chapter in `prepare_summary_payload` (`answer.rs:285-296`) into a single concise schema (`[Section 3 | PDF pp. 12-15 | Printed pp. 7-10 | File: 00003_....md]`), cutting summary prompt overhead by ~40% and improving model recall over long books.
     - Route specific factual / numeric / proper-noun queries directly to **Hybrid Chunk Retrieval** (`raw` paragraphs + adjacent figure captions) instead of forcing every non-`"verbatim"` query through lossy `summary.json` (`answer.rs` today only uses raw chunks when `requires_raw_evidence` matches or summaries are missing!). Keep `summary` lane for global/synthesis questions.

---

### 3.5 Archive Storage & Integrity (`crates/archive`)

1. **Decouple Heavy Originals from Hot Metadata/Chunks:**
   - **Current waste:** `archive::resolve` (`data/archive/src/lib.rs:144`) decompresses the entire `payload.lzma` tar (including a 100–400 MB `original.pdf`) into RAM just to read `chunks_adoc/` or `verify_checksum`.
   - **Fix:**
     - Keep hot query artifacts (`cksum`, `map.yaml`, `chunks_adoc/*.md`, `summaries/`, `search_index`) directly readable (or in a seekable archive / SQLite bundle per book) while storing only `original.pdf` (if compressed) in its own separate compressed blob (`original.pdf.zst` or `original.pdf.lzma`) — **note:** compressed PDFs and PNGs rarely compress further under LZMA anyway (`< 2-5%` savings for massive CPU/RAM cost); Zstd level 3 gives `10×` faster decompression for text/XML/uncompressed streams.
     - Switch `writer::core_files` (`writer.rs:134`) from loading all files into `Vec<(String, Vec<u8>)>` in RAM to streaming `Sha256` with a 64 KB buffer.

---

### 3.6 Web UI Backend & Frontend (`ui/src/`, `ui/frontend/`)

1. **Async-Safe, Cached `/api/library` & Compressed Entry Support (`ui/src/library.rs`):**
   - Wrap directory scans and file reads in `tokio::task::spawn_blocking`, cache the parsed library summary/chunk-count table in `AppState` invalidated by `data/archive/` directory mtime, and read via `archive::ArchiveEntry` (or `map.yaml` + metadata) so compressed (`payload.lzma`) entries show real chunk counts and open properly instead of returning `404`.
2. **Atomic, Non-Blocking Persistence (`ui/src/conversations.rs`, `notes.rs`):**
   - Never hold `state.store.lock().await` across disk I/O (`save_store`). Serialize the snapshot under lock, drop the lock, and write to `data/conversations.json.tmp` -> `fs::rename` atomically so crashes never corrupt user history.
3. **O(1) Dictionary Lookup Index (`00313` — 125.7 MiB OALD JSON):**
   - Never parse or hold the full `125.7 MiB` `Oxford Advanced Learners Dictionary.json` as `serde_json::Value` in RAM (`~500+ MB` heap bloat!).
   - Build a tiny one-time sidecar index (`oald.idx` + `oald.entries.bin` or SQLite table with normalized lowercase headword + inflection aliases -> byte `(offset, length)` into JSON/binary payload). Memory drops from `~500 MB` to `< 8 MB` and double-click definition popups answer in **`< 1 ms`**.
4. **Frontend Rendering Efficiency (`ui/frontend/`):**
   - For large documents (`DOCUMENT_TEXT_BUDGET` or multi-page review `00298`), virtualize long chunk/message lists and parse Markdown/KaTeX (`00299`) lazily per visible message block so opening a 60 KB book or a long chat thread never stalls Svelte reactivity.

---

## 4. Recommended Implementation Order (Highest ROI First)

1. **Quick Wins (1–2 days, massive immediate speedup & stability, zero risk):**
   - Wire `checkpoint_dir` in `ingest.rs:358` & `summarise.rs:54`; reuse HTTP client in `crates/llm`; fix `close_hyphens` `OnceLock<Regex>`; replace `O(N)` `terms.rs` + `difflib.rs` dictionary scan with `HashSet` + length buckets; stream `Sha256` in `ingest.rs` & `writer.rs`; move `trim_chunk_content` after `top_n` in `retrieve.rs`; switch `search::Index::rank` to posting-list iteration.
2. **Concurrency & Caching Layer (2–3 days):**
   - Share thread-safe `Retriever` cache + library metadata cache in `ui/src/state.rs`; cache `content_fingerprint` in `map.yaml` / `integrity.json`; decouple CPU batch workers from single-slot LLM queue (`batch.rs`); add SSE idle-token watchdog in `crates/llm`.
3. **Single-Pass Extraction & 2D Geometry Pipeline (from Document 1):**
   - Unify `read.rs` + `dropcaps.rs` + `plates.rs` into one Pdfium pass + parallel PNG encoding + typed `PageGeometry` IR (eliminating residue permanently AND cutting extraction wall time).
4. **Accuracy Multipliers (`00291`, `00296`, `00313`):**
   - Slim summary prompt metadata & route factual queries to hybrid retrieval; add BM25F + lightweight ONNX semantic embeddings (`ort` + RRF); build `< 1 ms` indexed lookup for the 125.7 MiB OALD dictionary; run automated whole-library accuracy & latency benchmarks across all stress books in `data/input/`.
