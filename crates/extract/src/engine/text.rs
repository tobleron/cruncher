//! The two text normalisations the engine measurement named (task 00249, step 2).
//!
//! `FPDFText_GetBoundedText` — what `PdfPageText::all()` calls — does not emit the same
//! bytes PyMuPDF's reader does, and the difference is mechanical rather than semantic.
//! Measured over the nine PDF books in the live archive (`/tmp` probe against
//! `tests/fixtures/oracle/*/extraction.json`):
//!
//! - **line endings**: 67 673 `\r\n` pairs on the pdfium side against 67 673 `\n` on the
//!   PyMuPDF side — one byte per line, nothing else.
//! - **control bytes**: `\x02` on the pdfium side (`contrary\x02wise`,
//!   `ritually\x02significant`), zero on the reference side, which drops them.
//!
//! **The byte is a line break, and dropping it is still the right reading** (task `00322`, round 12,
//! measured with `crates/extract/examples/{gaps,splits}.rs`). Over all **365** pages of *Science of
//! Everyday Things* `\x02` steps the page's own leading — median **12.69 pt** against `\n`'s **12.72** —
//! and jumps back to the column's left edge (**−194.39** against **−191.05**), landing on one baseline
//! **8** times in **4 327**. So it is a break, not a filler.
//!
//! **But the break does not say whether its two halves are one word**, and the book cannot say it
//! either. `crates/chunk/examples/splits.rs` sorts every break against the book's own vocabulary into
//! four cells — **922** both halves printed, **615** head only, **784** tail only, **2 006** neither —
//! and the cells overlap: `under|standing` and `present|ed` sit in the same cell as `prin|ciples`. Read
//! as a newline the byte fuses nothing and splits **2 006** words the page had printed whole
//! (`perceptions`, `measurements`, `rollercoaster`); read as a filler it fuses **5** word-boundary
//! pairs (`onethird` ×2, `wellknown` ×2, `poundsper-square-inch`) and leaves the rest whole. The
//! trade is measured at **5 against 2 006**, so the byte stays dropped and the five are named.
//!
//! Both fixes are pure here so they are testable without the native library, and they are
//! the whole of it: after them **0 of 1 890 pages are byte-identical**, because the
//! remaining difference is layout — where a line breaks, whether a sentence ends in one
//! space or two, whether a soft hyphen join is kept. See the task file's step 4.

/// Normalise one page's text to the shape the reference produces.
///
/// `\r\n` and a lone `\r` both become `\n`, and every C0 control byte except `\n` and
/// `\t` is dropped — `\x02` among them, though it is a line break (see the module note). Nothing else
/// is touched: no case folding, no space collapsing, no re-wrapping — those would move the text
/// *away* from the reference, which keeps double spaces after a sentence and splits lines at layout
/// boundaries.
pub fn normalise(raw: &str) -> String {
    let unified = raw.replace("\r\n", "\n").replace('\r', "\n");
    unified
        .chars()
        .filter(|character| matches!(character, '\n' | '\t') || *character >= '\u{20}')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crlf_page_becomes_the_line_endings_the_reference_emits() {
        assert_eq!(normalise("one\r\ntwo\r\n"), "one\ntwo\n");
    }

    #[test]
    fn a_lone_carriage_return_is_a_line_break_too() {
        assert_eq!(normalise("one\rtwo\r"), "one\ntwo\n");
    }

    #[test]
    fn the_control_bytes_the_reference_drops_are_dropped() {
        // The measured pair: `contrary\x02wise`, `ritually\x02significant`. Page 29 prints
        // `it is one\u{2}third`, and the module note carries the measurement behind the drop.
        assert_eq!(normalise("contrary\u{2}wise"), "contrarywise");
        assert_eq!(normalise("volume measure\u{2}ments"), "volume measurements");
        assert_eq!(normalise("a\u{0}b\u{1}c"), "abc");
    }

    #[test]
    fn a_tab_and_a_newline_survive() {
        assert_eq!(normalise("a\tb\nc"), "a\tb\nc");
    }

    #[test]
    fn nothing_else_is_touched() {
        // Double spaces after a sentence are the reference's own, so they stay.
        assert_eq!(normalise("will.  Any who"), "will.  Any who");
        assert_eq!(normalise("café — naïve “quoted”"), "café — naïve “quoted”");
    }
}