//! The page's own regions, read from its picture (task `00322`).
//!
//! One concern: the layout leg's render-and-read loop, once per page. [`ocr::Layout`] holds the session
//! and the vocabulary; everything here is the Pdfium call and the page's own geometry, which is what
//! `crates/chunk` needs and the text layer does not carry.
//!
//! **Why the page is read twice, and what the second reading is for.** `read::read` answers the page's
//! *text*; this answers what the page is *made of* — a heading, a running head, a figure caption, a
//! glossary entry — by position, over the page's pixels. The measured case is page 9 of *Science of
//! Everyday Things*: `page.text` fuses `Frame of Reference` with the `FRAME OF REFERENCE` printed under
//! it, the two lines are **1.53 pt apart** on separate baselines at x 66.63 and x 96.67, and
//! `headings::classify`'s `head && index == 1` fallback merges both into one `## ` heading and swallows
//! the page's first sentence. Read from the picture the same page answers as **one** `doc_title` region
//! at y 82–103 holding both lines, `paragraph_title` at y 240–253 for `CONCEPT`, `abstract` at y 257–409
//! for the prose, and two `footer` regions plus `number` for the running head at y 751.
//!
//! **Measured over the whole book: 365 of 365 pages in the model's reading order**, 5 956 regions —
//! `text` 3 152, `footer` 708, `paragraph_title` 437, `number` 362, `reference_content` 303,
//! `inline_formula` 205, `header` 218, `image` 130, `abstract` 108, `reference` 66, `figure_title` 64,
//! `vision_footnote` 76, `aside_text` 42, `doc_title` 48, `content` 18, `display_formula` 8, `table` 7,
//! `footnote` 3, `footer_image` 1.
//!
//! **The coordinate space is the same one [`crate::engine::structure::LineFacts`] lives in.** At scale 1.0
//! the model's boxes come back in points from the top-left, so a region's `y` compares against a line's
//! `y` without a conversion — measured on page 9, where `CONCEPT` sits at y 244.38 inside a region at
//! y 240–253.
//!
//! **What runs when the weights are not there.** `DATA_CRUNCHER_LAYOUT=off` never reads; `on` forces the
//! leg and **stops** when the file is missing, naming the variable, which is `00282`'s rule applied to
//! this leg; absent reads when `ocr::weights()` resolves to a file and carries **no regions** when it does
//! not — the same category as [`PageFacts::indents`] being empty on a page with no text layer, where the
//! fact is absent rather than wrong, and `crates/chunk` runs the route it runs today.
//!
//! **Not the line fix.** `read::span_lines` was measured against Pdfium's own segment tree before this
//! leg was written and the segments did not replace it: page 9 gives 80 segments and 76 baselines against
//! 106 span lines and 62 printed lines. A segment is a **span**, finer than a line, so grouping it on
//! baselines reproduces neither reading (`crates/extract/examples/segments.rs`).

use std::path::PathBuf;

use pdfium_render::prelude::{PdfDocument, PdfPageText, PdfRenderConfig, PdfRect};
use serde::{Deserialize, Serialize};

use crate::error::ExtractError;
use crate::engine::map::PageFacts;
use crate::engine::text::normalise;

/// One labelled region of a page, **with the page's own text inside it**.
///
/// The box alone is not enough for [`crates/chunk`], because `PageText::text` is a flat string with no
/// coordinates — a region's band cannot be matched to a line without the text that falls in it. So the
/// leg asks Pdfium for the bounded text of each box, the same `FPDFText_GetBoundedText` call that
/// produces [`PageFacts::text`], normalised the same way, and carries both: the model's label and the
/// page's own reading of what is inside.
///
/// `x`, `y`, `right` and `bottom` are **points from the top-left**, the space `LineFacts.x` and
/// `LineFacts.y` live in, measured at scale 1.0 where the model's boxes come back in those units directly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Region {
    /// The model's own label — `doc_title`, `paragraph_title`, `header`, `footer`, `text`, and so on.
    pub label: String,
    /// The model's confidence, 0.0 to 1.0.
    pub score: f32,
    pub x: f32,
    pub y: f32,
    pub right: f32,
    pub bottom: f32,
    /// The page's own text inside the box, normalised as [`PageFacts::text`] is.
    pub text: String,
}

impl Region {
    /// The model's record, with the page's own bounded text added.
    ///
    /// **The vertical conversion is at this boundary.** The model's `y` measures from the top of the page
    /// downward and Pdfium's user space measures from the bottom upward, so a box becomes
    /// `bottom = height - y` and `top = height - bottom` — the same conversion `read.rs` makes for a
    /// character's baseline, and the one the reference's 42 % rule applies to.
    fn of(element: &ocr::Element, page_height: f64, scale: f32, text: &PdfPageText<'_>) -> Self {
        let (x, y, right, bottom) = to_points(element, scale);

        let rect = PdfRect::new_from_values(
            (page_height - bottom as f64) as f32,
            x,
            (page_height - y as f64) as f32,
            right,
        );

        Self {
            label: element.label.clone(),
            score: element.score,
            x,
            y,
            right,
            bottom,
            text: normalise(&text.inside_rect(rect)),
        }
    }
}

/// The model's box in **points**, from the top-left, and the page height it converts against.
///
/// **The render scale is the reason this exists** (task `00322`). The model reads the pixels the render
/// produced, so at `DATA_CRUNCHER_LAYOUT_DPI=2.0` a page of 620×791 pt arrives as 1241×1582 px and every
/// box comes back in those units. Measured before the division: page 9's `doc_title` at x 189, y 164 and a
/// `footer` at y 1496 — pixels, against the same regions at x 94, y 82 and y 747 at scale 1.0 — and the
/// bounded text was taken from a rect three times the page's size, so `abstract` carried the running head
/// and `paragraph_title` carried a fragment of the body. Dividing by the scale is what makes a region
/// comparable with [`crate::engine::structure::LineFacts`], which is in points.
/// **Public because the measurement reads it** (`00396`): the agreement check compares a region against the page's
/// own lines, and the second classifier's boxes come back in the same pixels the first's do, so the two are reduced
/// by the same function and not by a second copy of the arithmetic.
pub fn to_points(element: &ocr::Element, scale: f32) -> (f32, f32, f32, f32) {
    // A scale of zero or less would divide by nothing, and the environment's own default is 2.0.
    let factor = if scale > 0.0 { 1.0 / scale as f64 } else { 1.0 };

    let convert = |value: f32| (value as f64 * factor) as f32;

    (
        convert(element.x),
        convert(element.y),
        convert(element.right),
        convert(element.bottom),
    )
}

/// The render scale when the environment says nothing (`DATA_CRUNCHER_LAYOUT_DPI`).
///
/// The same default the OCR leg takes, and the scale the measurement was taken at: page 9 renders to
/// 1241×1582 px at 2.0 and to 620×791 at 1.0, and the model's boxes are in the second's units.
const DEFAULT_SCALE: f32 = 2.0;

/// What the environment says about the layout leg.
#[derive(Debug, Clone, PartialEq)]
pub struct Policy {
    /// `Some(true)` forces the leg, `Some(false)` disables it, `None` is auto.
    pub requested: Option<bool>,
    /// `DATA_CRUNCHER_LAYOUT_DPI`, the render scale the leg applies.
    pub scale: f32,
    /// `DATA_CRUNCHER_LAYOUT_MODEL`, defaulting to the project folder's `portable_tools/models/inference.onnx`.
    pub weights: PathBuf,
}

impl Policy {
    /// The policy the environment gives.
    pub fn from_environment() -> Self {
        Policy {
            requested: match variable("DATA_CRUNCHER_LAYOUT").map(|value| value.to_ascii_lowercase()).as_deref() {
                Some("on") | Some("true") | Some("1") => Some(true),
                Some("off") | Some("false") | Some("0") => Some(false),
                _ => None,
            },
            scale: variable("DATA_CRUNCHER_LAYOUT_DPI")
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_SCALE),
            weights: ocr::weights(),
        }
    }
}

/// Read every page's regions into [`PageFacts::regions`], in place.
///
/// **One session for the whole document**, not one per page — the same boundary [`crate::engine::ocr`]
/// draws, for the same reason it gives: the measured pipeline build is 42.74 s, and a session built per
/// page would cost minutes on a book the summariser already costs days on.
pub fn apply(document: &PdfDocument<'_>, pages: &mut [PageFacts]) -> Result<(), ExtractError> {
    let policy = Policy::from_environment();
    let present = policy.weights.is_file();

    match policy.requested {
        // Disposed of first, so a forced run does not fail on a machine that asked for neither.
        Some(false) => return Ok(()),
        Some(true) if !present => {
            return Err(ExtractError::Engine {
                message: format!(
                    "the layout model is forced and {} is not there — set DATA_CRUNCHER_LAYOUT_MODEL, or place inference.onnx in portable_tools/models/",
                    policy.weights.display()
                ),
            });
        }
        // Auto with no weights: the fact is absent, and the pages carry none. Not a fall into another
        // engine — there is no other engine for this leg, and `crates/chunk` reads the text layer as it
        // reads it today.
        _ if !present => return Ok(()),
        _ => {}
    }

    let scale = policy.scale;
    let layout = ocr::Layout::open(policy.weights)
        .map_err(|cause| ExtractError::Engine { message: format!("the layout leg could not be opened: {cause}") })?;

    let available = document.pages();

    for page in pages.iter_mut() {
        // **The page's own number, not the slice's position** (task `00322`). `PageFacts::n` is 1-based and
        // the document's pages are 0-based, so the index is `n - 1` — and taking the position instead read
        // the *first* pages of the document while labelling them with the slice's own numbers. Measured: a
        // slice of pages 8–11 reported **1 / 7 / 37 / 25** regions where the session reads those pages at
        // **16 / 16 / 18**, because it had rendered pages 1–4. Both call sites today pass the whole book,
        // where the two coincide, so the trap was latent rather than live.
        let Some(index) = page.n.checked_sub(1) else {
            return Err(ExtractError::Engine { message: format!("page {} has no physical page", page.n) });
        };

        let pdf_page = available
            .get(index as i32)
            .map_err(|cause| ExtractError::Engine { message: format!("page {} could not be loaded: {cause}", page.n) })?;

        let config = PdfRenderConfig::new()
            .set_target_width((pdf_page.width().value * scale) as i32)
            .set_target_height((pdf_page.height().value * scale) as i32);

        let bitmap = pdf_page
            .render_with_config(&config)
            .map_err(|cause| ExtractError::Engine { message: format!("page {} could not be rendered: {cause}", page.n) })?;

        let width = bitmap.width().max(0) as usize;
        let height = bitmap.height().max(0) as usize;

        let read = layout
            .read(width, height, &ocr::rgb(&bitmap.as_rgba_bytes()), page.n)
            .map_err(|cause| ExtractError::Engine { message: format!("page {} could not be read: {cause}", page.n) })?;

        // **The page's own text inside each box**, so the label can be matched to a line. The text layer is
        // taken per page because the bounded-text call is the one that produces [`PageFacts::text`].
        let text_layer = pdf_page
            .text()
            .map_err(|cause| ExtractError::Engine { message: format!("page {} has no text layer: {cause}", page.n) })?;
        let page_height = pdf_page.height().value as f64;

        page.regions = read
            .elements
            .iter()
            .map(|element| Region::of(element, page_height, policy.scale, &text_layer))
            .collect();
    }

    Ok(())
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_variable_names_three_states_and_an_unknown_one_is_auto() {
        // Cleared and set rather than asserted against, so the test does not depend on whether the
        // machine has exported the variable.
        std::env::remove_var("DATA_CRUNCHER_LAYOUT");
        assert_eq!(Policy::from_environment().requested, None, "absent is auto");

        std::env::set_var("DATA_CRUNCHER_LAYOUT", "on");
        assert_eq!(Policy::from_environment().requested, Some(true));

        std::env::set_var("DATA_CRUNCHER_LAYOUT", " off ");
        assert_eq!(Policy::from_environment().requested, Some(false), "trimmed, as every other variable is");

        std::env::set_var("DATA_CRUNCHER_LAYOUT", "perhaps");
        assert_eq!(Policy::from_environment().requested, None, "a word the leg does not know is auto");

        std::env::remove_var("DATA_CRUNCHER_LAYOUT");
    }

    #[test]
    fn the_scale_is_the_variable_or_the_measured_default() {
        std::env::remove_var("DATA_CRUNCHER_LAYOUT_DPI");
        assert_eq!(Policy::from_environment().scale, DEFAULT_SCALE);

        std::env::set_var("DATA_CRUNCHER_LAYOUT_DPI", "1.5");
        assert_eq!(Policy::from_environment().scale, 1.5);

        std::env::set_var("DATA_CRUNCHER_LAYOUT_DPI", "wide");
        assert_eq!(Policy::from_environment().scale, DEFAULT_SCALE, "an unparseable scale is the default");

        std::env::remove_var("DATA_CRUNCHER_LAYOUT_DPI");
    }

    #[test]
    fn a_box_is_divided_by_the_render_scale_to_reach_points() {
        // The measured pair, at both scales: page 9's `doc_title` is x 94, y 82 at scale 1.0 and x 189,
        // y 164 at scale 2.0 — the same region in two units, and the leg reads at the second.
        let element = ocr::Element {
            label: "doc_title".to_string(),
            score: 0.933,
            x: 189.0,
            y: 164.0,
            right: 955.0,
            bottom: 205.0,
        };

        let (x, y, right, bottom) = to_points(&element, 2.0);
        assert_eq!((x, y, right, bottom), (94.5, 82.0, 477.5, 102.5), "the pixels become points");

        let (x, _, _, _) = to_points(&element, 1.0);
        assert_eq!(x, 189.0, "scale 1.0 leaves the box alone, which is how the space was measured");

        let (x, _, _, _) = to_points(&element, 0.0);
        assert_eq!(x, 189.0, "a scale the environment did not give is no reason to divide by nothing");
    }

    #[test]
    fn the_weights_resolve_to_the_project_folder_by_default() {
        std::env::remove_var("DATA_CRUNCHER_LAYOUT_MODEL");

        let weights = Policy::from_environment().weights;
        assert!(
            // **One models folder for the whole install** (the reader, 2026-12-21), so the assertion names the
            // folder and not the file: a path that ends in `models/inference.onnx` from anywhere else passes
            // this test and is the drift it exists to stop.
            weights.ends_with("portable_tools/models/inference.onnx"),
            "the default is the project folder's weights: {}",
            weights.display()
        );
        assert!(
            weights.is_absolute(),
            "anchored to the crate, so a test run from a package root finds them: {}",
            weights.display()
        );
    }
}