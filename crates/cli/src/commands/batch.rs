//! `--process-dir` (task 00244, Phase 7): a directory of documents through the pipeline.
//!
//! `main`'s batch branch from `_python_scripts/processing/crunch.py`: the directory is checked, the
//! supported files are collected **sorted by name** (directory iteration order is arbitrary, so
//! an unsorted batch would report in a different order on every run), the worker count is
//! resolved, and one line per file is printed in input order afterwards.
//!
//! Worker count, in Python's precedence: `--jobs N` > `DATA_CRUNCHER_JOBS` > `min(4, cpu count)`,
//! floored at one. `std::thread::available_parallelism` is the logical processor count, which is
//! what `os.cpu_count()` reports.
//!
//! **A difference worth naming.** Python runs the parallel path in a `ProcessPoolExecutor`, so
//! each worker builds its own `DataCruncher`; the Rust side runs one thread per worker over
//! documents that carry no shared state, so there is nothing to rebuild — but the per-document
//! console output still interleaves across workers, on both sides. The progress bar Python draws
//! for a parallel batch is not reproduced: it is a terminal drawing, and the batch report that
//! follows it carries the same information.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::Result;

use archive::writer;

use crate::args::Arguments;
use crate::commands::{exit_code, ingest};

const SUPPORTED: [&str; 5] = [".pdf", ".docx", ".txt", ".html", ".epub"];

/// `_batch_job_count`: `--jobs N` > `DATA_CRUNCHER_JOBS` > `min(4, cpu count)`, floored at one.
pub fn job_count(requested: Option<i64>) -> usize {
    let configured = match requested {
        Some(value) => Some(value),
        None => match std::env::var("DATA_CRUNCHER_JOBS").ok().map(|raw| raw.trim().to_string()) {
            Some(raw) if !raw.is_empty() => match raw.parse::<i64>() {
                Ok(value) => Some(value),
                Err(_) => {
                    println!("  ! Ignoring DATA_CRUNCHER_JOBS={raw:?} (not an integer)");
                    None
                }
            },
            _ => None,
        },
    };
    let workers = configured.unwrap_or_else(|| {
        let processors = thread::available_parallelism().map(|count| count.get()).unwrap_or(1);
        (processors as i64).min(4)
    });
    usize::try_from(workers).unwrap_or(1).max(1)
}

/// The supported files of a directory, sorted by name the way the batch sorts them.
fn supported_files(directory: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(directory)
        .map(|listing| listing.filter_map(Result::ok).map(|entry| entry.path()).collect())
        .unwrap_or_default();
    files.retain(|path| {
        path.is_file()
            && path.extension().is_some_and(|extension| {
                SUPPORTED.contains(&format!(".{}", extension.to_string_lossy().to_lowercase()).as_str())
            })
    });
    files.sort_by(|left, right| {
        left.file_name().unwrap_or_default().to_string_lossy().to_lowercase()
            .cmp(&right.file_name().unwrap_or_default().to_string_lossy().to_lowercase())
    });
    files
}

/// `_report_batch`: one line per file, in input order, returning how many failed.
fn report(files: &[PathBuf], results: &[Option<ingest::Outcome>]) -> usize {
    let mut failed = 0;
    for (position, file) in files.iter().enumerate() {
        let outcome = results.get(position).and_then(|outcome| outcome.as_ref());
        let status = outcome.map(|outcome| outcome.status.as_str()).unwrap_or("error");
        let mut line = format!("  {}: {status}", file.file_name().unwrap_or_default().to_string_lossy());
        if let Some(message) = outcome.and_then(|outcome| outcome.message.as_deref()).filter(|message| !message.is_empty()) {
            line.push_str(&format!(" — {message}"));
        }
        println!("{line}");
        if matches!(status, "error" | "summarize_failed") {
            failed += 1;
        }
    }
    failed
}

/// Run the batch, returning the exit code.
pub fn run(arguments: &Arguments, project_dir: &Path) -> Result<i32> {
    let directory = arguments.process_dir.clone().unwrap_or_default();
    if !directory.exists() {
        println!("  ✗ Directory not found: {}", directory.display());
        return Ok(1);
    }
    let files = supported_files(&directory);
    if files.is_empty() {
        println!("  No supported files found in: {}", directory.display());
        println!("  Supported: {}", SUPPORTED.join(", "));
        return Ok(1);
    }

    let workers = job_count(arguments.jobs);
    println!("\nFound {} document(s) to process", files.len());

    // A preview writes nothing: each file is reported as cached or as a document that
    // would be processed.
    if arguments.dry_run {
        println!("  Dry run — nothing written");
        for file in &files {
            let checksum = writer::checksum_of(&std::fs::read(file)?);
            let cached = !arguments.force
                && archive::find_entry(project_dir.join("data").join("archive"), &checksum)
                    .is_some_and(|entry| archive::validity::entry_valid(&entry, Some(&checksum)));
            let state = if cached { "cached — already archived" } else { "would process" };
            println!("  {}: {state} [{}…]", file.file_name().unwrap_or_default().to_string_lossy(), short(&checksum));
        }
        return Ok(0);
    }

    let collected: Arc<Mutex<Vec<Option<ingest::Outcome>>>> = Arc::new(Mutex::new(vec![None; files.len()]));
    let mut parallel = 0;

    if workers > 1 && files.len() > 1 {
        parallel = workers.min(files.len());
        // A work queue of positions and `min(workers, files)` threads pulling from it, so a
        // slow document does not idle the others.
        let queue = Arc::new(Mutex::new((0..files.len()).collect::<Vec<usize>>()));
        let concurrency = parallel;
        let (sender, receiver) = mpsc::channel::<()>();
        thread::scope(|scope| {
            for _ in 0..concurrency {
                let (queue, collected, sender) = (Arc::clone(&queue), Arc::clone(&collected), sender.clone());
                let files: Vec<PathBuf> = files.clone();
                let project_dir = project_dir.to_path_buf();
                let arguments = arguments.clone();
                scope.spawn(move || {
                    while let Some(position) = queue.lock().ok().and_then(|mut pending| pending.pop()) {
                        let request = request_for(&files[position], &project_dir, &arguments);
                        let outcome = ingest::document(&request).ok();
                        if let Ok(mut sink) = collected.lock() {
                            sink[position] = outcome;
                        }
                        let _ = sender.send(());
                    }
                });
            }
            for _ in 0..concurrency {
                let _ = receiver.recv();
            }
        });
    } else {
        for (position, file) in files.iter().enumerate() {
            let outcome = ingest::document(&request_for(file, project_dir, arguments)).ok();
            let mut sink = collected.lock().expect("the results are not poisoned");
            sink[position] = outcome;
        }
    }

    let snapshot = collected.lock().map(|sink| sink.clone()).unwrap_or_default();
    let failed = report(&files, &snapshot);
    // The parallel branch closes with the count, the way `main` does; a sequential run does
    // not print it, and neither side does here.
    if parallel > 0 {
        println!("\n  {}/{} document(s) ok ({parallel} workers)", files.len() - failed, files.len());
    }
    Ok(exit_code(failed == 0))
}

/// The request one document of the batch gets: the flags the command line carries, with
/// `--summarize` defaulting on and deferred by `--polished`, exactly as `main` resolves them.
pub fn request_for<'a>(file: &'a Path, project_dir: &'a Path, arguments: &Arguments) -> ingest::Request<'a> {
    ingest::Request {
        source: file,
        project_dir,
        summarize: arguments.summarize.unwrap_or(true) && !arguments.polished,
        force: arguments.force,
        compress: arguments.compress,
        fallback_chars: std::env::var("DATA_CRUNCHER_PDF_FALLBACK_CHARS")
            .ok()
            .and_then(|value| value.trim().parse().ok()),
        summarize_timeout: arguments.summarize_timeout,
        ocr: arguments.ocr,
    }
}

/// `checksum[:16]` — the digest a dry-run line names.
fn short(checksum: &str) -> String {
    checksum.chars().take(16).collect()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worker_count_floors_at_one_and_caps_at_four() {
        assert_eq!(job_count(Some(0)), 1, "values below one mean one document at a time");
        assert_eq!(job_count(Some(-3)), 1);
        assert_eq!(job_count(Some(9)), 9, "an explicit count is the caller's own");
        // No flag: the environment, then the machine. Either way the default caps at four.
        let resolved = job_count(None);
        assert!((1..=4).contains(&resolved), "{resolved}");
    }

    #[test]
    fn the_batch_takes_supported_files_in_name_order() {
        let directory = std::env::temp_dir().join("cruncher-batch-listing");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the directory");
        for name in ["zeta.txt", "Alpha.pdf", "notes.md", "middle.epub"] {
            std::fs::write(directory.join(name), b"x").expect("the file is written");
        }
        let files = supported_files(&directory);
        let names: Vec<String> = files
            .iter()
            .map(|path| path.file_name().unwrap_or_default().to_string_lossy().into_owned())
            .collect();
        // Case-folded, as the batch sorts, and the unsupported extension is left out.
        assert_eq!(names, vec!["Alpha.pdf".to_string(), "middle.epub".to_string(), "zeta.txt".to_string()]);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_missing_result_reports_as_an_error_and_counts_as_a_failure() {
        let directory = std::env::temp_dir().join("cruncher-batch-report");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the directory");
        let files = vec![directory.join("a.txt"), directory.join("b.txt")];
        let failed = report(&files, &[None, None]);
        assert_eq!(failed, 2, "no result is an error, and both files count");
        let _ = std::fs::remove_dir_all(&directory);
    }
}
