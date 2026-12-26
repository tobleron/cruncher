//! Printed pagination and the front/back matter boundaries (task 00249, step 6).
//!
//! Ported from `_python_scripts/processing/crunch.py`:
//!
//! - `_pdf_page_metadata` (line 623) — the whole block, assembled from **explicit** evidence
//!   only: PDF page labels for printed numbering, outline titles and page-leading headings
//!   for back matter. Printed pagination is never inferred, which is the rule the block's own
//!   strings state.
//! - `_printed_page_label` (579), `_first_chapter_entry` (586), `_is_back_matter_title` (596),
//!   `_page_back_matter_title` (614) — the four predicates it reads.
//!
//! The page labels come off Pdfium (`FPDF_GetPageLabel`, exposed as `PdfPage::label`), the
//! same source PyMuPDF's `get_label()` reads.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::{json, Map, Value};

use super::{entries::MapEntry, PageFacts};

/// Chapter 1, only when a title explicitly supports it. Never guessed.
fn first_chapter_entry(entries: &[MapEntry]) -> Option<&MapEntry> {
    entries
        .iter()
        .find(|entry| {
            let title = normalise_title(&entry.title).to_lowercase();
            numbered_chapter().is_match(&title) || bare_one().is_match(&title)
        })
}

/// Explicit back-matter headings only; printed numbering is never inferred from them.
fn is_back_matter_title(title: &str) -> bool {
    let text = separators().replace_all(title, " ").trim().to_lowercase();
    !text.is_empty() && back_matter_patterns().iter().any(|pattern| pattern.is_match(&text))
}

/// A back-matter heading printed at the top of a page, if one is there. Only a small leading
/// block is scanned, because a heading can be on the first line and the rest is body text.
fn page_back_matter_title(text: &str) -> Option<String> {
    text.lines()
        .map(|line| whitespace().replace_all(line, " ").trim().trim_matches(EDGE_CHARS).to_string())
        .filter(|line: &String| !line.is_empty())
        .take(6)
        .find(|line| is_back_matter_title(line))
}

/// Whitespace collapsing — the reference's `normalize_title`.
pub fn normalise_title(title: &str) -> String {
    whitespace().replace_all(title, " ").trim().to_string()
}

/// A printed label, or `None` when the page carries none or none is that far.
fn printed_label(facts: &[PageFacts], pdf_page: u32) -> Option<String> {
    facts
        .get(pdf_page.checked_sub(1)? as usize)
        .and_then(|page| page.label.as_deref())
        .map(str::trim)
        .filter(|label| !label.is_empty())
        .map(str::to_string)
}

/// The `page_numbering` block's PDF-specific facts.
///
/// `entries` is the outline leg's output (1-based start pages); `facts` carries every page's
/// label, text and image count, in physical order.
pub fn page_metadata(facts: &[PageFacts], entries: &[MapEntry], total_pages: u32) -> Map<String, Value> {
    let labels_embedded = facts.iter().any(has_label);
    let first_chapter = first_chapter_entry(entries);
    let content_start = first_chapter.map(|entry| entry.start_page);
    let back_matter_start = content_start.and_then(|start| back_matter_candidates(facts, entries, start).first().and_then(|candidate| candidate["pdf_page"].as_u64()).map(|page| page as u32));
    let content_end = content_start.zip(back_matter_start).map(|(_, back)| back.saturating_sub(1));
    let content_page_count = content_start.zip(content_end).map(|(start, end)| end.saturating_sub(start) + 1);

    let printed_map: Vec<Value> = facts
        .iter()
        .filter(|page| has_label(page))
        .map(|page| json!({ "pdf_page": page.n, "printed_page": page.label.clone().unwrap_or_default() }))
        .collect();
    let unnumbered: Vec<u32> = facts.iter().filter(|page| !has_label(page)).map(|page| page.n).collect();
    let front_matter: Vec<u32> = content_start.map(|start| (1..start).collect()).unwrap_or_default();
    let back_matter_pages: Vec<u32> = back_matter_start.map(|start| (start..=total_pages).collect()).unwrap_or_default();
    let back_matter_titles = content_start.map(|start| back_matter_candidates(facts, entries, start)).unwrap_or_default();

    let mut block = Map::new();
    block.insert("total_pdf_pages".to_string(), json!(total_pages));
    block.insert("original_pdf_page_count".to_string(), json!(total_pages));
    block.insert("pdf_page_index_base".to_string(), json!(1));
    block.insert("content_start_pdf_page".to_string(), json!(content_start));
    block.insert("content_end_pdf_page".to_string(), json!(content_end));
    block.insert("content_page_count".to_string(), json!(content_page_count));
    block.insert("main_content_page_count".to_string(), json!(content_page_count));
    block.insert("content_end_verified".to_string(), json!(content_start.is_some() && content_end.is_some()));
    block.insert(
        "content_end_source".to_string(),
        json!(match (back_matter_start, content_start) {
            (Some(_), Some(_)) => json!("last main-content page before explicit back matter"),
            (None, Some(_)) => json!("last physical PDF page; no explicit back matter detected"),
            _ => Value::Null,
        }),
    );
    block.insert("back_matter_start_pdf_page".to_string(), json!(back_matter_start));
    block.insert("back_matter_pdf_pages".to_string(), json!(back_matter_pages));
    block.insert("back_matter_page_count".to_string(), json!(back_matter_pages.len()));
    block.insert("back_matter_titles".to_string(), json!(back_matter_titles));
    block.insert("back_matter_detection".to_string(), json!("explicit PDF outline titles + page-leading headings; no printed-page inference"));
    block.insert("front_matter_pdf_pages".to_string(), json!(front_matter));
    block.insert("front_matter_page_count".to_string(), json!(content_start.map(|_| front_matter.len())));
    block.insert("first_chapter_title".to_string(), json!(first_chapter.map(|entry| entry.title.clone())));
    block.insert("first_chapter_start_pdf_page".to_string(), json!(first_chapter.map(|entry| entry.start_page)));
    block.insert("first_chapter_title_pdf_page".to_string(), json!(first_chapter.map(|entry| entry.start_page)));
    block.insert("first_chapter_start_printed_page".to_string(), json!(content_start.and_then(|start| printed_label(facts, start))));
    block.insert("first_chapter_title_printed_page".to_string(), json!(content_start.and_then(|start| printed_label(facts, start))));
    // Printed numbering is used only when it is explicitly present in the PDF labels.
    block.insert("printed_page_labels_embedded".to_string(), json!(labels_embedded));
    block.insert("printed_page_map".to_string(), json!(printed_map));
    block.insert("printed_page_offset".to_string(), json!(null));
    block.insert("printed_numbering_restarts".to_string(), json!(null));
    block.insert("printed_page_count".to_string(), json!(null));
    block.insert("unnumbered_pdf_pages".to_string(), json!(labels_embedded.then_some(unnumbered)));
    block.insert("page_labels_embedded".to_string(), json!(labels_embedded));

    block
}

fn has_label(page: &PageFacts) -> bool {
    page.label.as_deref().is_some_and(|label| !label.trim().is_empty())
}

/// The back matter's candidates: outline titles at or past the content start, and
/// page-leading headings from the content start onward. Sorted by page and deduplicated by
/// page, the first candidate kept — the reference's `unique_back_matter` (line 670).
fn back_matter_candidates(facts: &[PageFacts], entries: &[MapEntry], content_start: u32) -> Vec<Value> {
    let mut candidates: Vec<(u32, Value)> = entries
        .iter()
        .filter(|entry| entry.start_page >= content_start && is_back_matter_title(&entry.title))
        .map(|entry| (entry.start_page, json!({ "pdf_page": entry.start_page, "title": entry.title, "source": "PDF outline" })))
        .collect();

    // The reference scans `range(content_start - 1, page_count)` in 0-based indices, which is
    // every physical page from `content_start` onward. Filtering on the page number says the same
    // thing without assuming the facts are contiguous.
    for page in facts.iter().filter(|page| page.n >= content_start) {
        if let Some(title) = page_back_matter_title(&page.text) {
            candidates.push((page.n, json!({ "pdf_page": page.n, "title": title, "source": "page heading" })));
        }
    }

    candidates.sort_by_key(|candidate| candidate.0);

    let mut seen = HashSet::new();
    candidates.into_iter().filter(|(page, _)| seen.insert(*page)).map(|(_, candidate)| candidate).collect()
}

const EDGE_CHARS: &[char] = &[' ', '.', ':', ';', '_', '-', '\t', '\r', '\n'];

/// Back-matter headings, matched against a separator-normalised, case-folded title.
const BACK_MATTER_PATTERNS: &[&str] = &[
    r"^index(?:\b|$)",
    r"^(?:bibliography|bibliographical references)(?:\b|$)",
    r"^(?:references|reference list|works cited)(?:\b|$)",
    r"^(?:endnotes|end notes|footnotes)(?:\b|$)",
    r"^notes(?:\b|$)",
    r"^(?:appendix|appendices)(?:\b|$)",
    r"^glossary(?:\b|$)",
    r"^(?:acknowledgments|acknowledgements)(?:\b|$)",
    r"^(?:back matter|colophon)(?:\b|$)",
    r"^(?:copyright|legal notice|credits|permissions)(?:\b|$)",
    r"^about (?:the )?author(?:\b|$)",
    r"^author(?:s| information)(?:\b|$)",
    r"^contributors(?:\b|$)",
    r"^(?:further|suggested|recommended) reading(?:\b|$)",
];

/// Compiled once, because the back-matter scan runs over every page of every book.
static BACK_MATTER: OnceLock<Vec<Regex>> = OnceLock::new();
static NUMBERED_CHAPTER: OnceLock<Regex> = OnceLock::new();
static BARE_ONE: OnceLock<Regex> = OnceLock::new();
static SEPARATORS: OnceLock<Regex> = OnceLock::new();
static WHITESPACE: OnceLock<Regex> = OnceLock::new();

pub(super) fn back_matter_patterns() -> &'static [Regex] {
    BACK_MATTER.get_or_init(|| BACK_MATTER_PATTERNS.iter().map(|pattern| Regex::new(pattern).expect("a valid pattern")).collect())
}

pub(super) fn numbered_chapter() -> &'static Regex {
    NUMBERED_CHAPTER.get_or_init(|| Regex::new(r"^(chapter|chap\.?)\s+(1|one|i)\b").expect("a valid pattern"))
}

pub(super) fn bare_one() -> &'static Regex {
    BARE_ONE.get_or_init(|| Regex::new(r"^1[.\s]+").expect("a valid pattern"))
}

pub(super) fn separators() -> &'static Regex {
    SEPARATORS.get_or_init(|| Regex::new(r"[\s\.:;_-]+").expect("a valid pattern"))
}

pub(super) fn whitespace() -> &'static Regex {
    WHITESPACE.get_or_init(|| Regex::new(r"\s+").expect("a valid pattern"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(title: &str, start: u32) -> MapEntry {
        MapEntry { title: title.to_string(), level: 0, start_page: start, end_page: start, outline_headings: vec![title.to_string()] }
    }

    fn page(n: u32, text: &str, label: Option<&str>) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr: false, label: label.map(str::to_string), images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    #[test]
    fn a_chapter_one_title_is_the_content_start() {
        let entries = vec![entry("Preface", 3), entry("Chapter 1 — The Start", 9)];
        assert_eq!(first_chapter_entry(&entries).map(|found| found.start_page), Some(9));
    }

    #[test]
    fn a_numbered_heading_is_a_content_start_too() {
        assert_eq!(first_chapter_entry(&[entry("1. The beginning", 5)]).map(|found| found.start_page), Some(5));
    }

    #[test]
    fn a_title_that_merely_mentions_chapters_is_not_one() {
        assert!(first_chapter_entry(&[entry("Chapters of the Order", 2)]).is_none());
    }

    #[test]
    fn the_back_matter_headings_are_matched_explicitly() {
        assert!(is_back_matter_title("Index"));
        assert!(is_back_matter_title("Works Cited"));
        assert!(is_back_matter_title("About the Author"));
        assert!(!is_back_matter_title("The Index of References in Chapter Nine"));
        assert!(!is_back_matter_title("   "));
    }

    #[test]
    fn a_heading_in_the_leading_block_is_found_and_one_below_it_is_not() {
        let page_with = |heading_line: usize| {
            (0..=6)
                .map(|line| if line == heading_line { "Bibliography" } else { "body text that runs on and on" })
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(page_back_matter_title(&page_with(0)).as_deref(), Some("Bibliography"));
        assert_eq!(page_back_matter_title(&page_with(5)).as_deref(), Some("Bibliography"));
        assert_eq!(page_back_matter_title(&page_with(6)), None, "the scan covers the first six lines");
    }

    #[test]
    fn printed_labels_are_read_only_where_they_exist() {
        let facts = vec![page(1, "", Some("i")), page(2, "", Some("  ")), page(3, "", None)];
        assert_eq!(printed_label(&facts, 1).as_deref(), Some("i"));
        assert_eq!(printed_label(&facts, 2), None, "a blank label is no label");
        assert_eq!(printed_label(&facts, 3), None);
        assert_eq!(printed_label(&facts, 9), None, "a page past the document has no label");
    }

    #[test]
    fn titles_are_whitespace_normalised() {
        assert_eq!(normalise_title("  The   River\n\nruns  north "), "The River runs north");
    }

    #[test]
    fn an_outline_heading_past_the_content_start_is_back_matter() {
        let entries = vec![entry("Chapter 1", 5), entry("Index", 200)];
        let facts = vec![page(5, "Chapter One begins here", None), page(200, "Index", None)];
        let block = page_metadata(&facts, &entries, 210);
        assert_eq!(block["content_start_pdf_page"], json!(5));
        assert_eq!(block["back_matter_start_pdf_page"], json!(200));
        assert_eq!(block["content_end_pdf_page"], json!(199));
        assert_eq!(block["content_page_count"], json!(195));
        assert_eq!(block["back_matter_page_count"], json!(11));
        assert_eq!(block["front_matter_page_count"], json!(4));
    }

    #[test]
    fn a_page_leading_heading_is_back_matter_without_an_outline_entry() {
        let facts = vec![page(4, "Chapter One", None), page(60, "Index of names", None)];
        let block = page_metadata(&facts, &[entry("Chapter One", 4)], 70);
        assert_eq!(block["back_matter_start_pdf_page"], json!(60));
        assert_eq!(block["content_end_pdf_page"], json!(59));
        assert_eq!(block["back_matter_titles"][0]["source"], json!("page heading"));
    }

    #[test]
    fn printed_labels_are_reported_only_when_they_are_embedded() {
        let facts = vec![page(1, "text", Some("i")), page(2, "text", None)];
        let block = page_metadata(&facts, &[entry("Chapter One", 1)], 2);
        assert_eq!(block["printed_page_labels_embedded"], json!(true));
        assert_eq!(block["unnumbered_pdf_pages"], json!([2]));
        assert_eq!(block["printed_page_map"], json!([{ "pdf_page": 1, "printed_page": "i" }]));
    }

    #[test]
    fn without_labels_nothing_is_inferred_about_printed_numbering() {
        let facts = vec![page(1, "text", None), page(2, "text", None)];
        let block = page_metadata(&facts, &[], 2);
        assert_eq!(block["printed_page_labels_embedded"], json!(false));
        assert_eq!(block["unnumbered_pdf_pages"], json!(null));
        assert_eq!(block["printed_page_map"], json!([]));
        assert_eq!(block["content_start_pdf_page"], json!(null));
    }
}