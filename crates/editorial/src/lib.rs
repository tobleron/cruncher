//! The editorial pass (task 00244, Phase 5): a faithful copy-edit of each chunk, not a
//! summary.
//!
//! Ported from `legacy/scripts/processing/editorial.py`. The LLM call stays behind the seam — the
//! endpoint transport is Python-side until the whole pipeline moves — so what lands here is
//! everything around it: the two prompt texts, the provenance block, the header stripping,
//! the non-English term protection, the checkpoint rule and the aggregated document.
//!
//! The distinguishing claim of this stage is that it *loses nothing*: the model may repair
//! garbling, and the deterministic parts restore exact source spelling for terms the
//! dictionary does not know.

pub mod body;
pub mod difflib;
pub mod run;
pub mod document;
pub mod provenance;
pub mod prompt;
pub mod report;
pub mod terms;

pub use prompt::{EDITOR_SYSTEM_PROMPT, PROMPT_VERSION};
pub use report::Change;
pub use run::{Chapter, Error, Identity, Polisher, Polished, PolishedDocument, identity};
// The provenance block prints page values the way an f-string would; that formatting lives
// with the summarising payload rather than being copied here.
pub use summarize::payload::pyvalue;