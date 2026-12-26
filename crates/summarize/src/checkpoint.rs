//! Per-section checkpoints (task 00244, Phase 5).
//!
//! `summarize.py` records one JSON file per summarised section, keyed by a digest of the
//! chunk name and the section's content, and only reuses one when every field still
//! matches: version, digest, chunk name, model, word budget and prompt version. A run that
//! restarts against a checkpoint directory therefore redoes only the sections whose inputs
//! changed — which matters here because a section costs 67–77 s of inference (task
//! `00215`'s measurement) and a volume is 18–21 hours.
//!
//! The fingerprint is `sha256(content + "\0" + title)`, and the file name is
//! `section-<sha256(chunk_name + "\0" + fingerprint)>.json`, both reproduced exactly: the
//! name is a lookup key on disk, not an internal detail.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The checkpoint record version accepted and written.
pub const CHECKPOINT_VERSION: u32 = 1;

fn sha256_hex(text: &str) -> String {
    use sha2::Digest;
    let mut digest = sha2::Sha256::new();
    digest.update(text.as_bytes());
    hex::encode(digest.finalize())
}

/// The fingerprint of a section: its content and title, the pair that decides whether a
/// stored summary is still about this text.
pub fn fingerprint(content: &str, title: &str) -> String {
    sha256_hex(&format!("{content}\u{0}{title}"))
}

/// The checkpoint file for a chunk, the way `_checkpoint_path` names it.
pub fn checkpoint_path(directory: impl AsRef<Path>, chunk_name: &str, fingerprint: &str) -> PathBuf {
    directory.as_ref().join(format!("section-{}.json", sha256_hex(&format!("{chunk_name}\u{0}{fingerprint}"))))
}

/// One section's saved summary. Fields the acceptance rule reads are typed; the rest are
/// provenance and travel as written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub version: u32,
    pub chunk_name: String,
    pub chunk_sha256: String,
    pub model: String,
    pub max_words: u32,
    pub prompt_version: String,
    pub summary: String,
    pub title: String,
    pub page_range: serde_json::Value,
    pub start_pdf_page: Option<serde_json::Value>,
    pub end_pdf_page: Option<serde_json::Value>,
    pub created_at: String,
}

/// Whether a stored checkpoint may be reused for this run, the way
/// `_load_summary_checkpoint` decides. A missing file is not a failure — an unreadable or
/// mismatched one is simply a section that gets summarised again.
pub fn accepts<'a>(
    checkpoint: &'a Checkpoint,
    chunk_name: &str,
    fingerprint: &str,
    model: &str,
    max_words: u32,
) -> Option<&'a str> {
    let summary = checkpoint.summary.trim();
    (checkpoint.version == CHECKPOINT_VERSION
        && checkpoint.chunk_sha256 == fingerprint
        && checkpoint.chunk_name == chunk_name
        && checkpoint.model == model
        && checkpoint.max_words == max_words
        && checkpoint.prompt_version == crate::prompt::PROMPT_VERSION
        && !summary.is_empty())
        .then_some(summary)
}

/// Read a checkpoint file. An unreadable or mismatched file returns `None` rather than
/// raising, so a run resumes on the sections it can.
pub fn load(path: impl AsRef<Path>, chunk_name: &str, fingerprint: &str, model: &str, max_words: u32) -> Option<String> {
    let bytes = std::fs::read(path.as_ref()).ok()?;
    let checkpoint: Checkpoint = serde_json::from_slice(&bytes).ok()?;
    accepts(&checkpoint, chunk_name, fingerprint, model, max_words).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checkpoint(summary: &str) -> Checkpoint {
        Checkpoint {
            version: CHECKPOINT_VERSION,
            chunk_name: "chunk_001_River.md".to_string(),
            chunk_sha256: fingerprint("the river", "River"),
            model: "local".to_string(),
            max_words: 150,
            prompt_version: crate::prompt::PROMPT_VERSION.to_string(),
            summary: summary.to_string(),
            title: "River".to_string(),
            page_range: serde_json::json!("1-9"),
            start_pdf_page: Some(serde_json::json!(1)),
            end_pdf_page: Some(serde_json::json!(9)),
            created_at: "2026-12-14T00:00:00".to_string(),
        }
    }

    #[test]
    fn a_matching_checkpoint_is_reused_trimmed() {
        let record = checkpoint("  the river charter  ");
        assert_eq!(
            accepts(&record, record.chunk_name.as_str(), record.chunk_sha256.as_str(), "local", 150),
            Some("the river charter")
        );
    }

    #[test]
    fn a_stale_checkpoint_is_not_reused() {
        let record = checkpoint("the river charter");
        assert_eq!(accepts(&record, "other.md", record.chunk_sha256.as_str(), "local", 150), None);
        assert_eq!(accepts(&record, record.chunk_name.as_str(), "deadbeef", "local", 150), None);
        assert_eq!(accepts(&record, record.chunk_name.as_str(), record.chunk_sha256.as_str(), "other-model", 150), None);
        assert_eq!(accepts(&record, record.chunk_name.as_str(), record.chunk_sha256.as_str(), "local", 200), None);
        let empty = checkpoint("   ");
        assert_eq!(
            accepts(&empty, empty.chunk_name.as_str(), empty.chunk_sha256.as_str(), "local", 150),
            None
        );
    }

    #[test]
    fn the_file_name_is_keyed_by_chunk_and_fingerprint() {
        let path = checkpoint_path("/tmp/checkpoints", "chunk_001.md", "cafe");
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(file.starts_with("section-") && file.ends_with(".json"), "{file}");
        // The same inputs give the same name, which is what makes the file a lookup key.
        assert_eq!(path, checkpoint_path("/tmp/checkpoints", "chunk_001.md", "cafe"));
        assert_ne!(path, checkpoint_path("/tmp/checkpoints", "chunk_002.md", "cafe"));
    }
}