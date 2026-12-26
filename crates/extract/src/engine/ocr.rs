//! The OCR leg of the PDF engine (task 00249, split by task 00251).
//!
//! This module holds **one** concern: walking the document's pages and rendering the ones that
//! need reading. The recognition itself lives in `crates/ocr` — the policy, the picture, the
//! binary, the substitution rule — which holds no PDF library and is tested without one.
//!
//! The order is the reference's (`_python_scripts/processing/crunch.py::_read_pdf_page_text`,
//! line 993): the drop cap is restored before this runs, so the substitution rule compares
//! against the restored text, and the structure legs run after it, so a page whose text arrived
//! from Tesseract is a page whose headings are detected on that text.

use pdfium_render::prelude::{PdfDocument, PdfRenderConfig};

use crate::engine::map::PageFacts;
use crate::error::ExtractError;

/// Render and read the pages that need it, in place. Returns the physical pages that received
/// OCR text, sorted.
///
/// `image_only_pages` comes from the caller's quality pass and decides document-wide whether OCR
/// runs at all — [`ocr::Policy::enabled`] takes the three states and that list.
pub fn apply(
    document: &PdfDocument<'_>,
    pages: &mut [PageFacts],
    policy: &ocr::Policy,
) -> Result<Vec<u32>, ExtractError> {
    if !policy.enabled(&image_only_pages(pages)) {
        return Ok(Vec::new());
    }
    run(document, pages, policy, &is_thin)
}

/// The **Read phase** (`00274`, step 5): render and read the pages a plan named, and nothing else.
///
/// The difference from [`apply`] is the filter and not the work. `apply` reads whichever pages the
/// quality pass calls thin, document-wide, in one pass; a phase reads the pages the walk put into
/// it, so a re-run drains only what the carried job state says is left
/// (`crates/phases/src/state.rs`) instead of starting the document again. Both go through [`run`], so
/// the render, the substitution rule and the three error cases are one copy and the two legs cannot
/// drift — the warning `route.rs` carries about two copies of a bar applies here to a whole loop.
pub fn apply_to(
    document: &PdfDocument<'_>,
    pages: &mut [PageFacts],
    wanted: &[u32],
    policy: &ocr::Policy,
) -> Result<Vec<u32>, ExtractError> {
    run(document, pages, policy, &|page: &PageFacts| wanted.contains(&page.n))
}

/// [`apply`]'s own filter, named so the closure in [`run`] reads as the rule it is.
fn is_thin(page: &PageFacts) -> bool {
    ocr::substitute::is_thin(&page.text)
}

/// The shared loop: every page [`keep`] names is rendered, recognised and substituted.
///
/// **The reader is opened once, here, and not per page** (`00284`, step 4). The measured pipeline build is
/// **42.74 s**, so a per-page build is twelve minutes on the 17-page book `00274` ran — which is why
/// `crates/ocr` presents a `Session` behind the same boundary rather than a function. `None` is the
/// Tesseract engine, which spawns its own child per page and holds nothing.
fn run(
    document: &PdfDocument<'_>,
    pages: &mut [PageFacts],
    policy: &ocr::Policy,
    keep: &dyn Fn(&PageFacts) -> bool,
) -> Result<Vec<u32>, ExtractError> {
    let executable = policy.executable.clone().unwrap_or_default();
    let session = match policy.engine {
        ocr::Engine::Model => Some(ocr::Session::open(policy)?),
        ocr::Engine::Tesseract => None,
    };
    let mut done: Vec<u32> = Vec::new();

    for page in pages.iter_mut() {
        if !keep(page) {
            continue;
        }

        let index = i32::try_from(page.n.saturating_sub(1)).unwrap_or(0);
        let pdf_page = document
            .pages()
            .get(index)
            .map_err(|cause| RenderError::page(page.n, &cause).into_error())?;

        match read(&pdf_page, page.n, &page.text, policy, &executable, session.as_ref()) {
            Ok(outcome) => {
                page.text = outcome.text;
                page.ocr = outcome.ocr;
                if outcome.ocr {
                    done.push(page.n);
                }
            }
            // A timeout keeps the page's own text, which is the reference's own handling.
            Err(RenderError::Recognition(ocr::OcrError::Timeout { .. })) => {
                eprintln!("  Warning: OCR timed out on page {}; keeping the page's own text", page.n);
            }
            // A forced run without a binary is the caller's problem; an auto one keeps going.
            Err(RenderError::Recognition(ocr::OcrError::MissingTool)) if policy.demanded() => {
                return Err(ExtractError::Engine { message: "--ocr was requested but the tesseract executable is unavailable".to_string() });
            }
            Err(RenderError::Recognition(ocr::OcrError::MissingTool)) => {
                // Warned once per document, as the reference does, and the native text stays.
                eprintln!("  Warning: OCR auto-enabled but tesseract is unavailable; keeping native text");
                break;
            }
            Err(failure) => return Err(failure.into_error()),
        }
    }

    done.sort_unstable();
    Ok(done)
}

/// Why one page produced no answer: the render or the recognition.
///
/// Kept as two shapes so the loop can tell the survivable ones from the fatal ones without
/// reading a message.
#[derive(Debug)]
enum RenderError {
    /// The page could not be rendered — a Pdfium failure, named with its page.
    Render(String),
    /// The recogniser failed. Its own variants survive into the loop.
    Recognition(ocr::OcrError),
    /// The in-process reader failed (`00284`) — a missing weight file or a page ONNX could not read.
    Model(ocr::ModelError),
}

impl From<ocr::ModelError> for RenderError {
    fn from(failure: ocr::ModelError) -> Self {
        Self::Model(failure)
    }
}

impl RenderError {
    fn page(page: u32, cause: &pdfium_render::prelude::PdfiumError) -> Self {
        Self::Render(format!("page {page} could not be rendered for OCR: {cause}"))
    }

    fn into_error(self) -> ExtractError {
        match self {
            Self::Render(message) => ExtractError::Engine { message },
            Self::Recognition(failure) => ExtractError::from(failure),
            Self::Model(failure) => ExtractError::from(failure),
        }
    }
}

/// The image-only pages, which is the fact the document-level decision is taken from.
fn image_only_pages(pages: &[PageFacts]) -> Vec<u32> {
    crate::engine::map::TextQuality::analyse(pages).image_only_pages
}

/// One page: render it at the policy's scale, hand the picture to the reader, apply the rule.
///
/// **The rule is the same whichever reader answers** — `00284` step 5's boundary. `substitute::decide`
/// takes the native text and the recognised one and keeps the longer, prefixed with the page it came
/// from, so a page whose text arrived from the model and a page whose text arrived from the binary are
/// judged by one comparison. The `Visible`/`Thin` rule in `substitute.rs` is untouched by the choice.
fn read(
    pdf_page: &pdfium_render::prelude::PdfPage<'_>,
    page: u32,
    native: &str,
    policy: &ocr::Policy,
    executable: &std::path::Path,
    session: Option<&ocr::Session>,
) -> Result<ocr::Outcome, RenderError> {
    let scale = policy.scale;
    let config = PdfRenderConfig::new()
        .set_target_width((pdf_page.width().value * scale) as i32)
        .set_target_height((pdf_page.height().value * scale) as i32);

    let bitmap = pdf_page
        .render_with_config(&config)
        .map_err(|cause| RenderError::page(page, &cause))?;

    let width = bitmap.width().max(0) as usize;
    let height = bitmap.height().max(0) as usize;
    let pixels = bitmap.as_rgba_bytes();

    let recognised = match session {
        // **The same channel drop as the binary's, and no encoder** — `ocr::rgb` is the one copy
        // (`crates/ocr/src/image.rs`), and `image::RgbImage` is built from that layout. The netpbm
        // header is the binary's and not the reader's, so the model leg pays for no compression.
        Some(session) => session.read(width, height, &ocr::rgb(&pixels), page)?,
        None => {
            let image = ocr::pixmap(width, height, &pixels);
            ocr::recognise(executable, &image, policy, page).map_err(RenderError::Recognition)?
        }
    };

    Ok(ocr::decide(native, &recognised, page))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::map::PageFacts;

    /// The quality pass is what the document-level decision is taken from, so the pages it
    /// reports are the ones this module renders.
    #[test]
    fn the_pages_that_drive_the_decision_are_the_ones_with_images_and_no_text() {
        let pages = [
            PageFacts { baseline_columns: false, n: 1, text: "  \n ".to_string(), ocr: false, label: None, images: 4, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
            PageFacts { baseline_columns: false, n: 2, text: "a body of text long enough to carry a chapter".to_string(), ocr: false, label: None, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() },
        ];

        assert_eq!(image_only_pages(&pages), vec![1], "the thin page with an image is the one read");
    }
}
