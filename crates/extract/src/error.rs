//! The error type of the extraction crate.
//!
//! The pipeline is a chain of stages, so a failure has to say **which** stage
//! failed rather than carry a string (`rust-best-practices` ch. 4): a service
//! that answered `{"status": "error", "stage": "checksum"}` becomes
//! [`ExtractError::Stage`], and the reader can tell a missing file from a
//! malformed answer from a version the Rust side does not speak.

use std::path::PathBuf;

use serde_json::Error as JsonError;

/// Every way the extraction contract can fail.
#[derive(Debug, thiserror::Error)]
pub enum ExtractError {
    /// The document asked for was not there to read.
    #[error("no document to extract: {path}")]
    Source { path: PathBuf },

    /// No reader takes this format, so there is nothing to run.
    ///
    /// Its own variant rather than [`ExtractError::Engine`] because the two ask different
    /// questions: an engine failure is a document the engine could not read, and this is a
    /// document no reader was written for. It also removes a fall the pipeline used to make
    /// (task `00282`) — an unreadable extension used to start the Python service, which would
    /// have answered the same way, having been started for nothing.
    #[error("no reader takes {path}: the engine reads .pdf, .epub, .docx, .txt and .html")]
    Format { path: PathBuf },

    /// The service answered, and named the stage that failed.
    #[error("extraction failed at stage `{stage}`: {message}")]
    Stage { stage: String, message: String },

    /// The service failed without answering: an exit code and its stderr.
    #[error("extraction service exited with {code}: {message}")]
    Service { code: i32, message: String },

    /// The native PDF engine could not be bound or could not read the document
    /// (task 00249). The engine is in-process, so a failure here has no exit code
    /// and no stderr — the message is all there is, and it names the cause.
    #[error("the PDF engine failed: {message}")]
    Engine { message: String },

    /// A page's recognition failed (`crates/ocr`). The failure keeps its own shape rather than
    /// becoming a string, so a caller can still tell a missing binary from a timeout
    /// (task 00251).
    #[error("recognition failed: {0}")]
    Ocr(#[from] ocr::OcrError),

    /// The in-process reader failed (`crates/ocr::model`, task `00284`). Kept apart from
    /// [`ExtractError::Ocr`] because the two fail differently: the binary's failure is a timeout or a
    /// non-zero exit, and the session's is a missing weight file or a page ONNX could not read — and
    /// `00282`'s rule is that the failure names what would have prevented it.
    #[error("the reading engine failed: {0}")]
    Model(#[from] ocr::ModelError),

    /// The service answered in a schema this crate does not speak.
    #[error("schema version {found}, this crate reads {expected}")]
    Schema { found: u32, expected: u32 },

    /// The answer was not the JSON document it claims to be.
    #[error("could not read the service's answer: {0}")]
    Malformed(#[from] JsonError),

    /// The service could not be started at all.
    #[error("could not run the extraction service: {0}")]
    Io(#[from] std::io::Error),
}

impl ExtractError {
    /// The stage the failure is attributed to, when the service named one.
    pub fn stage(&self) -> Option<&str> {
        match self {
            ExtractError::Stage { stage, .. } => Some(stage),
            _ => None,
        }
    }
}