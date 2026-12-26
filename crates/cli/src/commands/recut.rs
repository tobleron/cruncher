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
//!
//! **The entry's manifest is refreshed in the same leg** (`00392`): `integrity.json` names every file an entry holds,
//! and both directories are rewritten here, so a leg that stopped at the write left the entry describing itself as it
//! was before the cut and `--verify-archive` failed on chapters that were correct.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

use archive::resolve;
use chunk::{recut, Chunk, StructureEntry};
use extract::client::ExtractionClient;

use super::summarise::load_map_text;

const RULE: &str = "============================================================";

/// **One entry, both copies cut again.** Rewrites `chunks_adoc/` and `chunks_md/` in the entry and prints the counts.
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
    let named: Vec<StructureEntry> = records.iter().filter_map(structure_entry).collect();

    if named.is_empty() {
        println!("  ✗ {name}'s map carries no chapter to cut");
        return Ok(1);
    }

    // **The count is measured once and reported twice**, so the line the run prints beside the chapters and the line
    // it prints in the report cannot disagree. They did: the warning fired on this entry, whose **31** records carry
    // topics, while the report said `no record on this entry carries any` — a claim the same run had just measured
    // false. Measured over the map: **1 213** topic records, **1 208** of them carrying the chapter's name in the
    // title, and the re-cut writes none of them (`--chunk` is the leg that does).
    let topics: usize = records.iter().filter(|record| record.get("topics").is_some()).count();

    if topics > 0 {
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

    // **The naming pass runs here too** (`00362`, step 1; `00348` step 5 — *"name whatever is still headingless
    // rather than counting it"*). The re-cut reads the chapters off the entry's own map, and the map carries the
    // names the outline gave: measured over the six live entries, **20** of **90** canonical chapters carry no
    // heading line, on Rumi **12**, the encyclopedia's no-text-layer book **7** and Icke **1**. Every one of those
    // records carries `title: ''` with `title_generated: true`, so the flag the pass filters on was already on the
    // entries and the only thing missing was the call — the naming pass ran at ingest (`super::chunk`, `super::ingest`)
    // and nowhere on this route.
    //
    // **The writer takes the heading from the title** (`crates/chunk/src/chunk.rs`, `for_paged`), so a chapter named
    // here arrives with its `=` line and a chapter named by no endpoint keeps the headingless form it had. **The flag
    // is the same one `--chunk` reads and off by default**, so a re-cut with it off is what it was before and the
    // byte-for-byte reproducibility of the chunker is untouched.
    //
    // **The pair is in order and can be shorter than the entries** — an entry the endpoint did not answer for is
    // simply absent from the result, so a later name can land on an earlier chapter. `00278`'s rule for that list is
    // the same on both routes and is not restated here.
    let owed = named.iter().filter(|entry| entry.generated && entry.title.is_empty()).count();
    let titles = crate::titles::generate(&named, &extraction.pages);
    let entries = chunk::name_generated(named, &titles);
    let named_count = owed - entries.iter().filter(|entry| entry.generated && entry.title.is_empty()).count();

    let (canonical, derived) = recut(&extraction, &entries, plates, &[], &descriptions);

    let written = write(&entry, "chunks_adoc", &canonical)?;
    let derived_written = write(&entry, "chunks_md", &derived)?;

    // **The picture's resolution is recorded here, where a later round reads it** (`00326`, Round 6). The pixels were
    // already carried — `00386` measured **150** figures all carrying a size — and `figures::cite` leaves the
    // resolution out of the reader's copy on purpose, so the resolution is written beside them instead of into them.
    //
    // **An entry with no picture gets no table**, header included, so the file's presence reads as *this entry
    // carries pictures* and its absence reads as *it carries none*.
    let table = crate::figures::plates_report(plates);
    if !table.is_empty() {
        std::fs::write(entry.join(crate::figures::FIGURES_TABLE), table)
            .with_context(|| format!("writing {} to {}", crate::figures::FIGURES_TABLE, name))?;
    }

    // **The entry's own language, written by the leg that read the pages** (`00361`, step 2). The chunk leg writes
    // `analysis.json`, and the re-cut is the leg that reads every page of an entry already in the archive — so without
    // this the key reaches only books that were ingested after it landed. Measured: **2** of the six live entries
    // carried an `analysis.json` at all and **0** of those two carried a `language`, because both were written before
    // the measure existed. Same helper and the same source name the chunk leg publishes, so the two copies of the file
    // carry the same facts.
    let analysis_path = entry.join("analysis.json");
    let analysis = super::chunk::analysis(&extraction, "original.pdf");
    let payload = serde_json::to_vec_pretty(&analysis).context("serialising the analysis")?;
    std::fs::write(&analysis_path, payload)
        .with_context(|| format!("writing {}", analysis_path.display()))?;

    // **The manifest is refreshed here, in the same leg that wrote the files** (`00392`). `integrity.json` names every
    // file an entry holds and the SHA-256 of each, and a re-cut rewrites both directories, so a leg that does not
    // refresh it leaves the entry describing itself as it was before the cut. Measured, not assumed: on
    // *Encyclopedia Britannica, Volume 7, first 100 pages* a re-cut left **11** digest mismatches — **2** canonical
    // chapters and **9** files under `chunks_md/` — and `crunch --verify-archive` failed on an entry whose chapters were
    // correct. `--build-index` on the same entry refreshed the manifest and the entry verified, which is what proved
    // the gap was the manifest and not the cut.
    //
    // **Once, after both writes**, for the reason `super::check` gives: a refresh between them would describe an entry
    // half cut.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    println!("\n{RULE}");
    println!("  Re-cut entry — {name}");
    println!("{RULE}");
    println!("  Chapters in the map:      {}", records.len());
    println!("  Chapters cut:             {}", entries.len());
    // **The names are reported as measured**, on the same run that wrote them, for the reason the topics count above
    // gives: the warning and the report disagreed once and the claim was false.
    println!(
        "  Chapters carrying a name: {} of {} — {} had none and {} took a name from the model",
        entries.iter().filter(|entry| !entry.title.is_empty()).count(),
        entries.len(),
        owed,
        named_count
    );
    println!("  Canonical chapters:       {written}");
    println!("  Derived files:            {derived_written}");
    println!("  Pages read:               {}", extraction.pages.len());
    let topics_line = if topics > 0 {
        format!("none of the {topics} records the map carries")
    } else {
        "none — the map carries none".to_string()
    };

    println!("  Topics carried:           {topics_line}");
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
    let candidate = project_dir.join("_python_scripts/extract_service.py");
    if candidate.is_file() {
        return project_dir.to_path_buf();
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}