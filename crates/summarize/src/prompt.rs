//! The request shapes (task 00244, Phase 5).
//!
//! Two prompts, both `grounded-summary-v2`, both from
//! `legacy/scripts/summarizing/summarize.py::DocumentSummarizer.summarize_chunk`: one per
//! source part, and one synthesis when a chapter did not fit in a single request. The
//! wording is the artefact — a paraphrase would send a different request to the model
//! endpoint and the summaries would stop being comparable across runs.
//!
//! The model call itself is *not* here: `DocumentSummarizer._complete` reaches the local
//! endpoint over `urlopen`, and that transport stays behind the seam while the endpoint is
//! reached from Python (task `00246` step 3 gives it one home in `legacy/scripts/chat/llm.py`).
//! What lands here is everything the request is made of.

/// The prompt version the checkpoints record and the payload reports.
pub const PROMPT_VERSION: &str = "grounded-summary-v2";

/// Default word budget per summary (`summarize_chunk`'s `max_words`).
pub const DEFAULT_MAX_WORDS: usize = 200;

/// Characters of source per request (`max_source_chars`).
pub const DEFAULT_MAX_SOURCE_CHARS: usize = 12_000;

/// One part of a chapter's source, labelled when a chapter needed more than one request.
pub fn part_label(part: usize, total: usize) -> String {
    if total > 1 {
        format!(" (source part {part} of {total})")
    } else {
        String::new()
    }
}

/// The per-part request: the chapter's claims, evidence, names and uncertainty, with no
/// facts the source does not carry.
pub fn chunk_prompt(title: &str, part: usize, total: usize, max_words: usize, source: &str) -> String {
    format!(
        "Summarize the source chapter titled {}{} in at most {max_words} words. \
Preserve its claims, evidence, names, and uncertainty. Do not add facts absent from the \
source. If extraction is garbled or incomplete, say so explicitly.\n\nSOURCE:\n{source}",
        crate::pyrepr::python_repr(title),
        part_label(part, total)
    )
}

/// The synthesis request, when a chapter's source was split across requests.
pub fn synthesis_prompt(title: &str, max_words: usize, parts: &[String]) -> String {
    let synthesis = parts
        .iter()
        .enumerate()
        .map(|(index, summary)| format!("Sequential source-part summary {}: {summary}", index + 1))
        .collect::<Vec<_>>()
        .join("\n\n");
    format!(
        "Synthesize these sequential summaries of {} into one faithful summary of at most \
{max_words} words. Preserve claims and uncertainty, remove repetition, and add no facts.\n\n{synthesis}",
        crate::pyrepr::python_repr(title)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_part_carries_no_part_label() {
        let prompt = chunk_prompt("Chapter One", 1, 1, 200, "the river charter");
        assert!(prompt.starts_with("Summarize the source chapter titled 'Chapter One' in at most 200 words."),
                "{prompt}");
        assert!(prompt.ends_with("SOURCE:\nthe river charter"));
        assert!(prompt.contains("Do not add facts absent from the source."));
    }

    #[test]
    fn a_split_chapter_labels_each_part_and_synthesises_afterwards() {
        let prompt = chunk_prompt("Chapter One", 2, 3, 200, "body");
        assert!(prompt.contains("titled 'Chapter One' (source part 2 of 3) in at most 200 words"), "{prompt}");
        let synthesis = synthesis_prompt("Chapter One", 200, &["first".to_string(), "second".to_string()]);
        assert!(synthesis.starts_with("Synthesize these sequential summaries of 'Chapter One' into one faithful summary of at most 200 words."),
                "{synthesis}");
        assert!(synthesis.contains("Sequential source-part summary 1: first\n\nSequential source-part summary 2: second"));
    }
}