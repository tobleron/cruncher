//! The plain-text source (task 00249): a `.txt` file read into text records.
//!
//! The reference is `_python_scripts/processing/crunch.py`'s `.txt` branch inside
//! `extract_text_sections` (line 1074), which is four rules over the lines of the file:
//!
//! ```python
//! for line in raw.splitlines():
//!     value = line.strip()
//!     if value:
//!         is_markdown_heading = bool(re.match(r"^#{1,3}\s+", value))
//!         is_numbered_heading = bool(re.match(r"^(chapter\s+(?:\d+|[ivxlcdm]+|one|…|twenty)|appendix\s+(?:[ivxlcdm]+|\d+))\b", value, re.I))
//!         records.append((value.lstrip("# "), is_markdown_heading or is_numbered_heading))
//! ```
//!
//! Two of those rules are easy to get wrong, and both are reproduced here rather than
//! approximated:
//!
//! - **`str.splitlines()` is not `str.lines()`.** Python splits on `\n`, `\r`, `\r\n` and on
//!   the eight other characters it treats as line boundaries (`\v`, `\f`, `\x1c`–`\x1e`,
//!   `\x85`, ` `, ` `), and a trailing terminator produces no extra empty line.
//!   [`splitlines`] is that set, measured against the reference below.
//! - **`value.lstrip("# ")` is a character set, not a prefix.** Every leading `#` and space
//!   goes, in any order — `###  Title` and ` # # Title` both lose their marks.
//!
//! The heading patterns are the reference's two regular expressions, so the pattern engine
//! is here rather than a hand-written matcher — the same call `crates/summarize` makes for
//! the script's own four.

use std::path::Path;

use regex::Regex;

use crate::error::ExtractError;

use super::sections::TextRecord;
use super::read_text;

/// `^#{1,3}\s+` — a Markdown heading of up to three levels, case-insensitivity irrelevant
/// because the pattern carries no letters.
const MARKDOWN_HEADING: &str = r"^#{1,3}\s+";

/// The reference's numbered-heading pattern, verbatim apart from Rust's `(?i)` flag for
/// `re.I`. The spelled-out numbers stop at `twenty`, the numerals accept roman digits, and
/// the trailing `\b` is what makes `chapter twentyone` **not** a heading.
const NUMBERED_HEADING: &str = concat!(
    r"(?i)^(chapter\s+(?:\d+|[ivxlcdm]+|one|two|three|four|five|six|seven|eight|nine|ten|",
    r"eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty)|",
    r"appendix\s+(?:[ivxlcdm]+|\d+))\b",
);

/// Read one `.txt` source into text records.
///
/// The reference reads it as UTF-8 with replacement (`read_text(encoding="utf-8",
/// errors="replace")`), so a file with an invalid byte keeps the replacement character
/// rather than failing.
pub fn read(source: &Path) -> Result<Vec<TextRecord>, ExtractError> {
    Ok(records(&read_text(source)?))
}

/// The line-by-line leg, pure so it is testable without a file.
pub fn records(raw: &str) -> Vec<TextRecord> {
    let markdown = Regex::new(MARKDOWN_HEADING).expect("the markdown pattern is a literal");
    let numbered = Regex::new(NUMBERED_HEADING).expect("the numbered pattern is a literal");

    splitlines(raw)
        .into_iter()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let heading = markdown.is_match(value) || numbered.is_match(value);
            TextRecord {
                value: value.trim_start_matches(['#', ' ']).to_string(),
                is_heading: heading,
                // **A plain-text line carries no depth** — `#` is the file's own convention and not a markup level, so
                // every heading of a `.txt` source is `0`, the reference's own reading (`00338` step 4).
                level: 0,
            }
        })
        .collect()
}

/// Python's `str.splitlines()`: every character it treats as a line boundary, `\r\n` taken
/// as one boundary, and no empty line after a trailing terminator.
fn splitlines(raw: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = Vec::new();
    let mut start = 0;

    while start < raw.len() {
        match raw[start..].char_indices().find(|(_, character)| is_line_boundary(*character)) {
            Some((offset, character)) => {
                lines.push(&raw[start..start + offset]);
                // Past the boundary character itself — `\u{85}` is two bytes — and past the
                // `\n` of a `\r\n` pair, which is one boundary rather than two.
                let end = start + offset + character.len_utf8();
                start = end + usize::from(character == '\r' && raw.as_bytes().get(end) == Some(&b'\n'));
            }
            None => {
                lines.push(&raw[start..]);
                start = raw.len();
            }
        }
    }
    lines
}

/// The ten characters `str.splitlines()` breaks on. `\u{85}` (NEL) and the two Unicode line
/// separators are in it, and `\v`/`\f` with it — none of which `str.splitlines`' nearest
/// Rust neighbour, `str::lines`, treats as a boundary.
fn is_line_boundary(character: char) -> bool {
    matches!(
        character,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_becomes_a_record_with_its_whitespace_stripped() {
        let records = records("  the river charter  \n");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].value, "the river charter");
        assert!(!records[0].is_heading);
    }

    #[test]
    fn an_empty_line_is_not_a_record() {
        assert!(records("\n\n   \n").is_empty());
    }

    #[test]
    fn a_markdown_heading_is_a_heading_and_loses_its_marks() {
        let records = records("###  Chapter One\n");
        assert_eq!(records.len(), 1);
        assert!(records[0].is_heading);
        assert_eq!(records[0].value, "Chapter One");
    }

    #[test]
    fn a_four_level_markdown_heading_is_body_text() {
        let records = records("#### Chapter One\n");
        assert_eq!(records.len(), 1);
        assert!(!records[0].is_heading);
        // `lstrip("# ")` strips the set, so three of the four marks still go.
        assert_eq!(records[0].value, "Chapter One");
    }

    #[test]
    fn a_numbered_heading_matches_a_numeral_a_roman_and_a_spelled_number() {
        for line in ["Chapter 4", "chapter ii", "CHAPTER TWENTY", "Appendix ix", "appendix 3"] {
            assert!(records(&format!("{line}\n"))[0].is_heading, "{line} should be a heading");
        }
    }

    #[test]
    fn the_word_boundary_is_what_excludes_a_longer_number() {
        // `twenty` matches, then `\b` fails between `y` and `o`, and no other alternative
        // matches — so the reference does not call this a heading.
        assert!(!records("Chapter twentyone\n")[0].is_heading);
    }

    #[test]
    fn the_pattern_is_anchored_at_the_start_not_at_the_end() {
        // `one` matches and the boundary is the space after it, so a longer title still
        // reads as a heading — the reference has no `$` in the pattern.
        assert!(records("Chapter one hundred pages\n")[0].is_heading);
        assert!(records("Appendix ix sources\n")[0].is_heading);
        assert!(!records("Appendix of sources\n")[0].is_heading);
    }

    #[test]
    fn splitlines_breaks_on_the_boundaries_python_breaks_on() {
        assert_eq!(splitlines("a\nb"), vec!["a", "b"]);
        assert_eq!(splitlines("a\rb"), vec!["a", "b"]);
        assert_eq!(splitlines("a\r\nb"), vec!["a", "b"]);
        assert_eq!(splitlines("a\u{b}b\u{c}c"), vec!["a", "b", "c"]);
        assert_eq!(splitlines("a\u{1c}b\u{85}c"), vec!["a", "b", "c"]);
        assert_eq!(splitlines("a\u{2028}b\u{2029}c"), vec!["a", "b", "c"]);
    }

    #[test]
    fn a_trailing_terminator_produces_no_extra_line() {
        assert_eq!(splitlines("a\n"), vec!["a"], "Python: 'a\\n'.splitlines() == ['a']");
        assert_eq!(splitlines("a\n\n"), vec!["a", ""]);
        assert_eq!(splitlines(""), Vec::<&str>::new());
    }

    #[test]
    fn a_non_utf8_file_keeps_the_replacement_character() {
        // The reference reads with `errors="replace"`; 0xFF is not valid UTF-8.
        let raw = String::from_utf8_lossy(&[b'a', 0xFF, b'b']);
        assert_eq!(records(&raw)[0].value, "a\u{FFFD}b");
    }
}