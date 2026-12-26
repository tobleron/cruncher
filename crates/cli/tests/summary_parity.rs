//! The ingest pipeline's summarising parity job (task 00244, Phase 7): both implementations against
//! the live endpoint, over the same source.
//!
//! `crunch.py` and `crunch` run the same command line over one text source, each in its own scratch
//! project directory, and the two runs are compared on:
//!
//! - **stdout and exit code**, with the project path and the run's own temporary directory folded to
//!   placeholders — the `✓ Saved summary to …` line names the staging path, which is where the pair
//!   is written before the entry is committed;
//! - **`summaries/summary.json` and `summaries/summary.md`**, byte for byte with the clock each side
//!   stamps folded (`common::fold_clock`), and key by key through `common::compare_summaries`;
//! - **the entry's own artefacts**, so the summarising stage is shown not to disturb them.
//!
//! Both runs spend minutes of inference on the local endpoint — one request per section plus the
//! document-wide synthesis — so the test is `#[ignore]`d:
//!
//! ```bash
//! cargo test --offline -p cli --test summary_parity -- --ignored --nocapture
//! ```

#[path = "common/mod.rs"]
mod common;

use common::{compare_summaries, fold_clock, project_root, read};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A source small enough for the measurement to be about the driver and not about a book: one
/// section, one request per side, plus the overview.
const SOURCE: &str = "\
The River Charter

The charter records that the river runs north of the mill, and that the mill keeps its own ledger.
Every entry in the ledger names the hour, the water level, and the person on watch. The water level
is read twice a day, at dawn and at dusk, and the readings are entered in ink.

The person on watch is responsible for the gate. When the gate is opened, the ledger names who
opened it and when. When the river rises above the marked line, the ledger carries a further entry
saying how far above the line the water stood.

The charter is held in the mill. Copies were made for the parish and for the county, and each copy
was checked against the held charter before it was sent.
";

/// A scratch project directory carrying the source tree's `_python_scripts/` and `portable_tools/`, so
/// the Python side resolves its imports while the run writes somewhere empty.
fn scratch(project: &Path) {
    let root = project_root();
    let _ = std::fs::remove_dir_all(project);
    std::fs::create_dir_all(project).expect("the scratch directory");
    for link in ["scripts", "portable_tools"] {
        #[cfg(unix)]
        std::os::unix::fs::symlink(root.join(link), project.join(link))
            .unwrap_or_else(|error| panic!("{link}: {error}"));
    }
}

fn run(command: &mut Command) -> (String, Option<i32>) {
    let output = command.output().expect("the command runs");
    (String::from_utf8_lossy(&output.stdout).into_owned(), output.status.code())
}

/// Fold a run's own paths: the project directory, and the temporary directory the entry is
/// staged in before it is committed. Both are per-run, so the lines are comparable.
fn normalise(text: &str, project: &Path) -> String {
    let mut out = text.replace(project.display().to_string().as_str(), "<project>");
    let marker = "<project>/.tmp/";
    let mut folded = String::with_capacity(out.len());
    let mut rest = out.as_str();
    while let Some(at) = rest.find(marker) {
        folded.push_str(&rest[..at + marker.len()]);
        rest = &rest[at + marker.len()..];
        // Skip the run's random directory name up to the next slash.
        match rest.find('/') {
            Some(slash) => {
                folded.push_str("<run>");
                rest = &rest[slash..];
            }
            None => rest = "",
        }
    }
    folded.push_str(rest);
    out = folded;
    out
}

/// The single live archive entry a run produced.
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

#[test]
#[ignore = "runs both implementations against the live endpoint"]
fn the_rust_summaries_reproduce_the_python_ones() {
    let source_dir = std::env::temp_dir().join("cruncher-summary-parity-source");
    let _ = std::fs::remove_dir_all(&source_dir);
    std::fs::create_dir_all(&source_dir).expect("the source directory");
    let source = source_dir.join("charter.txt");
    std::fs::write(&source, SOURCE).expect("the source is written");

    let python_root = std::env::temp_dir().join("cruncher-summary-parity-python");
    let rust_root = std::env::temp_dir().join("cruncher-summary-parity-rust");
    scratch(&python_root);
    scratch(&rust_root);

    let interpreter = project_root().join("portable_tools/venv_data_cruncher/bin/python");
    let (python_out, python_code) = run(
        Command::new(&interpreter)
            .arg("-I")
            .arg(project_root().join("_python_scripts/processing/crunch.py"))
            .arg(&source)
            .arg("--project-dir")
            .arg(&python_root),
    );
    let (rust_out, rust_code) = run(
        Command::new(env!("CARGO_BIN_EXE_crunch"))
            .arg(&source)
            .arg("--project-dir")
            .arg(&rust_root),
    );

    assert_eq!(python_code, rust_code, "both runs exit the same way");
    let python_lines = normalise(&python_out, &python_root);
    let rust_lines = normalise(&rust_out, &rust_root);
    assert_eq!(python_lines, rust_lines, "the console output differs");

    let python_entry = entry_dir(&python_root);
    let rust_entry = entry_dir(&rust_root);

    // The entry's own artefacts, untouched by the summarising stage.
    assert_eq!(read(&python_entry.join("cksum")), read(&rust_entry.join("cksum")), "cksum");
    let chunks = |entry: &Path| -> Vec<String> {
        std::fs::read_dir(entry.join("chunks_adoc"))
            .expect("the chunks directory")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect()
    };
    let names = chunks(&rust_entry);
    assert_eq!(names, chunks(&python_entry), "the same chunk files");
    for name in &names {
        assert_eq!(read(&python_entry.join("chunks_adoc").join(name)), read(&rust_entry.join("chunks_adoc").join(name)), "{name}");
    }
    println!("  chunks: {} of {} byte-identical", names.len(), names.len());

    // The published pair: the JSON document and the markdown rendering, with each side's clock
    // folded. Both write `indent=2` with a trailing newline, in the same key order.
    let python_json = fold_clock(&String::from_utf8_lossy(&read(&python_entry.join("summaries").join("summary.json"))));
    let rust_json = fold_clock(&String::from_utf8_lossy(&read(&rust_entry.join("summaries").join("summary.json"))));
    let python_md = fold_clock(&String::from_utf8_lossy(&read(&python_entry.join("summaries").join("summary.md"))));
    let rust_md = fold_clock(&String::from_utf8_lossy(&read(&rust_entry.join("summaries").join("summary.md"))));
    println!(
        "  summary.json: {}; summary.md: {}",
        if python_json == rust_json { "byte-identical apart from the clock" } else { "differs" },
        if python_md == rust_md { "byte-identical apart from the clock" } else { "differs" }
    );

    // Every field except the ones the endpoint wrote is a value the driver decides.
    let python_doc: serde_json::Value = serde_json::from_slice(&read(&python_entry.join("summaries").join("summary.json"))).expect("parses");
    let rust_doc: serde_json::Value = serde_json::from_slice(&read(&rust_entry.join("summaries").join("summary.json"))).expect("parses");
    compare_summaries(&python_doc, &rust_doc);
    let _ = std::fs::remove_dir_all(&source_dir);
}