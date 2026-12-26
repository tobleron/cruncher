//! The editorial pass (task 00244, Phase 5): a faithful copy-edit of each chunk, not a
//! summary.
//!
//! Ported from `_python_scripts/processing/editorial.py`. The LLM call stays behind the seam — the
//! endpoint transport is Python-side until the whole pipeline moves — so what lands here is
//! everything around it: the two prompt texts, the provenance block, the header stripping,
//! the non-English term protection, the checkpoint rule and the aggregated document.
//!
//! The distinguishing claim of this stage is that it *loses nothing*: the model may repair
//! garbling, and the deterministic parts restore exact source spelling for terms the
//! dictionary does not know.

pub mod agreement;
pub mod body;
/// **One element's own confidence** (`00397`): both figures — the element's evidence and the classifier's score — with
/// the lower one deciding, so a gate fires on an element and not on the page holding it.
pub mod element;
/// **The report over every scope** (`00397`, step 4): one figure per element over the **20** elements and the **5**
/// classes of the look, so Gate B reads a number and not a claim.
pub mod element_report;
/// **Which gates open on one element at one page** (`00398`, step 3): both gates read on the same lists the published
/// figures rest on, and the crop's source carried beside them so the fallback is visible.
pub mod gate;
/// **The per-write check** (`00380`): what a chapter carries against the base model, and the named rows it produces.
pub mod check;
/// **What the book's own pages carry** (`00380`): the reading that turns an absence into a verdict, per page range.
pub mod page_side;
/// **The word list the spelling check reads** (`00381`): every dictionary source collapsed into one flat list.
pub mod spelling;
/// **The check itself** (`00381`): the words a chapter carries that the list does not know, and the rule on which one may
/// be corrected.
pub mod spellcheck;
/// **The finished book, read for what looks wrong** (`00400`): four shapes run over the assembled edition, each
/// measured on every live entry, so a suspicion is flagged before a vision pass confirms it.
pub mod suspicion;
pub mod difflib;
/// **The finished edition, read for its shape** (`00409`) — the reader's four families, plus the space rules and the
/// ebook geometry measured off `docs/base_book.adoc`.
pub mod edition_shape;
pub mod fidelity;
pub mod furniture;
pub mod order;
pub mod run;
pub mod document;
pub mod provenance;
pub mod prompt;
pub mod report;
pub mod titles;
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