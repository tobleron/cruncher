//! Counting a page's text (task 00284, step 5).
//!
//! One function, and it is the reference's own — `len("".join(text.split()))` at
//! `_python_scripts/processing/crunch.py:993` — so it is the count the whole leg is decided on: a page is
//! thin under [`crate::substitute::THIN_CHARS`], and the recognised text replaces the page's own only
//! where it is **longer** by this count.
//!
//! **It lives here and not in `tesseract.rs`, because it is not that reader's concern.** Every reader the
//! pipeline has — the Tesseract subprocess today and the in-process model behind the same seam — is
//! judged by this one count, so the count belongs to the rule rather than to either implementation. A
//! second reader that imported it from the subprocess module would couple the two legs together for the
//! sake of one `filter`.

/// Non-whitespace characters — the reference's `len("".join(text.split()))`.
pub fn visible_chars(text: &str) -> usize {
    text.chars().filter(|character| !character.is_whitespace()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_is_of_visible_characters() {
        assert_eq!(visible_chars("  a\n b  "), 2);
        assert_eq!(visible_chars(""), 0);
    }

    #[test]
    fn a_script_outside_latin_is_counted_the_same_way() {
        // The Arabic fixture page is where the leg is measured (`00284` step 1: 0.74 against 1.0000
        // elsewhere), and the count has to mean the same thing there as everywhere — so it counts
        // *characters*, not words, and not bytes.
        assert_eq!(visible_chars("التفسير"), 7);
        assert_eq!(visible_chars("  \n "), 0);
    }
}