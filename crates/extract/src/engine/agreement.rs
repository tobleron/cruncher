//! **How far a layout classification agrees with the page's own evidence** (task `00396`).
//!
//! The measure was put to the reader and answered (question 8): **agreement with the page's own evidence** — spans,
//! drawing, image objects. The reader, 2026-12-23, answering a three-way choice with a measurement instead of a pick:
//! *"Test padlock + yolo capability on some different PDFs to see which combo performs well."* The page is the
//! evidence the standard already puts first, so the measure is the standard's and not a new one.
//!
//! ## Two of the three named sources are on the page, and the figure says so
//!
//! - **Spans** — [`LineFacts`] carries every printed line with its own left edge, its baseline and the largest font
//!   size on it. That is the evidence this module reads.
//! - **Image objects** — [`crate::engine::map::PageFacts::images`] counts them per page, with no position, so the
//!   count is reported beside the share and not folded into it.
//! - **Drawing** — read by **no leg today** (`get_drawings` has no hit in the workspace), so it is not in the figure
//!   and the share is stated over the two that are.
//!
//! ## What agreement means, and why it is a share and not a count
//!
//! A region **agrees** when the page's own evidence falls inside it. So a classification that boxes the printed lines
//! agrees, and one that boxes empty space does not, and the figure is **the share of the page's lines a region of the
//! classification covers** — per page, and averaged over the book. It is a share because the two classifiers return
//! different numbers of regions (**5 956** and **5 669** measured over the reference book), so a count would compare
//! a busier detector against a quieter one rather than comparing either against the page.
//!
//! **The coordinate space is the one [`LineFacts`] lives in**, and it is the same fact
//! [`crate::engine::layout`] records: at render scale 1.0 the model's boxes come back in points from the top-left, so
//! a region's `y` compares against a line's `y` with no conversion — measured on page 9, where `CONCEPT` sits at
//! y 244.38 inside a region at y 240–253.
//!
//! **Deterministic**, the way the suspicion highlighter is: same input, same count, no model call and no ordering
//! left to chance.

use crate::engine::structure::typography::LineFacts;

use ocr::Element;

/// **One page's agreement** over a classification's regions and the page's own lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Agreement {
    /// Lines the page carries.
    pub lines: usize,
    /// Lines a region of the classification covers.
    pub covered: usize,
}

impl Agreement {
    /// **The share of the page's lines the classification covers**, 0.0 to 1.0 — and **0.0** on a page carrying no
    /// lines, which is an absence and not a disagreement: a page with nothing printed on it has nothing to cover.
    #[must_use]
    pub fn share(&self) -> f64 {
        if self.lines == 0 {
            0.0
        } else {
            self.covered as f64 / self.lines as f64
        }
    }
}

/// **Whether a region covers a line.**
///
/// **The line is a band and not a point**, and the band is the line's own: its baseline sits at `y` from the top of
/// the page and its glyphs stand above it, so the band is `[y - size, y]` with `size` the largest font size on the
/// line. A point comparison would put every line on its baseline and read a region drawn to the descenders as
/// missing it.
///
/// **The region is grown by half the line's own size on every side**, and the reason is the two readings' own scales:
/// the region's box is the model's reading of the ink and the line's edge is the origin of its first character, so the
/// two differ by a fraction of a glyph, and half the font size is that glyph's scale. It is taken in the page's own
/// terms and not as a constant, so a book set larger does not measure differently for want of a number.
#[must_use]
pub fn covers(region: &Element, line: &LineFacts) -> bool {
    // **The two readings are in the same space at different precisions** — the region is the model's `f32` and the
    // line's facts are `f64` — so the comparison is made in the line's own and the region is widened to it once.
    let (left, right, bottom) = (region.x as f64, region.right as f64, region.bottom as f64);

    let reach = line.size / 2.0;
    // **The band stands above the baseline**, in a space that measures from the top downward.
    let band_top = line.y - line.size;

    left - reach <= line.y && band_top <= bottom + reach && left - reach <= line.x && line.x <= right + reach
}

/// **One page's agreement**, over the regions a classification returned and the lines the page carries.
///
/// **A line is covered by any region that covers it**, and not by the best one: the question is whether the
/// classification boxed the printed line, and which of its boxes did so is the box's own business.
#[must_use]
pub fn of(regions: &[Element], lines: &[LineFacts]) -> Agreement {
    let covered = lines
        .iter()
        .filter(|line| regions.iter().any(|region| covers(region, line)))
        .count();

    Agreement { lines: lines.len(), covered }
}

/// **A whole book's agreement**, one page at a time, averaged over the pages that carry lines.
///
/// **The average is over the pages that carry lines and not over every page**, and the reason is the same one
/// [`Agreement::share`] gives: a blank page has nothing to cover, so counting it at 0.0 would score a classification
/// against pages it could not have read. The count of pages carried is returned beside the share so the figure is
/// readable — a book of **365** pages measured over **364** says which **365** it is.
#[must_use]
pub fn over<'a>(pages: impl Iterator<Item = (&'a [Element], &'a [LineFacts])>) -> (f64, usize) {
    let readings: Vec<Agreement> = pages.map(|(regions, lines)| of(regions, lines)).filter(|reading| reading.lines > 0).collect();

    let pages = readings.len();
    let total = if pages == 0 {
        0.0
    } else {
        readings.iter().map(Agreement::share).sum::<f64>() / pages as f64
    };

    (total, pages)
}


#[cfg(test)]
mod tests {
    use super::*;

    fn region(x: f32, y: f32, right: f32, bottom: f32) -> Element {
        Element { label: "text".to_string(), score: 0.9, x, y, right, bottom }
    }

    fn line(x: f64, y: f64, size: f64) -> LineFacts {
        LineFacts { text: "printed".to_string(), size, bold: false, y, x }
    }

    /// **A line inside a region is covered**, and the page 9 case the module's own note names is the fixture:
    /// `CONCEPT` sits at y 244.38 inside a region at y 240–253.
    #[test]
    fn a_line_inside_a_region_is_covered() {
        assert!(covers(&region(60.0, 240.0, 300.0, 253.0), &line(66.63, 244.38, 12.0)), "the printed line is inside the box");
    }

    /// **A line below every region is not covered**, which is the disagreement the measure exists to find: a box over
    /// empty space agrees with nothing on the page.
    #[test]
    fn a_line_outside_every_region_is_not_covered() {
        assert!(!covers(&region(60.0, 100.0, 300.0, 150.0), &line(66.63, 400.0, 12.0)), "the line is far below the box");
        assert!(!covers(&region(200.0, 240.0, 300.0, 253.0), &line(66.63, 244.38, 12.0)), "and far to one side");
    }

    /// **The reach is half the line's own size**, so a line whose edge sits within half a glyph of the box counts and
    /// one further out does not. The reach is taken in the page's terms and not as a constant.
    #[test]
    fn the_reach_is_the_line_s_own_scale() {
        // A 12-point line reaches 6 points; a 4-point line reaches 2, so the same gap is covered by one and not the other.
        assert!(covers(&region(60.0, 240.0, 300.0, 253.0), &line(56.0, 244.38, 12.0)), "four points out, inside a 12-point reach");
        assert!(!covers(&region(60.0, 240.0, 300.0, 253.0), &line(50.0, 244.38, 4.0)), "ten points out, outside a 4-point reach");
    }

    /// **A line is covered by any region that covers it**, and the share is over the page's own lines.
    #[test]
    fn the_share_is_over_the_pages_lines() {
        let regions = [region(60.0, 240.0, 300.0, 253.0), region(60.0, 300.0, 300.0, 320.0)];
        let lines = [line(66.63, 244.38, 12.0), line(66.63, 304.0, 12.0), line(66.63, 700.0, 12.0)];

        let agreement = of(&regions, &lines);

        assert_eq!((agreement.lines, agreement.covered), (3, 2), "two of three lines are boxed");
        assert!((agreement.share() - 2.0 / 3.0).abs() < 1e-9, "the share is over the page's lines: {}", agreement.share());
    }

    /// **A page with no lines is an absence and not a disagreement**, and it leaves the book's average.
    #[test]
    fn a_page_with_no_lines_is_not_scored() {
        assert_eq!(of(&[], &[]).share(), 0.0, "nothing printed, nothing to cover");

        let regions: Vec<Element> = vec![region(0.0, 0.0, 100.0, 100.0)];
        let lines: Vec<LineFacts> = vec![line(10.0, 10.0, 12.0)];
        let none: Vec<Element> = Vec::new();
        let no_lines: Vec<LineFacts> = Vec::new();

        let (share, pages) = over([(&regions[..], &lines[..]), (&none[..], &no_lines[..])].into_iter());

        assert_eq!(pages, 1, "the blank page is not counted");
        assert_eq!(share, 1.0, "the page that carries lines is fully covered");
    }

    /// **The average is over the pages that carry lines**, so a book measured over fewer pages says so.
    #[test]
    fn the_average_is_over_the_pages_that_carry_lines() {
        let full: Vec<Element> = vec![region(0.0, 0.0, 400.0, 800.0)];
        let partial: Vec<Element> = vec![region(0.0, 0.0, 400.0, 100.0)];
        let lines: Vec<LineFacts> = vec![line(10.0, 10.0, 12.0), line(10.0, 400.0, 12.0), line(10.0, 700.0, 12.0)];

        let (share, pages) = over([(&full[..], &lines[..]), (&partial[..], &lines[..])].into_iter());

        assert_eq!(pages, 2, "both pages carry lines");
        // **The whole page is covered and the half page covers its first line only**, so the figure is the mean of
        // **1.0** and **1/3** — measured, not rounded: **0.666 666…**.
        assert!((share - (1.0 + 1.0 / 3.0) / 2.0).abs() < 1e-9, "the two pages averaged: {share}");
    }
}
