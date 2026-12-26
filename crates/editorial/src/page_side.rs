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
//! (one run per line, each with `bold`, `italic` and `raised`), `indents`, and `regions`, whose labels are the layout
//! model's own; the plates come from a second pass over the same source. **Twelve elements have an answer and eight
//! have none** — [`ANSWERED`] and [`UNANSWERED`] — because the contract carries no mark for the second eight and the
//! model labels no region for them, and an absence of one of those is not evidence of a defect either way, which is
//! the honest reading and is reported as such rather than left out.

use std::collections::BTreeMap;

use extract::PageText;
use extract::engine::plates::Plate;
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
/// oversight: `underline` and `line_through` have **no annotation** on the page — measured over **572** pages,
/// **0** annotation marks (`00382`), and `crates/extract/examples/decoration.rs` reads the science book's **365**
/// pages at **0** of every kind — and `bullets`, `numbered_points` and `links` have no label in the layout model's
/// set.
///
/// **The page prints the underline anyway, and that is not the same fact** (measured 2026-12-23, the reader's own
/// vision on the crop of page 19). The page underlines `CONCEPT`, `HOW IT WORKS`, `The Birth of Physics in Greece`
/// and `The Place of Physics in the Sciences` — as **drawn rules**, which is the third case
/// [`crate`] names and the one no annotation count sees. So the mark is on the page and absent from the data, and
/// the earlier wording — *"the pages print neither"* — read the absence of an annotation as an absence of the thing.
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
/// **The picture labels are not here**, and the reason is task `00391`: `image`, `header_image` and `footer_image`
/// name a box on the page, not a picture the chapter can carry, and `images` is read off the plates instead.
const LABEL_ELEMENTS: &[(&str, &str)] = &[
    ("doc_title", "titles"),
    ("paragraph_title", "sub_titles"),
    ("figure_title", "captions"),
    ("display_formula", "mathematics"),
    ("inline_formula", "mathematics"),
];

/// **The layout labels that answer one element** (`00397`, step 2), so a report reads the classifier's own score off
/// the regions the model actually returned for that element and not off a second list of labels.
///
/// **`headings` is answered by both title labels** and is listed for both, for the reason `check::ELEMENTS` gives: the
/// reader names all three and `headings` is their union, so reading one label alone would report a half-covered
/// element. Every other element takes the labels naming it, and an element no label names takes none — which is what
/// Gate A reads.
#[must_use]
pub fn labels_for(element: &str) -> Vec<&'static str> {
    let mut labels: Vec<&'static str> =
        LABEL_ELEMENTS.iter().filter(|(_, name)| *name == element).map(|(label, _)| *label).collect();

    if element == "headings" {
        labels.extend(
            LABEL_ELEMENTS
                .iter()
                .filter(|(_, name)| matches!(*name, "titles" | "sub_titles"))
                .map(|(label, _)| *label),
        );
    }

    labels
}

/// **One book's pages, read per page**, so a chapter can ask for its own range and not for the book's.
#[derive(Debug, Clone, Default)]
pub struct PageSide {
    per_page: Vec<BTreeMap<&'static str, Reading>>,
}

/// **Read a book's pages**, one entry per page. The plates are the set the pipeline writes, so the check asks for
/// the same picture the chapter can carry and not a second kind of it (task `00391`).
#[must_use]
pub fn read(pages: &[PageText], plates: &[Plate]) -> PageSide {
    let travelling = travelling_by_page(plates);
    PageSide { per_page: pages.iter().map(|page| page_reading(page, &travelling)).collect() }
}

/// **The pictures the pipeline writes, counted per page** — `Plate::travels()`, the same predicate
/// `crates/cli` archives under and `crates/chunk` cites by.
///
/// **Why the reading moved off the page's own counts** (task `00391`, the reader, 2026-12-22): the page carries an
/// image *object* per embedded picture and the layout model labels a picture *region*, and neither is the picture a
/// chapter can carry. Measured on *Encyclopedia Britannica*, 100 pages: **220** objects and **46** picture regions
/// against **0** marks written, because every object is a whole-page scan — `Kind::PageScan` at a coverage of
/// **0.80** or above. So the check asked for a picture on every scanned page and reported the chapter's silence as a
/// loss, which is the fact the reader ruled on 2026-12-18: the page's own design is not included.
fn travelling_by_page(plates: &[Plate]) -> BTreeMap<u32, usize> {
    let mut counts: BTreeMap<u32, usize> = BTreeMap::new();

    for plate in plates.iter().filter(|plate| plate.travels()) {
        *counts.entry(plate.page).or_default() += 1;
    }

    counts
}

fn page_reading(page: &PageText, travelling: &BTreeMap<u32, usize>) -> BTreeMap<&'static str, Reading> {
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

    for region in &page.regions {
        let Some((_, element)) = LABEL_ELEMENTS.iter().find(|(label, _)| *label == region.label) else {
            continue;
        };
        match *element {
            "titles" => titles += 1,
            "sub_titles" => sub_titles += 1,
            "captions" => captions += 1,
            _ => mathematics += 1,
        }
    }

    take(&mut readings, "titles", titles > 0, titles);
    take(&mut readings, "sub_titles", sub_titles > 0, sub_titles);
    take(&mut readings, "headings", titles + sub_titles > 0, titles + sub_titles);
    take(&mut readings, "captions", captions > 0, captions);
    take(&mut readings, "mathematics", mathematics > 0, mathematics);

    // **The pictures are the plates the pipeline writes and no other reading of them** (task `00391`). The page
    // carries an image object per embedded picture and the model labels a picture region, and neither is a picture a
    // chapter can carry — measured on *Encyclopedia Britannica*, **220** objects and **46** regions over **100** pages
    // against **0** marks written, every object being a whole-page scan. So the older reading asked for a picture on
    // every scanned page and reported the chapter's silence as a loss.
    let pictures = travelling.get(&page.n).copied().unwrap_or(0);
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

/// **One plate built for a test** — the page it sits on and the class the pipeline reads it as.
#[cfg(test)]
pub fn plate(page: u32, kind: extract::engine::plates::Kind) -> Plate {
    Plate {
        page,
        index: 0,
        width: 400,
        height: 600,
        dpi: 300.0,
        coverage: None,
        kind,
        fingerprint: extract::engine::plates::BLANK,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::fixture as page;
    use extract::engine::plates::Kind;

    #[test]
    fn a_page_carrying_bold_reads_it_and_a_page_that_does_not_does_not() {
        let side = read(
            &[page(&[("heavy", true, false)], 0, 0, &[]), page(&[("plain", false, false)], 0, 0, &[])],
            &[],
        );

        assert!(side.carries(1, 1, "bold"), "the first page prints bold");
        assert!(!side.carries(2, 2, "bold"), "the second does not");
        assert!(side.carries(1, 2, "bold"), "the range covers the page that does");
    }

    /// **The reason the reading is per page and not per book**: *Who Really Rules the World* carries bold on **91 of
    /// 107** pages, so a book-wide answer would call every chapter of it defective, and Rumi carries it on **6 of
    /// 33** and a book-wide answer would call every chapter of it clean.
    #[test]
    fn a_book_wide_answer_would_be_wrong_on_both_books() {
        let side = read(
            &[page(&[("heavy", true, false)], 0, 0, &[]), page(&[("plain", false, false)], 0, 0, &[])],
            &[],
        );

        assert_eq!(side.over(1, 2).get("bold").map(|reading| reading.pages), Some(1), "one of two pages");
        assert_eq!(side.over(1, 2).get("bold").map(|reading| reading.marks), Some(1));
    }

    #[test]
    fn the_layout_labels_answer_the_elements_the_text_layer_does_not() {
        let side = read(&[page(&[], 0, 0, &["doc_title", "paragraph_title", "figure_title", "display_formula"])], &[]);

        for element in ["titles", "sub_titles", "captions", "mathematics", "headings"] {
            assert!(side.carries(1, 1, element), "{element} is answered by the page's own labels");
        }
    }

    /// **The pictures are the plates that travel and no other reading of them** (task `00391`, the reader,
    /// 2026-12-22). *Encyclopedia Britannica* carries **220** image objects and **46** picture regions over **100**
    /// pages and the pipeline writes **0** marks, because every object is a whole-page scan — so the older reading
    /// asked for a picture on every scanned page and reported the chapter's silence as a loss.
    #[test]
    fn a_whole_page_scan_is_not_a_picture_the_chapter_can_carry() {
        let scanned = read(&[page(&[], 2, 0, &["image", "header_image"])], &[plate(1, Kind::PageScan)]);
        let drawn = read(&[page(&[], 2, 0, &["image", "header_image"])], &[plate(1, Kind::Figure)]);

        assert!(!scanned.carries(1, 1, "images"), "a scanned page carries no picture the chapter can take");
        assert!(drawn.carries(1, 1, "images"), "a figure travels into the archive");
        assert_eq!(drawn.over(1, 1).get("images").map(|reading| reading.marks), Some(1));
    }

    #[test]
    fn a_range_that_names_no_page_reads_as_nothing_carried() {
        let side = read(&[page(&[("heavy", true, false)], 0, 0, &[])], &[]);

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

        let side = read(&[page], &[]);

        assert!(side.carries(1, 1, "symbols"), "the em dash is on the list the check reads");
        assert!(side.carries(1, 1, "capitals"), "the page sets a line in capitals");
        assert_eq!(side.over(1, 1).get("symbols").map(|reading| reading.marks), Some(1));
    }

    /// **The labels an element is answered by** (`00397`, step 2), read off the same table the page reading uses, so a
    /// report and a page verdict cannot disagree about which region answers which element.
    #[test]
    fn the_labels_an_element_is_answered_by() {
        assert_eq!(labels_for("titles"), vec!["doc_title"]);
        assert_eq!(labels_for("captions"), vec!["figure_title"]);
        assert_eq!(labels_for("mathematics"), vec!["display_formula", "inline_formula"]);
        assert_eq!(labels_for("headings"), vec!["doc_title", "paragraph_title"], "the union of the two title labels");
        assert!(labels_for("bold").is_empty(), "the contract carries no mark for it, so no label answers it");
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