//! What the archive stage costs, measured rather than assumed
//! (`rust-best-practices` ch. 3). `#[ignore]`d because it walks the whole library:
//!
//! ```bash
//! cargo test --offline -p archive --test cost_of_verification -- --ignored --nocapture
//! ```
//!
//! The Python figure for the same work, measured 2026-12-14 on this machine, is
//! **19.98 s over all 13 live entries** (`399 MB`, `--verify-archive` per entry,
//! `/usr/bin/time -p`). This crate's first pass came in at 57.04 s — the software
//! SHA-256 — and 8.90 s once `sha2`'s `asm` feature turned on the SHA-NI
//! intrinsics, which is the reason that feature is in `Cargo.toml`.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use archive::writer::checksum_of;

fn project_root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
#[ignore = "walks the whole archive"]
fn every_live_entry_verifies_and_the_cost_is_reported() {
    let entries = archive::live_entries(project_root().join("data").join("archive"));
    let mut artefacts = 0usize;
    let started = Instant::now();
    for entry in &entries {
        match archive::verify_integrity(entry).expect("the recorded manifest holds") {
            archive::Integrity::Verified { checked } => artefacts += checked,
            archive::Integrity::Compressed { checked } => artefacts += checked,
            archive::Integrity::Legacy => {}
        }
        archive::verify_checksum(entry).expect("the cksum matches");
    }
    println!(
        "rust: {} entries, {} artefacts verified in {:.2} s",
        entries.len(),
        artefacts,
        started.elapsed().as_secs_f64(),
    );

    // The floor: hashing every artefact once, no manifests in the way. This is the
    // part no restructuring can remove, so it is the part worth knowing.
    let hashing = Instant::now();
    let mut digested = 0usize;
    let mut bytes = 0usize;
    for entry in &entries {
        let members = archive::resolve(entry).expect("every live entry resolves");
        bytes += members.0.values().map(Vec::len).sum::<usize>();
        for content in members.0.values() {
            digested += checksum_of(black_box(content)).len();
        }
    }
    let elapsed = hashing.elapsed().as_secs_f64();
    println!(
        "hashing only: {digested} digests over {:.1} MB in {:.2} s ({:.1} MB/s)",
        bytes as f64 / 1_048_576.0,
        elapsed,
        bytes as f64 / 1_048_576.0 / elapsed,
    );
}