//! `--list-archives` (task 00244, Phase 6).
//!
//! `archive_store.list_archives`: every live entry, its checksum prefix, its chunk count, and
//! the note a legacy `cksum` earns for naming the input file rather than the archived copy.
//! A compressed entry is resolved first, so the chunk count is the payload's, not the
//! directory's (task `096`).

use std::path::Path;

use archive::{is_compressed, live_entries, parse_cksum, resolve};

const RULE: &str = "============================================================";

fn chunk_count(members: &archive::Members) -> usize {
    members.0.keys().filter(|path| archive::is_derived_chunk(path)).count()
}

pub fn run(archive_dir: &Path) {
    println!("\n{RULE}");
    println!("Archived Documents");
    println!("{RULE}\n");

    if !archive_dir.exists() {
        println!("  No archives found.");
        return;
    }

    let mut count = 0;
    for entry in live_entries(archive_dir) {
        let parsed = match parse_cksum(entry.join("cksum")) {
            Some(cksum) => cksum,
            None => {
                if entry.join("cksum").exists() {
                    println!("  {}", entry.file_name().unwrap().to_string_lossy());
                    println!("    Checksum: invalid manifest (run --migrate-cksum after repairing)");
                    println!();
                    count += 1;
                }
                continue;
            }
        };
        // A corrupt payload is tolerated here: the entry is still listed, with what is readable.
        let contents = resolve(&entry).unwrap_or_else(|_| archive::Members::default());
        let chunks = if is_compressed(&entry) || contents.get("map.yaml").is_some() {
            chunk_count(&contents)
        } else {
            count_chunks_on_disk(&entry)
        };

        println!("  {}", entry.file_name().unwrap().to_string_lossy());
        println!("    Checksum: {}...", &parsed.digest[..16.min(parsed.digest.len())]);
        println!("    Chunks: {chunks}");
        if contents.get("map.yaml").is_some() {
            println!("    Map: map.yaml");
        }
        if !parsed.filename.starts_with("original.") {
            println!("    Note: legacy cksum (run --migrate-cksum to fix)");
        }
        println!();
        count += 1;
    }

    println!("Total: {count} archived document(s)");
}

/// Chunk files of an entry that could not be resolved — counted on disk, so the listing
/// still reports something rather than nothing.
fn count_chunks_on_disk(entry: &Path) -> usize {
    // **The copy the readers read** (task `00336`, leg C): the derived markdown where the entry carries it, and
    // the canonical directory where it does not, so a listing counts what the chat would find.
    let derived = entry.join("chunks_md");
    let directory = if derived.is_dir() { derived } else { entry.join("chunks_adoc") };
    std::fs::read_dir(directory)
        .map(|entries| entries.filter_map(Result::ok).filter(|child| child.path().extension().map(|ext| ext == "md").unwrap_or(false)).count())
        .unwrap_or(0)
}