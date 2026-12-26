//! Shaping what the model is given (task 00244, Phase 4, last half).
//!
//! Port of `_python_scripts/chat/evidence.py`'s payload-building half: the shared message assembly,
//! the output contract, the persona line, the raw-evidence detector, the evidence fitting,
//! the structure notes and the budget. The two context paths that end here — complete
//! generated summaries, and ranked raw chunks as the fallback — live in [`crate::answer`],
//! because they read the archive and retrieve.
//!
//! What is here is pure: a question, some evidence bodies and a budget in, a message list out.
//! No archive access and no endpoint call, which is why the parity job can compare a payload
//! byte for byte rather than through the model.
//!
//! Two Python details are reproduced rather than tidied away, because the prompt text was
//! tuned against them:
//!
//! - lengths are counted in **characters**, not bytes (`len()` on a `str`), so every cut
//!   here is a `chars().count()`;
//! - a page-range or metadata dump is rendered with Python's `json.dumps` separators
//!   (`", "` and `": "`), which [`crate::answer`] emits through [`python_json`].

use std::sync::OnceLock;

use regex::Regex;

use crate::entry::ArchiveEntry;
use crate::question::{asks_about_index, Turn};

/// The shared conversation-history window (task 061): the web UI and the LLM payloads send
/// the same number of recent messages.
pub const CHAT_HISTORY_LIMIT: usize = 8;

/// One character of a history message, cut the way `content[:4000]` cuts it.
pub const HISTORY_CHARS: usize = 4000;

/// The output contract appended to every system prompt. The blank line is part of it, as it
/// is in `evidence.OUTPUT_CONTRACT`, which is concatenated straight onto the system prompt.
pub const OUTPUT_CONTRACT: &str = "\
\n\nOutput contract: structure the answer as 'Answer:' then 'Evidence:' (with citations), \
'Confidence:' (high/medium/low + why), 'Gaps:' (what is not established; explicitly say \
insufficient evidence rather than guessing), and 'Suggested follow-ups:'.";

/// The style lines, keyed by the persona name. `default` is empty, so no line is appended.
pub const PERSONA_PROMPTS: &[(&str, &str)] = &[
    ("default", ""),
    ("concise", "Style: Be concise and direct. Use short paragraphs or bullet points and avoid filler."),
    ("analytical", "Style: Be analytical and structured. Break down key claims, supporting evidence, and nuances systematically."),
    ("argumentative", "Style: Adopt a critical, devil's-advocate lens. Cross-examine the author's claims, highlight unsupported assertions or counter-evidence, and challenge weak reasoning strictly using the excerpts."),
    ("socratic", "Style: Use a Socratic style. Guide the reader step by step through the evidence and pose clarifying follow-up questions grounded in the text."),
    ("academic", "Style: Use a formal academic tone with precise attribution, careful hedging, and explicit methodological caveats."),
];

/// The ceiling on retrieved evidence characters for one request: `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`,
/// floored at 4 000.
pub const MIN_EVIDENCE_CHARS: usize = 4_000;
pub const DEFAULT_EVIDENCE_CHARS: usize = 120_000;

/// The marker the summary framing appends when a summary is cut to fit (task 0102).
pub const ORIENTATION_TRUNCATION: &str = "\n[... summary truncated to fit chat context budget ...]";

/// What a persona resolved to, and whether the name was unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonaNote {
    /// The style line to append — empty for `default` and for an unknown name.
    pub prompt: &'static str,
    /// `unknown persona 'x'; using 'default'`, the line the Python logger prints once.
    pub unknown: Option<String>,
}

/// `_persona_note`: the style line for a persona name, case-folded.
pub fn persona_note(persona: Option<&str>) -> PersonaNote {
    let key = persona.unwrap_or("default").to_lowercase();
    match PERSONA_PROMPTS.iter().find(|(name, _)| *name == key) {
        Some((_, prompt)) => PersonaNote { prompt, unknown: None },
        None => PersonaNote {
            prompt: PERSONA_PROMPTS
                .iter()
                .find(|(name, _)| *name == "default")
                .map(|(_, prompt)| *prompt)
                .unwrap_or(""),
            unknown: Some(format!("unknown persona {:?}; using 'default'", persona.unwrap_or("default"))),
        },
    }
}

// --- the raw-evidence detector ------------------------------------------------

fn raw_required_patterns() -> &'static [Regex] {
    static REGEXES: OnceLock<Vec<Regex>> = OnceLock::new();
    REGEXES.get_or_init(|| {
        [
            r"(?i)\bexact(?:ly|\s+word|\s+wording|\s+text|\s+quote)?\b",
            r"(?i)\bword[ -]for[ -]word\b",
            r"(?i)\bverbatim\b",
            r"(?i)\bquot(e|ation|ed)\b",
            r"(?i)\bexact words\b",
            r"(?i)\bas written\b",
            r"(?i)\bon page\b",
            r"(?i)\bp(?:age)?\s*\.?\s*\d+\b",
            r"(?i)\bpage\s+\d+\b",
            r"(?i)\bwhat does (?:the\s+)?(?:book|text|author|it)\s+say\b",
            r"(?i)\bcompare\b",
            r"(?i)\bcontrast\b",
            r"(?i)\bdifference between\b",
            r"(?i)\bvs\.?\b",
            r"(?i)\bversus\b",
        ]
        .iter()
        .map(|pattern| Regex::new(pattern).expect("the raw-evidence patterns compile"))
        .collect()
    })
}

fn summary_preferred_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)\b(overview|summar(y|ize|ise)|tl;?dr|key points|main points|in general|broadly)\b")
            .expect("the summary-preferred pattern compiles")
    })
}

fn verbatim_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)\bexact|\bquote\b|verbatim").expect("the verbatim pattern compiles")
    })
}

/// True when the question needs page-level source text, not a generated summary.
pub fn requires_raw_evidence(question: &str) -> bool {
    if question.is_empty() {
        return false;
    }
    // A summary-shaped question stays on the summary lane unless it also asks for
    // wording, which the second test is deliberately loose about (no `\b` on either end
    // of `exact`, and none before `verbatim`).
    if summary_preferred_regex().is_match(question) && !verbatim_regex().is_match(question) {
        return false;
    }
    raw_required_patterns().iter().any(|pattern| pattern.is_match(question))
}

// --- the evidence fitting -----------------------------------------------------

/// The lines a summary block carries that are bookkeeping, not content.
const BOILERPLATE_PREFIXES: &[&str] = &[
    "PDF_PHYSICAL_PAGE", "PAGE RANGE IN BOOK", "ACTUAL PDF PAGE RANGE",
    "CHAPTER TITLE PDF PAGE", "CHAPTER TITLE PRINTED PAGE", "PRINTED PAGE RANGE",
    "SUMMARY PAGE RANGE PDF", "SUMMARY PAGE RANGE PRINTED", "SUMMARY SCOPE",
    "SUMMARY AVAILABLE", "RAW TEXT AVAILABLE",
    "The page range identifies source pages", "This is the complete generated",
];

fn question_terms(question: &str) -> Vec<String> {
    static TERM: OnceLock<Regex> = OnceLock::new();
    let regex = TERM.get_or_init(|| Regex::new(r"[\w'-]+").expect("the term pattern compiles"));
    let mut terms: Vec<String> = regex
        .find_iter(&question.to_lowercase())
        .map(|found| found.as_str().to_string())
        .filter(|term| term.chars().count() > 2)
        .collect();
    terms.sort();
    terms.dedup();
    terms
}

fn section_lines(block: &str) -> String {
    let kept: Vec<&str> = block
        .lines()
        .filter(|line| !BOILERPLATE_PREFIXES.iter().any(|prefix| line.trim_start().starts_with(prefix)))
        .collect();
    kept.join("\n").trim().to_string()
}

/// Reduce whole summary blocks to the ones this question actually concerns, ordered by how
/// often the question's terms occur in them and cut at `max_chars`.
pub fn fit_summary_evidence(blocks: &[String], question: &str, max_chars: usize, notes: &[StructureNote]) -> String {
    let terms = question_terms(question);
    let relevance = |text: &str| -> usize {
        let lower = text.to_lowercase();
        terms.iter().map(|term| lower.matches(term).count()).sum()
    };

    let mut reduced: Vec<String> = blocks.iter().map(|block| section_lines(block)).collect();
    // Stable, so blocks of equal relevance keep their original order (Python's `sorted` is
    // stable over the same generator order).
    reduced.sort_by_key(|text| std::cmp::Reverse(relevance(text)));

    let mut out: Vec<String> = Vec::new();
    let mut used: usize = 0;
    for text in reduced.iter().filter(|text| !text.is_empty()) {
        let size = text.chars().count();
        if used + size + 2 > max_chars {
            break;
        }
        used += size + 2;
        out.push(text.clone());
    }
    if !notes.is_empty() {
        let joined = document_map_notes(notes);
        if used + joined.chars().count() + 2 <= max_chars {
            out.push(joined);
        }
    }
    out.join("\n\n")
}

/// `"\n\n".join(f"[DOCUMENT MAP: {document}]\n{excerpt}")` — the shape `fit_summary_evidence`
/// appends inside the summary context.
fn document_map_notes(notes: &[StructureNote]) -> String {
    notes
        .iter()
        .map(|note| format!("[DOCUMENT MAP: {}]\n{}", note.document, note.excerpt))
        .collect::<Vec<String>>()
        .join("\n\n")
}

// --- the structure notes ------------------------------------------------------

/// A map warning about an absent printed index, for a question asking about one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StructureNote {
    pub document: String,
    pub title: String,
    pub chunk: String,
    /// `pages: None` on every note this builds — a map warning carries no pages.
    pub pages: Option<[u32; 2]>,
    pub excerpt: String,
}

impl StructureNote {
    /// The JSON shape the sources list carries.
    pub fn as_json(&self) -> serde_json::Value {
        serde_json::json!({
            "document": self.document,
            "title": self.title,
            "chunk": self.chunk,
            "pages": self.pages,
            "excerpt": self.excerpt,
        })
    }
}

/// Map warnings for a question asking about an index. An entry whose `map.yaml` is absent
/// or unparsable is skipped, which is what the Python `except (OSError, ValueError)` does.
pub fn structure_notes(entries: &[ArchiveEntry], question: &str) -> Vec<StructureNote> {
    let wanted = asks_about_index(question);
    let mut notes = Vec::new();
    for entry in entries {
        let map = crate::citation::read_map(entry);
        let Some(warnings) = map.get("warnings").and_then(serde_json::Value::as_array) else {
            continue;
        };
        for warning in warnings {
            let Some(text) = warning.as_str() else { continue };
            if wanted && text.to_lowercase().contains("index") {
                notes.push(StructureNote {
                    document: entry.document().to_string(),
                    title: "Document structure warning".to_string(),
                    chunk: "map.yaml".to_string(),
                    pages: None,
                    excerpt: text.to_string(),
                });
            }
        }
    }
    notes
}

// --- the budget ---------------------------------------------------------------

/// `max(4000, int(DATA_CRUNCHER_LLM_MAX_CHAT_CHARS))`, the conservative ceiling on one
/// request's retrieved evidence characters.
pub fn evidence_budget() -> usize {
    std::env::var("DATA_CRUNCHER_LLM_MAX_CHAT_CHARS")
        .ok()
        .and_then(|value| value.trim().parse::<i64>().ok())
        .map(|value| value.max(0) as usize)
        .unwrap_or(DEFAULT_EVIDENCE_CHARS)
        .max(MIN_EVIDENCE_CHARS)
}

// --- the message assembly -----------------------------------------------------

/// System prompt + persona + output contract, the history window, then the question.
pub fn assemble_messages(
    system_prompt: &str,
    persona: Option<&str>,
    history: &[Turn],
    question: &str,
    evidence: &str,
    evidence_label: &str,
) -> (Vec<llm::Message>, PersonaNote) {
    let note = persona_note(persona);
    let mut system = system_prompt.to_string();
    if !note.prompt.is_empty() {
        system.push_str("\n\n");
        system.push_str(note.prompt);
    }
    system.push_str(OUTPUT_CONTRACT);

    let mut messages = vec![llm::Message::system(system)];
    let recent: &[Turn] = &history[history.len().saturating_sub(CHAT_HISTORY_LIMIT)..];
    for turn in recent {
        if !matches!(turn.role.as_str(), "user" | "assistant") || turn.content.trim().is_empty() {
            continue;
        }
        messages.push(llm::Message {
            role: turn.role.clone(),
            // **A history turn carries words only** (task `00289` gave `Message` a content that can also carry a
            // picture), so this is the text form and the wire is the bare string it has always been.
            content: llm::Content::Text(turn.content.chars().take(HISTORY_CHARS).collect()),
        });
    }
    messages.push(llm::Message::user(format!("Question: {question}\n\n{evidence_label}\n{evidence}")));
    (messages, note)
}

// --- the JSON dumps -----------------------------------------------------------

/// `json.dumps(value, ensure_ascii=False)` with Python's default separators (`", "`, `": "`).
///
/// The evidence text carries these dumps as prose the model reads, and the prompt was tuned
/// against this spacing, so the rendering is part of the port rather than an incidental
/// detail. Non-ASCII characters stay as they are.
pub fn python_json(value: &serde_json::Value) -> String {
    let mut out = String::new();
    write_json(value, &mut out);
    out
}

fn write_json(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::Null => out.push_str("null"),
        serde_json::Value::Bool(true) => out.push_str("true"),
        serde_json::Value::Bool(false) => out.push_str("false"),
        serde_json::Value::Number(number) => out.push_str(&number.to_string()),
        serde_json::Value::String(text) => write_string(text, out),
        serde_json::Value::Array(items) => {
            out.push('[');
            for (position, item) in items.iter().enumerate() {
                if position > 0 {
                    out.push_str(", ");
                }
                write_json(item, out);
            }
            out.push(']');
        }
        serde_json::Value::Object(map) => {
            out.push('{');
            for (position, (key, item)) in map.iter().enumerate() {
                if position > 0 {
                    out.push_str(", ");
                }
                write_string(key, out);
                out.push_str(": ");
                write_json(item, out);
            }
            out.push('}');
        }
    }
}

/// A JSON string with Python's escaping: `"` and `\` escaped, control characters as `\uXXXX`,
/// and the four escapes Python emits for `/`, newline and carriage return kept.
fn write_string(text: &str, out: &mut String) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            other if (other as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The words a message carries**, read off the content so the assertions below stay about the text and not
    /// about the shape a picture turn takes (`00289`). An empty result means the message carried parts.
    fn words(message: &llm::Message) -> &str {
        match &message.content {
            llm::Content::Text(text) => text,
            llm::Content::Parts(_) => "",
        }
    }

    #[test]
    fn a_page_question_needs_raw_evidence_and_an_overview_question_does_not() {
        // A cited page and an exact-wording request are both page-level demands.
        assert!(requires_raw_evidence("What does the author say on page 12?"));
        assert!(requires_raw_evidence("Quote the exact wording of the third chapter."));
        assert!(requires_raw_evidence("compare the two accounts"));
        assert!(!requires_raw_evidence("Give me an overview of the book"));
        assert!(!requires_raw_evidence(""));
        // A summary-shaped question that also asks for wording falls back to raw evidence.
        assert!(requires_raw_evidence("Summarise it, quoting the exact words"));
    }

    #[test]
    fn the_evidence_fitting_drops_bookkeeping_and_keeps_the_relevant_block() {
        let blocks = vec![
            "SUMMARY SCOPE: lossy\nPDF_PHYSICAL_PAGE 1-9\nThe mill on the river is the subject."
                .to_string(),
            "SUMMARY SCOPE: lossy\nThis chapter concerns the ledger keeper.".to_string(),
        ];
        let fitted = fit_summary_evidence(&blocks, "the mill and the river", 4_000, &[]);
        assert!(fitted.contains("The mill on the river"), "the relevant block is kept: {fitted}");
        assert!(fitted.contains("ledger"), "the other block is not dropped: {fitted}");
        assert!(!fitted.contains("SUMMARY SCOPE"), "the bookkeeping lines go: {fitted}");
        assert!(!fitted.contains("PDF_PHYSICAL_PAGE"), "and the page line goes: {fitted}");
    }

    #[test]
    fn the_fitting_stops_at_the_budget() {
        let blocks = ["a".repeat(3_000), "b".repeat(3_000)].map(String::from);
        let fitted = fit_summary_evidence(&blocks, "aaa bbb", 4_000, &[]);
        assert!(fitted.chars().count() <= 4_000);
    }

    #[test]
    fn the_messages_carry_the_contract_the_window_and_the_question() {
        let history: Vec<Turn> = (0..12)
            .map(|index| Turn { role: "user".to_string(), content: format!("turn {index}") })
            .collect();
        let (messages, note) = assemble_messages(
            "Answer only from the supplied excerpts.",
            Some("concise"),
            &history,
            "what does the mill do?",
            "[SOURCE 1: …]",
            "Retrieved source excerpts:",
        );
        assert!(note.prompt.starts_with("Style: Be concise"), "the persona resolves: {note:?}");
        assert_eq!(messages.len(), 1 + CHAT_HISTORY_LIMIT + 1, "the window is capped");
        assert_eq!(messages[0].role, "system");
        assert!(words(&messages[0]).ends_with(OUTPUT_CONTRACT));
        assert!(words(&messages[0]).contains("Style: Be concise"));
        // The most recent turns are the ones kept, so the last one is turn 11.
        assert_eq!(words(&messages[1]), "turn 4");
        assert_eq!(
            words(messages.last().expect("a user turn")),
            "Question: what does the mill do?\n\nRetrieved source excerpts:\n[SOURCE 1: …]"
        );
    }

    #[test]
    fn an_unknown_persona_falls_back_without_appending_a_line() {
        let note = persona_note(Some("mystic"));
        assert_eq!(note.prompt, "");
        assert!(note.unknown.is_some(), "the warning names the persona");
        assert_eq!(persona_note(Some("default")).prompt, "");
    }

    #[test]
    fn the_json_dump_uses_python_separators_and_keeps_non_ascii() {
        let value = serde_json::json!({ "document": "book", "pages": [1, 9], "title": "Ångström" });
        assert_eq!(python_json(&value), r#"{"document": "book", "pages": [1, 9], "title": "Ångström"}"#);
        assert_eq!(python_json(&serde_json::json!([])), "[]");
        assert_eq!(python_json(&serde_json::json!(null)), "null");
    }
}