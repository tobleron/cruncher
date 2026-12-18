//! The error type of the archive crate.
//!
//! An archive entry is a set of files with recorded digests, so a failure has to
//! say **which** check failed and **on which file** (`rust-best-practices` ch. 4):
//! a checksum mismatch names the member, a corrupt payload names the entry, and a
//! legacy entry without an integrity manifest is not an error at all.

use std::path::PathBuf;

/// Every way reading or verifying an archive entry can fail.
#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    /// The entry directory was not there, or held no `cksum`.
    #[error("no archive entry at {path}")]
    Entry { path: PathBuf },

    /// The `cksum` manifest line could not be read.
    #[error("unusable cksum in {path}: {message}")]
    Cksum { path: PathBuf, message: String },

    /// The archived original does not carry the digest `cksum` records.
    #[error("checksum mismatch for {member}: recorded {recorded}, found {found}")]
    Checksum { member: String, recorded: String, found: String },

    /// A compressed entry's manifest is missing, unreadable, or malformed.
    #[error("manifest.json in {path}: {message}")]
    Manifest { path: PathBuf, message: String },

    /// A compressed entry's payload could not be decompressed or walked.
    #[error("payload.lzma in {path}: {message}")]
    Payload { path: PathBuf, message: String },

    /// The per-page confidence artefact (`confidence.tsv`, task `00302`) is malformed:
    /// a line that is not `<page> <score>`, an unparseable page or score, or a page twice.
    #[error("confidence.tsv in {path}: {message}")]
    Confidence { path: PathBuf, message: String },

    /// An integrity check failed on a named artefact.
    #[error("integrity in {path}: {message}")]
    Integrity { path: PathBuf, message: String },

    /// The file system refused the read.
    #[error("could not read {path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
}

impl ArchiveError {
    /// Wrap an io error against the path it happened on.
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        ArchiveError::Io { path: path.into(), source }
    }
}