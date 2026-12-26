//! `--chunk FILE` (task 00244, Phase 6 tail): `_python_scripts/chunking/toc_chunker.py <file>`.
//!
//! The standalone chunking command: one document through the structure pass, its `map.yaml` and
//! its chunk files into a directory, and the counts on the console. Nothing is archived, no
//! index is built and no summary is written — this is the command that reads a document and
//! publishes it nowhere. Task `00246` decided the command is **not retired**, so `README.md`'s
//! `chunk <file>` keeps its meaning and `_python_scripts/crunche.sh chunk` keeps its name; what changed
//! is who runs it.
//!
//! **The structure pass is the pipeline's, not the script's.** `toc_chunker.py` carries its own
//! outline parsing — `_get_outline_v2`, `_parse_outlines_list`, `_parse_outline_list`,
//! `_get_outline_from_text`, `calibrate_page_numbers`, `_detect_headings_in_text` — beside the
//! pipeline's own, and two parsers over the same book is the disagreement `00246` was filed over.
//! (The service that used to sit behind this command left the production pipeline under task
//! `00282`; the script it is measured against keeps its own parsing.) This command chains
//! [`ExtractionClient`] → [`chunk::structure_for`] / [`chunk::chunks_for`] /
//! [`chunk::map::emit_document`], the same three calls `commands/ingest.rs` makes, and the two
//! passes are measured against each other in `tests/chunk_parity.rs` rather than reconciled
//! here. `crates/cli` also has `chunk` in scope as this command's module, so every path below
//! that names the crate spells it `chunk::` from an import rather than from this module.
//!
//! **What the console keeps, and what it cannot.** The banner, the three step lines and their
//! counts, the `Saved:` lines, the `Summary` block and the chunk list are reproduced as printed,
//! because the scripts and the README read them. Three numbers are *not* the same measurement
//! under the new pass, and the differences are stated rather than smoothed:
//!
//! - `  Outline entries:` was `len(analysis['outline'])` — the script's **top-level** outline
//!   list, with nested children sitting inside each entry. Here it is the extraction contract's
//!   flat entry count, which is every outline destination the service found.
//! - `  Map entries:` and `  Chunks created:` come from the pipeline's pass. Its outline leg
//!   groups entries landing on one physical page into a single chunk and names the group after
//!   its first entry; the script's makes one entry per outline item, so a book with several
//!   destinations on one page counts differently on each side.
//! - Chunk **names** differ by construction: the script numbers a chunk by its own start page
//!   (`chunk_{start:03d}_…`), the pipeline by its position (`chunk_{index:03}_…`, from
//!   `DataCruncher.chunk_document`). The names are the pipeline's, because that is what the
//!   archive's own names are and a re-chunked book should not rename its chapters.
//!
//! **A source the script cannot read, this can.** The script warns on a non-`.pdf` suffix and
//! then runs `fitz.open` anyway, which raises on an EPUB. The extraction service reads EPUB,
//! DOCX, TXT and HTML as *sectioned* sources, so `--chunk book.epub` produces chunks here and
//! a traceback there. The warning line is kept for the PDF-shaped case.
//!
//! **`analysis.json`** is the script's own artefact — its analysis dict, written into the output
//! directory. The dict carries five keys and **three** of them have an equivalent in the pipeline's
//! pass, so the file is written with what exists: `document`, `total_pages` and `outline` (as the
//! contract's `[level, title, page]` triples). The other two are handled as follows.
//! `page_headings` is written as an **empty object**: the script's per-page uppercase/numbered
//! heuristics have no counterpart here, and the key stays so a reader meets a visible absence
//! rather than a missing one. `page_texts` — every page's text, all of it — is **omitted**: the
//! chunks already carry that text, and a 541-page book's copy is megabytes beside a map that is
//! meant to be read.
//!
//! **`--verbose`** keeps the `  [DEBUG] ` prefix and the shape of `TOCChunker.log`'s lines. The
//! script's debug lines describe its own parsers (which TOC page was found, how the page numbers
//! were calibrated); these describe the pass that now runs.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use chunk::map::{self, MapEntry};
use chunk::{chunks_for_with_survivors, structure_for, fallback_target};
use crate::{titles, topics};
use extract::client::ExtractionClient;

/// `--chunk FILE`: chunk one document into `--output`, printing what the script printed.
/// Returns the script's exit code: `1` when the file is missing or the extraction failed, `0`
/// otherwise — `main()` returns rather than raising once the run starts.
pub fn run(source: &Path, output: Option<&Path>, verbose: bool, project_dir: &Path, ocr: Option<bool>) -> Result<i32> {
    // `main()`'s order, kept: the missing-file check first, then the suffix warning, then the
    // banner. A non-`.pdf` file is warned about and processed, never refused.
    if !source.exists() {
        println!("ERROR: File not found: {}", source.display());
        return Ok(1);
    }
    let name = source.file_name().map_or(String::new(), |file| file.to_string_lossy().into_owned());
    if !is_pdf(source) {
        println!("WARNING: File may not be a PDF: {name}");
    }

    println!("\n{}", "=".repeat(60));
    println!("TOC-Aware Chunker");
    println!("{}", "=".repeat(60));
    println!("  Document: {name}");

    // Step 1: the structure pass, through the extraction engine. The engine is Rust end to end
    // (task `00282`), so a failure here is the engine's own and is reported and named as such —
    // including an unbound Pdfium, whose message names `DATA_CRUNCHER_PDFIUM`.
    println!("  Step 1: Analyzing document structure...");
    let (extraction, facts) = match ExtractionClient::new(service_root(project_dir)).with_ocr(ocr).extract_document(source) {
        Ok(extract::Document::Ok { extraction, map, .. }) => (extraction, map),
        Ok(extract::Document::Error { stage, error, .. }) => {
            println!("ERROR: {stage}: {error}");
            return Ok(1);
        }
        Err(error) => {
            println!("ERROR: {error}");
            return Ok(1);
        }
    };
    println!("  Total pages: {}", extraction.page_count);
    println!("  Outline entries: {}", extraction.outline.len());
    log(
        verbose,
        format!(
            "extraction: {}, {} page(s), {} outline entry(s)",
            extraction.format,
            extraction.page_count,
            extraction.outline.len()
        ),
    );

    // Step 2: the map, over the same structure records the ingest driver builds.
    println!("  Step 2: Building map.yaml...");
    // `DATA_CRUNCHER_PDF_FALLBACK_CHARS` is read once, here, so the map and the chunks group on
    // the same budget — `commands/batch.rs` reads it the same way for an ingest run.
    let override_chars = std::env::var("DATA_CRUNCHER_PDF_FALLBACK_CHARS").ok().and_then(|value| value.trim().parse().ok());
    let target = fallback_target(override_chars);
    if extraction.paged && extraction.outline.is_empty() {
        log(verbose, format!("no outline; the fallback leg groups pages toward {target} characters"));
    }
    // `00278` — the names the pipeline gives groups it invented, asked for once so the map and the
    // chunks carry the same ones. Empty unless `DATA_CRUNCHER_GENERATE_TITLES` is on and an endpoint
    // answers, so a run without either is the run it was before.
    let titles = titles::generate(&structure_for(&extraction, target, &[]), &extraction.pages);
    // `00288` — the topics of the paragraphs the scan located, one list per entry, asked for on the same
    // structure the chunks are cut from. Empty unless the route names every paragraph and the flag is on,
    // so a book that marks its own topics takes the book's headings and this leg stays out of the way.
    let topics = topics::per_entry(&extraction, &structure_for(&extraction, target, &titles));

    // `00287` — the plate catalogue, so the markdown this command writes cites the figures it also writes.
    let catalogue = crate::figures::catalogue(source, extraction.paged);
    let (plates, traveling) = crate::figures::counted(&catalogue);

    // Step 3: the chunks, one per structure entry — or one per section on a sectioned source. **Built before
    // the map records**, and the reason is `title_shape`: the pass settles a chunk's `# ` line, its title and
    // its file name together, and `map.yaml`'s title came off the *same* structure entry. Building the chunks
    // first is what lets the records carry the settled name instead of the entry's. **The console order is
    // unchanged** — every line below prints where it printed before, which is what the parity jobs compare.
    let plates_for_chunks = crate::figures::plates_of(&catalogue);
    let (chunks, survivors) = chunks_for_with_survivors(&extraction, target, &titles, plates_for_chunks, &topics);
    // **The derived copy** (task `00336`, leg C): the same blocks read through `Form::Markdown`, so the
    // canonical edition can be AsciiDoc and the chat, the index and the app keep reading markdown. Built from
    // the same arguments and the same structure pass, so the two copies carry one title per entry.
    let derived = chunk::llm::derive(&extraction, target, &titles, plates_for_chunks, &topics);
    let mut records = map_records(&extraction, target, &titles);

    // **One map record per chunk** (task `00336`, leg 1). A carried tail merges two structure entries into one
    // passage, so the records would outcount the chunks: measured on the reference book, **357** records against
    // **356** chunks, and `archive::validity::entry_valid` requires the two counts to be equal, so
    // `--verify-archive` reported the entry **incomplete or corrupt** over nothing wrong with it. The records are
    // dropped at the merged indices **before** the title copy below, because that copy pairs the two positionally
    // and a record left in place would take the next chunk's title.
    //
    // **The rule lives in [`chunk::merge::keep_survivors`] and not here**, because this was the one route that had
    // it: `commands/ingest.rs` and `commands/run.rs` publish entries too and both took the survivors' indices and
    // threw them away, which published *Sacred Geometry ()* with **15** records against **14** chunk files.
    records = chunk::merge::keep_survivors(records, &chunks, &survivors);

    // **One name on one chunk.** Measured: leaving the records off the chunks put `00075` under
    // `# Mass and Force` and `title: MASS AND FORCE`, so `title-all-caps` still read **13** of **363** after
    // the pass had taken the chunk-side figure to **0**. The reader reads both artefacts, so both carry one
    // name. A chunk the rules do not reach keeps `normalize_title(&entry.title)`, the same value the record
    // had, so the entries block moves only where the pass fired.
    for (record, chunk) in records.iter_mut().zip(&chunks) {
        record.title = chunk.title.clone();
    }

    // **How many markdown files each chapter carries** (task `00339`, the reader, 2026-12-18: *"how many chunk
    // files in markdown (topics) belong to a single chapter? … the LLM needs to be aware of the chapter boundary"*).
    //
    // **The canonical copy is the pairing, and not the derived one**, and that is the whole reason this is safe:
    // `chunks_for` writes **one file per structure entry**, so `records[position]` and `chunks[position]` are the
    // same chapter, while the derived copy has been subdivided and its positions no longer line up with anything.
    // `topics_of` reads the canonical chapter's own heading lines, so the count in the record is the count of files
    // the same reading produced — `00339`'s own gate, *"every topic chunk's page range is a sub-range of its
    // chapter's."*
    // **Every record answers the question, and a chapter of one topic answers `1`** — the first version left a
    // single-topic chapter silent, which read as *no information* where the truth is *one file*. Measured on the
    // reference book that left **3** of **34** records with nothing to say, all of them front matter.
    //
    // **The sum runs one past the file count until the front matter is one entry** (`00339` step 3, round 7 of the
    // plan): `llm.rs::compact` folds the front matter's own files into one, so the recorded topics are **1287**
    // against **1286** files written. That gap is the merge and not a miscount, and it closes when the front
    // matter becomes one record.
    for (record, chapter) in records.iter_mut().zip(&chunks) {
        record.topics = Some(chunk::topics::topics_of(chapter, &extraction.pages));
    }

    // **The book's own vocabulary, taken once over the whole book** (task `00339`, step 4, the reader,
    // 2026-12-18: *"unique tags will be extracted from these topics … and included either in the yaml file or some
    // other place whatever suits better. This way the yaml will have the chunk representing which page ranges, which
    // topics, and which tags."*). [`crate::vocabulary`] is the one place all three routes take it from, so the two
    // `map.yaml` a book can be published through cannot answer differently about the same book.
    let tags = crate::vocabulary::over(&extraction);
    let mut facts = facts;
    let named = crate::vocabulary::carry(&tags, &mut records, &mut facts);

    println!("  Map entries: {}", records.len());
    if !tags.is_empty() {
        println!("  Tags: {} in the book's vocabulary, {} named across the records", tags.len(), named);
    }
    if !titles.is_empty() {
        println!("  Generated titles: {}", titles.len());
    }
    if plates > 0 {
        println!("  Figures: {} plate(s), {} traveling", plates, traveling);
    }

    let map_yaml = chunk::map::emit_document(&name, &records, &facts);

    println!("  Step 3: Extracting chunks...");
    println!("  Chunks created: {}", chunks.len());
    log(verbose, format!("map entries: {}; chunks: {}", records.len(), chunks.len()));

    // `00283` — the shape check, run per chunk before anything is written. The structural kinds fire
    // **zero times over 4 166 published chunks**, so this prints nothing on a book the pipeline already
    // wrote correctly and the console — which `ingest_parity` compares line for line — is unchanged.
    let out_of_shape = chunk::shape::stopped(&chunks);
    for (chunk_name, kinds) in &out_of_shape {
        println!("  ! {}: {}", chunk_name, kinds.join(", "));
    }
    log(verbose, format!("chunks out of shape: {}", out_of_shape.len()));

    if let Some(output) = output {
        publish(output, &name, &map_yaml, &chunks, &derived, &extraction, &crate::figures::artefacts(&catalogue))
            .with_context(|| format!("writing into {}", output.display()))?;
    }

    // The summary block, and the chunk list when there is one.
    println!("\n{}", "=".repeat(60));
    println!("Summary");
    println!("{}", "=".repeat(60));
    println!("  Pages: {}", extraction.page_count);
    println!("  Outline entries: {}", extraction.outline.len());
    println!("  Map entries: {}", records.len());
    println!("  Chunks: {}", chunks.len());
    if !chunks.is_empty() {
        println!("\n  Chunk list:");
        for chunk in &chunks {
            // `print(f"    {name} (pp. {start}-{end})")` — `None` prints as `None` on both sides.
            println!(
                "    {} (pp. {}-{})",
                chunk.name,
                label(chunk.start_page),
                label(chunk.end_page)
            );
        }
    }
    Ok(0)
}

/// The `map.yaml` entries: the paged leg's structure records, or a sectioned source's sections.
///
/// Printed page labels are left empty, unlike the ingest driver's: the script's own map records
/// `title`, `level`, `start_page`, `end_page` and `page_range` and nothing else, so this command
/// carries no printed numbering — and measured over the library, 70 of 4 167 entries have one at
/// all.
///
/// `target` is the same fallback budget the chunker takes, so the map and the chunks group on one
/// number: the two calls are separate and the budget is read once, in `run`.
fn map_records(extraction: &extract::Extraction, target: usize, titles: &[String]) -> Vec<MapEntry> {
    if extraction.paged {
        // `00280` step 4 — the per-chunk confidence, the **weakest page** in each entry's range, on the
        // same reading the ingest path takes. The key is emitted only when present, so a book with no
        // page facts gets an entries block that does not move.
        let page_facts = extract::engine::map::facts(&extraction.pages);
        return structure_for(extraction, target, titles)
            .iter()
            .map(|entry| {
                // `00288` — the second page number, **read off the pages** rather than defaulted. Every
                // captured book carried `PrintedPages::default()` because the PDF's own page labels are
                // empty on all 4 094 of them; `engine::folios` reads the printed folio instead, 330 of 365
                // pages on the reference book.
                // **The text layer is measured here and not assumed** (`engine::layer`): the flag the map records was
                // `true` on every page of a book with no text layer, measured on the nine-page scan built 2026-12-21.
                MapEntry::from_structure(
                    entry,
                    map::printed_over(&extraction.pages, entry.start_page, entry.end_page),
                    extract::engine::confidence::over(&page_facts, entry.start_page, entry.end_page),
                )
                .with_raw_text(extract::engine::layer::over(&page_facts, entry.start_page, entry.end_page))
            })
            .collect();
    }
    extraction
        .sections
        .iter()
        .map(|section| MapEntry::from_section(section, Some(section.source_locations.clone())))
        .collect()
}

/// **A directory carries the chapters this book has now and not the ones it had.**
///
/// Measured on the carried entry after a re-derivation: `chunks_adoc/` held **32** files against **31** chapters, the extra
/// one being `00020_MatterSTRUCTURE OF MAT TER.adoc` — a name the structure leg no longer answers, left beside the file
/// that replaced it because a write over a *different* name never removes the file it replaced. The assembled book
/// then carried a chapter the map does not have, which is the mangled name printed back at the reader.
///
/// The same discipline [`super::recut`] already takes of the same two directories, and it is files and nothing else:
/// the output directory is a caller's, so `figures/` and anything else beside it is left alone.
fn clear(directory: &Path) -> Result<()> {
    for stale in std::fs::read_dir(directory).with_context(|| format!("reading {}", directory.display()))? {
        let stale = stale.with_context(|| format!("reading {}", directory.display()))?;

        if stale.path().is_file() {
            std::fs::remove_file(stale.path()).with_context(|| format!("removing {}", stale.path().display()))?;
        }
    }

    Ok(())
}

/// Write the three artefacts, in the script's order, printing one `Saved:` line per artefact.
///
/// `analysis.json` is written whether `--verbose` was passed or not: the script's
/// `print(f"  Saved analysis to …")` sits inside the `--output` branch and not under a verbose
/// check, so an unconditional line is what a caller sees.
fn publish(
    output: &Path,
    name: &str,
    map_yaml: &str,
    chunks: &[chunk::Chunk],
    derived: &[chunk::Chunk],
    extraction: &extract::Extraction,
    figures: &[(String, Vec<u8>)],
) -> Result<()> {
    std::fs::create_dir_all(output).with_context(|| format!("creating {}", output.display()))?;

    let map_path = output.join("map.yaml");
    std::fs::write(&map_path, map_yaml).with_context(|| format!("writing {}", map_path.display()))?;
    println!("  Saved: {}", map_path.display());

    let chunks_dir = output.join("chunks_adoc");
    std::fs::create_dir_all(&chunks_dir).with_context(|| format!("creating {}", chunks_dir.display()))?;
    clear(&chunks_dir)?;
    for chunk in chunks {
        // **Every file ends on a newline** (task `00339`, round 11) — measured over the carried entry: **31 of 31**
        // canonical files ended without one, because `sentences::cut` trims the text it cuts.
        std::fs::write(chunks_dir.join(&chunk.name), chunk::syntax::terminated(&chunk.content))
            .with_context(|| format!("writing {}", chunk.name))?;
    }
    println!("  Saved {} chunks to {}", chunks.len(), chunks_dir.display());

    // **`chunks_md/` beside `chunks_adoc/`** — the derived copy, the reader's decision 1: `chunks_adoc/*.adoc` is the reader's
    // own view and `chunks_md/*.md` is what the chat, the index and the app read.
    let derived_dir = output.join("chunks_md");
    std::fs::create_dir_all(&derived_dir).with_context(|| format!("creating {}", derived_dir.display()))?;
    clear(&derived_dir)?;
    for chunk in derived {
        std::fs::write(derived_dir.join(&chunk.name), chunk::syntax::terminated(&chunk.content))
            .with_context(|| format!("writing {}", chunk.name))?;
    }
    println!("  Saved {} derived chunks to {}", derived.len(), derived_dir.display());

    // `00287` — the figures beside the chunks that cite them, so a cited path resolves on disk and not
    // only in the markdown. The same rule the archive entry follows.
    if !figures.is_empty() {
        let figures_dir = output.join("figures");
        std::fs::create_dir_all(&figures_dir).with_context(|| format!("creating {}", figures_dir.display()))?;
        for (figure, bytes) in figures {
            std::fs::write(figures_dir.join(figure), bytes).with_context(|| format!("writing {}", figure))?;
        }
        println!("  Saved {} figures to {}", figures.len(), figures_dir.display());
    }

    let analysis_path = output.join("analysis.json");
    let payload = serde_json::to_vec_pretty(&analysis(extraction, name))
        .context("serialising the analysis")?;
    std::fs::write(&analysis_path, payload).with_context(|| format!("writing {}", analysis_path.display()))?;
    println!("  Saved analysis to {}", analysis_path.display());
    Ok(())
}

/// The `analysis.json` this command can write. See the module header for which keys the
/// pipeline's pass has an equivalent for and which it does not.
pub(crate) fn analysis(extraction: &extract::Extraction, name: &str) -> serde_json::Value {
    serde_json::json!({
        "document": name,
        "total_pages": extraction.page_count,
        // **The document's own language, over every page** (`00361`, the reader's criterion: a
        // minority of foreign words never decides it). Written where the script carries a language and
        // **omitted where it does not**, so an unread document carries no key rather than a guessed one.
        "language": language_of(extraction),
        "outline": extraction.outline,
        // Kept, and empty: the script's per-page heading heuristics have no counterpart here.
        "page_headings": {},
    })
}

/// The language tag the entry carries, or `null` where the document's letters name none.
fn language_of(extraction: &extract::Extraction) -> Option<&'static str> {
    match extract::language_of(&extraction.pages) {
        // On this tree the Latin books are English: the dictionary the spelling leg reads and the OCR
        // pack the reading leg routes. The naming is the tree's and is recorded in `00361`.
        extract::Language::Latin => Some("en"),
        extract::Language::Other => None,
        extract::Language::Unread => None,
    }
}

/// `TOCChunker.log`'s console half: the same `  [DEBUG] ` prefix, under `--verbose`.
fn log(verbose: bool, message: String) {
    if verbose {
        println!("  [DEBUG] {message}");
    }
}

/// `pdf_path.suffix.lower() != ".pdf"` — case-insensitive, as the script's `.lower()` is.
fn is_pdf(source: &Path) -> bool {
    source
        .extension()
        .is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("pdf"))
}

/// A page number in the chunk list, printed the way Python prints `None`.
fn label(page: Option<u32>) -> String {
    page.map_or_else(|| "None".to_string(), |page| page.to_string())
}

/// The project root the extraction service is reached through, the way `commands/ingest.rs`
/// resolves it: the project directory when it carries the service, otherwise the tree the binary
/// was built from. `CARGO_MANIFEST_DIR` is the crate's own directory, so the tree is two levels
/// up from it.
fn service_root(project_dir: &Path) -> PathBuf {
    let candidate = project_dir.join("_python_scripts/extract_service.py");
    if candidate.is_file() {
        return project_dir.to_path_buf();
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_suffix_check_is_the_scripts_case_insensitive_one() {
        assert!(is_pdf(Path::new("book.pdf")));
        assert!(is_pdf(Path::new("book.Pdf")), "the archive's own originals are capitalised");
        assert!(!is_pdf(Path::new("book.epub")));
        assert!(!is_pdf(Path::new("noextension")), "a file with no suffix is not a PDF");
    }

    #[test]
    fn a_missing_page_number_prints_as_none_in_the_chunk_list() {
        assert_eq!(label(Some(7)), "7");
        assert_eq!(label(None), "None");
    }

    #[test]
    fn the_analysis_carries_the_facts_the_pass_has_and_no_page_texts() {
        let extraction = extract::Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 2,
            pages: vec![extract::PageText { baseline_columns: false, n: 1, text: "text".to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }],
            outline: vec![extract::OutlineEntry { level: 1, title: "Chapter One".to_string(), page: 0 }],
            sections: Vec::new(),
        };
        let value = analysis(&extraction, "book.pdf");
        assert_eq!(value["document"], serde_json::json!("book.pdf"));
        assert_eq!(value["total_pages"], serde_json::json!(2));
        // **The document's own language** (`00361`), read off the pages' letters: `text` is Latin, so
        // the entry carries `en`. A document whose letters name no language carries `null` and not a guess.
        assert_eq!(value["language"], serde_json::json!("en"));
        // The outline stays the contract's array-of-triples shape, not an object per entry.
        assert_eq!(value["outline"], serde_json::json!([[1, "Chapter One", 0]]));
        assert_eq!(value["page_headings"], serde_json::json!({}), "the heuristics have no equivalent");
        assert!(value.get("page_texts").is_none(), "the whole book's text is not copied beside the chunks");
    }

    /// The service root is resolved from the manifest when the project directory has no service,
    /// which is what a run from a scratch directory gets.
    #[test]
    fn a_project_directory_without_the_service_falls_back_to_the_source_tree() {
        let root = service_root(Path::new("/no/such/project"));
        assert!(root.join("_python_scripts/extract_service.py").is_file(), "{}", root.display());
    }
}