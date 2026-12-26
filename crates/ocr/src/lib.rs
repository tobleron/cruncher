//! Reading a picture: the OCR concern of the pipeline (task 00251, out of `crates/extract`).
//!
//! One Tesseract binary, one page at a time, and the rule that decides whether its answer is
//! used. The rules are the reference's (`_python_scripts/processing/crunch.py`, line 993) and the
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
pub mod yolo;

pub use chars::visible_chars;
pub use image::{pixmap, rgb};
pub use layout::{weights, Element, Layout, LayoutError, Page};
pub use yolo::{weights as yolo_weights, Yolo, YoloError};
pub use model::{ModelError, Pipeline, Session};
pub use policy::{Engine, Policy};
pub use substitute::{decide, Outcome};
pub use tesseract::{recognise, OcrError};

/// **An ONNX Runtime session from a model on disk, on the environment the OCR leg already built.**
///
/// A second leg takes this rather than building its own runtime, so the thread pool and the logging level are **one
/// configuration and not two** — which is why `yolo.rs` reaches the environment the same way, and why the picture
/// leg's upscaler (`crates/extract`, task `00326` round 7) does too. `ort::Environment` is not re-exported at the
/// crate root, so the session is built here and handed over rather than the environment being carried across.
///
/// **The error is a string** because the two legs each carry their own error type and neither owns this one.
pub fn ort_session(path: &std::path::Path) -> Result<ort::session::Session, String> {
    let environment = oar_ocr::core::inference::initialize_ort_environment().map_err(|cause| cause.to_string())?;

    ort::session::Session::builder(&environment)
        .and_then(|mut builder| builder.commit_from_file(path))
        .map_err(|cause| cause.to_string())
}