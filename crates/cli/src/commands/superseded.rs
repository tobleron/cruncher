//! `--cleanup-superseded` and `--prune-superseded` (task 00244, Phase 6).
//!
//! `data/archive/supersession.py`. Two different operations on the same store:
//!
//! - **cleanup** works forward, over the live library: within a checksum group the entry with
//!   the most chunks is canonical (ties by name) and the rest move under
//!   `data/archive/_superseded/<checksum>/<timestamp>/`, each with a `supersession.json`.
//! - **prune** works back, over the store: a bucket whose checksum still has a live entry is a
//!   secondary copy and can go; a bucket with **no** live counterpart is the only case where
//!   pruning could lose a document, so it is reported and kept (task `00114`).
//!
//! Both are previews unless the caller asks for the move, and `--dry-run` is the preview.

use std::path::{Path, PathBuf};

use anyhow::Result;
use crate::commands::exit_code;

use archive::parse_cksum;

/// Group the live library by checksum, in listed order.
fn checksum_groups(archive_dir: &Path) -> Vec<(String, Vec<PathBuf>)> {
    let mut groups: Vec<(String, Vec<PathBuf>)> = Vec::new();
    for entry in archive::live_entries(archive_dir) {
        let Some(cksum) = parse_cksum(entry.join("cksum")) else { continue };
        match groups.iter_mut().find(|(digest, _)| *digest == cksum.digest) {
            Some((_, members)) => members.push(entry),
            None => groups.push((cksum.digest, vec![entry])),
        }
    }
    groups
}

fn chunk_count(entry: &Path) -> usize {
    std::fs::read_dir(entry.join("chunks_adoc"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|child| child.path().extension().map(|ext| ext == "md").unwrap_or(false))
                .count()
        })
        .unwrap_or(0)
}

/// Move an entry out of the library, recording who replaced it. Shared with the ingest
/// driver, which supersedes an existing entry before publishing a replacement (task 00244).
pub(crate) fn supersede(archive_dir: &Path, entry: &Path, checksum: &str, replaced_by: &str, reason: &str) -> std::io::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_micros())
        .unwrap_or_default();
    let destination = archive_dir.join("_superseded").join(checksum).join(stamp.to_string()).join(
        entry.file_name().unwrap_or_default(),
    );
    std::fs::create_dir_all(destination.parent().expect("a parent"))?;
    std::fs::rename(entry, &destination)?;
    let record = serde_json::json!({
        "checksum": checksum,
        "superseded_at": stamp.to_string(),
        "superseded_by": replaced_by,
        "reason": reason,
        "previous_name": entry.file_name().unwrap_or_default().to_string_lossy(),
    });
    let mut payload = serde_json::to_vec_pretty(&record)?;
    payload.push(b'\n');
    std::fs::write(destination.join("supersession.json"), payload)?;
    Ok(destination)
}

/// `--cleanup-superseded`.
pub fn cleanup(archive_dir: &Path, dry_run: bool) -> Result<i32> {
    let groups = checksum_groups(archive_dir);
    let duplicate_groups = groups.iter().filter(|(_, entries)| entries.len() >= 2).count();
    println!("Checksum groups: {} (duplicate: {duplicate_groups})", groups.len());

    let mut planned = 0;
    let mut moved = 0;
    let mut errors = 0;
    for (checksum, entries) in &groups {
        if entries.len() < 2 {
            continue;
        }
        // Most chunks is canonical, ties by name — `min(entries, key=(-chunks, name))`.
        let mut ordered = entries.clone();
        ordered.sort_by(|left, right| {
            chunk_count(right)
                .cmp(&chunk_count(left))
                .then_with(|| left.file_name().cmp(&right.file_name()))
        });
        let canonical = &ordered[0];
        for entry in entries.iter().skip(1) {
            planned += 1;
            println!(
                "  [{}] {} -> superseded by {}",
                if dry_run { "preview" } else { "moved" },
                entry.file_name().unwrap_or_default().to_string_lossy(),
                canonical.file_name().unwrap_or_default().to_string_lossy()
            );
            if !dry_run {
                match supersede(archive_dir, entry, checksum, &canonical.file_name().unwrap_or_default().to_string_lossy(), "duplicate checksum cleanup") {
                    Ok(_) => moved += 1,
                    Err(error) => {
                        errors += 1;
                        println!("  [error] {}: {error}", entry.file_name().unwrap_or_default().to_string_lossy());
                    }
                }
            }
        }
    }
    println!("  Summary: {planned} planned, {moved} moved, {errors} error(s)");
    Ok(exit_code(errors == 0))
}

fn tree_size(path: &Path) -> u64 {
    let metadata = std::fs::metadata(path).ok();
    match metadata {
        Some(metadata) if metadata.is_dir() => std::fs::read_dir(path)
            .map(|entries| entries.filter_map(Result::ok).map(|child| tree_size(&child.path())).sum())
            .unwrap_or(0),
        Some(metadata) => metadata.len(),
        None => 0,
    }
}

/// `--prune-superseded`.
pub fn prune(archive_dir: &Path, dry_run: bool) -> Result<i32> {
    let live: Vec<String> = checksum_groups(archive_dir).into_iter().map(|(checksum, _)| checksum).collect();
    let store = archive_dir.join("_superseded");
    let mut rows: Vec<(String, Vec<String>, u64, bool)> = Vec::new();
    let mut total_bytes = 0u64;

    if store.is_dir() {
        let mut buckets: Vec<PathBuf> = std::fs::read_dir(&store)
            .map(|entries| entries.filter_map(Result::ok).map(|child| child.path()).filter(|path: &PathBuf| path.is_dir()).collect())
            .unwrap_or_default();
        buckets.sort();
        for bucket in &buckets {
            let checksum = bucket.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let mut entries: Vec<String> = std::fs::read_dir(bucket)
                .map(|stamps| {
                    stamps
                        .filter_map(Result::ok)
                        .filter(|stamp| stamp.path().is_dir())
                        .flat_map(|stamp| {
                            std::fs::read_dir(stamp.path())
                                .map(|children| {
                                    children
                                        .filter_map(Result::ok)
                                        .filter(|child| child.path().is_dir())
                                        .map(|child| child.file_name().to_string_lossy().into_owned())
                                        .collect::<Vec<String>>()
                                })
                                .unwrap_or_default()
                        })
                        .collect()
                })
                .unwrap_or_default();
            entries.sort();
            let size = tree_size(bucket);
            let has_live = live.iter().any(|live_checksum| live_checksum.eq_ignore_ascii_case(&checksum));
            total_bytes += size;
            rows.push((checksum, entries, size, has_live));
        }
    }

    let mut pruned: Vec<String> = Vec::new();
    let mut kept_no_live: Vec<String> = Vec::new();
    let mut pruned_bytes = 0u64;
    let mut errors = 0;

    for (checksum, entries, size, has_live) in &rows {
        let state = if !*has_live {
            "kept (no live counterpart)"
        } else if dry_run {
            "preview"
        } else {
            "pruned"
        };
        let suffix = if entries.is_empty() { String::new() } else { format!(": {}", entries.join(", ")) };
        println!(
            "  [{state}] {}… {} entr(ies), {size} bytes{suffix}",
            &checksum[..12.min(checksum.len())],
            entries.len()
        );
        if !*has_live {
            kept_no_live.push(checksum.clone());
            continue;
        }
        pruned.push(checksum.clone());
        pruned_bytes += *size;
        if !dry_run {
            let bucket = store.join(checksum);
            if let Err(error) = std::fs::remove_dir_all(&bucket) {
                errors += 1;
                println!("  [error] {checksum}: {error}");
            }
        }
    }

    let would_be = if dry_run { "would be " } else { "" };
    println!(
        "  Summary: {} checksum bucket(s), {total_bytes} bytes total; {} bucket(s) {would_be}pruned ({pruned_bytes} bytes), {} kept (no live counterpart), {errors} error(s)",
        rows.len(),
        pruned.len(),
        kept_no_live.len()
    );
    Ok(exit_code(errors == 0))
}