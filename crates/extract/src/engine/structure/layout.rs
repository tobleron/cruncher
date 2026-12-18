//! The structure the layout model already reads (task `00336`, leg 4).
//!
//! **The reader, 2026-12-18:** *"so you run a padlock on the book and you found only 1 element called
//! introduction???"* The question was right and the answer was no, which is the finding. Measured over
//! *Science of Everyday Things*, the model ran on **365 of 365** pages and returned **5 956** regions over
//! **19** labels — `paragraph_title` **437** on **257** pages, `doc_title` **48** on **48** pages,
//! `figure_title` **64** — while the leg that cuts the book read **none** of them and returned **1** boundary:
//! the embedded bookmarks gave **0** (the file carries no outline), the page text gave **0**
//! (`analysis.json` → `page_headings` is empty) and the font sizes gave **1** (`INTRODUCTION`, page 5).
//!
//! **The two never met, and that is the reader's worry made concrete** — *"if the rule can apply to every PDF
//! (generalize) then you apply it, if you are building a custom rule JUST for this ebook, then we are working in
//! the wrong way."* A font-size rule is a rule about one book's typography; the model's label is a fact about
//! where the line sits, and it is the same on every book the model can read.
//!
//! **The reader's decision, same day:** *"Padlock's own labels cut the book"* — the `doc_title` boxes are the
//! chapter boundaries, and the `paragraph_title` boxes are the sub-boundaries inside them. The second half needs
//! no leg here: `chunk::regions::titles` already promotes `paragraph_title` to a heading inside a chunk, and it
//! is measured to find headings the run-in route misses (`Other Conservation Laws` at **0.967** and
//! `REAL-LIFE APPLICATIONS` at **0.904** on pages 36–37, neither of which the route produces). What was missing
//! is the first half — the chapters the sub-headings belong to.
//!
//! **This leg reads the label, not the geometry.** A box the model calls `doc_title` is the page's head, and the
//! only judgement left is the one `chunk::prose` already makes about a repeated head: a name printed on more than
//! [`HEAD_FURNITURE_PAGES`] pages is the book's furniture and not a chapter. That bar is the same number the
//! other reader holds and for the same measured reason — the book prints a section's name two ways,
//! `Frame of Reference` on its opener and `FRAME OF REFERENCE` in the running head.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::collections::HashSet;

use crate::engine::map::PageFacts;
use crate::engine::structure::text::DetectedSection;

/// **The label the model uses for a page's head**, and the only one this leg takes.
///
/// `paragraph_title` is **437** regions on **257** pages of the reference book — every sub-heading in it, not a
/// chapter — so taking it here would cut the book at sub-headings and leave no chapter for them to sit in. The
/// model's own distinction is the one to carry: `doc_title` is the column's head, `paragraph_title` the head
/// under it.
pub const CHAPTER_LABELS: &[&str] = &["doc_title"];

/// **A head printed on more than this many pages is furniture and not a boundary** — the same bar
/// `chunk::prose::HEAD_FURNITURE_PAGES` holds, and the same measured reason.
pub const HEAD_FURNITURE_PAGES: usize = 2;

/// **The chapters the model labelled, in page order** (task `00336`, leg 4).
///
/// One boundary per page, the page's own head as its title, and **0-based** pages — the contract
/// [`DetectedSection`] carries, which [`crate::engine::map::from_outline`] adds one to.
///
/// **Empty when the model did not run, and that is the honest reading**, the shape `00282` set for the reader:
/// no weights means no regions, no regions means no labels, and the caller falls through to the legs below rather
/// than treating a missing model as a book with no structure. A machine with no `DATA_CRUNCHER_LAYOUT_MODEL`
/// gets exactly what it got before this leg.
#[must_use]
pub fn boundaries(pages: &[PageFacts]) -> Vec<DetectedSection> {
    let furniture = repeated_heads(pages);

    pages
        .iter()
        .filter_map(|page| {
            let title = head_of(page)?;
            (!furniture.contains(&title.to_lowercase()))
                .then(|| DetectedSection { title, page: page.n.saturating_sub(1) })
        })
        .collect()
}

/// **One page's head, by the model's own confidence**, and the name printed twice is one name.
///
/// A page can carry more than one box under this label — page 9 of the reference book carries the running head
/// and the chapter's name both as `doc_title` — so the highest score is the page's head and the rest are not.
/// `max_by` keeps the **last** of an equal pair, which is deterministic and is the reading order.
fn head_of(page: &PageFacts) -> Option<String> {
    page.regions
        .iter()
        .filter(|region| CHAPTER_LABELS.contains(&region.label.as_str()))
        .max_by(|left, right| left.score.partial_cmp(&right.score).unwrap_or(Ordering::Equal))
        .map(|region| collapse(&region.text))
        .filter(|title| !title.is_empty())
        .map(|title| doubled_head(&title))
}

/// **A head the box carries twice is one name** (task `00336`, leg 4).
///
/// **The measurement is of the boxes themselves**, read over all **48** `doc_title` regions of the reference
/// book: the chapter's name arrives **fused with its own running head**, in the same case or in another —
/// `GENERAL CONCEPTS GENERAL CONCEPTS` (p8), `WORK AND ENERGY WORK AND ENERGY` (p155),
/// `THERMODYNAMICS THERMODYNAMICS` (p180), `FRICTION Friction` (p56),
/// `PROJECTILE MOTION Projectile Motion` (p82), `ENERGY Energy` (p169), `INTERFERENCE / interference` (p283).
/// Left whole, those are the chunk's name, so the reader meets `00022_Thermodynamics Thermodynamics`.
///
/// **The two halves have to case-fold equal, and the first is kept.** The first is the display title — the half
/// the book sets apart as the chapter's own name — and the second is the running head printed under it. A
/// same-case doubling and a case-differing one are both readings of this, which is why [`chunk::prose`]'s own
/// `collapse_repeats` keeps the second half of `Momentum MOMENTUM`: that is a body line, where the marker sits
/// above the head, and a boundary is the head itself.
///
/// **What the rule does not reach is named, not smoothed.** `MatterSTRUCTURE OF MAT TER` (p201) fuses two
/// *different* names and `INTERFERENCE / terference` (p283) carries the book's own misspelling, so neither
/// halves equal and both stand as they arrive — `00331` rule 5's class, and a boundary is not where it is
/// repaired.
fn doubled_head(title: &str) -> String {
    let words: Vec<&str> = title.split_whitespace().collect();
    let half = words.len() / 2;

    if half == 0 || !words.len().is_multiple_of(2) {
        return title.to_string();
    }

    let folded = |words: &[&str]| words.iter().map(|word| word.to_lowercase()).collect::<Vec<_>>();

    if folded(&words[..half]) == folded(&words[half..]) {
        return words[..half].join(" ");
    }

    title.to_string()
}

/// **The heads printed on more than [`HEAD_FURNITURE_PAGES`] pages**, case-folded.
///
/// **Counted once per page**, as `chunk::prose::repeated_heads` counts them: a page whose model reads the same
/// head twice carries it once. Case-folded because the book prints a section's name two ways, and a
/// case-sensitive comparison moved nothing at all when it was tried first.
fn repeated_heads(pages: &[PageFacts]) -> HashSet<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    for page in pages {
        if let Some(title) = head_of(page) {
            *counts.entry(title.to_lowercase()).or_default() += 1;
        }
    }

    counts
        .into_iter()
        .filter(|(_, pages_carrying)| *pages_carrying > HEAD_FURNITURE_PAGES)
        .map(|(head, _)| head)
        .collect()
}

/// Whitespace collapsed, so a head printed over two lines is one name.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::engine::layout::Region;

    fn region(label: &str, score: f32, text: &str) -> Region {
        Region { label: label.to_string(), score, x: 0.0, y: 0.0, right: 100.0, bottom: 0.0, text: text.to_string() }
    }

    fn page(n: u32, regions: Vec<Region>) -> PageFacts {
        PageFacts { n, text: String::new(), ocr: false, label: None, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions, edges: Vec::new(), spans: Vec::new() }
    }

    /// **The model's own heads are the boundaries**, one per page and 0-based, which is the contract
    /// [`DetectedSection`] carries.
    #[test]
    fn the_chapter_heads_the_model_labelled_are_the_boundaries() {
        let pages = vec![
            page(1, vec![region("doc_title", 0.91, "FRAME OF REFERENCE")]),
            page(5, vec![region("doc_title", 0.88, "MOTION")]),
        ];

        let boundaries = boundaries(&pages);

        assert_eq!(boundaries.len(), 2);
        assert_eq!(boundaries[0].title, "FRAME OF REFERENCE");
        assert_eq!(boundaries[0].page, 0, "0-based, as the outline carries it");
        assert_eq!(boundaries[1].page, 4);
    }

    /// **A head the book repeats is furniture and not a boundary** — the same bar `chunk::prose` holds, and the
    /// measured reason is that this book prints `KEY TERMS` on **9** pages and `REAL-LIFE APPLICATIONS` on **6**.
    #[test]
    fn a_head_printed_on_more_than_the_bar_is_furniture() {
        let pages: Vec<PageFacts> = (1..=3).map(|n| page(n, vec![region("doc_title", 0.9, "KEY TERMS")])).collect();

        assert!(boundaries(&pages).is_empty(), "a name on three pages is the book's own furniture");
    }

    /// **Two pages is not the bar**, and the head stays: the bar is *more than* two, the same reading
    /// `chunk::prose::repeated_heads` makes.
    #[test]
    fn a_head_on_exactly_the_bar_stays_a_boundary() {
        let pages: Vec<PageFacts> = (1..=2).map(|n| page(n, vec![region("doc_title", 0.9, "MOTION")])).collect();

        assert_eq!(boundaries(&pages).len(), 2);
    }

    /// **A repeated head printed two ways is one name**, case-folded, so `Frame of Reference` on the opener and
    /// `FRAME OF REFERENCE` in the running head do not each reach the bar on their own.
    #[test]
    fn a_head_printed_two_ways_is_counted_once_under_one_name() {
        let pages = vec![
            page(1, vec![region("doc_title", 0.9, "Frame of Reference")]),
            page(2, vec![region("doc_title", 0.9, "FRAME OF REFERENCE")]),
            page(3, vec![region("doc_title", 0.9, "frame of reference")]),
        ];

        assert!(boundaries(&pages).is_empty(), "the same name three ways is furniture");
    }

    /// **A page carrying two heads takes the model's own confidence**, which is what separates the chapter's name
    /// from the running head on page 9 of the reference book.
    #[test]
    fn a_page_with_two_heads_takes_the_higher_confidence() {
        let pages = vec![page(9, vec![
            region("doc_title", 0.62, "SCIENCE OF EVERYDAY THINGS"),
            region("doc_title", 0.87, "FRAME OF REFERENCE"),
        ])];

        assert_eq!(boundaries(&pages)[0].title, "FRAME OF REFERENCE");
    }

    /// **`paragraph_title` is not taken here**, and the count is why: **437** regions on **257** pages are
    /// sub-headings, and cutting at them leaves no chapter for them to sit in.
    #[test]
    fn a_sub_heading_is_not_a_chapter_boundary() {
        let pages = vec![page(36, vec![region("paragraph_title", 0.97, "Other Conservation Laws")])];

        assert!(boundaries(&pages).is_empty(), "the sub-heading belongs to a chapter, not to the outline");
    }

    /// **No model means no boundaries and the caller falls through**, which is `00282`'s rule applied to the
    /// reader: an unbound machine is told the fact is absent rather than handed a structure nobody read.
    #[test]
    fn a_book_the_model_never_labelled_has_no_boundaries() {
        let pages = vec![page(1, vec![region("text", 0.9, "a paragraph")]), page(5, vec![region("text", 0.9, "another")])];

        assert!(boundaries(&pages).is_empty());
    }

    /// **A head printed over two lines is one name**, so a boundary carries the chapter's name and not half of it.
    #[test]
    fn a_head_wrapped_over_two_lines_is_one_boundary() {
        let pages = vec![page(22, vec![region("doc_title", 0.87, "REAL-LIFE\nAPPLICATIONS")])];

        assert_eq!(boundaries(&pages)[0].title, "REAL-LIFE APPLICATIONS");
    }

    /// **A head the box carries twice is one name**, and the first half is kept because it is the display title.
    /// Every string below is read off the reference book's own `doc_title` boxes, not written for the test.
    #[test]
    fn a_head_fused_with_its_own_running_head_is_one_name() {
        for (raw, expected) in [
            ("GENERAL CONCEPTS GENERAL CONCEPTS", "GENERAL CONCEPTS"),
            ("WORK AND ENERGY WORK AND ENERGY", "WORK AND ENERGY"),
            ("THERMODYNAMICS THERMODYNAMICS", "THERMODYNAMICS"),
            ("FRICTION Friction", "FRICTION"),
            ("PROJECTILE MOTION Projectile Motion", "PROJECTILE MOTION"),
            ("ENERGY Energy", "ENERGY"),
        ] {
            let pages = vec![page(8, vec![region("doc_title", 0.9, raw)])];

            assert_eq!(boundaries(&pages)[0].title, expected, "from {raw:?}");
        }
    }

    /// **Two different names fused in one box are not a doubling**, and the box stands as it arrives —
    /// `00331` rule 5's class, measured at p201 as `MatterSTRUCTURE OF MAT TER`.
    #[test]
    fn two_different_names_in_one_box_are_not_collapsed() {
        let pages = vec![page(201, vec![region("doc_title", 0.9, "MatterSTRUCTURE OF MAT TER")])];

        assert_eq!(boundaries(&pages)[0].title, "MatterSTRUCTURE OF MAT TER");
    }

    /// **The book's own misspelling is not a doubling** — p283 prints `INTERFERENCE` over `terference`, so the
    /// halves do not match and neither is dropped.
    #[test]
    fn a_misspelled_second_half_is_not_a_doubling() {
        let pages = vec![page(283, vec![region("doc_title", 0.9, "INTERFERENCE \nterference")])];

        assert_eq!(boundaries(&pages)[0].title, "INTERFERENCE terference");
    }

    /// **A section name printed once is not a doubling**, so `KEY TERMS` and `REAL-LIFE APPLICATIONS` survive
    /// whole and reach the repetition bar as the names they are.
    #[test]
    fn a_single_name_is_not_collapsed() {
        for raw in ["KEY TERMS", "REAL-LIFE APPLICATIONS", "CONSERVATION LAWS", "DENSITY AND VOLUME"] {
            let pages = vec![page(31, vec![region("doc_title", 0.9, raw)])];

            assert_eq!(boundaries(&pages)[0].title, raw);
        }
    }

    /// **An odd word count is left alone**, so a head of three words is never cut in half.
    #[test]
    fn an_odd_word_count_is_left_whole() {
        let pages = vec![page(156, vec![region("doc_title", 0.9, "MECHANICAL ADVANTAGE AND SIMPLE MACHINES")])];

        assert_eq!(boundaries(&pages)[0].title, "MECHANICAL ADVANTAGE AND SIMPLE MACHINES");
    }

    /// **An empty box is not a boundary**, so a label the model attached to nothing does not open a chapter.
    #[test]
    fn a_label_with_no_text_is_not_a_boundary() {
        let pages = vec![page(4, vec![region("doc_title", 0.9, "   \n  ")])];

        assert!(boundaries(&pages).is_empty());
    }
}