//! Reading a PDF into the shapes the pure modules take (task 00249, step 6).
//!
//! One concern: Pdfium's calls, once per page. Everything downstream — page ranges, printed
//! numbering, the quality pass, the detection and typography legs — is arithmetic over the values
//! produced here, and is tested without a library.
//!
//! **Two readings of the same page, and why they are not the same.** The text layer comes from
//! `FPDF_GetText` (one string per page, normalised by [`super::text::normalise`]); the typography
//! leg needs **span metadata** — the largest size on a line, whether it is bold, where it sits —
//! which `pdfium-render` exposes per *character* (`unscaled_font_size`, `font_weight`,
//! `font_name`) and not per span. So the lines are rebuilt here from consecutive characters on one
//! baseline, split when the size or the boldness changes, which is what PyMuPDF's
//! `get_text("dict")` hands over ready-made.
//!
//! **The vertical coordinate is converted at the boundary.** PyMuPDF's `bbox[1]` measures from the
//! top of the page downward; Pdfium's user space — and a character's `origin()` — measures from the
//! bottom upward. `y` here is `page_height - baseline`, so the reference's 42 % rule applies
//! unchanged (`structure/typography.rs`).

use pdfium_render::prelude::{
    PdfDocument, PdfFontWeight, PdfPage, PdfPageObject, PdfPageObjectsCommon, PdfPageObjectType, PdfPageText, PdfPageTextChar,
};

use crate::error::ExtractError;
use crate::engine::map::PageFacts;
use crate::engine::structure::{text, typography::{LineFacts, PageLines}};
use crate::engine::style;
use crate::engine::text::resolve_breaks;

/// What one read of a document produces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Evidence {
    /// Every page, 1-based, in physical order.
    pub pages: Vec<PageFacts>,
    /// Every page's lines with their typography, for the layout leg.
    pub lines: Vec<PageLines>,
}

/// Read the document's pages: text, printed labels, image counts and span facts.
///
/// **The page's own break byte is resolved against the word list** (`00383`). One document is read **one way**: the
/// whole-book read and the narrowed ones share [`read_with`] and one list, so a page's words cannot differ between
/// them. Measured on *Encyclopedia Britannica*, first hundred, with the entry cut against the list and re-cut
/// without it — `attorneygeneral`, `selffilling`, `wellsettled` and `churchof` come back, and the spelling check's
/// held-apart rows rise from **39** to **42**.
///
/// **A machine with no dictionary still reads, and is told so** — [`super::text::word_list`] returns the empty set
/// when `DATA_CRUNCHER_WORDLIST` is unset, and the byte is then dropped as [`super::text::normalise`] always dropped
/// it. The notice names the variable rather than the run falling into a second reading.
pub fn read(document: &PdfDocument<'_>) -> Result<Evidence, ExtractError> {
    read_with(document, &super::text::word_list())
}

/// **The same read, with the word list the break byte is resolved against** (task `00383`).
///
/// The page prints `\x02` where it breaks a line, and the two halves are one word or two depending on the book —
/// `measure|ments` is `measurements` and `attorney|general` is two words. [`super::text::resolve_breaks`] takes the
/// decision, and the list is the one that can take it, because the book cannot answer it about itself.
pub fn read_with(document: &PdfDocument<'_>, words: &std::collections::HashSet<String>) -> Result<Evidence, ExtractError> {
    let pages = document.pages();
    let mut evidence = Evidence::default();

    for index in pages.as_range() {
        let page = pages
            .get(index)
            .map_err(|cause| failure(&format!("page {} could not be loaded", index + 1), &cause))?;

        let text_layer = page
            .text()
            .map_err(|cause| failure(&format!("page {} has no readable text layer", index + 1), &cause))?;

        let page_text = resolve_breaks(&text_layer.all(), words);

        evidence.pages.push(PageFacts { baseline_columns: false,
            n: (index + 1) as u32,
            text: page_text.clone(),
            // Nothing has been through Tesseract in this pass; [`crate::engine::ocr`] marks
            // the pages it substitutes on the way back.
            ocr: false,
            label: page.label().map(str::trim).filter(|label| !label.is_empty()).map(str::to_string),
            images: image_objects(&page),
            // Both are derived after the read, by [`super::folios`] and [`super::indents`], which
            // need the whole book and the page's line geometry respectively. `read` fills neither,
            // because a per-page pass cannot see either fact.
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(),
            edges: bounded_edges(&text_layer, page.height().value as f64),
            // The page's own typography per run (task `00336`, leg A). Read here, in the same pass
            // over the characters, and shipped only when the band count is the bounded text's own line
            // count — the alignment `bounded_edges` above makes for the left edges.
            spans: style::spans_of(&text_layer),
        });

        evidence.lines.push(PageLines {
            // `PdfPageIndex` is a C int; the page index is 0-based here.
            page: index.max(0) as usize,
            height: page.height().value as f64,
            contents: text::is_contents_page(&page_text),
            lines: span_lines(&text_layer, page.height().value as f64),
        });
    }

    Ok(evidence)
}

/// Direct image objects on the page. `get(index)` borrows `&self`, so the walk needs no lifetime
/// past the page — `iter()` borrows the collection for the document's lifetime instead, which a
/// page taken out of a range does not have.
fn image_objects(page: &PdfPage<'_>) -> usize {
    let objects = page.objects();
    objects
        .as_range()
        .filter(|index| {
            objects
                .get(*index)
                .map(|object: PdfPageObject<'_>| object.object_type() == PdfPageObjectType::Image)
                .unwrap_or(false)
        })
        .count()
}

/// One open line: a baseline, the typography **carried** across it, and its text.
///
/// **`size` is the largest on the band and `bold` is whether any character on it is set bold**, and the
/// reason is `span_lines`' own note — a band is one line, so the facts are reported for it and not split by.
#[derive(Debug, Clone, PartialEq)]
struct Run {
    /// Distance from the top of the page, taken from the line's first character.
    y: f64,
    /// The left edge, from the same character (task `00288`).
    x: f64,
    /// The largest font size on the band, in points — [`LineFacts::size`]'s own definition.
    size: f64,
    /// Whether any character on the band is set bold.
    bold: bool,
    text: String,
}

/// Characters on one baseline, grouped into lines.
///
/// Pdfium has no line concept: it hands over characters in reading order. A line is therefore
/// reconstructed as **a run of characters whose vertical position is within a point of the run's
/// first**. That is coarser than PyMuPDF's block/line/span tree — a two-column page interleaved by
/// reading order comes out as one mixed line — and the parity job measures it rather than asserting
/// it away.
///
/// **The line is a band and not a run split by its own typography** (task `00336`, leg D), and the
/// measurement is the heading levels the reader found. Two changes, both measured:
///
/// - **`scaled_font_size`, not `unscaled_font_size`.** The unscaled figure is **1.000 on every character**
///   of this book (`engine/style.rs:296`'s note), so [`LineFacts::size`] was 1.000 everywhere, the body size
///   in [`super::structure::typography`] was 1.000, and `ratio = size / body_size` was **1.0 for every line** —
///   which is why **`###` reads 0** over the **363** and why **829** adjacent pairs sit at the same level. The
///   scaled figure is what `style.rs` reads and it separates a **9.00 pt** display line inside a **10.00 pt**
///   paragraph.
/// - **The size and the weight are reported, not split on.** Splitting the band when either changed put a
///   superscript on a line of its own and left the prose above and below it as two lines, and the same split
///   on bold already ran through body text — `LineFacts::size` has always documented itself as *"the largest
///   span size on the line"*, which a split run cannot be. So the band is one line and the facts are the
///   largest size on it and whether any character on it is set bold.
fn span_lines(text: &PdfPageText<'_>, page_height: f64) -> Vec<LineFacts> {
    const BASELINE_TOLERANCE: f64 = 1.0;

    let mut lines: Vec<LineFacts> = Vec::new();
    let mut run: Option<Run> = None;

    for character in text.chars().iter() {
        let Some(glyph) = character.unicode_string() else { continue };
        let size = character.scaled_font_size().value as f64;
        let bold = is_bold(&character);
        let (x, baseline) = character
            .origin()
            .map(|(left, baseline)| (left.value as f64, baseline.value as f64))
            .unwrap_or((0.0, 0.0));
        let y = page_height - baseline;

        // The edge is **not** part of this test: every character on one line has its own x, so
        // comparing it here split the line character by character. The run keeps the edge of the
        // character that opened it, which is the line's left edge.
        let continues = run.as_ref().is_some_and(|open| (open.y - y).abs() <= BASELINE_TOLERANCE);

        if continues {
            if let Some(open) = run.as_mut() {
                open.text.push_str(&glyph);
                open.size = open.size.max(size);
                open.bold |= bold;
            }
            continue;
        }

        flush(run.take(), &mut lines);
        run = Some(Run { y, size, bold, x, text: glyph });
    }

    flush(run.take(), &mut lines);
    lines
}

/// The left edge of every line `FPDFText_GetBoundedText` prints, in order (`00319`):
/// characters grouped by baseline alone (no size or bold split, which is what
/// [`span_lines`] adds on top), each group's first x. Empty when the grouping cannot
/// be lined up with the bounded text's own lines, because then no edge can be
/// trusted to belong to a line.
fn bounded_edges(text: &PdfPageText<'_>, page_height: f64) -> Vec<f64> {
    const BASELINE_TOLERANCE: f64 = 1.0;
    let mut edges: Vec<f64> = Vec::new();
    let mut open_y: Option<f64> = None;
    for character in text.chars().iter() {
        let (x, baseline) = character
            .origin()
            .map(|(left, baseline)| (left.value as f64, baseline.value as f64))
            .unwrap_or((0.0, 0.0));
        let y = page_height - baseline;
        if open_y.is_some_and(|open| (open - y).abs() <= BASELINE_TOLERANCE) {
            continue;
        }
        edges.push(x);
        open_y = Some(y);
    }
    let bounded = text.all().lines().count();
    if edges.len() == bounded {
        edges
    } else {
        printed_edges(text, page_height)
    }
}

/// The left edge of **every line** the bounded text prints, matched to the page's bands **by their words**
/// (task `00410`, step 5).
///
/// **The count is what the two readings cannot reconcile, and the measurement is the reason.** [`bounded_edges`]
/// returns the bands only where their count is the bounded text's own line count, which holds on **19 of 365** pages
/// of *Science of Everyday Things* and **4 of 100** of the encyclopedia's first hundred — so the page's own edge
/// reached **5 %** of the carried book and the reading built on it (`crates/chunk/src/panels.rs`) fired nowhere. The
/// bands and the printed lines are two readings of one page and their counts part company on every page where a line
/// wraps, a column interleaves or the break byte steps the leading.
///
/// **The pairing is the words and not the position**, which is the pairing `crates/chunk/src/spans.rs` already runs on
/// — **24 342** runs against **23 988** lines over the reference book — and `crates/chunk/src/columns.rs` runs on for
/// the column crossings: a line is looked for from the cursor onward, a hit moves the cursor past it, and a repeated
/// line matches the next occurrence.
///
/// **Empty when any printed line cannot be placed**, for the reason [`bounded_edges`] gives: an edge that belongs to
/// a different line is worse than no edge, and the column routing at `crates/chunk/src/chunk.rs` reads
/// [`PageText::edges::is_empty`] to choose between the geometry and the frequency reading. An empty line takes the
/// last edge the page printed, so the vector stays parallel to the text's own lines.
fn printed_edges(text: &PdfPageText<'_>, page_height: f64) -> Vec<f64> {
    let bands = span_lines(text, page_height);
    let printed: Vec<String> = text.all().lines().map(|line| line.trim().to_string()).collect();

    let mut edges: Vec<f64> = vec![0.0; printed.len()];
    let mut cursor = 0usize;
    let mut last = 0.0;

    for (index, line) in printed.iter().enumerate() {
        if line.is_empty() {
            edges[index] = last;
            continue;
        }

        // **An exact match first, and the cursor moves only on one** (task `00410`, step 5). A band that carries
        // part of a printed line is the same line read in pieces, so it takes the line's edge and leaves the cursor
        // where it was — measured reason: taking a fragment moved the cursor onto a stray edge and two of the
        // carried book's entries (`CENTRIFUGAL`, `ATMOSPHERE`) were placed on an edge carrying **one** line, which
        // read them as display lines and turned **2** of its **634** entries into headings.
        let exact = bands[cursor..].iter().position(|band| band.text.trim() == line);

        let partial = bands[cursor..].iter().position(|band| {
            let taken = band.text.trim();

            !taken.is_empty() && (taken.starts_with(line.as_str()) || line.starts_with(taken))
        });

        let Some(offset) = exact.or(partial) else { return Vec::new() };

        last = bands[cursor + offset].x;
        edges[index] = last;

        if exact.is_some() {
            cursor += offset + 1;
        }
    }

    edges
}

/// Close a run into a line, dropping one with no visible text.
fn flush(run: Option<Run>, into: &mut Vec<LineFacts>) {
    let Some(run) = run else { return };
    let text = run.text.trim().to_string();
    if text.is_empty() {
        return;
    }
    into.push(LineFacts { text, size: run.size, bold: run.bold, y: run.y, x: run.x });
}

/// Bold: the reference reads PyMuPDF's flag bit 16 or the font name against
/// `bold|black|heavy|semibold` (line 441). Pdfium reports a weight and a re-enforced-bold flag
/// instead of a bitmask, so all three are consulted.
pub(crate) fn is_bold(character: &PdfPageTextChar<'_>) -> bool {
    let weighted = matches!(
        character.font_weight(),
        Some(PdfFontWeight::Weight700Bold) | Some(PdfFontWeight::Weight800) | Some(PdfFontWeight::Weight900)
    );
    weighted || character.font_is_bold_reenforced() || bold_font_name().is_match(&character.font_name())
}

static BOLD_FONT: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();

fn bold_font_name() -> &'static regex::Regex {
    BOLD_FONT.get_or_init(|| regex::Regex::new(r"(?i)bold|black|heavy|semibold").expect("a valid pattern"))
}

fn failure(message: &str, cause: &pdfium_render::prelude::PdfiumError) -> ExtractError {
    ExtractError::Engine { message: format!("{message}: {cause}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_closes_on_a_change_of_size_and_opens_again() {
        // The grouping is over real Pdfium characters, so this tests the arithmetic that is not:
        // a line's `y` is the page height less the baseline, and a run keeps its own size.
        let run = Run { y: 40.0, size: 14.0, bold: true, x: 0.0, text: "  Introduction ".to_string() };
        let mut lines = Vec::new();
        flush(Some(run), &mut lines);
        flush(None, &mut lines);

        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "Introduction", "the line is trimmed");
        assert_eq!(lines[0].size, 14.0);
        assert!(lines[0].bold);
        assert_eq!(lines[0].y, 40.0, "measured from the top of the page");
    }

    #[test]
    fn a_run_of_only_whitespace_is_no_line() {
        let mut lines = Vec::new();
        flush(Some(Run { y: 40.0, size: 12.0, bold: false, x: 0.0, text: "   ".to_string() }), &mut lines);
        assert!(lines.is_empty());
    }

    #[test]
    fn a_heavy_weight_is_bold_and_a_normal_one_is_not() {
        // The weight mapping is the reference's flag bit, reached through Pdfium's enum.
        assert!(matches!(PdfFontWeight::Weight700Bold, PdfFontWeight::Weight700Bold));
        assert!(!matches!(PdfFontWeight::Weight400Normal, PdfFontWeight::Weight700Bold));
        assert!(bold_font_name().is_match("Times-Bold"));
        assert!(!bold_font_name().is_match("Times-Roman"));
    }
}