//! The page's **paragraph fragments**, from the lines' own left edges (task `00288`).
//!
//! One concern: which lines are set in beside the page's margin, which is the only place a paragraph
//! boundary survives. The page text carries none of it — measured at **0** blank lines across 91 lines
//! of page 36 of *Science of Everyday Things*, because `normalise` does not keep indentation and the
//! indentation is lost upstream, in `super::read`'s `flush` (`run.text.trim()`) and in Pdfium's own
//! text layer. The geometry is not lost: [`super::structure::typography::LineFacts`] carries every
//! line's left edge `x`, taken from the character that opened the line.
//!
//! **The margin is the modal edge, not the median and not the minimum.** Two other readings were
//! measured on page 36 and both are wrong:
//!
//! - the **median** sits inside the text block and marks every line to its right — **57** markers
//!   against roughly five paragraphs;
//! - the page's **minimum** belongs to the margin running head, which puts the whole body right of it
//!   and marks **114** of the lines.
//!
//! The **modal** edge, rounded to half a point, marks **6** — the paragraph starts. That is the
//! measurement `crates/extract/examples/digest.rs` made before it became a module.
//!
//! **And the margin is the column's, not the page's** (task `00312`). A page's modal edge is one column's
//! margin, so measuring every line against it is wrong in both directions, measured on the reference book
//! with `crates/extract/examples/geometry.rs --marks`:
//!
//! - **page 38** prints two columns, at x **177.75** (34 lines) and **366.75** (36 lines). The page margin
//!   is the larger one, so every line of the other column is "indented" by **189** points — **35 fragments**
//!   over 38 lines, and the chunk came out one source line per block at forty characters wide with a blank
//!   line between each.
//! - **page 36** prints three. Its left column's margin is **153.5** and its four paragraph starts sit at
//!   **171.64**; its right column's margin is **366.5** and its six sit at **384.64**. The page margin is the
//!   right one, so the left column's four are **195 points to its left** and invisible — **6 of the 10**.
//!
//! The offset histogram is what separates an indent from a column: over the whole book **0-19 pt carries
//! 1 038 lines**, the buckets up to 179 pt carry **350** between them, and **180-239 pt carries 6 669**. A
//! paragraph indent is a few points; a column is hundreds. So the bound is [`MAX_INDENT_POINTS`] and the
//! margin is [`COLUMN_POINTS`] around the line being read.
//!
//! Measured over all **365** pages, the three readings:
//!
//! | Reading | Lines marked | Median per page | Pages marking none |
//! | --- | --- | --- | --- |
//! | one page margin, unbounded — the rule before this task | **8 407** | 16 | 19 |
//! | one page margin, bounded | 1 113 | 3 | 44 |
//! | **per column, bounded** — this rule | **2 179** | 5 | 35 |
//!
//! **Fragments, not offsets.** A fragment is the leading characters of an indented line, taken
//! [`FRAGMENT_LOOKAHEAD`] deep, because a justified line splits mid-word (`the clos` / `er`) and the
//! fragment must be *located* in the joined prose rather than used as text. `assemble.py` dropped the
//! fragments it could not find — `2` and `ω,` are superscripts, not paragraph starts — and that
//! dropping belongs to the reader of these fragments, in `crates/chunk`.
//!
//! Empty on a page with no line geometry, which is the honest reading: a scan has no indentation to
//! recover.

use super::map::PageFacts;
use super::structure::typography::{LineFacts, PageLines};

/// A line counts as indented when it sits this far right of its **column's** margin, in points.
const INDENT_POINTS: f64 = 1.0;

/// An indent is **at most** this far right, in points, and past it the line is a second column.
///
/// The measurement is the offset histogram over the whole reference book: **0-19 pt carries 1 038 lines**,
/// the buckets up to 179 pt carry **350** between them, and **180-239 pt carries 6 669** — a column. So
/// forty has room under the real indents (the largest cluster is **18 pt**, at 927 lines) and well over the
/// noise above it.
const MAX_INDENT_POINTS: f64 = 40.0;

/// A line's margin is read from the lines printed within this distance of it, in points — the width of a
/// **column**. The two margins on page 36 are 18 pt apart at the closest and **189** at the widest, so the
/// radius keeps an indent with its own column and never lets a neighbouring one set the margin.
const COLUMN_POINTS: f64 = 20.0;

/// How far into an indented line a fragment reaches, so it can be found in the page text.
const FRAGMENT_LOOKAHEAD: usize = 24;

/// Read every page's paragraph fragments, in place, from the page's own line geometry.
///
/// Runs with [`super::folios::apply`] after the read and after OCR, in the order
/// [`super::read_source`] puts it: a page whose text arrives from OCR has no text-layer geometry, so
/// its fragments stay empty and the page reports none.
pub fn apply(pages: &mut [PageFacts], lines: &[PageLines]) {
    for page in pages.iter_mut() {
        page.indents = fragments_of(lines, page.n).unwrap_or_default();
    }
}

/// The page's indented line fragments, or `None` where the page has no line geometry.
fn fragments_of(lines: &[PageLines], number: u32) -> Option<Vec<String>> {
    let page = lines.iter().find(|page| (page.page + 1) as u32 == number)?;

    Some(
        page.lines
            .iter()
            .filter(|line| indented(&page.lines, line))
            .map(|line| line.text.trim().chars().take(FRAGMENT_LOOKAHEAD).collect::<String>())
            .filter(|fragment| !fragment.is_empty())
            .collect(),
    )
}

/// Whether one line is set in beside the margin of the column it is printed in.
///
/// **The column's margin and not the page's**, and the measurement is in the module header: a page's modal
/// edge is one column's, so the other columns are either every line "indented" by a hundred and ninety
/// points or a hundred and ninety points to its left and missed.
fn indented(lines: &[LineFacts], line: &LineFacts) -> bool {
    let offset = line.x - margin_of(lines, line.x);

    (INDENT_POINTS..=MAX_INDENT_POINTS).contains(&offset)
}

/// The margin of the column `line` sits in: the most common left edge among the lines printed within
/// [`COLUMN_POINTS`] of it.
fn margin_of(lines: &[LineFacts], near: f64) -> f64 {
    modal_edge(lines.iter().filter(|other| (other.x - near).abs() <= COLUMN_POINTS).map(|line| line.x))
}

/// The most common left edge, rounded to half a point.
///
/// Rounded because Pdfium reports a character's origin as a float and two lines at the same margin can
/// differ by less than a hundredth of a point; without the rounding they tally as two edges and the
/// majority splits.
fn modal_edge(edges: impl Iterator<Item = f64>) -> f64 {
    let mut rounded: Vec<i64> = edges.map(|edge| (edge * 2.0).round() as i64).collect();

    // Sorted first, so a run of equal edges is contiguous and the tally is one pass.
    rounded.sort_unstable();

    rounded
        .into_iter()
        .fold(Vec::<(i64, usize)>::new(), |mut tally, edge| {
            match tally.last_mut() {
                Some((seen, count)) if *seen == edge => *count += 1,
                _ => tally.push((edge, 1)),
            }
            tally
        })
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map_or(0.0, |(edge, _)| (edge as f64) / 2.0)
}

#[cfg(test)]
mod tests {
    use crate::engine::structure::typography::LineFacts;

    use super::*;

    fn line(text: &str, x: f64) -> LineFacts {
        LineFacts { text: text.to_string(), size: 10.0, bold: false, y: 0.0, x }
    }

    fn page(number: u32) -> PageFacts {
        PageFacts { baseline_columns: false, n: number, text: String::new(), ocr: false, label: None, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    fn geometry(page: usize, lines: Vec<LineFacts>) -> PageLines {
        PageLines { page, height: 800.0, contents: false, lines }
    }

    /// The measurement page 36 was taken on: a running head left of the body, and the body's own
    /// margin. The modal edge is the body's — the head prints once and the body dozens of times — so
    /// the fragments are the paragraph starts.
    #[test]
    fn the_modal_margin_is_the_body_and_not_the_running_head() {
        let mut lines = vec![line("GENERAL CONCEPTS", 72.0)];
        for paragraph in 0..5 {
            lines.push(line(&format!("The conservation of mass is {}", paragraph), 100.0));
            lines.push(line("always the same number of atoms", 100.0));
            lines.push(line("Inertial frames", 112.0));
        }

        let mut pages = vec![page(36)];
        apply(&mut pages, &[geometry(35, lines)]);

        assert_eq!(pages[0].indents, vec!["Inertial frames".to_string(); 5], "every paragraph start, once");
    }

    /// Why the minimum is wrong: the running head sits left of the body, and taking it marks every
    /// body line — the measured 114 of page 36 against the modal 6.
    #[test]
    fn the_minimum_margin_would_mark_every_body_line() {
        // The body prints twice at its own margin and the head once left of it, so the modal edge is
        // the body's even though the minimum is the head's.
        let lines = [geometry(
            35,
            vec![
                line("GENERAL CONCEPTS", 72.0),
                line("The conservation of mass", 100.0),
                line("always the same number of atoms", 100.0),
                line("Inertial frames", 112.0),
            ],
        )];
        let edges = lines[0].lines.iter().map(|line| line.x);

        let smallest = edges.clone().fold(f64::INFINITY, f64::min);
        let modal = modal_edge(edges);

        assert!(smallest < modal, "the running head sits left of the body");
        assert_eq!(modal, 100.0, "the body prints twice and the head once");
    }

    /// A fragment is cut short, because a justified line splits mid-word and the fragment has to be
    /// **located** in the prose rather than used as text.
    #[test]
    fn a_fragment_reaches_only_so_far_into_the_line() {
        let mut lines = vec![line("body text", 100.0), line("more body text", 100.0)];
        lines.push(line("the closing of the circuit", 112.0));

        let mut pages = vec![page(1)];
        apply(&mut pages, &[geometry(0, lines)]);

        assert_eq!(pages[0].indents.len(), 1);
        assert_eq!(pages[0].indents[0].chars().count(), FRAGMENT_LOOKAHEAD);
    }

    /// **A second column is not an indent** (task `00312`), and page 38 is the measured case: two columns at
    /// x **177.75** and **366.75**, 34 and 36 lines, no indents anywhere. The old rule took the larger column
    /// as the page's margin and marked every line of the other by **189** points — **35** fragments over 38
    /// lines, which is the chunk that came out one source line per block at forty characters wide.
    #[test]
    fn a_second_column_is_not_an_indent() {
        let mut lines: Vec<LineFacts> = (0..34).map(|n| line(&format!("left column line {n}"), 177.75)).collect();
        lines.extend((0..36).map(|n| line(&format!("right column line {n}"), 366.75)));

        let mut pages = vec![page(38)];
        apply(&mut pages, &[geometry(37, lines)]);

        assert!(pages[0].indents.is_empty(), "got {:#?}", pages[0].indents);
    }

    /// **A column to the left of the page's margin carries indents of its own** — the other half of the same
    /// measurement. Page 36 prints three columns: the left margin at **153.5** with its four paragraph starts
    /// at **171.64**, and the right at **366.5** with its six at **384.64**. The old rule saw **6 of the 10**
    /// because the left column sits 195 points left of the page's margin.
    #[test]
    fn every_column_contributes_its_own_paragraph_starts() {
        let mut lines: Vec<LineFacts> = (0..20).map(|n| line(&format!("left body {n}"), 153.5)).collect();
        lines.extend((0..4).map(|n| line(&format!("left start {n}"), 171.64)));
        lines.extend((0..40).map(|n| line(&format!("right body {n}"), 366.5)).collect::<Vec<_>>());
        lines.extend((0..6).map(|n| line(&format!("right start {n}"), 384.64)));

        let mut pages = vec![page(36)];
        apply(&mut pages, &[geometry(35, lines)]);

        let starts: Vec<&str> = pages[0].indents.iter().map(String::as_str).collect();
        assert_eq!(starts.iter().filter(|text| text.starts_with("left start")).count(), 4);
        assert_eq!(starts.iter().filter(|text| text.starts_with("right start")).count(), 6);
        assert_eq!(pages[0].indents.len(), 10, "both columns, got {:?}", pages[0].indents);
    }

    /// **An indent is bounded**, and past the bound the line is a column: the histogram puts the real indents
    /// at **0-19 pt** (1 038 lines) and the columns at **180-239 pt** (6 669), so forty separates them.
    #[test]
    fn an_offset_past_the_bound_is_a_column_and_not_an_indent() {
        let mut lines: Vec<LineFacts> = (0..20).map(|n| line(&format!("body {n}"), 100.0)).collect();
        lines.push(line("a line a hundred and eighty points out", 280.0));

        let mut pages = vec![page(1)];
        apply(&mut pages, &[geometry(0, lines)]);

        assert!(pages[0].indents.is_empty(), "got {:#?}", pages[0].indents);
    }

    /// A page with no line geometry — a scan, or a page OCR read — reports **no** fragments rather than
    /// an empty margin, which would mark every line on the page.
    #[test]
    fn a_page_with_no_geometry_reports_no_fragments() {
        let mut pages = vec![PageFacts { baseline_columns: false,
            n: 7,
            text: "A scanned page".to_string(),
            ocr: true,
            label: None,
            images: 3,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(), edges: Vec::new(), spans: Vec::new(),
        }];

        apply(&mut pages, &[]);

        assert!(pages[0].indents.is_empty());
    }

    /// A page set whole at one margin has no paragraph starts at all.
    #[test]
    fn a_page_set_whole_at_one_margin_has_no_fragments() {
        let lines = [geometry(0, vec![line("one", 100.0), line("two", 100.0), line("three", 100.0)])];

        let mut pages = vec![page(1)];
        apply(&mut pages, &lines);

        assert!(pages[0].indents.is_empty());
    }

    /// Edges within a hundredth of a point apart are **one** margin: Pdfium reports an origin as a
    /// float, so two lines at the same margin can differ and would otherwise tally apart.
    #[test]
    fn edges_within_a_hundredth_of_a_point_are_one_margin() {
        let edges = [100.0_f64, 100.004, 100.002, 112.0];

        assert_eq!(modal_edge(edges.iter().copied()), 100.0);
    }
}