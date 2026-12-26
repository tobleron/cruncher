//! The two context paths and the answer that comes off them (task 00244, Phase 4, last half).
//!
//! Port of `_python_scripts/chat/evidence.py`'s payload builders and `chat.py`'s `answer_question`:
//! **complete generated summaries** when every selected document has one, and **ranked raw
//! chunks** as the fallback, both ending in `prompt::assemble_messages`. The retrieval behind
//! the fallback is `retrieve::Retriever::retrieve_across`, so nothing here scores anything.
//!
//! [`Engine`] is the Rust `DocumentChat`: an archive directory, an endpoint configuration, and
//! the session caches `Retriever` already keeps. It is the collaborator the payload builders
//! used to take as `chat`, so the dependency runs one way — this module reads the archive and
//! the summaries, and never the other way round.
//!
//! **Two seams stay visible.** The PDF page count reaches `citation::book_metadata` as an
//! argument, because PyMuPDF is on the Python side of the extraction contract; a caller that
//! has the extraction result can supply it, and without one the metadata says which record it
//! fell back to. The semantic lane is an injected score map, empty on every path the pipeline
//! runs today.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::budget::{evidence_blocks, EvidenceHit};
use crate::citation::{
    book_metadata, chapter_summary_map, is_page_count_question, page_count_payload, read_summary,
    summary_page_range, summary_pages, BookMetadata, ChapterSummaryMap, PAGE_KIND_NOTE,
};
use crate::entry::ArchiveEntry;
use crate::error::ChatError;
use crate::prompt::{
    assemble_messages, evidence_budget, fit_summary_evidence, python_json,
    requires_raw_evidence, structure_notes, ORIENTATION_TRUNCATION,
};
use crate::question::{asks_about_index, is_ambiguous_followup, is_greeting, Turn};
use crate::retrieve::Retriever;
use crate::score::{Hit, MatchKind};

/// The greeting answer, returned without retrieving or calling the model.
pub const GREETING_ANSWER: &str = "Hello! Ask me anything about your selected document(s).";

/// The answer to a follow-up that does not name a document, with more than one selected.
pub const CLARIFICATION: &str = "Which document do you mean? Please name the document or repeat your reference.";

/// The answer when nothing matched and there are no map notes to frame it.
pub const NO_SOURCE: &str = "No relevant source chunks were found. Try different terms or select another document.";

/// One traceable source of an answer.
///
/// The fields are optional because the three paths do not all carry the same ones: the
/// summary ledger carries the page-numbering detail, the ranked-chunk path carries the
/// chunk and its range, and a map warning carries neither a page nor a match.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Source {
    pub document: String,
    pub chunk: String,
    pub title: String,
    pub excerpt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pages: Option<[u32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_range: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_range: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "match")]
    pub match_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_pdf_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_pdf_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_pdf_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_printed_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_printed_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_printed_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_page_range_pdf: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_page_range_printed: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_available: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_text_available: Option<bool>,
}

impl Source {
    /// The JSON shape a payload carries: the keys this source has, in the order the Python dict
    /// has them, with the ones it does not have omitted.
    pub fn as_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or_else(|_| serde_json::Value::Null)
    }
}

/// What one question was answered with: the messages, the sources they name, the evidence text
/// they carry and how it was built.
#[derive(Debug, Clone, PartialEq)]
pub struct Prepared {
    /// `None` when nothing was retrieved and nothing was framed — the caller answers
    /// [`NO_SOURCE`] instead of asking the model.
    pub messages: Option<Vec<llm::Message>>,
    pub sources: Vec<Source>,
    pub context_evidence: String,
    pub context_mode: Option<String>,
    /// `"complete"`, `"reduced"` or `"truncated"` on the summary path; absent elsewhere.
    pub context_status: Option<&'static str>,
}

/// One answer, and where it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub answer: String,
    pub sources: Vec<Source>,
    pub context_mode: Option<String>,
    /// True on the clarification path, which names the ambiguity instead of answering.
    pub needs_clarification: bool,
}

/// A chat session over one archive directory and one model endpoint.
#[derive(Debug)]
pub struct Engine {
    retriever: Retriever,
    config: llm::Config,
    /// Physical page counts the caller already has, by document. The PDF engine is on the
    /// Python side of the extraction contract, so nothing here counts a file; a caller with the
    /// extraction result hands the figure over and the metadata reports it as verified.
    page_counts: HashMap<String, u32>,
}

impl Engine {
    /// A session over `archive_dir`, speaking to the endpoint `llm::Config` reads from the
    /// environment (`DATA_CRUNCHER_LLM_BASE_URL`, `…_MODEL`, `…_API_KEY`).
    pub fn new(archive_dir: impl AsRef<std::path::Path>) -> Self {
        Engine {
            retriever: Retriever::new(archive_dir),
            config: llm::Config::from_environment(),
            page_counts: HashMap::new(),
        }
    }

    /// A session with an explicit endpoint configuration, so a caller can point one run
    /// somewhere else without touching the environment.
    pub fn with_config(archive_dir: impl AsRef<std::path::Path>, config: llm::Config) -> Self {
        Engine { retriever: Retriever::new(archive_dir), config, page_counts: HashMap::new() }
    }

    /// A session with physical page counts the caller holds, by document name — the figures the
    /// extraction contract reported, which is what `citation::book_metadata` counts with PyMuPDF
    /// on the Python side.
    pub fn with_page_counts(archive_dir: impl AsRef<std::path::Path>, page_counts: HashMap<String, u32>) -> Self {
        Engine { retriever: Retriever::new(archive_dir), config: llm::Config::from_environment(), page_counts }
    }

    pub fn archive_dir(&self) -> &std::path::Path {
        self.retriever.archive_dir()
    }

    /// The number of physical pages the archived original has, from the counts the caller
    /// supplied. `None` when it has none for this document: the extraction contract is the only
    /// counter, and it is on the Python side until the PDF libraries are replaced.
    fn original_pdf_pages(&self, entry: &ArchiveEntry) -> Option<u32> {
        self.page_counts.get(entry.document()).copied()
    }

    fn entry(&self, document: &str) -> Result<ArchiveEntry, ChatError> {
        self.retriever.entry(document)
    }

    fn metadata(&self, entry: &ArchiveEntry) -> BookMetadata {
        let pages = self.original_pdf_pages(entry);
        book_metadata(entry, pages)
    }

    /// `_summary_md`: the entry's `_Summary.md`, falling back to `summaries/summary.md`.
    fn summary_md(entry: &ArchiveEntry) -> String {
        entry
            .read_text("_Summary.md")
            .or_else(|| entry.read_text("summaries/summary.md"))
            .unwrap_or_default()
    }

    /// Send complete ingestion-time summaries instead of ranked raw excerpts. `None` unless
    /// every selected document has a usable generated summary, so the raw path stays a fallback.
    pub fn prepare_summary_payload(
        &self,
        documents: &[String],
        question: &str,
        history: &[Turn],
        persona: Option<&str>,
    ) -> Result<Option<Prepared>, ChatError> {
        let mut blocks: Vec<String> = Vec::new();
        let mut sources: Vec<Source> = Vec::new();
        let mut entries: Vec<ArchiveEntry> = Vec::new();

        for document in documents {
            // A document whose entry is not on disk is skipped, which is what the Python
            // side does: `resolve_archive` hands back the path it was given and `read_summary`
            // answers an empty document.
            let Ok(entry) = self.entry(document) else { continue };
            entries.push(entry);
            let entry = entries.last().expect("just pushed");
            let data = read_summary(entry);
            if data.as_object().is_some_and(Map::is_empty) {
                continue;
            }
            let chapters: Vec<&Value> = data
                .get("chapter_summaries")
                .and_then(Value::as_array)
                .map(|ledger| ledger.iter().collect())
                .unwrap_or_default();
            let overall = trimmed(data.get("overall_summary"));
            let has_section_summary = chapters
                .iter()
                .any(|chapter| chapter.is_object() && !trimmed(chapter.get("summary")).is_empty());
            if !has_section_summary && overall.is_empty() {
                continue;
            }
            let mut metadata = self.metadata(entry);
            let mismatch_note = if metadata.page_count_mismatch.is_empty() {
                String::new()
            } else {
                format!("; metadata mismatches={}", metadata.page_count_mismatch.join("; "))
            };
            let total = metadata.total_pdf_pages.map(|pages| pages.to_string())
                .unwrap_or_else(|| "not available".to_string());

            let mut block: Vec<String> = vec![
                format!("[BOOK SUMMARY BEGIN: document={document}]"),
                format!("Document title: {}", metadata.document_title),
                format!("Total physical PDF pages: {total}"),
                PAGE_KIND_NOTE.to_string(),
                format!("Page-count source: {}{mismatch_note}", metadata.page_count_source),
                "Summary scope: complete generated chapter-summary ledger; lossy; not raw full text. Raw source is available for exact detail.".to_string(),
                format!("DOCUMENT METADATA: {}", python_json(&metadata_dump(&metadata))),
                format!(
                    "CHAPTER MAP (title page + actual/summary ranges; PDF and printed pages separate): {}",
                    python_json(&Value::Array(metadata.chapter_map.clone()))
                ),
                format!("SUMMARY MAP: {}", python_json(&Value::Array(metadata.summary_map.clone()))),
                "This is the complete generated book-summary ledger for this document; no sections have been ranked away or omitted.".to_string(),
            ];
            if !overall.is_empty() {
                block.extend(["".to_string(), "## Overall generated summary".to_string(), overall.clone()]);
            }
            if !chapters.is_empty() {
                block.extend(["".to_string(), "## Complete chapter/section summary list".to_string()]);
            }
            for (position, chapter) in chapters.iter().enumerate() {
                let Some(object) = chapter.as_object().filter(|_| chapter.is_object()) else { continue };
                let index = position + 1;
                let title = or_default(trimmed(object.get("title")), format!("Section {index}"));
                let summary_text = trimmed(object.get("summary"));
                if summary_text.is_empty() {
                    continue;
                }
                let page_range_value = object.get("page_range_pdf").or_else(|| object.get("page_range"));
                let range = summary_page_range(page_range_value.unwrap_or(&Value::String("not available".into())));
                let pages = page_range_value.and_then(summary_pages);
                let start_pdf = integer(object.get("start_pdf_page"));
                let end_pdf = integer(object.get("end_pdf_page"));
                // `chapter.get("title_pdf_page", start_pdf)`: the default is the chapter's own
                // start page, applied only when the key is absent.
                let title_pdf = match object.get("title_pdf_page") {
                    Some(value) => integer(Some(value)),
                    None => start_pdf,
                };
                let title_printed = integer(object.get("title_printed_page"));
                let printed_range = trimmed(object.get("page_range_printed"));
                let scope = or_default(
                    object.get("summary_scope").map(|value| trimmed(Some(value))).unwrap_or_default(),
                    "generated summary of this chunk/section; not raw full text".to_string(),
                );

                block.extend([
                    String::new(),
                    format!("### {index}. {title}"),
                    format!("PAGE RANGE IN BOOK: {range}"),
                    format!("PAGE RANGE IN BOOK (PDF physical pages): {range}"),
                    format!(
                        "ACTUAL PDF PAGE RANGE: {}-{}",
                        start_pdf.map(|value| value.to_string()).unwrap_or(range.clone()),
                        end_pdf.map(|value| value.to_string()).unwrap_or_else(|| "unknown".to_string())
                    ),
                    format!("CHAPTER TITLE PDF PAGE: {}", title_pdf.map(|value| value.to_string()).unwrap_or_else(|| "unknown".to_string())),
                    format!("CHAPTER TITLE PRINTED PAGE: {}", title_printed.map(|value| value.to_string()).unwrap_or_else(|| "not inferred/unknown".to_string())),
                    format!("PRINTED PAGE RANGE: {}", or_default(printed_range.clone(), "not inferred/unknown".to_string())),
                    format!("SUMMARY PAGE RANGE PDF: {range}"),
                    format!("SUMMARY PAGE RANGE PRINTED: {}", or_default(printed_range, "not inferred/unknown".to_string())),
                    format!("SUMMARY SCOPE: {scope}"),
                    format!("SUMMARY AVAILABLE: {}", flag(object.get("summary_available"))),
                    format!("RAW TEXT AVAILABLE: {}", flag(object.get("raw_text_available"))),
                    "The page range identifies source pages in this same book; the summary itself is not raw full text.".to_string(),
                    summary_text.clone(),
                ]);
                sources.push(Source {
                    document: document.clone(),
                    document_title: Some(metadata.document_title.clone()),
                    chunk: or_default(trimmed(object.get("chunk_file")), format!("summaries/summary.json#chapter-{index}")),
                    pages,
                    source_range: object.get("source_range").cloned(),
                    title: title.clone(),
                    excerpt: slice(&summary_text, 500),
                    match_kind: Some("ingestion-summary".to_string()),
                    page_range: Some(range.clone()),
                    start_pdf_page: start_pdf,
                    end_pdf_page: end_pdf,
                    title_pdf_page: title_pdf,
                    title_printed_page: title_printed,
                    start_printed_page: integer(object.get("start_printed_page")),
                    end_printed_page: integer(object.get("end_printed_page")),
                    // `"summary_page_range_pdf": page_range` — the normalised in-book range,
                    // which is a string ("1-5"), not the ledger's raw pair.
                    summary_page_range_pdf: Some(Value::String(range)),
                    summary_page_range_printed: object.get("page_range_printed").cloned(),
                    summary_available: Some(flag_bool(object.get("summary_available"))),
                    summary_scope: Some(scope),
                    raw_text_available: Some(flag_bool(object.get("raw_text_available"))),
                    chapter: Some(title),
                });
            }
            let topics: Vec<String> = data
                .get("key_topics")
                .and_then(Value::as_array)
                .map(|topics| topics.iter().map(stringify).collect())
                .unwrap_or_default();
            if !topics.is_empty() {
                block.extend(["".to_string(), "## Generated key topics".to_string(), topics.join(", ")]);
            }
            block.push(format!("[BOOK SUMMARY END: document={document}]"));
            blocks.push(block.join("\n"));

            // A document whose chapters all had empty summaries still gets a whole-book source.
            if !sources.iter().any(|source| source.document == *document && source.match_kind.as_deref() == Some("ingestion-summary")) {
                let pages = metadata.total_pdf_pages.filter(|pages| *pages > 0).map(|pages| [1, pages]);
                // Taken out rather than cloned: the metadata is not read again after this.
                let title = std::mem::take(&mut metadata.document_title);
                sources.push(Source {
                    document: document.clone(),
                    document_title: Some(title.clone()),
                    chunk: "summaries/summary.json".to_string(),
                    pages,
                    source_range: None,
                    title,
                    excerpt: slice(&overall, 500),
                    match_kind: Some("ingestion-summary".to_string()),
                    page_range: Some(pages.map(|pair| format!("{}-{}", pair[0], pair[1]))
                        .unwrap_or_else(|| "not available".to_string())),
                    ..Source::default()
                });
            }
        }

        // Coverage: every selected document must appear among the sources, or the summary
        // lane is not a complete framing and the raw path takes over.
        let covered: std::collections::HashSet<&str> = sources.iter().map(|source| source.document.as_str()).collect();
        if blocks.is_empty() || covered.len() < documents.iter().collect::<std::collections::HashSet<&String>>().len() {
            return Ok(None);
        }

        let notes = structure_notes(&entries, question);
        let mut evidence = blocks.join("\n\n");
        if !notes.is_empty() {
            evidence.push_str("\n\n");
            evidence.push_str(
                &notes
                    .iter()
                    .map(|note| format!("[DOCUMENT MAP: document={}; file=map.yaml]\n{}", note.document, note.excerpt))
                    .collect::<Vec<String>>()
                    .join("\n\n"),
            );
        }
        let max_chat_chars = evidence_budget();
        let mut status = "complete";
        if evidence.chars().count() > max_chat_chars {
            evidence = fit_summary_evidence(&blocks, question, max_chat_chars, &notes);
            status = "reduced";
            if evidence.chars().count() > max_chat_chars {
                evidence = format!("{}{}", slice(&evidence, max_chat_chars), "\n\n[evidence truncated to fit chat context budget]");
                status = "truncated";
            }
        }
        let system_prompt = SUMMARY_SYSTEM_PROMPT;
        let (messages, _) = assemble_messages(system_prompt, persona, history, question, &evidence, "Complete generated book summaries:");
        let mut all_sources = sources;
        for note in &notes {
            all_sources.push(Source {
                document: note.document.clone(),
                chunk: note.chunk.clone(),
                title: note.title.clone(),
                excerpt: note.excerpt.clone(),
                ..Source::default()
            });
        }
        Ok(Some(Prepared {
            messages: Some(messages),
            sources: all_sources,
            context_evidence: evidence,
            context_mode: Some("ingestion-summary".to_string()),
            context_status: Some(status),
        }))
    }

    /// Prefer complete generated summaries; retrieve ranked raw chunks only as fallback.
    pub fn prepare_question_payload(
        &self,
        documents: &[String],
        question: &str,
        history: &[Turn],
        top_n: usize,
        persona: Option<&str>,
    ) -> Result<Prepared, ChatError> {
        if is_page_count_question(question) {
            return Ok(self.page_count_prepared(documents));
        }
        let raw_required = requires_raw_evidence(question);
        if !raw_required {
            if let Some(prepared) = self.prepare_summary_payload(documents, question, history, persona)? {
                return Ok(prepared);
            }
        }

        let results = self.retriever.retrieve_across(documents, question, history, top_n)?;
        let entries = self.entries_for(documents);
        let notes = structure_notes(&entries, question);
        let summary_maps: HashMap<&str, ChapterSummaryMap> = entries
            .iter()
            .map(|entry| (entry.document(), chapter_summary_map(&read_summary(entry))))
            .collect();
        // When the map says the printed index is absent, body chunks that happen to contain
        // the word "index" are not evidence of an index.
        let results: Vec<Hit> = if asks_about_index(question) && !notes.is_empty() {
            Vec::new()
        } else {
            results
        };
        if results.is_empty() && notes.is_empty() {
            return Ok(Prepared {
                messages: None,
                sources: Vec::new(),
                context_evidence: String::new(),
                context_mode: Some("raw-chunk-fallback".to_string()),
                context_status: None,
            });
        }
        let no_match_fallback =
            !results.is_empty() && notes.is_empty() && results.iter().all(|hit| hit.match_kind == MatchKind::Fallback);

        let max_chat_chars = evidence_budget();
        // Task 00238: everything appended besides the excerpts is built and measured FIRST,
        // so the assembled evidence is bounded as a whole.
        let orientation = if raw_required {
            self.hybrid_orientation(documents, max_chat_chars / 4)
        } else {
            None
        };
        let orientation_block = orientation.map(|framing| {
            format!(
                "[SUMMARY ORIENTATION: complete generated summaries for the selected documents. \
Use them to orient the answer; cite page-level claims from the ranked excerpts below.]\n{framing}"
            )
        });
        let oriented = orientation_block.is_some();
        let coverage_note = if oriented {
            "Complete generated summaries frame the answer above; the ranked excerpts below are the page-level evidence."
        } else {
            "Summary is unavailable for at least one selected document; raw ranked chunks follow. Do not claim complete generated-summary coverage."
        };
        let mut metadata_blocks: Vec<String> = Vec::new();
        for document in documents {
            let Ok(entry) = self.entry(document) else { continue };
            let metadata = self.metadata(&entry);
            metadata_blocks.push(format!(
                "[RAW-CHUNK DOCUMENT METADATA: document={document}]\n{}\n{coverage_note}",
                // The whole metadata, not the reduced dump: the raw-chunk lane carries the chapter
                // map and the page numbering with it, which is where the summary lane's dump drops them.
                python_json(&serde_json::to_value(&metadata).unwrap_or(Value::Object(Map::new())))
            ));
        }
        let fallback_note = if no_match_fallback {
            "[NOTE: no excerpt directly matched the query terms; the excerpts below are the opening/first sections of the document. Answer only if the excerpts support it; otherwise say the evidence is insufficient.]\n\n"
        } else {
            ""
        };

        let overhead = |blocks: &[String]| -> usize {
            orientation_block.as_ref().map(|block| block.chars().count()).unwrap_or(0)
                + fallback_note.chars().count()
                + blocks.iter().map(|block| block.chars().count() + 2).sum::<usize>()
        };
        let metadata_cap = max_chat_chars / 2;
        if !metadata_blocks.is_empty() && overhead(&metadata_blocks) > metadata_cap {
            let per_block = (metadata_cap
                .saturating_sub(orientation_block.as_ref().map(|block| block.chars().count()).unwrap_or(0))
                .saturating_sub(2 * metadata_blocks.len())
                / metadata_blocks.len())
                .max(400);
            metadata_blocks = metadata_blocks
                .iter()
                .map(|block| {
                    if block.chars().count() > per_block {
                        format!("{}{}", slice(block, per_block), "\n[... metadata truncated to fit chat context budget ...]")
                    } else {
                        block.clone()
                    }
                })
                .collect();
        }
        let evidence_budget_chars = (max_chat_chars.saturating_sub(overhead(&metadata_blocks))).max(1_000);

        // Task 00237: the evidence for a hit is, in order of preference, the whole chapter when
        // it fits this request's fair share, the chapter's generated summary, then the
        // retrieval-trimmed paragraphs. Every hit path goes through that one decision.
        let evidence_hits: Vec<EvidenceHit<'_>> = results
            .iter()
            .map(|hit| {
                let summary = self.chapter_summary(&summary_maps, hit);
                EvidenceHit {
                    document: &hit.document,
                    file: &hit.file,
                    title: &hit.title,
                    page_range: hit.page_range,
                    source_range: hit.source_range.as_deref(),
                    content: &hit.content,
                    full_content: &hit.full_content,
                    chapter_summary: summary,
                }
            })
            .collect();
        let mut evidence_chunks = evidence_blocks(&evidence_hits, evidence_budget_chars);
        evidence_chunks.extend(
            notes
                .iter()
                .map(|note| format!("[DOCUMENT MAP: document={}; file=map.yaml]\n{}", note.document, note.excerpt)),
        );
        let raw_evidence = evidence_chunks.join("\n\n");
        let mut parts: Vec<&str> = Vec::new();
        if let Some(block) = &orientation_block {
            parts.push(block);
        }
        parts.extend(metadata_blocks.iter().map(String::as_str));
        parts.push(raw_evidence.as_str());
        let evidence = format!("{}{}", fallback_note, parts.join("\n\n"));

        let (messages, _) = assemble_messages(RAW_SYSTEM_PROMPT, persona, history, question, &evidence, "Retrieved source excerpts:");
        let mut sources: Vec<Source> = results
            .iter()
            .map(|hit| {
                let title = first_line_title(&hit.content);
                Source {
                    document: hit.document.clone(),
                    chunk: hit.file.clone(),
                    title: title.clone(),
                    excerpt: slice(&hit.content, 500),
                    // `"pages": item["page_range"]` — the hit's physical pair, as the Python
                    // source dict carries it. This path has no `page_range` key.
                    pages: hit.page_range.map(|(start, end)| [start, end]),
                    source_range: hit.source_range.as_deref().map(|range| Value::String(range.to_string())),
                    chapter: Some(if hit.chapter.is_empty() { title } else { hit.chapter.clone() }),
                    ..Source::default()
                }
            })
            .collect();
        for note in &notes {
            sources.push(Source {
                document: note.document.clone(),
                chunk: note.chunk.clone(),
                title: note.title.clone(),
                excerpt: note.excerpt.clone(),
                ..Source::default()
            });
        }
        Ok(Prepared {
            messages: Some(messages),
            sources,
            context_evidence: evidence,
            context_mode: Some(if oriented { "raw-chunk-hybrid" } else { "raw-chunk-fallback" }.to_string()),
            context_status: None,
        })
    }

    /// Frame the answer with the complete generated summaries of every selected document, or
    /// `None` when at least one has no summary or the budget runs out before all are framed.
    fn hybrid_orientation(&self, documents: &[String], budget_chars: usize) -> Option<String> {
        let mut blocks: Vec<String> = Vec::new();
        let mut used: usize = 0;
        for document in documents {
            let entry = self.entry(document).ok()?;
            let summary = Self::summary_md(&entry).trim().to_string();
            if summary.is_empty() {
                return None;
            }
            let room = budget_chars.saturating_sub(used);
            if room < 1_000 {
                return None;
            }
            let summary = if summary.chars().count() > room {
                format!("{}{ORIENTATION_TRUNCATION}", slice(&summary, room))
            } else {
                summary
            };
            blocks.push(format!("[SUMMARY: document={document}]\n{summary}"));
            used += blocks.last().expect("just pushed").chars().count() + 2;
        }
        if blocks.is_empty() {
            None
        } else {
            Some(blocks.join("\n\n"))
        }
    }

    /// The chapter's generated summary, by chunk file and then by casefolded title (task 00237,
    /// leg (2) of the ladder).
    fn chapter_summary<'a>(&self, maps: &'a HashMap<&str, ChapterSummaryMap>, hit: &Hit) -> Option<&'a str> {
        let lookup = maps.get(hit.document.as_str())?;
        lookup
            .summary_for_file(&hit.file)
            .or_else(|| lookup.summary_for_title(&hit.title))
    }

    /// The entries behind a list of documents, dropping one that is not on disk — the same
    /// forgiveness `structure_notes` has, because a missing entry is a missing map.
    fn entries_for(&self, documents: &[String]) -> Vec<ArchiveEntry> {
        documents.iter().filter_map(|document| self.entry(document).ok()).collect()
    }

    fn page_count_prepared(&self, documents: &[String]) -> Prepared {
        let metadata: Vec<BookMetadata> = documents
            .iter()
            .filter_map(|document| self.entry(document).ok().map(|entry| self.metadata(&entry)))
            .collect();
        let (answer, sources) = page_count_payload(&metadata);
        Prepared {
            messages: None,
            sources: sources
                .into_iter()
                .map(|source| Source {
                    document: source.document,
                    document_title: Some(source.document_title),
                    chunk: source.chunk,
                    pages: source.pages,
                    source_range: None,
                    title: source.title,
                    excerpt: source.excerpt,
                    match_kind: Some(source.match_kind.to_string()),
                    page_range: Some(source.page_range),
                    ..Source::default()
                })
                .collect(),
            context_evidence: answer,
            context_mode: Some("deterministic-page-count".to_string()),
            context_status: None,
        }
    }

    /// Answer from one or more archived documents and return traceable sources.
    pub fn answer_question(
        &self,
        documents: &[String],
        question: &str,
        history: &[Turn],
        top_n: usize,
        persona: Option<&str>,
    ) -> Result<Answer, ChatError> {
        if is_greeting(question) {
            return Ok(Answer { answer: GREETING_ANSWER.to_string(), sources: Vec::new(), context_mode: None, needs_clarification: false });
        }
        if documents.len() > 1 && is_ambiguous_followup(question, history) {
            return Ok(Answer {
                answer: CLARIFICATION.to_string(),
                sources: Vec::new(),
                context_mode: Some("clarification".to_string()),
                needs_clarification: true,
            });
        }
        if is_page_count_question(question) {
            let prepared = self.page_count_prepared(documents);
            return Ok(Answer { answer: prepared.context_evidence, sources: prepared.sources, context_mode: prepared.context_mode, needs_clarification: false });
        }
        let prepared = self.prepare_question_payload(documents, question, history, top_n, persona)?;
        let Some(messages) = prepared.messages else {
            return Ok(Answer { answer: NO_SOURCE.to_string(), sources: Vec::new(), context_mode: None, needs_clarification: false });
        };
        let completion = llm::complete(&self.config, &messages, 0.1, None)
            .map_err(|error| ChatError::Llm { base_url: self.config.base_url.clone(), message: error.to_string() })?;
        Ok(Answer {
            answer: completion.content,
            sources: prepared.sources,
            context_mode: prepared.context_mode,
            needs_clarification: false,
        })
    }
}

/// The summary-lane system prompt, verbatim.
const SUMMARY_SYSTEM_PROMPT: &str = concat!(
    "Answer only from the supplied complete generated book summaries. Use every supplied section when relevant; ",
    "do not claim to have searched raw pages. Cite factual claims with document, section, and the exact PAGE RANGE IN BOOK ",
    "shown in metadata. Page ranges identify which part of the same selected book the summary summarizes. ",
    "Generated summaries can omit fine detail; if a very specific requested fact is not present in the supplied summaries, ",
    "say it is not in the supplied summaries rather than guessing; do not invent quotations. ",
    "Use DOCUMENT METADATA and CHAPTER MAP as app-generated facts, but respect page_count_mismatch and unknowns. ",
    "Total PDF page count is deterministic metadata; do not infer total pages from a chapter end, chunk, or summary range. ",
    "Distinguish PDF_PHYSICAL_PAGE from PRINTED_PAGE, CONTENT_PAGE, ACTUAL_PAGE_RANGE, SUMMARY_PAGE_RANGE, and CHUNK_PAGE_RANGE. ",
    "Chapter title pages, start/end PDF pages, printed pages, and summary source ranges are separate. ",
    "A chapter summary is lossy evidence for its stated source range, not raw full text; use raw source for exact detail. ",
    "Conversation history may resolve references but is not evidence. ",
    "Cite every factual claim with the exact document, chapter, chunk filename, and source page range ",
    "(e.g., 'Chapter 3, pages 12-15'); for each claim include the specific page range(s) the answer draws from.",
);

/// The raw-evidence system prompt, verbatim.
const RAW_SYSTEM_PROMPT: &str = concat!(
    "Answer only from the supplied document excerpts. Cite factual claims with the exact document, ",
    "chunk filename, and the source location shown in the source metadata (physical PDF pages or EPUB source pages). If the excerpts do not ",
    "establish an answer, say so and identify the evidence gap. Do not guess or present the author's ",
    "claims as independently verified facts. Conversation history may resolve references but is not evidence. ",
    "Use explicit DOCUMENT METADATA/CHAPTER MAP when present; respect mismatches and unknowns; ",
    "PDF physical pages, printed pages, content pages, actual source ranges, chunk ranges, and summary ranges are distinct; ",
    "do not infer total PDF pages from retrieved excerpts.",
    " Cite every factual claim with the exact document, chunk filename, chapter, and source page range ",
    "(e.g., 'Chapter 3, pages 12-15'); for each claim include the specific page range(s) the answer draws from.",
);

/// Every key `citation::BookMetadata` carries, in the order the Python dict has it.
///
/// The dump is rebuilt from this list rather than filtered in place: removing keys from a JSON
/// map reshuffles the tail, and the evidence carries these dumps as prompt text.
const METADATA_KEYS: &[&str] = &[
    "document", "document_title", "original_pdf_page_count", "total_pdf_pages", "map_total_pages",
    "summary_total_pages", "page_count_source", "page_count_mismatch", "page_count_verified",
    "pdf_page_index_base", "content_start_pdf_page", "content_end_pdf_page", "content_page_count",
    "main_content_page_count", "front_matter_page_count", "back_matter_page_count",
    "first_chapter_title", "first_chapter_start_pdf_page", "first_chapter_title_pdf_page",
    "first_chapter_start_printed_page", "first_chapter_title_printed_page",
    "printed_page_labels_embedded", "printed_page_offset", "printed_numbering_restarts",
    "printed_page_count", "printed_page_map", "unnumbered_pdf_pages", "page_numbering",
    "page_numbering_note", "summary_available", "summary_scope", "raw_text_available",
    "chapter_map", "summary_map", "page_numbering_source",
];

/// The keys the summary lane emits separately or carries at too great a length to repeat.
const DUMP_EXCLUDED: &[&str] = &["chapter_map", "summary_map", "page_numbering", "printed_page_map", "unnumbered_pdf_pages"];

/// The metadata as the evidence dumps carry it: every key the Python dict has, minus the five
/// that are emitted separately or are too large to repeat.
fn metadata_dump(metadata: &BookMetadata) -> Value {
    let value = serde_json::to_value(metadata).unwrap_or_else(|_| Value::Object(Map::new()));
    let source = value.as_object();
    let mut dump = Map::new();
    for key in METADATA_KEYS {
        if DUMP_EXCLUDED.contains(key) {
            continue;
        }
        if let Some(value) = source.and_then(|map| map.get(*key)) {
            dump.insert((*key).to_string(), value.clone());
        }
    }
    Value::Object(dump)
}

/// `str(value)` over a JSON value, empty for a missing or null one.
fn stringify(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// `str(value or "").strip()`.
fn trimmed(value: Option<&Value>) -> String {
    stringify(value.unwrap_or(&Value::Null)).trim().to_string()
}

fn integer(value: Option<&Value>) -> Option<i64> {
    value.and_then(Value::as_i64)
}

/// `flag(value)`, the way `f"{chapter.get('summary_available', True)}"` prints a boolean.
fn flag(value: Option<&Value>) -> String {
    match value {
        Some(Value::Bool(flag)) => if *flag { "True" } else { "False" }.to_string(),
        Some(other) => stringify(other),
        None => "True".to_string(),
    }
}

fn flag_bool(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Null) | None => true,
        Some(other) => !other.to_string().is_empty(),
    }
}

/// `a or b`: the first one that is not falsy.
fn or_default(value: String, fallback: String) -> String {
    if value.trim().is_empty() {
        fallback
    } else {
        value
    }
}

/// `text[:count]`, counted in characters.
fn slice(text: &str, count: usize) -> String {
    text.chars().take(count).collect()
}

/// `content.splitlines()[0].lstrip("# ").strip()`, with an empty body answering empty.
fn first_line_title(content: &str) -> String {
    content.lines().next().map(|line| line.trim_start_matches(['#', ' ']).trim().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A metadata value with only the fields a dump assertion needs filled in.
    pub(super) fn metadata() -> BookMetadata {
        BookMetadata {
            document: "book".to_string(),
            document_title: "The Book".to_string(),
            original_pdf_page_count: None,
            total_pdf_pages: Some(100),
            map_total_pages: None,
            summary_total_pages: None,
            page_count_source: "unknown".to_string(),
            page_count_mismatch: Vec::new(),
            page_count_verified: false,
            pdf_page_index_base: 1,
            content_start_pdf_page: None,
            content_end_pdf_page: None,
            content_page_count: None,
            main_content_page_count: None,
            front_matter_page_count: None,
            back_matter_page_count: None,
            first_chapter_title: None,
            first_chapter_start_pdf_page: None,
            first_chapter_title_pdf_page: None,
            first_chapter_start_printed_page: None,
            first_chapter_title_printed_page: None,
            printed_page_labels_embedded: None,
            printed_page_offset: None,
            printed_numbering_restarts: None,
            printed_page_count: None,
            printed_page_map: Value::Array(Vec::new()),
            unnumbered_pdf_pages: Value::Null,
            page_numbering: Value::Object(Map::new()),
            page_numbering_note: PAGE_KIND_NOTE,
            summary_available: false,
            summary_scope: crate::citation::SUMMARY_SCOPE,
            raw_text_available: false,
            chapter_map: vec![json!({ "title": "Chapter 1" })],
            summary_map: vec![json!({ "title": "Chapter 1" })],
            page_numbering_source: "PDF labels only if embedded; printed numbering is not inferred",
        }
    }

    #[test]
    fn a_first_line_loses_its_heading_marks() {
        assert_eq!(first_line_title("# Chapter 3\n\nBody"), "Chapter 3");
        assert_eq!(first_line_title(""), "");
        assert_eq!(first_line_title("plain"), "plain");
    }

    #[test]
    fn the_metadata_dump_drops_the_five_keys_emitted_elsewhere() {
        let dump = metadata_dump(&metadata());
        for key in ["chapter_map", "summary_map", "page_numbering", "printed_page_map", "unnumbered_pdf_pages"] {
            assert!(dump.get(key).is_none(), "{key} is emitted separately");
        }
        // The order is part of the prompt text, so it is asserted rather than assumed.
        let kept: Vec<&str> = METADATA_KEYS.iter().copied().filter(|key| !DUMP_EXCLUDED.contains(key)).collect();
        let keys: Vec<&String> = dump.as_object().expect("an object").keys().collect();
        assert_eq!(
            keys.iter().map(|key| key.as_str()).collect::<Vec<&str>>(),
            kept,
            "the dump keeps the Python dict's key order"
        );
        // What is left is what the evidence dump carries, including the totals and the source.
        assert_eq!(dump["document_title"], "The Book");
        assert_eq!(dump["total_pdf_pages"], 100);
        assert_eq!(dump["page_count_source"], "unknown");
        assert_eq!(dump["page_numbering_note"], PAGE_KIND_NOTE);
    }

    #[test]
    fn a_missing_or_falsy_field_reads_as_the_fallback_it_prints() {
        assert_eq!(trimmed(Some(&Value::String(" 12-18 ".to_string()))), "12-18");
        assert_eq!(trimmed(Some(&Value::Null)), "");
        assert_eq!(trimmed(None), "");
        assert_eq!(or_default("".to_string(), "not available".to_string()), "not available");
        assert_eq!(or_default("12-18".to_string(), "not available".to_string()), "12-18");
        // `chapter.get('summary_available', True)` prints Python's booleans, not JSON's.
        assert_eq!(flag(None), "True");
        assert_eq!(flag(Some(&Value::Bool(false))), "False");
        assert!(flag_bool(None));
        assert!(!flag_bool(Some(&Value::Bool(false))));
        assert_eq!(integer(Some(&Value::from(7))), Some(7));
        assert_eq!(integer(Some(&Value::String("7".to_string()))), None);
    }
}