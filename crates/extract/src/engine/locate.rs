//! Where a line of text stands on its own page (task `00367`).
//!
//! One concern: **a phrase in, a rectangle out** — the box a crop is cut from, so the vision pass reads the words
//! instead of a page that happens to contain them.
//!
//! **The page finds it, and the page is the only place that can.** A crop's box has to come from the page's own
//! character positions, and those are held by Pdfium and nowhere else: [`Span`] carries a size and a weight and no
//! coordinate, and [`LineFacts`] carries a line's left edge and its distance from the top but no width
//! (`engine/style.rs:74`, `structure/typography.rs:23`). So the finding is the page's own text — Pdfium's search
//! behind [`PdfPageText::search`], and the page's own segments, which Pdfium has already merged per line and per
//! style — and the arithmetic here is the conversion, the matching and the union.
//!
//! **The line and not the phrase**, because the marks `00367` raises are the wrong shape. A caption that wraps
//! prints as several results and a search for a whole sentence finds nothing across a line break — measured on
//! *Science of Everyday Things* page 29: `"COMPUTE ITS DENSITY"` found **nothing**, and `"DENSITY"`,
//! `"APPROXIMATELY"`, `"Corbis"` and `"SINCE"` each found the words. So the phrase locates a line and the line's
//! own segments set the box, which is what a reader needs whole.
//!
//! **One line is measured by its middle**, not by an overlap of edges: Pdfium's boxes carry descenders and
//! ascenders, so two adjacent lines of a 10-point page can share a band of vertical space. The centre of a box is
//! within a point of its own baseline, and two centres a point apart are the same line.
//!
//! **The two coordinate spaces meet once.** Pdfium measures from the page's **bottom-left** and a crop measures
//! from its **top-left** (`engine/read.rs:14` records the same conversion for the typography leg), so [`top_down`]
//! and [`span_of`] are the only two places the page height is used.
//!
//! **Nothing here is a repair.** The page says where the words are and what it prints; deciding what the author
//! wrote is the model's pass, downstream of this.

use pdfium_render::prelude::{PdfPageText, PdfSearchOptions};

use crate::error::ExtractError;
use crate::engine::crops::Rect;

/// How far apart two boxes' centres may be and still be one line, in points.
///
/// A point is a hairline on a 300 dpi read — **4.17 pixels** — so it cannot join two lines of body text, which sit
/// **14.1** points apart on this book.
pub const LINE_TOLERANCE: f64 = 1.0;

/// How far a wrapped line may sit from the line above it and still belong to the same block, in points.
///
/// **Measured on *Science of Everyday Things* page 29**, which carries both kinds of gap. The caption's own wrap —
/// *"…THEY ARE EAS"* then *"TY—APPROXIMATELY 5 G/CM3…"* — sits **5.0** points below the line above it, and the next
/// block on the same column starts **23.3** points down. Body text sets its lines **14.1** points apart. So the bar
/// is taken under the body pitch and over the caption's own gap: **10** points joins a wrap and stops at a new
/// block, and nothing between the two measured values would do the same work.
pub const WRAP_GAP: f64 = 10.0;

/// One place a page prints a phrase: the box it fills, and the characters Pdfium read there.
///
/// The text travels beside the box because the caller has to know whether the page printed the chapter's form or
/// its own — that comparison is the repair's input and not this module's judgement.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub rect: Rect,
    pub printed: String,
}

/// Every place one page prints a phrase, in reading order.
///
/// An empty search target is an error rather than an empty result, because a caller that asks with nothing to look
/// for has a bug upstream and not a page with no hits.
pub fn hits(text: &PdfPageText<'_>, needle: &str, page_height: f64) -> Result<Vec<Hit>, ExtractError> {
    if needle.trim().is_empty() {
        return Err(ExtractError::Engine {
            message: "a search for nothing was asked for".to_string(),
        });
    }

    let options = PdfSearchOptions::new();
    let search = text
        .search(needle.trim(), &options)
        .map_err(|cause| ExtractError::Engine { message: format!("the page could not be searched: {cause}") })?;

    let mut found: Vec<Hit> = Vec::new();

    // `find_next` steps one result at a time and answers `None` at the end, so the walk is bounded by the page's
    // own results and not by a count a caller would have to guess.
    while let Some(segments) = search.find_next() {
        for segment in segments.iter() {
            let box_ = segment.bounds();
            found.push(Hit {
                rect: top_down(
                    box_.left().value as f64,
                    box_.bottom().value as f64,
                    box_.right().value as f64,
                    box_.top().value as f64,
                    page_height,
                ),
                printed: segment.text(),
            });
        }
    }

    Ok(found)
}

/// **The block of lines a phrase stands in**, measured from the page's **top-left**.
///
/// **The block and not the line**, because the marks `00367` raises are not one line long. A caption wraps: page 29
/// prints *"…THEY ARE EAS"* on one line and *"TY—APPROXIMATELY 5 G/CM3. (Corbis. Reproduced by permission.)"* on
/// the next, and a crop of the first line alone hands the reader half a sentence. So the phrase locates a line and
/// [`block_of`] takes the whole block that line belongs to.
///
/// `None` when the page prints the phrase nowhere, which is a fact worth reporting on its own: the chapter's text
/// and the page disagree, and that disagreement is the defect the repair pass exists for.
pub fn block(text: &PdfPageText<'_>, needle: &str, page_height: f64) -> Result<Option<Rect>, ExtractError> {
    let found = hits(text, needle, page_height)?;
    let Some(first) = found.first() else { return Ok(None) };

    let lines = lines_of(text, page_height)?;
    let Some(anchor) = lines.iter().position(|line| stands_on(line, &first.rect)) else {
        return Ok(Some(first.rect));
    };

    Ok(Some(block_of(&lines, anchor)))
}

/// Every line of a page, in reading order, top-down.
///
/// Pdfium has already merged the boxes of one line and one style, so a line is a set of boxes sharing a middle
/// ([`LINE_TOLERANCE`]) and a page's lines are those sets taken apart. The grouping is arithmetic over the page's
/// own boxes and nothing is estimated here.
pub fn lines_of(text: &PdfPageText<'_>, page_height: f64) -> Result<Vec<Rect>, ExtractError> {
    let segments = text.segments();
    let mut boxes: Vec<(f64, f64, f64, f64)> = segments
        .iter()
        .map(|segment| {
            let box_ = segment.bounds();
            (box_.left().value as f64, box_.bottom().value as f64, box_.right().value as f64, box_.top().value as f64)
        })
        .collect();

    boxes.sort_by(|left, right| midpoint((left.1, left.3)).total_cmp(&midpoint((right.1, right.3))));

    let mut lines: Vec<Vec<(f64, f64, f64, f64)>> = Vec::new();
    for box_ in boxes {
        match lines.last_mut() {
            Some(open) if same_line((open[0].1, open[0].3), (box_.1, box_.3)) => open.push(box_),
            _ => lines.push(vec![box_]),
        }
    }

    Ok(lines
        .iter()
        .map(|set| enclosing(set.iter().map(|&(left, bottom, right, top)| top_down(left, bottom, right, top, page_height))))
        .collect())
}

/// Whether one box stands on another's line — the hit is inside the line it was found in.
#[must_use]
pub fn stands_on(line: &Rect, hit: &Rect) -> bool {
    overlaps_across(line, hit) && gap(line, hit) <= LINE_TOLERANCE
}

/// The block of lines one line belongs to: itself, plus every line that overlaps it across and sits within
/// [`WRAP_GAP`] of it, repeated until nothing more joins.
///
/// **The repetition is what a wrapped paragraph needs.** A block of three lines has a middle line that touches both
/// ends, so a single pass joins the ends to the middle and never joins the far end to the middle's neighbour. The
/// walk runs until the block stops growing, which is a fixed number of passes on a page and not a loop over a
/// document.
#[must_use]
pub fn block_of(lines: &[Rect], anchor: usize) -> Rect {
    let Some(&seed) = lines.get(anchor) else {
        return Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 };
    };

    let mut held = seed;
    let mut grew = true;

    while grew {
        grew = false;
        for &other in lines {
            if !overlaps_across(&held, &other) || gap(&held, &other) > WRAP_GAP {
                continue;
            }
            let merged = enclosing([held, other].into_iter());
            if merged != held {
                held = merged;
                grew = true;
            }
        }
    }

    held
}

/// Whether two boxes overlap across the page — a wrapped line sits under the one above it in the same column, and
/// a second column beside it does not.
#[must_use]
pub fn overlaps_across(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width
}

/// The vertical space between two boxes, and **zero** when they overlap.
#[must_use]
pub fn gap(a: &Rect, b: &Rect) -> f64 {
    let near = a.y.max(b.y);
    let far = (a.y + a.height).min(b.y + b.height);
    if far > near { 0.0 } else { near - far }
}

/// The middle of a box's vertical span, in the page's own bottom-up space.
#[must_use]
pub fn midpoint(span: (f64, f64)) -> f64 {
    (span.0 + span.1) / 2.0
}

/// Whether two boxes sit on one line, by the closeness of their middles.
#[must_use]
pub fn same_line(a: (f64, f64), b: (f64, f64)) -> bool {
    (midpoint(a) - midpoint(b)).abs() <= LINE_TOLERANCE
}

/// A top-down crop rectangle turned back into the page's own bottom-up vertical span.
///
/// The reverse of [`top_down`], kept beside it so the two conversions cannot drift apart.
#[must_use]
pub fn span_of(rect: &Rect, page_height: f64) -> (f64, f64) {
    let top = page_height - rect.y;
    (top - rect.height, top)
}

/// A rectangle from four edges measured in the page's own space, turned into the top-down space a crop is cut in.
#[must_use]
pub fn top_down(left: f64, bottom: f64, right: f64, top: f64, page_height: f64) -> Rect {
    Rect {
        x: left,
        y: page_height - top,
        width: right - left,
        height: top - bottom,
    }
}

/// The smallest box holding every one of them.
///
/// A line prints as several segments — a bold run inside a sentence, a superscript, a spaced-capital heading — and
/// the crop has to cover all of them or the vision pass reads half a line.
#[must_use]
pub fn enclosing(rects: impl Iterator<Item = Rect>) -> Rect {
    let mut taken: Option<Rect> = None;

    for rect in rects {
        taken = Some(match taken {
            None => rect,
            Some(open) => Rect {
                x: open.x.min(rect.x),
                y: open.y.min(rect.y),
                width: (open.x + open.width).max(rect.x + rect.width) - open.x.min(rect.x),
                height: (open.y + open.height).max(rect.y + rect.height) - open.y.min(rect.y),
            },
        });
    }

    taken.unwrap_or(Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_coordinate_spaces_meet_once_and_the_page_height_carries_it() {
        // Pdfium reports a caption 700 points up a 792-point page, so its top is 92 points from the top edge.
        let rect = top_down(100.0, 690.0, 500.0, 700.0, 792.0);

        assert!((rect.y - 92.0).abs() < 1e-9, "the top is measured from the far edge, got {}", rect.y);
        assert!((rect.height - 10.0).abs() < 1e-9, "the height is the same either way, got {}", rect.height);
        assert!((rect.x - 100.0).abs() < 1e-9);
        assert!((rect.width - 400.0).abs() < 1e-9);
    }

    #[test]
    fn the_conversion_runs_back_to_where_it_came_from() {
        let rect = Rect { x: 100.0, y: 92.0, width: 400.0, height: 10.0 };
        let span = span_of(&rect, 792.0);

        assert!((span.0 - 690.0).abs() < 1e-9, "the bottom, got {}", span.0);
        assert!((span.1 - 700.0).abs() < 1e-9, "the top, got {}", span.1);
    }

    #[test]
    fn two_lines_of_body_text_are_not_one_line_and_a_second_segment_is() {
        let caption = (690.0, 697.0);

        assert!(same_line(caption, (690.0, 697.0)), "the same box is one line");
        assert!(same_line(caption, (691.0, 698.0)), "a segment a point off is the same line");
        assert!(!same_line(caption, (678.0, 690.0)), "the line above is not the same line");
        assert!(!same_line(caption, (697.0, 709.0)), "the line below is not the same line");
    }

    #[test]
    fn the_enclosing_box_covers_a_line_that_prints_in_several_segments() {
        let lead = Rect { x: 100.0, y: 92.0, width: 200.0, height: 8.0 };
        let bold = Rect { x: 300.0, y: 92.0, width: 60.0, height: 8.0 };
        let raised = Rect { x: 360.0, y: 88.0, width: 12.0, height: 6.0 };

        let held = enclosing([lead, bold, raised].into_iter());

        assert!((held.x - 100.0).abs() < 1e-9);
        assert!((held.width - 272.0).abs() < 1e-9, "the whole line is covered, got {}", held.width);
        assert!((held.y - 88.0).abs() < 1e-9, "a raised run lifts the top, got {}", held.y);
        assert!((held.height - 12.0).abs() < 1e-9, "the raised run sets the height, got {}", held.height);
    }

    #[test]
    fn an_enclosing_box_of_nothing_is_an_empty_box_and_not_a_panic() {
        assert_eq!(enclosing(std::iter::empty()), Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 });
    }

    /// Page 29's own numbers, top-down: the caption's two lines, then the next block in the same column.
    fn page_twenty_nine() -> Vec<Rect> {
        vec![
            Rect { x: 66.8, y: 479.5, width: 408.0, height: 3.4 }, // "…THEY ARE EAS"
            Rect { x: 66.8, y: 487.9, width: 208.4, height: 6.6 }, // "TY—APPROXIMATELY 5 G/CM3…"
            Rect { x: 66.8, y: 517.8, width: 195.0, height: 9.5 }, // the next block, 23.3 points down
        ]
    }

    #[test]
    fn a_wrapped_caption_is_taken_whole_and_the_block_below_it_is_left_out() {
        let block = block_of(&page_twenty_nine(), 0);

        assert!((block.y - 479.5).abs() < 1e-9, "the block starts at the first line, got {}", block.y);
        assert!(
            (block.y + block.height - 494.5).abs() < 1e-9,
            "the wrap is inside the block, got its far edge at {}",
            block.y + block.height
        );
        assert!(
            block.y + block.height < 517.8,
            "the next block is not pulled in, got {}",
            block.y + block.height
        );
    }

    #[test]
    fn a_block_of_three_lines_joins_the_far_end_and_not_only_the_middle() {
        // The middle line touches both ends, so one pass joins each end to the middle and never joins the far end
        // to the middle's neighbour. The walk has to run until the block stops growing.
        let lines = vec![
            Rect { x: 60.0, y: 0.0, width: 400.0, height: 8.0 },
            Rect { x: 60.0, y: 12.0, width: 400.0, height: 8.0 },
            Rect { x: 60.0, y: 24.0, width: 400.0, height: 8.0 },
        ];

        let block = block_of(&lines, 0);

        assert!((block.y + block.height - 32.0).abs() < 1e-9, "all three lines joined, got {}", block.y + block.height);
    }

    #[test]
    fn a_second_column_beside_a_line_is_not_part_of_its_block() {
        let lines = vec![
            Rect { x: 66.8, y: 479.5, width: 200.0, height: 3.4 },
            Rect { x: 279.8, y: 517.9, width: 95.4, height: 5.6 },
        ];

        let block = block_of(&lines, 0);

        assert!((block.width - 200.0).abs() < 1e-9, "the other column is not taken in, got {}", block.width);
    }

    #[test]
    fn a_hit_stands_on_the_line_it_was_found_in() {
        let lines = page_twenty_nine();

        assert!(stands_on(&lines[1], &Rect { x: 70.0, y: 489.0, width: 40.0, height: 4.0 }));
        assert!(!stands_on(&lines[0], &Rect { x: 70.0, y: 489.0, width: 40.0, height: 4.0 }), "the line above is not it");
    }

    #[test]
    fn an_anchor_off_the_end_of_a_page_is_an_empty_block_and_not_a_panic() {
        assert_eq!(block_of(&page_twenty_nine(), 9), Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 });
    }
}