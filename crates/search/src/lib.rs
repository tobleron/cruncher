//! BM25 retrieval (task 00244, Phase 4).
//!
//! The index is a file: `data/archive/<entry>/search_index.json`, built by
//! `utils.build_bm25_index` and read back by the chat stage, which also lazily builds
//! and caches one on first query. This crate builds, reads and writes that same
//! document, and scores a query against it with the same constants — `k1 = 1.5`,
//! `b = 0.75` — so the top-k a Rust caller gets is the top-k the Python one gets.
//!
//! Tokenisation is `[\w'-]+` on lowercased text, keeping tokens longer than two
//! characters (`utils.tokenize_search`). The `\w` class is reproduced by hand rather
//! than pulled in as a regex dependency: word characters are alphanumeric-or-underscore,
//! plus the apostrophe and hyphen the class allows.
//!
//! **The index is derived, not source.** `search_index.json` is gitignored, a clone
//! without one still verifies, and `REBUILDABLE_ARCHIVE_FILES` tolerates its absence —
//! so building it here is idempotent by design.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const BM25_K1: f64 = 1.5;
pub const BM25_B: f64 = 0.75;
pub const INDEX_FORMAT: u32 = 1;

/// Special casing, the way CPython's `str.lower()` does it: a capital sigma
/// (U+03A3) lowercases to the medial sigma (U+03C3) inside a word and to the final
/// one (U+03C2) at its end, and a final sigma already in the text stays final. One
/// Greek word in *The Secret Rituals of the O.T.O.* — `ΙΘΦΑΛΛΟΣ` — told the
/// difference before this was handled: a per-character fold gave `ιθφαλλοσ`.
const CAPITAL_SIGMA: char = '\u{03A3}';
const MEDIAL_SIGMA: char = '\u{03C3}';
const FINAL_SIGMA: char = '\u{03C2}';

/// Lowercase word tokens longer than two characters.
///
/// Lowercasing is the full Unicode fold, the way `text.lower()` does it — an ASCII-only
/// fold leaves accented capitals upper-case, which splits a token in two and cost two of
/// the thirteen indexes their `doc_freqs` before it was fixed.
pub fn tokenize(text: &str) -> Vec<String> {

    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    // Reused so the fold does not allocate per character over a 5-million-token corpus.
    let mut folded = String::new();
    // Whether the token's last character came from a capital sigma, which is the case
    // where the final form applies.
    let mut sigma_terminated = false;
    for c in text.chars() {
        folded.clear();
        if c == CAPITAL_SIGMA {
            folded.push(MEDIAL_SIGMA);
        } else {
            folded.extend(c.to_lowercase());
        }
        for lowered in folded.chars() {
            if lowered.is_alphanumeric() || lowered == '_' || lowered == '\'' || lowered == '-' {
                current.push(lowered);
                sigma_terminated = c == CAPITAL_SIGMA;
            } else if !current.is_empty() {
                if current.chars().count() > 2 {
                    finish(&mut current, sigma_terminated, &mut tokens);
                } else {
                    current.clear();
                    sigma_terminated = false;
                }
            }
        }
    }
    if current.chars().count() > 2 {
        finish(&mut current, sigma_terminated, &mut tokens);
    } else {
        current.clear();
    }
    tokens
}

/// Hand a finished token over, taking the final-sigma form when it ended on a capital.
fn finish(current: &mut String, sigma_terminated: bool, tokens: &mut Vec<String>) {
    if sigma_terminated && current.ends_with(MEDIAL_SIGMA) {
        let _ = current.pop();
        current.push(FINAL_SIGMA);
    }
    tokens.push(std::mem::take(current));
}

/// The index document, in the eight keys `build_bm25_index` writes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Index {
    pub format_version: u32,
    pub algorithm: String,
    pub num_docs: usize,
    pub avgdl: f64,
    pub doc_lengths: BTreeMap<String, usize>,
    pub term_freqs: BTreeMap<String, BTreeMap<String, usize>>,
    pub doc_freqs: BTreeMap<String, usize>,
    pub idf: BTreeMap<String, f64>,
}

/// Build an index from `(document id, content)` pairs, in the order given.
pub fn build(documents: &[(String, String)]) -> Index {
    let n = documents.len().max(1);
    let mut doc_lengths = BTreeMap::new();
    let mut term_freqs: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut doc_freqs = BTreeMap::new();
    let mut total_len = 0usize;

    for (doc_id, content) in documents {
        let tokens = tokenize(content);
        total_len += tokens.len();
        doc_lengths.insert(doc_id.clone(), tokens.len());
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for token in &tokens {
            *counts.entry(token.clone()).or_insert(0) += 1;
        }
        for (term, count) in counts {
            term_freqs.entry(term.clone()).or_default().insert(doc_id.clone(), count);
            *doc_freqs.entry(term).or_insert(0) += 1;
        }
    }

    let avgdl = total_len as f64 / n as f64;
    let idf = doc_freqs
        .iter()
        .map(|(term, df)| (term.clone(), 1.0 + n as f64 / (1.0 + *df as f64)))
        .collect();

    Index {
        format_version: INDEX_FORMAT,
        algorithm: "bm25".to_string(),
        num_docs: n,
        avgdl,
        doc_lengths,
        term_freqs,
        doc_freqs,
        idf,
    }
}

impl Index {
    /// One document's BM25 score for a list of query tokens.
    pub fn score(&self, doc_id: &str, query_tokens: &[String], k1: f64, b: f64) -> f64 {
        if self.num_docs == 0 || query_tokens.is_empty() {
            return 0.0;
        }
        let length = self.doc_lengths.get(doc_id).copied().unwrap_or(0);
        let length_norm = if self.avgdl > 0.0 {
            1.0 - b + b * (length as f64 / self.avgdl)
        } else {
            1.0 - b
        };
        let n = self.num_docs as f64;
        query_tokens.iter().fold(0.0f64, |score, term| {
            let tf = self.term_freqs.get(term).and_then(|by_doc| by_doc.get(doc_id)).copied().unwrap_or(0);
            if tf == 0 {
                return score;
            }
            let idf = self.idf.get(term).copied().unwrap_or_else(|| {
                let df = self.doc_freqs.get(term).copied().unwrap_or(0);
                1.0 + n / (1.0 + df as f64)
            });
            score + (idf * (tf as f64 * (k1 + 1.0))) / (tf as f64 + k1 * length_norm)
        })
    }

    /// Every document's score for a query, ordered by score then by document id.
    pub fn rank(&self, query_tokens: &[String], k1: f64, b: f64) -> Vec<(String, f64)> {
        let mut scored: Vec<(String, f64)> = self
            .doc_lengths
            .keys()
            .map(|doc_id| (doc_id.clone(), self.score(doc_id, query_tokens, k1, b)))
            .collect();
        scored.sort_by(|left, right| {
            right.1.partial_cmp(&left.1).unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.0.cmp(&right.0))
        });
        scored
    }
}

/// Read an entry's `search_index.json`.
pub fn read_index(path: impl AsRef<Path>) -> std::io::Result<Index> {
    let bytes = std::fs::read(path.as_ref())?;
    serde_json::from_slice(&bytes).map_err(|error| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{}: {error}", path.as_ref().display()))
    })
}

/// CPython's `repr` of a float: shortest round-trip form, integral values keeping a decimal
/// point (`3.0`, not `3`). The same rule `summarize::payload` applies when it prints a value
/// the way an f-string would; `search` keeps its own copy because it sits below `summarize`.
fn python_float(value: f64) -> String {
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

/// The index document as `json.dumps(index, indent=2, sort_keys=True)` writes it: every key
/// sorted, two-space indentation, strings escaped `ensure_ascii`, floats in Python's `repr`
/// shape. Bytes matter here — the `--build-index` command compares an existing
/// `search_index.json` against the rebuilt one before deciding whether an entry is
/// `unchanged`, so a difference in escaping would report a rebuild where nothing changed.
pub fn to_json_sorted(index: &Index) -> String {
    let mut out = String::from("{\n");
    let entries = [
        ("algorithm", python_string(&index.algorithm)),
        ("avgdl", python_float(index.avgdl)),
        ("doc_freqs", counts(&index.doc_freqs, TOP_LEVEL)),
        ("doc_lengths", counts(&index.doc_lengths, TOP_LEVEL)),
        ("format_version", index.format_version.to_string()),
        ("idf", floats(&index.idf, TOP_LEVEL)),
        ("num_docs", index.num_docs.to_string()),
        ("term_freqs", nested(&index.term_freqs, TOP_LEVEL)),
    ];
    let last = entries.len() - 1;
    for (position, (key, value)) in entries.iter().enumerate() {
        out.push_str(&format!("  {}: {}", python_string(key), value));
        out.push_str(if position == last { "\n" } else { ",\n" });
    }
    out.push_str("}\n");
    out
}

/// A JSON string as `json.dumps` writes it with the default `ensure_ascii=True`.
fn python_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if (c as u32) < 0x7f => out.push(c),
            c => {
                // Above ASCII, `ensure_ascii` escapes; a character outside the BMP goes out
                // as a surrogate pair, the way Python writes one.
                let code = c as u32;
                if code > 0xFFFF {
                    let adjusted = code - 0x10000;
                    out.push_str(&format!("\\u{:04x}\\u{:04x}", 0xD800 + (adjusted >> 10), 0xDC00 + (adjusted & 0x3FF)));
                } else {
                    out.push_str(&format!("\\u{:04x}", code));
                }
            }
        }
    }
    out.push('"');
    out
}

/// The column a top-level key is written at, two spaces in. `json.dumps(…, indent=2)` indents a
/// map's own entries one level below the column of the key it is assigned to and closes the map
/// at that column, so `depth` here is the *key's* column and `block` derives both from it.
pub const TOP_LEVEL: usize = 2;

fn block(body: Vec<String>, depth: usize) -> String {
    let indent = " ".repeat(depth * 2);
    format!("{{\n{indent}{}\n{}}}", body.join(&format!(",\n{indent}")), " ".repeat((depth - 1) * 2))
}

fn counts(values: &std::collections::BTreeMap<String, usize>, depth: usize) -> String {
    if values.is_empty() {
        return "{}".to_string();
    }
    let body: Vec<String> = values
        .iter()
        .map(|(key, value)| format!("{}: {}", python_string(key), value))
        .collect();
    block(body, depth)
}

fn floats(values: &std::collections::BTreeMap<String, f64>, depth: usize) -> String {
    if values.is_empty() {
        return "{}".to_string();
    }
    let body: Vec<String> = values
        .iter()
        .map(|(key, value)| format!("{}: {}", python_string(key), python_float(*value)))
        .collect();
    block(body, depth)
}

fn nested(values: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>>, depth: usize) -> String {
    if values.is_empty() {
        return "{}".to_string();
    }
    // Each document map is a key one level below the term, so it indents from that column.
    let body: Vec<String> = values
        .iter()
        .map(|(term, by_document)| format!("{}: {}", python_string(term), counts(by_document, depth + 1)))
        .collect();
    block(body, depth)
}

/// Write an entry's `search_index.json` with the bytes `--build-index` writes.
///
/// The document goes through `to_json_sorted`, not through serde's pretty printer: the two agree
/// in value and disagree in key order and float shape, and `--build-index` decides `unchanged`
/// against the file, so a second writer that formats differently would report a rebuild forever.
pub fn write_index(path: impl AsRef<Path>, index: &Index) -> std::io::Result<PathBuf> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, to_json_sorted(index))?;
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenisation_keeps_words_longer_than_two_characters() {
        // `-` and `'` are inside the class, so `42-page` and `it's` stay whole tokens.
        assert_eq!(tokenize("Hello, world! It's a 42-page river charter."),
                vec!["hello", "world", "it's", "42-page", "river", "charter"]);
        assert!(tokenize("a to of in").is_empty());
        assert_eq!(tokenize("  "), Vec::<String>::new());
    }

    #[test]
    fn an_index_records_what_the_capture_records() {
        let documents = vec![
            ("chunk_001.md".to_string(), "the river charter".to_string()),
            ("chunk_002.md".to_string(), "the abbey charter".to_string()),
        ];
        let index = build(&documents);
        assert_eq!(index.num_docs, 2);
        assert_eq!(index.doc_freqs.get("the"), Some(&2));
        assert_eq!(index.doc_freqs.get("river"), Some(&1));
        assert_eq!(index.doc_lengths.get("chunk_001.md"), Some(&3));
        assert!((index.avgdl - 3.0).abs() < 1e-9);
        // idf = 1 + N / (1 + df)
        assert!((index.idf.get("river").copied().unwrap_or(0.0) - (1.0 + 2.0 / 2.0)).abs() < 1e-9);
    }

    #[test]
    fn a_term_in_one_document_scores_only_that_document() {
        let documents = vec![
            ("a.md".to_string(), "charter charter charter".to_string()),
            ("b.md".to_string(), "abbey river".to_string()),
        ];
        let index = build(&documents);
        let query = vec!["charter".to_string()];
        assert!(index.score("a.md", &query, BM25_K1, BM25_B) > 0.0);
        assert_eq!(index.score("b.md", &query, BM25_K1, BM25_B), 0.0);
        let ranked = index.rank(&query, BM25_K1, BM25_B);
        assert_eq!(ranked.first().map(|(id, _)| id.as_str()), Some("a.md"));
    }

    #[test]
    fn the_serialised_document_indents_a_nested_map_a_level_below_its_key() {
        // `json.dumps(…, indent=2, sort_keys=True)` puts a map's entries two spaces below the
        // column of the key it is assigned to and closes it at that column. The bytes are the
        // contract: `--build-index` compares them against the file before calling an entry
        // unchanged, so an off-by-one indent would report a rebuild forever.
        let index = build(&[("a.md".to_string(), "charter".to_string())]);
        let serialized = to_json_sorted(&index);
        assert!(serialized.starts_with("{\n  \"algorithm\": \"bm25\",\n"), "{serialized}");
        assert!(serialized.contains("\n  \"doc_freqs\": {\n    \"charter\": 1\n  },\n"), "{serialized}");
        assert!(serialized.contains("\n  \"term_freqs\": {\n    \"charter\": {\n      \"a.md\": 1\n    }\n  }\n"), "{serialized}");
        assert!(serialized.ends_with("}\n"), "{serialized}");
        assert_eq!(serialized.lines().count(), serialized.matches('\n').count());
    }

    #[test]
    fn an_empty_query_scores_nothing() {
        let index = build(&[("a.md".to_string(), "text".to_string())]);
        assert_eq!(index.score("a.md", &[], BM25_K1, BM25_B), 0.0);
    }
}