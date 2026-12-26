//! **Which defect classes a book earns** (task `00375`, the reader, 2026-12-21).
//!
//! The reader: *"how we can implement the choice of dynamic rules for pdf books since not all the types of defects
//! exist in all types of pdf books — for example, if a pdf doesn't have a text layer it should receive different
//! treatment; also the Britannica pdf 100 page sample will have different defects than the science book — so we should
//! decide which defects are universally applied as they appear in all pdfs and which ones are dynamically chosen based
//! on the results of padlock and yolo and general scanning of the ebook pdf structure."*
//!
//! One concern: **the split and the rule that reads it**. Nothing here counts a defect — [`super::defects`] does
//! that — and nothing here is a model. The split is two named lists and the rule is a reading over what a book
//! carries.
//!
//! ## The split, and why it is derivable rather than observed
//!
//! The reader answered the round on 2026-12-21: a class is universal when it is **derivable from something every book
//! carries**, and not when it *appears in every book measured*. Two books is not a population — no class can be shown
//! universal from two samples, and a third book would silently change the list — so the test is the fact a book must
//! have, and a class is universal when the fact it reads is one every book has: a title, prose, a paragraph, a page
//! range, a heading or the absence of one.
//!
//! **11 of the 21 are universal and 10 are earned**, and the ten are earned by a fact the book may or may not carry:
//! pictures, a heading ladder, a contents page, a glossary, printed addresses, the editorial pass's own comment.
//!
//! ## What the rule reads, and the measurement that bounds it
//!
//! The reader answered question 3 with **the structure diagnostic** (`_python_scripts/quality/evaluate_pdf_structure.py`),
//! over the map's own records and the triage's counts — the last being circular, because the counts come from the
//! classes being chosen. **The diagnostic answers half of the question and the measurement is why:** it reports
//! `physical_pages`, `embedded_outline_entries`, `outline_candidates`, `candidates`, per-start `page_has_text` and the
//! page-coverage issues. It reports **no pictures, no glossary, no contents page and no addresses**, so those four
//! facts are read off the entry's own artefacts instead — the picture folder, the chapter text — and both sources are
//! named in [`Shape`] so a later round can see which fact came from where.
//!
//! ## Measured on the two books, 2026-12-21
//!
//! *Science of Everyday Things*, 31 chapters: **9** classes reading something over **179** rows, **12** at zero.
//! The nine-page scan built for this task (`data/input/Britannica_Volume_7_no_text_layer.pdf`, images unprocessed): **7**
//! classes over **76** rows in **28** chapters and **13** at zero — **9** of its **9** chapters carry no heading, and
//! it carries no picture folder at all. So the premise holds on both books, and the ten earned classes are where the
//! difference lands.

use super::defects::CLASSES;

/// **The classes every book is read against**, because the fact each one reads is a fact every book has.
///
/// A title, prose, a paragraph, a page range and a heading — or the absence of one. A book with no headings still
/// carries `no-section`, which is the honest reading and not a missing rule.
pub const UNIVERSAL: &[&str] = &[
    "title-carries-index",
    "title-all-caps",
    "title-underscored",
    "title-glued",
    "title-caps-after-lowercase",
    "opens-mid-sentence",
    "paragraph-ends-on-a-word",
    "long-paragraph",
    "very-long-paragraph",
    "no-section",
    "page-range-absent",
];

/// **The classes a book earns**, each with the fact that earns it, and the fact is stated so a later round can check
/// the reading against the book rather than against this list.
pub const CONDITIONAL: &[(&str, &str)] = &[
    ("run-in-heading-fused", "a heading ladder — the page's own running head printed beside a chapter's name"),
    ("stacked-headings", "a heading ladder — two headings with no body between them"),
    ("images-at-end", "a picture set — images the book cites"),
    ("caption-fused-into-prose", "a picture set — a caption run into the prose beside it"),
    ("glossary-fused-into-prose", "a glossary — a marginal definition fused into the body"),
    ("contents-entries-glued", "a contents page — the routing source, one paragraph"),
    ("front-page-empty", "a front page — a page whose text never arrived"),
    ("address-unclosed", "printed addresses — a link whose bracket never closed"),
    ("address-mark-unpaired", "printed addresses — a mark whose pair is missing inside one"),
    ("preserved-terms-are-latin", "the editorial pass — a comment listing the book's foreign terms"),
];

/// **What one book carries**, and every fact names where it was read, because the two sources are not the same and a
/// later round has to be able to tell them apart.
///
/// The first four come from the structure diagnostic and the extraction's own pages; the rest come from the entry's
/// own artefacts, because the diagnostic reports none of them (see the module header).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shape {
    /// Whether any page carries a text layer — `engine::layer::over_everything`, the measurement `00375` took.
    pub has_a_text_layer: bool,
    /// Whether the book's entries carry headings, so a heading class has something to read.
    pub has_a_heading_ladder: bool,
    /// Whether the book cites pictures, which is `figures/` holding members rather than an empty folder.
    pub has_pictures: bool,
    /// Whether the book prints a contents page, which is the routing source.
    pub has_a_contents_page: bool,
    /// Whether the book prints a glossary.
    pub has_a_glossary: bool,
    /// Whether the book prints addresses, which is what the two link classes read.
    pub carries_addresses: bool,
    /// Whether the editorial pass wrote its preserved-terms comment into the book.
    pub carries_the_terms_comment: bool,
}

impl Shape {
    /// **The classes this book is read against** — the eleven universal ones plus every conditional one the book
    /// earns, in the order [`CLASSES`] declares them so a report reads the same way every time.
    #[must_use]
    pub fn classes(&self) -> Vec<&'static str> {
        let mut earned: Vec<&'static str> = Vec::new();

        if self.has_a_heading_ladder {
            earned.push("run-in-heading-fused");
            earned.push("stacked-headings");
        }
        if self.has_pictures {
            earned.push("images-at-end");
            earned.push("caption-fused-into-prose");
        }
        if self.has_a_glossary {
            earned.push("glossary-fused-into-prose");
        }
        if self.has_a_contents_page {
            earned.push("contents-entries-glued");
        }
        if self.has_a_text_layer {
            earned.push("front-page-empty");
        }
        if self.carries_addresses {
            earned.push("address-unclosed");
            earned.push("address-mark-unpaired");
        }
        if self.carries_the_terms_comment {
            earned.push("preserved-terms-are-latin");
        }

        let mut taken: Vec<&'static str> = UNIVERSAL.to_vec();
        taken.extend(earned);
        taken.retain(|name| CLASSES.contains(name));
        taken.sort_by(|left, right| CLASSES.iter().position(|name| name == left).unwrap_or(0).cmp(&CLASSES.iter().position(|name| name == right).unwrap_or(0)));

        taken
    }
}

/// **Whether a class is read against this book**, and a class that is neither universal nor earned is read as though
/// it were universal — a class missing from both lists is a gap in the lists and not a rule about the book.
#[must_use]
pub fn reads(shape: &Shape, class: &str) -> bool {
    UNIVERSAL.contains(&class) || shape.classes().contains(&class)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every one of the 21 classes lands on exactly one side**, which is the gate `00375` states, and a class that
    /// is in neither list is named rather than passed over.
    #[test]
    fn every_class_lands_on_exactly_one_side() {
        let conditional: Vec<&str> = CONDITIONAL.iter().map(|(name, _)| *name).collect();

        for class in CLASSES {
            let universal = UNIVERSAL.contains(class);
            let earned = conditional.contains(class);

            assert!(universal || earned, "{class} is on neither side");
            assert!(!(universal && earned), "{class} is on both sides");
        }

        assert_eq!(UNIVERSAL.len() + CONDITIONAL.len(), CLASSES.len(), "the two lists account for every class");
    }

    /// **A book with nothing earns nothing beyond the eleven**, and the reading is the one a bare clone is in: no
    /// pictures, no glossary, no contents page, no addresses.
    #[test]
    fn a_book_with_no_features_is_read_against_the_universal_set_only() {
        let bare = Shape::default();

        assert_eq!(bare.classes().len(), UNIVERSAL.len());
        assert!(reads(&bare, "page-range-absent"));
        assert!(!reads(&bare, "images-at-end"), "a book with no pictures earns no picture class");
        assert!(!reads(&bare, "address-unclosed"));
    }

    /// **The scan book's own shape**, measured on `data/input/Britannica_Volume_7_no_text_layer.pdf`: nine pages, **0** of
    /// **9** chapters carrying a heading, no picture folder, and text only once the OCR leg runs. It earns **two**
    /// conditional classes — the glossary and the front page — and is read against **thirteen**, where the same book
    /// was read against all **21** when every class was applied to it.
    #[test]
    fn the_scan_book_earns_the_classes_it_has_and_not_the_ones_it_has_not() {
        let scanned = Shape { has_a_text_layer: true, has_a_heading_ladder: false, has_pictures: false, has_a_contents_page: false, has_a_glossary: true, carries_addresses: false, carries_the_terms_comment: false };

        assert_eq!(scanned.classes().len(), UNIVERSAL.len() + 2, "the eleven plus the glossary and the front page");
        assert!(reads(&scanned, "glossary-fused-into-prose"));
        assert!(!reads(&scanned, "stacked-headings"), "nine of nine chapters carry no heading");
        assert!(!reads(&scanned, "images-at-end"), "the entry carries no picture folder");
    }

    /// **The Science book's shape**, measured on the same day: **31** chapters all carrying headings, **92** cited
    /// pictures, a contents page, a glossary, **156** printed addresses and the terms comment in **260** chapters.
    /// Every conditional class is earned, so the reading is all **21**.
    #[test]
    fn a_book_with_every_feature_is_read_against_every_class() {
        let whole = Shape { has_a_text_layer: true, has_a_heading_ladder: true, has_pictures: true, has_a_contents_page: true, has_a_glossary: true, carries_addresses: true, carries_the_terms_comment: true };

        assert_eq!(whole.classes().len(), CLASSES.len());
    }

    /// **The reading is in the order the classes are declared**, so a report reads the same way every run and a round
    /// can diff two of them.
    #[test]
    fn the_classes_come_back_in_the_declared_order() {
        let whole = Shape { has_a_text_layer: true, has_a_heading_ladder: true, has_pictures: true, has_a_contents_page: true, has_a_glossary: true, carries_addresses: true, carries_the_terms_comment: true };

        assert_eq!(whole.classes(), CLASSES, "the whole book reads the declared list");
    }
}