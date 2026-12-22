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

pub mod agreement;
pub mod body;
/// **The per-write check** (`00380`): what a chapter carries against the base model, and the named rows it produces.
pub mod check;
/// **What the book's own pages carry** (`00380`): the reading that turns an absence into a verdict, per page range.
pub mod page_side;
/// **The word list the spelling check reads** (`00381`): every dictionary source collapsed into one flat list.
pub mod spelling;
/// **The check itself** (`00381`): the words a chapter carries that the list does not know, and the rule on which one may
/// be corrected.
pub mod spellcheck;
pub mod difflib;
pub mod fidelity;
pub mod furniture;
pub mod order;
pub mod run;
pub mod document;
pub mod provenance;
pub mod prompt;
pub mod report;
pub mod terms;

pub use agreement::{Agreement, agreement};
pub use fidelity::{measure, Fidelity};
pub use furniture::{prose, Furniture};
pub use order::{order, Order};
pub use prompt::{EDITOR_SYSTEM_PROMPT, PROMPT_VERSION};
pub use report::Change;
pub use run::{Chapter, Error, Identity, Polisher, Polished, PolishedDocument, identity};
// The provenance block prints page values the way an f-string would; that formatting lives
// with the summarising payload rather than being copied here.
pub use summarize::payload::pyvalue;