//! The outline's second leg (task 00249, step 6): what the embedded bookmarks miss, and
//! which of them are false.
//!
//! Ported from `_python_scripts/processing/crunch.py`:
//!
//! - `_section_identity` (251) — a numbered chapter or appendix identified by number, so
//!   duplicate evidence is not merged twice.
//! - `_validate_outline_destinations` (258) — a bookmark whose title has no text support at a
//!   dense destination page is rejected as a likely false boundary; a title only partly
//!   supported is recorded as unverified and kept.
//! - `extract_pdf_outline`'s merge (line 220) — the embedded outline stays primary and the
//!   detected starts are appended where neither the page nor the identity is taken.
//!
//! [`text`] carries the high-confidence detection and [`typography`] the fallback; [`layout`] is the
//! model's own reading, and it is read **first** (task `00336`, leg 4). This module is the rules that join
//! whichever of the three ran to the embedded outline.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{json, Value};

use crate::OutlineEntry;

pub mod layout;
pub mod runin;
pub mod text;
pub mod typography;

pub use runin::RunInSection;
pub use text::DetectedSection;
pub use typography::Candidate;

/// A numbered major section, identified by its number: `chapter:12`, `appendix:3`.
pub fn section_identity(title: &str) -> Option<String> {
    let captures = numbered_section().captures(title)?;
    let number = captures.get(2)?;
    crate::engine::structure::text::marker_boundary(&title[number.end()..])
        .then(|| format!("{}:{}", captures.get(1).map(|word| word.as_str()).unwrap_or_default().to_lowercase(), number.as_str()))
}

/// Words that carry no evidence of their own in a heading check.
const STOP_WORDS: &[&str] = &["chapter", "appendix", "section", "part", "the", "and", "for", "of", "to", "a", "an"];

/// Titles that name the book's furniture rather than a chapter.
const METADATA_LABELS: &[&str] = &[
    "front cover", "back cover", "cover", "contents", "table of contents",
    "picture section", "index", "bibliography", "references", "works cited",
];

/// A destination page carrying more than this many characters is "dense".
const DENSE_PAGE_CHARS: usize = 100;

/// What the destination check decided, in the shape the map reports.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Validation {
    /// The bookmarks kept — the accepted ones.
    pub accepted: Vec<OutlineEntry>,
    /// Kept-out bookmarks, with the reason and the action taken.
    pub rejected: Vec<Value>,
    /// Kept bookmarks whose title was only partly supported.
    pub unverified: Vec<Value>,
}

/// Check every bookmark against the text at its destination and the pages beside it.
pub fn validate(entries: &[OutlineEntry], pages: &[String]) -> Validation {
    let mut validation = Validation::default();

    for entry in entries {
        let page = entry.page.max(0) as usize;
        let terms = heading_terms(&entry.title);
        let mut nearby = pages.iter().enumerate().skip(page.saturating_sub(1)).take(3);
        let evidence: Vec<String> = terms
            .iter()
            .filter(|term| nearby.any(|(_, text)| tokens(text).contains(term)))
            .cloned()
            .collect();

        let keep = terms.is_empty()
            || METADATA_LABELS.contains(&entry.title.trim().to_lowercase().as_str())
            || !evidence.is_empty()
            || pages.get(page).map(|text| text.trim().chars().count()).unwrap_or(0) <= DENSE_PAGE_CHARS;

        if keep {
            validation.accepted.push(entry.clone());
            if !evidence.is_empty() && evidence.len() < terms.len() {
                validation.unverified.push(json!({
                    "title": entry.title,
                    "physical_page": entry.page + 1,
                    "matched_terms": evidence,
                    "expected_terms": terms,
                }));
            }
        } else {
            validation.rejected.push(json!({
                "title": entry.title,
                "physical_page": entry.page + 1,
                "reason": "title terms absent from the destination and adjacent pages; dense text page",
                "action": "boundary omitted; its source text remains in neighboring chunks",
            }));
        }
    }

    validation
}

/// The words a heading is checked by: alphanumeric, not a stop word, not a bare number.
fn heading_terms(title: &str) -> Vec<String> {
    tokens(&title.to_lowercase())
        .into_iter()
        .filter(|term| !STOP_WORDS.contains(&term.as_str()) && !term.chars().all(|character| character.is_ascii_digit()))
        .collect()
}

/// The reference casefolds before it finds (`re.findall(r"[a-z0-9]+", …casefold())`), so the
/// folding is here: a capital letter would otherwise split the word it opens.
fn tokens(text: &str) -> Vec<String> {
    token_pattern().find_iter(&text.to_lowercase()).map(|token| token.as_str().to_string()).collect()
}

/// The reference's merge inside `_detect_major_pdf_sections` (lines 400–413): the explicit
/// page-text starts first, then any layout candidate on a page none of them took, then the
/// front matter the first start implies, then physical order.
///
/// **Front matter comes last and once.** The reference checks it twice — before the layout
/// merge and again after — guarded by "no entry titled Front matter", because a layout
/// candidate can start on page 0 and then no front matter exists. Doing it before the merge
/// would keep an entry the merge contradicts.
pub fn combine(starts: Vec<DetectedSection>, layout: &[Candidate]) -> Vec<DetectedSection> {
    let mut found = starts;
    let mut taken: Vec<u32> = found.iter().map(|section| section.page).collect();

    for candidate in layout {
        // The candidate's page is 1-based; the outline's is 0-based.
        let page = candidate.physical_page.saturating_sub(1);
        if taken.contains(&page) {
            continue;
        }
        taken.push(page);
        found.push(DetectedSection { title: candidate.title.clone(), page });
    }

    if found.first().is_some_and(|section| section.page > 0) && !found.iter().any(|section| section.title == "Front matter") {
        found.push(DetectedSection { title: "Front matter".to_string(), page: 0 });
    }

    // Stable, as Python's sort is: two starts on one page keep their read order.
    found.sort_by_key(|section| section.page);
    found
}

/// The embedded outline stays primary; detected starts are appended where nothing is taken.
///
/// Returns the merged outline and the supplemental starts, each with the confidence the
/// reference records for them.
pub fn supplement(embedded: &[OutlineEntry], detected: &[DetectedSection]) -> (Vec<OutlineEntry>, Vec<Value>) {
    if embedded.is_empty() {
        return (
            detected.iter().map(|section| OutlineEntry { level: 0, title: section.title.clone(), page: section.page as i32 }).collect(),
            Vec::new(),
        );
    }

    let mut merged = embedded.to_vec();
    let mut pages: Vec<i32> = merged.iter().map(|entry| entry.page).collect();
    let mut identities: Vec<String> = merged.iter().filter_map(|entry| section_identity(&entry.title)).collect();
    let mut supplemented: Vec<Value> = Vec::new();

    for section in detected {
        let page = section.page as i32;
        let identity = section_identity(&section.title);

        if pages.contains(&page) || identity.as_deref().is_some_and(|identity| identities.contains(&identity.to_string())) {
            continue;
        }

        merged.push(OutlineEntry { level: 0, title: section.title.clone(), page });
        pages.push(page);
        if let Some(identity) = identity {
            identities.push(identity);
        }
        supplemented.push(json!({
            "physical_page": page + 1,
            "title": section.title,
            "confidence": "text/layout candidate; review against source",
        }));
    }

    (merged, supplemented)
}

static NUMBERED_SECTION: OnceLock<Regex> = OnceLock::new();

/// The numbered section marker. The reference's `(?![\d.])` and `(?=$|(?:\.(?!\d)|[:\s-]))` are
/// checked by [`crate::engine::structure::text::marker_boundary`], because `regex` has none.
fn numbered_section() -> &'static Regex {
    NUMBERED_SECTION.get_or_init(|| Regex::new(r"(?i)^\s*(chapter|appendix)\s+(\d{1,3})").expect("a valid pattern"))
}

static TOKENS: OnceLock<Regex> = OnceLock::new();

fn token_pattern() -> &'static Regex {
    TOKENS.get_or_init(|| Regex::new(r"[a-z0-9]+").expect("a valid pattern"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(level: i32, title: &str, page: i32) -> OutlineEntry {
        OutlineEntry { level, title: title.to_string(), page }
    }

    #[test]
    fn a_numbered_chapter_is_identified_by_its_number() {
        assert_eq!(section_identity("Chapter 12 — The River").as_deref(), Some("chapter:12"));
        assert_eq!(section_identity("APPENDIX 3: Rituals").as_deref(), Some("appendix:3"));
        assert_eq!(section_identity("Chapter 1234"), None, "a four-digit number is not one");
        assert_eq!(section_identity("The Chapter of Reasons"), None);
    }

    #[test]
    fn a_bookmark_with_no_text_support_at_a_dense_page_is_rejected() {
        let pages = vec!["x".repeat(400)];
        let validation = validate(&[entry(1, "The Hidden Chapter", 0)], &pages);
        assert!(validation.accepted.is_empty());
        assert_eq!(validation.rejected.len(), 1);
        assert_eq!(validation.rejected[0]["physical_page"], json!(1));
        assert!(validation.rejected[0]["reason"].as_str().unwrap().contains("dense text page"));
    }

    #[test]
    fn a_bookmark_whose_title_is_supported_is_kept() {
        let pages = vec!["The Hidden Chapter opens the second part.".to_string()];
        let validation = validate(&[entry(1, "The Hidden Chapter", 0)], &pages);
        assert_eq!(validation.accepted.len(), 1);
        assert!(validation.rejected.is_empty());
        assert!(validation.unverified.is_empty(), "every term was found");
    }

    #[test]
    fn a_partly_supported_title_is_kept_and_recorded() {
        let pages = vec!["The Hidden Chapter opens here.".to_string()];
        let validation = validate(&[entry(1, "The Hidden Chapter of Rituals", 0)], &pages);
        assert_eq!(validation.accepted.len(), 1);
        assert_eq!(validation.unverified.len(), 1);
        assert_eq!(validation.unverified[0]["matched_terms"].as_array().map(Vec::len), Some(1), "hidden was found, rituals was not");
        assert_eq!(validation.unverified[0]["expected_terms"].as_array().map(Vec::len), Some(2));
    }

    #[test]
    fn a_bookmark_on_a_sparse_page_is_kept_without_evidence() {
        let pages = vec![String::new()];
        assert_eq!(validate(&[entry(1, "Anything At All", 0)], &pages).accepted.len(), 1);
    }

    #[test]
    fn a_furniture_title_is_kept_whatever_the_page_says() {
        let pages = vec!["x".repeat(400)];
        assert_eq!(validate(&[entry(1, "Index", 0)], &pages).accepted.len(), 1);
    }

    #[test]
    fn an_empty_outline_is_replaced_by_the_detected_starts() {
        let detected = vec![DetectedSection { title: "CHAPTER 1".to_string(), page: 4 }];
        let (merged, supplemented) = supplement(&[], &detected);
        assert_eq!(merged, vec![entry(0, "CHAPTER 1", 4)]);
        assert!(supplemented.is_empty(), "nothing was supplemented — there was nothing to supplement");
    }

    #[test]
    fn the_embedded_outline_stays_primary_and_new_starts_are_appended() {
        let embedded = vec![entry(1, "Chapter 1", 4), entry(2, "Chapter 2", 20)];
        let detected = vec![
            DetectedSection { title: "Chapter 1".to_string(), page: 4 },
            DetectedSection { title: "Chapter 2".to_string(), page: 20 },
            DetectedSection { title: "CHAPTER 3".to_string(), page: 40 },
        ];
        let (merged, supplemented) = supplement(&embedded, &detected);
        assert_eq!(merged.len(), 3, "the two taken starts are not appended twice");
        assert_eq!(supplemented.len(), 1);
        assert_eq!(supplemented[0]["physical_page"], json!(41));
        assert_eq!(supplemented[0]["confidence"], json!("text/layout candidate; review against source"));
    }

    #[test]
    fn an_identity_already_taken_is_not_a_second_boundary() {
        let embedded = vec![entry(1, "Chapter 12", 5)];
        let detected = vec![DetectedSection { title: "Chapter 12 — elsewhere".to_string(), page: 90 }];
        let (merged, _) = supplement(&embedded, &detected);
        assert_eq!(merged.len(), 1, "the same numbered chapter is one boundary");
    }

    #[test]
    fn a_layout_candidate_on_a_taken_page_is_not_a_second_boundary() {
        let starts = vec![DetectedSection { title: "CHAPTER 1".to_string(), page: 4 }];
        let layout = vec![Candidate { physical_page: 5, title: "The River".to_string(), font_size: 18.0, bold: true, confidence: String::new() }];
        let combined = combine(starts, &layout);
        assert_eq!(combined.len(), 2, "the start, and the front matter it implies");
        assert_eq!(combined.iter().map(|section| section.page).collect::<Vec<_>>(), vec![0, 4]);
    }

    #[test]
    fn a_layout_candidate_on_a_free_page_becomes_a_start() {
        let layout = vec![Candidate { physical_page: 30, title: "The Ritual".to_string(), font_size: 18.0, bold: true, confidence: String::new() }];
        let combined = combine(Vec::new(), &layout);
        assert_eq!(combined.iter().map(|section| section.page).collect::<Vec<_>>(), vec![0, 29], "front matter, then the candidate, 0-based");
    }

    #[test]
    fn a_candidate_on_the_first_page_leaves_no_front_matter() {
        let layout = vec![Candidate { physical_page: 1, title: "Introduction".to_string(), font_size: 18.0, bold: true, confidence: String::new() }];
        let combined = combine(Vec::new(), &layout);
        assert_eq!(combined.len(), 1);
        assert_eq!(combined[0].title, "Introduction");
    }

    #[test]
    fn tokens_are_lowercase_alphanumerics() {
        assert_eq!(tokens("The River, 1912 — and again"), vec!["the".to_string(), "river".to_string(), "1912".to_string(), "and".to_string(), "again".to_string()]);
    }
}