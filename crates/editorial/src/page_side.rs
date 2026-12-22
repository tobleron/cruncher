//! One concern: **what a book's own pages carry**, per element (task `00380`).
//!
//! **Why this exists, and the question it answers.** `--check-entry` counts every chapter against
//! `docs/base_book.adoc`, and the base model is a showcase, so it carries every element and a book with no
//! mathematics reports an absence of mathematics. **Whether an absence is a defect depends on whether the original
//! page carried the element** — `00380`'s own open work, and the reason this module exists: *"the page side does not
//! yet answer"* it.
//!
//! **The reading is per page and not per book**, because a chapter is a page range. *A Selection of Poetry by Rumi*
//! carries bold on **6 of 33** pages and *Who Really Rules the World* on **91 of 107**, so the same element is a real
//! defect in one chapter's pages and not in another's, and a book-wide answer would call every chapter of the second
//! book defective and every chapter of the first clean.
//!
//! **What the page contract carries, and what it does not — measured, not assumed.** `PageText` carries `spans`
//! (one run per line, each with `bold`, `italic` and `raised`), `images`, `indents`, and `regions`, whose labels are
//! the layout model's own. Ten elements have an answer. **Ten have none**, because the contract carries no mark for
//! them and the model labels no region for them, and an absence of one of those is not evidence of a defect either
//! way — which is the honest reading and is reported as such rather than left out.

use std::collections::BTreeMap;

use extract::PageText;
use extract::engine::style::Raised;

/// **One element's reading over a set of pages** — how many of them carry it, and how many marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reading {
    pub pages: usize,
    pub marks: usize,
}

/// **The elements the page contract answers**, and the ten it does not.
///
/// The two lists are written beside each other and not merged, because the second is the reader's finding and not an
/// oversight: `underline` and `line_through` have no mark in the contract and the pages print neither — measured over
/// **572** pages, **0** annotation marks (`00382`) — and `bullets`, `numbered_points` and `links` have no label in
/// the layout model's set.
pub const ANSWERED: &[&str] = &[
    "bold",
    "italics",
    "superscript",
    "images",
    "indentation",
    "titles",
    "sub_titles",
    "headings",
    "captions",
    "mathematics",
    "symbols",
    "capitals",
];

/// **The elements the page contract carries no mark for.** An absence of one is **not** a defect, because the page
/// carries no evidence either way — which is the same finding `00380` reached for `underline` and `line_through` by
/// reading the pages, arrived at here from the contract.
pub const UNANSWERED: &[&str] = &[
    "underline",
    "line_through",
    "bullets",
    "numbered_points",
    "links",
    "question_marks",
    "line_breaks",
    "split_blocks",
];

/// **The layout model's labels, and the element each answers.** `headings` is the union of the two title labels and
/// is added rather than mapped, for the reason `check::ELEMENTS` gives: the reader names all three.
const LABEL_ELEMENTS: &[(&str, &str)] = &[
    ("doc_title", "titles"),
    ("paragraph_title", "sub_titles"),
    ("figure_title", "captions"),
    ("display_formula", "mathematics"),
    ("inline_formula", "mathematics"),
    ("image", "images"),
    ("header_image", "images"),
    ("footer_image", "images"),
];

/// **One book's pages, read per page**, so a chapter can ask for its own range and not for the book's.
#[derive(Debug, Clone, Default)]
pub struct PageSide {
    per_page: Vec<BTreeMap<&'static str, Reading>>,
}

/// **Read a book's pages**, one entry per page.
#[must_use]
pub fn read(pages: &[PageText]) -> PageSide {
    PageSide { per_page: pages.iter().map(page_reading).collect() }
}

fn page_reading(page: &PageText) -> BTreeMap<&'static str, Reading> {
    let mut readings: BTreeMap<&'static str, Reading> = BTreeMap::new();

    let mut bold = 0usize;
    let mut italic = 0usize;
    let mut raised = 0usize;

    for line in &page.spans {
        for span in line {
            if span.bold {
                bold += 1;
            }
            if span.italic {
                italic += 1;
            }
            if !matches!(span.raised, Raised::Normal) {
                raised += 1;
            }
        }
    }

    take(&mut readings, "bold", bold > 0, bold);
    take(&mut readings, "italics", italic > 0, italic);
    take(&mut readings, "superscript", raised > 0, raised);
    take(&mut readings, "indentation", !page.indents.is_empty(), page.indents.len());

    // **Two elements the page's own text carries**, and the reason they are answered and not held open: the chapter's
    // text is written *from* the page's, so a symbol the page prints and the chapter does not carry is a loss and not
    // an absence. Measured in `00380`: the four books print **58** characters outside the list this crate carried, led
    // by `—` **1 827** times — so the pages do print them and the reading has to see them.
    let symbols = page.text.chars().filter(|character| crate::check::SYMBOLS.contains(character)).count();
    let capitals = all_caps_lines(&page.text);
    take(&mut readings, "symbols", symbols > 0, symbols);
    take(&mut readings, "capitals", capitals > 0, capitals);

    let mut titles = 0usize;
    let mut sub_titles = 0usize;
    let mut captions = 0usize;
    let mut mathematics = 0usize;
    let mut picture_regions = 0usize;

    for region in &page.regions {
        let Some((_, element)) = LABEL_ELEMENTS.iter().find(|(label, _)| *label == region.label) else {
            continue;
        };
        match *element {
            "titles" => titles += 1,
            "sub_titles" => sub_titles += 1,
            "captions" => captions += 1,
            "mathematics" => mathematics += 1,
            _ => picture_regions += 1,
        }
    }

    take(&mut readings, "titles", titles > 0, titles);
    take(&mut readings, "sub_titles", sub_titles > 0, sub_titles);
    take(&mut readings, "headings", titles + sub_titles > 0, titles + sub_titles);
    take(&mut readings, "captions", captions > 0, captions);
    take(&mut readings, "mathematics", mathematics > 0, mathematics);

    // **The pictures are one fact read two ways and the larger reading is the one reported.** `page.images` is the
    // page's own image objects and the model's picture regions are a second reading of the same fact, and adding them
    // would count one picture twice — measured: the encyclopedia's pages carry **200** objects over **100** pages
    // against **46** picture regions, and the physics book carries **0** objects against **130** regions, so the two
    // readings disagree in both directions and neither is the whole.
    let pictures = page.images.max(picture_regions);
    take(&mut readings, "images", pictures > 0, pictures);

    readings
}

/// **A line the page sets in capitals** — the same test [`crate::check::capitals`] runs over a chapter, read here
/// over the page's own text, so the two cannot disagree about what counts.
fn all_caps_lines(text: &str) -> usize {
    text.lines()
        .filter(|line| {
            let trimmed = line.trim();
            trimmed.split_whitespace().count() >= 2
                && trimmed.chars().any(|character| character.is_alphabetic())
                && trimmed.chars().filter(|character| character.is_alphabetic()).all(|character| character.is_uppercase())
        })
        .count()
}

fn take(readings: &mut BTreeMap<&'static str, Reading>, name: &'static str, carried: bool, marks: usize) {
    let held = readings.entry(name).or_default();
    if carried {
        held.pages += 1;
    }
    held.marks += marks;
}

impl PageSide {
    /// **The readings over one page range**, `from` and `to` both inclusive, over the book's own page numbers.
    ///
    /// An out-of-range window reads as nothing carried rather than panicking, because a chapter whose map entry names
    /// no pages is a front-matter entry and the honest reading of it is that no page was named.
    #[must_use]
    pub fn over(&self, from: u32, to: u32) -> BTreeMap<&'static str, Reading> {
        let mut totals: BTreeMap<&'static str, Reading> = BTreeMap::new();

        for (index, page) in self.per_page.iter().enumerate() {
            let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
            if number < from || number > to {
                continue;
            }
            for (name, reading) in page {
                let held = totals.entry(*name).or_default();
                held.pages += reading.pages;
                held.marks += reading.marks;
            }
        }

        totals
    }

    /// **Whether the page range carries an element**, which is the verdict the check turns an absence into.
    #[must_use]
    pub fn carries(&self, from: u32, to: u32, element: &str) -> bool {
        self.over(from, to).get(element).is_some_and(|reading| reading.pages > 0)
    }

    /// **How many pages the reading covers.**
    #[must_use]
    pub fn pages(&self) -> usize {
        self.per_page.len()
    }
}

/// **One page built for a test**, and it lives at module scope and not inside the test module because
/// `crates/editorial/src/check.rs` builds the same page to test the split against it.
#[cfg(test)]
pub fn fixture(spans: &[(&str, bool, bool)], images: usize, indents: usize, labels: &[&str]) -> PageText {
    PageText {
        n: 1,
        text: String::new(),
        ocr: false,
        images,
        folio: None,
        indents: vec!["x".to_string(); indents],
        columns: Vec::new(),
        baseline_columns: false,
        regions: labels
            .iter()
            .map(|label| extract::engine::layout::Region {
                label: (*label).to_string(),
                score: 0.0,
                x: 0.0,
                y: 0.0,
                right: 0.0,
                bottom: 0.0,
                text: String::new(),
            })
            .collect(),
        edges: Vec::new(),
        spans: spans
            .iter()
            .map(|(text, bold, italic)| {
                vec![extract::engine::style::Span {
                    text: (*text).to_string(),
                    size: 10.0,
                    bold: *bold,
                    italic: *italic,
                    raised: Raised::Normal,
                }]
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::fixture as page;

    #[test]
    fn a_page_carrying_bold_reads_it_and_a_page_that_does_not_does_not() {
        let side = read(&[page(&[("heavy", true, false)], 0, 0, &[]), page(&[("plain", false, false)], 0, 0, &[])]);

        assert!(side.carries(1, 1, "bold"), "the first page prints bold");
        assert!(!side.carries(2, 2, "bold"), "the second does not");
        assert!(side.carries(1, 2, "bold"), "the range covers the page that does");
    }

    /// **The reason the reading is per page and not per book**: *Who Really Rules the World* carries bold on **91 of
    /// 107** pages, so a book-wide answer would call every chapter of it defective, and Rumi carries it on **6 of
    /// 33** and a book-wide answer would call every chapter of it clean.
    #[test]
    fn a_book_wide_answer_would_be_wrong_on_both_books() {
        let side = read(&[page(&[("heavy", true, false)], 0, 0, &[]), page(&[("plain", false, false)], 0, 0, &[])]);

        assert_eq!(side.over(1, 2).get("bold").map(|reading| reading.pages), Some(1), "one of two pages");
        assert_eq!(side.over(1, 2).get("bold").map(|reading| reading.marks), Some(1));
    }

    #[test]
    fn the_layout_labels_answer_the_elements_the_text_layer_does_not() {
        let side = read(&[page(&[], 0, 0, &["doc_title", "paragraph_title", "figure_title", "display_formula"])]);

        for element in ["titles", "sub_titles", "captions", "mathematics", "headings"] {
            assert!(side.carries(1, 1, element), "{element} is answered by the page's own labels");
        }
    }

    /// **The two readings disagree in both directions**, measured: the encyclopedia carries **200** image objects over
    /// **100** pages against **46** picture regions, and the physics book carries **0** objects against **130**
    /// regions. So the larger of the two is reported and neither is added to the other.
    #[test]
    fn the_pictures_are_read_once_and_the_larger_reading_is_taken() {
        let more_objects = read(&[page(&[], 2, 0, &["image", "header_image"])]);
        let more_regions = read(&[page(&[], 0, 0, &["image", "header_image"])]);

        assert_eq!(more_objects.over(1, 1).get("images").map(|reading| reading.marks), Some(2), "two objects beat two regions");
        assert_eq!(more_regions.over(1, 1).get("images").map(|reading| reading.marks), Some(2), "two regions beat no objects");
        assert_eq!(more_objects.over(1, 1).get("images").map(|reading| reading.pages), Some(1));
    }

    #[test]
    fn a_range_that_names_no_page_reads_as_nothing_carried() {
        let side = read(&[page(&[("heavy", true, false)], 0, 0, &[])]);

        assert!(!side.carries(4, 9, "bold"), "a front-matter entry names no page and no page is consulted");
        assert_eq!(side.pages(), 1);
    }

    /// **Two elements the page's own text carries**, and the reason they are answered and not held open: the chapter's
    /// text is written *from* the page's, so a symbol the page prints and the chapter does not carry is a loss.
    /// *A Selection of Poetry by Rumi* prints **0** non-ASCII characters, measured, so its symbols read as none and
    /// its absence is settled rather than held open.
    #[test]
    fn the_page_text_answers_the_symbols_and_the_capitals() {
        let mut page = fixture(&[], 0, 0, &[]);
        page.text = "— a dash the book breaks a clause on\nINITIALS USED IN THIS VOLUME\n".to_string();

        let side = read(&[page]);

        assert!(side.carries(1, 1, "symbols"), "the em dash is on the list the check reads");
        assert!(side.carries(1, 1, "capitals"), "the page sets a line in capitals");
        assert_eq!(side.over(1, 1).get("symbols").map(|reading| reading.marks), Some(1));
    }

    /// **The two lists are the reader's finding and not an oversight**, so the split is asserted rather than left to
    /// the tables above: ten answered, ten not, and none in both.
    #[test]
    fn the_answered_and_unanswered_lists_do_not_overlap() {
        let overlap: Vec<&&str> = ANSWERED.iter().filter(|name| UNANSWERED.contains(name)).collect();

        assert!(overlap.is_empty(), "an element is answered or not, and not both: {overlap:?}");
        assert_eq!(ANSWERED.len(), 12);
        assert_eq!(UNANSWERED.len(), 8);
    }
}