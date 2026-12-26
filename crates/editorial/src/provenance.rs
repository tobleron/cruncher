//! The provenance block (task 00244, Phase 5).
//!
//! `build_provenance` from `_python_scripts/processing/editorial.py`: standardized, honest page
//! provenance appended to every polished chapter after the model returns. It never invents
//! pages — a range that is unknown, `"?"` or `"not available"` prints as the unknown form,
//! and only one end present prints that end alone.
//!
//! The block is appended programmatically rather than sent to the model, because small models
//! copy and invent page numbers (`prompt` module).

use serde_json::{Map, Value};

/// The unknown form both `_norm_pages` calls share.
pub const UNKNOWN_PAGES: &str = "not inferred/unknown";

/// Whether a page value counts as unknown: `None`, `""`, `"?"` or `"not available"`.
fn is_unknown(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => text.is_empty() || text == "?" || text == "not available",
        Some(_) => false,
    }
}

fn page_text(value: Option<&Value>) -> String {
    match value {
        None => String::new(),
        Some(other) => crate::pyvalue(other),
    }
}

fn norm_pages(start: Option<&Value>, end: Option<&Value>) -> String {
    if is_unknown(start) && is_unknown(end) {
        return UNKNOWN_PAGES.to_string();
    }
    if is_unknown(end) {
        return page_text(start);
    }
    format!("{}-{}", page_text(start), page_text(end))
}

/// A chunk's source-range labels, the way `build_provenance` collects them.
#[derive(Debug, Clone, Default)]
pub struct Provenance {
    pub start_pdf_page: Option<Value>,
    pub end_pdf_page: Option<Value>,
    pub start_printed_page: Option<Value>,
    pub end_printed_page: Option<Value>,
    pub title_pdf_page: Option<Value>,
    pub source_range: Option<String>,
    pub chunk_file: Option<String>,
    /// The flags the block reports, in the order the Python source lists them.
    pub flags: Vec<String>,
}

/// `[^A-Za-z0-9_.-]+` → `_`, with a trailing `.md` kept lowercase-preserving.
fn chunk_label(name: &str) -> String {
    let mut label = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') {
            label.push(c);
        } else {
            label.push('_');
        }
    }
    if label.to_lowercase().ends_with(".md") {
        label.truncate(label.len() - 3);
        label.push_str(".md");
    }
    label
}

/// `title_pdf_page`, falling back to `start_pdf_page` the way the source does, and printing
/// `unknown` for a `None`, `""` or `"?"` value.
fn title_page(provenance: &Provenance) -> String {
    let candidate = provenance
        .title_pdf_page
        .as_ref()
        .or(provenance.start_pdf_page.as_ref());
    match candidate {
        None => "unknown".to_string(),
        Some(Value::Null) => "unknown".to_string(),
        Some(Value::String(text)) if text.is_empty() || text == "?" => "unknown".to_string(),
        Some(value) => crate::pyvalue(value),
    }
}

/// The `<!-- SOURCE PAGE RANGE -->` comment plus the human-readable line.
pub fn build(provenance: &Provenance) -> String {
    let pdf = norm_pages(provenance.start_pdf_page.as_ref(), provenance.end_pdf_page.as_ref());
    let printed = norm_pages(provenance.start_printed_page.as_ref(), provenance.end_printed_page.as_ref());

    let mut extra_bits: Vec<String> = Vec::new();
    if let Some(range) = &provenance.source_range {
        extra_bits.push(format!("source range={range}"));
    }
    let chunk = provenance.chunk_file.as_deref().unwrap_or("");
    if !chunk.is_empty() {
        extra_bits.push(format!("chunk={}", chunk_label(chunk)));
    }
    if !provenance.flags.is_empty() {
        extra_bits.push(format!("flags={}", provenance.flags.join(",")));
    }
    extra_bits.push(format!("title_page={}", title_page(provenance)));
    let extra = extra_bits.join("; ");
    let extra_human = if extra.is_empty() { String::new() } else { format!("; {extra}") };

    format!(
        "<!-- SOURCE PAGE RANGE (original): PDF physical pp. {pdf}; printed pp. {printed}; {extra} -->\n\
**Source page range (original document):** PDF physical pages {pdf}; printed pages {printed}{extra_human}."
    )
}

/// Build the block from a `summary.json`-shaped chapter block, the fields a polished chapter
/// carries. Kept here so the caller does not hand-map the fields twice.
pub fn build_from(chapter: &Map<String, Value>) -> String {
    // The five flags the block reports, in the order the Python source lists them.
    const FLAGS: &[(&str, &str)] = &[
        ("page_group_fallback", "low-confidence page-group"),
        ("_page_group_fallback", "low-confidence page-group"),
        ("non_semantic", "non-semantic boundary"),
        ("ocr_derived", "OCR-derived"),
        ("structure_uncertain", "structure-uncertain"),
    ];
    let flags: Vec<String> = FLAGS
        .iter()
        .filter(|(key, _)| chapter.get(*key).and_then(Value::as_bool).unwrap_or(false))
        .map(|(_, label)| (*label).to_string())
        .collect();
    build(&Provenance {
        start_pdf_page: chapter.get("start_pdf_page").cloned(),
        end_pdf_page: chapter.get("end_pdf_page").cloned(),
        start_printed_page: chapter.get("start_printed_page").cloned(),
        end_printed_page: chapter.get("end_printed_page").cloned(),
        title_pdf_page: chapter.get("title_pdf_page").cloned(),
        source_range: chapter.get("source_range").and_then(Value::as_str).map(str::to_string),
        chunk_file: chapter
            .get("chunk_file")
            .or_else(|| chapter.get("name"))
            .and_then(Value::as_str)
            .map(str::to_string),
        flags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_range_prints_both_ends_and_the_chunk_label() {
        let block = build(&Provenance {
            start_pdf_page: Some(Value::from(3)),
            end_pdf_page: Some(Value::from(11)),
            start_printed_page: Some(Value::from(1)),
            end_printed_page: Some(Value::from(9)),
            title_pdf_page: Some(Value::from(3)),
            source_range: Some("pages 3-11".to_string()),
            chunk_file: Some("chunk_003_River Chapter.md".to_string()),
            // The block reports labels, not the chunk keys.
            flags: vec!["OCR-derived".to_string()],
        });
        assert!(block.starts_with("<!-- SOURCE PAGE RANGE (original): PDF physical pp. 3-11; printed pp. 1-9; source range=pages 3-11; chunk=chunk_003_River_Chapter.md; flags=OCR-derived; title_page=3 -->\n"));
        assert!(block.ends_with("**Source page range (original document):** PDF physical pages 3-11; printed pages 1-9; source range=pages 3-11; chunk=chunk_003_River_Chapter.md; flags=OCR-derived; title_page=3."));
    }

    #[test]
    fn unknown_pages_are_not_invented() {
        let block = build(&Provenance::default());
        assert!(block.contains("PDF physical pp. not inferred/unknown; printed pp. not inferred/unknown;"), "{block}");
        assert!(block.contains("title_page=unknown"));
        // One end known prints only that end.
        let partial = build(&Provenance { start_pdf_page: Some(Value::from(4)), ..Default::default() });
        assert!(partial.contains("PDF physical pp. 4; printed pp. not inferred/unknown;"), "{partial}");
    }

    #[test]
    fn a_question_mark_is_unknown_and_a_label_loses_its_extension_case() {
        let block = build(&Provenance {
            start_pdf_page: Some(Value::String("?".to_string())),
            end_pdf_page: Some(Value::Null),
            chunk_file: Some("Chapter One.MD".to_string()),
            ..Default::default()
        });
        assert!(block.contains("PDF physical pp. not inferred/unknown;"), "{block}");
        assert!(block.contains("chunk=Chapter_One.md;"), "{block}");
    }
}