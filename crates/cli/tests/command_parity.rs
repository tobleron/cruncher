//! Phase 6's CLI parity (task 00244): the `crunch` binary's output against `crunch.py`'s, on the
//! same command lines.
//!
//! Every command here is read-only or previews with `--dry-run`, so one run proves the pair without
//! touching the archive. The comparison is stdout plus the exit code — the two implementations
//! disagree on stderr, where Python additionally emits a `fitz` deprecation warning.
//!
//! ```bash
//! cargo test --offline -p cli --test command_parity -- --ignored --nocapture
//! ```

use std::path::PathBuf;
use std::process::Command;

fn project_root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Cargo builds the package's binary before an integration test runs and hands it over by
/// environment variable, so the test needs no path arithmetic of its own.
fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_crunch"))
}

/// One entry of the live library, so the name-taking commands are exercised on something real.
const ENTRY: &str = "David_Icke_-_Alice_In_Wonderland_And_The_Wtc_Disaster_7e80ef8e884c030a";

/// Command lines, in the shape both implementations take. Every one is read-only or previews with
/// `--dry-run`, so the run proves the pair without committing anything.
fn commands() -> Vec<String> {
    vec![
        "--list-archives".to_string(),
        format!("--verify-archive {ENTRY}"),
        format!("--verify-checksum {ENTRY}"),
        format!("--inspect-archive {ENTRY}"),
        "--quality-report".to_string(),
        "--build-index all --dry-run".to_string(),
        "--migrate-cksum all --dry-run".to_string(),
        format!("--compress-archive {ENTRY} --dry-run"),
        "--cleanup-superseded --dry-run".to_string(),
        "--prune-superseded --dry-run".to_string(),
    ]
}

#[test]
#[ignore = "runs the Python script over the archive"]
fn every_ported_command_prints_what_python_prints() {
    let root = project_root();
    let python = root.join("portable_tools/venv_data_cruncher/bin/python");
    let script = root.join("_python_scripts/processing/crunch.py");
    let crunch = binary();
    assert!(python.is_file(), "the portable interpreter is present");
    assert!(crunch.is_file(), "the crunch binary is built");

    let mut compared = 0usize;
    let mut matching = 0usize;
    for command in commands() {
        let arguments: Vec<&str> = command.split(' ').collect();
        let rust = Command::new(&crunch)
            .args(&arguments)
            .current_dir(&root)
            .output()
            .unwrap_or_else(|error| panic!("crunch {command}: {error}"));
        let mut python_arguments: Vec<String> = vec!["-I".to_string(), script.to_string_lossy().into_owned()];
        python_arguments.extend(arguments.iter().map(|argument| (*argument).to_string()));
        let python_run = Command::new(&python)
            .args(&python_arguments)
            .current_dir(&root)
            .output()
            .unwrap_or_else(|error| panic!("crunch.py {command}: {error}"));

        compared += 1;
        let rust_stdout = String::from_utf8_lossy(&rust.stdout).into_owned();
        let python_stdout = String::from_utf8_lossy(&python_run.stdout).into_owned();
        if rust_stdout == python_stdout && rust.status.code() == python_run.status.code() {
            matching += 1;
            println!("  MATCH   {command}");
            continue;
        }
        println!("  DIFFERS {command}: exit {:?} vs {:?}", rust.status.code(), python_run.status.code());
        for (line, (a, b)) in rust_stdout.lines().zip(python_stdout.lines()).enumerate() {
            if a != b {
                println!("    line {}: rust {a:?} / python {b:?}", line + 1);
                break;
            }
        }
        if rust_stdout.lines().count() != python_stdout.lines().count() {
            println!(
                "    line counts {} vs {}",
                rust_stdout.lines().count(),
                python_stdout.lines().count()
            );
        }
    }
    println!("cli: {matching} of {compared} command lines print what Python prints");
    assert_eq!(matching, compared, "every ported command matches");
}