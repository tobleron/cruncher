//! What the text layer is worth, per page (task 00249, step 6).
//!
//! Ported from `_python_scripts/processing/crunch.py`:
//!
//! - `analyze_pdf_text_quality` (line 846) — flags pages with little visible text, pages
//!   whose text is thin *and* which carry images (the OCR trigger), and pages with a
//!   replacement-character rate that says the text layer is wrong. Nothing is rewritten
//!   here: the pass reports, and the OCR leg decides.
//! - `_finalize_ocr_quality` (line 868) — after OCR has run, the map records which pages
//!   actually received OCR text and which image-only pages are still outstanding, and the
//!   "may need OCR" warning is rewritten to the remaining pages or removed.
//!
//! The reference reads `page.get_text("text")` un-normalised; the pages here are the
//! engine's own, already through [`crate::engine::text::normalise`], which drops control
//! bytes and unifies line endings. The counts it produces are therefore taken on normalised
//! text — a difference the parity job measures rather than hides.

use serde_json::{json, Value};

use super::PageFacts;

/// The 20-character floor below which a page counts as thin (the reference's `< 20`).
const LOW_TEXT_CHARS: usize = 20;
/// Three replacement characters, and a rate above one percent, before a page is garbled.
const GARBLED_MIN: usize = 3;
const GARBLED_RATIO: f64 = 0.01;

/// Per-page text quality, and the warnings it raises.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextQuality {
    pub checked_pages: usize,
    pub low_text_pages: Vec<u32>,
    pub image_only_pages: Vec<u32>,
    pub garbled_pages: Vec<u32>,
}

impl TextQuality {
    /// One pass over the pages, in physical order.
    pub fn analyse(pages: &[PageFacts]) -> Self {
        let mut quality = Self { checked_pages: pages.len(), ..Self::default() };

        for page in pages {
            let visible = page.text.chars().filter(|character| !character.is_whitespace()).count();
            if visible < LOW_TEXT_CHARS {
                quality.low_text_pages.push(page.n);
                if page.images > 0 {
                    quality.image_only_pages.push(page.n);
                }
            }
            if visible > 0 {
                let replaced = page.text.chars().filter(|character| *character == '\u{fffd}').count();
                let ratio = replaced as f64 / visible as f64;
                if replaced >= GARBLED_MIN && ratio > GARBLED_RATIO {
                    quality.garbled_pages.push(page.n);
                }
            }
        }

        quality
    }

    /// The `extraction_quality` block, after OCR has run.
    ///
    /// The two extra keys appear **only when a page actually received OCR** — the reference's
    /// `_finalize_ocr_quality` (line 875) returns before touching anything when `_ocr_pages` is
    /// empty, so a book with no OCR carries four keys and no `ocr_pages`. Writing `[]` for both
    /// would add keys the reference never had.
    pub fn resolved(&self, ocr_pages: &[u32]) -> Value {
        let mut block = json!({
            "checked_pages": self.checked_pages,
            "low_text_pages": self.low_text_pages,
            "image_only_pages": self.image_only_pages,
            "garbled_pages": self.garbled_pages,
        });

        if ocr_pages.is_empty() {
            return block;
        }

        let mut done: Vec<u32> = ocr_pages.to_vec();
        done.sort_unstable();
        let outstanding: Vec<u32> = self
            .image_only_pages
            .iter()
            .copied()
            .filter(|page| !done.contains(page))
            .collect();

        block["ocr_pages"] = json!(done);
        block["image_only_pages"] = json!(outstanding);
        // Task 094's key: `crunch --inspect` reads what is still outstanding.
        block["remaining_image_only_pages"] = json!(outstanding);
        block
    }
}

/// The prefix the image-only warning carries. `_finalize_ocr_quality` finds the warning by this
/// prefix and rewrites it in place, so it is part of the contract, not a formatting detail.
pub const NEEDS_OCR_PREFIX: &str = "Pages with images but little/no extractable text may need OCR: ";

/// The warning the reference raises for image-only pages, capped at 30 of them.
pub fn needs_ocr_warning(pages: &[u32]) -> String {
    format!(
        "{}{}",
        NEEDS_OCR_PREFIX,
        pages.iter().take(30).map(u32::to_string).collect::<Vec<_>>().join(", ")
    )
}

pub fn garbled_warning(pages: &[u32]) -> String {
    format!(
        "Pages with suspicious replacement-character rates need review: {}",
        pages.iter().take(30).map(u32::to_string).collect::<Vec<_>>().join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::map::PageFacts;

    fn page(n: u32, text: &str, images: usize) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr: false, label: None, images, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    #[test]
    fn a_thin_page_with_an_image_is_the_ocr_trigger() {
        let quality = TextQuality::analyse(&[page(1, "  \n ", 3), page(2, "a long enough body of text here", 0)]);
        assert_eq!(quality.checked_pages, 2);
        assert_eq!(quality.low_text_pages, vec![1]);
        assert_eq!(quality.image_only_pages, vec![1]);
        assert!(quality.garbled_pages.is_empty());
    }

    #[test]
    fn a_thin_page_without_images_is_low_text_only() {
        let quality = TextQuality::analyse(&[page(4, "scanned away", 0)]);
        assert_eq!(quality.low_text_pages, vec![4]);
        assert!(quality.image_only_pages.is_empty());
    }

    #[test]
    fn a_replacement_character_rate_marks_a_page_garbled() {
        let text = format!("\u{fffd}\u{fffd}\u{fffd}{}", "x".repeat(40));
        let quality = TextQuality::analyse(&[page(7, &text, 0)]);
        assert_eq!(quality.garbled_pages, vec![7]);
    }

    #[test]
    fn two_replacement_characters_are_not_enough_on_their_own() {
        let text = format!("ab\u{fffd}\u{fffd}{}", "c".repeat(40));
        assert!(TextQuality::analyse(&[page(2, &text, 0)]).garbled_pages.is_empty());
    }

    #[test]
    fn the_resolved_block_records_what_received_ocr_and_what_is_left() {
        let quality = TextQuality::analyse(&[page(1, "thin", 2), page(2, "thin", 2), page(3, "a body of text that is long enough to count", 0)]);
        let resolved = quality.resolved(&[2, 1]);
        assert_eq!(resolved["ocr_pages"], json!([1, 2]), "the pages are sorted, as sorted() does");
        assert_eq!(resolved["image_only_pages"], json!([]));
        assert_eq!(resolved["remaining_image_only_pages"], json!([]));
    }

    #[test]
    fn a_book_with_no_ocr_carries_the_four_keys_and_no_ocr_page() {
        // `_finalize_ocr_quality` returns before touching anything, so the keys are absent
        // rather than empty.
        let quality = TextQuality::analyse(&[page(1, "thin", 2)]);
        let resolved = quality.resolved(&[]);
        assert_eq!(resolved["image_only_pages"], json!([1]));
        assert!(resolved.get("ocr_pages").is_none());
        assert!(resolved.get("remaining_image_only_pages").is_none());
    }

    #[test]
    fn the_warning_names_at_most_thirty_pages() {
        let pages: Vec<u32> = (1..=45).collect();
        let warning = needs_ocr_warning(&pages);
        assert_eq!(warning.matches(',').count(), 29, "30 pages, 29 separators");
        assert!(warning.ends_with("30"));
    }
}