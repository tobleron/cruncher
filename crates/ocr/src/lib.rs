//! Reading a picture: the OCR concern of the pipeline (task 00251, out of `crates/extract`).
//!
//! One Tesseract binary, one page at a time, and the rule that decides whether its answer is
//! used. The rules are the reference's (`legacy/scripts/processing/crunch.py`, line 993) and the
//! ones a re-implementation gets backwards are recorded here:
//!
//! - **A page is thin when its own text is under 40 non-whitespace characters** —
//!   `len("".join(text.split())) >= 40` returns the native text — and only then is it read.
//! - **Whether OCR runs at all is a document-level fact**, taken from the caller's quality pass
//!   ([`policy::Policy::enabled`]), not decided per page.
//! - **The answer is used only where it is longer** than the page's own text, and it is prefixed
//!   `[OCR-derived text; physical page N]` so the chunk says where it came from.
//! - **A timeout keeps the native text**; a non-zero exit does not. A missing binary is the
//!   caller's decision — the reference warns once when auto and raises when forced.
//!
//! The page is rendered by whoever holds the document, so this crate takes bytes and never sees
//! a PDF: [`image::pixmap`] turns the pixels into what Tesseract reads, and
//! [`tesseract::recognise`] runs the binary over them.

pub mod chars;
pub mod image;
pub mod layout;
pub mod model;
pub mod policy;
pub mod substitute;
pub mod tesseract;

pub use chars::visible_chars;
pub use image::{pixmap, rgb};
pub use layout::{weights, Element, Layout, LayoutError, Page};
pub use model::{ModelError, Pipeline, Session};
pub use policy::{Engine, Policy};
pub use substitute::{decide, Outcome};
pub use tesseract::{recognise, OcrError};