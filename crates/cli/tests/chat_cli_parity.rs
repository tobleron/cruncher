//! `crunch chat …`'s printer parity (task 00244, Phase 7): `_python_scripts/chat/cli.py` against
//! `crates/cli/src/commands/chat_cli.rs`.
//!
//! Two of the script's printers need no model, so both sides run them over the live archive and
//! the console output is compared line for line: `--list` (every archived document with its
//! chunk count) and a document alone (its chunks, with titles and sizes). The grounded answer is
//! not here — it calls the endpoint, and `crates/chat/tests/answer_parity.rs` compares what the
//! two sides hand the model instead.
//!
//! ```bash
//! cargo test --offline -p cli --test chat_cli_parity -- --nocapture
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

/// The interpreter rule and the shared helpers, from the file the other parity jobs pull in with
/// `#[path]` (integration tests are separate crates).
#[path = "common/mod.rs"]
mod common;

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A document with a small, stable chunk listing.
const DOCUMENT: &str = "David_Icke_-_The_Biggest_Secret_Companion_Book_Instructions_How_To_Protect_7e4bc3acf0e58177";

fn run(command: &mut Command) -> (String, Option<i32>) {
    let output = command.output().expect("the command runs");
    (String::from_utf8_lossy(&output.stdout).into_owned(), output.status.code())
}

#[test]
fn the_rust_printers_reproduce_the_python_ones() {
    let root = project_root();
    if !root.join("data").join("archive").join(DOCUMENT).is_dir() {
        eprintln!("skipped: {} is not in the archive", DOCUMENT);
        return;
    }
    let Some(interpreter) = common::reference_python() else {
        eprintln!("skipped: no Python interpreter on this machine — the reference cannot run");
        return;
    };
    let script = root.join("_python_scripts/chat/chat.py");
    // Both sides default `--archive-dir` to `archive` relative to the working directory, and a
    // test binary's working directory is the crate — so the test names the archive on both sides.
    let archive = root.join("data").join("archive");

    // `--list`: both sides walk `data/archive/`, so the same directories are listed in the same order.
    let (python, python_code) = run(
        Command::new(&interpreter).arg("-I").arg(&script).arg("--list").arg("--archive-dir").arg(&archive),
    );
    let (rust, rust_code) = run(
        Command::new(env!("CARGO_BIN_EXE_crunch")).arg("chat").arg("--list").arg("--archive-dir").arg(&archive),
    );
    assert_eq!(python_code, rust_code, "both runs exit the same way");
    assert_eq!(python, rust, "the document listing differs");
    println!("  --list: {} lines identical", python.lines().count());

    // A document with no question: the chunk listing, with the size formatted in thousands.
    let (python, python_code) = run(
        Command::new(&interpreter).arg("-I").arg(&script).arg("--archive-dir").arg(&archive).arg(DOCUMENT),
    );
    let (rust, rust_code) = run(
        Command::new(env!("CARGO_BIN_EXE_crunch")).arg("chat").arg("--archive-dir").arg(&archive).arg(DOCUMENT),
    );
    assert_eq!(python_code, rust_code, "both runs exit the same way");
    assert_eq!(python, rust, "the chunk listing differs");
    println!("  chunk listing: {} lines identical", python.lines().count());
}