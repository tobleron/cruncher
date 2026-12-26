//! Non-English term protection (task 00244, Phase 5).
//!
//! `restore_protected_terms` from `_python_scripts/processing/editorial.py` (task `028`): after the
//! model has copy-edited a chapter, the exact source spelling of tokens the dictionary does
//! not know is put back **programmatically**, never by asking the model. A token is protected
//! when it is alphabetic, four characters or longer, absent from the system word list, and not
//! a near-miss of a dictionary word — so an ordinary misspelling stays correctable.
//!
//! `DATA_CRUNCHER_PRESERVE_TERMS` names a user-maintained file of terms to protect regardless
//! of the dictionary (one per line, `#` comments).

use std::path::Path;

/// The system word lists the Python source tries, in order.
const WORD_LISTS: &[&str] = &["/usr/share/dict/words", "/usr/share/dict/american-english"];

/// The near-miss cutoff of `difflib.get_close_matches(…, cutoff=0.82)`.
pub const NEAR_MISS_CUTOFF: f64 = 0.82;

/// The system word list, case-folded. An absent list protects nothing automatically, which is
/// the Python behaviour: `protected_terms` returns empty when the dictionary is unavailable.
pub fn english_words() -> Vec<String> {
    for path in WORD_LISTS {
        let Ok(contents) = std::fs::read_to_string(path) else { continue };
        let words: Vec<String> = contents
            .lines()
            .map(str::trim)
            .filter(|word| !word.is_empty() && word.chars().all(|c| c.is_alphabetic()))
            .map(|word| word.to_lowercase())
            .collect();
        if !words.is_empty() {
            return words;
        }
    }
    Vec::new()
}

/// `[A-Za-z]{4,}` — ASCII letters only, four or more.
pub fn ascii_tokens(body: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in body.chars() {
        if c.is_ascii_alphabetic() {
            current.push(c);
        } else if current.len() >= 4 {
            tokens.push(std::mem::take(&mut current));
        } else {
            current.clear();
        }
    }
    if current.len() >= 4 {
        tokens.push(current);
    }
    tokens
}

/// Tokens in `body` that look intentionally non-English, deduplicated in first-seen order.
pub fn protected_terms(body: &str, words: &[String]) -> Vec<String> {
    if words.is_empty() {
        return Vec::new();
    }
    let mut protected: Vec<String> = Vec::new();
    for token in ascii_tokens(body) {
        let folded = token.to_lowercase();
        if words.contains(&folded) {
            continue;
        }
        if crate::difflib::has_match_near(&folded, words, NEAR_MISS_CUTOFF) {
            continue; // a likely typo or garble — leave it for the editor
        }
        if !protected.contains(&token) {
            protected.push(token);
        }
    }
    protected
}

/// The user's own list: one term per line, `#` lines skipped.
pub fn load_glossary(path: impl AsRef<Path>) -> Vec<String> {
    let Ok(contents) = std::fs::read_to_string(path.as_ref()) else { return Vec::new() };
    contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// A `[*_]*`-wrapped occurrence of `token`, `re.I`, with letter boundaries either side.
///
/// `re`'s pattern is `(?<![A-Za-z])([*_]*)TOKEN([*_]*)(?![A-Za-z])`: the lookarounds sit
/// outside the two greedy emphasis runs, so the boundaries are checked at the **match** edges,
/// not the token edges, and each quantifier backtracks when its edge fails. In "x\*xxii\*." the
/// longest match fails its lookbehind (a letter precedes it) and the engine takes the match
/// starting inside the run instead, which is why the captured body reads "x\*xxii.".
fn occurrence(polished: &str, token: &str, from: usize) -> Option<(usize, usize)> {
    let lower = polished.to_lowercase();
    let needle = token.to_lowercase();
    let bytes = polished.len();
    let mut search = from;
    while search < bytes {
        let found = lower[search..].find(&needle)? + search;
        let ends_at = found + needle.len();
        // The greedy `[*_]*` runs and the two lookarounds, in the order the engine tries them:
        // match starts scan left to right, and each greedy quantifier backtracks from longest
        // to shortest. A run that starts against a letter fails its lookbehind, and the engine
        // moves on to the next start inside that run rather than giving up on the occurrence.
        let run_start = polished[..found].trim_end_matches(['*', '_']).len();
        // How many emphasis characters the trailing run can take — the *removed* prefix, not the
        // length of what is left after trimming.
        let tail = &polished[ends_at..];
        let trailing = tail.len() - tail.trim_start_matches(['*', '_']).len();
        for start in run_start..=found {
            let before_letter = start > 0 && polished[..start].chars().next_back().map(|c| c.is_ascii_alphabetic()).unwrap_or(false);
            if before_letter {
                continue;
            }
            for consumed in (0..=trailing).rev() {
                let end = ends_at + consumed;
                let after_letter = end < bytes && polished[end..].chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false);
                if after_letter {
                    continue;
                }
                return Some((start, end));
            }
        }
        // No match at this occurrence: the engine resumes one character later.
        search = found + 1;
    }
    None
}

/// Put the source spelling of protected terms back into a polished body, stripping any
/// emphasis the model added around them. Returns the corrected body and the terms restored,
/// longest first, `sorted(terms, key=len, reverse=True)` in the Python source.
pub fn restore_protected_terms(source_body: &str, polished_body: &str, extra_terms: &[String], words: &[String]) -> (String, Vec<String>) {
    // The word list is passed in rather than cached globally, so a caller — and a test —
    // decides which list applies. `editorial.py` caches it with `lru_cache(maxsize=1)`.
    let mut terms = protected_terms(source_body, words);
    for term in extra_terms {
        if !terms.iter().any(|seen| seen == term) {
            terms.push(term.clone());
        }
    }
    // Longest first; equal lengths keep first-seen order, which Python's `sorted` also does
    // (its sort is stable, so the input order decides the ties).
    terms.sort_by_key(|term| std::cmp::Reverse(term.chars().count()));

    let mut body = polished_body.to_string();
    let mut restored: Vec<String> = Vec::new();
    for term in &terms {
        let mut cursor = 0;
        let mut replaced = String::new();
        let mut source = body.as_str();
        let mut matched = false;
        while let Some((start, end)) = occurrence(source, term, cursor) {
            replaced.push_str(&source[..start]);
            replaced.push_str(term);
            source = &source[end..];
            cursor = 0;
            matched = true;
        }
        replaced.push_str(source);
        body = replaced;
        // One report per term, not per occurrence: `pattern.sub` is one call and
        // `restored.append(tok)` runs once, whether the term appeared twice or thirty times.
        if matched {
            restored.push(term.clone());
        }
    }
    (body, restored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_ascii_letters_of_four_or_more() {
        assert_eq!(ascii_tokens("river, 42-page abbey café ïθφαλλος"), vec!["river".to_string(), "page".to_string(), "abbey".to_string()]);
    }

    #[test]
    fn an_unknown_word_that_is_not_a_typo_is_protected_and_a_typo_is_not() {
        let words = vec!["charter".to_string(), "river".to_string()];
        assert_eq!(protected_terms("the Kabbalah and the river", &words), vec!["Kabbalah"]);
        // "charder" is a near miss of "charter", so the editor may fix it.
        assert!(protected_terms("the charter and the charder", &words).is_empty());
        // No dictionary protects nothing rather than everything.
        assert!(protected_terms("Kabbalah", &[]).is_empty());
    }

    #[test]
    fn the_source_spelling_returns_and_added_emphasis_leaves() {
        // An empty word list protects nothing on its own, so only the extra term returns —
        // measured against `editorial.py` with the same inputs.
        let (restored, terms) =
            restore_protected_terms("the Kabbalah of O.T.O.", "the *kabbalah* of o.t.o.", &["O.T.O.".to_string()], &[]);
        assert_eq!(restored, "the *kabbalah* of O.T.O.");
        assert_eq!(terms, vec!["O.T.O.".to_string()]);
    }

    #[test]
    fn an_extra_term_is_protected_even_when_the_word_list_knows_it() {
        // The same small list Python was run with, so the expectations are its own.
        let words: Vec<String> = ["charter", "river", "kabbalah"].into_iter().map(str::to_string).collect();
        assert!(protected_terms("the Kabbalah of O.T.O. river charter", &words).is_empty());
        let (restored, terms) = restore_protected_terms("the River Charter", "*River* charter", &["River".to_string()], &words);
        assert_eq!(restored, "River charter");
        assert_eq!(terms, vec!["River".to_string()]);
        // A near miss stays correctable, and a word inside a longer word is left alone.
        assert_eq!(restore_protected_terms("the charder", "the charder", &[], &words).0, "the charder");
    }

    #[test]
    fn a_word_inside_a_longer_word_is_left_alone() {
        // `(?![A-Za-z])` after the trailing emphasis run: `Xcharters` is one word.
        let (restored, _) = restore_protected_terms("the charter", "Xcharters", &[], &[]);
        assert_eq!(restored, "Xcharters");
    }

    #[test]
    fn emphasis_is_stripped_and_the_term_is_reported_once() {
        // Two bugs pinned here, both found against the real chunks: the trailing emphasis run is
        // measured as the characters it removes (not the length of what remains, which used to eat
        // the bracket after the term), and a term appearing twice is reported once, the way
        // `pattern.sub` followed by one `restored.append(tok)` does.
        let words: Vec<String> = ["charter", "page"].iter().map(|word| word.to_string()).collect();
        // `page` is a dictionary word, so only `html` is protected and the emphasis around `page`
        // is left for the editor; adding it as a preserved term takes both.
        let (restored, terms) = restore_protected_terms("page 599.html", "*page* 599.*html*", &["html".to_string()], &words);
        assert_eq!(restored, "*page* 599.html");
        assert_eq!(terms, vec!["html".to_string()]);
        let (both, reported) = restore_protected_terms("page 599.html", "*page* 599.*html*", &["html".to_string(), "page".to_string()], &words);
        assert_eq!(both, "page 599.html");
        assert_eq!(reported.len(), 2);
    }

    #[test]
    fn a_glossary_skips_comments_and_blanks() {
        let path = std::env::temp_dir().join("editorial-glossary-test.txt");
        std::fs::write(&path, "# intentional terms\nKabbalah\n\nO.T.O.\n").expect("writes");
        assert_eq!(load_glossary(&path), vec!["Kabbalah".to_string(), "O.T.O.".to_string()]);
        assert!(load_glossary(std::env::temp_dir().join("absent-glossary.txt")).is_empty());
    }
}