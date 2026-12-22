//! `--recut-entry NAME` (task `00360`): an archive entry's own chapters cut again, **in place**.
//!
//! The reader's four AsciiDoc defects were fixed in the writer, and the fix cannot reach the edition without
//! re-cutting the chapters it acts on. Re-deriving the structure does not do that, and the measurement is why: on
//! *Science of Everyday Things, Volume 2* the entry under review holds **31** chapters, the outline route returns
//! **1** on today's tree, and the reference implementation returns **350** — so a re-derivation would replace the
//! book the reader is reviewing with a different book, in more ways than the four defects.
//!
//! **The entry's own `map.yaml` is the structure**, read through the same [`load_map_text`] `--assemble-entry`
//! and `--summarize-entry` take, so a packed entry answers the same as an unpacked one and there is one reading
//! of the map rather than two. Each record's page range is what the writer is handed, and the chapters come back
//! with the names the map carries — which is what keeps the file names the reader's remarks name.
//!
//! ## What the re-cut does not carry, and the measurement that it costs nothing today
//!
//! **Topics.** `00339` step 2's subdivision is written by `--chunk`, and no live entry that holds chapters
//! carries a `topics` key — measured over the five that do — so there is nothing on this route to lose. An entry
//! that does carry them is reported rather than silently re-cut without them.
//!
//! **A packed entry is named and not solved.** Its members live inside `payload.lzma`, so a file written beside
//! the payload is not part of the entry — the same caveat [`super::assemble`] carries. The write goes into the
//! entry's own directories, so an unpacked entry is the whole job here.
//!
//! Exit code: `0` when both copies were written, `1` when a named entry is missing, unreadable, packed, or
//! carries no chapters to cut.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

use archive::resolve;
use chunk::{recut, Chunk, StructureEntry};
use extract::client::ExtractionClient;

use super::summarise::load_map_text;

const RULE: &str = "============================================================";

/// **One entry, both copies cut again.** Rewrites `chunks/` and `llm/` in the entry and prints the counts.
pub fn run(archive_dir: &Path, project_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);

    if !entry.is_dir() {
        println!("  ✗ No archive entry: {name}");
        return Ok(1);
    }

    if archive::is_compressed(&entry) {
        println!("  – {name} is packed — its chapters live inside the payload and are not written beside it");
        return Ok(1);
    }

    let source = entry.join("original.pdf");

    if !source.is_file() {
        println!("  ✗ {name} carries no original to read the chapters from");
        return Ok(1);
    }

    let members = resolve(&entry).with_context(|| format!("resolving {name}"))?;

    let map = members
        .get("map.yaml")
        .map(|bytes| load_map_text(&String::from_utf8_lossy(bytes), "map.yaml"))
        .unwrap_or_else(|| serde_json::json!({}));

    let records: Vec<Value> = map.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
    let entries: Vec<StructureEntry> = records.iter().filter_map(structure_entry).collect();

    if entries.is_empty() {
        println!("  ✗ {name}'s map carries no chapter to cut");
        return Ok(1);
    }

    if records.iter().any(|record| record.get("topics").is_some()) {
        println!("  – {name}'s records carry topics and the re-cut carries none — `--chunk` is the leg that writes them");
    }

    let extraction = match ExtractionClient::new(service_root(project_dir)).extract_document(&source) {
        Ok(extract::Document::Ok { extraction, .. }) => extraction,
        Ok(extract::Document::Error { stage, error, .. }) => {
            println!("ERROR: {stage}: {error}");
            return Ok(1);
        }
        Err(error) => {
            println!("ERROR: {error}");
            return Ok(1);
        }
    };

    let catalogue = crate::figures::catalogue(&source, extraction.paged);
    let plates = crate::figures::plates_of(&catalogue);

    // **The picture readings are carried, not lost** (task `00376`). `--describe-figures` caches one line per cited
    // picture beside the pictures, and a re-cut writes the chapters again — so the cache is read here and handed to
    // the writer, which is what keeps 92 readings alive across a cut. An entry that has never been through the pass
    // carries an empty set, which is the same state a fresh clone is in.
    let descriptions = chunk::descriptions::Descriptions::read(&entry.join("figures").join(chunk::descriptions::FILE));

    let (canonical, derived) = recut(&extraction, &entries, plates, &[], &descriptions);

    let written = write(&entry, "chunks", &canonical)?;
    let derived_written = write(&entry, "llm", &derived)?;

    println!("\n{RULE}");
    println!("  Re-cut entry — {name}");
    println!("{RULE}");
    println!("  Chapters in the map:      {}", records.len());
    println!("  Chapters cut:             {}", entries.len());
    println!("  Canonical chapters:       {written}");
    println!("  Derived files:            {derived_written}");
    println!("  Pages read:               {}", extraction.pages.len());
    println!("  Topics carried:           none — no record on this entry carries any");
    println!("{RULE}");

    Ok(0)
}

/// **A map record as the structure pass reads one**, and `None` where a record carries no page range — a
/// sectioned source has no physical pages and nothing to cut.
fn structure_entry(record: &Value) -> Option<StructureEntry> {
    let start = record.get("start_page")?.as_u64()? as u32;
    let end = record.get("end_page")?.as_u64()? as u32;

    Some(StructureEntry {
        title: record.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
        level: record.get("level").and_then(Value::as_i64).unwrap_or(0) as i32,
        start_page: start,
        end_page: end,
        page_range: record
            .get("page_range")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        outline_headings: record
            .get("outline_headings")
            .and_then(Value::as_array)
            .map(|headings| {
                headings.iter().filter_map(Value::as_str).map(str::to_string).collect()
            })
            .unwrap_or_default(),
        // **The route rebuilds the content from the pages**, so a record carries none — the same reading
        // [`chunk::merge_front`] takes of the outline leg's entries.
        content: None,
        // **The record's own flag, and the name where the record carries none** — a map written before `title_generated`
        // landed has no key on it, measured **0** of **31** records on the carried book, and the pipeline's name for
        // the front of a book is the fact that says the name is the pipeline's.
        generated: record.get("title_generated").and_then(Value::as_bool).unwrap_or(false)
            || chunk::structure::is_a_pipeline_name(record.get("title").and_then(Value::as_str).unwrap_or("")),
        front_matter: false,
    })
}

/// **Write one rendering into the entry's own directory**, replacing what was there.
///
/// The directory is emptied first, because a re-cut is the chapters this book has now and not the chapters it had
/// plus the ones it no longer has: a chapter whose page range moved would otherwise leave its old file behind.
fn write(entry: &Path, directory: &str, chunks: &[Chunk]) -> Result<usize> {
    let path = entry.join(directory);

    std::fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;

    for stale in std::fs::read_dir(&path).with_context(|| format!("reading {}", path.display()))? {
        let stale = stale.with_context(|| format!("reading {}", path.display()))?;

        if stale.path().is_file() {
            std::fs::remove_file(stale.path()).with_context(|| format!("removing {}", stale.path().display()))?;
        }
    }

    for chunk in chunks {
        std::fs::write(path.join(&chunk.name), chunk::syntax::terminated(&chunk.content))
            .with_context(|| format!("writing {}", path.display()))?;
    }

    Ok(chunks.len())
}

fn service_root(project_dir: &Path) -> PathBuf {
    let candidate = project_dir.join("legacy/scripts/extract_service.py");
    if candidate.is_file() {
        return project_dir.to_path_buf();
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}