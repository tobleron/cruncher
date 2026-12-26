//! The typography fallback: prominent, short page headings where no outline exists
//! (task 00249, step 6).
//!
//! Ported from `_python_scripts/processing/crunch.py::_detect_layout_pdf_sections` (line 416).
//! It reads **span metadata** — the largest span size on a line, whether the line is bold,
//! and where the line sits — which is why the engine's own span leg feeds it here rather than
//! the wire contract: `PageText` carries `{n, text, ocr}` and no spans (task file, step 1).
//!
//! The vertical coordinate is converted at the boundary. PyMuPDF's `bbox[1]` measures from the
//! **top** of the page downward and the reference keeps lines above 42 % of the page height;
//! Pdfium's user space measures from the **bottom** upward, so `y` here is
//! `page_height - top` and the same 42 % rule applies unchanged.
//!
//! The threshold is the **median of the body sizes** — lines over 35 characters — which is
//! what makes "prominent" a property of the book rather than a constant.

use std::sync::OnceLock;

use regex::Regex;

/// One line's typographic facts, in the reference's terms.
#[derive(Debug, Clone, PartialEq)]
pub struct LineFacts {
    pub text: String,
    /// The largest span size on the line.
    pub size: f64,
    pub bold: bool,
    /// Distance from the **top** of the page, in points.
    pub y: f64,
    /// The left edge, in points, from the line's first character (task `00288`).
    ///
    /// **The page text carries no indentation** — measured at **0** blank lines across 91 lines of
    /// *Science of Everyday Things* page 36 — and every paragraph boundary is lost with it. `normalise`
    /// is not the stripper: it unifies line endings and drops control characters, and keeps `\t` per
    /// its own test (`engine/text.rs:55`). The text layer joins each line's characters without the
    /// origin, so the indent survives only beside the baseline: `span_lines` reads
    /// `character.origin()`, which carries x. Recording the edge is what lets an editorial pass tell
    /// a new paragraph from a wrapped line.
    pub x: f64,
}

/// One page's lines and its geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct PageLines {
    /// 0-based physical page index.
    pub page: usize,
    pub height: f64,
    /// The page is a contents list, so it carries no heading of its own.
    pub contents: bool,
    pub lines: Vec<LineFacts>,
}

/// A proposed boundary, with the evidence that produced it.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// 1-based physical page.
    pub physical_page: u32,
    pub title: String,
    pub font_size: f64,
    pub bold: bool,
    pub confidence: String,
}

/// The share of the page a heading may sit above (the reference's 0.42).
const TOP_SHARE: f64 = 0.42;
/// A line longer than this counts toward the body size.
const BODY_LINE_CHARS: usize = 35;
/// The prominence ratio a keyword heading needs to be styled.
const STYLED_RATIO: f64 = 1.18;
/// The prominence ratio a non-keyword heading needs.
const PROMINENT_RATIO: f64 = 1.45;

/// The best heading on each page, and nothing else.
pub fn candidates(pages: &[PageLines]) -> Vec<Candidate> {
    let body_size = median_body_size(pages);
    if body_size <= 0.0 {
        return Vec::new();
    }

    let mut seen_titles: Vec<String> = Vec::new();
    let mut proposed: Vec<Candidate> = Vec::new();

    for page in pages {
        if page.contents {
            continue;
        }

        let choices: Vec<(f64, &LineFacts, String)> = page
            .lines
            .iter()
            .filter_map(|line| score(line, page, body_size, &seen_titles).map(|(score, key)| (score, line, key)))
            .collect();

        // Python's `max` keeps the **first** equally scoring line; `max_by` keeps the last. The
        // order is the page's reading order, so the difference is visible in the output.
        let best = choices.into_iter().fold(None, |best: Option<(f64, &LineFacts, String)>, candidate| match best {
            None => Some(candidate),
            Some(previous) if previous.0 < candidate.0 => Some(candidate),
            Some(previous) => Some(previous),
        });

        if let Some((_, chosen, key)) = best {
            seen_titles.push(key);
            proposed.push(Candidate {
                physical_page: (page.page + 1) as u32,
                title: chosen.text.clone(),
                font_size: chosen.size,
                bold: chosen.bold,
                confidence: "low; typography fallback, review recommended".to_string(),
            });
        }
    }

    proposed
}

/// The median of the body sizes — the reference's `sorted(body_sizes)[len // 2]`.
fn median_body_size(pages: &[PageLines]) -> f64 {
    let mut sizes: Vec<f64> = pages
        .iter()
        .flat_map(|page| page.lines.iter())
        .filter(|line| line.text.chars().count() > BODY_LINE_CHARS && line.size > 0.0)
        .map(|line| line.size)
        .collect();
    sizes.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    sizes.get(sizes.len() / 2).copied().unwrap_or(0.0)
}

/// Score one line against the page and the book's body size, or reject it.
fn score(line: &LineFacts, page: &PageLines, body_size: f64, seen: &[String]) -> Option<(f64, String)> {
    let title = whitespace().replace_all(&line.text, " ").trim().to_string();
    let characters = title.chars().count();
    if !(3..=110).contains(&characters) || !title.chars().any(|character| character.is_alphabetic()) {
        return None;
    }
    if line.y > page.height * TOP_SHARE {
        return None;
    }

    let key = non_word().replace_all(&title.to_lowercase(), " ").trim().to_string();
    if seen.contains(&key) {
        return None;
    }

    let ratio = if body_size > 0.0 { line.size / body_size } else { 0.0 };
    let is_keyword = keyword_heading().is_match(&title);
    let numbered = numbered_heading().captures(&title).and_then(|captures| captures[1].parse::<u32>().ok());
    // Bold footnote and bibliography entries often begin with a number, so only short,
    // strongly styled low-number headings are accepted; long ones are citations.
    let is_numbered = numbered.is_some_and(|number| number <= 30 && characters <= 32 && line.bold && ratio >= 1.4);

    // A chapter marker with an implausible number or length is not a heading.
    let is_keyword = is_keyword && !implausible_chapter(&title);
    let uppercase_marker = marker_word().is_match(&title) && is_uppercase(&title);
    let styled = line.bold || ratio >= STYLED_RATIO || uppercase_marker;
    let is_keyword = is_keyword && styled;

    let accepted = is_keyword || (is_numbered && styled) || (page.page >= 2 && ratio >= PROMINENT_RATIO && line.bold);
    if !accepted {
        return None;
    }

    let base = if is_keyword { 4.0 } else if is_numbered { 3.0 } else { 2.0 };
    Some((base + ratio.min(2.0), key))
}

/// Python's `str.isupper()`: at least one cased character, and every cased one uppercase.
/// `is_alphabetic` stands in for "cased", which differs only on scripts where the two disagree.
fn is_uppercase(text: &str) -> bool {
    let cased: Vec<char> = text.chars().filter(|character| character.is_alphabetic()).collect();
    !cased.is_empty() && cased.iter().all(|character| character.is_uppercase())
}

fn implausible_chapter(title: &str) -> bool {
    let Some(captures) = chapter_marker().captures(title) else { return false };
    let number = captures[1].parse::<u32>().unwrap_or(0);
    title.chars().count() > 75 || number > 40
}

fn whitespace() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r"\s+").expect("a valid pattern"))
}

fn non_word() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r"\W+").expect("a valid pattern"))
}

fn keyword_heading() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| {
        Regex::new(r"(?i)^(?:introduction|preface|foreword|prologue|chapter|part|section|conclusion|epilogue|afterword|appendix|bibliography|references|works cited|index|acknowledg(?:e)?ments|notes)\b").expect("a valid pattern")
    })
}

/// The number is **captured**: the reference reads `numbered_match.group(1)` and rejects a
/// heading over 30 (line 474), so a non-capturing group would leave nothing to test.
fn numbered_heading() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r"^(\d{1,3})(?:\.\d+)*[.)]?\s+[A-Z][^.!?]{1,100}$").expect("a valid pattern"))
}

fn chapter_marker() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r"(?i)^chapter\s+(\d{1,3})\b").expect("a valid pattern"))
}

fn marker_word() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| {
        Regex::new(r"(?i)^(?:chapter|appendix|part)\s+(?:\d+|[ivxlcdm]+|one|two|three|four|five|six|seven|eight|nine|ten)$").expect("a valid pattern")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, size: f64, bold: bool, y: f64) -> LineFacts {
        // The edge is not what these tests measure, so every line sits at the margin.
        LineFacts { text: text.to_string(), size, bold, y, x: 0.0 }
    }

    fn page(page: usize, lines: Vec<LineFacts>) -> PageLines {
        PageLines { page, height: 600.0, contents: false, lines }
    }

    /// A book whose body text is 10 points, so a heading needs to be measurably larger.
    fn body(text: &str) -> LineFacts {
        line(text, 10.0, false, 200.0)
    }

    #[test]
    fn a_keyword_heading_near_the_top_is_a_candidate() {
        let pages = vec![page(0, vec![body(&"x".repeat(60)), line("Introduction", 14.0, false, 40.0)])];
        let proposed = candidates(&pages);
        assert_eq!(proposed.len(), 1);
        assert_eq!(proposed[0].title, "Introduction");
        assert_eq!(proposed[0].physical_page, 1, "the candidate reports a physical page");
    }

    #[test]
    fn a_heading_low_on_the_page_is_not_one() {
        let pages = vec![page(0, vec![body(&"x".repeat(60)), line("Introduction", 14.0, false, 500.0)])];
        assert!(candidates(&pages).is_empty(), "below 42% of the page height");
    }

    #[test]
    fn a_contents_page_carries_no_candidate() {
        let pages = vec![PageLines { page: 0, height: 600.0, contents: true, lines: vec![line("Introduction", 14.0, false, 40.0)] }];
        assert!(candidates(&pages).is_empty());
    }

    #[test]
    fn the_same_heading_title_is_taken_once() {
        let pages = vec![
            page(0, vec![body(&"x".repeat(60)), line("Introduction", 14.0, false, 40.0)]),
            page(1, vec![body(&"y".repeat(60)), line("Introduction", 14.0, false, 40.0)]),
        ];
        assert_eq!(candidates(&pages).len(), 1, "a repeated title is not a second boundary");
    }

    #[test]
    fn a_book_with_no_body_text_has_no_threshold() {
        let pages = vec![page(0, vec![line("Introduction", 14.0, false, 40.0)])];
        assert!(candidates(&pages).is_empty(), "no body size means nothing is prominent");
    }

    #[test]
    fn a_bold_numbered_citation_line_is_not_a_heading() {
        let pages = vec![page(2, vec![
            body(&"x".repeat(60)),
            line("12. Some long citation line that runs on well past thirty characters", 15.0, true, 300.0),
        ])];
        assert!(candidates(&pages).is_empty());
    }

    #[test]
    fn a_prominent_bold_line_past_the_first_pages_is_a_candidate() {
        let pages = vec![page(3, vec![body(&"x".repeat(60)), line("The Ritual of the Order", 16.0, true, 120.0)])];
        assert_eq!(candidates(&pages).len(), 1);
    }

    #[test]
    fn a_high_numbered_heading_is_a_citation_not_a_boundary() {
        // 41 is past the reference's 30, so the numbered rule does not carry it.
        let pages = vec![page(1, vec![body(&"x".repeat(60)), line("41. A short numbered citation", 15.0, true, 200.0)])];
        assert!(candidates(&pages).is_empty());
    }

    #[test]
    fn an_equally_scoring_line_takes_the_first_of_the_page() {
        let pages = vec![page(3, vec![
            body(&"x".repeat(60)),
            line("The First Heading", 16.0, true, 120.0),
            line("The Second Heading", 16.0, true, 120.0),
        ])];
        let proposed = candidates(&pages);
        assert_eq!(proposed.len(), 1);
        assert_eq!(proposed[0].title, "The First Heading", "Python's max keeps the first");
    }
}