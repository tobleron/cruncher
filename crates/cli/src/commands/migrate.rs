//! `--migrate-cksum` (task 00244, Phase 6).
//!
//! `archive_store.migrate_cksum`: rewrite a legacy `cksum` so it names the archived
//! `original.<ext>`, non-destructively under `--dry-run`. A bare-digest manifest is repairable
//! (task `0106`) because the archived original is discoverable from the entry itself; anything
//! else stays an error. The write goes through a temporary file and a rename, and the integrity
//! manifest is refreshed in the same pass when one is present.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use crate::commands::exit_code;

use archive::{parse_cksum, resolve, sha256_of};

/// What one entry's migration decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub status: String,
    pub message: String,
}

fn original_of(entry: &Path) -> Option<String> {
    let members = resolve(entry).ok()?;
    let originals: Vec<&String> = members
        .0
        .keys()
        .filter(|path| path.starts_with("original.") && !path.contains('/'))
        .collect();
    match originals.len() {
        1 => Some((*originals[0]).clone()),
        _ => None,
    }
}

/// One entry, in the shape `migrate_cksum` returns.
pub fn entry(archive_dir: &Path, name: &str, dry_run: bool) -> Outcome {
    let entry_dir = archive_dir.join(name);
    if !entry_dir.is_dir() {
        return Outcome { status: "error".into(), message: format!("archive not found: {name}") };
    }
    let parsed = parse_cksum(entry_dir.join("cksum"));
    let (digest, recorded) = match parsed {
        Some(cksum) => (cksum.digest, cksum.filename),
        None => return Outcome { status: "error".into(), message: "invalid or missing cksum manifest".into() },
    };
    let Some(original) = original_of(&entry_dir) else {
        return Outcome { status: "error".into(), message: "expected exactly one original.* file".into() };
    };
    let members = match resolve(&entry_dir) {
        Ok(members) => members,
        Err(error) => return Outcome { status: "error".into(), message: format!("corrupt archive: {error}") },
    };
    if sha256_of(members.get(&original).unwrap_or(&[])) != digest {
        return Outcome { status: "error".into(), message: "original checksum does not match cksum".into() };
    }

    let line = format!("{digest}  {original}\n");
    let current = std::fs::read_to_string(entry_dir.join("cksum")).unwrap_or_default();
    if current == line {
        return Outcome { status: "skipped".into(), message: "cksum already names the archived original".into() };
    }
    if dry_run {
        return Outcome {
            status: "planned".into(),
            message: format!("{:?} -> {:?}", recorded, original),
        };
    }

    let cksum_path = entry_dir.join("cksum");
    let temporary = entry_dir.join(format!(".cksum.{}.tmp", std::process::id()));
    if let Err(error) = std::fs::write(&temporary, &line)
        .and_then(|_| std::fs::rename(&temporary, &cksum_path))
    {
        let _ = std::fs::remove_file(&temporary);
        return Outcome { status: "error".into(), message: format!("could not update cksum: {error}") };
    }

    refresh_manifest(&entry_dir, &cksum_path)
        .unwrap_or_else(|| Outcome { status: "ok".into(), message: format!("cksum now names {original}") })
}

/// Refresh the `cksum` digest recorded in `integrity.json`, when the entry carries one.
fn refresh_manifest(entry_dir: &Path, cksum_path: &Path) -> Option<Outcome> {
    let manifest_path = entry_dir.join("integrity.json");
    if !manifest_path.is_file() {
        return None;
    }
    let mut manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&manifest_path).ok()?).ok()?;
    let files = manifest.get_mut("files").and_then(|files| files.as_object_mut());
    let files = files?;
    files.insert("cksum".to_string(), serde_json::Value::String(sha256_of(&std::fs::read(cksum_path).ok()?)));
    let bytes = serde_json::to_vec_pretty(&manifest).ok()?;
    let mut payload = bytes;
    payload.push(b'\n');
    let temporary = entry_dir.join(format!(".integrity.{}.tmp", std::process::id()));
    std::fs::write(&temporary, &payload).ok()?;
    std::fs::rename(&temporary, &manifest_path).ok()?;
    None
}

/// The command, over one entry or `all`, printing per-entry lines and a summary.
pub fn run(archive_dir: &Path, name: &str, dry_run: bool) -> Result<i32> {
    let names: Vec<String> = if name == "all" {
        archive::live_entries(archive_dir)
            .iter()
            .map(|entry| entry.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    } else {
        vec![name.to_string()]
    };
    if names.is_empty() {
        println!("  No archives found to migrate");
        return Ok(0);
    }

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for entry_name in &names {
        let outcome = entry(archive_dir, entry_name, dry_run);
        *counts.entry(outcome.status.clone()).or_insert(0) += 1;
        println!("  [{entry_name}] {}: {}", outcome.status, outcome.message);
    }
    let summary: Vec<String> = counts.iter().map(|(status, count)| format!("{count} {status}")).collect();
    println!("  Summary: {}", summary.join(", "));
    Ok(exit_code(!counts.contains_key("error")))
}