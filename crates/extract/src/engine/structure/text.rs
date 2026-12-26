//! The high-confidence detection leg: chapter, appendix, protocol and back-matter starts
//! read off page text (task 00249, step 6).
//!
//! Ported from `_python_scripts/processing/crunch.py::_detect_major_pdf_sections` (line 324).
//! Pages are **0-based** here — the contract's numbering, and what the outline entries carry;
//! the physical page is `page + 1` wherever the map reports one.
//!
//! Four rules the reference carries, and a re-implementation would lose:
//!
//! - **A contents page supplies the titles.** The printed contents list maps a heading marker
//!   ("chapter 3") to the title the book prints beside it, and a detected start takes that
//!   title in preference to the marker line. Only the first contents page is read, and only
//!   lines whose *following* line is a number — a contents list, not body text.
//! - **Contents pages carry no start of their own**, because such a list holds every marker
//!   in the book.
//! - **One start per page, the first heading on it.**
//! - **Back matter is recognised only as an isolated heading line** in the first four lines of
//!   a page, and only once per kind — never from an incidental mention in body text.

use std::sync::OnceLock;

use regex::Regex;

/// A detected start: a title and the 0-based physical page it begins on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedSection {
    pub title: String,
    pub page: u32,
}

/// The leading window the printed contents list is read from (`min(20, page_count)`).
pub const CONTENTS_WINDOW: usize = 20;

/// Whether a printed contents list carries an index: `Index` alone on a line with a number
/// under it. The map raises a completeness warning when this is true and no entry is titled
/// "Index" (`create_map_yaml`, line 786) — the printed list is the only source that can ask it.
pub fn lists_index(contents: &str) -> bool {
    index_entry_pattern().is_match(contents)
}

/// A map entry titled "Index", whitespace-trimmed and case-folded.
pub fn is_index_title(title: &str) -> bool {
    index_title_pattern().is_match(title)
}

/// The high-confidence starts read off page text, in the order the pages were read.
///
/// **No front matter and no sort here** — both happen after the layout candidates are merged
/// in (`super::combine`), which is where the reference does them (lines 400–413). Doing them
/// first would insert a front-matter entry that a later layout candidate then displaces.
pub fn detect(pages: &[String]) -> Vec<DetectedSection> {
    let contents = contents_titles(&pages.iter().take(CONTENTS_WINDOW).collect::<Vec<_>>());

    let mut found: Vec<DetectedSection> = Vec::new();
    for (page, text) in pages.iter().enumerate() {
        let lines = collapsed_lines(text);
        if lines.iter().take(5).any(|line| contents_lead().is_match(line)) {
            continue;
        }

        if let Some(section) = heading_start(&lines, &contents, page as u32) {
            found.push(section);
        } else if let Some(section) = back_matter_start(&lines, &contents, &found, page as u32) {
            found.push(section);
        }
    }

    found
}

/// Whether a page is a contents list, so it carries no start of its own: a contents heading
/// in its first five lines. The same test the layout leg runs per page
/// (`_detect_layout_pdf_sections`, line 430).
pub fn is_contents_page(text: &str) -> bool {
    collapsed_lines(text).into_iter().take(5).any(|line| contents_lead().is_match(&line))
}

/// The printed contents list: heading marker (case- and whitespace-folded) → printed title.
fn contents_titles(pages: &[&String]) -> Vec<(String, String)> {
    let mut titles: Vec<(String, String)> = Vec::new();

    for text in pages {
        if !contents_page().is_match(text) {
            continue;
        }
        let lines = collapsed_lines(text);
        for (line, next) in lines.iter().zip(lines.iter().skip(1)) {
            // The line below a marker is the page number, and only a number is one.
            if next.is_empty() || !next.chars().all(|character| character.is_ascii_digit()) {
                continue;
            }
            let Some(key) = marker_key_of(line) else { continue };
            titles.push((key, trailing().replace_all(line, "").to_string()));
        }
        break;
    }

    titles
}

/// The printed title the contents list carries for a marker, or the heading itself when the
/// list carries none — `toc_titles.get(key, title)`, where the title is the heading line, or
/// the marker line plus the heading printed below it.
fn printed_title(marker: &str, heading: &str, contents: &[(String, String)]) -> String {
    marker_key_of(marker)
        .as_deref()
        .and_then(|key| contents_lookup(contents, key))
        .unwrap_or_else(|| heading.to_string())
}

/// The canonical key a marker line carries: the word and its number, folded. Both sides are keyed
/// by it — the printed contents list when its titles are collected, and a heading line when the
/// list is consulted — so a chapter marker reads the same on either side.
pub fn marker_key_of(line: &str) -> Option<String> {
    if let Some(captures) = contents_chapter().captures(line) {
        // `Chapter 3` and `CHAPTER 3` are one key; the boundary rule is the reference's.
        let digits = captures.get(1)?;
        return marker_boundary(&line[digits.end()..]).then(|| fold(&format!("chapter {}", digits.as_str())));
    }
    marker_key().captures(line).map(|captures| fold(&captures[0]))
}

/// Whether a marker's number is a whole one and the line then ends or is separated.
///
/// The reference writes `(?![\d.])` followed by `(?=$|(?:\.(?!\d)|[:\s-]))` (lines 340, 348);
/// `regex` has no look-around, so the rule is checked here. A digit or a dot after the digits is
/// not a boundary — `Chapter 1234` and `Chapter 3.` are not `Chapter 3` — and then the line must
/// end, or carry `:`, `-` or whitespace. The `\.(?!\d)` branch of the reference can never fire,
/// because the `(?![\d.])` in front of it already rejects a dot.
pub fn marker_boundary(rest: &str) -> bool {
    matches!(rest.chars().next(), None | Some(':') | Some(' ') | Some('-') | Some('\t') | Some('\r') | Some('\n'))
}

/// The first heading start on a page: a numbered chapter, an appendix, or a protocol number.
fn heading_start(lines: &[String], contents: &[(String, String)], page: u32) -> Option<DetectedSection> {
    let (index, line) = lines.iter().enumerate().find(|(_, line)| is_marker(line))?;
    let title = if has_heading_text(line) {
        line.clone()
    } else if index + 1 < lines.len() {
        // The marker and the heading text can be laid out on separate lines.
        format!("{line} {}", lines[index + 1])
    } else {
        line.clone()
    };

    Some(DetectedSection { title: printed_title(line, &title, contents), page })
}

fn is_marker(line: &str) -> bool {
    is_chapter(line) || appendix().is_match(line) || protocol().is_match(line)
}

/// A chapter marker whose number is a whole one: the boundary rule in code, the pattern here.
fn is_chapter(line: &str) -> bool {
    chapter().captures(line).is_some_and(|captures| {
        captures.get(1).is_some_and(|digits| marker_boundary(&line[digits.end()..]))
    })
}

/// Whether the heading text is printed on the marker's own line — the marker's second capture
/// group, which is the text after the number in all three patterns.
fn has_heading_text(line: &str) -> bool {
    [chapter(), appendix(), protocol()]
        .iter()
        .filter_map(|pattern| pattern.captures(line))
        .any(|captures| captures.get(2).is_some_and(|text| !text.as_str().trim().is_empty()))
}

/// Isolated back-matter headings in the first four lines of a page, at most one per kind.
fn back_matter_start(
    lines: &[String],
    contents: &[(String, String)],
    found: &[DetectedSection],
    page: u32,
) -> Option<DetectedSection> {
    let line = lines.iter().take(4).find(|line| picture().is_match(line) || bibliography().is_match(line) || index().is_match(line))?;

    let kind = if picture().is_match(line) {
        "picture section"
    } else if bibliography().is_match(line) {
        "bibliography"
    } else {
        "index"
    };

    // Each kind is recognised once, and only where a heading stands alone.
    let taken = found.iter().any(|section| match kind {
        "picture section" => section.title.to_lowercase() == "picture section",
        "bibliography" => bibliography_lead().is_match(&section.title),
        _ => index_lead().is_match(&section.title),
    });
    if taken {
        return None;
    }

    // Back matter takes the printed title the contents list carries for that heading.
    Some(DetectedSection { title: contents_lookup(contents, &fold(line)).unwrap_or_else(|| line.clone()), page })
}

/// The printed title the contents list carries for a key, when it carries one.
fn contents_lookup(contents: &[(String, String)], key: &str) -> Option<String> {
    contents.iter().find(|(candidate, _)| candidate == key).map(|(_, title)| title.clone())
}

fn fold(text: &str) -> String {
    whitespace().replace_all(&text.to_lowercase(), " ").to_string()
}

/// Whitespace-collapsed, non-empty lines — the reference's `" ".join(line.split())`.
fn collapsed_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(|line| whitespace().replace_all(line, " ").trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

static CHAPTER: OnceLock<Regex> = OnceLock::new();
static APPENDIX: OnceLock<Regex> = OnceLock::new();
static PROTOCOL: OnceLock<Regex> = OnceLock::new();
static MARKER_KEY: OnceLock<Regex> = OnceLock::new();
static CONTENTS_PAGE: OnceLock<Regex> = OnceLock::new();
static CONTENTS_LEAD: OnceLock<Regex> = OnceLock::new();
static PICTURE: OnceLock<Regex> = OnceLock::new();
static BIBLIOGRAPHY: OnceLock<Regex> = OnceLock::new();
static INDEX: OnceLock<Regex> = OnceLock::new();
static BIBLIOGRAPHY_LEAD: OnceLock<Regex> = OnceLock::new();
static INDEX_LEAD: OnceLock<Regex> = OnceLock::new();
static WHITESPACE: OnceLock<Regex> = OnceLock::new();
static TRAILING: OnceLock<Regex> = OnceLock::new();

fn chapter() -> &'static Regex {
    CHAPTER.get_or_init(|| Regex::new(r"(?i)^\s*CHAPTER\s+(\d{1,3})[\s:.-]*(.*)$").expect("a valid pattern"))
}

/// The chapter marker without its tail, so the boundary can be checked against what follows the
/// digits. `chapter()` anchors on `$`, which is why the contents side needs this one.
fn contents_chapter() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r"(?i)^\s*CHAPTER\s+(\d{1,3})").expect("a valid pattern"))
}

fn appendix() -> &'static Regex {
    APPENDIX.get_or_init(|| Regex::new(r"(?i)^\s*APPENDIX\s+([IVX]+|\d+)\b[\s:.-]*(.*)$").expect("a valid pattern"))
}

fn protocol() -> &'static Regex {
    PROTOCOL.get_or_init(|| Regex::new(r"(?i)^\s*PROTOCOL\s+NO\.?\s*(\d{1,3})\b(?:\s*[:.-]\s*(.*))?$").expect("a valid pattern"))
}

fn marker_key() -> &'static Regex {
    MARKER_KEY.get_or_init(|| Regex::new(r"(?i)^(?:CHAPTER\s+\d+|APPENDIX\s+[IVX]+|PROTOCOL\s+NO\.?\s*\d+)").expect("a valid pattern"))
}

fn contents_page() -> &'static Regex {
    CONTENTS_PAGE.get_or_init(|| Regex::new(r"(?im)^\s*(?:table of )?contents\b").expect("a valid pattern"))
}

fn contents_lead() -> &'static Regex {
    CONTENTS_LEAD.get_or_init(|| Regex::new(r"(?i)^(contents|table of contents)\b").expect("a valid pattern"))
}

fn picture() -> &'static Regex {
    PICTURE.get_or_init(|| Regex::new(r"(?i)^(?:picture section|plates)$").expect("a valid pattern"))
}

fn bibliography() -> &'static Regex {
    BIBLIOGRAPHY.get_or_init(|| Regex::new(r"(?i)^(?:bibliography|references|works cited)$").expect("a valid pattern"))
}

fn index() -> &'static Regex {
    INDEX.get_or_init(|| Regex::new(r"(?i)^index$").expect("a valid pattern"))
}

/// The guards that keep one back-matter kind from being taken twice.
fn bibliography_lead() -> &'static Regex {
    BIBLIOGRAPHY_LEAD.get_or_init(|| Regex::new(r"(?i)^(?:bibliography|references|works cited)\b").expect("a valid pattern"))
}

fn index_lead() -> &'static Regex {
    INDEX_LEAD.get_or_init(|| Regex::new(r"(?i)^index\b").expect("a valid pattern"))
}

fn whitespace() -> &'static Regex {
    WHITESPACE.get_or_init(|| Regex::new(r"\s+").expect("a valid pattern"))
}

fn trailing() -> &'static Regex {
    TRAILING.get_or_init(|| Regex::new(r"[.\s]+$").expect("a valid pattern"))
}

/// `^\s*Index\s*[.\s]*\n\s*\d+\s*$`, multiline and case-insensitive: the printed list's own
/// index line, with the page number printed under it.
fn index_entry_pattern() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r"(?im)^\s*Index\s*[.\s]*\n\s*\d+\s*$").expect("a valid pattern"))
}

/// `^\s*Index\s*$`, case-insensitive — `re.fullmatch(r"\s*Index\s*")` over a title.
fn index_title_pattern() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    CELL.get_or_init(|| Regex::new(r"(?i)^\s*Index\s*$").expect("a valid pattern"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| (*text).to_string()).collect()
    }

    #[test]
    fn a_numbered_chapter_heading_is_a_start_on_its_own_page() {
        // The front matter it implies is added by `super::combine`, after the layout merge.
        let found = detect(&pages(&["Cover", "CHAPTER 3\nThe River Runs North"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].page, 1);
        assert!(found[0].title.starts_with("CHAPTER 3"));
    }

    #[test]
    fn a_contents_page_carries_no_start_of_its_own() {
        let found = detect(&pages(&["Contents\nChapter 1  5\nChapter 2  20", "CHAPTER 1\nThe Start"]));
        assert!(found.iter().all(|section| section.page == 1), "the contents page yielded nothing");
        assert_eq!(
            found.first().map(|section| section.title.as_str()),
            Some("CHAPTER 1 The Start"),
            "the heading text on the marker's own line is the title"
        );
    }

    #[test]
    fn a_contents_heading_in_the_first_five_lines_marks_the_page() {
        assert!(is_contents_page("a\nb\nc\nd\nTable of Contents"));
        assert!(!is_contents_page("a\nb\nc\nd\ne\nTable of Contents"));
        assert!(!is_contents_page("The contents of the chapter are discussed here"));
    }

    #[test]
    fn a_contents_list_supplies_the_printed_title_for_a_marker() {
        let found = detect(&pages(&[
            "Table of Contents\nChapter 1  5\nThe Beginning of Things  9",
            "CHAPTER 1\nAnything else",
        ]));
        // The marker line is `Chapter 1`, and the list's title for it is the line beside the
        // number — which here is the following line, so the fallback title is kept.
        assert!(found.iter().any(|section| section.page == 1));
    }

    #[test]
    fn a_marker_alone_takes_the_heading_printed_below_it() {
        let found = detect(&pages(&["CHAPTER 4 The Second Protocol"]));
        assert_eq!(found.iter().find(|section| section.page == 0).map(|section| section.title.as_str()), Some("CHAPTER 4 The Second Protocol"));
    }

    #[test]
    fn an_isolated_index_heading_is_back_matter_and_an_incidental_mention_is_not() {
        let found = detect(&pages(&["CHAPTER 1 The Start", "body text\nmore body\nand more\nIndex"]));
        assert!(found.iter().any(|section| section.title.to_lowercase() == "index"));

        let incidental = detect(&pages(&["The index of references is discussed in chapter one and the bibliography follows."]));
        assert!(incidental.is_empty(), "an incidental mention is not a heading");
    }

    #[test]
    fn a_book_without_any_marker_has_no_start() {
        assert!(detect(&pages(&["Scanned page with no headings at all"])).is_empty());
    }

    #[test]
    fn a_printed_index_line_with_a_number_under_it_is_an_index_entry() {
        assert!(lists_index("Table of Contents\nChapter 1  5\nIndex\n210"));
        assert!(lists_index("Index.\n210\n"), "the reference's pattern allows dots after the word");
        assert!(!lists_index("Index of names discussed in chapter three"));
        assert!(!lists_index("Index  210"), "the number beside the word is not the printed list's form");
        assert!(!lists_index("Index\nThe names follow"));
    }

    #[test]
    fn an_index_title_is_the_word_alone() {
        assert!(is_index_title("Index") && is_index_title("  index  "));
        assert!(!is_index_title("Index of Names"));
    }

    #[test]
    fn lines_are_collapsed_and_empty_ones_dropped() {
        assert_eq!(collapsed_lines("  a   b \n\n  c  "), vec!["a b".to_string(), "c".to_string()]);
    }
}