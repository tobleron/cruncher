//! Whether OCR runs, and on what terms (task 00251).
//!
//! The reference's `_ocr_policy` (`_python_scripts/processing/crunch.py`, line 104 and line 802):
//! `True` forces it, `False` disables it, and `None` is auto — and auto means **the document's
//! quality pass found image-only pages**, which is a fact about the whole document rather than a
//! per-page guess. The three states are why `--ocr` and `--no-ocr` are two flags and not one.

use std::path::PathBuf;
use std::time::Duration;

/// How long Tesseract may run on one page when the environment says nothing
/// (`DATA_CRUNCHER_OCR_TIMEOUT`, seconds).
const DEFAULT_TIMEOUT_SECONDS: u64 = 120;
/// The render scale when the environment says nothing (`DATA_CRUNCHER_OCR_DPI`).
const DEFAULT_SCALE: f32 = 2.0;
/// The recognition language when the environment says nothing (`DATA_CRUNCHER_OCR_LANGUAGE`).
const DEFAULT_LANGUAGE: &str = "eng";

/// Which reader answers (`DATA_CRUNCHER_OCR_ENGINE`, task `00284`).
///
/// **The model is the default and the binary is reached by a variable** — the same shape
/// `DATA_CRUNCHER_EXTRACTION_ENGINE=python` has, and the same rule `00282` stated: nothing defers to
/// another engine automatically. Tesseract stays reachable because `00255`'s figures were taken with it
/// and the parity jobs compare against them, not because the product needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    /// The in-process reader (`crates/ocr::model`) — ONNX Runtime through `ort`, no subprocess.
    Model,
    /// The C++ binary over a pipe (`crates/ocr::tesseract`).
    Tesseract,
}

impl Engine {
    /// The reader the environment names. Anything unrecognised is the model, because the model is the
    /// product's reader and a misspelling is not a request for the binary.
    pub fn from_environment() -> Self {
        match variable("DATA_CRUNCHER_OCR_ENGINE").map(|value| value.to_ascii_lowercase()).as_deref() {
            Some("tesseract") | Some("binary") | Some("cpp") => Self::Tesseract,
            _ => Self::Model,
        }
    }

    /// The label the report names the reader by.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Model => "in-process model",
            Self::Tesseract => "tesseract binary",
        }
    }
}

/// What the caller asked for, and what the environment says.
#[derive(Debug, Clone, PartialEq)]
pub struct Policy {
    /// `Some(true)` forces OCR, `Some(false)` disables it, `None` is auto.
    pub requested: Option<bool>,
    /// `DATA_CRUNCHER_OCR_LANGUAGE`.
    pub language: String,
    /// `DATA_CRUNCHER_OCR_DPI`, the render scale the caller applies.
    pub scale: f32,
    /// `DATA_CRUNCHER_OCR_TIMEOUT`.
    pub timeout: Duration,
    /// `shutil.which("tesseract")` — `None` when no binary is on the PATH.
    pub executable: Option<PathBuf>,
    /// `DATA_CRUNCHER_OCR_ENGINE` — which reader answers (`00284`).
    pub engine: Engine,
}

impl Policy {
    /// The policy the environment gives, for the caller's own request.
    pub fn from_environment(requested: Option<bool>) -> Self {
        Policy {
            requested,
            language: variable("DATA_CRUNCHER_OCR_LANGUAGE").unwrap_or_else(|| DEFAULT_LANGUAGE.to_string()),
            scale: variable("DATA_CRUNCHER_OCR_DPI").and_then(|value| value.parse().ok()).unwrap_or(DEFAULT_SCALE),
            timeout: Duration::from_secs(
                variable("DATA_CRUNCHER_OCR_TIMEOUT").and_then(|value| value.parse().ok()).unwrap_or(DEFAULT_TIMEOUT_SECONDS),
            ),
            executable: tesseract(),
            engine: Engine::from_environment(),
        }
    }

    /// Whether OCR runs for this document.
    ///
    /// `image_only_pages` is the caller's quality pass — the pages whose images have no text
    /// equivalent — and an empty one means auto decides **off**.
    pub fn enabled(&self, image_only_pages: &[u32]) -> bool {
        match self.requested {
            Some(true) => true,
            Some(false) => false,
            None => !image_only_pages.is_empty(),
        }
    }

    /// Whether a missing binary is worth raising about: forced means the caller asked for it.
    pub fn demanded(&self) -> bool {
        self.requested == Some(true)
    }
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

/// `shutil.which("tesseract")`: on the PATH, and a file.
fn tesseract() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join("tesseract"))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(requested: Option<bool>) -> Policy {
        Policy {
            requested,
            language: "eng".to_string(),
            scale: DEFAULT_SCALE,
            timeout: Duration::from_secs(1),
            executable: None,
            engine: Engine::Model,
        }
    }

    #[test]
    fn the_three_states_are_the_three_states() {
        assert!(!policy(Some(false)).enabled(&[3]), "off stays off, image-only or not");
        assert!(!policy(Some(false)).demanded());

        assert!(policy(Some(true)).enabled(&[]), "forced runs with nothing found");
        assert!(policy(Some(true)).demanded());

        assert!(!policy(None).enabled(&[]), "auto with no image-only page is off");
        assert!(policy(None).enabled(&[7]), "auto turns on for a document that has them");
        assert!(!policy(None).demanded(), "auto does not raise when the binary is missing");
    }

    #[test]
    fn the_defaults_are_the_reference_s_numbers() {
        assert_eq!(DEFAULT_SCALE, 2.0, "DATA_CRUNCHER_OCR_DPI");
        assert_eq!(DEFAULT_TIMEOUT_SECONDS, 120, "DATA_CRUNCHER_OCR_TIMEOUT");
        assert_eq!(DEFAULT_LANGUAGE, "eng", "DATA_CRUNCHER_OCR_LANGUAGE");
    }

    #[test]
    fn the_model_is_the_default_and_the_binary_is_reached_by_a_variable() {
        // `00282`'s rule, applied to the reader: nothing defers to another engine automatically, so the
        // product's reader is the default and the incumbent is named.
        assert_eq!(Engine::from_environment(), Engine::Model, "unset is the model");
        assert_eq!(Engine::from_environment(), Engine::Model);

        for spelling in ["tesseract", "Tesseract", " binary ", "cpp"] {
            std::env::set_var("DATA_CRUNCHER_OCR_ENGINE", spelling);
            assert_eq!(Engine::from_environment(), Engine::Tesseract, "{spelling} names the binary");
        }

        // A misspelling is not a request for the binary — the default stands.
        std::env::set_var("DATA_CRUNCHER_OCR_ENGINE", "tesseractt");
        assert_eq!(Engine::from_environment(), Engine::Model);
        std::env::remove_var("DATA_CRUNCHER_OCR_ENGINE");
    }
}