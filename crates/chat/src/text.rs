//! Word-token helpers shared by the scoring and the trim (task 00244, Phase 4).
//!
//! `search::tokenize` is the pipeline's query tokeniser — `[\w'-]+` on the lowercased
//! text, longer than two characters — and the retrieval uses it for the question and the
//! inherited terms. Two places need the class **without** the length filter: a chunk
//! title is matched word by word against the query, and a trimmed paragraph is tested for
//! shared words, and both count one-letter and two-letter matches. They go through
//! `word_tokens` so the character class exists once.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

fn word_class() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"[\w'-]+").expect("the word class compiles"))
}

/// Every word token of the lowercased text, of any length.
pub fn word_tokens(text: &str) -> HashSet<String> {
    word_class()
        .find_iter(&text.to_lowercase())
        .map(|token| token.as_str().to_string())
        .collect()
}

