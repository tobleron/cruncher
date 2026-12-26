//! Summarising (task 00244, Phase 5): the request shapes, the source split, the
//! checkpoint record and the published `summaries/` layout.
//!
//! The model call is **in Rust**: `run.rs` reaches the local endpoint through `crates/llm`
//! (`llm::complete`, twice — once per source part, and once for a synthesis when a chapter did
//! not fit in a single request). The reference implementation in `_python_scripts/summarizing/`
//! reaches the same endpoint over `urlopen`, and that side is **frozen** (the reader,
//! 2026-12-19): parity answered its question and is kept as the comparison, not as the
//! transport. What lands here is everything around the call: how a chapter's source is split,
//! what the request says, what a checkpoint records, and how the summary pair is written.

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
