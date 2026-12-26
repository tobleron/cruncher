//! What a question asks for, and whether it can be answered on its own (task 00244).
//!
//! Port of `_python_scripts/chat/retrieval.py`'s question parsing and the follow-up resolution,
//! plus `chat.py`'s `is_greeting`. `QUESTION_STOPWORDS` lives here so nothing that needs
//! it has to import the chat stage: the retrieval turns a question into search terms with
//! it, and the follow-up resolution drops the same words from inherited terms.
//!
//! The stopword list, the chapter words and the pronoun list are the Python sets
//! verbatim — they are not vocabulary judgements that can be improved without the
//! ranking moving, and the ranking is what the oracle recorded.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

/// Stopwords for question-term extraction (task 056).
pub const QUESTION_STOPWORDS: &[&str] = &[
    "what", "when", "where", "which", "who", "whom", "why", "how", "does", "did", "the", "and",
    "for", "from", "with", "about", "this", "that", "are", "was", "were", "has", "have", "chapter",
    "section", "document", "book", "discuss", "describe", "tell",
];

/// True when a token is a stopword. Compared as given: the question is lowercased first,
/// and the list is lower-case.
pub fn is_stopword(token: &str) -> bool {
    QUESTION_STOPWORDS.contains(&token)
}

/// Spelled-out chapter numbers, including hyphenated compounds ("twenty-one").
pub fn chapter_word(word: &str) -> Option<u32> {
    Some(match word {
        "one" => 1, "two" => 2, "three" => 3, "four" => 4, "five" => 5, "six" => 6, "seven" => 7,
        "eight" => 8, "nine" => 9, "ten" => 10, "eleven" => 11, "twelve" => 12, "thirteen" => 13,
        "fourteen" => 14, "fifteen" => 15, "sixteen" => 16, "seventeen" => 17, "eighteen" => 18,
        "nineteen" => 19, "twenty" => 20, "thirty" => 30, "forty" => 40, "fifty" => 50,
        "sixty" => 60, "seventy" => 70, "eighty" => 80, "ninety" => 90, "hundred" => 100,
        _ => return None,
    })
}

/// Numeric chapter value from a digit, a spelled-out word, or a hyphenated pair.
pub fn parse_chapter_token(token: &str) -> Option<u32> {
    let token = token.trim().to_lowercase();
    if !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()) {
        return token.parse::<u32>().ok();
    }
    if let Some(value) = chapter_word(&token) {
        return Some(value);
    }
    let parts: Vec<&str> = token.split('-').collect();
    if parts.len() == 2 {
        if let (Some(first), Some(second)) = (chapter_word(parts[0]), chapter_word(parts[1])) {
            return Some(first + second);
        }
    }
    None
}

/// The words a question carries, long enough to search on and not a stopword.
///
/// `search::tokenize` is the same rule the Python side applies — `[\w'-]+` on the
/// lowercased text, longer than two characters — so the query terms and the index's
/// terms are cut by one tokeniser rather than two.
pub fn question_words(question_lower: &str) -> HashSet<String> {
    search::tokenize(question_lower)
        .into_iter()
        .filter(|token| !is_stopword(token))
        .collect()
}

/// Everything the question says about what to retrieve (parsed once).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionSignals {
    pub question_lower: String,
    pub words: HashSet<String>,
    pub requested_chapters: HashSet<u32>,
    pub pages: Vec<u32>,
    pub asks_opening: bool,
    pub asks_ending: bool,
    pub asks_index: bool,
    pub asks_bibliography: bool,
}

impl QuestionSignals {
    /// True when the question carries a term, a chapter or a position.
    ///
    /// A cited page alone does not count: "p. 42" is scored by `score_chunk`, and when
    /// nothing covers it the caller falls back.
    pub fn searchable(&self) -> bool {
        !self.words.is_empty()
            || !self.requested_chapters.is_empty()
            || self.asks_opening
            || self.asks_ending
            || self.asks_index
            || self.asks_bibliography
    }
}

/// Parse a question into the terms and structural requests retrieval scores by.
pub fn question_signals(question: &str) -> QuestionSignals {
    let question_lower = question.to_lowercase();
    let words = question_words(&question_lower);
    let requested_chapters = chapter_regex()
        .captures_iter(&question_lower)
        .filter_map(|captures| parse_chapter_token(&captures[1]))
        .collect();
    let pages = page_regex()
        .captures_iter(&question_lower)
        .filter_map(|captures| captures[1].parse::<u32>().ok())
        .collect();
    QuestionSignals {
        question_lower: question_lower.clone(),
        words,
        requested_chapters,
        pages,
        asks_opening: opening_regex().is_match(&question_lower),
        asks_ending: ending_regex().is_match(&question_lower),
        asks_index: index_regex().is_match(&question_lower),
        asks_bibliography: bibliography_regex().is_match(&question_lower),
    }
}

// --- follow-ups ---------------------------------------------------------------

/// Pronouns and deictics: a follow-up carries no terms of its own.
const FOLLOWUP_PRONOUNS: &[&str] = &[
    "it", "its", "that", "this", "those", "these", "them", "they", "their", "theirs",
    "he", "she", "him", "her", "hers", "his", "himself", "herself", "itself", "one",
    "ones", "one's", "there", "here", "so", "such",
];

/// A question that is only an ellipsis ("and also…", "what about…") inherits terms too.
fn ellipsis_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(concat!(
            r"^(?i:and|also|what about|how about|more|again|continue|go on|why|how|then|",
            r"and then|ok|okay|sure)\b",
        ))
        .expect("the ellipsis pattern compiles")
    })
}

fn word_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"[\w'-]+").expect("the word pattern compiles"))
}

fn bare_word_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"[\w']+").expect("the pronoun pattern compiles"))
}

fn own_terms(question: &str) -> Vec<String> {
    word_regex()
        .find_iter(&question.to_lowercase())
        .map(|token| token.as_str().to_string())
        .filter(|token| token.chars().count() > 2 && !is_followup_pronoun(token) && !is_stopword(token))
        .collect()
}

fn has_pronoun(question: &str) -> bool {
    let lowered = question.to_lowercase();
    bare_word_regex()
        .find_iter(&lowered)
        .any(|token| FOLLOWUP_PRONOUNS.contains(&token.as_str()))
}

fn is_followup_pronoun(token: &str) -> bool {
    FOLLOWUP_PRONOUNS.contains(&token)
}

/// One conversation turn, as the chat stage hands history over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

/// Searchable terms from the recent user turns, pronouns and stopwords dropped.
pub fn conversation_terms(history: &[Turn], max_turns: usize) -> Vec<String> {
    let user_turns: Vec<&Turn> = history
        .iter()
        .filter(|turn| turn.role == "user" && !turn.content.trim().is_empty())
        .collect();
    let recent: &[&Turn] = &user_turns[user_turns.len().saturating_sub(max_turns)..];
    recent
        .iter()
        .flat_map(|turn| search::tokenize(&turn.content.to_lowercase()))
        .filter(|token| !is_followup_pronoun(token) && !is_stopword(token))
        .collect()
}

/// Resolve a follow-up against the conversation; returns `(query, inherited_terms)`.
///
/// A pronoun or a one-term question inherits terms from the recent user turns, so "what
/// does it say about the abbey?" can still retrieve. The question comes back untouched
/// with no inherited terms when nothing is ambiguous.
pub fn resolve_query(question: &str, history: &[Turn]) -> (String, Vec<String>) {
    let question = question.trim();
    if question.is_empty() {
        return (question.to_string(), Vec::new());
    }
    let own = own_terms(question);
    let inherited = conversation_terms(history, 2);
    let short_followup = own.len() <= 1 || ellipsis_regex().is_match(&trimmed(question));
    if (has_pronoun(question) || short_followup) && !inherited.is_empty() {
        return ((question.to_string() + " " + &inherited.join(" ")).trim().to_string(), inherited);
    }
    (question.to_string(), Vec::new())
}

/// True when a multi-document question cannot be attributed to one document.
pub fn is_ambiguous_followup(question: &str, history: &[Turn]) -> bool {
    let own = own_terms(question);
    let anchored = !conversation_terms(history, 2).is_empty();
    own.len() <= 1
        && !anchored
        && (has_pronoun(question) || ellipsis_regex().is_match(&trimmed(question)))
}

/// Python's `strip(" ?!.")`, which removes those characters from both ends.
fn trimmed(question: &str) -> String {
    question.trim_matches(|c: char| c == ' ' || c == '?' || c == '!' || c == '.').to_string()
}

// --- greetings ---------------------------------------------------------------

const GREETINGS: &[&str] = &[
    "hi", "hii", "hello", "hey", "hiya", "heya", "howdy", "yo", "sup",
    "greetings", "good morning", "good afternoon", "good evening",
    "good day", "morning", "afternoon", "evening",
    "thanks", "thank you", "thanks you", "thx", "ty", "cheers",
    "ok", "okay", "k", "kk", "cool", "nice", "great",
    "bye", "goodbye", "see you", "see ya",
];

/// True when the message is only a short greeting or acknowledgement, not a question.
pub fn is_greeting(question: &str) -> bool {
    let cleaned: String = question
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c.is_whitespace() || *c == '\'')
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    if words.is_empty() {
        return false;
    }
    let joined = words.join(" ");
    if GREETINGS.contains(&joined.as_str()) {
        return true;
    }
    words.len() == 2
        && words[1] == "there"
        && ["hi", "hello", "hey", "hiya", "heya"].contains(&words[0])
}

// --- the patterns the question parsing needs ---------------------------------

fn chapter_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)\bchapter\s+(\d{1,3}|[a-z]+(?:-[a-z]+)?)\b").expect("the chapter pattern compiles")
    })
}

fn page_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)\bp(?:age)?\s*\.?\s*(\d+)\b").expect("the page pattern compiles")
    })
}

fn opening_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)\b(opening|beginning|first)\s+(?:chapter|section)\b").expect("the opening pattern compiles")
    })
}

fn ending_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)\b(last|final|ending)\s+(?:chapter|section)\b").expect("the ending pattern compiles")
    })
}

fn index_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"(?i)\bindex\b").expect("the index pattern compiles"))
}

fn bibliography_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)\b(bibliography|references)\b").expect("the bibliography pattern compiles")
    })
}

/// Does a question ask about an index, anywhere? (the evidence stage asks this before
/// it drops body chunks that merely contain the word.)
pub fn asks_about_index(question: &str) -> bool {
    index_regex().is_match(question)
}