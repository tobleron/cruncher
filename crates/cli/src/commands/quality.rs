//! `--quality-report` (task 00244, Phase 6).
//!
//! `DataCruncher.quality_report`: every live entry checked, with the counts a library owner
//! reads — how many are valid, how many carry an integrity manifest, how many chunks exist and
//! how many of them are empty, and how many carry structure or OCR warnings. The exit code is
//! `1` when anything is invalid or any chunk is empty.

use std::path::Path;

use archive::{live_entries, validity::entry_valid};

const RULE: &str = "============================================================";

/// Entries whose `map.yaml` records warnings.
fn warns(entry: &Path) -> bool {
    let Ok(members) = archive::resolve(entry) else { return false };
    let Some(bytes) = members.get("map.yaml") else { return false };
    let Ok(text) = std::str::from_utf8(bytes) else { return false };
    let Ok(document) = serde_yaml::from_str::<serde_yaml::Value>(text) else { return false };
    document
        .get("warnings")
        .and_then(|warnings| warnings.as_sequence())
        .is_some_and(|warnings| !warnings.is_empty())
}

pub fn run(archive_dir: &Path) -> bool {
    let entries = live_entries(archive_dir);
    let mut valid_count = 0;
    let mut invalid: Vec<String> = Vec::new();
    let mut manifest_count = 0;
    let mut total_chunks = 0;
    let mut empty_chunks = 0;
    let mut warning_archives = 0;

    for entry in &entries {
        if entry_valid(entry, None) {
            valid_count += 1;
        } else {
            invalid.push(entry.file_name().unwrap_or_default().to_string_lossy().into_owned());
        }
        if entry.join("integrity.json").is_file() {
            manifest_count += 1;
        }
        if let Ok(members) = archive::resolve(entry) {
            for (path, bytes) in &members.0 {
                if archive::is_derived_chunk(path) {
                    total_chunks += 1;
                    if bytes.iter().all(|byte| byte.is_ascii_whitespace()) {
                        empty_chunks += 1;
                    }
                }
            }
        }
        if warns(entry) {
            warning_archives += 1;
        }
    }

    let total = entries.len();
    println!("\n{RULE}");
    println!("Archive Quality Report");
    println!("{RULE}");
    println!("  Total archives: {total}");
    println!("  Valid archives: {valid_count}");
    println!("  Invalid/incomplete: {}", invalid.len());
    for name in &invalid {
        println!("    - {name}");
    }
    println!("  With integrity.json: {manifest_count}/{total}");
    println!("  Total chunks: {total_chunks} (empty: {empty_chunks})");
    println!("  Archives with structure/OCR warnings: {warning_archives}");

    invalid.is_empty() && empty_chunks == 0
}