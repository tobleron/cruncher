//! The published summary pair (task 00244, Phase 5).
//!
//! Two artefacts a summarising run writes per entry: `summaries/summary.json`, the 21-key
//! document, and `summaries/summary.md`, formatted from it by `_format_summary_markdown`.
//! Both live in `crates/summarize` because the markdown is a function of the JSON — reading
//! one back and rendering the other is how a Rust caller can check a published entry without
//! an LLM in the loop.
//!
//! `summary.json` is read as a `Map<String, Value>` for the chapter blocks rather than as a
//! typed struct, because Python's `cs.get('start_pdf_page', cs['page_range'])` distinguishes
//! *missing* from *present-and-null* and only the raw map can. The two print differently:
//! missing falls back to the page range, a null prints `None`.
//!
//! The overview is written by an LLM, so `overall_summary` is data here, never prose this
//! crate produces.

use std::collections::HashMap;

use serde_json::{Map, Value};

/// A chapter block of `summary.json`, keyed as written.
pub type ChapterSummary = Map<String, Value>;

/// The fields `summary.md` reads off the document.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub document: String,
    pub processed_at: String,
    pub total_pages: Value,
    pub total_chapters: Value,
    pub complete: bool,
    pub failed_sections: Vec<Value>,
    pub stopped_reason: Option<String>,
    pub key_topics: Vec<String>,
    pub overall_summary: String,
    pub chapter_summaries: Vec<ChapterSummary>,
}

/// Read `summary.json` as the payload `summary.md` is formatted from.
pub fn parse_summary(document: &str) -> std::io::Result<Summary> {
    let parsed: Value = serde_json::from_slice(document.as_bytes()).map_err(|error| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, format!("summary.json: {error}"))
    })?;
    let object = parsed.as_object().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, "summary.json is not an object")
    })?;
    let text = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_string);
    let list = |key: &str| object.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(Summary {
        document: text("document").unwrap_or_else(|| "Unknown".to_string()),
        processed_at: text("processed_at").unwrap_or_default(),
        total_pages: object.get("total_pages").cloned().unwrap_or(Value::Null),
        total_chapters: object.get("total_chapters").cloned().unwrap_or(Value::Null),
        complete: object.get("complete").and_then(Value::as_bool).unwrap_or(false),
        failed_sections: list("failed_sections"),
        stopped_reason: text("stopped_reason"),
        key_topics: object
            .get("key_topics")
            .and_then(Value::as_array)
            .map(|topics| topics.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default(),
        overall_summary: text("overall_summary").unwrap_or_default(),
        chapter_summaries: object
            .get("chapter_summaries")
            .and_then(Value::as_array)
            .map(|chapters| chapters.iter().filter_map(Value::as_object).cloned().collect())
            .unwrap_or_default(),
    })
}

impl Summary {
    /// The rendered `summary.md`. Every line of it is in the Python source in the same
    /// order: the header, the status flags, Key Topics, the Overview, then one block per
    /// chapter with its PDF page range and summary scope.
    pub fn to_markdown(&self) -> String {
        let mut md = format!(
            "# Summary: {}\n\n**Processed:** {}\n**Pages:** {}\n**Chapters:** {}\n**Status:** {}\n",
            self.document,
            self.processed_at,
            pyvalue(&self.total_pages),
            pyvalue(&self.total_chapters),
            if self.complete { "Complete" } else { "Partial" }
        );
        if !self.failed_sections.is_empty() {
            md += &format!("**Failed sections:** {}\n", self.failed_sections.len());
        }
        if let Some(reason) = &self.stopped_reason {
            md += &format!("**Stopped reason:** {reason}\n");
        }
        md.push('\n');

        if !self.key_topics.is_empty() {
            md += "## Key Topics\n\n";
            for topic in &self.key_topics {
                md += &format!("- {topic}\n");
            }
            md.push('\n');
        }

        if !self.overall_summary.is_empty() {
            md += &format!("## Overview\n\n{}\n\n", self.overall_summary);
        }

        md += "## Chapter Summaries\n\n";
        for chapter in &self.chapter_summaries {
            let title = field_text(chapter, "title").unwrap_or_else(|| "Unknown".to_string());
            let page_range = field_text(chapter, "page_range").unwrap_or_default();
            md += &format!("### {title} (pp. {page_range})\n\n");
            // `cs.get('start_pdf_page', cs['page_range'])`: missing falls back to the range,
            // a null prints as `None`.
            let start = fallback(chapter, "start_pdf_page", "page_range");
            let mut line = format!("**PDF physical pages:** {start}");
            if let Some(end) = chapter.get("end_pdf_page") {
                if !end.is_null() {
                    line += &format!("–{}", pyvalue(end));
                }
            }
            let title_page = fallback(chapter, "title_pdf_page", "unknown");
            let printed = field_text(chapter, "page_range_printed")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| "not inferred".to_string());
            let scope = field_text(chapter, "summary_scope")
                .unwrap_or_else(|| "generated summary; not raw full text".to_string());
            md += &format!(
                "{line}  \n**Title page (PDF):** {title_page}  \n**Printed-page range:** {printed}  \n**Summary scope:** {scope}\n\n{}\n\n",
                field_text(chapter, "summary").unwrap_or_default()
            );
        }
        md
    }
}

/// `map[key]` as text, when the field is present and a string.
fn field_text(chapter: &ChapterSummary, key: &str) -> Option<String> {
    chapter.get(key).and_then(Value::as_str).map(str::to_string)
}

/// `cs.get(key, cs[default])`, printing the value the way an f-string would.
fn fallback(chapter: &ChapterSummary, key: &str, default: &str) -> String {
    match chapter.get(key) {
        None => default.to_string(),
        Some(value) => pyvalue(value),
    }
}

/// A JSON value as Python's f-string `{}` prints it: strings bare, integers decimal,
/// floats `repr`-style, `None` for null, `True`/`False` for booleans.
pub fn pyvalue(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                integer.to_string()
            } else {
                number.as_f64().map(pyfloat).unwrap_or_else(|| number.to_string())
            }
        }
        Value::String(text) => text.clone(),
        other => pyvalue_list(other),
    }
}

/// Python's `repr` of a float: shortest round-trip form, always with a decimal point.
fn pyfloat(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() { "-inf".to_string() } else { "inf".to_string() };
    }
    let mut candidate = format!("{value:?}");
    if !candidate.contains('.') && !candidate.contains('e') && !candidate.contains('E') {
        candidate.push_str(".0");
    }
    candidate
}

fn pyvalue_list(value: &Value) -> String {
    match value {
        Value::Array(items) => format!("[{}]", items.iter().map(pyvalue).collect::<Vec<_>>().join(", ")),
        Value::Object(object) => {
            let entries = object
                .iter()
                .map(|(key, item)| format!("{}: {}", pyvalue(&Value::String(key.clone())), pyvalue(item)))
                .collect::<Vec<_>>();
            format!("{{{}}}", entries.join(", "))
        }
        other => other.to_string(),
    }
}

const STOP_WORDS: &[&str] = &[
    "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
    "from", "is", "are", "was", "were", "this", "that", "these", "those", "it", "its", "as",
    "if", "then", "chapter", "section", "page", "figure", "table", "page", "break",
];

/// Vocabulary cap before sorting, `_extract_topics`' `cap`.
const TOPIC_VOCABULARY_CAP: usize = 50_000;

/// Key topics: `[a-zA-Z]{4,}` in each chunk's title and content, lowercased, stop words
/// dropped, ranked by frequency then alphabetically, the top ten that appear more than once.
///
/// These are deterministic metadata rather than prose, which is why the payload labels them
/// separately from `overall_summary`.
pub fn extract_topics(chunks: &[(String, String)]) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut seen: Vec<String> = Vec::new();
    for (title, content) in chunks {
        for word in ascii_words(&format!("{title} {content}")) {
            if STOP_WORDS.contains(&word.as_str()) {
                continue;
            }
            if !counts.contains_key(&word) {
                seen.push(word.clone());
            }
            *counts.entry(word).or_insert(0) += 1;
            if counts.len() > TOPIC_VOCABULARY_CAP {
                // `most_common(cap)`: keep the most frequent, ties in first-seen order.
                let mut ranked = seen
                    .iter()
                    .map(|word| (word.clone(), counts.get(word).copied().unwrap_or(0)))
                    .collect::<Vec<_>>();
                ranked.sort_by_key(|entry| std::cmp::Reverse(entry.1));
                let kept: Vec<String> = ranked.into_iter().take(TOPIC_VOCABULARY_CAP).map(|(word, _)| word).collect();
                counts = kept.iter().map(|word| (word.clone(), counts[word])).collect();
                seen = kept;
            }
        }
    }
    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    ranked
        .into_iter()
        .take(10)
        .filter(|(_, count)| *count > 1)
        .map(|(word, _)| word)
        .collect()
}

/// `[a-zA-Z]{4,}` — ASCII letters only, at least four, so accented letters split a token.
fn ascii_words(text: &str) -> Vec<String> {
    let mut runs = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            current.push(c);
        } else if current.len() >= 4 {
            runs.push(current.to_lowercase());
            current.clear();
        } else {
            current.clear();
        }
    }
    if current.len() >= 4 {
        runs.push(current.to_lowercase());
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_are_repeated_words_ranked_by_frequency_then_alphabetically() {
        let chunks = vec![
            ("River".to_string(), "the river charter and the river abbey".to_string()),
            ("Charter".to_string(), "the charter of the river".to_string()),
            ("Unique".to_string(), "the abbey once".to_string()),
        ];
        // river four times, charter three, abbey twice; all three repeat.
        assert_eq!(extract_topics(&chunks), vec!["river", "charter", "abbey"]);
        // Stop words and short words never appear.
        let stop = extract_topics(&[("t".to_string(), "the and of chapter break".to_string())]);
        assert!(stop.is_empty());
    }

    #[test]
    fn ascii_words_split_on_non_letters_and_need_four() {
        assert_eq!(ascii_words("river, 42-page abbey café"), vec!["river".to_string(), "page".to_string(), "abbey".to_string()]);
    }

    #[test]
    fn a_number_prints_the_way_python_prints_it() {
        assert_eq!(pyvalue(&serde_json::json!(9)), "9");
        assert_eq!(pyvalue(&serde_json::json!(1.0)), "1.0");
        assert_eq!(pyvalue(&serde_json::json!(null)), "None");
        assert_eq!(pyvalue(&serde_json::json!(true)), "True");
        assert_eq!(pyvalue(&serde_json::json!(["1", 6])), "[1, 6]");
    }

    #[test]
    fn the_markdown_header_reports_the_status_of_the_run() {
        let summary = Summary {
            document: "Alice In Wonderland".to_string(),
            processed_at: "2026-12-14T00:00:00".to_string(),
            total_pages: serde_json::json!(240),
            total_chapters: serde_json::json!(2),
            complete: false,
            failed_sections: vec![serde_json::json!({"title": "Front matter", "error": "timeout"})],
            stopped_reason: Some("time budget of 3600s exceeded at section 3 of 10".to_string()),
            key_topics: vec!["river".to_string()],
            overall_summary: String::new(),
            chapter_summaries: Vec::new(),
        };
        let markdown = summary.to_markdown();
        assert!(markdown.starts_with("# Summary: Alice In Wonderland\n\n**Processed:** 2026-12-14T00:00:00\n**Pages:** 240\n**Chapters:** 2\n**Status:** Partial\n**Failed sections:** 1\n**Stopped reason:** time budget of 3600s exceeded at section 3 of 10\n\n"));
        assert!(markdown.contains("## Key Topics\n\n- river\n\n"));
        assert!(markdown.contains("## Chapter Summaries\n\n"));
        // An empty overview is skipped rather than shown as a heading over nothing.
        assert!(!markdown.contains("## Overview"));
    }

    #[test]
    fn a_missing_pdf_page_falls_back_to_the_page_range_and_a_null_prints_as_none() {
        let chapter: ChapterSummary = Map::from_iter([
            ("title".to_string(), Value::String("River".to_string())),
            ("page_range".to_string(), Value::String("1-6".to_string())),
            ("start_pdf_page".to_string(), Value::Null),
            ("summary".to_string(), Value::String("the river charter".to_string())),
        ]);
        let summary = Summary {
            document: "D".to_string(),
            processed_at: "now".to_string(),
            total_pages: serde_json::json!(6),
            total_chapters: serde_json::json!(1),
            complete: true,
            failed_sections: Vec::new(),
            stopped_reason: None,
            key_topics: Vec::new(),
            overall_summary: String::new(),
            chapter_summaries: vec![chapter],
        };
        let markdown = summary.to_markdown();
        assert!(markdown.contains("### River (pp. 1-6)\n\n**PDF physical pages:** None  \n**Title page (PDF):** unknown  \n**Printed-page range:** not inferred  \n**Summary scope:** generated summary; not raw full text\n\nthe river charter\n\n"), "{markdown}");
    }

    #[test]
    fn a_parsed_payload_renders_what_the_pipeline_wrote() {
        let document = serde_json::json!({
            "document": "Exposing the Dream World",
            "processed_at": "2026-12-13T12:00:00",
            "total_pages": 120,
            "total_chapters": 1,
            "complete": true,
            "failed_sections": [],
            "stopped_reason": null,
            "key_topics": ["dream", "world"],
            "overall_summary": "David Icke argues the world is a dream.",
            "chapter_summaries": [{
                "title": "Front matter",
                "page_range": "1-6",
                "start_pdf_page": 1,
                "end_pdf_page": 6,
                "title_pdf_page": 1,
                "page_range_printed": null,
                "summary_scope": "generated summary of this chunk/section; not raw full text",
                "summary": "An introduction.",
            }],
        });
        let parsed = parse_summary(&document.to_string()).expect("parses");
        let markdown = parsed.to_markdown();
        assert!(markdown.contains("### Front matter (pp. 1-6)\n\n**PDF physical pages:** 1–6  \n**Title page (PDF):** 1  \n**Printed-page range:** not inferred  \n"));
        assert!(markdown.contains("## Overview\n\nDavid Icke argues the world is a dream.\n\n"));
    }
}