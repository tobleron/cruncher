//! The page's own elements, read by the layout model (task `00322`).
//!
//! `crates/chunk` decides what a page *is* — a heading, a running head, a glossary entry, a paragraph
//! — from shapes in the text layer: a line's left edge, how many pages repeat it, whether it ends in a
//! terminal mark. That works because it has to, and the measurement that opened this module is what
//! costs it: `headings::classify`'s `head && index == 1` fallback merged page 9's `Frame of Reference`
//! with the `FRAME OF REFERENCE` printed under it into one `## ` heading, and the page's first sentence
//! went inside the title. The two lines are distinguishable by **where they are on the page**, which the
//! text layer does not carry and a layout model does.
//!
//! **A session, not a function**, for the reason [`crate::model`] gives: the measured pipeline build is
//! 42.74 s, so at per-page cost the session is built once per document and read per page. The interface
//! is deliberately small — [`Layout::open`], [`Layout::read`] — over a large implementation, and the
//! page arrives as bytes because this crate holds no PDF library ([`crate::image::rgb`] is the one
//! channel drop).
//!
//! **PP-DocLayoutV4, and the two facts that put it there.** It carries the **25-label** vocabulary the
//! chunking leg needs — `paragraph_title`, `doc_title`, `header`, `footer`, `figure_title`,
//! `table_title`, `aside_text`, `vertical_text` — where DocLayNet's eleven collapse exactly the
//! distinctions the book's defects turn on, and it is **the only family wired in Rust in this workspace**
//! (`oar-ocr-core` 0.11.2, `LayoutDetectionConfig::with_pp_doclayoutv4_defaults()`, 101 registry rows,
//! of which none is `pp-doclayoutv4`). Its regions come back **in the reading order the model decodes**
//! from its successor and relative-order logits, which is what `crates/extract`'s column edge tally is
//! an approximation of.
//!
//! **The weights are not in the registry**, so they are a file in the project folder rather than a name
//! resolved by `$OAR_HOME` — [`weights`] and the reader's rule, 2026-12-16: *"Any models should be under
//! models folder in our project directory not in other places."*
//!
//! **What this module does not fix.** The text layer's own fusions — `onethird`, `wellknown`,
//! `being scientif`, `PHYS ICAL` — are `FPDFText_GetBoundedText` output and sit upstream of any layout
//! detector; they are task `00320`'s second half and the `segments()` route.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use image::RgbImage;
use oar_ocr::domain::tasks::layout_detection::LayoutDetectionConfig;
use oar_ocr::predictors::LayoutDetectionPredictor;

use oar_ocr::core::ModelSource;

/// Every way the layout leg can fail, so a caller can name a missing weight file apart from a page the
/// session could not read (`rust-best-practices` ch. 4 — an error hierarchy names the stage).
#[derive(Debug, thiserror::Error)]
pub enum LayoutError {
    /// The layout weights are not where the run looks for them. The shape `00282` asked for: the failure
    /// names what would have prevented it rather than falling into another route.
    #[error("the layout model is not installed: {path} — set DATA_CRUNCHER_LAYOUT_MODEL, or place inference.onnx in portable_tools/models/")]
    MissingModel { path: PathBuf },

    /// The session could not be built — a corrupt weight file, or an ONNX Runtime the host cannot load.
    #[error("the layout session could not be built: {message}")]
    Unbuildable { message: String },

    /// A page could not be read by the session that was built for it.
    #[error("layout detection failed on page {page}: {message}")]
    Failed { page: u32, message: String },
}

/// One labelled region of the page, in the pixels the model was handed.
///
/// `x`/`y` are the box's top-left and `right`/`bottom` its far corner, so a caller compares them against
/// `LineFacts.x` — the same coordinate space `crates/extract` reads its edges in. A box is **two points**,
/// not four, for the models without a quadrilateral head; V4 returns a quadrilateral and the axis-aligned
/// box is the one the crate decodes it to.
// **Both directions, and why** (task `00322`): `PageText` is the extraction contract and a region rides on
// it, so an element is written into a version-3 document and read back out of one. `Deserialize` is not
// optional — the wire is read as well as written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Element {
    /// The model's own label — `paragraph_title`, `header`, `text`, and so on. Kept as the string the
    /// model prints so a label the vocabulary gains needs no edit here.
    pub label: String,
    /// The model's confidence, 0.0 to 1.0.
    pub score: f32,
    pub x: f32,
    pub y: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Element {
    /// The model's own record, reduced to the four numbers and the label a caller reads.
    fn from(element: &oar_ocr::domain::tasks::layout_detection::LayoutDetectionElement) -> Self {
        let xs: Vec<f32> = element.bbox.points.iter().map(|point| point.x).collect();
        let ys: Vec<f32> = element.bbox.points.iter().map(|point| point.y).collect();

        Self {
            label: element.element_type.clone(),
            score: element.score,
            x: xs.iter().copied().fold(f32::MAX, f32::min),
            y: ys.iter().copied().fold(f32::MAX, f32::min),
            right: xs.iter().copied().fold(f32::MIN, f32::max),
            bottom: ys.iter().copied().fold(f32::MIN, f32::max),
        }
    }
}

/// One page's reading: what the model found on it, and whether the order is the model's own.
///
/// `reading_order` is worth carrying because `oar-ocr` reports it as a fact rather than a promise — when
/// `true`, a consumer can read the elements as printed order and skip its own sorting.
#[derive(Debug, Clone)]
pub struct Page {
    pub elements: Vec<Element>,
    pub reading_order: bool,
}

/// One document's layout session: the detector built once, the pages read through it.
pub struct Layout {
    predictor: LayoutDetectionPredictor,
}

impl Layout {
    /// Build the detector over the weights `weights()` names. **Once per document**, not per page.
    pub fn open(source: impl Into<ModelSource>) -> Result<Self, LayoutError> {
        let source = source.into();

        // **Named, not routed around** (`00282`'s rule): an in-memory source has no path to check, and a
        // path that is not there is the one failure a caller can act on before the page is read.
        if let Some(path) = source.as_path() {
            if !path.exists() {
                return Err(LayoutError::MissingModel { path: path.to_path_buf() });
            }
        }

        let predictor = LayoutDetectionPredictor::builder()
            // The thresholds and merge modes the model was trained with, so duplicate suppression and
            // containment compare the quadrilaterals the model predicts rather than the default preset's.
            .with_config(LayoutDetectionConfig::with_pp_doclayoutv4_defaults())
            .model_name("pp_doclayoutv4")
            .build(source)
            .map_err(|cause| LayoutError::Unbuildable { message: cause.to_string() })?;

        Ok(Layout { predictor })
    }

    /// Read one page's pixels. The bytes are **three channels to the pixel** — the same layout
    /// [`crate::image::rgb`] produces and `image::RgbImage` is built from, so no conversion happens.
    pub fn read(&self, width: usize, height: usize, rgb: &[u8], page: u32) -> Result<Page, LayoutError> {
        let image = RgbImage::from_raw(width as u32, height as u32, rgb.to_vec()).ok_or_else(|| {
            LayoutError::Failed {
                page,
                message: format!("the page's pixels are {width}×{height} and do not fill {} bytes of RGB", rgb.len()),
            }
        })?;

        let result = self
            .predictor
            .predict_detailed(vec![image])
            .map_err(|cause| LayoutError::Failed { page, message: cause.to_string() })?;

        let elements = result
            .elements
            .into_iter()
            .next()
            .unwrap_or_default()
            .iter()
            .map(Element::from)
            .collect();

        Ok(Page { elements, reading_order: result.is_reading_order_sorted })
    }
}

/// The layout weights. `DATA_CRUNCHER_LAYOUT_MODEL` names the file; the default is the **project folder's**
/// `portable_tools/models/inference.onnx` — one models folder for the whole install, the reader's question of
/// 2026-12-21, and `portable_tools/models/` is gitignored as the root `models/` was.
///
/// **Anchored to the crate, not to the working directory.** `CARGO_MANIFEST_DIR` is `crates/ocr`, so
/// `../..` is the repository root and the same build finds the weights from the root, from `crates/`, from
/// `ui/` and from a test run inside any crate — which a cwd-relative path does not, and `cargo test` runs
/// from the package root rather than the workspace root. The examples take the same anchor
/// (`crates/extract/examples/geometry.rs`), and `00282`'s discipline is kept: a run with none bound is
/// **told** which variable would have prevented it rather than quietly taking another route.
pub fn weights() -> PathBuf {
    std::env::var_os("DATA_CRUNCHER_LAYOUT_MODEL")
        .map(PathBuf::from)
        .unwrap_or_else(|| project_folder().join("portable_tools").join("models").join("inference.onnx"))
}

/// The repository root, from this crate's own manifest directory.
///
/// **Crate-internal and not part of the API**, because [`crate::yolo`] resolves its own weights from the same root:
/// one folder for the models and one way of naming it, so the two legs cannot point at different trees.
pub(crate) fn project_folder() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weights_are_the_variable_or_the_project_folder() {
        // Cleared rather than asserted against, so the test does not depend on whether the machine has
        // exported the variable — the same reason `crates/ocr`'s other tests resolve rather than assume.
        std::env::remove_var("DATA_CRUNCHER_LAYOUT_MODEL");

        let resolved = weights();
        assert!(
            // **One models folder for the whole install** (the reader, 2026-12-21) — the folder is asserted
            // because a path ending in `models/inference.onnx` from the root would pass a file-only test.
            resolved.ends_with("portable_tools/models/inference.onnx"),
            "the default is the project folder's weights, not the working directory's: {}",
            resolved.display()
        );
        assert!(
            resolved.is_absolute(),
            "anchored to the crate, so a run from any directory finds them: {}",
            resolved.display()
        );

        std::env::set_var("DATA_CRUNCHER_LAYOUT_MODEL", "/tmp/weights.onnx");
        assert_eq!(weights(), PathBuf::from("/tmp/weights.onnx"));
        std::env::remove_var("DATA_CRUNCHER_LAYOUT_MODEL");
    }

    #[test]
    fn a_model_that_is_not_there_is_named_rather_than_routed_around() {
        // `err()` rather than `unwrap_err()`, because a session holding an ONNX Runtime is not `Debug`
        // and the assertion is about the error, not the session.
        let cause = Layout::open("models/absent-inference.onnx")
            .err()
            .expect("a model that is not there fails");
        assert!(
            matches!(cause, LayoutError::MissingModel { .. }),
            "the failure names the file: {cause}"
        );
    }
}