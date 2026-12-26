//! Drop caps (task 00249): a paragraph initial the text layer drops, recovered from the page's
//! own geometry.
//!
//! Ported from `_python_scripts/processing/crunch.py::_restore_pdf_drop_caps` (line 902), which
//! runs **before** OCR inside `_read_pdf_page_text` (line 995) — so the text OCR is compared
//! against is the restored one.
//!
//! The rule is geometric, and that is the point: a capital letter of its own, at least one and a
//! half times the median word height on the page, whose right edge sits within 3 points of the
//! left edge of a word that starts lower-case directly beneath it. When all of that holds, the
//! capital is put back in front of the word — with nothing between them, which is what the
//! reference does (`text[:match.start()] + indent + capital + text[match.end(1):]`).
//!
//! **Coordinates.** PyMuPDF's word boxes are top-down; Pdfium's user space is bottom-up. Every
//! comparison the rule makes is a *difference or a distance within one system* — heights, an
//! overlap, a distance between aligned edges — so the arithmetic carries over unchanged. The one
//! asymmetry is recorded: the reference compares the boxes' **top** edges
//! (`abs(w[1] - cap[1])`) and this compares their **bottom** ones, which for words sharing a
//! baseline is the same number.
//!
//! **The pattern is a regex in the reference and half a regex here.** `(?m)^([ \t]*)<word>(?!\w)`
//! needs look-around, which `regex` 1.13 has no answer for, so the trailing `(?!\w)` is checked in
//! code — the same move the chapter markers made in [`crate::engine::structure::text`].

use pdfium_render::prelude::{PdfDocument, PdfPageText};

use crate::error::ExtractError;
use crate::engine::map::PageFacts;

/// How far a capital's right edge may sit from a word's left edge and still be its initial.
const EDGE_SLACK: f32 = 3.0;
/// The vertical overlap two boxes must share to count as "directly beneath".
const OVERLAP: f32 = 2.0;
/// How much taller than the page's median word a drop capital must be.
const HEIGHT_FACTOR: f32 = 1.5;
/// Two characters on one baseline within this distance are the same line.
const BASELINE_TOLERANCE: f32 = 1.0;

/// One word's box, in the reader's coordinate space: `y0` below `y1`, as Pdfium measures it.
#[derive(Debug, Clone, PartialEq)]
struct Word {
    text: String,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
}

/// The reason the reference records, verbatim — it is part of the map's output, not a comment.
const REASON: &str = "isolated large capital overlaps the line-start lowercase word";

/// Restore the drop caps of every page, in place, and record what was restored.
///
/// One record per page at most, keyed by the physical page: the reference writes into a dict, so a
/// second restoration on the same page replaces the first rather than adding to it.
pub fn apply(
    document: &PdfDocument<'_>,
    pages: &mut [PageFacts],
    into: &mut Vec<serde_json::Value>,
) -> Result<(), ExtractError> {
    for page in pages.iter_mut() {
        let index = i32::try_from(page.n.saturating_sub(1)).unwrap_or(0);
        let pdf_page = document
            .pages()
            .get(index)
            .map_err(|cause| ExtractError::Engine { message: format!("page {} could not be measured for drop caps: {cause}", page.n) })?;

        let text_layer = pdf_page
            .text()
            .map_err(|_| ExtractError::Engine { message: format!("page {} has no readable text layer", page.n) })?;

        let words = words(&text_layer);
        if words.is_empty() {
            continue;
        }

        // The text is rewritten here, so the page carries the restored version forward into the
        // OCR comparison and into the chunks.
        page.text = restore(&words, &page.text, page.n, into);
    }

    Ok(())
}

/// One page's restoration: the text with the capitals put back, and a record per page that had one.
///
/// The reference keeps looping over every qualifying capital and writes into a dict, so the text
/// carries **all** of them and the record is the **last** one that qualified.
fn restore(words: &[Word], text: &str, physical: u32, into: &mut Vec<serde_json::Value>) -> String {
    let Some(median) = median_heights(words) else { return text.to_string() };

    let mut out = text.to_string();
    let mut last: Option<&Word> = None;

    for cap in caps(words, median) {
        let Some(following) = follower(words, cap) else { continue };
        if !following.text.chars().next().is_some_and(char::is_lowercase) {
            continue;
        }
        let Some((line_start, indent_end)) = line_start_match(&out, &following.text) else { continue };

        // `text[:match.start()] + indent + capital + text[match.end(1):]` — no separator, exactly
        // as the reference splices it.
        out = format!("{}{}{}{}", &out[..line_start], &out[line_start..indent_end], cap.text, &out[indent_end..]);

        last = Some(cap);
    }

    if let Some(cap) = last {
        let following = follower(words, cap).map(|word| word.text.clone()).unwrap_or_default();
        replace(into, serde_json::json!({
            "physical_page": physical,
            "letter": cap.text,
            "following_text": following,
            "reason": REASON,
        }));
    }

    out
}

/// The page's words: runs of non-whitespace characters on one baseline.
fn words(text_layer: &PdfPageText<'_>) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut run: Option<Word> = None;
    let mut baseline: Option<f32> = None;

    let flush = |run: &mut Option<Word>, out: &mut Vec<Word>| {
        if let Some(word) = run.take() {
            out.push(word);
        }
    };

    for character in text_layer.chars().iter() {
        let Some(letter) = character.unicode_string() else {
            flush(&mut run, &mut out);
            continue;
        };

        let origin = character.origin().ok();
        let bounds = character.tight_bounds().ok();

        if letter.trim().is_empty() {
            flush(&mut run, &mut out);
            baseline = None;
            continue;
        }

        let (x, y) = origin.map_or((0.0, 0.0), |(horizontal, vertical)| (horizontal.value, vertical.value));
        let same_line = baseline.is_some_and(|previous| (previous - y).abs() <= BASELINE_TOLERANCE);

        if !same_line {
            flush(&mut run, &mut out);
            baseline = Some(y);
        }

        // A character whose bounds cannot be read still carries an origin, so the fallback is the
        // advance from it rather than a guess at the page.
        let (x0, x1, y0, y1) = bounds.map_or((x, x + 6.0 * letter.chars().count() as f32, y, y + 6.0), |rect| {
            (rect.left().value, rect.right().value, rect.bottom().value, rect.top().value)
        });

        if let Some(word) = run.as_mut() {
            word.text.push_str(&letter);
            word.x0 = word.x0.min(x0);
            word.x1 = word.x1.max(x1);
            word.y0 = word.y0.min(y0);
            word.y1 = word.y1.max(y1);
        } else {
            run = Some(Word { text: letter, x0, x1, y0, y1 });
        }
    }

    flush(&mut run, &mut out);
    out
}

/// The body height of every word long enough to measure: more than two characters, at least one
/// alphabetic (`len(w[4]) > 2 and any(ch.isalpha() …)`).
fn median_heights(words: &[Word]) -> Option<f32> {
    let mut heights: Vec<f32> = words
        .iter()
        .filter(|word| word.text.chars().count() > 2 && word.text.chars().any(char::is_alphabetic))
        .map(|word| word.y1 - word.y0)
        .collect();

    if heights.is_empty() {
        return None;
    }

    heights.sort_by(f32::total_cmp);
    let middle = heights.len() / 2;
    Some(if heights.len() % 2 == 1 {
        heights[middle]
    } else {
        // `statistics.median` averages the two central values on an even count.
        (heights[middle - 1] + heights[middle]) / 2.0
    })
}

/// Isolated capitals tall enough to be a drop cap.
fn caps<'a>(words: &'a [Word], median: f32) -> impl Iterator<Item = &'a Word> + 'a {
    words.iter().filter(move |word| {
        word.text.chars().count() == 1
            && word.text.chars().next().is_some_and(char::is_uppercase)
            && (word.y1 - word.y0) >= median * HEIGHT_FACTOR
    })
}

/// The one word directly beneath a capital: its left edge within the slack, enough vertical
/// overlap, and the nearest one — and only when that nearest one is unique.
fn follower<'a>(words: &'a [Word], cap: &Word) -> Option<&'a Word> {
    let candidates: Vec<&Word> = words
        .iter()
        .filter(|word| {
            !word.text.is_empty()
                && (word.x0 - cap.x1).abs() <= EDGE_SLACK
                && word.y1.min(cap.y1) - word.y0.max(cap.y0) >= OVERLAP
        })
        .collect();

    if candidates.is_empty() {
        return None;
    }

    let nearest_distance = candidates.iter().map(|word| (word.y0 - cap.y0).abs()).fold(f32::MAX, f32::min);
    let nearest: Vec<&&Word> = candidates
        .iter()
        .filter(|word| (word.y0 - cap.y0).abs() == nearest_distance)
        .collect();

    (nearest.len() == 1).then_some(nearest[0])
}

/// `(?m)^([ \t]*)<word>(?!\w)` — where the word begins a line, and what that line's indent is.
/// Returns the line's start and the indent's end, or nothing when the word does not begin a line.
fn line_start_match(text: &str, word: &str) -> Option<(usize, usize)> {
    let pattern = regex::Regex::new(&format!(r"(?m)^([ 	]*){}", regex::escape(word))).ok()?;

    let mut found: Option<(usize, usize)> = None;
    let mut count = 0;

    for capture in pattern.captures_iter(text) {
        count += 1;
        let Some(indent) = capture.get(1) else { continue };
        let Some(whole) = capture.get(0) else { continue };
        // `(?\w)` in code: nothing word-shaped may follow the word.
        let trailing = text[whole.end()..].chars().next();
        if trailing.is_some_and(|character| character.is_alphanumeric() || character == '_') {
            continue;
        }
        found = Some((whole.start(), indent.end()));
    }

    // The reference requires exactly one match; two candidates are not a drop cap.
    (count == 1).then_some(found?)
}

/// One record per physical page: the reference's dict overwrites, so the later one wins.
fn replace(into: &mut Vec<serde_json::Value>, record: serde_json::Value) {
    match into.iter_mut().find(|existing| existing["physical_page"] == record["physical_page"]) {
        Some(slot) => *slot = record,
        None => into.push(record),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, x0: f32, x1: f32, y0: f32, y1: f32) -> Word {
        Word { text: text.to_string(), x0, x1, y0, y1 }
    }

    #[test]
    fn the_median_is_a_median_on_both_counts() {
        let odd = [word("aaa", 0.0, 3.0, 0.0, 10.0), word("bbb", 0.0, 3.0, 0.0, 12.0), word("ccc", 0.0, 3.0, 0.0, 14.0)];
        assert_eq!(median_heights(&odd), Some(12.0));

        let even = [word("aaa", 0.0, 3.0, 0.0, 10.0), word("bbb", 0.0, 3.0, 0.0, 14.0)];
        assert_eq!(median_heights(&even), Some(12.0), "statistics.median averages the two central values");

        assert_eq!(median_heights(&[word("ab", 0.0, 3.0, 0.0, 9.0)]), None, "two characters are not measurable");
        assert_eq!(median_heights(&[word("123", 0.0, 3.0, 0.0, 9.0)]), None, "no alphabetic character");
    }

    #[test]
    fn a_capital_must_be_isolated_and_one_and_a_half_times_tall() {
        let words = [word("the", 0.0, 30.0, 0.0, 10.0), word("T", 0.0, 12.0, 0.0, 16.0), word("t", 0.0, 12.0, 0.0, 16.0)];
        let found: Vec<&str> = caps(&words, 10.0).map(|word| word.text.as_str()).collect();
        assert_eq!(found, vec!["T"], "the lower-case one is not a capital");
    }

    #[test]
    fn the_follower_is_the_nearest_word_and_only_when_it_is_unique() {
        let nearest = [word("T", 0.0, 12.0, 0.0, 16.0), word("he", 13.0, 30.0, 0.0, 10.0), word("an", 13.0, 30.0, -40.0, -30.0)];
        assert_eq!(follower(&nearest, &nearest[0]).map(|word| word.text.as_str()), Some("he"));

        // Two words at the same distance are not one follower.
        let ambiguous = [word("T", 0.0, 12.0, 0.0, 16.0), word("he", 13.0, 30.0, 0.0, 10.0), word("he", 13.0, 30.0, 0.0, 10.0)];
        assert!(follower(&ambiguous, &ambiguous[0]).is_none());

        let spread = [word("T", 0.0, 12.0, 0.0, 16.0), word("he", 40.0, 60.0, 0.0, 10.0)];
        assert!(follower(&spread, &spread[0]).is_none(), "beyond the three-point slack");
    }

    #[test]
    fn the_word_must_begin_a_line_and_nothing_word_shaped_may_follow() {
        let text = "Chapter one\n   The tower stood.";
        assert_eq!(line_start_match(text, "The"), Some((12, 15)), "the line starts after the break; the indent is its first three characters");
        assert_eq!(line_start_match(text, "ower"), None, "mid-word is not a line start");
        assert_eq!(line_start_match("one two\nthree", "two"), None, "the trailing (?\\w) is checked in code");
        // The indent is the capture's own end, so an unindented line gives an empty one.
        assert_eq!(line_start_match("two.\nthree", "two"), Some((0, 0)));
    }

    #[test]
    fn a_page_carries_one_record_at_a_time() {
        let mut records: Vec<serde_json::Value> = Vec::new();
        replace(&mut records, serde_json::json!({ "physical_page": 3, "letter": "T" }));
        replace(&mut records, serde_json::json!({ "physical_page": 3, "letter": "A" }));
        replace(&mut records, serde_json::json!({ "physical_page": 7, "letter": "W" }));

        assert_eq!(records.len(), 2, "the dict is keyed by page");
        assert_eq!(records[0]["letter"], serde_json::json!("A"), "the later one wins");
    }
}