//! The walk every pricer reads — one classification pass and one routing pass over the book's pages.
//!
//! Two commands priced the same book two ways and disagreed. `00261`'s estimate kept the **first** reader
//! that is not the text layer; `00274`'s plan kept **all** of them and added `Verify` over the union. Run over a
//! 70-page, 70-chapter scan the pair returned **21 138.81 s (5 h 52 m)** and **22 538.81 s (6 h 15 m)** — a
//! **6.6 %** gap between two shipped commands. The cause was not rounding: the fact both wanted is **which legs
//! actually work on this book**, and neither owned it.
//!
//! So it is computed once, here. `crates/cli/src/commands/estimate.rs` reports the figure and
//! [`crate::plan`] groups it into phases, and both read this — **one walk, one pricer**.
//!
//! **The walk decides nothing about cost.** It answers *which pages a leg has*; the seconds come from
//! [`crate::rates`]. What an OCR page costs is still open, and `00274`'s finding 2 names why: the
//! distinguishing fact is the **render DPI**, which `PageFacts` does not carry, so choosing between
//! [`crate::rates::Rates::ocr`] and [`crate::rates::Rates::blurred`] is a change to the extraction contract
//! and not to this module. The class is carried on every page anyway, so the pricer can read it when that
//! lands.

use std::collections::BTreeMap;

use extract::engine::map::PageFacts;
use extract::engine::route::{self, PageClass, Reader};

use crate::phase::{shape_of, Shape};

/// One page, with the class the classification gave it — the pair a pricer reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// The page's number in the document.
    pub n: u32,
    /// What the page is, from `route::classify`.
    pub class: PageClass,
}

/// What one book's pages need, decided once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Walk {
    pub pages: u32,
    pub chapters: u32,
    /// The legs this install has. Carried on the walk because the walk *is* this install's run: a pricer
    /// reads it to skip a phase the machine cannot run, rather than pricing a leg that is not there.
    pub available: route::Availability,
    /// Pages per class, in the enum's order — the same fact the estimate reports and the plan groups by.
    pub by_class: BTreeMap<PageClass, u32>,
    /// The pages each leg works on, keyed by the resident shape that leg holds.
    pub by_shape: BTreeMap<Shape, Vec<Page>>,
    /// Pages the rule *named* a reader for and no installed leg takes (`00264`: a missing leg is
    /// reported, not guessed at).
    pub unrouted: Vec<u32>,
    /// Every page any leg touched, in order — the set `Kind::Verify` reads back (`00290`).
    pub worked: Vec<u32>,
}

impl Walk {
    /// The pages one leg works on, empty when the book gives it nothing.
    pub fn pages_for(&self, shape: Shape) -> &[Page] {
        self.by_shape.get(&shape).map_or(&[][..], Vec::as_slice)
    }

    /// The page numbers one leg works on.
    pub fn numbers_for(&self, shape: Shape) -> Vec<u32> {
        self.pages_for(shape).iter().map(|page| page.n).collect()
    }
}

/// Walk one book: classify every page, then ask the routing rule which legs take it.
///
/// `available` decides which legs exist, so the walk is of *this* install's run and not of an ideal one —
/// the pages an absent leg would have taken are named in [`Walk::unrouted`] rather than dropped.
pub fn walk(pages: &[PageFacts], chapters: u32, available: &route::Availability) -> Walk {
    let mut by_shape: BTreeMap<Shape, Vec<Page>> = BTreeMap::new();
    let mut by_class: BTreeMap<PageClass, u32> = BTreeMap::new();
    let mut unrouted: Vec<u32> = Vec::new();

    for page in pages {
        let class = route::classify(page);
        *by_class.entry(class).or_insert(0) += 1;

        // The legs that would actually do the work. The text layer is a phase that costs nothing, so a
        // page routed only to it is classified and that is all it gets.
        let worked: Vec<Shape> = route::route(class, available)
            .iter()
            .copied()
            .filter(|reader| *reader != Reader::TextLayer)
            .map(shape_of)
            .collect();

        // **A page the text layer answers is not unrouted — it is clean.** Unrouted means the rule *named*
        // a reader and no installed leg takes it, which is the case `route.rs` tests as
        // `a_non_latin_page_has_no_floor_to_fall_back_to`. Counting the clean pages as unrouted made an
        // 830-page text book report 843 of them (`00274`, measured over the library).
        if worked.is_empty() && !matches!(class, PageClass::CleanText | PageClass::ThinText) {
            unrouted.push(page.n);
        }
        for shape in worked {
            by_shape.entry(shape).or_default().push(Page { n: page.n, class });
        }
    }

    // Computed before `by_shape` is moved into the walk, so the two cannot be built from different sets.
    let worked = union(&by_shape);

    Walk {
        pages: pages.len() as u32,
        chapters,
        available: available.clone(),
        by_class,
        by_shape,
        unrouted,
        worked,
    }
}

/// The distinct pages every leg touched, in order — the set [`crate::phase::Kind::Verify`] reads back.
///
/// It is a union and not one bucket: `00255` measured a page where OCR and vision tie, so a hard Latin page
/// is routed to both and is complexly processed twice over.
fn union(by_shape: &BTreeMap<Shape, Vec<Page>>) -> Vec<u32> {
    let mut seen: Vec<u32> = Vec::new();
    for shape in [Shape::Ocr, Shape::Structure, Shape::Vision] {
        for page in by_shape.get(&shape).into_iter().flatten() {
            if !seen.contains(&page.n) {
                seen.push(page.n);
            }
        }
    }
    seen.sort_unstable();
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str, images: usize) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr: false, label: None, images, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    fn all_available() -> route::Availability {
        route::Availability { ocr: true, vision: true, structure: true }
    }

    fn text_book(pages: u32) -> Vec<PageFacts> {
        (1..=pages).map(|n| page(n, &"a".repeat(500), 0)).collect()
    }

    #[test]
    fn a_clean_book_runs_no_leg_at_all() {
        let walked = walk(&text_book(844), 66, &all_available());
        assert_eq!(walked.pages, 844);
        assert_eq!(walked.by_class.get(&PageClass::CleanText), Some(&844));
        assert!(walked.pages_for(Shape::Ocr).is_empty());
        assert!(walked.worked.is_empty(), "the reading of a text book runs no leg");
    }

    #[test]
    fn an_image_only_page_is_worked_by_both_legs() {
        // `route` sends an image-only page to [Ocr, Vision] (`00255`), so one page is in two buckets and
        // in one verify pass — which is why `worked` is a union and not a sum.
        let walked = walk(&[page(1, " ", 4)], 1, &all_available());
        assert_eq!(walked.numbers_for(Shape::Ocr), vec![1]);
        assert_eq!(walked.numbers_for(Shape::Vision), vec![1]);
        assert_eq!(walked.worked, vec![1]);
    }

    #[test]
    fn a_page_the_text_layer_answers_is_not_unrouted() {
        let walked = walk(&text_book(843), 0, &route::Availability::default());
        assert!(walked.unrouted.is_empty(), "the clean pages have a reader: {:?}", walked.unrouted);
    }

    #[test]
    fn a_machine_with_no_vision_leg_reports_the_pages_it_cannot_read() {
        let pages = [page(1, &"التفسير الميسر".repeat(3), 0)];
        let without = walk(&pages, 1, &route::Availability { ocr: true, ..Default::default() });
        let with = walk(&pages, 1, &all_available());
        assert_eq!(without.unrouted, vec![1], "the Arabic page has no reader on this install");
        assert!(with.unrouted.is_empty());
    }

    #[test]
    fn the_walk_carries_the_class_a_pricer_reads() {
        // The pricer cannot choose an OCR rate today, because `PageFacts` carries no geometry — but the
        // class travels with the page, so the choice is a read and not a re-derivation when it lands.
        let available = route::Availability { ocr: true, ..Default::default() };
        let walked = walk(&[page(1, &"\u{fffd}".repeat(4), 0)], 1, &available);
        assert_eq!(walked.pages_for(Shape::Ocr).first().map(|page| page.class), Some(PageClass::Garbled));
    }
}