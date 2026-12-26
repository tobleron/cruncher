//! Whether the recognised text replaces the page's own (task 00251).
//!
//! The reference's rule (`_python_scripts/processing/crunch.py:1023`) is a comparison, not a
//! substitution: OCR text is used only where it is **longer** than the native text, and then it
//! carries the page it came from. A scan with a text layer under it keeps the layer, which is
//! what stops a good OCR run from flattening a book that already had text.

/// A page's text under this many non-whitespace characters is thin enough to read
/// (the reference's 40).
pub const THIN_CHARS: usize = 40;

/// The line the substituted text carries, so the chunk names where it came from.
pub fn prefix(page: u32) -> String {
    format!("[OCR-derived text; physical page {page}]")
}

/// The text the pipeline gets for one page, and whether it came from OCR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub text: String,
    pub ocr: bool,
}

/// The page's own text, or the recognised one where it is longer.
pub fn decide(native: &str, recognised: &str, page: u32) -> Outcome {
    if visible_more(recognised, native) {
        Outcome { text: format!("{}\n{recognised}", prefix(page)), ocr: true }
    } else {
        Outcome { text: native.to_string(), ocr: false }
    }
}

/// Whether a page is thin enough to be read at all.
pub fn is_thin(text: &str) -> bool {
    crate::chars::visible_chars(text) < THIN_CHARS
}

fn visible_more(recognised: &str, native: &str) -> bool {
    crate::chars::visible_chars(recognised) > crate::chars::visible_chars(native)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forty_visible_characters_is_not_thin_and_thirty_nine_is() {
        assert!(is_thin(&"a".repeat(39)));
        assert!(!is_thin(&"a".repeat(40)), "the reference returns the native text at 40");
        assert!(is_thin("  \n "), "whitespace carries nothing");
    }

    #[test]
    fn the_recognised_text_wins_only_when_it_is_longer() {
        let longer = decide("scan", "a longer reading of the same page", 3);
        assert!(longer.ocr);
        assert_eq!(longer.text, "[OCR-derived text; physical page 3]\na longer reading of the same page");

        let shorter = decide("a page with real text in it", "scan", 3);
        assert!(!shorter.ocr, "the native text is kept");
        assert_eq!(shorter.text, "a page with real text in it");
    }

    #[test]
    fn equal_lengths_keep_the_native_text() {
        // `>` not `>=`: the reference compares lengths, and a tie is no reason to replace.
        assert!(!decide("abcd", "wxyz", 1).ocr);
    }
}