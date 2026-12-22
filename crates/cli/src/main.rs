//! `crunch` — the command surface of the pipeline (task 00244, Phase 6).
//!
//! The same flags, in the same order, with the same exit codes as `legacy/scripts/processing/crunch.py`,
//! so the scripts, the tests and the README keep working while the implementation moves. The
//! stages still behind the Python seam report themselves as missing rather than pretending to
//! run: a caller should be able to tell which half of the pipeline is on which side.

mod args;
mod availability;
mod figures;
mod titles;
mod topics;
mod vocabulary;
mod chat_args;
mod commands;
mod progress;
/// **Test-only**: the tests that move an environment variable take one lock, so two of them cannot decide each
/// other's outcome by the scheduler. Its own module because the race is cross-module — `titles` and `topics` move the
/// same variable.
#[cfg(test)]
mod env_serial;

use std::path::PathBuf;
use std::process::ExitCode;

fn project_dir(arguments: &args::Arguments) -> PathBuf {
    // `crunch.py` defaults to the repository root — the parent of the parent of the script. A
    // binary has no such anchor, so the working directory is the default and `--project-dir`
    // overrides it, which is what the tests pass.
    arguments
        .project_dir
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let outcome = args::parse(&argv);
    match outcome.arguments {
        Some(arguments) => match commands::run(&arguments, &project_dir(&arguments)) {
            Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
            Err(error) => {
                eprintln!("  ✗ {error}");
                ExitCode::from(1)
            }
        },
        None => {
            if let Some(message) = outcome.message {
                println!("{message}");
            }
            ExitCode::from(u8::try_from(outcome.exit_code).unwrap_or(2))
        }
    }
}