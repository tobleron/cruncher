//! The summarising run (task 00244, Phase 7): the driver around the model call.
//!
//! `DocumentSummarizer.generate_document_summary` and `summarize_chunk` from
//! `_python_scripts/summarizing/summarize.py`, with the transport in `crates/llm`. What Phase 5 left
//! behind the seam was everything *around* a call — the split, the prompt, the checkpoint
//! record, the published pair — and this is the part that runs them in order over a document's
//! sections, then over the sections' own summaries as a document-wide synthesis.
//!
//! Three rules the driver keeps and a caller must not lose:
//!
//! - **A failed section is recorded, not fatal** (task `037`): the run continues and the pair
//!   carries `summary_available: false` per section and every failure in `failed_sections`.
//! - **Zero sections is a different thing from a partial run** (task `0217`): nothing is
//!   synthesised over an empty source, so the overview stays empty and its status says why.
//! - **An overview that fails is recorded, and the run survives it** (measured 2026-12-26).
//!   The Python call sits outside the per-section `try`, so its error propagates and the ingest
//!   reports `✗ ERROR:` with nothing published — which cost **24** chapters: **58** minutes of
//!   sections ended in `HTTP 503`, `Status: error`, and `fail()` removed the staging directory.
//!   The overview is not a section, so it has no `failed_sections` row; [`generate`] returns the
//!   failure in [`Run::overview_failure`] and `overall_summary_status` names it, and the
//!   sections the run already wrote are published.
//!
//! Keys are written in Python's insertion order (`serde_json` with `preserve_order`), so a
//! `summary.json` from either implementation is comparable byte for byte — except for the two
//! clocks (`processed_at`, a checkpoint's `created_at`), which are the run's own.

use std::path::Path;
use std::time::Instant;

use serde_json::{json, Value};

use crate::checkpoint::{self, Checkpoint};
use crate::prompt;
use crate::split::split_preserving_text;

/// The system message every request carries.
pub const SYSTEM_PROMPT: &str = "You produce faithful summaries grounded only in supplied document text.";

/// `chunk.get("summary_scope", …)` — what a section's summary is grounded in.
pub const DEFAULT_SCOPE: &str = "generated summary of this chunk/section; not raw full text";

/// The per-section word budget the pipeline asks for. `prompt::DEFAULT_MAX_WORDS` (200) is the
/// summariser's own default for a standalone call; `generate_document_summary` passes 150.
pub const SECTION_WORDS: usize = 150;

/// The document overview's budget: a longer brief, because it summarises summaries.
pub const OVERVIEW_WORDS: usize = 500;

/// `DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS`, floored at 1000 as the pipeline floors it.
pub fn max_source_chars(override_chars: Option<usize>) -> usize {
    override_chars.unwrap_or(900_000).max(1_000)
}

/// One section of the document, as `process_document` builds it for the summariser: physical
/// pages and printed pages kept apart, and the scope a summary is grounded in. The fields the
/// Python code reads with a `chunk.get(key, default)` are `Option`s here, and the default is
/// applied the same way — in the block builder, not at the call site.
#[derive(Debug, Clone)]
pub struct Section<'a> {
    /// The chunk file name, which is also the checkpoint's key.
    pub name: String,
    pub title: String,
    pub content: &'a str,
    pub start_pdf_page: Option<i64>,
    pub end_pdf_page: Option<i64>,
    pub title_pdf_page: Option<i64>,
    /// A printed page, in whatever type the source carries it in: an **int** where a page was
    /// read off a chapter's own `printed pp.` line (Pass 2, `polished.rs`), a **string** where it
    /// is a label from the map's printed-page table (the ingest path). The Python code writes
    /// whichever it holds, so `summary.json` matches it either way — a page that reaches the
    /// published block as `"11"` where the script wrote `11` would be a difference the port
    /// invented rather than reproduced.
    pub title_printed_page: Option<Value>,
    pub start_printed_page: Option<Value>,
    pub end_printed_page: Option<Value>,
    /// `"start-end"`, a source range, or `"not available"`.
    pub page_range: String,
    pub page_range_printed: Value,
    pub summary_scope: Option<String>,
    pub raw_text_available: Option<bool>,
}

/// Summarise one section: split the source over the budget, one request per part, and a
/// synthesis when more than one part was needed.
pub fn summarize_section(
    config: &llm::Config,
    budget: usize,
    content: &str,
    title: &str,
    max_words: usize,
) -> Result<String, llm::LlmError> {
    let text = content.trim();
    if text.is_empty() {
        return Err(llm::LlmError::Malformed { message: format!("Cannot summarize empty chunk: {title}") });
    }
    let parts = split_preserving_text(text, budget);
    let total = parts.len();
    let mut summaries: Vec<String> = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        let reply = llm::complete(
            config,
            &[
                llm::Message::system(SYSTEM_PROMPT),
                llm::Message::user(prompt::chunk_prompt(title, index + 1, total, max_words, part)),
            ],
            0.1,
            None,
        )?;
        summaries.push(reply.content);
    }
    if total == 1 {
        return Ok(summaries.into_iter().next().unwrap_or_default());
    }
    let synthesis = llm::complete(
        config,
        &[
            llm::Message::system(SYSTEM_PROMPT),
            llm::Message::user(prompt::synthesis_prompt(title, max_words, &summaries)),
        ],
        0.1,
        None,
    )?;
    Ok(synthesis.content)
}

/// What a run produced: the document, the markdown rendered from it, and the state the
/// pipeline branches on.
#[derive(Debug, Clone)]
pub struct Run {
    pub document: Value,
    pub markdown: String,
    pub completed: usize,
    pub total: usize,
    pub failed: Vec<(String, String)>,
    pub complete: bool,
    pub partial: bool,
    pub stopped_reason: Option<String>,
    /// The document-wide synthesis failing, and its own message. The overview is the one call
    /// in the leg that is not a section, so its failure has nowhere to be recorded but here —
    /// and before this field existed it left `generate` as an `Err`, which took the run down:
    /// measured 2026-12-26, a **58** minute pass over **24** sections of the e2e fixture ended
    /// in `✗ ERROR: HTTP 503` and `Status: error`, and `fail()` removed the staging directory,
    /// so every chapter the pass had written was thrown away by the call that came last. The
    /// sections were already guarded (`failed.push`), and task `0217`'s own rule is that a run
    /// whose summaries fail still commits the archive with usable chunks — the overview now
    /// obeys it too.
    pub overview_failure: Option<String>,
}

/// `generate_document_summary`: every section, then the document-wide synthesis over the
/// sections' own summaries, then the metadata read off `map.yaml`.
///
/// `on_section` is called once per section with `(done, total, detail)`; the fraction the
/// pipeline reports is `done / total * 0.9`, which is how `crunch.py` maps the summariser's
/// 0…0.9 window into the pipeline's 0.84…0.98.
pub fn generate(
    config: &llm::Config,
    sections: &[Section<'_>],
    map: &Value,
    checkpoint_dir: Option<&Path>,
    time_budget_seconds: Option<f64>,
    on_section: &dyn Fn(usize, usize, &str),
) -> Result<Run, llm::LlmError> {
    let budget = max_source_chars(None);
    let total = sections.len().max(1);
    let started = Instant::now();

    let mut chapters: Vec<Value> = Vec::new();
    let mut failed: Vec<(String, String)> = Vec::new();
    let mut completed = 0;
    let mut partial = false;
    let mut stopped_reason: Option<String> = None;

    for (index, section) in sections.iter().enumerate() {
        // Task 037: stop before starting a new section once the budget is exceeded, so the
        // job reports a clear partial state instead of running past it.
        if let Some(budget) = time_budget_seconds.filter(|seconds| started.elapsed().as_secs_f64() >= *seconds) {
            partial = true;
            stopped_reason = Some(format!(
                "time budget of {}s exceeded at section {} of {total}",
                format_seconds(budget),
                index + 1
            ));
            on_section(index, total, &format!("Time budget reached at section {} of {total}", index + 1));
            break;
        }

        let fingerprint = checkpoint::fingerprint(section.content, &section.title);
        let restored = checkpoint_dir.and_then(|directory| {
            checkpoint::load(
                checkpoint::checkpoint_path(directory, &section.name, &fingerprint),
                &section.name,
                &fingerprint,
                &config.model,
                SECTION_WORDS as u32,
            )
        });

        let summary = match restored {
            Some(summary) => {
                completed += 1;
                on_section(index + 1, total, &format!("Restored section {} of {total}: {}", index + 1, section.title));
                Some(summary)
            }
            None => match summarize_section(config, budget, section.content, &section.title, SECTION_WORDS) {
                Ok(summary) => {
                    completed += 1;
                    on_section(index + 1, total, &format!("Summarized section {} of {total}: {}", index + 1, section.title));
                    // A checkpoint is written for a section this run summarised, and only
                    // when the run was given a directory.
                    if let Some(directory) = checkpoint_dir {
                        let _ = write_checkpoint(directory, config, section, &fingerprint, &summary);
                    }
                    Some(summary)
                }
                Err(error) => {
                    failed.push((section.title.clone(), error.to_string()));
                    on_section(index + 1, total, &format!("Failed section {} of {total}: {}", index + 1, section.title));
                    None
                }
            },
        };

        chapters.push(chapter_block(section, summary.as_deref().unwrap_or_default(), summary.is_none()));
    }

    // The document overview is a synthesis, never a concatenation presented as a summary — and
    // not a doomed call when nothing was summarised (task `0217`, `0234` step 5: an empty
    // overview is the honest answer, and `overall_summary_status` says why it is empty).
    let synthesis_source = chapters
        .iter()
        .filter(|chapter| chapter.get("summary_available").and_then(Value::as_bool).unwrap_or(false))
        .map(|chapter| {
            format!(
                "Section: {} (source pages/section {})\n{}",
                chapter.get("title").and_then(Value::as_str).unwrap_or("Unknown"),
                chapter.get("page_range").and_then(Value::as_str).unwrap_or("?"),
                chapter.get("summary").and_then(Value::as_str).unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    // The overview is the one call in this leg that is not a section, so its failure has no
    // `failed_sections` row to land in — and propagating it cost the whole run: measured
    // 2026-12-26, **58** minutes over **24** sections ended in `✗ ERROR: HTTP 503` and
    // `Status: error`, with `fail()` removing the staging directory and every chapter the pass
    // had written gone with it. Task `0217`'s rule is that failed summaries still commit the
    // archive with usable chunks, so the overview obeys it: the failure is recorded and the
    // sections survive. `overall_summary_status` is where a reader meets it.
    let (overall_summary, overall_status, overview_failure) = if synthesis_source.trim().is_empty() {
        (String::new(), "no section summaries available".to_string(), None)
    } else {
        match summarize_section(config, budget, &synthesis_source, "Document-wide overview", OVERVIEW_WORDS) {
            Ok(summary) => (summary, "generated".to_string(), None),
            Err(error) => {
                let message = error.to_string();
                (String::new(), format!("failed: {message}"), Some(message))
            }
        }
    };

    let document = build_document(config, sections, map, &chapters, &overall_summary, &overall_status, &failed, completed, total, partial, stopped_reason.as_deref(), overview_failure.is_some());
    // The markdown is the published pair's second file, rendered from the same document. Both
    // steps are infallible over a value built with `json!` — a well-formed `Value` serialises,
    // and a serialised document re-reads — so neither error is reachable and neither is hidden.
    let serialised = serde_json::to_string(&document).unwrap_or_default();
    let markdown = crate::payload::parse_summary(&serialised)
        .ok()
        .map(|summary| summary.to_markdown())
        .unwrap_or_default();

    let complete = !partial && failed.is_empty() && overview_failure.is_none();
    Ok(Run { document, markdown, completed, total, failed, complete, partial, stopped_reason, overview_failure })
}

/// One `chapter_summaries` block, with the Python code's own defaults applied: a page range is
/// parsed back into its two ends when neither was supplied, and the title's page falls back to
/// the section's start.
fn chapter_block(section: &Section<'_>, summary: &str, failed: bool) -> Value {
    let (start, end) = match (section.start_pdf_page, section.end_pdf_page) {
        (Some(start), Some(end)) => (Some(start), Some(end)),
        _ => parse_page_range(&section.page_range).map(|(start, end)| (Some(start), Some(end))).unwrap_or((None, None)),
    };
    let title_page = section.title_pdf_page.or(start);
    json!({
        "title": section.title,
        "page_range": section.page_range,
        // PDF physical pages and printed book pages are deliberately separate.
        "page_range_pdf": match (start, end) {
            (Some(start), Some(end)) => json!([start, end]),
            _ => json!(section.page_range),
        },
        "page_range_printed": section.page_range_printed,
        "start_pdf_page": start.map_or(Value::Null, |page| json!(page)),
        "end_pdf_page": end.map_or(Value::Null, |page| json!(page)),
        "title_pdf_page": title_page.map_or(Value::Null, |page| json!(page)),
        "title_printed_page": printed(section.title_printed_page.as_ref()),
        "start_printed_page": printed(section.start_printed_page.as_ref()),
        "end_printed_page": printed(section.end_printed_page.as_ref()),
        "actual_page_count": match (start, end) {
            (Some(start), Some(end)) => json!(end - start + 1),
            _ => Value::Null,
        },
        "summary_scope": section.summary_scope.as_deref().unwrap_or(DEFAULT_SCOPE),
        "summary_available": !failed,
        "raw_text_available": section.raw_text_available.unwrap_or(true),
        "summary": summary,
        "chunk_file": section.name,
    })
}

/// `re.match(r"^(\d+)\s*[-–]\s*(\d+)$", page_range)`: two numbers around a dash, and nothing
/// after it. Anything else — a source range, `"not available"` — is not a page pair.
fn parse_page_range(text: &str) -> Option<(i64, i64)> {
    let trimmed = text.trim();
    let head: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
    if head.is_empty() {
        return None;
    }
    let gap: String = trimmed[head.len()..].chars().take_while(|c| c.is_whitespace()).collect();
    let after_gap = &trimmed[head.len() + gap.len()..];
    let separator = after_gap.chars().next().filter(|c| *c == '-' || *c == '–')?;
    let tail = &after_gap[separator.len_utf8()..];
    let second_gap: String = tail.chars().take_while(|c| c.is_whitespace()).collect();
    let end = &tail[second_gap.len()..];
    // The whole remainder must be digits: `1-9 x` is not a page pair.
    if end.is_empty() || !end.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((head.parse().ok()?, end.parse().ok()?))
}

/// A printed page label, or `null` where the book carries none.
/// A printed page reaches the block in the type the source carried it in — an int or a label —
/// so it is published as it stands and null when there is none.
fn printed(page: Option<&Value>) -> Value {
    page.cloned().unwrap_or(Value::Null)
}

/// `f"{time_budget_seconds}s"` — an integer budget prints without a decimal part.
fn format_seconds(seconds: f64) -> String {
    if seconds.fract() == 0.0 {
        format!("{}", seconds as i64)
    } else {
        format!("{seconds}")
    }
}

/// The 21-key document, in the order `generate_document_summary` returns it.
#[allow(clippy::too_many_arguments)]
fn build_document(
    config: &llm::Config,
    sections: &[Section<'_>],
    map: &Value,
    chapters: &[Value],
    overall_summary: &str,
    overall_status: &str,
    failed: &[(String, String)],
    completed: usize,
    total: usize,
    partial: bool,
    stopped_reason: Option<&str>,
    overview_failed: bool,
) -> Value {
    let numbering = map.get("page_numbering").and_then(Value::as_object).cloned().unwrap_or_default();
    // `page_numbering.get(key, default)`: absent is a default, not a null.
    let numbered = |key: &str, fallback: Value| numbering.get(key).cloned().unwrap_or(fallback);
    let map_field = |key: &str, fallback: Value| map.get(key).cloned().unwrap_or(fallback);
    let total_pages = map_field("total_pages", json!(0));
    let total_pdf_pages = map.get("total_pdf_pages").cloned().unwrap_or_else(|| total_pages.clone());

    let document_metadata = json!({
        "document": map_field("document", json!("Unknown")),
        "total_pages": total_pages,
        "total_pdf_pages": total_pdf_pages,
        "pdf_page_index_base": numbered("pdf_page_index_base", json!(1)),
        "content_start_pdf_page": numbered("content_start_pdf_page", Value::Null),
        "content_end_pdf_page": numbered("content_end_pdf_page", Value::Null),
        "content_page_count": numbered("content_page_count", Value::Null),
        "main_content_page_count": numbered("main_content_page_count", Value::Null),
        "front_matter_page_count": numbered("front_matter_page_count", Value::Null),
        "back_matter_page_count": numbered("back_matter_page_count", Value::Null),
        "first_chapter_title": numbered("first_chapter_title", Value::Null),
        "first_chapter_start_pdf_page": numbered("first_chapter_start_pdf_page", Value::Null),
        "first_chapter_title_pdf_page": numbered("first_chapter_title_pdf_page", Value::Null),
        "first_chapter_start_printed_page": numbered("first_chapter_start_printed_page", Value::Null),
        "first_chapter_title_printed_page": numbered("first_chapter_title_printed_page", Value::Null),
        "printed_page_labels_embedded": numbered("printed_page_labels_embedded", Value::Null),
        "printed_page_offset": numbered("printed_page_offset", Value::Null),
        "printed_numbering_restarts": numbered("printed_numbering_restarts", Value::Null),
        "printed_page_count": numbered("printed_page_count", Value::Null),
        "printed_page_map": numbered("printed_page_map", json!([])),
        "unnumbered_pdf_pages": numbered("unnumbered_pdf_pages", Value::Null),
        "page_numbering": numbering,
        "page_numbering_note": "PDF_PHYSICAL_PAGE, PRINTED_PAGE, CONTENT_PAGE, ACTUAL_PAGE_RANGE, SUMMARY_PAGE_RANGE, CHUNK_PAGE_RANGE are distinct.",
    });

    json!({
        "document": map_field("document", json!("Unknown")),
        "processed_at": stamp(),
        "total_pages": total_pages,
        "total_pdf_pages": total_pdf_pages,
        "total_chapters": chapters.len(),
        "total_summary_units": chapters.len(),
        "document_metadata": document_metadata,
        "chapter_map": map.get("entries").cloned().unwrap_or_else(|| json!([])),
        "overall_summary": overall_summary,
        "overall_summary_status": overall_status,
        "chapter_summaries": chapters,
        "key_topics": crate::payload::extract_topics(
            &sections.iter().map(|section| (section.title.clone(), section.content.to_string())).collect::<Vec<_>>(),
        ),
        // Task 037: partial/completion state for reliable long-document summarisation. The
        // overview's own failure counts here: a document whose overview never arrived is not
        // complete, and `overall_summary_status` carries the reason.
        "complete": !partial && failed.is_empty() && !overview_failed,
        "partial": partial,
        "failed_sections": failed
            .iter()
            .map(|(title, error)| json!({"title": title, "error": error}))
            .collect::<Vec<_>>(),
        "completed_sections": completed,
        "total_sections": total,
        "stopped_reason": stopped_reason.map_or(Value::Null, |reason| json!(reason)),
        "summary_method": "local LLM chat completion",
        "overview_method": "local LLM synthesis of section summaries",
        "llm": {
            "base_url": config.base_url,
            "model": config.model,
            "max_source_chars_per_request": max_source_chars(None),
            "timeout_seconds": config.timeout.as_secs(),
            "prompt_version": prompt::PROMPT_VERSION,
        },
    })
}

/// `_save_summary_checkpoint`: the record a later run restores, written atomically — the
/// temporary file next to the destination, then a rename over it.
fn write_checkpoint(
    directory: &Path,
    config: &llm::Config,
    section: &Section<'_>,
    fingerprint: &str,
    summary: &str,
) -> std::io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let (start, end) = match (section.start_pdf_page, section.end_pdf_page) {
        (Some(start), Some(end)) => (Some(start), Some(end)),
        _ => parse_page_range(&section.page_range).map(|(start, end)| (Some(start), Some(end))).unwrap_or((None, None)),
    };
    let record = Checkpoint {
        version: checkpoint::CHECKPOINT_VERSION,
        chunk_name: section.name.clone(),
        chunk_sha256: fingerprint.to_string(),
        model: config.model.clone(),
        max_words: SECTION_WORDS as u32,
        prompt_version: prompt::PROMPT_VERSION.to_string(),
        summary: summary.to_string(),
        title: section.title.clone(),
        page_range: json!(section.page_range),
        start_pdf_page: start.map(Value::from),
        end_pdf_page: end.map(Value::from),
        created_at: stamp(),
    };
    let destination = checkpoint::checkpoint_path(directory, &section.name, fingerprint);
    let temporary = destination.with_file_name(format!(
        "{}.{}.tmp",
        destination.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let payload = format!("{}\n", serde_json::to_string_pretty(&record)?);
    std::fs::write(&temporary, payload)?;
    std::fs::rename(&temporary, &destination)
}

/// `datetime.now().isoformat()` — local wall time, no offset, microseconds when they are not
/// zero. The clock is on this side because the run is on this side: it records when *this* run
/// summarised, not when the extraction answered.
fn stamp() -> String {
    chrono::Local::now().naive_local().format("%Y-%m-%dT%H:%M:%S%.f").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section() -> Section<'static> {
        Section {
            name: "chunk_001_River.md".to_string(),
            title: "The river charter".to_string(),
            content: "The river ran north of the mill.",
            start_pdf_page: None,
            end_pdf_page: None,
            title_pdf_page: None,
            title_printed_page: None,
            start_printed_page: None,
            end_printed_page: None,
            page_range: "1-9".to_string(),
            page_range_printed: Value::Null,
            summary_scope: None,
            raw_text_available: None,
        }
    }

    /// `re.match(r"^(\d+)\s*[-–]\s*(\d+)$")`: the dash may be an en dash and may carry spaces,
    /// and nothing may follow the second number.
    #[test]
    fn a_page_range_is_parsed_only_when_it_is_a_pair() {
        assert_eq!(parse_page_range("1-9"), Some((1, 9)));
        assert_eq!(parse_page_range(" 1 – 9 "), Some((1, 9)));
        assert_eq!(parse_page_range("0-5"), Some((0, 5)));
        assert_eq!(parse_page_range("not available"), None);
        assert_eq!(parse_page_range("1-9 x"), None, "trailing text is not a page pair");
        assert_eq!(parse_page_range("-9"), None);
        assert_eq!(parse_page_range("1--9"), None);
    }

    /// A section whose pages arrive only as a range still reports a pair, and the title falls
    /// back to the section's start — the two defaults `generate_document_summary` applies.
    #[test]
    fn a_range_only_section_still_reports_a_page_pair() {
        let block = chapter_block(&section(), "The charter says…", false);
        assert_eq!(block["page_range_pdf"], json!([1, 9]));
        assert_eq!(block["start_pdf_page"], json!(1));
        assert_eq!(block["end_pdf_page"], json!(9));
        assert_eq!(block["title_pdf_page"], json!(1));
        assert_eq!(block["actual_page_count"], json!(9));
        assert_eq!(block["summary_scope"], json!(DEFAULT_SCOPE));
        assert_eq!(block["raw_text_available"], json!(true));
        assert_eq!(block["summary_available"], json!(true));
    }

    #[test]
    fn a_section_without_pages_reports_its_range_as_written() {
        let mut section = section();
        section.page_range = "not available".to_string();
        let block = chapter_block(&section, "…", true);
        assert_eq!(block["page_range_pdf"], json!("not available"));
        assert_eq!(block["start_pdf_page"], Value::Null);
        assert_eq!(block["actual_page_count"], Value::Null);
        assert_eq!(block["summary_available"], json!(false), "a failed section is marked as such");
    }

    #[test]
    fn the_source_budget_floors_at_a_thousand_characters() {
        assert_eq!(max_source_chars(None), 900_000);
        assert_eq!(max_source_chars(Some(500)), 1_000);
        assert_eq!(max_source_chars(Some(4_000)), 4_000);
    }

    /// The document a run builds carries the metadata read off `map.yaml` and the states the
    /// pipeline branches on — including the honest empty overview.
    #[test]
    fn the_payload_reports_completion_state_and_the_map_metadata() {
        let map = json!({
            "document": "river",
            "total_pages": 9,
            "total_pdf_pages": 12,
            "entries": [{"title": "The river charter", "start_page": 1}],
            "page_numbering": {"content_start_pdf_page": 3, "printed_page_map": [{"pdf_page": 3, "printed_page": "1"}]}
        });
        let chapter = chapter_block(&section(), "The charter says…", false);
        let document = build_document(
            // **`thinking: false`**, and the field is `00374`'s: the switch arrived after this test was written, so
            // the literal has been missing it since — a test target that does not compile is invisible to `cargo
            // test -p summarize` and to the lint that CI runs at `--all-targets`.
            &llm::Config { base_url: "http://localhost:8080/v1".into(), api_key: "local".into(), model: "granite".into(), timeout: std::time::Duration::from_secs(300), thinking: false },
            &[section()],
            &map,
            &[chapter],
            "",
            "no section summaries available",
            &[],
            1,
            1,
            false,
            None,
            false,
        );
        assert_eq!(document["document"], json!("river"));
        assert_eq!(document["total_pages"], json!(9));
        assert_eq!(document["total_pdf_pages"], json!(12), "the PDF count falls back to nothing");
        assert_eq!(document["document_metadata"]["content_start_pdf_page"], json!(3));
        assert_eq!(document["document_metadata"]["pdf_page_index_base"], json!(1), "an absent base is 1, not null");
        assert_eq!(document["document_metadata"]["printed_page_map"].as_array().map(Vec::len), Some(1));
        assert_eq!(document["document_metadata"]["unnumbered_pdf_pages"], Value::Null);
        assert_eq!(document["chapter_map"], map["entries"]);
        assert_eq!(document["overall_summary_status"], json!("no section summaries available"));
        assert_eq!(document["complete"], json!(true));
        assert_eq!(document["partial"], json!(false));
        assert_eq!(document["completed_sections"], json!(1));
        assert_eq!(document["total_sections"], json!(1));
        assert_eq!(document["stopped_reason"], Value::Null);
        assert_eq!(document["llm"]["prompt_version"], json!(prompt::PROMPT_VERSION));
        assert!(document["processed_at"].as_str().unwrap_or_default().starts_with("20"), "an ISO-8601 stamp");
        // Key order is Python's insertion order, which is what makes the files comparable.
        let keys: Vec<&str> = document.as_object().expect("an object").keys().map(String::as_str).collect();
        assert_eq!(keys.first(), Some(&"document"));
        assert_eq!(keys.get(1), Some(&"processed_at"));
        assert_eq!(keys.get(2), Some(&"total_pages"));
    }

    /// A failed document-wide overview is recorded and the run survives it. Measured
    /// 2026-12-26: the e2e fixture ran **24** sections in **3 510 s**, the overview answered
    /// **HTTP 503**, and because the call propagated, `fail()` removed the staging directory —
    /// so **24** chapters the pass had written were discarded by the call that came last, and
    /// the run read `Status: error`. The sections were already guarded; the overview was not.
    #[test]
    fn a_failed_overview_is_recorded_and_does_not_complete_the_document() {
        let map = json!({"document": "river", "total_pages": 9});
        let chapter = chapter_block(&section(), "The charter says…", false);
        let document = build_document(
            &llm::Config { base_url: "http://localhost:8080/v1".into(), api_key: "local".into(), model: "granite".into(), timeout: std::time::Duration::from_secs(300), thinking: false },
            &[section()],
            &map,
            &[chapter],
            "",
            "failed: HTTP 503 at http://localhost:8080/v1",
            &[],
            1,
            1,
            false,
            None,
            true,
        );
        assert_eq!(
            document["overall_summary_status"],
            json!("failed: HTTP 503 at http://localhost:8080/v1"),
            "the status carries the failure a reader meets"
        );
        assert_eq!(document["overall_summary"], json!(""), "nothing is presented as a summary");
        assert_eq!(document["complete"], json!(false), "a document whose overview never arrived is not complete");
        assert_eq!(document["partial"], json!(false), "the sections all ran, so the run was not partial");
        assert_eq!(document["completed_sections"], json!(1), "the sections survive the failure");
        assert_eq!(document["failed_sections"].as_array().map(Vec::len), Some(0), "the overview is not a section");
    }
}