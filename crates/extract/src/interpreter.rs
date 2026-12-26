//! Which Python runs the extraction service (task 00244).
//!
//! `_python_scripts/extract_service.py` is the parity **reference** (task `00249`), reached by
//! naming `DATA_CRUNCHER_EXTRACTION_ENGINE=python` and by nothing else — task `00282` took the
//! automatic fall into it out of the production pipeline, so an unbound Pdfium stops rather than
//! answering through the service. This question therefore belongs to the parity jobs and the Python
//! suites, not to the product: **the product needs no interpreter at all.**
//! The portable venv is not tracked, so a fresh clone and every CI runner have no
//! `portable_tools/` at all — measured 2026-12-14, run `49306904051`: `crunch --chunk` over a plain
//! `.txt` died at `ERROR: could not run the extraction service: No such file or directory (os error 2)`
//! once the venv was stashed out, and the four parity jobs that named the venv directly failed the
//! same way at spawn.
//!
//! The preference order is the one `tests/e2e/e2e_helpers.py` states for its own subprocesses — the
//! portable venv where the machine carries it, an interpreter it builds otherwise — expressed in
//! Rust and with the override first, so a caller can point the stage at any interpreter it likes.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The relative path of the venv `_python_scripts/setup.sh` builds.
pub const VENV_PATH: &str = "portable_tools/venv_data_cruncher/bin/python";

/// The environment variable a caller may set to name an interpreter outright.
pub const PYTHON_OVERRIDE: &str = "DATA_CRUNCHER_PYTHON";

/// Every interpreter this stage would run, most preferred first.
pub fn candidates(project_root: impl AsRef<Path>) -> impl Iterator<Item = PathBuf> {
    let root = project_root.as_ref();
    std::iter::once(std::env::var_os(PYTHON_OVERRIDE).map(PathBuf::from))
        .flatten()
        .chain([
            root.join(VENV_PATH),
            // What `_python_scripts/setup.sh` and CI's `pipeline` job build from `requirements.txt`.
            root.join(".venv/bin/python"),
            PathBuf::from("python3"),
            PathBuf::from("python"),
        ])
}

/// The first candidate this machine can actually run, or `None` when it carries none.
pub fn resolve(project_root: impl AsRef<Path>) -> Option<PathBuf> {
    candidates(project_root).find(|candidate| is_runnable(candidate))
}

/// The venv's path whether or not it is there — what an error names when nothing was resolved.
pub fn venv_path(project_root: impl AsRef<Path>) -> PathBuf {
    project_root.as_ref().join(VENV_PATH)
}

/// Whether a candidate is an interpreter: an existing file for a path, a name PATH resolves for a
/// bare one. `--version` is the cheap way to ask, and it costs one spawn per bare candidate.
fn is_runnable(candidate: &Path) -> bool {
    if candidate.is_absolute() {
        candidate.is_file()
    } else {
        Command::new(candidate).arg("--version").output().map(|output| output.status.success()).unwrap_or(false)
    }
}