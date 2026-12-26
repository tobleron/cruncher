//! `--build-index` (task 00244, Phase 6).
//!
//! `archive_store.build_archive_search_index` (task `069`): read every chunk of an entry —
//! resolving a compressed payload first — build the BM25 index, and write
//! `search_index.json` atomically. Idempotent: an entry whose written index already matches the
//! rebuilt one is reported `unchanged` and left alone. `--dry-run` reports `planned`.
//!
//! The index is **derived, not source**: `search_index.json` is gitignored and a clone without
//! one still verifies, so rebuilding it is the normal thing to do rather than a repair.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use crate::commands::exit_code;

use archive::{is_compressed, resolve};

/// What one entry's index build decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub status: String,
    pub message: String,
    pub num_docs: Option<usize>,
}

fn chunk_documents(members: &archive::Members) -> Vec<(String, String)> {
    let mut names: Vec<&String> = members
        .0
        .keys()
        .filter(|path| archive::is_derived_chunk(path))
        .collect();
    names.sort();
    names
        .iter()
        .map(|path| {
            let name = path.rsplit('/').next().unwrap_or(path).to_string();
            let bytes = members.get(path).unwrap_or(&[]);
            (name, String::from_utf8_lossy(bytes).into_owned())
        })
        .collect()
}

/// One entry, in the shape `build_archive_search_index` returns.
pub fn entry(entry_dir: &Path, dry_run: bool) -> Outcome {
    let members = match resolve(entry_dir) {
        Ok(members) => members,
        Err(error) => return Outcome { status: "error".into(), message: format!("corrupt archive: {error}"), num_docs: None },
    };
    let documents = chunk_documents(&members);
    if documents.is_empty() && !entry_dir.join("chunks_adoc").is_dir() && !is_compressed(entry_dir) {
        return Outcome { status: "error".into(), message: "no chunks directory".into(), num_docs: None };
    }
    if documents.is_empty() {
        return Outcome { status: "skipped".into(), message: "no chunks".into(), num_docs: None };
    }

    let index = search::build(&documents);
    // Sorted keys, `ensure_ascii` strings and Python's float shape — `search::to_json_sorted`
    // writes what `json.dumps(index, indent=2, sort_keys=True)` writes. The file is compared
    // byte for byte, so the shape is part of the contract, not a detail.
    let serialized = search::to_json_sorted(&index);
    let destination = entry_dir.join("search_index.json");
    let existing = std::fs::read_to_string(&destination).ok();
    // Either with or without the trailing newline counts as unchanged: both shapes have been
    // written by one path or the other.
    let without_newline = serialized.trim_end_matches('\n').to_string();
    let matches = existing.as_deref() == Some(serialized.as_str()) || existing.as_deref() == Some(without_newline.as_str());

    // **The integrity manifest is refreshed whether or not the index moved**, and the measurement is
    // `00326`: the map's titles settle, `search_index.json` comes back byte-identical because the BM25 index is
    // built from the chunk bodies and not from the names, so the early return below skipped the refresh and
    // `integrity.json` kept the **previous** `map.yaml` digest. `--verify-archive` then reported *"Archive is
    // incomplete or corrupt"* on an entry whose every chunk matched. `AGENTS.md` already says the command "is
    // idempotent and refreshes `integrity.json`", which was true only when the index changed.
    //
    // It runs **after** the bytes have landed, on every path that writes them — one step later than the fix
    // above, measured on the reference book: refreshed before the write, the manifest hashed the *previous*
    // `search_index.json`, so `--verify-archive` reported the entry corrupt over **1** mismatched file of
    // **514** with **0** missing. A `--dry-run` writes nothing and refreshes nothing.
    let refresh = || {
        if !is_compressed(entry_dir) && entry_dir.join("integrity.json").is_file() {
            let _ = archive::writer::write_integrity_manifest(entry_dir);
        }
    };

    if matches {
        refresh();
        return Outcome { status: "unchanged".into(), message: String::new(), num_docs: Some(index.num_docs) };
    }
    if dry_run {
        return Outcome { status: "planned".into(), message: String::new(), num_docs: Some(index.num_docs) };
    }

    let temporary = entry_dir.join(format!(".search_index.{}.tmp", std::process::id()));
    if let Err(error) = std::fs::write(&temporary, &serialized)
        .and_then(|_| std::fs::rename(&temporary, &destination))
    {
        let _ = std::fs::remove_file(&temporary);
        return Outcome { status: "error".into(), message: error.to_string(), num_docs: Some(index.num_docs) };
    }
    refresh();
    Outcome { status: "built".into(), message: String::new(), num_docs: Some(index.num_docs) }
}


/// The command, over one entry or `all`, printing per-entry lines and a summary.
pub fn run(archive_dir: &Path, name: &str, dry_run: bool) -> Result<i32> {
    let targets: Vec<std::path::PathBuf> = if name == "all" {
        archive::live_entries(archive_dir)
    } else {
        vec![archive_dir.join(name)]
    };

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for target in &targets {
        let label = target.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let outcome = entry(target, dry_run);
        *counts.entry(outcome.status.clone()).or_insert(0) += 1;
        let suffix = outcome
            .num_docs
            .filter(|count| *count > 0)
            .map_or(String::new(), |count| format!(" ({count} chunks)"));
        println!("  [{label}] {}: {}{suffix}", outcome.status, outcome.message);
    }
    let summary: Vec<String> = counts.iter().map(|(status, count)| format!("{count} {status}")).collect();
    println!("  Summary: {}", summary.join(", "));
    Ok(exit_code(!counts.contains_key("error")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest is refreshed **after** the index lands, so it names the bytes the entry now
    /// holds. Refreshed before the write it hashed the *previous* `search_index.json`, and
    /// `--verify-archive` reported the entry corrupt over **1** mismatched file of **514**.
    #[test]
    fn a_built_index_leaves_the_manifest_matching_what_is_on_disk() {
        let directory = std::env::temp_dir().join("cruncher-index-integrity");
        let _ = std::fs::remove_dir_all(&directory);
        // **The index reads the derived copy** (task `00336`, leg C), so the fixture carries it: `chunks_md/*.md` is
        // what the chat, the index and the app read, and `chunks_adoc/*.adoc` is the reader's own view.
        std::fs::create_dir_all(directory.join("chunks_md")).expect("the derived directory");
        std::fs::write(directory.join("chunks_md/a.md"), "# The River\n\nBody text.").expect("the chunk");
        archive::writer::write_integrity_manifest(&directory).expect("the manifest");
        std::fs::write(directory.join("search_index.json"), "{}\n").expect("a previous index");

        let outcome = entry(&directory, false);
        assert_eq!(outcome.status, "built", "the index moved, so the entry is built");

        let manifest: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(directory.join("integrity.json")).expect("the manifest"),
        ).expect("the manifest parses");
        let recorded = manifest["files"]["search_index.json"].as_str().expect("the index is named in the manifest");
        let on_disk = std::fs::read(directory.join("search_index.json")).expect("the index");
        assert_eq!(recorded, archive::sha256_of(&on_disk).as_str(), "the manifest names the bytes now on disk");
        let _ = std::fs::remove_dir_all(&directory);
    }
}
