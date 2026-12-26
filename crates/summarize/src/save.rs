//! Publishing the summary pair (task 00244, Phase 7): `save_summaries` and
//! `_publish_summary_pair` from `_python_scripts/summarizing/summarize.py`.
//!
//! Both files are staged **before** either destination is touched, so a write that fails
//! halfway leaves the previous pair intact rather than a new `summary.json` beside an old
//! `summary.md`. That is the whole reason for the staging directory: the pair is two files and
//! a reader can open it at any moment.

use std::path::{Path, PathBuf};

/// Publish `summary.json` and `summary.md` into one directory, restoring the previous pair if
/// either write fails.
///
/// The staging directory is created beside the target (`tempfile.mkdtemp(dir=directory.parent)`)
/// so the rename is within one filesystem and the entry's own directory is the parent.
pub fn publish_pair(directory: &Path, json_content: &str, markdown_content: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let parent = directory.parent().unwrap_or(directory);
    let staging = staging_directory(parent)?;
    let names = [("summary.json", json_content.to_string()), ("summary.md", markdown_content.to_string())];

    let result = publish_into(directory, &staging, &names);
    let _ = std::fs::remove_dir_all(&staging);
    result
}

fn publish_into(directory: &Path, staging: &Path, names: &[(&str, String)]) -> std::io::Result<()> {
    for (name, content) in names {
        std::fs::write(staging.join(name), content)?;
    }
    // Rollback state: every destination that was moved aside, and every one already published.
    let mut backups: Vec<(String, PathBuf)> = Vec::new();
    let mut published: Vec<PathBuf> = Vec::new();

    for (name, _) in names {
        let destination = directory.join(name);
        match std::fs::rename(&destination, staging.join(format!("{name}.previous"))) {
            Ok(()) => backups.push((name.to_string(), staging.join(format!("{name}.previous")))),
            // A destination that does not exist yet is not a failure; `os.replace` raises
            // `FileNotFoundError`, and the Python code guards it with `if destination.exists()`.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return roll_back(directory, &backups, &published, error)
        }
        match std::fs::rename(staging.join(name), &destination) {
            Ok(()) => published.push(destination),
            Err(error) => return roll_back(directory, &backups, &published, error)
        }
    }
    Ok(())
}

/// Put the pair back the way it was: the published files go, and every backup returns.
fn roll_back(directory: &Path, backups: &[(String, PathBuf)], published: &[PathBuf], error: std::io::Error) -> std::io::Result<()> {
    for destination in published {
        let _ = std::fs::remove_file(destination);
    }
    for (name, backup) in backups {
        if backup.exists() {
            let _ = std::fs::rename(backup, directory.join(name));
        }
    }
    Err(error)
}

/// A unique staging directory under `parent`, the way `tempfile.mkdtemp(prefix=…)` is: a clock
/// the process cannot collide with.
fn staging_directory(parent: &Path) -> std::io::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let path = parent.join(format!(".summary-publish-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

/// The two payloads `save_summaries` publishes: the JSON document and the markdown rendering.
pub fn payloads(document: &serde_json::Value, markdown: &str) -> std::io::Result<(String, String)> {
    let json = format!("{}\n", serde_json::to_string_pretty(document)?);
    Ok((json, markdown.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A private parent and a private target inside it, so a test that looks for staging
    /// leftovers next to the target sees only its own (tests run in parallel, and the shared
    /// temp directory is not private to anyone).
    fn directory(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(name).join("summaries");
        let _ = std::fs::remove_dir_all(std::env::temp_dir().join(name));
        std::fs::create_dir_all(&path).expect("the directory");
        path
    }

    #[test]
    fn both_files_land_and_no_staging_directory_survives() {
        let target = directory("cruncher-publish-pair");
        publish_pair(&target, "{}\n", "# Summary\n").expect("the pair publishes");
        assert_eq!(std::fs::read_to_string(target.join("summary.json")).expect("the json"), "{}\n");
        assert_eq!(std::fs::read_to_string(target.join("summary.md")).expect("the md"), "# Summary\n");
        // The staging directory is beside the target and is removed afterwards.
        let leftovers: Vec<String> = std::fs::read_dir(target.parent().expect("a parent"))
            .expect("the parent lists")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".summary-publish-"))
            .collect();
        assert!(leftovers.is_empty(), "no staging directory survives: {leftovers:?}");
        let _ = std::fs::remove_dir_all(&target);
    }

    /// The case the staging exists for: a pair already published is overwritten, and a
    /// second publish replaces both files rather than mixing old and new.
    #[test]
    fn a_second_publish_replaces_both_files() {
        let target = directory("cruncher-publish-replace");
        publish_pair(&target, "first\n", "old").expect("the first pair publishes");
        publish_pair(&target, "second\n", "new").expect("the second pair publishes");
        assert_eq!(std::fs::read_to_string(target.join("summary.json")).expect("the json"), "second\n");
        assert_eq!(std::fs::read_to_string(target.join("summary.md")).expect("the md"), "new");
        let _ = std::fs::remove_dir_all(&target);
    }

    #[test]
    fn the_payloads_carry_a_trailing_newline_and_the_markdown_as_written() {
        let (json, markdown) = payloads(&serde_json::json!({"document": "river"}), "# Summary: river\n").expect("payloads");
        assert!(json.ends_with('\n'), "the JSON file ends with a newline, as the Python one does");
        assert_eq!(json.lines().next(), Some("{"), "the top-level brace is at column zero");
        assert_eq!(json.lines().nth(1), Some("  \"document\": \"river\""), "two-space nesting");
        assert_eq!(markdown, "# Summary: river\n");
    }
}