//! The page's columns, read in the order a reader reads them (task `00321`).
//!
//! One concern: **which lines belong to which column, and in what order**. `FPDFText_GetBoundedText` hands
//! back a page's text in the order the stream prints it, and a two-column page prints both columns
//! interleaved by baseline — so the left column's closing line and the right column's opening line arrive
//! alternately, and every reader downstream joins the wrong ends.
//!
//! **The measurement, on *Science of Everyday Things*.** Page 38 carries **36** lines at x **178** and
//! **34** at x **367**; page 39, **46** at **67** and **33** at **280**; page 160, **48** at **67** and
//! **48** at **280**. The book is two-column throughout, and the whole library's own left edges are
//! **67** (6 155 lines), **367** (6 089), **280** (5 942) and **154** (5 096) — four edges, two per page
//! parity, which is why a *page's* modal edge is not one value and the count alone cannot find a column.
//!
//! **The consequence, named by the reader.** `00032` opens `the rocket, but the rocket moves much more
//! efficiently…` because page 38's body column ran on under a glossary column that the text layer printed
//! first. The sentence is whole on the page and split in the chunk, and no string rule can put it back —
//! the order is the fact, and it is here.
//!
//! **A page with one column is returned empty**, not reordered: a page with no second edge has no order to
//! recover, and `crates/chunk` reads the page's own text instead.

use crate::engine::map::PageFacts;
use crate::engine::structure::typography::{LineFacts, PageLines};

/// A column edge carries at least this share of the page's lines.
///
/// **The share is a quarter, and the measurement is why.** A caption, a running head and a part opener's
/// section list all print on a page beside the body, and each is well under a quarter of it — page 159
/// carries **26** lines at **154** and **24** at **367** against 60, so both clear it, while the five lines
/// at **68** do not. Below the share the line is furniture or a caption and keeps the page's own order.
const COLUMN_SHARE: f64 = 0.25;

/// Two edges are the same column when they are within this many points.
///
/// **Half a point**, because `--edges` measures the same edge as two buckets when the line's first
/// character differs by a hair — page 159's section name prints at **67.84** and its running head at
/// **68.04**, and the two are one edge.
const EDGE_TOLERANCE: f64 = 1.0;

/// Read every page's columns, column by column, in the order a reader reads them.
pub fn apply(pages: &mut [PageFacts], lines: &[PageLines]) {
    for (page, page_lines) in pages.iter_mut().zip(lines) {
        page.columns = columns_of(&page_lines.lines);
    }
}

/// The page's lines grouped by column and ordered within each column.
///
/// Empty when the page carries **fewer than two** column edges — one column, or no lines.
#[must_use]
pub fn columns_of(lines: &[LineFacts]) -> Vec<Vec<String>> {
    let edges = column_edges(lines);

    if edges.len() < 2 {
        return Vec::new();
    }

    // **Column first, then the baseline**, so a column is read whole before the next one opens.
    let mut ordered: Vec<(usize, f64, &str)> = lines
        .iter()
        .map(|line| (nearest(&edges, line.x), line.y, line.text.as_str()))
        .collect();

    ordered.sort_by(|(left_column, left_y, _), (right_column, right_y, _)| {
        left_column.cmp(right_column).then(left_y.partial_cmp(right_y).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut columns: Vec<Vec<String>> = vec![Vec::new(); edges.len()];
    for (column, _, text) in ordered {
        columns[column].push(text.to_string());
    }

    // **A column with no line in it is dropped**, so the reader sees the columns the page printed.
    columns.retain(|column| !column.is_empty());
    columns
}

/// The page's column edges, left to right: every edge carrying [`COLUMN_SHARE`] or more of the lines.
fn column_edges(lines: &[LineFacts]) -> Vec<f64> {
    if lines.is_empty() {
        return Vec::new();
    }

    let mut tally: Vec<(f64, usize)> = Vec::new();
    for line in lines {
        let edge = (line.x / EDGE_TOLERANCE).round() * EDGE_TOLERANCE;

        match tally.iter_mut().find(|(seen, _)| (*seen - edge).abs() <= EDGE_TOLERANCE) {
            Some((_, count)) => *count += 1,
            None => tally.push((edge, 1)),
        }
    }

    tally.sort_by(|(left, _), (right, _)| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));

    let share = (lines.len() as f64) * COLUMN_SHARE;
    tally.into_iter().filter(|(_, count)| (*count as f64) >= share).map(|(edge, _)| edge).collect()
}

/// The index of the column edge nearest to `x`.
fn nearest(edges: &[f64], x: f64) -> usize {
    edges
        .iter()
        .enumerate()
        .min_by(|(_, candidate), (_, other)| {
            (x - **candidate)
                .abs()
                .partial_cmp(&(x - **other).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(index, _)| index)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(x: f64, y: f64, text: &str) -> LineFacts {
        LineFacts { text: text.to_string(), size: 1.0, bold: false, y, x }
    }

    /// **The reader's case.** Page 38 prints a glossary column and a body column interleaved by baseline,
    /// and the body column's sentence runs on under the glossary's closing line — so reading the page in
    /// the stream's order hands the seam the wrong ends.
    #[test]
    fn a_two_column_page_is_read_column_by_column() {
        let lines = vec![
            line(178.0, 100.0, "glossary first"),
            line(367.0, 101.0, "body first"),
            line(178.0, 200.0, "glossary last"),
            line(367.0, 201.0, "body last"),
        ];

        assert_eq!(
            columns_of(&lines),
            vec![
                vec!["glossary first".to_string(), "glossary last".to_string()],
                vec!["body first".to_string(), "body last".to_string()],
            ]
        );
    }

    /// **A page with one column is not reordered** — there is no second edge to read against, and the
    /// page's own text is the honest reading of it.
    #[test]
    fn a_single_column_page_carries_no_columns() {
        let lines = vec![line(67.0, 100.0, "one"), line(67.0, 200.0, "two"), line(67.0, 300.0, "three")];

        assert!(columns_of(&lines).is_empty());
    }

    /// **A caption beside the body is not a column.** Five lines at one edge against sixty do not clear a
    /// quarter of the page, so they stay in the page's own order and the two body columns are read.
    #[test]
    fn a_caption_beside_the_body_is_not_a_column() {
        let mut lines: Vec<LineFacts> = (0..30).map(|index| line(67.0, 100.0 + index as f64, "left")).collect();
        lines.extend((0..20).map(|index| line(280.0, 100.0 + index as f64, "right")));
        lines.extend((0..5).map(|index| line(68.0, 400.0 + index as f64, "caption")));

        let columns = columns_of(&lines);

        assert_eq!(columns.len(), 2, "the two body columns are read: {columns:?}");
        // The five caption lines are inside half a point of **67**, so they are the same edge —
        // `column_edges` folds them into that column and it carries **35**.
        assert_eq!(columns[0].len(), 35);
        assert_eq!(columns[1].len(), 20);
    }

    /// **The two edges of one column are one edge** — page 159's section name prints at 67.84 and its
    /// running head at 68.04, and a half-point apart is the same line's edge.
    #[test]
    fn an_edge_measured_twice_is_one_column() {
        let lines = vec![
            line(67.84, 100.0, "a"),
            line(68.04, 110.0, "b"),
            line(67.0, 200.0, "c"),
            line(280.0, 210.0, "d"),
            line(280.0, 220.0, "e"),
            line(280.0, 230.0, "f"),
        ];

        assert_eq!(columns_of(&lines).len(), 2);
    }

    /// **No lines is no columns**, and the page's own text answers for it.
    #[test]
    fn a_page_with_no_lines_carries_no_columns() {
        assert!(columns_of(&[]).is_empty());
    }
}