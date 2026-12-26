//! Pipeline progress mirroring (task 00244, Phase 7): `_report_progress` from
//! `_python_scripts/processing/crunch.py`.
//!
//! The web app's job board polls a progress file rather than parsing stdout, so a run writes
//! one number set to `DATA_CRUNCHER_PROGRESS_FILE` as it moves — through a `.tmp` sibling and a
//! rename, so a reader never sees a half-written payload. Nothing is printed: the console output
//! of a run is unaffected by whether the environment names a file.
//!
//! The in-process callback the Python side also drives (a terminal bar) has no Rust equivalent;
//! the file is the part an outside runner reads.

use serde_json::json;

/// One progress report, clamped to 0…1 as the pipeline clamps it. `item`/`total` carry item-level
/// counts (a chapter) for a granular bar and are `null` when a stage has none.
pub fn report(fraction: f64, stage: &str, detail: &str, item: Option<usize>, total: Option<usize>) {
    let path = std::env::var("DATA_CRUNCHER_PROGRESS_FILE")
        .ok()
        .filter(|path| !path.trim().is_empty())
        .unwrap_or_default();
    if path.is_empty() {
        return;
    }
    let payload = json!({
        "fraction": fraction.clamp(0.0, 1.0),
        "stage": stage,
        "detail": detail,
        "item": item,
        "total": total,
    });
    let temporary = format!("{path}.tmp");
    if std::fs::write(&temporary, payload.to_string()).is_ok() {
        let _ = std::fs::rename(&temporary, &path);
    }
}

/// A stage's report with no item counts.
pub fn stage(fraction: f64, stage: &str, detail: &str) {
    report(fraction, stage, detail, None, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One test rather than two, because the environment is process-wide and the tests run in
    /// parallel: the same variable cannot be set and unset at once.
    #[test]
    fn a_run_mirrors_its_progress_to_the_named_file_and_nothing_otherwise() {
        let target = std::env::temp_dir().join("cruncher-progress.json");
        let _ = std::fs::remove_file(&target);

        // No file named: nothing is written and nothing fails.
        std::env::remove_var("DATA_CRUNCHER_PROGRESS_FILE");
        stage(0.5, "Extracting structure", "book.pdf");
        assert!(!target.exists(), "an unnamed file is reported nowhere");

        std::env::set_var("DATA_CRUNCHER_PROGRESS_FILE", target.display().to_string());
        report(1.4, "Complete", "entry", Some(3), Some(3));
        let payload: serde_json::Value = serde_json::from_slice(&std::fs::read(&target).expect("the file")).expect("json");
        // Clamped to 1.0, and the key order is the pipeline's insertion order.
        assert_eq!(payload["fraction"], json!(1.0));
        assert_eq!(payload["stage"], json!("Complete"));
        assert_eq!(payload["detail"], json!("entry"));
        assert_eq!(payload["item"], json!(3));
        assert_eq!(payload["total"], json!(3));
        let keys: Vec<String> = payload.as_object().expect("an object").keys().cloned().collect();
        assert_eq!(keys, vec!["fraction", "stage", "detail", "item", "total"]);
        // No `.tmp` sibling survives: the write went through the rename.
        assert!(!std::path::Path::new(&format!("{}.tmp", target.display())).exists());
        let _ = std::fs::remove_file(&target);
    }
}
