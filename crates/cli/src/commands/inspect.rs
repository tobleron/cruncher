//! `--inspect-archive` (task 00244, Phase 6).
//!
//! `archive_store.inspect_archive`: what an entry claims — its document, checksum, whether it
//! carries an integrity manifest, how the structure was detected, how much of the extraction
//! needed OCR, any warnings, and every section with its page range.
//!
//! `map.yaml` is read with `serde_yaml`, whose document shape differs from PyYAML's in ways
//! that matter here only for values, not for these keys.

use std::path::Path;

use archive::{parse_cksum, resolve, validity::entry_valid};
use serde_json::{Map, Value};

const RULE: &str = "============================================================";

fn map_document(entry: &Path) -> Option<Map<String, Value>> {
    let members = resolve(entry).ok()?;
    let bytes = members.get("map.yaml")?;
    let text = std::str::from_utf8(bytes).ok()?;
    // `map.yaml` is read straight into the JSON value shape the report prints: serde_yaml is a
    // deserializer, so `serde_json::Value` is a valid target and no conversion pass is needed.
    let document: Value = serde_yaml::from_str(text).ok()?;
    document.as_object().cloned()
}

fn field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    object.get(key)
}

fn text(object: &Map<String, Value>, key: &str, fallback: &str) -> String {
    field(object, key).and_then(Value::as_str).unwrap_or(fallback).to_string()
}

/// A value printed the way an f-string prints it: a string bare, anything else as JSON.
fn printed(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn count(object: &Map<String, Value>, key: &str) -> usize {
    field(object, key).and_then(Value::as_array).map_or(0, Vec::len)
}

pub fn run(archive_dir: &Path, name: &str) -> bool {
    let entry = archive_dir.join(name);
    if !entry.exists() {
        println!("  ✗ Archive not found: {name}");
        return false;
    }
    let valid = entry_valid(&entry, None);
    let document = map_document(&entry).unwrap_or_default();
    let checksum = parse_cksum(entry.join("cksum")).map_or_else(|| "missing/invalid".to_string(), |cksum| cksum.digest);

    println!("\n{RULE}");
    println!("Archive Inspection: {name}");
    println!("{RULE}");
    println!("  Valid: {}", if valid { "yes" } else { "no" });
    println!("  Document: {}", text(&document, "document", name));
    println!("  Checksum: {checksum}");
    println!(
        "  Integrity manifest: {}",
        if entry.join("integrity.json").is_file() { "yes" } else { "no (legacy)" }
    );

    if let Some(structure) = field(&document, "structure_detection").and_then(Value::as_object) {
        println!("  Structure method: {}", text(structure, "method", "unknown"));
        if let Some(confidence) = field(structure, "confidence") {
            println!("  Confidence: {}", printed(confidence));
        }
    }
    if let Some(quality) = field(&document, "extraction_quality").and_then(Value::as_object) {
        let checked = field(quality, "checked_pages").and_then(Value::as_i64).unwrap_or(0);
        let ocr = count(quality, "ocr_pages");
        let remaining = count(quality, "remaining_image_only_pages");
        let image_only = if field(quality, "remaining_image_only_pages").is_some() {
            remaining
        } else {
            count(quality, "image_only_pages")
        };
        println!("  Checked pages: {checked}, OCR pages: {ocr}, Remaining image-only: {image_only}");
    }

    let warnings = field(&document, "warnings").and_then(Value::as_array);
    if warnings.map(|list| !list.is_empty()).unwrap_or(false) {
        println!("  Warnings:");
        for warning in warnings.expect("checked above") {
            println!("    - {}", printed(warning));
        }
    }

    let entries = field(&document, "entries").and_then(Value::as_array).cloned().unwrap_or_default();
    println!("  Sections ({}):", entries.len());
    for (index, entry_record) in entries.iter().enumerate() {
        let record = entry_record.as_object();
        let title = record.and_then(|record| field(record, "title")).and_then(Value::as_str).unwrap_or("Untitled");
        let location = record
            .and_then(|record| field(record, "page_range"))
            .or_else(|| record.and_then(|record| field(record, "source_range")))
            .map(|value| match value {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            })
            .unwrap_or_else(|| "?".to_string());
        println!("    {:03}. {title} ({location})", index + 1);
    }
    valid
}

