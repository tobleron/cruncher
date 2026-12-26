//! `--summarize-entry`'s parity job (task 00244, Phase 7): `summarize.py <archive_dir>` against
//! `crunch --summarize-entry <entry>`.
//!
//! The two runs are pointed at **one** prepared entry, so the paths they print are the same and the
//! comparison needs no path folding: Python runs first and its pair is read aside, then the Rust run
//! publishes over it in place. What is compared:
//!
//! - **stdout and exit code**, with the overview folded — everything above it is driver output, and
//!   the overview itself is the endpoint's prose;
//! - **the published pair**, byte for byte with the clock folded, and key by key through
//!   `common::compare_summaries`;
//! - **the entry's own artefacts**, so the run is shown to leave `chunks_adoc/`, `map.yaml` and the rest
//!   alone.
//!
//! One request per side plus the document-wide synthesis, against the live endpoint, so the test is
//! `#[ignore]`d:
//!
//! ```bash
//! cargo test --offline -p cli --test summarise_entry_parity -- --ignored --nocapture
//! ```

#[path = "common/mod.rs"]
mod common;

use common::{compare_summaries, fold_clock, project_root, read};
use std::path::{Path, PathBuf};
use std::process::Command;

/// One section, small enough that the measurement is about the driver and not about a book.
const CHUNK: &str = "\
# The River Charter

*Source: charter.txt, pages 1-1*

The charter records that the river runs north of the mill, and that the mill keeps its own ledger.
Every entry in the ledger names the hour, the water level, and the person on watch. The water level
is read twice a day, at dawn and at dusk, and the readings are entered in ink.

The person on watch is responsible for the gate. When the gate is opened, the ledger names who
opened it and when. When the river rises above the marked line, the ledger carries a further entry
saying how far above the line the water stood.
";

const MAP: &str = "\
document: charter.txt
entries:
- title: The River Charter
  page_range: 1-1
  start_pdf_page: 1
  end_pdf_page: 1
";

const ENTRY: &str = "charter_3608a703e5f75ad6";

/// A project directory holding one entry the archive already holds: chunks and a map, and nothing
/// else the run would rewrite.
fn prepared(project: &Path) -> PathBuf {
    let _ = std::fs::remove_dir_all(project);
    let entry = project.join("data").join("archive").join(ENTRY);
    std::fs::create_dir_all(entry.join("chunks_adoc")).expect("the entry");
    std::fs::write(entry.join("chunks_adoc").join("chunk_001_The_River_Charter.md"), CHUNK).expect("the chunk");
    std::fs::write(entry.join("map.yaml"), MAP).expect("the map");
    entry
}

/// One run: what it printed, what it complained about, and the code it left. A failing run writes
/// `  ✗ <error>` to **stderr**, so a bare exit code says only that something failed — the measured
/// failure of 2026-12-14 (`the_rust_entry_run_reproduces_the_python_one`, exit 1 against the script's
/// 0) left no trace at all until the streams were carried into the assertion.
struct Run {
    stdout: String,
    stderr: String,
    code: Option<i32>,
}

fn run(command: &mut Command) -> Run {
    let output = command.output().expect("the command runs");
    Run {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        code: output.status.code(),
    }
}

/// The last `lines` of a stream, so an assertion message stays readable over a long run.
fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    let from = all.len().saturating_sub(lines);
    all[from..].join("\n")
}

/// Split a run's console output at the overview: the lines above it are the driver's, the overview
/// itself is the endpoint's prose, and the two runs write different prose. The second element says
/// which shape the line took — an overview on its own lines, or a status in parentheses.
fn fold_overview(text: &str) -> (String, String) {
    let marker = "  Overview:";
    let at = text.lines().position(|line| line.starts_with(marker));
    match at {
        None => (text.to_string(), "<missing>".to_string()),
        Some(at) => {
            let head = text.lines().take(at).collect::<Vec<_>>().join("\n");
            let line = text.lines().nth(at).unwrap_or_default();
            let shape = if line[marker.len()..].trim().is_empty() { "status".to_string() } else { "inline".to_string() };
            (format!("{head}\n{marker} <overview>\n"), shape)
        }
    }
}

#[test]
#[ignore = "runs both implementations against the live endpoint"]
fn the_rust_entry_run_reproduces_the_python_one() {
    let root = std::env::temp_dir().join("cruncher-summarise-entry-parity");
    let entry = prepared(&root);
    let summaries = entry.join("summaries");

    let interpreter = project_root().join("portable_tools/venv_data_cruncher/bin/python");
    let python = run(
        Command::new(&interpreter)
            .arg("-I")
            .arg(project_root().join("_python_scripts/summarizing/summarize.py"))
            .arg(&entry)
            .current_dir(&root),
    );
    assert_eq!(python.code, Some(0), "the script's main() returns rather than raising\n  stderr:\n{}", tail(&python.stderr, 20));
    // Read the Python pair aside before the Rust run publishes over it in the same directory.
    let python_json = read(&summaries.join("summary.json"));
    let python_md = read(&summaries.join("summary.md"));

    let rust = run(
        Command::new(env!("CARGO_BIN_EXE_crunch"))
            .arg("--summarize-entry")
            .arg(ENTRY)
            .arg("--project-dir")
            .arg(&root),
    );

    assert_eq!(
        rust.code,
        python.code,
        "the run exits the way the script does\n  stdout:\n{}\n  stderr:\n{}",
        tail(&rust.stdout, 20),
        tail(&rust.stderr, 20)
    );
    let (python_lines, python_shape) = fold_overview(&python.stdout);
    let (rust_lines, rust_shape) = fold_overview(&rust.stdout);
    assert_eq!(python_lines, rust_lines, "the console output differs above the overview");
    assert_eq!(python_shape, rust_shape, "both runs report the overview the same way");

    // The entry's own artefacts, untouched by the run.
    assert_eq!(read(&entry.join("chunks_adoc").join("chunk_001_The_River_Charter.md")), CHUNK.as_bytes(), "the chunk is left alone");
    assert_eq!(read(&entry.join("map.yaml")), MAP.as_bytes(), "the map is left alone");

    // The published pair, with the clock folded.
    let rust_json = read(&summaries.join("summary.json"));
    let rust_md = read(&summaries.join("summary.md"));
    let python_folded = fold_clock(&String::from_utf8_lossy(&python_json));
    let rust_folded = fold_clock(&String::from_utf8_lossy(&rust_json));
    let python_md_folded = fold_clock(&String::from_utf8_lossy(&python_md));
    let rust_md_folded = fold_clock(&String::from_utf8_lossy(&rust_md));
    println!(
        "  summary.json: {}; summary.md: {}",
        if python_folded == rust_folded { "byte-identical apart from the clock" } else { "differs" },
        if python_md_folded == rust_md_folded { "byte-identical apart from the clock" } else { "differs" }
    );

    let python_doc: serde_json::Value = serde_json::from_slice(&python_json).expect("parses");
    let rust_doc: serde_json::Value = serde_json::from_slice(&rust_json).expect("parses");
    compare_summaries(&python_doc, &rust_doc);
    // The document names the source both sides read off the map.
    assert_eq!(rust_doc["document"], python_doc["document"], "the document name");
    assert_eq!(rust_doc["total_chapters"], python_doc["total_chapters"], "one section, one chapter");
}