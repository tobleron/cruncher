//! Summarising (task 00244, Phase 5): the request shapes, the source split, the
//! checkpoint record and the published `summaries/` layout.
//!
//! The model call stays behind the seam — `DocumentSummarizer._complete` reaches the local
//! endpoint over `urlopen`, and that transport is owned by the Python side until the whole
//! pipeline moves (the reader's ordering: the PDF engine last, and with it the parts that
//! only it can serve). What lands here is everything around the call: how a chapter's
//! source is split, what the request says, what a checkpoint records, and how the summary
//! pair is written.

pub mod assemble;
pub mod checkpoint;
pub mod payload;
pub mod polished;
pub mod prompt;
pub mod pyrepr;
pub mod run;
pub mod save;
pub mod split;

pub use prompt::{PROMPT_VERSION, DEFAULT_MAX_WORDS, DEFAULT_MAX_SOURCE_CHARS};
