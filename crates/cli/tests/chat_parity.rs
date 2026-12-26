//! `--chat`'s parity job (task 00244, Phase 7): `crunch.py --chat` against `crunch --chat`.
//!
//! `chat_query` is retrieval and printing, with no model call, so both sides can run it over a
//! real archive entry and the console output is compared line for line. Three shapes are covered:
//! a question with searchable terms, a question with none (the fallback and the "no relevant
//! chunks" line), and a document the archive does not hold.
//!
//! ```bash
//! cargo test --offline -p cli --test chat_parity -- --nocapture
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

/// The interpreter rule and the shared helpers, from the file the other parity jobs pull in with
/// `#[path]` (integration tests are separate crates).
#[path = "common/mod.rs"]
mod common;

/// An entry the library holds, with a question its chunks can answer.
const DOCUMENT: &str = "David_Icke_-_Bloodlines_of_the_Illuminati_8f4f366e2eec0cb1";
const QUESTIONS: [&str; 2] = ["What does the book say about the bloodlines?", "hello"];

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(command: &mut Command) -> (String, Option<i32>) {
    let output = command.output().expect("the command runs");
    (String::from_utf8_lossy(&output.stdout).into_owned(), output.status.code())
}

#[test]
fn the_rust_chat_prints_what_the_python_one_prints() {
    let root = project_root();
    let archive = root.join("data").join("archive").join(DOCUMENT);
    if !archive.is_dir() {
        eprintln!("skipped: {} is not in the archive", archive.display());
        return;
    }
    let Some(interpreter) = common::reference_python() else {
        eprintln!("skipped: no Python interpreter on this machine — the reference cannot run");
        return;
    };

    for question in QUESTIONS {
        let (python, python_code) = run(
            Command::new(&interpreter)
                .arg("-I")
                .arg(root.join("_python_scripts/processing/crunch.py"))
                .arg("--chat")
                .arg(DOCUMENT)
                .arg(question)
                // Both sides default to a project directory of their own; the test names one so
                // the archive is the same on either side (a test binary's cwd is the crate).
                .arg("--project-dir")
                .arg(&root),
        );
        let (rust, rust_code) = run(
            Command::new(env!("CARGO_BIN_EXE_crunch"))
                .arg("--chat")
                .arg(DOCUMENT)
                .arg(question)
                .arg("--project-dir")
                .arg(&root),
        );
        // Python's `fitz` import warning travels on stderr; stdout is what the two share.
        assert_eq!(python_code, rust_code, "{question}: both runs exit the same way");
        assert_eq!(python, rust, "{question}: the console output differs");
        println!("  {question:?}: {} lines identical", python.lines().count());
    }

    // A document the archive does not hold: the same line on both sides, and the same exit code.
    let (python, python_code) = run(
        Command::new(&interpreter)
            .arg("-I")
            .arg(root.join("_python_scripts/processing/crunch.py"))
            .arg("--chat")
            .arg("no_such_entry")
            .arg("x")
            .arg("--project-dir")
            .arg(&root),
    );
    let (rust, rust_code) = run(
        Command::new(env!("CARGO_BIN_EXE_crunch"))
            .arg("--chat")
            .arg("no_such_entry")
            .arg("x")
            .arg("--project-dir")
            .arg(&root),
    );
    assert_eq!(python_code, rust_code);
    assert_eq!(python, rust, "a missing entry reports the same line");
    assert!(rust.contains("No chunks found for: no_such_entry"), "{rust}");
}