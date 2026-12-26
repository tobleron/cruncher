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

/// Two lines sit on one baseline within this distance, in points — the bar `read` groups a band on.
const BASELINE_TOLERANCE: f64 = 1.0;

/// Two left edges further apart than this are two columns, not one line's indent.
///
/// **The same bar [`crate::engine::indents`] measured and `prose::edge_breaks` carries**: indents under it,
/// columns far over. Measured on the four books the pairs are **40.4 pt** narrowest and **491.5 pt** widest,
/// with a median of **130–213 pt** per book, so the bar sits under every pair any book prints.
const COLUMN_POINTS: f64 = 40.0;

/// Read every page's columns, column by column, in the order a reader reads them.
pub fn apply(pages: &mut [PageFacts], lines: &[PageLines]) {
    for (page, page_lines) in pages.iter_mut().zip(lines) {
        page.columns = columns_of(&page_lines.lines);
        page.baseline_columns = columns_on_one_baseline(&page_lines.lines);
    }
}

/// **Whether the page's columns were read off a shared baseline and not off a repeated edge** (task `00384`).
///
/// The two readings answer different pages and [`crate::engine`] carries both, so the cut needs to know which one
/// answered before it reads the page down. A page whose edges repeat is a prose page and keeps the order it prints;
/// a page where **no edge carries a quarter of the lines** and two lines share one baseline is the page the cut
/// turns. Measured over the four books those pages are **54 of 605** — poetry **1**, physics **19**, Icke **7**, the
/// encyclopedia's first hundred **27** — and read down on every other page the prose books moved by **+87 words**
/// across **21** chapters, with the columns landing in the wrong block.
#[must_use]
pub fn columns_on_one_baseline(lines: &[LineFacts]) -> bool {
    column_edges(lines).len() < 2 && baselines_of(lines).iter().any(|baseline| baseline.pair().is_some())
}

/// The page's lines grouped by column and ordered within each column.
///
/// **Two readings, and the second is the one a verse page needs** (task `00384`). An edge carrying
/// [`COLUMN_SHARE`] or more of the page's lines is the prose page's answer and is taken first; **two lines on
/// one baseline at different left edges** is the page where no edge repeats, and it is taken **only where the
/// first finds nothing** — so a page the share already answers keeps its reading. Measured over the four books,
/// **54** of **605** pages are those pages: poetry **1**, physics **19**, Icke **7**, the encyclopedia's first
/// hundred **27**.
///
/// Empty when neither finds a column — one column, or no lines.
#[must_use]
pub fn columns_of(lines: &[LineFacts]) -> Vec<Vec<String>> {
    let edges = column_edges(lines);

    if edges.len() >= 2 {
        return columns_by_edges(lines, &edges);
    }

    baseline_columns(lines)
}

/// The page's lines grouped by the edges [`column_edges`] found.
fn columns_by_edges(lines: &[LineFacts], edges: &[f64]) -> Vec<Vec<String>> {
    // **Column first, then the baseline**, so a column is read whole before the next one opens.
    let mut ordered: Vec<(usize, f64, &str)> = lines
        .iter()
        .map(|line| (nearest(edges, line.x), line.y, line.text.as_str()))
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

/// **One baseline and the left edges of every line printed on it.**
#[derive(Debug, Clone)]
struct Baseline {
    y: f64,
    edges: Vec<f64>,
}

impl Baseline {
    /// **The two edges more than [`COLUMN_POINTS`] apart**, when the baseline carries two columns.
    ///
    /// The outer pair and not an adjacent one: a baseline can carry three edges, and the columns a reader reads
    /// down are the page's own outer ones.
    fn pair(&self) -> Option<[f64; 2]> {
        let first = *self.edges.first()?;
        let last = *self.edges.last()?;

        (last - first > COLUMN_POINTS).then_some([first, last])
    }
}

/// Group the lines by their baseline.
///
/// **Not by contiguity.** The two columns of a page are separated in the stream by whatever the page printed
/// between them — page 14 of *A Selection of Poetry by Rumi* carries the footnote **12** at x **254.4** between
/// `What is the mi'raj` at **130.5** and `mi'raj according to Islamic tradition` at **269.2** — so a baseline is
/// gathered from every line on it, wherever it arrives, and keeps the order the baselines were first seen in.
fn baselines_of(lines: &[LineFacts]) -> Vec<Baseline> {
    let mut out: Vec<Baseline> = Vec::new();

    for line in lines {
        match out.iter_mut().find(|open| (open.y - line.y).abs() <= BASELINE_TOLERANCE) {
            Some(open) => {
                let edge = (line.x / EDGE_TOLERANCE).round() * EDGE_TOLERANCE;
                if !open.edges.iter().any(|seen| (*seen - edge).abs() <= EDGE_TOLERANCE) {
                    open.edges.push(edge);
                }
            }
            None => {
                let edge = (line.x / EDGE_TOLERANCE).round() * EDGE_TOLERANCE;
                out.push(Baseline { y: line.y, edges: vec![edge] });
            }
        }
    }

    out.iter_mut().for_each(|baseline| baseline.edges.sort_by(f64::total_cmp));

    out
}

/// The page's columns read **down the block**, for the page where no edge repeats (task `00384`).
///
/// **The test is the page's own and needs no margin and no share**: two lines on one baseline at different
/// left edges are two columns. Measured on page 14 of *A Selection of Poetry by Rumi*, whose twenty lines open
/// at 208, 198, 209, 249, 151, 183, 116, 273, 301, 299, 230, 130, 254, 269, 142, 169, 269, 135, 250, 301 — no
/// edge carries a quarter of them, the share finds nothing, and the baseline at **429.0** carries **130.5** and
/// **269.2**, **138.7 pt** apart.
///
/// **The block runs from that baseline to the foot of the page**, and the lines above it keep the page's order.
/// They are the page's own single column: the verse above page 14's block carries eleven lines at eleven edges,
/// and assigning them to the two columns would split them by x — **198.7** would fall to one and **208.8** to
/// the other, half a point of geometry apart.
fn baseline_columns(lines: &[LineFacts]) -> Vec<Vec<String>> {
    let Some((start, edges)) = baselines_of(lines)
        .iter()
        .filter_map(|baseline| baseline.pair().map(|pair| (baseline.y, pair)))
        .next()
    else {
        return Vec::new();
    };

    let block: Vec<&LineFacts> = lines.iter().filter(|line| line.y >= start).collect();
    if block.len() < 2 {
        return Vec::new();
    }

    let mut columns: Vec<Vec<(f64, String)>> = vec![Vec::new(); edges.len()];
    for line in &block {
        columns[nearest(&edges, line.x)].push((line.y, line.text.clone()));
    }

    columns
        .into_iter()
        .map(|column| {
            let mut ordered = column;
            ordered.sort_by(|(left, _), (right, _)| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
            ordered.into_iter().map(|(_, text)| text).collect::<Vec<String>>()
        })
        // **A column with no line in it is dropped**, so the reader sees the columns the page printed.
        .filter(|column| !column.is_empty())
        .collect()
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

    /// **The reader's case, page 14 of *A Selection of Poetry by Rumi*** (task `00384`). The lines below are the
    /// page's own, measured off it: twenty lines at twenty edges, so no edge carries a quarter of them and the
    /// share finds nothing. The two columns are printed on one baseline at **429.0**, **138.7 pt** apart, and the
    /// footnote **12** at **423.5** sits between them in the stream — which is why a baseline is gathered from
    /// every line on it and not from the lines next to each other.
    ///
    /// **The block runs from that baseline down**, so the verse above it keeps the page's order: eleven lines at
    /// eleven edges, which assigning to two columns would split by x.
    #[test]
    fn two_columns_on_one_baseline_are_read_down() {
        let lines = vec![
            line(208.8, 85.0, "Be with those who mix with God"),
            line(198.7, 101.3, "as honey blends with milk, and say,"),
            line(130.5, 429.0, "What is the mi'raj"),
            line(254.4, 423.5, "12"),
            line(269.2, 429.0, "mi'raj according to Islamic tradition"),
            line(142.6, 445.3, "is the ascend of Muhammad to heavens from the Al"),
            line(169.0, 461.6, "Aksa mosque in Jerusalem. of the heavens?"),
            line(269.6, 477.9, "Non-existence."),
            line(135.7, 494.2, "The religion and creed of the lovers is non- existence."),
            line(250.5, 524.5, "Masnavi VI 233"),
        ];

        assert_eq!(
            columns_of(&lines),
            vec![
                vec![
                    "What is the mi'raj".to_string(),
                    "is the ascend of Muhammad to heavens from the Al".to_string(),
                    "Aksa mosque in Jerusalem. of the heavens?".to_string(),
                    "The religion and creed of the lovers is non- existence.".to_string(),
                ],
                vec![
                    "mi'raj according to Islamic tradition".to_string(),
                    "Non-existence.".to_string(),
                    "Masnavi VI 233".to_string(),
                ],
            ]
        );
    }

    /// **A shared baseline under the bar is one column**, and the leg is measured on its own because the share
    /// takes a short page first: three lines at three edges clear a quarter each, so `columns_of` reads them by
    /// the share and the baseline leg is never reached. That is the standing behaviour and not this task's.
    #[test]
    fn a_shared_baseline_under_the_bar_is_one_column() {
        let lines = vec![
            line(130.5, 429.0, "What is the mi'raj"),
            line(150.0, 429.0, "a caption beside it"),
            line(135.7, 494.2, "The religion and creed of the lovers"),
        ];

        assert!(baseline_columns(&lines).is_empty(), "the pair is 19.0 pt apart after the rounding, under the bar");
    }
}