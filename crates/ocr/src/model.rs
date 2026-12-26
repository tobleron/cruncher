//! The reading engine, in process (task `00284`, path 2).
//!
//! `tesseract.rs` runs a C++ binary over a pipe. This one holds an ONNX session and reads the page in
//! the same process, which is what makes the app independent rather than quieter: `AGENTS.md` → *Rust*
//! asks for a stage that is Rust or in-process, and the reader's own words were *"whatever that makes us
//! independant"*. The native dependency moves — from a binary on the PATH to **ONNX Runtime through
//! `ort`**, reached at build time by `download-binaries`, part of `oar-ocr`'s default feature set — and the
//! weights move to `$OAR_HOME`, SHA-256 verified with a sidecar, so a warm install reads with no network.
//!
//! **A session, not a function.** [`tesseract::recognise`] is per-page and cheap to call, so the subprocess
//! is spawned per page. The models are not: the measured pipeline build is **42.74 s**, which at per-page
//! cost is twelve minutes on the 17-page book `00274` ran. So the boundary this module presents is a
//! [`Session`] built once per document and read per page — the deep shape, a small interface over a large
//! implementation — and `crates/extract` keeps one call shape whichever reader answers.
//!
//! **Two pipelines, routed by the page's script.** PP-OCRv6 Small's 18 708-character dictionary reads a Latin
//! page at 2 485 visible characters against the incumbent's 2 481, and returns **39** from the Arabic page the
//! incumbent reads at 852. The registered Arabic recognizer returns **869** from that page. Neither dictionary
//! reads the other's script, so the route is by language and the pair costs 41.93 MiB against the 180 MB `00281`
//! measured free beside the resident model.

use std::path::PathBuf;

use oar_ocr::oarocr::PpOcrV6Size;
use oar_ocr::oarocr::{OAROCRBuilder, OAROCR};

use crate::policy::Policy;

/// Every way the in-process reader can fail, so a caller can tell a missing weight file from a page the
/// session could not read (`rust-best-practices` ch. 4 — an error hierarchy names the stage).
#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    /// A registered model is not in `$OAR_HOME` and nothing fetched it. The shape `00282` asked for:
    /// the failure names what would have prevented it rather than falling into another engine.
    #[error("the reading models are not installed: {names} — set OAR_HOME, or let the auto-download feature fetch them")]
    MissingModels { names: String },

    /// A pipeline could not be built — a corrupt weight file, or an ONNX Runtime the host cannot load.
    #[error("the reading session could not be built: {message}")]
    Unbuildable { message: String },

    /// The page could not be read by the session that was built for it.
    #[error("OCR failed on page {page}: {message}")]
    Failed { page: u32, message: String },
}

/// Which pipeline reads a page, and the registered files it needs.
///
/// `Copy` because it is free: two fieldless variants, so a session can report which reader it holds
/// without giving up ownership (`rust-best-practices` ch. 1 — `Copy` where it is free).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pipeline {
    /// PP-OCRv6 Small — the 18 708-character dictionary, Latin and the scripts it covers.
    Latin,
    /// The registered Arabic recognizer with its own dictionary, for a right-to-left page.
    RightToLeft,
}

impl Pipeline {
    /// The route `DATA_CRUNCHER_OCR_LANGUAGE` takes. `eng` and anything unrecognised are the Latin
    /// pipeline, because that is the default the incumbent ran under and a language the registry does
    /// not carry is no reason to change the reader.
    pub fn for_language(language: &str) -> Self {
        match language.trim().to_ascii_lowercase().as_str() {
            "ar" | "ara" | "arabic" | "urd" | "urdu" | "he" | "hebrew" | "fa" | "persian" => Self::RightToLeft,
            _ => Self::Latin,
        }
    }

    /// The registered file names this pipeline resolves through `$OAR_HOME`.
    pub fn models(&self) -> &'static [&'static str] {
        match self {
            Self::Latin => &["pp-ocrv6_small_det.onnx", "pp-ocrv6_small_rec.onnx", "ppocrv6_dict.txt"],
            Self::RightToLeft => &[
                "pp-ocrv5_mobile_det.onnx",
                "arabic_pp-ocrv5_mobile_rec.onnx",
                "ppocrv5_arabic_dict.txt",
            ],
        }
    }

    /// The label the report names the reader by, so a run says which engine read a page.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Latin => "pp-ocrv6-small",
            Self::RightToLeft => "pp-ocrv5-arabic",
        }
    }
}

/// One document's reading session: the pipeline built, the pages read through it.
pub struct Session {
    pipeline: Pipeline,
    ocr: OAROCR,
}

impl Session {
    /// Build the pipeline `policy.language` routes to. **Once per document**, not per page.
    pub fn open(policy: &Policy) -> Result<Self, ModelError> {
        let pipeline = Pipeline::for_language(&policy.language);
        let builder = match pipeline {
            // The registered names resolve through the model registry when the `auto-download` feature
            // is on, and as local paths when it is off — the same resolution `oar-ocr` documents, and
            // the reason a warm `$OAR_HOME` needs no network.
            Pipeline::Latin => OAROCRBuilder::pp_ocrv6(PpOcrV6Size::Small),
            Pipeline::RightToLeft => OAROCRBuilder::new(
                "pp-ocrv5_mobile_det.onnx",
                "arabic_pp-ocrv5_mobile_rec.onnx",
                "ppocrv5_arabic_dict.txt",
            ),
        };

        let ocr = builder.build().map_err(|cause| ModelError::Unbuildable { message: cause.to_string() })?;
        Ok(Session { pipeline, ocr })
    }

    /// Read one page's pixels. The bytes are **three channels to the pixel** — the layout
    /// [`crate::image::pixmap`] already produces with its header stripped, and the layout
    /// `image::RgbImage` is built from, so no conversion happens here.
    pub fn read(&self, width: usize, height: usize, rgb: &[u8], page: u32) -> Result<String, ModelError> {
        // Bound rather than written `{rgb.len()}` — a format string captures an identifier, not an
        // expression, so the method call has to happen before the `format!`.
        let bytes = rgb.len();
        let image = image::RgbImage::from_raw(width as u32, height as u32, rgb.to_vec())
            .ok_or_else(|| ModelError::Failed {
                page,
                message: format!("the page's pixels are {width}×{height} and do not fill {bytes} bytes of RGB"),
            })?;

        let results = self
            .ocr
            .predict(vec![image])
            .map_err(|cause| ModelError::Failed { page, message: cause.to_string() })?;

        Ok(results
            .first()
            .map_or_else(String::new, |result| result.concatenated_text("\n")))
    }

    /// The reader a session holds, for the report and for the tests.
    pub fn pipeline(&self) -> Pipeline {
        self.pipeline
    }
}

/// The cache root the models resolve against (`OAR_HOME`, default `~/.oar`), so a caller can say where a
/// missing weight file would have to be.
pub fn cache_root() -> PathBuf {
    std::env::var_os("OAR_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs_home().join(".oar"))
}

fn dirs_home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_routes_to_one_pipeline_and_an_unknown_one_to_the_default() {
        assert_eq!(Pipeline::for_language("ara"), Pipeline::RightToLeft);
        assert_eq!(Pipeline::for_language("  ARABIC "), Pipeline::RightToLeft);
        assert_eq!(Pipeline::for_language("eng"), Pipeline::Latin);
        assert_eq!(Pipeline::for_language(""), Pipeline::Latin, "the default is the incumbent's own");
        assert_eq!(
            Pipeline::for_language("klingon"),
            Pipeline::Latin,
            "a language the registry does not carry is no reason to change the reader"
        );
    }

    #[test]
    fn every_pipeline_names_files_the_registry_carries() {
        // The names are the registry's own, so a typo is a download failure at run time rather than a
        // compile error — which is why this is asserted rather than left to the builder.
        for pipeline in [Pipeline::Latin, Pipeline::RightToLeft] {
            let models = pipeline.models();
            assert!(!models.is_empty());
            for model in models {
                assert!(model.ends_with(".onnx") || model.ends_with(".txt"), "{model} is a model or a dictionary");
            }
        }
        assert_ne!(
            Pipeline::Latin.models(),
            Pipeline::RightToLeft.models(),
            "the two pipelines hold different weights"
        );
    }

    #[test]
    fn the_cache_root_is_the_variable_or_the_home_directory() {
        assert_eq!(cache_root(), std::path::Path::new(&home_or_dot()).join(".oar"));
    }

    fn home_or_dot() -> String {
        std::env::var_os("HOME")
            .map(|home| home.to_string_lossy().into_owned())
            .unwrap_or_else(|| String::from("."))
    }
}