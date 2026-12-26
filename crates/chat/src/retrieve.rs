//! The retrieval run: resolve the entry, read the chunks, choose the index, apply the
//! relevance floor and the no-signal fallback (task 00244, Phase 4).
//!
//! This is the sequence `chat.py::find_relevant_chunks` keeps — the arithmetic per
//! candidate is `score::score_chunk`. Three steps are worth naming:
//!
//! - **The index is chosen, not assumed.** A precomputed `search_index.json` is used when
//!   it is present, in the index format the pipeline writes, and its `num_docs` and
//!   `doc_lengths` still match the chunk files on disk; otherwise one is built on the fly
//!   (`search::build`) and cached for the session, the way `load_search_index` does.
//! - **The relevance floor is relative.** Nothing is returned below half the top score,
//!   floored at 1.0, so a weak match does not reach the evidence.
//! - **A question with no signal still gets source.** "hi", "what is it about?" and other
//!   meta questions fall back to the document's opening chunks rather than failing with
//!   "no relevant source chunks".
//!
//! Two sessions of caches live here, keyed on the entry's fingerprint (name and size per
//! file) so reprocessing a document invalidates them: the chunk entries and the index.
//! Both are `Rc`-shared, which makes a retrieval run single-threaded — the same shape the
//! Python `DocumentChat` has.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;

use crate::budget::{DEFAULT_TRIM_CHARS, DEFAULT_TRIM_PARAGRAPHS};
use crate::chunks::{read_chunk, Chunk};
use crate::entry::ArchiveEntry;
use crate::error::ChatError;
use crate::question::{is_greeting, question_signals, resolve_query, Turn};
use crate::score::{ensure_one_per_document, reciprocal_rank_fusion, score_chunk, Hit, ScoringPlan};

/// The retrieval budget as the environment sets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrimSettings {
    pub paragraphs: usize,
    pub chars: usize,
}

impl Default for TrimSettings {
    fn default() -> Self {
        TrimSettings { paragraphs: DEFAULT_TRIM_PARAGRAPHS, chars: DEFAULT_TRIM_CHARS }
    }
}

/// Read the two `DATA_CRUNCHER_*` settings the budget is bound by, falling back to the
/// defaults when they are absent or unparsable.
pub fn trim_settings() -> TrimSettings {
    let unsigned = |name: &str, fallback: usize| -> usize {
        std::env::var(name)
            .ok()
            .and_then(|value| value.trim().parse::<usize>().ok())
            .unwrap_or(fallback)
    };
    TrimSettings {
        paragraphs: unsigned("DATA_CRUNCHER_CHUNK_TRIM_PARAS", DEFAULT_TRIM_PARAGRAPHS),
        chars: unsigned("DATA_CRUNCHER_CHUNK_TRIM_CHARS", DEFAULT_TRIM_CHARS),
    }
}

/// One question, and the optional lanes the caller may hand over.
pub struct Request<'a> {
    pub document: &'a str,
    pub question: &'a str,
    pub top_n: usize,
    pub inherited_terms: &'a [String],
    /// Cosine similarity per chunk file, scaled into 0..1. Empty on every path the
    /// pipeline runs today: the semantic lane needs `SentenceTransformer`, which has no
    /// Rust equivalent yet (task `00244`'s dependency map names `fastembed`).
    pub semantic_scores: &'a HashMap<String, f64>,
}

impl<'a> Request<'a> {
    /// A keyword-only request over one document.
    pub fn keyword(document: &'a str, question: &'a str, top_n: usize) -> Request<'a> {
        Request { document, question, top_n, inherited_terms: &[], semantic_scores: no_semantic_scores() }
    }
}

/// The empty semantic map, shared: every path runs keyword-only until the embedding
/// model has a Rust stand-in.
pub fn no_semantic_scores() -> &'static HashMap<String, f64> {
    static EMPTY: OnceLock<HashMap<String, f64>> = OnceLock::new();
    EMPTY.get_or_init(HashMap::new)
}

/// A chat session over one archive directory.
#[derive(Debug)]
pub struct Retriever {
    archive_dir: PathBuf,
    indexes: RefCell<HashMap<String, IndexSlot>>,
    chunks: RefCell<HashMap<String, ChunkSlot>>,
}

#[derive(Debug, Clone)]
struct IndexSlot {
    fingerprint: String,
    index: Option<Rc<search::Index>>,
}

#[derive(Debug, Clone)]
struct ChunkSlot {
    fingerprint: String,
    chunks: Rc<Vec<Chunk>>,
}

impl Retriever {
    /// A session over `data/archive/`.
    pub fn new(archive_dir: impl AsRef<Path>) -> Self {
        Retriever {
            archive_dir: archive_dir.as_ref().to_path_buf(),
            indexes: RefCell::new(HashMap::new()),
            chunks: RefCell::new(HashMap::new()),
        }
    }

    pub fn archive_dir(&self) -> &Path {
        &self.archive_dir
    }

    /// Resolve one document's entry, unpacking a compressed payload when there is one.
    pub fn entry(&self, document: &str) -> Result<ArchiveEntry, ChatError> {
        ArchiveEntry::resolve(&self.archive_dir, document)
    }

    /// The chunk entries of one document, read and cached for the session.
    fn chunks_for(&self, entry: &ArchiveEntry) -> Rc<Vec<Chunk>> {
        let fingerprint = entry.fingerprint().describe();
        let document = entry.document().to_string();
        let cached = self.chunks.borrow().get(&document).cloned();
        if let Some(slot) = cached {
            if slot.fingerprint == fingerprint {
                return slot.chunks;
            }
        }
        let is_epub = entry.is_epub();
        let chunks: Vec<Chunk> = entry
            .chunk_names()
            .into_iter()
            .filter_map(|name| entry.chunk(&name).map(|content| read_chunk(&name, &content, is_epub)))
            .collect();
        let chunks = Rc::new(chunks);
        self.chunks
            .borrow_mut()
            .insert(document, ChunkSlot { fingerprint, chunks: Rc::clone(&chunks) });
        chunks
    }

    /// The precomputed index for one entry, or one built from its chunks.
    pub fn search_index(&self, entry: &ArchiveEntry, chunks: &[Chunk]) -> Rc<search::Index> {
        let fingerprint = entry.fingerprint().describe();
        let document = entry.document().to_string();
        let cached = self.indexes.borrow().get(&document).cloned();
        if let Some(slot) = cached {
            if slot.fingerprint == fingerprint {
                if let Some(index) = slot.index {
                    return index;
                }
            }
        }
        let index = self.precomputed_index(entry).unwrap_or_else(|| {
            let documents: Vec<(String, String)> = chunks
                .iter()
                .map(|chunk| (chunk.file.clone(), chunk.content.clone()))
                .collect();
            Rc::new(search::build(&documents))
        });
        self.indexes
            .borrow_mut()
            .insert(document, IndexSlot { fingerprint, index: Some(Rc::clone(&index)) });
        index
    }

    /// The written `search_index.json`, when it is there, in the right format, and still
    /// describes the chunk files on disk.
    fn precomputed_index(&self, entry: &ArchiveEntry) -> Option<Rc<search::Index>> {
        let path = entry.directory().join("search_index.json");
        if !path.is_file() && !entry.has_file("search_index.json") {
            return None;
        }
        let bytes = entry.read_bytes("search_index.json")?;
        let index: search::Index = serde_json::from_slice(&bytes).ok()?;
        if index.format_version != search::INDEX_FORMAT {
            return None;
        }
        if !matches_chunks(entry, &index) {
            return None;
        }
        Some(Rc::new(index))
    }

    /// Run one question against one document.
    pub fn retrieve(&self, request: &Request<'_>) -> Result<Vec<Hit>, ChatError> {
        let entry = self.entry(request.document)?;
        if !entry.has_chunks() {
            eprintln!("  ✗ No chunks found for: {}", request.document);
            return Ok(Vec::new());
        }
        let trim = trim_settings();
        let signals = question_signals(request.question);
        let chunks = self.chunks_for(&entry);
        let index = self.search_index(&entry, &chunks);

        let max_chapter_number = chunks
            .iter()
            .filter_map(|chunk| chunk.chapter_number)
            .max()
            .unwrap_or(0);
        let plan = ScoringPlan {
            document: request.document.to_string(),
            index: &index,
            query_list: sorted_terms(&signals.words),
            inherited_list: sorted_terms(
                &request
                    .inherited_terms
                    .iter()
                    .filter(|term| !signals.words.contains(*term))
                    .cloned()
                    .collect(),
            ),
            semantic_scores: request.semantic_scores.clone(),
            max_chapter_number,
            trim_paragraphs: trim.paragraphs,
            trim_chars: trim.chars,
        };

        let mut results: Vec<Hit> = chunks
            .iter()
            .filter_map(|chunk| score_chunk(&plan, chunk, &signals))
            .collect();
        // Sorted by score descending, and by file name within one score, so a run is
        // reproducible. The Python side sorts by score alone over an unsorted glob, which
        // leaves ties in whatever order the directory listing came back in.
        results.sort_by(|left, right| {
            right
                .score
                .partial_cmp(&left.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.file.cmp(&right.file))
        });
        if let Some(top) = results.first() {
            let floor = 1.0f64.max(top.score * 0.5);
            results.retain(|hit| hit.score >= floor);
        }
        // Nothing scored AND the question carries no searchable signal at all — fall back
        // to the document's opening chunks instead of failing with no source.
        let no_searchable_terms = !signals.searchable() && !is_greeting(request.question);
        if results.is_empty() && !chunks.is_empty() && no_searchable_terms {
            return Ok(self.fallback_chunks(&[request.document.to_string()], request.top_n));
        }
        results.truncate(request.top_n);
        Ok(results)
    }

    /// Several documents at once: resolve the follow-up, retrieve per document, fuse the
    /// rankings and give every selected document a hit. This is the retrieval half of
    /// `evidence.prepare_question_payload`; the prompt assembly stays behind the seam.
    pub fn retrieve_across(
        &self,
        documents: &[String],
        question: &str,
        history: &[Turn],
        top_n: usize,
    ) -> Result<Vec<Hit>, ChatError> {
        let (resolved, inherited) = resolve_query(question, history);
        let per_document: Vec<Vec<Hit>> = documents
            .iter()
            .map(|document| {
                self.retrieve(&Request {
                    document,
                    question: &resolved,
                    top_n,
                    inherited_terms: &inherited,
                    semantic_scores: no_semantic_scores(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let ranked: Vec<&[Hit]> = per_document.iter().map(Vec::as_slice).collect();
        let fused = reciprocal_rank_fusion(&ranked);
        Ok(ensure_one_per_document(&fused, &ranked, documents, top_n))
    }

    /// The opening chunks of each document, when nothing matched the query.
    pub fn fallback_chunks(&self, documents: &[String], top_n: usize) -> Vec<Hit> {
        let mut fallback: Vec<Hit> = Vec::new();
        for document in documents {
            let Ok(entry) = self.entry(document) else { continue };
            let chunks = self.chunks_for(&entry);
            for chunk in chunks.iter() {
                fallback.push(Hit {
                    document: document.clone(),
                    file: chunk.file.clone(),
                    title: chunk.title.clone(),
                    chapter: chunk.title.clone(),
                    page_range: chunk.page_range,
                    source_range: chunk.source_range.clone(),
                    score: 0.0,
                    text_score: 0.0,
                    content: chunk.content.clone(),
                    full_content: chunk.content.clone(),
                    match_kind: crate::score::MatchKind::Fallback,
                });
            }
        }
        fallback.sort_by(|left, right| {
            left
                .document
                .cmp(&right.document)
                .then_with(|| left.file.cmp(&right.file))
        });
        fallback.truncate(top_n);
        fallback
    }
}

/// A written index still describes the chunks on disk: the same count, and the same names.
fn matches_chunks(entry: &ArchiveEntry, index: &search::Index) -> bool {
    if !entry.has_chunks() {
        return false;
    }
    let on_disk: Vec<String> = entry.chunk_names();
    if index.num_docs != on_disk.len() {
        return false;
    }
    let mut written: Vec<&String> = index.doc_lengths.keys().collect();
    written.sort_unstable();
    on_disk.iter().zip(written.iter()).all(|(current, written)| current == *written)
}

/// Deterministic, sorted query terms — the order `bm25_score` sums in.
fn sorted_terms(terms: &std::collections::HashSet<String>) -> Vec<String> {
    let mut sorted: Vec<String> = terms.iter().cloned().collect();
    sorted.sort();
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trim_settings_fall_back_to_the_measured_defaults() {
        let settings = trim_settings();
        assert!(settings.paragraphs > 0);
        assert!(settings.chars > 0);
    }

    #[test]
    fn a_missing_entry_is_named_rather_than_retrieved_from() {
        let retriever = Retriever::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
        let error = retriever.entry("no_such_document");
        assert!(matches!(error, Err(ChatError::Entry { .. })), "{error:?}");
    }
}