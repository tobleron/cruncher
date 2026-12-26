//! The ingest driver (task 00244, Phase 7): one document through the whole pipeline.
//!
//! `DataCruncher.process_document` from `_python_scripts/processing/crunch.py`, stage for stage and
//! line for line — checksum, cache check, extraction, structure, chunking, the archive entry,
//! the search index, the output export — with the same console output, because the scripts,
//! the tests and the README read that output.
//!
//! **Where the Python seam sat, and where it sits now.** Extraction is the only stage the service
//! ever answered (`_python_scripts/extract_service.py`, through `crates/extract`), and task `00282`
//! took it out of the production pipeline: the reader, 2026-12-15 — *"it will no longer be in the
//! production pipeline for the cruncher app."* **The whole run is Rust now**, and the PDF leg needs
//! the Pdfium library bound in `DATA_CRUNCHER_PDFIUM` — a machine with nothing bound stops and names
//! that variable rather than answering through the reference. The service keeps its standing as the
//! parity reference, reached by `DATA_CRUNCHER_EXTRACTION_ENGINE=python`. The measurement is in
//! `crates/cli/tests/ingest_parity.rs`: the same chunks byte for byte, the same index in the
//! same values, the same map values, and the same stdout.
//!
//! **Two shapes that are not the obvious ones.**
//!
//! - The entry is written into `project/.tmp/` and *renamed* into `data/archive/`, the way
//!   `process_document` commits from a temp directory: a failed run leaves no half-published
//!   entry, and a re-process supersedes the previous one rather than colliding with it.
//! - `search_index.json` is written sorted — the shape `--build-index` writes and the Python
//!   ingest path did not (insertion order). The values are identical and the parity test
//!   classifies the key order rather than hiding it; one `--build-index` run leaves the whole
//!   library in this shape.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};

use archive::writer::{self, Entry};
use chunk::map::{self, MapEntry, PrintedPages};
use chunk::{chunks_for_with_survivors, structure_for, DEFAULT_FALLBACK_CHARS};
use extract::client::ExtractionClient;
use extract::{Document, Extraction};

use crate::commands::superseded;
use crate::progress;

/// The suffixes the pipeline accepts, in the order the message lists them.
const SUPPORTED: [&str; 5] = [".pdf", ".docx", ".txt", ".html", ".epub"];

/// What a run was asked to do with one document.
#[derive(Debug, Clone)]
pub struct Request<'a> {
    pub source: &'a Path,
    pub project_dir: &'a Path,
    /// `--summarize` (default on). Deferred until Pass 1 when `--polished` is set.
    pub summarize: bool,
    pub force: bool,
    pub compress: bool,
    /// `DATA_CRUNCHER_PDF_FALLBACK_CHARS`, when the environment sets one.
    pub fallback_chars: Option<usize>,
    pub summarize_timeout: Option<i64>,
    /// `--ocr` / `--no-ocr` (default off): whether the extraction may run Tesseract. Only the
    /// Rust engine reads it — the Python service takes the flag itself.
    pub ocr: Option<bool>,
}

/// What a run produced. `status` is the pipeline's own word for it: `processed`, `cached`,
/// `summarize_failed` or `error` — the four `process_document` returns and a caller branches on.
///
/// `summarize_failed` is the fourth: an entry committed with usable chunks and no summaries
/// (task `0217`). The batch counts it as a failure and the single-file run exits 1 on it.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub status: String,
    pub archive: Option<PathBuf>,
    /// The two fields a caller outside this crate reads: the digest the archive is keyed by and
    /// how many chunks the entry carries. Nothing on the CLI path consumes them yet, and the
    /// web app's job board is the caller that will (`ui/src/jobs.rs`, still on Python).
    #[allow(dead_code)]
    pub checksum: String,
    #[allow(dead_code)]
    pub chunks: usize,
    pub message: Option<String>,
}

/// Run the whole pipeline over one document, printing what `process_document` prints.
pub fn document(request: &Request) -> Result<Outcome> {
    let source = request.source;
    let name = source.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let archive_dir = request.project_dir.join("data").join("archive");

    println!("\n{}", "=".repeat(60));
    println!("Processing: {name}");
    println!("{}", "=".repeat(60));

    progress::stage(0.01, "Checking source", &name);
    let original = std::fs::read(source).with_context(|| format!("reading {name}"))?;
    let checksum = writer::checksum_of(&original);
    println!("  SHA-256: {}...", short_digest(&checksum));

    // Step 2: the cache. A matching entry that fails the validity check is reported and
    // rebuilt, not silently reused.
    if !request.force {
        if let Some(entry) = cached_entry(&archive_dir, &checksum) {
            println!("  ✓ Document already archived at: {}", entry.display());
            println!("  Skipping processing. Use --force to re-process.");
            return Ok(Outcome { status: "cached".into(), archive: Some(entry), checksum, chunks: 0, message: None });
        }
    }

    // Step 3: the file type.
    let extension = suffix_of(source);
    if !SUPPORTED.contains(&extension.as_str()) {
        println!("  ✗ Unsupported file type: {extension}");
        println!("  Supported: {}", SUPPORTED.join(", "));
        return Ok(outcome("error", checksum, 0, Some(format!("Unsupported file type: {extension}"))));
    }

    // Step 4: extraction — the one stage still behind the Python seam. The answer carries
    // the extraction and the `map.yaml` facts beside it (contract version 3).
    progress::stage(0.03, "Extracting structure", &name);
    println!("  Extracting table of contents...");
    let (extraction, facts) = match ExtractionClient::new(service_root(request.project_dir))
        .with_ocr(request.ocr)
        .extract_document(source) {
        Ok(Document::Ok { extraction, map, .. }) => (extraction, map),
        Ok(Document::Error { stage, error, .. }) => {
            println!("  ✗ Text extraction failed: {stage}: {error}");
            return Ok(outcome("error", checksum, 0, Some(error)));
        }
        Err(error) => {
            println!("  ✗ Text extraction failed: {error}");
            return Ok(outcome("error", checksum, 0, Some(error.to_string())));
        }
    };
    report_structure(&extraction);

    // Step 5: the map. The entries are this crate's structure pass; the surrounding blocks are the
    // facts the extraction engine supplied (task `00282` — the engine is Rust, not the service).
    println!("  Creating map.yaml...");
    let target = chunk::fallback_target(request.fallback_chars);
    let printed = printed_lookup(&facts);
    // `00278` — the same generated names the `--chunk` run asks for, so an ingest run and a
    // chunking run name a group the same way.
    let titles = crate::titles::generate(&structure_for(&extraction, target, &[]), &extraction.pages);
    // `00288` — the same topics the `--chunk` run asks for, on the same structure, so an ingest run and a
    // chunking run mark a paragraph the same way.
    let topics = crate::topics::per_entry(&extraction, &structure_for(&extraction, target, &titles));
    // `00280` step 4 — the per-chunk confidence, the **weakest page** in each entry's range. The page
    // facts are the extraction's own, taken through `engine::map::facts` rather than mapped by hand.
    let page_facts = extract::engine::map::facts(&extraction.pages);
    let mut records: Vec<MapEntry> = if extraction.paged {
        structure_for(&extraction, target, &titles)
            .iter()
            .map(|entry| {
                // `00288` — the printed folio **first**, and the PDF's own page label as the fallback.
                // `engine::folios` reads the folio off the page's footer, 330 of 365 pages on the reference
                // book; `page_numbering.printed_page_map` is `FPDF_GetPageLabel`, measured **empty on all
                // 4 094 captured entries**, so it answers nothing there and only a book that carries real
                // labels is served by the second source.
                let folios = map::printed_over(&extraction.pages, entry.start_page, entry.end_page);
                MapEntry::from_structure(
                    entry,
                    PrintedPages {
                        title: printed.get(&entry.start_page).cloned(),
                        start: folios.start.or_else(|| printed.get(&entry.start_page).cloned()),
                        end: folios.end.or_else(|| printed.get(&entry.end_page).cloned()),
                    },
                    extract::engine::confidence::over(&page_facts, entry.start_page, entry.end_page),
                )
                // **The text layer is measured here and not assumed** (`engine::layer`), so the ingest route — the one
                // the archive is built through — records what the pages carry rather than that they exist.
                .with_raw_text(extract::engine::layer::over(&page_facts, entry.start_page, entry.end_page))
            })
            .collect()
    } else {
        extraction.sections.iter().map(|section| {
            MapEntry::from_section(section, Some(section.source_locations.clone()))
        }).collect()
    };
    progress::stage(0.36, "Preparing chapter chunks", &format!("{} sections detected", records.len()));

    // **The book's own vocabulary, taken once over the whole book** (task `00339`, step 4, the reader,
    // 2026-12-18: *"the yaml will have the chunk representing which page ranges, which topics, and which tags"*),
    // through [`crate::vocabulary`] — the one place all three routes take it from, so the `map.yaml` an ingest run
    // writes and the one `--chunk` writes for the same book cannot answer differently about it.
    //
    // **The records are built before the chunks exist on this route**, which is why `topics:` and `markdown_chunks`
    // stay on `--chunk` and the tags land here: a tag is read off the **pages**, and the records already carry
    // those, so no chunk is needed and nothing is reordered.
    let tags = crate::vocabulary::over(&extraction);
    let mut facts = facts;
    crate::vocabulary::carry(&tags, &mut records, &mut facts);

    // `00287` — the plate catalogue, beside the extraction the run already paid for. The walk is measured
    // (`crate::figures`): 12.2 s over 39 883 pages and 102.0 s over a dense 1 019-page volume, against the
    // OCR leg's 2.8 s a page, so it is taken in full and not filtered to the pictured pages.
    let catalogue = crate::figures::catalogue(source, extraction.paged);
    let (plates, traveling) = crate::figures::counted(&catalogue);
    if plates > 0 {
        println!("  Figures: {} plate(s), {} traveling", plates, traveling);
    }

    // Step 6: the chunks.
    println!("  Chunking document...");
    let plates_for_chunks = crate::figures::plates_of(&catalogue);
    // **The survivors come with the chunks** (task `00336`, leg 1, on this route). `chunks_for` threw the indices
    // away, so a book whose carried tail merges published a `map.yaml` outcounting its `chunks_adoc/` — measured on
    // *Sacred Geometry ()*, 18 pages under the fallback leg: **15** records against **14** chunk files, and the
    // live-library test named the entry `valid 4 of 5` because `entry_valid` requires the two counts to be equal.
    // **The console order is unchanged**: the same four lines print in the same order, and only the `map.yaml`
    // emission moves, which prints nothing.
    let (chunks, survivors) = chunks_for_with_survivors(&extraction, target, &titles, plates_for_chunks, &topics);
    // **The derived copy** (task `00336`, leg C): the same blocks in `Form::Markdown`, so the archive entry
    // carries `chunks_adoc/*.adoc` for the reader and `chunks_md/*.md` for the chat, the index and the app.
    let derived = chunk::llm::derive(&extraction, target, &titles, plates_for_chunks, &topics);
    println!("  Created {} chunks", chunks.len());

    // **One map record per chunk**, and the drop is before the emission because the emission is what writes the
    // artefact. The rule is [`chunk::merge::keep_survivors`] — the one `--chunk` had and this route did not.
    let records = chunk::merge::keep_survivors(records, &chunks, &survivors);
    let map_yaml = chunk::map::emit_document(&name, &records, &facts);

    // `00283` — the shape check, run per chunk before the entry is written. The structural kinds fire
    // **zero times over 4 166 published chunks**, so nothing prints on a correctly formed book and the
    // console `ingest_parity` compares line for line is unchanged.
    for (chunk_name, kinds) in chunk::shape::stopped(&chunks) {
        println!("  ! {}: {}", chunk_name, kinds.join(", "));
    }

    // Step 7: the entry, written into a staging directory and committed by rename.
    let entry_name = writer::entry_name(&stem_of(source), &checksum);
    let staging = match staging_dir(request.project_dir) {
        Ok(path) => path,
        Err(error) => return Ok(outcome("error", checksum, 0, Some(error.to_string()))),
    };
    progress::stage(0.82, "Writing verified archive", &format!("{} chunks", chunks.len()));
    // `00287` step 2 — the figures beside the chunks, encoded here and stored as opaque bytes by
    // `crates/archive`, which carries no image encoder.
    let figures = crate::figures::artefacts(&catalogue);
    let payload = Payload {
        original: &original,
        map_yaml: map_yaml.as_bytes(),
        canonical: &chunks,
        derived: &derived,
        figures: &figures,
    };
    let written = match write_entry(&staging, &stem_of(source), &extension, &payload) {
        Ok(path) => path,
        Err(error) => return fail(&staging, checksum, chunks.len(), error),
    };

    // The precomputed index (task 057), written inside the staging entry so a failure cannot
    // publish an entry without one.
    //
    // **The index reads the text the file carries** — the same terminated content `write_entry` writes, so the
    // two routes that build an index (`--build-index`, which reads the files on disk, and this one) agree on what
    // a chunk says rather than on what a chunk said before its file was terminated.
    let documents: Vec<(String, String)> =
        chunks.iter().map(|chunk| (chunk.name.clone(), chunk::syntax::terminated(&chunk.content))).collect();
    let index = search::build(&documents);
    if let Err(error) = search::write_index(written.join("search_index.json"), &index) {
        return fail(&staging, checksum, chunks.len(), error.into());
    }

    // `00302` — the per-page confidence line, written inside the staging entry
    // beside the index, so the integrity manifest (or the compressed payload's
    // member list) records it with the rest. Paged sources only: a sectioned
    // source's pages are not physical, the same rule as the per-chunk key's
    // absence there.
    if extraction.paged {
        let confidence = map::confidence_tsv(&page_facts);
        if let Err(error) = std::fs::write(written.join("confidence.tsv"), confidence) {
            return fail(&staging, checksum, chunks.len(), error.into());
        }
    }

    // The summaries (task 00215: one request per chapter, 300 s each, no retry) run **inside
    // the staging entry**, so a failed model call cannot leave a published entry that reads as
    // fully processed. A run where every section failed publishes nothing and still commits the
    // entry — the chunks are usable — with the status carrying the failure.
    if request.summarize {
        progress::stage(0.84, "Generating LLM summaries", &name);
    }
    let summary_failed = if request.summarize {
        match summarise(&written, &chunks, &extraction, &map_yaml, &printed, request.summarize_timeout) {
            Ok(Summaries::None) => true,
            Ok(Summaries::Published) => false,
            Err(error) => return fail(&staging, checksum, chunks.len(), error),
        }
    } else {
        false
    };

    // Compressed or covered by an integrity manifest, the way the Python pipeline decides.
    if request.compress {
        if let Err(error) = writer::compress_entry(&written, 6) {
            return fail(&staging, checksum, chunks.len(), error.into());
        }
    } else if let Err(error) = writer::write_integrity_manifest(&written) {
        return fail(&staging, checksum, chunks.len(), error.into());
    }

    // Commit: rename into the library, superseding whatever the checksum already had.
    let destination = destination_of(&archive_dir, &entry_name);
    if let Err(error) = commit(&archive_dir, &staging, &written, &destination, &checksum, &name, request.force) {
        return fail(&staging, checksum, chunks.len(), error);
    }

    progress::stage(if request.summarize { 0.98 } else { 0.82 }, "Finalizing archive", &entry_name);

    // The output export: a chunk and page listing beside the archive, not a second index.
    let output_path = request.project_dir.join("data").join("output").join(format!("{entry_name}_index.json"));
    if let Err(error) = write_output_index(&output_path, &name, &checksum, &facts, &index, &chunks, &extraction) {
        return Ok(outcome("error", checksum, chunks.len(), Some(error.to_string())));
    }

    progress::report(
        if request.summarize { 1.0 } else { 0.82 },
        if request.summarize { "Complete" } else { "Archive ready" },
        &entry_name,
        Some(chunks.len()),
        Some(chunks.len()),
    );
    if summary_failed {
        println!(
            "\n  ⚠ Processing complete with failed summaries — 0 of {} section(s) summarized; \
             no summary files published.",
            chunks.len().max(1)
        );
    } else {
        println!("\n  ✓ Processing complete!");
    }
    println!("  Archive: {}", destination.display());
    println!("  Chunks: {} files in {}", chunks.len(), destination.join("chunks_adoc").display());
    println!("  Output index: {}", output_path.display());
    println!("  Archive versions are immutable and keyed by source checksum.");

    // `summarize_failed` is the pipeline's own status for an entry committed without
    // summaries: the chunks are usable, the summaries are not, and a caller reports both.
    let status = if summary_failed { "summarize_failed" } else { "processed" };
    let message = summary_failed.then(|| {
        format!("summarization failed for all {} section(s); archive committed without summaries", chunks.len().max(1))
    });
    Ok(Outcome { status: status.into(), archive: Some(destination), checksum, chunks: chunks.len(), message })
}

/// Where the summarising stage ended up: a pair was published, or every section failed and
/// nothing was published.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Summaries {
    Published,
    None,
}

/// The summarising stage: one request per section, then the document-wide synthesis over the
/// sections' own summaries, then the published pair — inside the staging entry, so a failure
/// cannot leave a published entry that reads as processed.
fn summarise(
    written: &Path,
    chunks: &[chunk::Chunk],
    extraction: &Extraction,
    map_yaml: &str,
    printed: &HashMap<u32, String>,
    timeout: Option<i64>,
) -> Result<Summaries, anyhow::Error> {
    let config = summariser_config(timeout);
    let sections: Vec<summarize::run::Section<'_>> = chunks
        .iter()
        .enumerate()
        .map(|(position, chunk)| {
            // `c.get("start_pdf_page", c.get("start_page"))`: chunks carry physical pages only,
            // and a falsy start (None, or 0) means the section is not a page pair.
            let start = chunk.start_page.filter(|page| *page != 0);
            let end = chunk.end_page.filter(|page| *page != 0);
            let source = extraction.sections.get(position);
            let page_range = match start {
                Some(start) => format!("{start}-{}", end.map_or_else(|| "?".to_string(), |end| end.to_string())),
                None => source
                    .and_then(|section| section.source_range.clone())
                    .unwrap_or_else(|| "not available".to_string()),
            };
            // A printed page from the map's table is a **label** — a string, not a number —
            // so it reaches the published block as one; `run::Section` carries either type
            // because the Python code publishes whatever its source held.
            let label = |page: Option<u32>| {
                page.and_then(|page| printed.get(&page).cloned()).map(|label| serde_json::json!(label))
            };
            summarize::run::Section {
                name: chunk.name.clone(),
                title: chunk.title.clone(),
                content: &chunk.content,
                start_pdf_page: start.map(i64::from),
                end_pdf_page: end.map(i64::from),
                title_pdf_page: start.map(i64::from),
                title_printed_page: label(start),
                start_printed_page: label(start),
                end_printed_page: label(end),
                page_range,
                page_range_printed: serde_json::Value::Null,
                summary_scope: None,
                raw_text_available: Some(true),
            }
        })
        .collect();

    // `map_data` is the map that was written, read back: the summariser takes its document
    // metadata and its `chapter_map` from it rather than from a second derivation.
    let map: serde_json::Value = {
        let parsed: serde_yaml::Value = serde_yaml::from_str(map_yaml).context("reading the map back")?;
        serde_json::to_value(&parsed).context("reading the map back")?
    };

    let run = summarize::run::generate(&config, &sections, &map, None, None, &|done, total, detail| {
        // The summariser reports 0…0.9 across its per-section passes; the pipeline mirrors that
        // into its 0.84…0.98 window and carries the chunk count, so the job board tracks the
        // individual sections rather than the whole run. Nothing is printed: the console output
        // of an ingest run carries no per-section progress on either side.
        let total = total.max(1);
        let done = (done as f64 / total as f64).clamp(0.0, 1.0);
        let done_chunks = (done * total as f64).round() as usize;
        progress::report(
            0.84 + 0.14 * done,
            "Generating LLM summaries",
            &format!("Chunk {done_chunks} of {total}"),
            Some(done_chunks),
            Some(total),
        );
        let _ = detail;
    })
    // The failure's own message is what `process_document` reports (`str(e)`); a wrapper
    // around it would prefix the line rather than name the failure.
    .map_err(anyhow::Error::new)?;

    if run.completed == 0 && run.total > 0 {
        // Task 0217: publish nothing, say so plainly, and let the archive commit with usable
        // chunks. The status carries the failure.
        println!("  ✗ Summarization failed for all {} section(s); no summaries published.", run.total);
        for (title, error) in &run.failed {
            println!("    - {title}: {error}");
        }
        println!("  Chunks are archived and usable; fix the endpoint and re-run to summarize.");
        return Ok(Summaries::None);
    }

    let (json_content, markdown) = summarize::save::payloads(&run.document, &run.markdown)?;
    summarize::save::publish_pair(&written.join("summaries"), &json_content, &markdown)
        .context("publishing the summary pair")?;
    println!("  ✓ Saved summary to {}", written.join("summaries").join("summary.json").display());
    println!("  ✓ Saved markdown summary to {}", written.join("summaries").join("summary.md").display());
    // The overview failing does not cost the run its sections, so it is reported rather than
    // propagated: the reader meets the words here, and `overall_summary_status` carries them in
    // the published pair. Measured 2026-12-26 — before this line existed the same failure took
    // **24** written chapters down with it.
    if let Some(failure) = &run.overview_failure {
        println!("  ! Document-wide overview failed: {failure}");
    }
    if !run.failed.is_empty() {
        println!(
            "  ⚠ Summaries incomplete: {} of {} section(s) failed ({} summarized). \
             See summaries/summary.json failed_sections.",
            run.failed.len(),
            run.total,
            run.completed
        );
    }
    Ok(Summaries::Published)
}

/// `DocumentSummarizer(timeout_seconds=…)`: the explicit argument wins over the environment,
/// and both are floored at one second.
fn summariser_config(timeout: Option<i64>) -> llm::Config {
    let mut config = llm::Config::from_environment();
    if let Some(seconds) = timeout {
        config.timeout = std::time::Duration::from_secs(seconds.max(1) as u64);
    }
    config
}

/// The lines the extraction stage prints. `process_document` prints one of three shapes and
/// nothing else: the outline's entry count, the fallback's group count, or the section count.
fn report_structure(extraction: &Extraction) {
    if !extraction.paged {
        println!("  Extracted {} logical text section(s)", extraction.sections.len());
        return;
    }
    if extraction.outline.is_empty() {
        println!("  No TOC found in PDF");
        let groups = structure_for(extraction, DEFAULT_FALLBACK_CHARS, &[]);
        if !groups.is_empty() {
            println!("  No reliable chapter starts; using {} low-confidence physical-page groups", groups.len());
        }
        return;
    }
    println!("  Found {} TOC entries", structure_for(extraction, DEFAULT_FALLBACK_CHARS, &[]).len());
}

/// A failed run: the staging directory goes, the error is reported, and the status is `error`.
fn fail(staging: &Path, checksum: String, chunks: usize, error: anyhow::Error) -> Result<Outcome> {
    let _ = std::fs::remove_dir_all(staging);
    println!("  ✗ ERROR: {error}");
    Ok(outcome("error", checksum, chunks, Some(error.to_string())))
}

fn outcome(status: &str, checksum: String, chunks: usize, message: Option<String>) -> Outcome {
    Outcome { status: status.to_string(), archive: None, checksum, chunks, message }
}

/// `print(f"  SHA-256: {checksum[:16]}...")` — the first sixteen hex digits.
fn short_digest(checksum: &str) -> String {
    checksum.chars().take(16).collect()
}

fn suffix_of(path: &Path) -> String {
    path.extension().map_or(String::new(), |extension| format!(".{}", extension.to_string_lossy().to_lowercase()))
}

/// `filepath.stem`, the name an entry directory is built from.
fn stem_of(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

fn destination_of(archive_dir: &Path, entry_name: &str) -> PathBuf {
    archive_dir.join(entry_name)
}

/// The printed-page lookup `create_map_yaml` builds from `page_numbering.printed_page_map`:
/// physical page → the label the PDF carries. Empty on a book with no labels — measured over
/// the library, 70 of 4 167 entries carry a printed page, on three books.
fn printed_lookup(facts: &serde_json::Map<String, serde_json::Value>) -> HashMap<u32, String> {
    let mut lookup = HashMap::new();
    let Some(entries) = facts
        .get("page_numbering")
        .and_then(|numbering| numbering.get("printed_page_map"))
        .and_then(|map| map.as_array())
    else {
        return lookup;
    };
    for item in entries {
        let Some(page) = item.get("pdf_page").and_then(serde_json::Value::as_u64) else { continue };
        let Some(label) = item.get("printed_page").and_then(serde_json::Value::as_str) else { continue };
        lookup.insert(page as u32, label.to_string());
    }
    lookup
}

/// The project root the extraction service is reached through: the project directory when it
/// carries the service, otherwise the tree the binary was built from. `--project-dir` may name
/// a scratch directory — the parity test does — and the service lives in the source tree.
fn service_root(project_dir: &Path) -> PathBuf {
    let candidate = project_dir.join("_python_scripts/extract_service.py");
    if candidate.is_file() {
        return project_dir.to_path_buf();
    }
    // `CARGO_MANIFEST_DIR` is the crate's own directory, so the tree is two levels up from it.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A unique staging directory under `project/.tmp`, the way `tempfile.mkdtemp(dir=…)` is.
fn staging_dir(project_dir: &Path) -> Result<PathBuf> {
    let root = project_dir.join(".tmp");
    std::fs::create_dir_all(&root).context("creating the staging directory")?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|elapsed| elapsed.as_nanos()).unwrap_or_default();
    let path = root.join(format!("ingest-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;
    Ok(path)
}

/// The cache check `find_archive_entry` runs: a live entry whose `cksum` carries this digest
/// *and* is still valid. An invalid match is reported and rebuilt.
fn cached_entry(archive_dir: &Path, checksum: &str) -> Option<PathBuf> {
    let wanted = checksum.to_ascii_lowercase();
    let candidates = archive::live_entries(archive_dir)
        .into_iter()
        .filter(|entry| archive::parse_cksum(entry.join("cksum")).is_some_and(|cksum| cksum.digest == wanted));
    for candidate in candidates {
        if archive::validity::entry_valid(&candidate, Some(checksum)) {
            return Some(candidate);
        }
        println!("  Warning: matching archive is incomplete or corrupt; rebuilding: {}", candidate.display());
    }
    None
}

/// The entry's own payload, one argument per concern (task `00336`, leg C).
///
/// The writer carries **two** copies of the same blocks — `chunks_adoc/*.adoc` for the reader and `chunks_md/*.md` for the
/// chat, the index and the app — so the payload is a thing the caller builds rather than a seventh positional
/// argument.
struct Payload<'a> {
    original: &'a [u8],
    map_yaml: &'a [u8],
    /// The canonical edition, `chunks_adoc/*.adoc`.
    canonical: &'a [chunk::Chunk],
    /// The derived copy, `chunks_md/*.md`.
    derived: &'a [chunk::Chunk],
    figures: &'a [(String, Vec<u8>)],
}

/// Write the entry into the staging directory and return where it landed.
///
/// **The archive route terminates its own files, and round 11 did not reach it** (task `00339`). The four write
/// sites it fixed belong to the `--chunk` and `--run` routes, which write a job directory; this function writes
/// the **entry**, and it took `chunk.content` as it came. Measured on the carried entry after the forced
/// reprocess: **31 of 31** canonical files and **1 184 of 1 249** derived ones ended without a terminator — the
/// pre-round-11 figures again, while the run's own directory was clean — and **1 184 of 1 249** derived files and
/// all **31** canonical ones differed from the run byte for byte, where earlier rounds came back identical.
///
/// The rule is `chunk::syntax::terminated` and not a local copy, for the reason that module's header gives: the
/// rule held in one place cannot drift when a fifth writer appears, and this is the fifth.
fn write_entry(staging: &Path, title: &str, extension: &str, payload: &Payload<'_>) -> Result<PathBuf> {
    let original_name = format!("original{extension}");
    let chunk_files: Vec<(String, Vec<u8>)> = payload
        .canonical
        .iter()
        .map(|chunk| (chunk.name.clone(), chunk::syntax::terminated(&chunk.content).into_bytes()))
        .collect();
    let references: Vec<(&str, &[u8])> =
        chunk_files.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())).collect();
    let derived_files: Vec<(String, Vec<u8>)> = payload
        .derived
        .iter()
        .map(|chunk| (chunk.name.clone(), chunk::syntax::terminated(&chunk.content).into_bytes()))
        .collect();
    let plates: Vec<(&str, &[u8])> =
        payload.figures.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())).collect();
    let entry = Entry {
        title,
        original_name: &original_name,
        original: payload.original,
        map_yaml: payload.map_yaml,
        chunks: references,
        derived: derived_files.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())).collect(),
        figures: plates,
    };
    writer::write_entry(staging, &entry).context("writing the archive entry")
}

/// Move the staged entry into the library, superseding an existing one first.
fn commit(
    archive_dir: &Path,
    staging: &Path,
    staged: &Path,
    destination: &Path,
    checksum: &str,
    name: &str,
    force: bool,
) -> Result<()> {
    std::fs::create_dir_all(archive_dir).context("creating the archive directory")?;
    if destination.exists() {
        let reason = if force { "forced reprocess" } else { "repair rebuild" };
        let moved = superseded::supersede(archive_dir, destination, checksum, name, reason)
            .context("superseding the previous entry")?;
        println!(
            "  Previous archive superseded: {} -> {}",
            destination.file_name().unwrap_or_default().to_string_lossy(),
            moved.display()
        );
    }
    std::fs::rename(staged, destination).with_context(|| format!("publishing {}", destination.display()))?;
    let _ = std::fs::remove_dir_all(staging);
    Ok(())
}

/// `data/output/<entry>_index.json`: the document, its checksum, when it was processed, the chunk
/// count, the index and a chunk/page listing. An export beside the archive — nothing in the
/// pipeline reads it back (task `108` dropped the lookup that used to point at it).
///
/// `processed_at` comes from the facts the extraction service stamped, so the export carries
/// no clock of its own; the key order is sorted rather than the Python insertion order, and
/// the parity test measures that difference.
fn write_output_index(
    path: &Path,
    name: &str,
    checksum: &str,
    facts: &serde_json::Map<String, serde_json::Value>,
    index: &search::Index,
    chunks: &[chunk::Chunk],
    extraction: &Extraction,
) -> Result<()> {
    let listings: Vec<serde_json::Value> = chunks
        .iter()
        .enumerate()
        .map(|(position, chunk)| {
            let section = extraction.sections.get(position);
            serde_json::json!({
                "name": chunk.name,
                "title": chunk.title,
                "start_page": chunk.start_page,
                "end_page": chunk.end_page,
                "source_range": section.and_then(|section| section.source_range.clone()),
                "source_locations": section.map(|section| section.source_locations.clone()),
                "level": chunk.level,
            })
        })
        .collect();
    let document = serde_json::json!({
        "document": name,
        "checksum": checksum,
        "processed_at": facts.get("processed_at").cloned().unwrap_or(serde_json::Value::Null),
        "total_chunks": chunks.len(),
        "search_index": serde_json::to_value(index).unwrap_or(serde_json::Value::Null),
        "chunks": listings,
    });
    let payload = serde_json::to_vec_pretty(&document).context("serialising the output index")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).context("creating the output directory")?;
    }
    std::fs::write(path, payload).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_is_reached_through_the_tree_that_carries_it() {
        // `--project-dir` may name a scratch directory — the e2e suite and the parity tests do —
        // and the service and the venv live in the source tree, so the fallback has to be the tree
        // the binary was built from. An off-by-one here failed eight e2e tests with
        // "could not run the extraction service" before it was caught.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("_python_scripts/extract_service.py").is_file(), "{} carries the service", root.display());
        assert_eq!(service_root(&root), root, "a project directory that carries the service is its own root");

        let scratch = std::env::temp_dir().join("cruncher-service-root");
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).expect("the scratch directory");
        assert_eq!(service_root(&scratch), root, "a scratch directory falls back to the source tree");
        let _ = std::fs::remove_dir_all(&scratch);
    }
}
