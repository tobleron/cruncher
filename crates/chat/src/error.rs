//! The chat crate's own error type.
//!
//! A retrieval run is a chain of stages — resolve the entry, read the chunks, choose
//! the index, score the candidates — and a failure has to name the stage and the
//! document rather than return a string (`rust-best-practices` ch. 4). Reading a
//! summary that is not there is *not* a failure: `read_summary` answers an empty
//! document the way the Python side does, and the evidence ladder falls to its next
//! leg, so those paths return data rather than raising.

use std::path::PathBuf;

/// Every way a chat-stage retrieval run can fail.
#[derive(Debug, thiserror::Error)]
pub enum ChatError {
    /// The archive entry the document names is not on disk.
    #[error("no archive entry at {path}")]
    Entry { path: PathBuf },

    /// The entry resolves but carries no `chunks_adoc/` directory, so nothing can be retrieved.
    #[error("no chunks found for {document}")]
    NoChunks { document: String },

    /// A compressed entry's payload could not be walked, or one of its members read.
    #[error("could not resolve the entry {document}: {message}")]
    Payload { document: String, message: String },

    /// A file the file system refused.
    #[error("could not read {path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },

    /// A document the pipeline wrote could not be parsed.
    #[error("{path}: {message}")]
    Malformed { path: PathBuf, message: String },

    /// The model endpoint did not answer. `chat.py` raises
    /// `RuntimeError(f"Local LLM request failed at {base_url}: {error}")`, so the base URL is
    /// part of the message the caller prints.
    #[error("Local LLM request failed at {base_url}: {message}")]
    Llm { base_url: String, message: String },
}

impl ChatError {
    /// Wrap an io error against the path it happened on.
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        ChatError::Io { path: path.into(), source }
    }
}

impl From<archive::error::ArchiveError> for ChatError {
    fn from(error: archive::error::ArchiveError) -> Self {
        ChatError::Payload { document: String::new(), message: error.to_string() }
    }
}