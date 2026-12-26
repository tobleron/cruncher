// Where the pipeline binary lives, and how a run of it is started (task 00244, Phase 7).
//
// The job runner used to spawn the venv Python on `_python_scripts/processing/crunch.py` and
// `_python_scripts/summarizing/summarize.py`. The pipeline is Rust now, so a run spawns `crunch` —
// the same binary the CLI is — and **no Python is on the path at all** (task `00282`): the
// extraction service is no longer reached per document, and a run over a PDF needs the Pdfium
// library bound in `DATA_CRUNCHER_PDFIUM` instead. The binary names that variable itself when it
// is missing, so the reader sees it in the job's output rather than in this file.
//
// Split out of `jobs.rs` (task 00233's standard, applied here): finding the binary is a
// different reason to change a file than starting a job and recording what it did. It is
// also the one place that knows the build layout, so a missing build is reported once.

use std::path::PathBuf;

use crate::state::project_root;

/// The environment variable that names a binary instead of the build layout.
const BINARY_VARIABLE: &str = "DATA_CRUNCHER_BIN";

/// A resolved pipeline: the `crunch` binary, and the directory a run starts in.
#[derive(Debug, Clone)]
pub(crate) struct Pipeline {
    binary: PathBuf,
}

/// Resolve the binary: `DATA_CRUNCHER_BIN` when it names a file, else the release build,
/// else the debug one. The failure names both places it looked and the command that fills
/// them, because the fix is a build the reader runs, not something the server can do.
pub(crate) fn resolve() -> Result<Pipeline, String> {
    let root = project_root();
    if let Some(configured) = std::env::var(BINARY_VARIABLE).ok().filter(|path| !path.trim().is_empty()) {
        let path = PathBuf::from(configured);
        if path.is_file() {
            return Ok(Pipeline { binary: path });
        }
        return Err(format!("{BINARY_VARIABLE} names {} which is not a file", path.display()));
    }
    for profile in ["release", "debug"] {
        let candidate = root.join("target").join(profile).join("crunch");
        if candidate.is_file() {
            return Ok(Pipeline { binary: candidate });
        }
    }
    Err(format!(
        "no pipeline binary at {} — build one with `cargo build --release` there, or set {BINARY_VARIABLE}",
        root.join("target").display()
    ))
}

impl Pipeline {
    /// A run of the binary, started in the project directory. `crunch` takes its project
    /// directory from the working directory when `--project-dir` is not given, so a relative
    /// argument such as `data/input/book.pdf` resolves against the same root the reader sees.
    pub(crate) fn command(&self, arguments: &[String]) -> std::process::Command {
        let mut command = std::process::Command::new(&self.binary);
        command.args(arguments).current_dir(project_root());
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One test, because the environment is process-wide and the tests run in parallel.
    #[test]
    fn a_configured_binary_is_taken_and_a_missing_one_is_reported_with_its_fix() {
        let configured = std::env::temp_dir().join("cruncher-pipeline-binary");
        std::fs::write(&configured, b"#!/bin/sh\n").expect("the file");

        std::env::set_var(BINARY_VARIABLE, configured.display().to_string());
        let pipeline = resolve().expect("the configured binary is taken");
        assert_eq!(pipeline.binary, configured);

        std::env::set_var(BINARY_VARIABLE, std::env::temp_dir().join("cruncher-pipeline-absent").display().to_string());
        let error = resolve().expect_err("a name that is not a file is a failure");
        assert!(error.contains("not a file"), "{error}");

        std::env::remove_var(BINARY_VARIABLE);
        // With the variable unset the build layout decides, and the message names the command.
        let fallback = resolve();
        if let Err(error) = &fallback {
            assert!(error.contains("cargo build --release"), "{error}");
        }
        let _ = std::fs::remove_file(&configured);
    }
}