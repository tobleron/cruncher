//! Which pages a figure leg runs on (task `00279`, step 3).
//!
//! The reader's rule: the document-understanding model reads the pages that **contain images or
//! captions**, *"including the cover page … regardless of whether it has images"*. So the set is three
//! signals unioned, and the cover is in it unconditionally.
//!
//! This is a **selection**, not a classification. [`super::route::classify`] decides which *reader* takes a
//! page and what the pipeline trusts; this decides which pages a model is *sent* to. The two are kept apart
//! because they answer different questions and the second one is a cost: every page in the set is a model
//! call, so the size of the set is the figure a hardware budget has to carry (`00281`).
//!
//! Measured over the stress library, the two signals are not the same pages and neither is rare:
//!
//! | Book | Pages | Pages the pipeline OCR'd | Caption-bearing chunks |
//! |---|---|---|---|
//! | *التفسير الميسر* | 644 | 624 | 0 of 600 |
//! | *Quran Al-Muyasar* | 609 | 608 | 0 of 99 |
//! | *Netter Atlas of Human Anatomy* | 3 338 | 73 | **28 of 184** |
//! | *Spinoza, Practical Philosophy* | 70 | 70 | 0 of 70 |
//! | *Sacred Geometry* | 18 | 2 | 0 of 15 |
//! | *A Selection of Poetry by Rumi* | 33 | 0 | 0 of 19 |
//! | *Science of Everyday Things* | 365 | 0 | 1 of 361 |
//! | *The Complete Works of Osho* | 39 883 | 0 | 4 of 25 |
//!
//! So the picture signal puts **624 pages** of one book and **608** of another in the set, and the caption
//! signal adds pages on an atlas and a collected works where the picture signal adds almost none. A single
//! signal would miss the atlas; both are needed, and the cover is the third.
//!
//! **The caption pattern is the marker the chunks actually carry**, taken from the library rather than
//! invented: `Figure 3`, `Fig. 12`, `Plate II`, `Table 4`, `Chart 2`, `Diagram 5`, `Photo 1`, `Exhibit A` at
//! the start of a line. `route.rs` records why captions matter at all — Tesseract *"merges the three figure
//! captions of Sacred Geometry into one line, so a caption stops belonging to its panel"* — and that book
//! carries none of these markers, which is the limit of the pattern: a caption that is not labelled this way
//! is not detected.

use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

use super::map::PageFacts;

/// The cover. In the set whether or not the page carries anything.
pub const COVER_PAGE: u32 = 1;

/// A caption marker at the start of a line: the word a figure is labelled with, then its number.
/// Roman numerals are included because *Plate II* and *Figure III* are how plates and front-matter
/// figures are labelled. Case-insensitive, because the library carries both *Figure 14* and *figure 3*.
///
/// The word must be followed by a number, which is what keeps prose out of the set: *"The table of
/// contents"* and *"figure and ground"* match no marker, because `of` and `and` are not numerals.
const CAPTION_PATTERN: &str =
    r"(?im)^\s*(?:figure|fig\.?|plate|table|chart|diagram|photo|exhibit)\s+[0-9IVX]+\b";

fn caption_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(CAPTION_PATTERN).expect("the caption pattern compiles")
    })
}

/// Whether one page's text carries a caption marker.
pub fn captioned(page: &PageFacts) -> bool {
    caption_pattern().is_match(&page.text)
}

/// The caption line a page's text carries, if the book labels a figure. `00287` step 6.
///
/// The same marker as [`captioned`], and the **line** comes back rather than a boolean, because step 6 asks
/// for the caption to travel with the picture: *"Figure 2  Front Cover of The Devil's Camera: Menace of a
/// Film-ridden World (London: Epworth Press, 1932)"* and *"Table 2.12"* are the two `00286` step 2 looked
/// at, and both are whole lines. The first labelled line wins, and the limit recorded above stands — a
/// caption the book does not label with a marker is not detected.
pub fn caption_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| caption_pattern().is_match(line))
        .map(|line| line.to_string())
}

/// Whether a page carries a picture object. The same signal `route::classify` reads as `page.images`.
pub fn pictured(page: &PageFacts) -> bool {
    page.images > 0
}

/// The 1-based physical pages the figure leg runs on, sorted and without duplicates: every pictured
/// page, every captioned page, and the cover.
///
/// The cover is a **clause of the selection**, not an entry added after it — the reader's rule is that page 1
/// is processed *"regardless of whether it has images"*, so it qualifies on its own number and nothing else.
/// An empty document therefore yields nothing: there is no cover to send, and the caller decides what an
/// empty result means rather than this function inventing a page.
pub fn pages(facts: &[PageFacts]) -> Vec<u32> {
    let selected: BTreeSet<u32> = facts
        .iter()
        .filter(|page| pictured(page) || captioned(page) || page.n == COVER_PAGE)
        .map(|page| page.n)
        .collect();
    selected.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str, images: usize) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr: false, label: None, images, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    #[test]
    fn the_cover_is_in_the_set_on_a_book_with_no_pictures_at_all() {
        let facts = vec![page(1, "Title page", 0), page(2, "body", 0), page(3, "body", 0)];
        assert_eq!(pages(&facts), vec![1], "nothing else qualifies, and the cover is unconditional");
    }

    #[test]
    fn a_cover_that_is_already_pictured_is_not_listed_twice() {
        let facts = vec![page(1, "Cover art", 3)];
        assert_eq!(pages(&facts), vec![1]);
    }

    #[test]
    fn a_picture_on_any_page_puts_it_in_the_set() {
        let facts = vec![page(1, "Title", 0), page(2, "a diagram", 1), page(3, "text", 0)];
        assert_eq!(pages(&facts), vec![1, 2]);
    }

    #[test]
    fn a_caption_with_no_picture_object_still_reaches_the_model() {
        // The atlas case: a labelled figure whose picture object is on the facing page, or is an inline
        // drawing the object count does not see.
        let facts = vec![
            page(1, "Title", 0),
            page(2, "Figure 14. The femoral triangle and its contents", 0),
            page(3, "body text", 0),
        ];
        assert_eq!(pages(&facts), vec![1, 2]);
    }

    #[test]
    fn the_caption_comes_back_as_the_whole_line_and_not_as_a_marker() {
        // `00286` step 2's two pages, read off the library.
        assert_eq!(
            caption_line("Body text continues.\nFigure 2  Front Cover of The Devil's Camera: Menace of a Film-ridden World (London: Epworth Press, 1932)\nMore body."),
            Some("Figure 2  Front Cover of The Devil's Camera: Menace of a Film-ridden World (London: Epworth Press, 1932)".to_string())
        );
        assert_eq!(caption_line("Table 2.12"), Some("Table 2.12".to_string()));
    }

    #[test]
    fn a_page_with_no_labelled_figure_carries_no_caption() {
        assert_eq!(caption_line("The table of contents lists every chapter"), None, "prose mentions are not captions");
        assert_eq!(caption_line(""), None);
    }

    #[test]
    fn the_first_labelled_line_wins_when_a_page_carries_two() {
        assert_eq!(caption_line("Fig. 3 — The ventricles\nTable 4 — The atria"), Some("Fig. 3 — The ventricles".to_string()));
    }

    #[test]
    fn a_roman_numbered_plate_is_a_caption() {
        let facts = vec![page(1, "Title", 0), page(2, "Plate II — The ventricles", 0)];
        assert_eq!(pages(&facts), vec![1, 2]);
    }

    #[test]
    fn a_word_that_is_not_a_marker_does_not_qualify_a_page() {
        let facts = vec![
            page(1, "Title", 0),
            page(2, "The table of contents lists every chapter", 0),
            page(3, "figure and ground are the same shape", 0),
        ];
        assert_eq!(pages(&facts), vec![1], "prose mentions are not captions");
    }

    #[test]
    fn the_result_is_sorted_and_free_of_duplicates() {
        let facts = vec![
            page(5, "Figure 3", 0),
            page(2, "a plate", 4),
            page(5, "Figure 3 again", 0),
            page(1, "Cover", 0),
        ];
        assert_eq!(pages(&facts), vec![1, 2, 5]);
    }

    #[test]
    fn an_empty_document_yields_nothing_rather_than_an_invented_cover() {
        // The cover is a clause of the selection, so a document with no pages has no cover to send. The
        // caller decides what an empty result means; this function does not invent a page for it.
        assert!(pages(&[]).is_empty());
    }
}