//! **Which gates open on one element, at one page** (task `00398`, step 3).
//!
//! `docs/base_book_rules.md` → *When a model pass runs* names two gates and the reader's instruction of the same day
//! is that **the pass runs when a gate opens** — *"automatic when gate opens but it should be done in a smart way
//! like cropping the exact place where the problem occured"*. So this module answers *when* and [`chunk::crops`]
//! answers *where*, and the two are read here together so a pass cannot run on an element whose place was never
//! named.
//!
//! **Gate A reads the layout model's own labels and not the element's words.** [`page_side::labels_for`] is the same
//! lookup [`element_report`] counts its regions with, so a gate that opens here opens on the reading the published
//! figures rest on — the two cannot drift because there is one list. **Five of the twenty elements are answered by a
//! label** (`doc_title`, `paragraph_title`, `figure_title`, `display_formula`, `inline_formula`) and the other
//! **fifteen take no label at all**, which is what Gate A reads and not a defect in the book.
//!
//! **The first labelled region wins and not the smallest**, because the regions arrive in the model's own reading
//! order (`PageText::regions`, measured on **365 of 365** pages of the reference book) and picking by area would be a
//! second piece of arithmetic over the same boxes.
//!
//! **Gate B reads [`element_report`]'s figure and nothing of its own.** The figure is the lower of the element's
//! evidence against the book's pages and the model's own score, and `None` opens the gate — the reading
//! [`element::ElementConfidence::opens_the_gate`] makes, taken here by argument so this module holds no second
//! threshold and no second tokeniser.
//!
//! **The place is one line, and the line is the element's own detector's** (`00398`, step 3).
//! [`check::carries`] runs the same detector [`check::carried_lines`] reads a chapter with, so a crop and a published
//! count cannot disagree about what an element is. **The element's name is not the page's text**: the pages print no
//! line containing the word *"titles"*, so a crop searched for by the name finds almost nothing and the detector
//! finds the line.
//!
//! **The crop's source is a third fact and is not a gate.** A region may be labelled for the element and still hold
//! none of its lines inside its band, so [`chunk::crops::cut`] falls back to the region's own box; and where no
//! region exists the lines set the box and [`chunk::crops::Crop::marked`] says so. The report carries all three —
//! which gate opened, where the box was cut from, and whether the fallback was used — because a place read from a
//! wrong box has to be visible and not silent.

use chunk::crops::{self, Crop};
use extract::engine::confidence::REVIEW_THRESHOLD;
use extract::engine::layout::Region;
use extract::engine::structure::typography::{Candidate, LineFacts};

use crate::page_side;

/// **One element's place at one page** — the two gates, and the crop they were read against.
#[derive(Debug, Clone, PartialEq)]
pub struct Opening {
    /// **Gate A — the classification named no region for the element.** The layout models label a page, and an
    /// element they never labelled has no classified place to read.
    pub gate_a: bool,
    /// **Gate B — the element's figure is under the bar**, or there is no figure at all.
    pub gate_b: bool,
    /// **Whether the pass runs** — either gate. When a gate opens the pass runs and is not offered.
    pub runs: bool,
    /// **The score of the region the classification labelled for the element**, `None` under Gate A. Published beside
    /// the figure because the two are the model's and the page's own readings and they move apart.
    pub labelled: Option<f32>,
    /// **The crop** — the box to read and the mark of where it came from, `None` where neither a region nor the
    /// element's own lines give a place.
    pub crop: Option<Crop>,
}

impl Opening {
    /// **The bar the figure is read against**, so a report can name it beside the figures it applied.
    #[must_use]
    pub fn bar() -> f64 {
        REVIEW_THRESHOLD
    }
}

/// **Both gates, at one page, for one element.**
///
/// `figure` is [`element_report`]'s figure for the element over the entry — the same reading the per-element report
/// publishes — and is passed in rather than recomputed, so a gate and a published figure cannot disagree about it.
///
/// `lines` are the page's own lines, **the caller having selected the page's set**, and `candidate` is the page's own
/// heading candidate — [`Candidate`], the best heading on that page, read off the page's font sizes. The crop is cut
/// from **the place the page's own reading names** and not from the page holding it, which is the reader's bound.
#[must_use]
pub fn of(
    regions: &[Region],
    lines: &[LineFacts],
    candidate: Option<&Candidate>,
    element: &str,
    figure: Option<f64>,
) -> Opening {
    // **Owned, so the borrow outlives the call into the crop** — `regions` is borrowed from the page and the crop
    // takes a `&Region` of its own.
    let labels = page_side::labels_for(element);
    let holding: Vec<Region> = regions
        .iter()
        .filter(|region| labels.contains(&region.label.as_str()))
        .cloned()
        .collect();

    let gate_a = holding.is_empty();
    let labelled = holding.first().map(|region| region.score);
    let gate_b = figure.is_none_or(|value| value < REVIEW_THRESHOLD);

    let held = place(lines, candidate, element);

    Opening {
        gate_a,
        gate_b,
        runs: gate_a || gate_b,
        labelled,
        // **The first labelled region is the ceiling**, and `holding` is owned so the borrow outlives the call.
        crop: crops::cut(holding.first(), &held, element),
    }
}

/// **The page's lines the element sits on, from the page's own readings and not from the edition's notation.**
///
/// **The edition's marks do not appear on the page, and it is measured.** `check::ELEMENTS` reads the AsciiDoc the
/// pipeline wrote — `==` for a heading, `*…*` for bold, `image:` for a picture — and the page carries typography and
/// the model's labels, so running those detectors over a page's own lines returned **0 of 20** elements on page 9 of
/// the reference book and the whole run cut **0** crops. The place therefore comes off the two readings the page does
/// carry: the page's **own heading candidate** for the three title elements, and the page's **own typography** for
/// `bold`, which [`LineFacts::bold`] reports.
///
/// **The rest have no page-side place and the report says so.** An element the page holds nowhere is not a defect in
/// the book — it is a fact about where the element lives, in the edition and not on the page, and `00397` recorded
/// the same bound from the other side: no line carries a page number.
#[must_use]
pub fn place(lines: &[LineFacts], candidate: Option<&Candidate>, element: &str) -> Vec<LineFacts> {
    let title = match element {
        "titles" | "sub_titles" | "headings" => candidate.map(|found| found.title.as_str()),
        _ => None,
    };

    if let Some(title) = title {
        return lines.iter().filter(|line| line.text.trim() == title).cloned().collect();
    }

    if element == "bold" {
        return lines.iter().filter(|line| line.bold).cloned().collect();
    }

    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(label: &str, score: f32, text: &str) -> Region {
        Region {
            label: label.to_string(),
            score,
            x: 60.0,
            y: 80.0,
            right: 400.0,
            bottom: 120.0,
            text: text.to_string(),
        }
    }

    fn line(text: &str, x: f64, y: f64, size: f64) -> LineFacts {
        LineFacts { text: text.to_string(), size, bold: false, y, x }
    }

    fn heavy(text: &str, x: f64, y: f64, size: f64) -> LineFacts {
        LineFacts { text: text.to_string(), size, bold: true, y, x }
    }

    fn candidate(title: &str) -> Candidate {
        Candidate {
            physical_page: 9,
            title: title.to_string(),
            font_size: 14.0,
            bold: true,
            confidence: "title".to_string(),
        }
    }

    /// **A region labelled for the element closes Gate A**, on the same label list the per-element report counts with.
    #[test]
    fn a_labelled_region_closes_gate_a() {
        let regions = [region("doc_title", 0.93, "Density")];

        let opening = of(&regions, &[], None, "titles", Some(0.95));

        assert!(!opening.gate_a, "the classification named a place for it");
        assert_eq!(opening.labelled, Some(0.93), "the region's own score is published beside the figure");
    }

    /// **An element the models never labelled opens Gate A** — no classified place exists to read, and **fifteen of
    /// the twenty** elements are in this case.
    #[test]
    fn an_unlabelled_element_opens_gate_a() {
        let regions = [region("text", 0.99, "the body of the page")];

        let opening = of(&regions, &[], None, "mathematics", Some(0.95));

        assert!(opening.gate_a);
        assert_eq!(opening.labelled, None);
    }

    /// **A figure under the bar opens Gate B**, and the bar is the page's own `0.90` and not a second number.
    #[test]
    fn a_figure_under_the_bar_opens_gate_b() {
        let regions = [region("doc_title", 0.93, "Density")];

        assert!(of(&regions, &[], None, "titles", Some(0.7034)).gate_b);
        assert!(!of(&regions, &[], None, "titles", Some(0.95)).gate_b);
        assert_eq!(Opening::bar(), 0.90);
    }

    /// **No figure opens Gate B**, which is the reading `element::ElementConfidence::opens_the_gate` makes — an
    /// element the chapter carries nothing of has nothing to measure and so nothing to trust.
    #[test]
    fn no_figure_opens_gate_b() {
        let regions = [region("doc_title", 0.93, "Density")];

        assert!(of(&regions, &[], None, "titles", None).gate_b);
    }

    /// **The crop is cut inside the labelled region**, on the page's own heading candidate.
    #[test]
    fn the_crop_is_cut_from_the_region_when_one_labels_the_element() {
        let regions = [region("doc_title", 0.93, "Density")];
        let lines = [line("Density", 60.0, 84.0, 14.0), line("the body of the page", 60.0, 130.0, 11.0)];

        let crop = of(&regions, &lines, Some(&candidate("Density")), "titles", Some(0.9870))
            .crop
            .expect("a crop is cut");

        assert!(!crop.marked(), "the model bounded the place");
        assert_eq!(crop.source, chunk::crops::Source::Region);
        assert_eq!(crop.score, Some(0.93));
        assert_eq!(crop.text, "titles");
    }

    /// **The lines outside the region's band do not widen the box** — the region is the ceiling.
    #[test]
    fn the_region_is_the_ceiling_and_the_lines_outside_it_do_not_widen_the_box() {
        let regions = [region("doc_title", 0.93, "Density")];
        let lines = [line("Density", 60.0, 84.0, 14.0), line("Density", 60.0, 900.0, 14.0)];

        let crop = of(&regions, &lines, Some(&candidate("Density")), "titles", Some(0.9870))
            .crop
            .expect("a crop is cut");

        assert!(crop.bottom < 200.0, "the second line sits at y 900 and is outside the band");
    }

    /// **The fallback is marked where no region labels the element** — the **fifteen** the models never labelled, so
    /// the box comes from the page's own lines and the report says the model did not bound the place.
    #[test]
    fn the_fallback_is_marked_when_no_region_labels_the_element() {
        let regions = [region("text", 0.99, "the body of the page")];
        let lines = [heavy("the coefficient of friction", 60.0, 300.0, 11.0)];

        let crop = of(&regions, &lines, None, "bold", Some(0.9439)).crop.expect("a crop is cut");

        assert!(crop.marked(), "the box came from the page's own lines");
        assert_eq!(crop.source, chunk::crops::Source::ElementBox);
        assert_eq!(crop.score, None, "the model gave no score for an unlabelled place");
    }

    /// **No line carries the element and no region labels it, so there is no place to read** — the gate still opens
    /// and the crop is absent, which is the case the report names rather than reading a wrong box.
    #[test]
    fn no_region_and_no_line_leaves_the_pass_without_a_place() {
        let regions = [region("text", 0.99, "the body of the page")];

        let opening = of(&regions, &[], None, "titles", Some(0.9870));

        assert!(opening.runs, "the figure is under the bar");
        assert!(opening.crop.is_none(), "no place was named");
    }

    /// **The two gates are independent**, so a pass runs on an element the models labelled badly and on one they
    /// never labelled at all.
    #[test]
    fn the_two_gates_are_independent() {
        let labelled = [region("doc_title", 0.20, "Density")];
        let unlabelled = [region("text", 0.99, "the body")];

        assert!(of(&labelled, &[], None, "titles", Some(0.7034)).runs);
        assert!(of(&unlabelled, &[], None, "titles", Some(0.7034)).runs);
        assert!(!of(&labelled, &[], None, "titles", Some(0.95)).gate_a);
        assert!(of(&unlabelled, &[], None, "titles", Some(0.95)).gate_a);
    }

    /// **The page's own heading candidate is the place a title element sits at** — read off the page's font sizes and
    /// not off a mark the page does not print.
    #[test]
    fn the_page_heading_candidate_is_the_place_for_a_title_element() {
        let lines = [line("Density", 60.0, 84.0, 14.0), line("the body of the page", 60.0, 130.0, 11.0)];

        let held = place(&lines, Some(&candidate("Density")), "titles");

        assert_eq!(held.len(), 1, "the candidate names one line and one line is taken");
        assert_eq!(held[0].y, 84.0);
        assert!(place(&lines, None, "titles").is_empty(), "a page carrying no candidate has no title place");
    }

    /// **The page's own typography is the place the bold element sits at**, which `LineFacts::bold` reports.
    #[test]
    fn the_page_typography_is_the_place_for_the_bold_element() {
        let lines = [heavy("the coefficient of friction", 60.0, 300.0, 11.0), line("the body of the page", 60.0, 130.0, 11.0)];

        let held = place(&lines, None, "bold");

        assert_eq!(held.len(), 1);
        assert_eq!(held[0].text, "the coefficient of friction");
    }

    /// **An element the page holds nowhere has no page-side place** — the edition carries it and the page does not,
    /// which is the bound `00397` recorded from the other side.
    #[test]
    fn an_element_the_page_holds_nowhere_has_no_place() {
        let lines = [line("the body of the page", 60.0, 130.0, 11.0)];

        assert!(place(&lines, Some(&candidate("Density")), "images").is_empty());
        assert!(place(&lines, Some(&candidate("Density")), "mathematics").is_empty());
        assert!(place(&lines, None, "bold").is_empty(), "a page with no bold line carries none");
    }
}