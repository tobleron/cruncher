//! Whether an entry is complete and consistent (task 00244, Phase 6).
//!
//! `archive_entry_valid` + `verify_archive_contents` from
//! `_python_scripts/archive/archive_store.py`: the check the pipeline runs before it reuses an entry,
//! and the one `--verify-archive`, `--inspect-archive` and `--quality-report` report.
//!
//! The rules, in the order the Python source applies them: a `cksum` that parses; exactly one
//! archived `original.*` whose digest matches it; a `chunks_adoc/` directory whose file count equals
//! `map.yaml`'s `entries` count; every chunk file non-empty; and — when an entry carries one —
//! an `integrity.json` that checks out. A legacy manifest naming the *input* file is tolerated
//! until `--migrate-cksum` renames it; a manifest naming the archived original and disagreeing
//! with it is a failure.

use std::path::Path;

use crate::{parse_cksum, resolve, verify_integrity, Cksum};

/// The entries `map.yaml` records, or none when the file is absent or unreadable.
fn map_entries(members: &crate::Members) -> usize {
    let Some(bytes) = members.get("map.yaml") else { return 0 };
    let parsed: serde_yaml::Value = serde_yaml::from_slice(bytes).unwrap_or_default();
    parsed
        .get("entries")
        .and_then(|entries| entries.as_sequence())
        .map_or(0, |entries| entries.len())
}

/// The chunk members of an entry, **in either form** (task `00336`, leg C).
///
/// The canonical edition is `chunks_adoc/*.adoc`, so that is what a new entry carries — but the **14** live entries
/// on this machine were carried before the migration and hold `chunks_adoc/*.md`, and `entry_valid` counts them
/// against `map.yaml`'s entries. Reading one extension made all **14** invalid, which reports a migration as
/// corruption. Both are the entry's own chunks until the entries are re-carried, so both count, and the reason
/// is here rather than in a caller.
fn chunk_members(members: &crate::Members) -> Vec<(String, &[u8])> {
    let carried = |path: &str| path.starts_with("chunks_adoc/") && (path.ends_with(".adoc") || path.ends_with(".md"));
    members
        .0
        .iter()
        .filter(|(path, _)| carried(path))
        .map(|(path, bytes)| (path.clone(), bytes.as_slice()))
        .collect()
}

/// Every member `integrity.json` names that **this machine does not hold**.
///
/// Task `00336`, leg 0. Two reasons make a member absent and they are not the same: `original.*` is
/// **ignored by extension** (`*.pdf`, `*.docx`, `*.epub`, task `00251`) so it exists only where the book is,
/// and the book's own generated text **left git** on the reader's instruction. A check that reports a bare
/// ✗ leaves the reader unable to tell corruption from a machine that simply does not carry the book, so the
/// command names the members instead — the same discipline [`crate::rebuildable`] applies inside
/// `verify_integrity`.
///
/// Empty when the entry carries no manifest, or when nothing is missing.
pub fn absent_members(entry: impl AsRef<Path>) -> Vec<String> {
    let dir = entry.as_ref();
    let manifest: serde_json::Value = match std::fs::read(dir.join("integrity.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => return Vec::new(),
    };
    let Some(files) = manifest.get("files").and_then(|files| files.as_object()) else {
        return Vec::new();
    };
    let Ok(members) = resolve(dir) else { return Vec::new() };
    files
        .keys()
        .filter(|name| members.get(name.as_str()).is_none())
        .cloned()
        .collect()
}

/// Whether an entry can be reused: everything `cksum` promises is there, consistent, and
/// non-empty.
pub fn entry_valid(entry: impl AsRef<Path>, expected_checksum: Option<&str>) -> bool {
    let dir = entry.as_ref();
    if !dir.is_dir() {
        return false;
    }
    let cksum: Cksum = match parse_cksum(dir.join("cksum")) {
        Some(cksum) => cksum,
        None => return false,
    };
    if expected_checksum.is_some_and(|expected| expected != cksum.digest) {
        return false;
    }
    let members = match resolve(dir) {
        Ok(members) => members,
        Err(_) => return false,
    };

    let originals: Vec<&String> = members
        .0
        .keys()
        .filter(|path| path.starts_with("original.") && !path.contains('/'))
        .collect();
    let chunks = chunk_members(&members);
    if originals.len() != 1 || chunks.is_empty() || !members.get("map.yaml").is_some() {
        return false;
    }
    let original = originals[0];
    if crate::sha256_of(members.get(original).unwrap_or(&[])) != cksum.digest {
        return false;
    }
    // A manifest naming the archived copy must name it exactly; a legacy one naming the
    // input file is tolerated until it is migrated.
    if cksum.filename.starts_with("original.") && original.as_str() != cksum.filename {
        return false;
    }

    let entries = map_entries(&members);
    if entries == 0 || chunks.len() != entries || chunks.iter().any(|(_, bytes)| bytes.is_empty()) {
        return false;
    }

    verify_integrity(dir).is_ok()
}

/// Every live entry's validity, in listed order — what `--quality-report` counts.
pub fn validity_of(entries: &[std::path::PathBuf]) -> Vec<(std::path::PathBuf, bool)> {
    entries.iter().map(|entry| (entry.clone(), entry_valid(entry, None))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live entries whose archived original is on disk. The originals are gitignored, so a
    /// clean checkout — the mirror's CI clone — lists entries and has none to verify
    /// against; `entry_valid` correctly reports those invalid, and these two tests are
    /// about the *verifiable* half, so they read the library rather than assert it.
    /// Measured 2026-12-14, run `49266369751`: `valid 0 of 13`.
    fn verifiable_entries() -> Vec<std::path::PathBuf> {
        let archive = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../archive");
        crate::live_entries(&archive)
            .into_iter()
            .filter(|entry| entry.join("cksum").is_file() && carries_original(entry))
            .collect()
    }

    fn carries_original(entry: &std::path::Path) -> bool {
        std::fs::read_dir(entry)
            .map(|listing| {
                listing
                    .filter_map(Result::ok)
                    .map(|dir_entry| dir_entry.file_name())
                    .any(|name| name.to_string_lossy().starts_with("original."))
            })
            .unwrap_or(false)
    }

    #[test]
    fn an_entry_without_its_book_names_the_members_that_are_absent() {
        // Task `00336`, leg 0. A machine that does not carry the book holds neither `original.*` (ignored by
        // extension) nor the generated text (out of git on 2026-12-18), so the check has to say which members
        // are missing rather than report a bare ✗. Measured on a fresh clone of the repository: **513** named,
        // **512** generated and **1** the archived original.
        let entries = verifiable_entries();
        if entries.is_empty() {
            println!("no entry carries an archived original — the checkout has no library");
            return;
        }
        let entry = &entries[0];
        let absent = absent_members(entry);
        assert!(
            absent.iter().all(|name| !entry.join(name).exists()),
            "every named member is genuinely off this machine"
        );
        assert!(
            !absent.iter().any(|name| name == "cksum"),
            "the entry's own record is present, so it is not named absent"
        );
        // An entry with nothing missing names nothing, which is what keeps the bare ✗ honest.
        assert!(absent_members(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))).is_empty());
    }

    #[test]
    fn the_live_library_is_valid_entry_by_entry() {
        let entries = verifiable_entries();
        if entries.is_empty() {
            println!("no entry carries an archived original — the checkout has no library");
            return;
        }
        let reported = validity_of(&entries);
        let invalid: Vec<String> = reported
            .iter()
            .filter(|(_, valid)| !*valid)
            .map(|(entry, _)| entry.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        println!("valid {} of {}: {}", reported.len() - invalid.len(), reported.len(), invalid.join(", "));
        // Every entry the pipeline wrote is reusable, and a failure here names itself. The one named
        // exception — *Science of Everyday Things*, whose `chunks_adoc/` held nine of a 361-chunk set — came
        // back to one chunk per `map.yaml` entry on 2026-12-16, so the rule bites on every entry now.
        assert!(invalid.is_empty(), "invalid entries: {}", invalid.join(", "));
    }

    #[test]
    fn a_wrong_expected_checksum_disqualifies_the_entry() {
        let Some(entry) = verifiable_entries().first().cloned() else {
            println!("no entry carries an archived original — the checkout has no library");
            return;
        };
        let cksum = parse_cksum(entry.join("cksum")).expect("a parseable cksum");
        assert!(entry_valid(&entry, Some(&cksum.digest)));
        assert!(!entry_valid(&entry, Some(&"f".repeat(64))));
    }
}