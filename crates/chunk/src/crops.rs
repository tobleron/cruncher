//! **The crop a model pass reads — the exact place, not the page** (task `00398`, the reader, 2026-12-23: *"Yes,
//! automatic when gate opens but it should be done in a smart way like cropping the exact place where the problem
//! occured"*).
//!
//! **The region the classification returns, tightened to the element** (question 9), and **the element's own box**
//! where the classification returned no region (question 11) — with the pass **marked** when the fallback was used,
//! because the box then comes from the page's own lines and not from the model's reading.
//!
//! **Why the fallback is marked and not trusted.** The block it serves is **398** rows held open across the eight
//! elements with no page-side contract, and its known weakness is measured: **88.6%** of **9 688** image objects were
//! classified as not pictures, so a picture element's box comes from the wrong place. A mark makes that visible
//! instead of silent.
//!
//! **A second measured gap, recorded rather than papered over.** `PageText::spans` carries no coordinates — a `Span`
//! is text, size, bold, italic and raised — so the page holds no exact right edge for a line. Both the tightened box
//! and the fallback cut the right edge from the line's own left edge at half a point per character, and say so.
//!
//! **The gate is not read here.** Which classification is in force is a measurement still to be taken (`00396`), so
//! this module takes the regions it is given and does not choose between models.
//!
//! **The element's place is the lines its own detector fired on, and not the element's name** (`00398`, step 3, and
//! the measurement that forced it). `check::ELEMENTS` reads a line typographically — a title is a large bold line —
//! and the page prints no line containing the word *"titles"*, so a crop searched for by the element's name finds
//! almost nothing. [`cut`] therefore takes the lines the caller's detector named and searches them for nothing, while
//! [`for_element`] keeps the word match for a caller that has no detector. The two are not interchangeable and the
//! module header carries both, so the second is not read as a second copy of the first.

use extract::engine::layout::Region;
use extract::engine::structure::typography::LineFacts;

/// **Where a crop's box came from.**
///
/// **No wire form, and the crate has none to carry.** `serde` is a dev-dependency of `crates/chunk`, and a crop is
/// in-process geometry — a box, the element's text and a mark — so nothing serialises it today. A report reads the
/// mark, and that is all [`Crop::marked`] is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The region the classification returned, tightened to the element's own mark.
    Region,
    /// The element's own box, cut from the page's lines because the classification returned no region.
    ElementBox,
}

/// **One crop** — a box in points from the top-left, the element's own text, and the mark of where the box came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Crop {
    pub x: f32,
    pub y: f32,
    pub right: f32,
    pub bottom: f32,
    /// The element's own text, as the page prints it.
    pub text: String,
    pub source: Source,
    /// **The classification's own confidence** for the region the box was cut from, or `None` on the fallback. This
    /// is the second of the two numbers task `00397` takes, and the one [`crate::regions`] does not carry.
    pub score: Option<f32>,
}

impl Crop {
    /// **Whether the crop was cut from the fallback** — the mark a report carries.
    #[must_use]
    pub fn marked(&self) -> bool {
        self.source == Source::ElementBox
    }
}

/// **The region that holds the element's text**, smallest first.
///
/// A region is the only thing that already bounds a place, so it is the crop's first source (question 9). The match
/// is on the page's own reading: a region carries the bounded text of its box, so a region holds the element when
/// that text contains it. **The smallest box wins**, so a tight region beats a whole-page one over the same words.
#[must_use]
pub fn region_holding<'a>(regions: &'a [Region], element: &str) -> Option<&'a Region> {
    let needle = normalise(element);
    if needle.is_empty() {
        return None;
    }

    regions
        .iter()
        .filter(|region| normalise(&region.text).contains(&needle))
        .min_by(|left, right| area(left).total_cmp(&area(right)))
}

/// **The crop from a region**, tightened to the lines the element prints inside it.
///
/// Tightening keeps the region as the ceiling and lets the page's own lines set the floor, so a region returned for a
/// whole page does not send the pass a whole page. Where nothing inside the band holds the element — **a drawing,
/// whose lines carry no caption** — the region's own box is the crop: the model bounded the place and the page's lines
/// cannot narrow it.
#[must_use]
pub fn from_region(region: &Region, lines: &[LineFacts], element: &str) -> Crop {
    let inside = lines_in(region, lines, element);

    let (x, y, right, bottom) = box_of(&inside).unwrap_or((region.x, region.y, region.right, region.bottom));

    Crop {
        x,
        y,
        right,
        bottom,
        text: element.to_string(),
        source: Source::Region,
        score: Some(region.score),
    }
}

/// **The element's own box** — the fallback where the classification returned no region (question 11).
///
/// The lines are matched on the page's own text, which is the reading the eight elements without a page-side
/// contract have: no region exists for them, so the page's lines are the only place the element can be found.
#[must_use]
pub fn element_box(lines: &[LineFacts], element: &str) -> Option<Crop> {
    let needle = normalise(element);
    if needle.is_empty() {
        return None;
    }

    let held: Vec<&LineFacts> = lines
        .iter()
        .filter(|line| normalise(&line.text).contains(&needle))
        .collect();

    let (x, y, right, bottom) = box_of(&held)?;

    Some(Crop {
        x,
        y,
        right,
        bottom,
        text: element.to_string(),
        source: Source::ElementBox,
        score: None,
    })
}

/// **The crop for one element** — the region first and the element's own box second (questions 9 and 11).
///
/// **The place is found by the element's name against the page's text**, which is the reading for a caller that has
/// no detector of its own. [`cut`] is the other reading — the lines a detector already named — and the two are not
/// interchangeable, for the reason the module header gives.
#[must_use]
pub fn for_element(regions: &[Region], lines: &[LineFacts], element: &str) -> Option<Crop> {
    region_holding(regions, element)
        .map(|region| from_region(region, lines, element))
        .or_else(|| element_box(lines, element))
}

/// **The crop for one element, from the place its own detector named** (task `00398`, step 3).
///
/// **The lines are handed over, not searched for.** `lines` are the page's own lines the element's detector fired on
/// — [`editorial::check::carried_lines`] at the line grain, the same reading the per-element report counts with — so
/// this cut sets the box and does not look for the element again. Searching would ask whether a line *contains* the
/// element's name, which a typographic element's name is not.
///
/// **The region is the ceiling and the lines are the floor.** Where a region holds the place the box is cut inside
/// its band, and where the lines fall outside it the region's own box stands, as [`from_region`] makes it. Where no
/// region exists at all — the **12** elements the layout models never labelled on the reference book — the lines set
/// the box and [`Crop::marked`] says the model did not bound the place.
///
/// **No lines, no place.** An element the page carries nowhere has nothing to read, and the caller reports the pair
/// rather than cutting a box from a page that holds none of it.
#[must_use]
pub fn cut(region: Option<&Region>, lines: &[LineFacts], element: &str) -> Option<Crop> {
    let (bounds, score, source) = match region {
        Some(region) => {
            let inside = band(region, lines);
            let taken = box_of(&inside).unwrap_or((region.x, region.y, region.right, region.bottom));

            (taken, Some(region.score), Source::Region)
        }
        None => {
            let held: Vec<&LineFacts> = lines.iter().collect();

            (box_of(&held)?, None, Source::ElementBox)
        }
    };

    let (x, y, right, bottom) = bounds;

    Some(Crop { x, y, right, bottom, text: element.to_string(), source, score })
}

/// **The lines a crop is cut from** — inside the region's band *and* holding the element's own text. Both readings
/// are points from the top-left, so the geometry comparison is direct and no conversion is made.
///
/// **The text match is the part that matters**, and it is there because a whole-page region failed without it: with
/// every line inside the band, the crop was the running head at the top of the page and the pass went back to the
/// page it was meant to narrow. A picture is the case the fallback keeps: the region holds a drawing whose lines carry
/// no caption text, so nothing is held, and the region's own box is the crop.
/// **The lines inside a region's band** — the geometry alone, and no search for words.
///
/// **Both readings are points from the top-left**, so the comparison is direct and no conversion is made
/// ([`Region`] carries the model's box divided by the render scale, and [`LineFacts::y`] is the same measure).
fn band<'a>(region: &Region, lines: &'a [LineFacts]) -> Vec<&'a LineFacts> {
    lines
        .iter()
        .filter(|line| {
            line.y >= f64::from(region.y)
                && line.y <= f64::from(region.bottom)
                && line.x >= f64::from(region.x)
                && line.x <= f64::from(region.right)
        })
        .collect()
}

fn lines_in<'a>(region: &Region, lines: &'a [LineFacts], element: &str) -> Vec<&'a LineFacts> {
    let needle = normalise(element);
    if needle.is_empty() {
        return Vec::new();
    }

    band(region, lines)
        .into_iter()
        .filter(|line| normalise(&line.text).contains(&needle))
        .collect()
}

/// **The box a set of lines occupies.** The right edge is the estimate the module's own header records: a line
/// carries a left edge and a top and no width, so it is cut at half a point per character.
fn box_of(lines: &[&LineFacts]) -> Option<(f32, f32, f32, f32)> {
    if lines.is_empty() {
        return None;
    }

    let x = lines.iter().map(|line| line.x as f32).fold(f32::INFINITY, f32::min);
    let y = lines.iter().map(|line| line.y as f32).fold(f32::INFINITY, f32::min);
    let right = lines
        .iter()
        .map(|line| right_of(line))
        .fold(f32::NEG_INFINITY, f32::max);
    let bottom = lines
        .iter()
        .map(|line| line.y as f32 + line.size as f32)
        .fold(f32::NEG_INFINITY, f32::max);

    Some((x, y, right, bottom))
}

/// **Half a point per character**, the width estimate the page's own reading cannot supply.
fn right_of(line: &LineFacts) -> f32 {
    line.x as f32 + line.size as f32 * 0.5 * line.text.chars().count() as f32
}

fn area(region: &Region) -> f32 {
    (region.right - region.x).max(0.0) * (region.bottom - region.y).max(0.0)
}

/// **Whitespace unified and case folded**, so a match does not depend on how the page printed the line breaks.
fn normalise(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::{Source, region_holding};

    use extract::engine::layout::Region;
    use extract::engine::structure::typography::LineFacts;

    fn region(label: &str, score: f32, x: f32, y: f32, right: f32, bottom: f32, text: &str) -> Region {
        Region {
            label: label.to_string(),
            score,
            x,
            y,
            right,
            bottom,
            text: text.to_string(),
        }
    }

    fn line(text: &str, x: f64, y: f64, size: f64) -> LineFacts {
        LineFacts {
            text: text.to_string(),
            size,
            bold: false,
            y,
            x,
        }
    }

    /// **The smallest region holding the element wins**, so a tight region beats a whole-page one over the same words.
    #[test]
    fn the_smallest_region_holding_the_element_is_the_one_taken() {
        let whole = region("text", 0.7, 0.0, 0.0, 600.0, 800.0, "CONCEPT aerodynamics is the study of airflow");
        let tight = region("paragraph_title", 0.9, 40.0, 100.0, 300.0, 140.0, "CONCEPT");

        let regions = [whole, tight];
        let taken = region_holding(&regions, "CONCEPT").expect("a region holds it");

        assert_eq!(taken.label, "paragraph_title");
        assert_eq!(taken.score, 0.9);
    }

    /// **The region's own confidence is carried**, which is the second of the two numbers `00397` takes.
    #[test]
    fn a_region_crop_carries_the_classification_score() {
        let regions = [region("paragraph_title", 0.42, 40.0, 100.0, 300.0, 140.0, "CONCEPT")];
        let lines = [line("CONCEPT", 40.0, 100.0, 12.0)];

        let crop = super::from_region(&regions[0], &lines, "CONCEPT");

        assert_eq!(crop.source, Source::Region);
        assert_eq!(crop.score, Some(0.42));
        assert!(!crop.marked());
    }

    /// **A region is tightened to the lines it holds**, so a whole-page region does not send the pass a whole page.
    #[test]
    fn a_whole_page_region_is_tightened_to_the_lines_inside_it() {
        let regions = [region("text", 0.7, 0.0, 0.0, 600.0, 800.0, "CONCEPT the study of airflow")];
        let lines = [
            line("running head", 300.0, 30.0, 9.0),
            line("CONCEPT", 40.0, 100.0, 12.0),
            line("the study of airflow", 40.0, 120.0, 11.0),
        ];

        let crop = super::from_region(&regions[0], &lines, "CONCEPT");

        assert_eq!(crop.y, 100.0, "the topmost held line sets the top");
        assert!(crop.right < 600.0, "the box is inside the region, not the region");
    }

    /// **A drawing's region stands as the model bounded it**, because its lines carry no caption to tighten to.
    #[test]
    fn a_region_with_no_caption_line_is_taken_as_the_model_bounded_it() {
        let regions = [region("figure", 0.8, 40.0, 200.0, 300.0, 500.0, "fig. 3")];
        let lines = [line("a drawing of a wing", 40.0, 210.0, 11.0)];

        let crop = super::from_region(&regions[0], &lines, "fig. 3");

        assert_eq!(crop.x, 40.0);
        assert_eq!(crop.bottom, 500.0, "the region's own box stands");
        assert_eq!(crop.source, Source::Region);
    }

    /// **With no region, the element's own box is cut and marked**, and carries no classifier score.
    #[test]
    fn with_no_region_the_element_box_is_cut_and_marked() {
        let lines = [line("COEFFICIENT OF FRICTION", 40.0, 200.0, 12.0)];

        let crop = super::element_box(&lines, "COEFFICIENT OF FRICTION").expect("the page holds it");

        assert_eq!(crop.source, Source::ElementBox);
        assert!(crop.marked());
        assert_eq!(crop.score, None);
        assert_eq!(crop.x, 40.0);
        assert_eq!(crop.y, 200.0);
    }

    /// **`for_element` takes the region first and the fallback second** (questions 9 and 11).
    #[test]
    fn the_region_is_taken_first_and_the_fallback_second() {
        let lines = [line("CONCEPT", 40.0, 100.0, 12.0), line("LIFT", 40.0, 300.0, 12.0)];

        let with_region = super::for_element(&[region("paragraph_title", 0.9, 40.0, 100.0, 300.0, 140.0, "CONCEPT")], &lines, "CONCEPT");
        let without = super::for_element(&[], &lines, "LIFT");

        assert_eq!(with_region.expect("a region holds it").source, Source::Region);
        assert_eq!(without.expect("the page holds it").source, Source::ElementBox);
    }

    /// **An empty element matches nothing**, so a blank mark does not take the first region on the page.
    #[test]
    fn an_empty_element_takes_nothing() {
        let regions = [region("text", 0.7, 0.0, 0.0, 600.0, 800.0, "any words at all")];

        assert!(region_holding(&regions, "   ").is_none());
        assert!(super::element_box(&[line("any words", 0.0, 0.0, 11.0)], "").is_none());
    }

    /// **`cut` takes the place a detector named and searches it for nothing** (`00398`, step 3) — the lines carry the
    /// element's mark and not its name, which is the difference from [`for_element`].
    #[test]
    fn a_cut_is_taken_from_the_lines_a_detector_named() {
        let regions = [region("doc_title", 0.9, 40.0, 100.0, 300.0, 140.0, "Density")];
        let lines = [line("== Density", 40.0, 104.0, 14.0), line("the body of the page", 40.0, 400.0, 11.0)];

        let crop = super::cut(Some(&regions[0]), &lines, "titles").expect("a place is named");

        assert_eq!(crop.source, Source::Region);
        assert_eq!(crop.score, Some(0.9));
        assert!(crop.y >= 104.0, "the line the detector named sets the top");
        assert!(crop.bottom < 200.0, "the line at y 400 is outside the band");
    }

    /// **With no region the cut comes from the lines and is marked** — the **fifteen** elements the layout models
    /// never labelled, whose place is the page's own lines and not the model's reading.
    #[test]
    fn a_cut_without_a_region_is_marked() {
        let lines = [line("image::p00009-01.png[]", 40.0, 300.0, 11.0)];

        let crop = super::cut(None, &lines, "images").expect("a place is named");

        assert_eq!(crop.source, Source::ElementBox);
        assert!(crop.marked());
        assert_eq!(crop.score, None);
        assert_eq!(crop.y, 300.0);
    }

    /// **No lines, no place** — an element the page carries nowhere has nothing to read, and with a region the
    /// region's own box stands rather than an empty box being cut.
    #[test]
    fn no_lines_leaves_no_place_and_a_region_stands_as_bounded() {
        let regions = [region("doc_title", 0.9, 40.0, 100.0, 300.0, 140.0, "Density")];

        assert!(super::cut(None, &[], "titles").is_none(), "with no region there is nothing to bound a box");

        let crop = super::cut(Some(&regions[0]), &[], "titles").expect("the region's own box stands");

        assert_eq!(crop.source, Source::Region);
        assert_eq!(crop.y, 100.0);
        assert_eq!(crop.bottom, 140.0);
    }
}