//! Turning an archive entry into a citation (task 00244, Phase 4).
//!
//! Port of `_python_scripts/chat/citation.py`: the metadata and page-range code that answers
//! "how many pages?" deterministically and labels where an answer came from, plus the
//! chapter-summary lookup the evidence ladder reads.
//!
//! Page kinds stay distinct throughout: PDF_PHYSICAL_PAGE, PRINTED_PAGE, CONTENT_PAGE,
//! ACTUAL_PAGE_RANGE, SUMMARY_PAGE_RANGE and CHUNK_PAGE_RANGE are six different numbers,
//! and no function here invents one from another.
//!
//! **The seam.** `book_metadata` counts `original.pdf` with PyMuPDF on the Python side;
//! there is no PDF page counter in the migration yet, so the page count arrives as an
//! argument — the caller supplies the extraction contract's `page_count`, or `None`, and
//! `page_count_source` says which of the three records the figure came from. Nothing is
//! silently repaired when the records disagree: the mismatch is listed and the figure is
//! marked unverified.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value};

/// The note the metadata carries about the six page kinds.
pub const PAGE_KIND_NOTE: &str = "PDF_PHYSICAL_PAGE, PRINTED_PAGE, CONTENT_PAGE, \
ACTUAL_PAGE_RANGE, SUMMARY_PAGE_RANGE, CHUNK_PAGE_RANGE are distinct.";

/// The scope statement the summary ledger carries.
pub const SUMMARY_SCOPE: &str = "complete generated chapter-summary ledger; lossy; not raw full text";

/// One generated chapter summary of the entry, as the evidence ladder reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChapterSummaryMap {
    pub by_file: Vec<(String, String)>,
    pub by_title: Vec<(String, String)>,
}

impl ChapterSummaryMap {
    pub fn summary_for_file(&self, file: &str) -> Option<&str> {
        self.by_file.iter().find(|(name, _)| name == file).map(|(_, summary)| summary.as_str())
    }

    pub fn summary_for_title(&self, title: &str) -> Option<&str> {
        let wanted = title.trim().to_lowercase();
        self.by_title
            .iter()
            .find(|(name, _)| *name == wanted)
            .map(|(_, summary)| summary.as_str())
    }
}

/// The entry's generated `summaries/summary.json`, or an empty object when it is absent.
pub fn read_summary(entry: &crate::entry::ArchiveEntry) -> Value {
    entry
        .read_text("summaries/summary.json")
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(|value| value.is_object())
        .unwrap_or_else(|| Value::Object(Map::new()))
}

/// The entry's `map.yaml`, or an empty object when it is absent or unreadable.
pub fn read_map(entry: &crate::entry::ArchiveEntry) -> Value {
    entry
        .read_text("map.yaml")
        .and_then(|text| serde_yaml::from_str::<serde_yaml::Value>(&text).ok())
        .and_then(|yaml| serde_json::to_value(yaml).ok())
        .filter(|value| value.is_object())
        .unwrap_or_else(|| Value::Object(Map::new()))
}

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.get(key)
}

fn integer(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64(),
        _ => None,
    }
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

/// The generated summary ledger, keyed by chunk file and by casefolded title.
pub fn chapter_summary_map(summary: &Value) -> ChapterSummaryMap {
    let mut by_file = Vec::new();
    let mut by_title = Vec::new();
    let Some(Value::Array(chapters)) = field(summary, "chapter_summaries") else {
        return ChapterSummaryMap::default();
    };
    for chapter in chapters.iter().filter(|chapter| chapter.is_object()) {
        let Some(summary_text) = field(chapter, "summary").and_then(Value::as_str) else {
            continue;
        };
        let summary_text = summary_text.trim();
        if summary_text.is_empty() {
            continue;
        }
        // `Path(str(chapter["chunk_file"])).name`: the ledger can carry a path, and the lookup
        // is against a chunk file name.
        if let Some(file) = field(chapter, "chunk_file").and_then(text) {
            let name = std::path::Path::new(&file)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or(file);
            by_file.push((name, summary_text.to_string()));
        }
        if let Some(title) = field(chapter, "title").and_then(text) {
            by_title.push((title.to_lowercase(), summary_text.to_string()));
        }
    }
    ChapterSummaryMap { by_file, by_title }
}

// --- the page-count question -------------------------------------------------

fn chapter_word_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"(?i)\b(chapter|section)\b").expect("the chapter pattern compiles"))
}

fn total_word_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"(?i)\b(total|book|pdf|document)\b").expect("the total pattern compiles"))
}

fn page_count_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(concat!(
            r"(?i)(\bhow many pages\b|\bnumber of pages\b|\btotal pages\b|\bpage count\b|",
            r"\bhow long.*\bpages?\b|\blast page\b|\bwhat.*\blast page\b|",
            r"\btotal number of pages\b|\bpages in (?:the |this )?(?:book|pdf|document)\b)",
        ))
        .expect("the page-count pattern compiles")
    })
}

/// True for a total-page question; chapter and section counts are answered from the map.
pub fn is_page_count_question(question: &str) -> bool {
    let question = question.trim().to_lowercase();
    if question.is_empty() {
        return false;
    }
    if chapter_word_regex().is_match(&question) && !total_word_regex().is_match(&question) {
        return false;
    }
    page_count_regex().is_match(&question)
}

// --- book metadata -----------------------------------------------------------

/// The authoritative metadata one document carries.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BookMetadata {
    pub document: String,
    pub document_title: String,
    pub original_pdf_page_count: Option<u32>,
    pub total_pdf_pages: Option<u32>,
    pub map_total_pages: Option<u32>,
    pub summary_total_pages: Option<u32>,
    pub page_count_source: String,
    pub page_count_mismatch: Vec<String>,
    pub page_count_verified: bool,
    pub pdf_page_index_base: i64,
    pub content_start_pdf_page: Option<i64>,
    pub content_end_pdf_page: Option<i64>,
    pub content_page_count: Option<i64>,
    pub main_content_page_count: Option<i64>,
    pub front_matter_page_count: Option<i64>,
    pub back_matter_page_count: Option<i64>,
    pub first_chapter_title: Option<String>,
    pub first_chapter_start_pdf_page: Option<i64>,
    pub first_chapter_title_pdf_page: Option<i64>,
    pub first_chapter_start_printed_page: Option<i64>,
    pub first_chapter_title_printed_page: Option<i64>,
    pub printed_page_labels_embedded: Option<bool>,
    pub printed_page_offset: Option<i64>,
    pub printed_numbering_restarts: Option<i64>,
    pub printed_page_count: Option<i64>,
    pub printed_page_map: Value,
    pub unnumbered_pdf_pages: Value,
    pub page_numbering: Value,
    pub page_numbering_note: &'static str,
    pub summary_available: bool,
    pub summary_scope: &'static str,
    pub raw_text_available: bool,
    pub chapter_map: Vec<Value>,
    pub summary_map: Vec<Value>,
    pub page_numbering_source: &'static str,
}
 
/// Build the metadata for one entry. `original_pdf_pages` is the count the PDF engine
/// reported for the archived original — `None` when it is not a PDF, or when the count
/// could not be read.
pub fn book_metadata(entry: &crate::entry::ArchiveEntry, original_pdf_pages: Option<u32>) -> BookMetadata {
    let map = read_map(entry);
    let summary = read_summary(entry);
    let page_numbering = field(&map, "page_numbering")
        .filter(|value| value.is_object())
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    let summary_metadata = field(&summary, "document_metadata")
        .filter(|value| value.is_object())
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));

    let map_total = first_number(field(&map, "total_pdf_pages")).or_else(|| first_number(field(&map, "total_pages")));
    let summary_total = first_number(field(&summary, "total_pdf_pages"))
        .or_else(|| first_number(field(&summary, "total_pages")));
    let total_pdf_pages = original_pdf_pages.or(map_total.map(|value| value as u32)).or(summary_total.map(|value| value as u32));

    let mut mismatches: Vec<String> = Vec::new();
    if let Some(original) = original_pdf_pages {
        if let Some(map_total) = map_total {
            if map_total != original as i64 {
                mismatches.push(format!("map total={map_total}, original.pdf={original}"));
            }
        }
        if let Some(summary_total) = summary_total {
            if summary_total != original as i64 {
                mismatches.push(format!("summary total={summary_total}, original.pdf={original}"));
            }
        }
    }
    if let (Some(map_total), Some(summary_total)) = (map_total, summary_total) {
        if map_total != summary_total {
            mismatches.push(format!("map total={map_total}, summary total={summary_total}"));
        }
    }

    let page_count_source = if original_pdf_pages.is_some() {
        "original.pdf"
    } else if map_total.is_some() {
        "map.yaml"
    } else if summary_total.is_some() {
        "summary.json"
    } else {
        "unknown"
    }
        .to_string();

    let summary_units: Vec<&Value> = field(&summary, "chapter_summaries")
        .and_then(Value::as_array)
        .map(|chapters| chapters.iter().filter(|value| value.is_object()).collect())
        .unwrap_or_default();
    let raw_chapter_map: Vec<Value> = field(&map, "entries")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| field(&summary, "chapter_map").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    let chapter_map = enrich_chapter_map(&raw_chapter_map, &summary_units);

    let content_start = first_number(field(&page_numbering, "content_start_pdf_page"))
        .or_else(|| first_number(field(&summary_metadata, "content_start_pdf_page")));
    let content_end = first_number(field(&page_numbering, "content_end_pdf_page"))
        .or_else(|| first_number(field(&summary_metadata, "content_end_pdf_page")));
    let content_page_count = match (content_start, content_end) {
        (Some(start), Some(end)) => Some(end - start + 1),
        _ => first_number(field(&page_numbering, "content_page_count")),
    };

    let index_base = first_number(field(&page_numbering, "pdf_page_index_base"))
        .or_else(|| first_number(field(&summary_metadata, "pdf_page_index_base")))
        .unwrap_or(1);

    let labels_embedded = field(&page_numbering, "printed_page_labels_embedded")
        .and_then(Value::as_bool)
        .or_else(|| field(&page_numbering, "page_labels_embedded").and_then(Value::as_bool));

    BookMetadata {
        document: entry.document().to_string(),
        document_title: field(&summary, "document")
            .and_then(text)
            .or_else(|| field(&map, "document").and_then(text))
            .unwrap_or_else(|| entry.document().to_string()),
        original_pdf_page_count: original_pdf_pages,
        total_pdf_pages,
        map_total_pages: map_total.map(|value| value as u32),
        summary_total_pages: summary_total.map(|value| value as u32),
        page_count_source,
        page_count_verified: original_pdf_pages.is_some() && mismatches.is_empty(),
        page_count_mismatch: mismatches,
        pdf_page_index_base: index_base,
        content_start_pdf_page: content_start,
        content_end_pdf_page: content_end,
        content_page_count,
        main_content_page_count: first_number(field(&page_numbering, "main_content_page_count")),
        front_matter_page_count: first_number(field(&page_numbering, "front_matter_page_count")),
        back_matter_page_count: first_number(field(&page_numbering, "back_matter_page_count")),
        first_chapter_title: field(&page_numbering, "first_chapter_title").and_then(text),
        first_chapter_start_pdf_page: first_number(field(&page_numbering, "first_chapter_start_pdf_page")),
        first_chapter_title_pdf_page: first_number(field(&page_numbering, "first_chapter_title_pdf_page")),
        first_chapter_start_printed_page: first_number(field(&page_numbering, "first_chapter_start_printed_page")),
        first_chapter_title_printed_page: first_number(field(&page_numbering, "first_chapter_title_printed_page")),
        printed_page_labels_embedded: labels_embedded,
        printed_page_offset: first_number(field(&page_numbering, "printed_page_offset")),
        printed_numbering_restarts: first_number(field(&page_numbering, "printed_numbering_restarts")),
        printed_page_count: first_number(field(&page_numbering, "printed_page_count")),
        printed_page_map: field(&page_numbering, "printed_page_map").cloned().unwrap_or(Value::Array(Vec::new())),
        unnumbered_pdf_pages: field(&page_numbering, "unnumbered_pdf_pages").cloned().unwrap_or(Value::Null),
        page_numbering,
        page_numbering_note: PAGE_KIND_NOTE,
        summary_available: summary.is_object() && !summary.as_object().is_some_and(Map::is_empty),
        summary_scope: SUMMARY_SCOPE,
        raw_text_available: entry.has_chunks(),
        chapter_map,
        summary_map: summary_ledger(&summary_units),
        page_numbering_source: "PDF labels only if embedded; printed numbering is not inferred",
    }
}

fn first_number(value: Option<&Value>) -> Option<i64> {
    value.and_then(integer)
}

/// Attach what the summary ledger knows about each map entry, by casefolded title.
fn enrich_chapter_map(entries: &[Value], summaries: &[&Value]) -> Vec<Value> {
    let enriched: Vec<Value> = entries
        .iter()
        .filter(|value| value.is_object())
        .map(|entry| {
            let mut item = entry.clone();
            let title = field(entry, "title")
                .and_then(text)
                .map(|title| title.to_lowercase())
                .unwrap_or_default();
            if let Some(matching) = summaries.iter().find(|chapter| {
                field(chapter, "title").and_then(text).map(|title| title.to_lowercase()) == Some(title.clone())
            }) {
                if let Some(object) = item.as_object_mut() {
                    object.insert("summary_available".to_string(), Value::Bool(true));
                    object.insert(
                        "summary_scope".to_string(),
                        field(matching, "summary_scope")
                            .and_then(text)
                            .unwrap_or_else(|| "generated summary; not raw full text".to_string())
                            .into(),
                    );
                    object.insert(
                        "summary_page_range_pdf".to_string(),
                        field(matching, "page_range_pdf")
                            .cloned()
                            .or_else(|| field(matching, "page_range").cloned())
                            .unwrap_or(Value::Null),
                    );
                    object.insert(
                        "summary_page_range_printed".to_string(),
                        field(matching, "page_range_printed").cloned().unwrap_or(Value::Null),
                    );
                    object.insert(
                        "raw_text_available".to_string(),
                        field(matching, "raw_text_available")
                            .and_then(Value::as_bool)
                            .map(Value::Bool)
                            .unwrap_or(Value::Bool(true)),
                    );
                }
            }
            item
        })
        .collect();
    if enriched.is_empty() {
        entries.to_vec()
    } else {
        enriched
    }
}

fn summary_ledger(units: &[&Value]) -> Vec<Value> {
    units
        .iter()
        .map(|unit| {
            let mut ledger = Map::new();
            for key in [
                "title", "start_pdf_page", "end_pdf_page", "title_pdf_page", "title_printed_page",
                "start_printed_page", "end_printed_page",
            ] {
                ledger.insert(key.to_string(), field(unit, key).cloned().unwrap_or(Value::Null));
            }
            ledger.insert(
                "summary_page_range_pdf".to_string(),
                field(unit, "page_range_pdf")
                    .cloned()
                    .or_else(|| field(unit, "page_range").cloned())
                    .unwrap_or(Value::Null),
            );
            ledger.insert(
                "summary_page_range_printed".to_string(),
                field(unit, "page_range_printed").cloned().unwrap_or(Value::Null),
            );
            ledger.insert(
                "summary_available".to_string(),
                field(unit, "summary_available").and_then(Value::as_bool).map(Value::Bool).unwrap_or(Value::Bool(true)),
            );
            ledger.insert(
                "summary_scope".to_string(),
                field(unit, "summary_scope").cloned().unwrap_or(Value::Null),
            );
            ledger.insert(
                "raw_text_available".to_string(),
                field(unit, "raw_text_available").and_then(Value::as_bool).map(Value::Bool).unwrap_or(Value::Bool(true)),
            );
            Value::Object(ledger)
        })
        .collect()
}

// --- the deterministic page-count answer -------------------------------------

/// One document's line of a page-count answer.
#[derive(Debug, Clone, PartialEq)]
pub struct PageCountSource {
    pub document: String,
    pub document_title: String,
    pub chunk: String,
    pub pages: Option<[u32; 2]>,
    pub title: String,
    pub excerpt: String,
    pub match_kind: &'static str,
    pub page_range: String,
}

/// A deterministic page-count answer, without retrieving or asking the model.
pub fn page_count_payload(metadata: &[BookMetadata]) -> (String, Vec<PageCountSource>) {
    let mut answers: Vec<String> = Vec::new();
    let mut sources: Vec<PageCountSource> = Vec::new();
    for item in metadata {
        let printed_total = item.printed_page_count;
        let content_count = item.content_page_count.or(item.main_content_page_count);
        let answer = match item.total_pdf_pages {
            None => format!(
                "{}: could not verify total PDF pages from original.pdf, map.yaml, or summary.json.",
                item.document_title
            ),
            Some(total) => {
                let mut answer = format!(
                    "{}: {total} physical PDF pages; last physical PDF page is {total}.",
                    item.document_title
                );
                if let Some(count) = content_count {
                    answer += &format!(" Main-content count (separate from total PDF pages): {count}.");
                }
                answer += &format!(
                    " Printed-page total: {}.",
                    printed_total
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "not inferred/unknown".to_string())
                );
                if printed_total.is_some() || item.printed_page_labels_embedded == Some(true) {
                    answer += " Printed numbering is separate from PDF physical pagination.";
                }
                if !item.page_count_mismatch.is_empty() {
                    answer += &format!(" METADATA MISMATCH: {}.", item.page_count_mismatch.join("; "));
                }
                answer
            }
        };
        let total = item.total_pdf_pages;
        answers.push(answer.clone());
        sources.push(PageCountSource {
            document: item.document.clone(),
            document_title: item.document_title.clone(),
            chunk: "original.pdf + map.yaml".to_string(),
            pages: total.map(|value| [1, value]),
            title: item.document_title.clone(),
            excerpt: answer,
            match_kind: "deterministic-page-count",
            page_range: total.map(|value| format!("1-{value}")).unwrap_or_else(|| "not available".to_string()),
        });
    }
    (answers.join("\n"), sources)
}

// --- page-range normalisation ------------------------------------------------

fn range_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)^(\d+)\s*(?:[-–—]|to)\s*(\d+)$").expect("the range pattern compiles")
    })
}

/// Normalise a summary's in-book page range without inventing page data.
pub fn summary_page_range(value: &Value) -> String {
    if value.is_null() {
        return "not available".to_string();
    }
    if let Some(pair) = value.as_array().filter(|pair| pair.len() >= 2) {
        if let (Some(start), Some(end)) = (integer(&pair[0]), integer(&pair[1])) {
            return format!("{start}-{end}");
        }
        return value.to_string();
    }
    let trimmed = value.as_str().unwrap_or("").trim();
    if trimmed.is_empty() {
        "not available".to_string()
    } else {
        trimmed.to_string()
    }
}

/// `[start, end]` physical pages for a citation when a range is numeric.
pub fn summary_pages(value: &Value) -> Option<[u32; 2]> {
    if let Some(pair) = value.as_array().filter(|pair| pair.len() >= 2) {
        let start = integer(&pair[0])?;
        let end = integer(&pair[1])?;
        return Some([start as u32, end as u32]);
    }
    let text = value.as_str().unwrap_or("").trim().to_string();
    if let Some(captures) = range_regex().captures(&text) {
        return Some([captures[1].parse().ok()?, captures[2].parse().ok()?]);
    }
    if !text.is_empty() && text.chars().all(|c| c.is_ascii_digit()) {
        let page: u32 = text.parse().ok()?;
        return Some([page, page]);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_count_question_is_recognised_and_a_chapter_question_is_not() {
        assert!(is_page_count_question("How many pages does the book have?"));
        assert!(is_page_count_question("What is the total page count?"));
        assert!(!is_page_count_question("How many chapters are there?"));
        assert!(!is_page_count_question("How many chapters and what are their page ranges?"));
        assert!(!is_page_count_question(""));
    }

    #[test]
    fn a_page_range_normalises_without_inventing_pages() {
        assert_eq!(summary_page_range(&Value::Array(vec![Value::from(3), Value::from(9)])), "3-9");
        assert_eq!(summary_page_range(&Value::Null), "not available");
        assert_eq!(summary_page_range(&Value::String("12-18".to_string())), "12-18");
        assert_eq!(summary_pages(&Value::String("pp. 12-18".to_string())), None);
        assert_eq!(summary_pages(&Value::String("12-18".to_string())), Some([12, 18]));
        assert_eq!(summary_pages(&Value::String("7".to_string())), Some([7, 7]));
    }
}