//! `--summarize-entry NAME` (task 00244, Phase 7): `_python_scripts/summarizing/summarize.py <archive_dir>`.
//!
//! The standalone summariser, on an entry the archive already holds. `crunch data/input/<file>` **skips** a
//! checksum already archived, so through the web app the only way to summarise a held book was to
//! upload it again — and with `--force` that supersedes the entry it has. This runs the summarising
//! stage on the entry instead: it writes `summaries/` into the entry and leaves the checksum,
//! `map.yaml`, `chunks_adoc/` and `data/archive/_superseded/` alone.
//!
//! Two of the script's four modes are not reproduced. `--list-chunks` and `--from-map` are developer
//! conveniences nothing else calls (checked 2026-12-14: only the script's own epilog names them), and
//! they travel to `legacy/` with it. The archive-directory mode is the one the web app runs, and it is
//! the one here.
//!
//! The exit code is the script's: `main()` returns rather than raising, so the run exits **0** whether
//! the entry had no `chunks_adoc/` or every section failed. A partial run publishes a pair marked
//! `complete: false` — the difference from the ingest path, which publishes nothing when every section
//! fails (task 0217) because there the entry is still being committed.
//!
//! One addition the script does not have: the run mirrors its progress to
//! `DATA_CRUNCHER_PROGRESS_FILE` (task 0244's progress mirror), so the web app's job board shows a bar
//! for a summarising run instead of an exit code and a log tail. Nothing is printed differently, and
//! with the variable unset nothing is written at all.

use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use regex::Regex;
use serde_json::{json, Value};

use archive;
use chunk::llm::Owner;
use summarize::run::Section;

use crate::progress;

/// `pages?\s+(\d+(?:\s*[-–]\s*\d+)?)`, case-insensitive, over the head of a chunk.
const PAGE_IN_TEXT: &str = r"(?i)pages?\s+(\d+(?:\s*[-–]\s*\d+)?)";

/// Summarise one archive entry, publishing the pair into `summaries/` — and into `--output` when it
/// names a different directory. Returns the script's exit code, which is always 0.
pub fn run(archive_dir: &Path, name: &str, output: Option<&Path>) -> Result<i32> {
    let entry = archive_dir.join(name);
    // **The derived copy** (task `00336`, leg G) — the reader's decision 4 puts the summarising on the
    // markdown deduced from the canonical edition, so a summary is written from what the chat reads.
    // `archive::chunk_dir` is the one predicate, and it falls back to the canonical directory on the entries
    // carried before the migration.
    let chunks_dir = entry.join(archive::chunk_dir(&entry));
    if !chunks_dir.exists() {
        println!("  ✗ No chunks directory found: {}", chunks_dir.display());
        return Ok(0);
    }

    let map = load_map(&entry.join("map.yaml"));
    let owned = read_sections(&chunks_dir, &map)?;
    let sections: Vec<Section<'_>> = owned.iter().map(|section| section.to_section()).collect();
    println!("\n  Processing {} chunks...", sections.len());

    let config = llm::Config::from_environment();
    let total = sections.len().max(1);
    let run = summarize::run::generate(&config, &sections, &map, None, None, &|done, _, _| {
        // The summariser reports 0…0.9 across its per-section passes. A standalone run has no earlier
        // stage to sit beside, so that window is the whole run, and the chunk count is the thing
        // moving — the same detail shape the ingest mirrors into its own window.
        let done = (done as f64 / total as f64).clamp(0.0, 1.0);
        let done_chunks = (done * total as f64).round() as usize;
        progress::report(
            0.9 * done,
            "Generating LLM summaries",
            &format!("Chunk {done_chunks} of {total}"),
            Some(done_chunks),
            Some(total),
        );
    })
    .context("summarising the entry")?;

    // `save_summaries(summary_data, output_dir, archive_path)`: the entry's own `summaries/` is always
    // a target, and `--output` is a second one unless it resolves to the same directory. The lines the
    // script prints name `output_dir` either way.
    let target = output.map_or_else(|| entry.join("summaries"), Path::to_path_buf);
    publish(&entry.join("summaries"), &run)?;
    if resolved(&target) != resolved(&entry.join("summaries")) {
        publish(&target, &run)?;
    }
    println!("  ✓ Saved summary to {}", target.join("summary.json").display());
    println!("  ✓ Saved markdown summary to {}", target.join("summary.md").display());

    let document = run.document.get("document").and_then(Value::as_str).unwrap_or("Unknown");
    let chapters = run.document.get("total_chapters").and_then(Value::as_u64).unwrap_or_default();
    let topics: Vec<String> = run
        .document
        .get("key_topics")
        .and_then(Value::as_array)
        .map(|topics| topics.iter().take(5).filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let status = run.document.get("overall_summary_status").and_then(Value::as_str).unwrap_or("");
    let overview = run.document.get("overall_summary").and_then(Value::as_str).unwrap_or("");

    println!("\n{}", "=".repeat(60));
    println!("Document Summary");
    println!("{}", "=".repeat(60));
    println!("  Document: {document}");
    println!("  Chapters: {chapters}");
    println!("  Topics: {}", topics.join(", "));
    // `f"\n  Overview:\n{overview[:500]}..."` when there is an overview, and the status in
    // parentheses when there is not. Both slices count characters, as Python does.
    if overview.is_empty() {
        println!("\n  Overview: ({status})");
    } else {
        let excerpt: String = overview.chars().take(500).collect();
        println!("\n  Overview:\n{excerpt}...");
    }
    progress::stage(1.0, "Complete", name);
    Ok(0)
}

/// Write the pair into one directory, the way `save_summaries` does per target.
fn publish(directory: &Path, run: &summarize::run::Run) -> Result<()> {
    let (json_content, markdown) = summarize::save::payloads(&run.document, &run.markdown)?;
    summarize::save::publish_pair(directory, &json_content, &markdown)
        .with_context(|| format!("publishing into {}", directory.display()))
}

/// `load_map_yaml`: YAML first, JSON if that fails, and a reported failure rather than a raised one —
/// the archive mode then proceeds with an empty map (`map_data or {}`).
/// `map.yaml` as JSON. Shared, not copied: `polished.rs` reads the same map for the physical page
/// range (task `00331`, rule 12, and `00325` on the opencode lane), and the file's own warning
/// above is that two copies of one reading drift the first time either is extended.
pub(crate) fn load_map(path: &Path) -> Value {
    match std::fs::read_to_string(path) {
        Ok(raw) => load_map_text(&raw, &path.display().to_string()),
        // An absent map is `{}`: `map_data = load_map_yaml(map_path) if map_path.exists() else {}`.
        Err(_) => json!({}),
    }
}

/// **The same reading over text already in hand** (task `00341`) — an entry resolved through
/// [`archive::resolve`] answers its `map.yaml` out of the payload rather than off disk, so the route that reads a
/// resolved entry needs the rule without the path. One reading and not two: the warning above is that two copies
/// drift the first time either is extended.
pub(crate) fn load_map_text(raw: &str, label: &str) -> Value {
    match serde_yaml::from_str::<serde_yaml::Value>(raw) {
        Ok(parsed) => serde_json::to_value(&parsed).unwrap_or_else(|_| json!({})),
        Err(yaml) => match serde_json::from_str::<Value>(raw) {
            Ok(value) => value,
            Err(_) => {
                println!("  Error loading {label}: {yaml}");
                json!({})
            }
        },
    }
}

/// The entry's chunks, in the order `sorted(chunks_dir.glob("*.md"))` puts them, **each paired with the
/// `map.yaml` record that owns it** (task `00339`, step 2).
///
/// **The pairing is by the counts the map records, and not by position**, and one chapter writing many files is
/// why: the position of a file is not the position of a record. Measured on the reference book the positional
/// pairing gave **1 252** of **1 286** files no record at all, and the chunks carry no page range of their own —
/// `page_from_text` finds nothing in a topic file — so **1 252** sections read `"?"` for their pages.
///
/// **A map written before the records landed still pairs positionally.** `chunk::llm::owners` answers `None` when
/// no record carries a count, and then the position is the record, which is the pairing `00215` measured.
fn read_sections(chunks_dir: &Path, map: &Value) -> Result<Vec<OwnedSection>> {
    let entries: Vec<Value> = map.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(chunks_dir)
        .with_context(|| format!("reading {}", chunks_dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().and_then(|extension| extension.to_str()) == Some("md"))
        .collect();
    files.sort();

    let owners = pairing(&entries, files.len());

    files
        .into_iter()
        .enumerate()
        .map(|(position, path)| {
            let content = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            let name = path.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());

            let owner = owners.get(position).copied();
            let map_entry = owner
                .and_then(|owner| entries.get(owner.record))
                .filter(|entry: &&Value| entry.is_object());
            let topic = owner.and_then(|owner| owner.topic).and_then(|topic| topic_at(map_entry, topic));

            // `content.splitlines()[0].lstrip("# ").strip() if content else ""`
            let heading = content.lines().next().unwrap_or("").trim_start_matches(['#', ' ']).trim();
            let stem = path.file_stem().map_or(String::new(), |stem| stem.to_string_lossy().into_owned());

            // **The topic's own name carries the chapter it belongs to**, which is the reader's own reason for the
            // record: *"the LLM needs to be aware of the chapter boundary to decide if they will process all the
            // chunks in that boundary or some of the chunks."* The record's title is the fallback and the heading
            // the last, in that order.
            let title = string_field(topic, "title")
                .filter(|title| !title.is_empty())
                .or_else(|| string_field(map_entry, "title").filter(|title| !title.is_empty()))
                .or_else(|| (!heading.is_empty()).then_some(heading.to_string()))
                .unwrap_or_else(|| stem.replace("chunk_", "").replace('_', " "));

            // **The topic's pages are the answer and the record's range is the fallback**, because the record
            // holds the chapter's span and the topic is a part of it — a topic the model put no box on carries
            // none, and then the chapter's own range is the truest thing the record has.
            let page_range = topic_pages(topic)
                .or_else(|| map_page_range(map_entry))
                .unwrap_or_else(|| page_from_text(&content).unwrap_or_else(|| "?".to_string()));

            Ok(OwnedSection { name, title, content, page_range })
        })
        .collect()
}

/// **Which record owns which file**, and the mismatch is printed rather than absorbed.
///
/// The counts come from the records and the front matter's own exemption comes from `chunk::llm`, which is the
/// copy being described — so the arithmetic sits beside the rule it implements and not in a second place.
fn pairing(entries: &[Value], files: usize) -> Vec<Owner> {
    let counts: Vec<usize> = entries.iter().map(recorded_count).collect();
    let front: Vec<bool> = entries
        .iter()
        .map(|entry| string_field(Some(entry), "title").is_some_and(|title| chunk::llm::is_front_matter_title(&title)))
        .collect();

    match chunk::llm::owners(&counts, &front) {
        // **A map written before the records landed**: the position is the record, one file per record.
        None => (0..files).map(|position| Owner { record: position, topic: None }).collect(),
        Some(owners) => {
            let short = files.saturating_sub(owners.len());

            if short > 0 {
                println!("  {} files against {} recorded topics — {} take no record", files, owners.len(), short);
            }

            // **A file past the end of the records takes no record**, and says so by its count above rather than
            // by landing on whichever record happens to share its position.
            owners
                .into_iter()
                .chain(std::iter::repeat_n(Owner { record: usize::MAX, topic: None }, short))
                .take(files)
                .collect()
        }
    }
}

/// **How many files the record's copy writes**, read off the topics `map.yaml` records for it. A record carrying
/// none writes one file, and `chunk::llm::owners` says so from a count of **0**.
fn recorded_count(entry: &Value) -> usize {
    entry.get("topics").and_then(Value::as_array).map_or(0, Vec::len)
}

/// The topic at `index`, when the record carries topics at all.
fn topic_at(entry: Option<&Value>, index: usize) -> Option<&Value> {
    entry?.get("topics").and_then(Value::as_array)?.get(index)
}

/// **The pages a topic covers**, written the way the record's own range is — `start-end`, one page as itself.
fn topic_pages(topic: Option<&Value>) -> Option<String> {
    let topic = topic?;
    let start = topic.get("start_page")?.as_u64()?;
    let end = topic.get("end_page")?.as_u64()?;

    Some(if start == end { start.to_string() } else { format!("{start}-{end}") })
}

/// The sections an entry's `chunks_adoc/` and `map.yaml` hold, paired positionally, with the map the
/// summariser is grounded in.
///
/// `--summarize-entry` reads them one at a time and so does the phase run (`00274`, step 5), which writes
/// the same two files into its own work directory. The pairing is one copy and not two — the same warning
/// `route.rs` carries about two copies of a bar, over a loop instead of a constant.
pub(crate) fn sections(chunks_dir: &Path, map_path: &Path) -> Result<(Value, Vec<OwnedSection>)> {
    let map = load_map(map_path);
    let owned = read_sections(chunks_dir, &map)?;
    Ok((map, owned))
}

/// An owned section: what the script reads off disk, before the summariser's borrowed `Section`.
pub(crate) struct OwnedSection {
    name: String,
    title: String,
    content: String,
    page_range: String,
}

impl OwnedSection {
    /// The chunks the script builds carry **no** page fields — no `start_pdf_page`, no printed labels
    /// — so every page field is `None` and `generate` derives the pair from `page_range` itself,
    /// exactly as `generate_document_summary` does.
    pub(crate) fn to_section(&self) -> Section<'_> {
        Section {
            name: self.name.clone(),
            title: self.title.clone(),
            content: &self.content,
            start_pdf_page: None,
            end_pdf_page: None,
            title_pdf_page: None,
            title_printed_page: None,
            start_printed_page: None,
            end_printed_page: None,
            page_range: self.page_range.clone(),
            page_range_printed: Value::Null,
            summary_scope: None,
            raw_text_available: None,
        }
    }
}

/// `entry.get("title")` — a string only, and an absent or empty one is falsy.
fn string_field(entry: Option<&Value>, key: &str) -> Option<String> {
    entry?.get(key).and_then(Value::as_str).map(str::to_string)
}

/// `entry.get("page_range")`, with Python's `if not page_range`: absent, null, empty text, zero and an
/// empty list are all falsy, so all of them fall through to the chunk's own text. Anything else is
/// stringified (`str(True)` is `True`; a number prints without quotes).
fn map_page_range(entry: Option<&Value>) -> Option<String> {
    let value = entry?.get("page_range")?;
    match value {
        Value::Null => None,
        Value::Bool(false) => None,
        Value::String(text) if text.is_empty() => None,
        Value::Number(number) if number.as_i64() == Some(0) => None,
        Value::Array(items) if items.is_empty() => None,
        Value::String(text) => Some(text.clone()),
        Value::Bool(true) => Some("True".to_string()),
        Value::Number(number) => Some(number.to_string()),
        // A mapping, or a non-empty list: neither is a shape the pipeline writes into a map entry.
        other => Some(other.to_string()),
    }
}

/// `re.search(PAGE_IN_TEXT, content[:500], re.I)`, then `–` → `-` and the spaces out.
fn page_from_text(content: &str) -> Option<String> {
    let head: String = content.chars().take(500).collect();
    let pattern = Regex::new(PAGE_IN_TEXT).ok()?;
    let found = pattern.captures(&head)?.get(1)?.as_str().to_string();
    Some(found.replace('–', "-").replace(' ', ""))
}

/// `Path.resolve()` for the comparison `save_summaries` makes: absolute, with `.` and `..` folded
/// away. Python's `resolve()` also follows symlinks; the comparison only decides whether two publish
/// targets are the same directory, and a symlinked `--output` naming the entry's own `summaries/` is
/// not a shape either caller uses.
fn resolved(path: &Path) -> PathBuf {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().map_or_else(|_| path.to_path_buf(), |cwd| cwd.join(path))
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_range_off_the_map_is_taken_and_a_falsy_one_falls_through() {
        let entry = |value: Value| json!({ "page_range": value });
        assert_eq!(map_page_range(Some(&entry(json!("12-30")))).as_deref(), Some("12-30"));
        assert_eq!(map_page_range(Some(&entry(json!(12)))).as_deref(), Some("12"));
        assert_eq!(map_page_range(Some(&entry(json!(0)))), None);
        assert_eq!(map_page_range(Some(&entry(json!("")))), None);
        assert_eq!(map_page_range(Some(&entry(json!(null)))), None);
        assert_eq!(map_page_range(Some(&entry(json!([])))), None);
        assert_eq!(map_page_range(None), None, "no map entry at all");
    }

    #[test]
    fn the_page_named_in_a_chunk_is_read_off_its_own_text() {
        let chunk = "# Chapter 1\n\n*Source: book.pdf, pages 5-16*\n\nThe Astor family…";
        assert_eq!(page_from_text(chunk).as_deref(), Some("5-16"));
        // An en dash is folded to the hyphen the rest of the pipeline uses, and the spaces out.
        assert_eq!(page_from_text("…see pages 5 – 16 for the family.").as_deref(), Some("5-16"));
        assert_eq!(page_from_text("nothing here names a page"), None);
        // `content[:500]` is a character slice: a page named past the five hundredth character is
        // not found.
        let far = format!("{} pages 9-10", "x".repeat(500));
        assert_eq!(page_from_text(&far), None);
    }

    #[test]
    fn a_title_falls_back_through_the_heading_to_the_file_name() {
        let dir = std::env::temp_dir().join("cruncher-summarise-entry-title");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the chunks directory");
        std::fs::write(dir.join("chunk_003_The_River_Charter.md"), "# The River Charter\n\n*Source: charter.txt*\n").expect("the chunk");
        std::fs::write(dir.join("chunk_001_Front_matter.md"), "\nno heading here\n").expect("the unheaded chunk");

        let sections = read_sections(&dir, &json!({ "entries": [] })).expect("the chunks read");
        assert_eq!(sections.len(), 2, "both files are chunks");
        // Sorted by name, so the front matter comes first — and with no heading, the file name is the
        // title, exactly as the script derives it.
        assert_eq!(sections[0].title, "001 Front matter");
        assert_eq!(sections[1].title, "The River Charter", "the heading is the title");
        assert_eq!(sections[1].page_range, "?", "no map entry and no page named in the text");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **A topic carries the chapter it belongs to and its own pages** (task `00339`, the reader: *"the LLM needs
    /// to be aware of the chapter boundary"*), and the merged front matter reads its record instead.
    #[test]
    fn a_topic_takes_its_own_record_and_its_own_pages() {
        let dir = std::env::temp_dir().join("cruncher-summarise-entry-topics");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the chunks directory");
        std::fs::write(dir.join("00000_Front matter.md"), "# Cover\n").expect("the front matter");
        std::fs::write(dir.join("00001_INTRODUCTION _ Energy.md"), "## Energy\n\nEnergy is conserved.\n").expect("the topic");
        std::fs::write(dir.join("00002_INTRODUCTION _ Momentum.md"), "## Momentum\n").expect("the topic");

        let map = json!({ "entries": [
            { "title": "Cover", "page_range": "1-1",
              "topics": [ { "title": "Cover", "start_page": 1, "end_page": 1 } ] },
            { "title": "INTRODUCTION", "page_range": "5-7",
              "topics": [
                  { "title": "INTRODUCTION — Energy", "start_page": 5, "end_page": 6 },
                  { "title": "INTRODUCTION — Momentum", "start_page": 7, "end_page": 7 },
              ] },
        ] });

        let sections = read_sections(&dir, &map).expect("the chunks read");

        assert_eq!(sections.len(), 3, "one file each");
        assert_eq!(sections[0].title, "Cover", "the merged front matter reads its record, not a topic");
        assert_eq!(sections[0].page_range, "1-1");
        assert_eq!(sections[1].title, "INTRODUCTION — Energy", "the topic names the chapter it belongs to");
        assert_eq!(sections[1].page_range, "5-6");
        assert_eq!(sections[2].title, "INTRODUCTION — Momentum");
        assert_eq!(sections[2].page_range, "7", "one page is written as one page");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **A topic the model put no box on falls back to its chapter's own range**, because the record holds the
    /// chapter's span and the topic is a part of it — which is **939** of the **1 287** topics on the reference
    /// book.
    #[test]
    fn a_topic_with_no_page_reads_its_chapters_own_range() {
        let dir = std::env::temp_dir().join("cruncher-summarise-entry-unplaced");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the chunks directory");
        std::fs::write(dir.join("00001_Frame_of_Reference.md"), "## Energy\n").expect("the topic");

        let map = json!({ "entries": [
            { "title": "Frame of Reference", "page_range": "9-18",
              "topics": [ { "title": "Frame of Reference — Energy" } ] },
        ] });

        let sections = read_sections(&dir, &map).expect("the chunks read");

        assert_eq!(sections[0].title, "Frame of Reference — Energy");
        assert_eq!(sections[0].page_range, "9-18", "the chapter's own range, not a guess");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **A file past the end of the records takes no record**, and the shortfall is printed rather than absorbed
    /// by landing on whichever record happens to share its position.
    #[test]
    fn more_topics_than_files_takes_the_first_and_says_so() {
        let dir = std::env::temp_dir().join("cruncher-summarise-entry-shortfall");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the chunks directory");
        std::fs::write(dir.join("00001_a.md"), "## a\n").expect("the topic");
        std::fs::write(dir.join("00002_b.md"), "## b\n").expect("the topic");

        let map = json!({ "entries": [
            { "title": "INTRODUCTION", "page_range": "5-7",
              "topics": [
                  { "title": "INTRODUCTION — a", "start_page": 5, "end_page": 6 },
                  { "title": "INTRODUCTION — b", "start_page": 7, "end_page": 7 },
                  { "title": "INTRODUCTION — c", "start_page": 8, "end_page": 8 },
              ] },
        ] });

        let sections = read_sections(&dir, &map).expect("the chunks read");

        assert_eq!(sections.len(), 2, "the files are the limit, not the records");
        assert_eq!(sections[0].title, "INTRODUCTION — a");
        assert_eq!(sections[1].title, "INTRODUCTION — b");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_resolved_path_is_absolute_with_its_dot_components_folded() {
        let cwd = std::env::current_dir().expect("the working directory");
        assert_eq!(resolved(Path::new("a/./b/../c")), cwd.join("a").join("c"));
        assert_eq!(resolved(Path::new("/tmp/x/./y")), PathBuf::from("/tmp/x/y"));
    }
}