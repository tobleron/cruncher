//! Phase 2's acceptance test (task 00244): the Python side accepts an entry the
//! Rust side wrote, in both layouts.
//!
//! The fixture is a real live archive entry — the smallest one in the library —
//! read off disk with this crate, written back out with `writer`, and then handed
//! to `_python_scripts/processing/crunch.py`: `--verify-archive` and `--verify-checksum`
//! on the loose entry, and the same two on the compressed one. `--compress-archive`
//! runs on a copy of the same bytes, so the two payloads can be compared: that
//! measures the cross-encoder question instead of assuming an answer.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use archive::writer::{compress_entry, write_entry, Entry};

const FIXTURE: &str = "David_Icke_-_The_Biggest_Secret_Companion_Book_Instructions_How_To_Protect_7e4bc3acf0e58177";
const FIXTURE_TITLE: &str = "David Icke - The Biggest Secret Companion Book Instructions How To Protect";

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn python() -> PathBuf {
    project_root().join("portable_tools/venv_data_cruncher/bin/python")
}

/// Run `crunch.py` against `project_dir`; the call failing is a test failure.
fn crunch(project_dir: &Path, argument: &str, value: &str) -> String {
    let output = Command::new(python())
        .arg("-I")
        .arg(project_root().join("_python_scripts/processing/crunch.py"))
        .args(["--project-dir", &project_dir.to_string_lossy(), argument, value])
        .output()
        .expect("the venv python runs");
    let mut report = String::from_utf8_lossy(&output.stdout).into_owned();
    report.push_str(&String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success(), "crunch.py {argument} {value} failed:\n{report}");
    report
}

/// Copy a file or a whole directory tree.
fn copy_tree(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).expect("copy creates the directory");
        for child in fs::read_dir(from).expect("the source lists").filter_map(Result::ok) {
            copy_tree(&child.path(), &to.join(child.file_name()));
        }
    } else {
        fs::copy(from, to).expect("the file copies");
    }
}

/// The fixture's artefacts, read back with this crate.
fn fixture_entry(root: &Path) -> Entry<'static> {
    let source = root.join("data").join("archive").join(FIXTURE);
    let members = archive::resolve(&source).expect("the fixture resolves loose");
    let cksum = archive::parse_cksum(source.join("cksum")).expect("the fixture carries a cksum");
    let original = members.get(&cksum.filename).expect("the archived original is in the entry").to_vec();
    let map = members.get("map.yaml").expect("the fixture carries a map").to_vec();
    let mut chunks: Vec<(String, Vec<u8>)> = members
        .0
        .iter()
        .filter(|(name, _)| name.starts_with("chunks_adoc/") && name.ends_with(".md"))
        .map(|(name, bytes)| (name.trim_start_matches("chunks_adoc/").to_string(), bytes.clone()))
        .collect();
    chunks.sort_by(|left, right| left.0.cmp(&right.0));
    let chunks: Vec<(&'static str, &'static [u8])> = chunks
        .into_iter()
        .map(|(name, bytes)| -> (&'static str, &'static [u8]) {
            (Box::leak(name.into_boxed_str()), Box::leak(bytes.into_boxed_slice()))
        })
        .collect();
    // `00287` — the fixture carries no `figures/` today, so this is empty and the test is unchanged; it is
    // here so that an entry which does carry them round-trips through the same path rather than dropping
    // them on the floor.
    let mut figures: Vec<(String, Vec<u8>)> = members
        .0
        .iter()
        .filter(|(name, _)| name.starts_with("figures/"))
        .map(|(name, bytes)| (name.trim_start_matches("figures/").to_string(), bytes.clone()))
        .collect();
    figures.sort_by(|left, right| left.0.cmp(&right.0));
    let figures: Vec<(&'static str, &'static [u8])> = figures
        .into_iter()
        .map(|(name, bytes)| -> (&'static str, &'static [u8]) {
            (Box::leak(name.into_boxed_str()), Box::leak(bytes.into_boxed_slice()))
        })
        .collect();
    Entry {
        title: FIXTURE_TITLE,
        original_name: Box::leak(cksum.filename.into_boxed_str()),
        original: Box::leak(original.into_boxed_slice()),
        map_yaml: Box::leak(map.into_boxed_slice()),
        chunks,
        derived: Vec::new(),
        figures,
    }
}

/// Ignored for the same two reasons the seventeen parity jobs are, and it is the same
/// test in kind: it drives `_python_scripts/processing/crunch.py` with
/// `portable_tools/venv_data_cruncher/bin/python`, which a clean checkout does not carry,
/// and its fixture is a live entry whose `original.*` is gitignored — the mirror's snapshot
/// carries **4 218** tracked archive files and **0** originals, so on that checkout the
/// fixture resolves and then has no archived copy to read (measured 2026-12-14, run
/// `49305478183`, `crates/archive/tests/python_reads_rust_entry.rs:59`). The `pipeline`
/// job runs the ignored tests behind
/// `if: hashFiles('data/archive/*/original.*') != ''`, which is where they belong; on a machine
/// with the venv and the library, `cargo test --workspace -- --ignored` runs it too.
#[test]
#[ignore = "needs the portable venv and the live library's archived originals"]
fn the_rust_entry_verifies_with_the_python_side() {
    let root = project_root();
    let scratch = std::env::temp_dir().join("cruncher-phase2-parity");
    fs::create_dir_all(scratch.join("rust_project/archive")).expect("scratch archive");
    fs::create_dir_all(scratch.join("python_project/archive")).expect("scratch archive");

    let written = write_entry(scratch.join("rust_project/archive"), &fixture_entry(&root))
        .expect("the Rust side writes the entry");
    // The naming rule holds on a real book: the directory the Python side made is
    // the one this reproduces, from the same title and checksum.
    assert_eq!(written.file_name().and_then(|n| n.to_str()), Some(FIXTURE));

    // Same bytes on the Python side, so `--compress-archive` has something to pack.
    copy_tree(&written, &scratch.join("python_project/archive").join(FIXTURE));
    let python_report = crunch(&scratch.join("python_project"), "--compress-archive", FIXTURE);
    assert!(python_report.contains("compressed") || python_report.contains("✓"),
            "Python compressed the copy:\n{python_report}");
    let python_payload = fs::read(scratch.join("python_project/archive").join(FIXTURE).join("payload.lzma"))
        .expect("Python's payload");

    let loose_report = crunch(&scratch.join("rust_project"), "--verify-archive", &written.to_string_lossy());
    assert!(loose_report.contains("✓"), "Python verifies the loose entry:\n{loose_report}");
    let checksum_report = crunch(&scratch.join("rust_project"), "--verify-checksum", &written.to_string_lossy());
    assert!(checksum_report.contains("original.pdf: OK"), "Python verifies the cksum:\n{checksum_report}");
    // `sha256sum -c cksum` works inside an uncompressed entry (AGENTS.md).
    let sha = Command::new("shasum")
        .args(["-a", "256", "-c", "cksum"])
        .current_dir(&written)
        .output()
        .expect("shasum ships with macOS");
    assert!(sha.status.success(), "shasum -a 256 -c cksum:\n{}", String::from_utf8_lossy(&sha.stderr));

    let payload_path = compress_entry(&written, 6).expect("the Rust side packs the entry");
    let rust_payload = fs::read(&payload_path).expect("the payload is readable");
    println!(
        "payload.lzma: python {} bytes, rust {} bytes, byte-identical {}",
        python_payload.len(),
        rust_payload.len(),
        python_payload == rust_payload,
    );
    assert!(!written.join("chunks_adoc").exists(), "the loose artefacts left the entry directory");

    let compressed_report = crunch(&scratch.join("rust_project"), "--verify-archive", &written.to_string_lossy());
    assert!(compressed_report.contains("✓"), "Python verifies the compressed entry:\n{compressed_report}");
    assert!(compressed_report.contains("Compressed entry"),
            "the compressed branch was taken:\n{compressed_report}");
    let compressed_cksum = crunch(&scratch.join("rust_project"), "--verify-checksum", &written.to_string_lossy());
    assert!(compressed_cksum.contains("original.pdf: OK"), "the compressed cksum verifies:\n{compressed_cksum}");
    assert!(compressed_cksum.contains("compressed entry"),
            "the cksum was checked against the payload:\n{compressed_cksum}");
    // And the entry this crate packed is the one this crate reads back.
    let members = archive::resolve(&written).expect("the Rust side reads its own payload");
    assert!(members.get("map.yaml").is_some(), "map.yaml comes back out of the payload");
    assert!(members.get("original.pdf").is_some(), "the archived original comes back out");

    fs::remove_dir_all(&scratch).ok();
}