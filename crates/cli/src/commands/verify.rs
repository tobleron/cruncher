//! `--verify-archive` and `--verify-checksum` (task 00244, Phase 6).
//!
//! Two different questions, both from `archive_store`: is the *entry* complete and consistent,
//! and does the *archived original* still hash to what `cksum` records. The second is the
//! `sha256sum -c cksum` check for entries whose named file is not a plain file on disk — above
//! all compressed ones, whose `original.*` lives inside `payload.lzma` (task `00205`).

use std::path::Path;

use archive::{is_compressed, parse_cksum, resolve, verify_checksum, verify_integrity, Integrity};

/// `--verify-archive`: entry integrity, in the shape the Python command prints.
pub fn archive(archive_dir: &Path, name: &str) -> bool {
    let entry = archive_dir.join(name);
    if !entry.exists() {
        println!("  ✗ Archive not found: {name}");
        return false;
    }
    let parsed = parse_cksum(entry.join("cksum"));
    if parsed.is_none() {
        println!("  ✗ Invalid or unreadable cksum manifest: {name}");
        return false;
    }
    if !archive::validity::entry_valid(&entry, None) {
        // Task `00336`, leg 0. A machine that does not carry the book holds neither `original.*` (ignored by
        // extension) nor the book's generated text (out of git since 2026-12-18), so the bare ✗ has to say
        // **which** members are missing — corruption and an absent book are not the same finding.
        let absent = archive::validity::absent_members(&entry);
        if absent.is_empty() {
            println!("  ✗ Archive is incomplete or corrupt: {name}");
            return false;
        }
        let generated = absent.iter().filter(|m| archive::rebuildable(m)).count();
        println!("  ✗ Archive is incomplete on this machine: {name}");
        println!("    {} members named by integrity.json are absent — {} generated, {} the archived original.",
            absent.len(), generated, absent.len() - generated);
        println!("    The generated members are rebuilt by re-running the legs that wrote them; the archived original is present wherever the book is.");
        return false;
    }
    let cksum = parsed.expect("validity implies a parseable cksum");
    println!("  ✓ Archive integrity verified: {name}");
    if !cksum.filename.starts_with("original.") {
        println!("    Note: legacy cksum names the input file; run --migrate-cksum to fix");
    }
    println!("    Original checksum matches: {}...", &cksum.digest[..16.min(cksum.digest.len())]);
    match verify_integrity(&entry) {
        Ok(Integrity::Compressed { .. }) => println!(
            "    Compressed entry: source, map, and chunk checksums verified against payload.lzma."
        ),
        Ok(Integrity::Verified { .. }) => println!("    Source, map, and chunk SHA-256 checksums match integrity.json."),
        Ok(Integrity::Legacy) => println!(
            "    Map and chunk counts are consistent; legacy archive has no per-artefact integrity manifest."
        ),
        Err(error) => {
            println!("  ✗ Archive is incomplete or corrupt: {name} ({error})");
            return false;
        }
    }
    true
}

/// `--verify-checksum`: the archived original against the recorded digest, printed in
/// `sha256sum -c` shape.
pub fn checksum(archive_dir: &Path, name: &str) -> bool {
    let entry = archive_dir.join(name);
    if !entry.is_dir() {
        println!("  ✗ Archive not found: {name}");
        return false;
    }
    let parsed = match parse_cksum(entry.join("cksum")) {
        Some(cksum) => cksum,
        None => {
            println!("  ✗ Invalid or unreadable cksum manifest: {name}");
            return false;
        }
    };
    let compressed = is_compressed(&entry);
    match verify_checksum(&entry) {
        Ok(_) => {
            let label = if parsed.filename.starts_with("original.") {
                parsed.filename.clone()
            } else {
                original_name(&entry).unwrap_or_else(|| parsed.filename.clone())
            };
            println!("{label}: OK");
            if compressed {
                println!("    (compressed entry: checked against the resolved payload.lzma contents)");
            }
            if !parsed.filename.starts_with("original.") {
                println!("    Note: legacy cksum names the input file; run --migrate-cksum to fix");
            }
            true
        }
        Err(error) => {
            // The Python command prints the same `name: FAILED` line the tool it mirrors does.
            let label = if parsed.filename.starts_with("original.") {
                parsed.filename
            } else {
                original_name(&entry).unwrap_or_else(|| parsed.filename.clone())
            };
            println!("{label}: FAILED");
            println!("    ({error})");
            false
        }
    }
}

/// The entry's single archived original, by name.
fn original_name(entry: &Path) -> Option<String> {
    let members = resolve(entry).ok()?;
    let originals: Vec<&String> = members
        .0
        .keys()
        .filter(|path| path.starts_with("original.") && !path.contains('/'))
        .collect();
    originals.first().map(|name| (*name).to_string())
}