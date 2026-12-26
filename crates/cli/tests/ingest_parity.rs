//! Phase 7's parity job (task 00244): the Rust ingest driver against `crunch.py`.
//!
//! Both implementations run the same command line over the same 476-page book, each in its own
//! scratch project directory, and the two runs are compared on four things:
//!
//! - **stdout and exit code**, line for line — the console output is part of the contract,
//!   because the scripts, the tests and the README read it;
//! - **the artefacts**, byte for byte where they can be: `cksum`, every chunk file;
//! - **`map.yaml`**, values through PyYAML (the entries block is also compared as bytes, and
//!   the measurement says whether it is identical);
//! - **`search_index.json`**, values, with the key order classified rather than asserted.
//!
//! `#[ignore]`d because it runs both pipelines over a real book (~20 s each):
//!
//! ```bash
//! cargo test --offline -p cli --test ingest_parity -- --ignored --nocapture
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

const SOURCE: &str = "data/input/David Icke - ...And The Truth Shall Set You Free.pdf";

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A scratch project directory carrying the source tree's `_python_scripts/` and `portable_tools/`, so
/// `--project-dir` resolves the extraction service while the run writes somewhere empty.
fn scratch(project: &Path, root: &Path) {
    let _ = std::fs::remove_dir_all(project);
    std::fs::create_dir_all(project).expect("the scratch directory");
    for link in ["scripts", "portable_tools"] {
        let target = project.join(link);
        let source = root.join(link);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&source, &target).unwrap_or_else(|error| panic!("{link}: {error}"));
    }
}

fn run(command: &mut Command) -> (String, Option<i32>) {
    let output = command.output().expect("the command runs");
    (String::from_utf8_lossy(&output.stdout).into_owned(), output.status.code())
}

/// The single archive entry a run produced.
fn entry_dir(project: &Path) -> PathBuf {
    let archive = project.join("data").join("archive");
    let entries: Vec<PathBuf> = std::fs::read_dir(&archive)
        .unwrap_or_else(|error| panic!("{}: {error}", archive.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && archive::is_live_archive_dir(path))
        .collect();
    assert_eq!(entries.len(), 1, "one entry was published, got {entries:?}");
    entries.into_iter().next().expect("the entry")
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
#[ignore = "runs both implementations over a real book"]
fn the_rust_ingest_reproduces_the_python_pipeline() {
    let root = project_root();
    let source = root.join(SOURCE);
    if !source.is_file() {
        eprintln!("skipped: {} is not in the tree", source.display());
        return;
    }

    let python_root = std::env::temp_dir().join("cruncher-ingest-parity-python");
    let rust_root = std::env::temp_dir().join("cruncher-ingest-parity-rust");
    scratch(&python_root, &root);
    scratch(&rust_root, &root);

    let interpreter = root.join("portable_tools/venv_data_cruncher/bin/python");
    let (python_out, python_code) = run(Command::new(&interpreter)
        .arg("-I").arg(root.join("_python_scripts/processing/crunch.py"))
        .arg(&source).arg("--no-summarize").arg("--project-dir").arg(&python_root));
    let (rust_out, rust_code) = run(Command::new(env!("CARGO_BIN_EXE_crunch"))
        .arg(&source).arg("--no-summarize").arg("--project-dir").arg(&rust_root));

    // The two runs name their own scratch directory in the archive and output paths, so the
    // paths are folded to one placeholder before the lines are compared.
    let normalised = |text: String, project: &Path| {
        text.replace(project.display().to_string().as_str(), "<project>")
    };
    let python_lines = normalised(python_out, &python_root);
    let rust_lines = normalised(rust_out, &rust_root);

    assert_eq!(python_code, rust_code, "both runs exit the same way");
    assert_eq!(python_lines, rust_lines, "the console output differs");

    let python_entry = entry_dir(&python_root);
    let rust_entry = entry_dir(&rust_root);

    // Artefacts that must be identical bytes: the checksum manifest and every chunk.
    assert_eq!(read(&python_entry.join("cksum")), read(&rust_entry.join("cksum")), "cksum");
    let chunk_names: Vec<String> = std::fs::read_dir(rust_entry.join("chunks_adoc"))
        .expect("the chunks directory")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(chunk_names.len(), 23, "the book has 23 outline entries");
    for name in &chunk_names {
        assert_eq!(
            read(&python_entry.join("chunks_adoc").join(name)),
            read(&rust_entry.join("chunks_adoc").join(name)),
            "{name}"
        );
    }
    println!("  chunks: {} of {} byte-identical", chunk_names.len(), chunk_names.len());

    // map.yaml: the entries block as bytes, and the whole document as values.
    let python_map = read(&python_entry.join("map.yaml"));
    let rust_map = read(&rust_entry.join("map.yaml"));
    let boundary = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes).into_owned();
        text.lines()
            .position(|line| line.starts_with("extraction_quality:"))
            .unwrap_or(text.lines().count())
    };
    let entries_block = |bytes: &[u8]| -> Vec<String> {
        let text = String::from_utf8_lossy(bytes).into_owned();
        text.lines().take(boundary(bytes)).map(str::to_string).collect()
    };
    let python_entries = entries_block(&python_map);
    let rust_entries = entries_block(&rust_map);
    let differing = python_entries.iter().zip(&rust_entries).filter(|(left, right)| left != right).count();
    assert_eq!(python_entries.len(), rust_entries.len(), "the entries block has the same length");
    println!(
        "  map.yaml entries block: {} of {} lines byte-identical",
        python_entries.len() - differing,
        python_entries.len()
    );

    let check = std::env::temp_dir().join("cruncher-ingest-parity-map.py");
    std::fs::write(
        &check,
        r#"
import json, sys, yaml
left = yaml.safe_load(open(sys.argv[1], encoding="utf-8"))
right = yaml.safe_load(open(sys.argv[2], encoding="utf-8"))
blocks = sorted(set(left) | set(right))
report = {key: left.get(key) == right.get(key) for key in blocks}
print(json.dumps(report))
"#,
    )
    .expect("the check script is written");
    let (report, code) = run(Command::new(&interpreter)
        .arg("-I").arg(&check).arg(python_entry.join("map.yaml")).arg(rust_entry.join("map.yaml")));
    assert_eq!(code, Some(0), "the map check ran: {}", report.trim());
    let report: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(report.trim()).expect("the check reports");
    let mut equal = 0;
    let mut unequal: Vec<String> = Vec::new();
    for (key, same) in &report {
        if same.as_bool().unwrap_or(false) {
            equal += 1;
        } else {
            unequal.push(key.clone());
        }
    }
    // `processed_at` is a clock: the two runs stamped it seconds apart.
    assert_eq!(unequal, vec!["processed_at".to_string()], "every block except the clock agrees");
    println!("  map.yaml: {equal} of {} blocks equal, differing: {unequal:?}", report.len());

    // search_index.json: the same index in the same values. The key order is the one
    // `--build-index` writes (sorted); the Python ingest path wrote insertion order.
    let python_index: serde_json::Value = serde_json::from_slice(&read(&python_entry.join("search_index.json"))).expect("parses");
    let rust_index: serde_json::Value = serde_json::from_slice(&read(&rust_entry.join("search_index.json"))).expect("parses");
    assert_eq!(python_index, rust_index, "the index holds the same values");
    // Key order read off the file text: `serde_json` parses a map into a sorted BTreeMap, so
    // comparing the parsed values cannot see the order the writer used.
    let top_level_keys = |bytes: &[u8]| -> Vec<String> {
        String::from_utf8_lossy(bytes)
            .lines()
            .filter_map(|line| line.strip_prefix("  \"").and_then(|rest| rest.split('"').next().map(str::to_string)))
            .collect()
    };
    let python_order = top_level_keys(&read(&python_entry.join("search_index.json")));
    let rust_order = top_level_keys(&read(&rust_entry.join("search_index.json")));
    let mut sorted = rust_order.clone();
    sorted.sort();
    println!(
        "  search_index.json: values identical; key order {} (python {} keys, {} sorted)",
        if python_order == rust_order {
            "the same on both sides"
        } else if rust_order == sorted {
            "sorted on the Rust side, insertion order on Python's"
        } else {
            "different"
        },
        python_order.len(),
        sorted.len()
    );

    // integrity.json covers the immutable artefacts; the digests of `map.yaml` and
    // `search_index.json` differ because those two files are rendered differently.
    let python_manifest: serde_json::Value = serde_json::from_slice(&read(&python_entry.join("integrity.json"))).expect("parses");
    let rust_manifest: serde_json::Value = serde_json::from_slice(&read(&rust_entry.join("integrity.json"))).expect("parses");
    let files = |value: &serde_json::Value| value.get("files").and_then(|files| files.as_object()).cloned().unwrap_or_default();
    let (python_files, rust_files) = (files(&python_manifest), files(&rust_manifest));
    let python_keys: Vec<&String> = python_files.keys().collect();
    let rust_keys: Vec<&String> = rust_files.keys().collect();
    assert_eq!(python_keys, rust_keys, "the same artefacts are covered");
    let agreeing = python_files.iter().filter(|(name, digest)| rust_files.get(*name) == Some(digest)).count();
    println!(
        "  integrity.json: {agreeing} of {} digests agree (map.yaml and search_index.json are rendered differently)",
        python_files.len()
    );
    assert!(agreeing >= python_files.len() - 2, "at most the two rendered files differ");

    let _ = std::fs::remove_dir_all(&check);
}