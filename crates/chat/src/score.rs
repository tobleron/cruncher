//! Scoring one candidate chunk against the question (task 00244, Phase 4).
//!
//! Port of `_python_scripts/chat/retrieval.py`: `ScoringPlan` and `score_chunk`, the bonuses,
//! the fusion helpers and the vector helpers the optional semantic lane scales with.
//! Keyword BM25 comes first, then the title match, then the structural bonuses the
//! question asked for (an index back matter, a requested chapter, the opening or the
//! final chapter, a cited physical page), and the semantic term when the lane is on.
//!
//! **The seam.** The semantic lane is `SentenceTransformer` over the same chunks, which
//! has no Rust equivalent yet (`fastembed` is the planned stand-in, task `00244`'s
//! dependency map). `semantic_scores` is therefore an injected map — empty on every
//! path the Python side runs today, because `sentence-transformers` is not installed in
//! the portable venv — and the parity run compares the keyword-only result.

use std::collections::HashMap;

use sha2::Digest;

use crate::budget::trim_chunk_content;
use crate::chunks::Chunk;
use crate::question::QuestionSignals;
use crate::text::word_tokens;

/// Weight of terms inherited from earlier conversation turns (task 058).
pub const INHERITED_WEIGHT: f64 = 0.4;
/// An index or bibliography question rewards the back matter that is it.
pub const BONUS_INDEX_BACK_MATTER: f64 = 30.0;
/// A requested chapter number outranks the keyword score.
pub const BONUS_REQUESTED_CHAPTER: f64 = 100.0;
/// A cited physical page prefers the chunk whose span contains it.
pub const BONUS_PAGE_MATCH: f64 = 8.0;
/// The opening or final chapter bonus.
pub const BONUS_POSITION: f64 = 20.0;
/// The title match is capped, so a repeated term cannot carry a chunk.
pub const TITLE_CAP: f64 = 6.0;
/// A chunk with nothing in its title when the question asks for an index.
pub const OFF_TOPIC_SCALE: f64 = 0.25;
/// The fusion constant of `reciprocal_rank_fusion`.
pub const RRF_K: f64 = 60.0;

/// How a hit got into the result set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchKind {
    /// Scored against the question.
    Scored,
    /// Nothing matched; the document's opening chunks stand in (`_fallback_chunks`).
    Fallback,
}

/// One retrieval hit, in the shape `capture_oracle.capture_hits` records.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub document: String,
    pub file: String,
    pub title: String,
    /// `chapter_label` when the title carries a number, otherwise the title.
    pub chapter: String,
    pub page_range: Option<(u32, u32)>,
    pub source_range: Option<String>,
    pub score: f64,
    pub text_score: f64,
    /// The retrieval-trimmed paragraphs.
    pub content: String,
    /// The whole chapter, so the evidence assembly can send it entire when it fits.
    pub full_content: String,
    pub match_kind: MatchKind,
}

impl Hit {
    /// The digest the oracle records over a hit's evidence.
    pub fn content_sha256(&self) -> String {
        hex::encode(sha2::Sha256::digest(self.content.as_bytes()))
    }

    /// The identity a hit keeps across per-document result lists.
    pub fn result_key(&self) -> (String, String) {
        (self.document.clone(), self.file.clone())
    }
}

/// The prepared context every candidate chunk is scored against.
pub struct ScoringPlan<'a> {
    pub document: String,
    pub index: &'a search::Index,
    pub query_list: Vec<String>,
    pub inherited_list: Vec<String>,
    pub semantic_scores: HashMap<String, f64>,
    pub max_chapter_number: u32,
    pub trim_paragraphs: usize,
    pub trim_chars: usize,
}

/// Score one chunk against the question; `None` when it scored nothing.
pub fn score_chunk(plan: &ScoringPlan<'_>, chunk: &Chunk, signals: &QuestionSignals) -> Option<Hit> {
    let text_score = plan.index.score(&chunk.file, &plan.query_list, search::BM25_K1, search::BM25_B);
    let text_score = if plan.inherited_list.is_empty() {
        text_score
    } else {
        text_score + INHERITED_WEIGHT
            * plan.index.score(&chunk.file, &plan.inherited_list, search::BM25_K1, search::BM25_B)
    };

    let mut score = text_score;
    let title_tokens = word_tokens(&chunk.title);
    let title_hits = plan
        .query_list
        .iter()
        .filter(|word| title_tokens.contains(*word))
        .count() as f64;
    score += TITLE_CAP.min(2.0 * title_hits);

    // An index question should retrieve the actual index back matter, not chapters that
    // merely discuss an index. Illustration indexes stay eligible when the question asks
    // about illustrations.
    if signals.asks_index {
        if back_matter(&chunk.title, &["index"]) {
            score += BONUS_INDEX_BACK_MATTER;
        } else {
            score *= OFF_TOPIC_SCALE;
        }
    }
    if signals.asks_bibliography {
        if back_matter(&chunk.title, &["bibliography", "references"]) {
            score += BONUS_INDEX_BACK_MATTER;
        } else {
            score *= OFF_TOPIC_SCALE;
        }
    }

    if let Some(number) = chunk.chapter_number {
        if signals.requested_chapters.contains(&number) {
            score += BONUS_REQUESTED_CHAPTER;
        }
        if signals.asks_opening && number == 1 {
            score += BONUS_POSITION;
        }
        // Keep the final numbered chapter ahead of appendices and references.
        if signals.asks_ending && number == plan.max_chapter_number {
            score += BONUS_POSITION;
        }
    }

    // If the user cites a physical page, prefer the chunk whose source span contains it;
    // do not accidentally reuse another map entry.
    for page in &signals.pages {
        if let Some((start, end)) = chunk.page_range {
            if start <= *page && *page <= end {
                score += BONUS_PAGE_MATCH;
            }
        }
    }

    if let Some(similarity) = plan.semantic_scores.get(&chunk.file) {
        score += *similarity;
    }

    if score <= 0.0 {
        return None;
    }
    Some(Hit {
        document: plan.document.clone(),
        file: chunk.file.clone(),
        title: chunk.title.clone(),
        chapter: chunk
            .chapter_label
            .clone()
            .unwrap_or_else(|| chunk.title.clone()),
        page_range: chunk.page_range,
        source_range: chunk.source_range.clone(),
        score,
        text_score,
        content: trim_chunk_content(
            &chunk.content,
            &signals.words.iter().cloned().collect::<Vec<String>>(),
            plan.trim_paragraphs,
            plan.trim_chars,
        ),
        full_content: chunk.content.clone(),
        match_kind: MatchKind::Scored,
    })
}

/// True when the title is the back matter named — `re.match(r"^index(?:\s|$)")`: the
/// name, then whitespace or the end of the title.
fn back_matter(title: &str, names: &[&str]) -> bool {
    let lowered = title.to_lowercase();
    names.iter().any(|name| {
        if !lowered.starts_with(name) {
            return false;
        }
        match lowered.chars().nth(name.chars().count()) {
            None => true,
            Some(character) => character.is_whitespace(),
        }
    })
}

/// Every value scaled into 0..1, keeping the keys (a span of 0 maps to 0.0).
pub fn minmax(values: &HashMap<String, f64>) -> HashMap<String, f64> {
    if values.is_empty() {
        return HashMap::new();
    }
    let low = values.values().cloned().fold(f64::INFINITY, f64::min);
    let high = values.values().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = high - low;
    values
        .iter()
        .map(|(key, value)| {
            let scaled = if span > 0.0 { (value - low) / span } else { 0.0 };
            (key.clone(), scaled)
        })
        .collect()
}

/// Normalise a vector to length one; a zero vector comes back as it went in.
pub fn unit_vector(vector: &[f64]) -> Vec<f64> {
    let norm = vector.iter().map(|component| component * component).sum::<f64>().sqrt();
    if norm > 0.0 {
        vector.iter().map(|component| component / norm).collect()
    } else {
        vector.to_vec()
    }
}

/// Fuse per-document rankings into one list; `score` becomes the fused rank score.
///
/// The first appearance of a hit fixes its place, and ties keep that order — the way the
/// Python side's insertion-ordered dictionary plus a stable sort does it.
pub fn reciprocal_rank_fusion(ranked: &[&[Hit]]) -> Vec<Hit> {
    let mut credit: HashMap<(String, String), f64> = HashMap::new();
    let mut originals: Vec<Hit> = Vec::new();
    for list in ranked {
        for (rank, hit) in list.iter().enumerate() {
            let key = hit.result_key();
            let value = 1.0 / (RRF_K + rank as f64 + 1.0);
            let fresh = !credit.contains_key(&key);
            *credit.entry(key).or_insert(0.0) += value;
            if fresh {
                originals.push(hit.clone());
            }
        }
    }
    let mut merged: Vec<Hit> = originals
        .into_iter()
        .map(|mut hit| {
            hit.score = *credit.get(&hit.result_key()).unwrap_or(&0.0);
            hit
        })
        .collect();
    merged.sort_by(|left, right| right.score.partial_cmp(&left.score).unwrap_or(std::cmp::Ordering::Equal));
    merged
}

/// Give every selected document at least one hit, keeping the ranking intact.
pub fn ensure_one_per_document(results: &[Hit], per_document: &[&[Hit]], documents: &[String], top_n: usize) -> Vec<Hit> {
    if documents.is_empty() || documents.len() > top_n {
        return results.to_vec();
    }
    let mut results: Vec<Hit> = results.to_vec();
    let mut present: Vec<String> = results.iter().map(|hit| hit.document.clone()).collect();
    for (document, ranked) in documents.iter().zip(per_document.iter()) {
        if present.contains(document) || ranked.is_empty() {
            continue;
        }
        let candidate = ranked[0].clone();
        present.push(document.clone());
        results.push(candidate);
    }
    results.sort_by(|left, right| right.score.partial_cmp(&left.score).unwrap_or(std::cmp::Ordering::Equal));
    results.truncate(top_n.max(documents.len()));
    results
}