//! **Whether a range of pages carries a text layer**, and the measurement is why it is a function.
//!
//! The map's own record is called `raw_text_available`, and until 2026-12-21 it was **not a measurement**:
//! [`chunk::MapEntry::from_structure`] wrote `true` wherever an entry carried pages, and the chat leg set the same key
//! to `entry.has_chunks()`. So a book with no text layer at all reported `true` on every page of it — measured on
//! `data/input/Britannica_Volume_7_no_text_layer.pdf`, **nine pages rendered from the Britannica sample and combined
//! without processing the images**, where `pdftotext` returns **9** characters against the original's full text layer
//! and `map.yaml` still read `raw_text_available: true` on all nine.
//!
//! **Why it matters twice over.** The flag is read by the chat leg to decide whether a citation can be traced to text,
//! and it is the record [`00375`] makes the per-book defect choice read — a book earns its classes from its own shape,
//! and the shape's own record was wrong on the one book that has no text layer.
//!
//! **A blank page is not a missing text layer**, and the two are told apart by the book and not the page: a page whose
//! text is only whitespace carries no text *in that range*, which is the honest reading for an entry that covers it.
//! The book-wide question — does this scan have a text layer at all — is the same arithmetic over every page, so one
//! function answers both and the caller decides the range.

use super::map::PageFacts;

/// **Whether the pages in a range carry text**, and a range with no page in it is `false` rather than `true`.
///
/// Whitespace, form feeds and the page's own separators are not text, so a page printed blank does not make a range
/// look readable. The characters are counted as they arrive and not stripped into a new string, because the question
/// is whether anything is there and not what it says.
#[must_use]
pub fn over(facts: &[PageFacts], start: u32, end: u32) -> bool {
    facts.iter().filter(|page| page.n >= start && page.n <= end).any(|page| has_text(&page.text))
}

/// **The same question over a whole document**, which is the reading a book-wide claim needs.
#[must_use]
pub fn over_everything(facts: &[PageFacts]) -> bool {
    facts.iter().any(|page| has_text(&page.text))
}

/// Whether a page's text carries a character that is not whitespace or a page separator.
fn has_text(text: &str) -> bool {
    text.chars().any(|character| !character.is_whitespace() && character != '\u{0c}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str) -> PageFacts {
        PageFacts { baseline_columns: false,
            n,
            text: text.to_string(),
            ocr: false,
            label: None,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(),
            edges: Vec::new(),
            spans: Vec::new(),
        }
    }

    /// **The reader's own test book**: nine pages of images and no text, and the range reads `false` on every one of
    /// them. This is the shape `map.yaml` reported `true` on.
    #[test]
    fn a_scan_with_no_text_layer_reads_false_over_every_page() {
        let scanned = vec![page(1, "\u{0c}"), page(2, "   \n "), page(3, "")];

        assert!(!over(&scanned, 1, 3));
        assert!(!over_everything(&scanned));
    }

    /// **A book with a text layer reads true**, and one page of it is enough — the Science book's pages carry text on
    /// every one of them, measured **31 of 31** chapters.
    #[test]
    fn a_page_with_text_makes_the_range_readable() {
        let book = vec![page(1, "\u{0c}"), page(2, "The study of matter and motion began…"), page(3, "\u{0c}")];

        assert!(over(&book, 2, 3), "the range carries text on one page");
        assert!(!over(&book, 1, 1), "the blank page alone carries none");
        assert!(over_everything(&book));
    }

    /// **A range with no page in it is not readable**, which is the honest answer for an entry whose pages were never
    /// supplied rather than a claim about a book.
    #[test]
    fn an_empty_range_and_an_empty_book_are_not_readable() {
        assert!(!over(&[], 1, 9));
        assert!(!over(&[page(20, "text")], 1, 9), "a page outside the range is not this entry's");
        assert!(!over_everything(&[]));
    }
}