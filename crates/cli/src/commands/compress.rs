//! `--compress-archive` (task 00244, Phase 6).
//!
//! `archive_store.migrate_archive_to_compressed` (task `033`): pack an uncompressed entry into
//! `payload.lzma` + `manifest.json`, **verify the result before dropping the loose files**, and
//! roll the payload back if verification fails. `--dry-run` packs, verifies, then discards — so
//! a preview proves the pack works rather than assuming it, and leaves the entry untouched.
//!
//! The pack itself is `archive::writer::compress_entry`; what is here is the order of operations
//! around it, which is the part that decides whether data can be lost.

use std::path::{Path, PathBuf};

use anyhow::Result;
use crate::commands::exit_code;

use archive::{is_compressed, validity::entry_valid, writer};

/// What one entry's migration decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub status: String,
    pub message: String,
}

fn discard(entry_dir: &Path) {
    for name in ["payload.lzma", "manifest.json"] {
        let _ = std::fs::remove_file(entry_dir.join(name));
    }
}

pub fn entry(entry_dir: &Path, dry_run: bool) -> Outcome {
    if !entry_dir.is_dir() {
        return Outcome { status: "error".into(), message: format!("archive not found: {}", entry_dir.display()) };
    }
    if is_compressed(entry_dir) {
        return Outcome { status: "skipped".into(), message: "already compressed".into() };
    }
    if !entry_valid(entry_dir, None) {
        return Outcome { status: "error".into(), message: "archive invalid before migration".into() };
    }

    // Pack first, with the loose files still in place: they are the only copy until the payload is
    // known good, and `is_compressed` now reports true, so the verification below reads the
    // payload rather than the directory it sits in.
    if let Err(error) = writer::pack_entry(entry_dir, 6) {
        discard(entry_dir);
        return Outcome { status: "error".into(), message: format!("could not pack archive: {error}") };
    }

    // Verify before the loose files go: the payload is the only copy once they are removed.
    if !entry_valid(entry_dir, None) {
        discard(entry_dir);
        return Outcome { status: "error".into(), message: "compressed archive failed verification".into() };
    }
    if dry_run {
        // Nothing committed: the payload was a proof, so it goes and the entry stays as it was.
        discard(entry_dir);
        return Outcome { status: "ok".into(), message: "dry-run: archive would be compressed".into() };
    }
    if let Err(error) = writer::remove_loose_artefacts(entry_dir) {
        discard(entry_dir);
        return Outcome { status: "error".into(), message: format!("could not retire the loose files: {error}") };
    }
    Outcome { status: "ok".into(), message: "archive compressed".into() }
}

/// The command, over one entry or `all`.
pub fn run(archive_dir: &Path, name: &str, dry_run: bool) -> Result<i32> {
    let targets: Vec<PathBuf> = if name == "all" {
        let entries = archive::live_entries(archive_dir);
        if entries.is_empty() {
            println!("  No archives found to migrate");
            return Ok(0);
        }
        println!(
            "Migrating {} archive(s) to compressed format{}",
            entries.len(),
            if dry_run { " (dry-run)" } else { "" }
        );
        entries
    } else {
        vec![archive_dir.join(name)]
    };

    let mut migrated = 0;
    let mut failed = 0;
    let mut skipped = 0;
    for target in &targets {
        let label = target.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let outcome = entry(target, dry_run);
        match outcome.status.as_str() {
            "ok" => migrated += 1,
            "error" => failed += 1,
            _ => skipped += 1,
        }
        if name == "all" {
            println!("  [{label}] {}: {}", outcome.status, outcome.message);
        } else {
            println!("[{label}] {}: {}", outcome.status, outcome.message);
        }
    }
    if name == "all" {
        println!("\n  Summary: {migrated} migrated, {failed} failed, {skipped} skipped");
    }
    Ok(exit_code(failed == 0))
}