//! The two request texts of the editorial pass (task 00244, Phase 5).
//!
//! `editorial-polish-v1`, verbatim from `_python_scripts/processing/editorial.py`. The system prompt
//! is what makes this a copy-edit and not a summary — it is the whole argument of the stage,
//! so a paraphrase of it would change the output rather than the wording.
//!
//! Note what the user prompt deliberately omits: **page provenance is not sent to the
//! model.** Small models copy and invent page numbers, so the provenance block is appended
//! programmatically after the result returns (`build_provenance`).

/// The prompt version the checkpoint metadata records.
pub const PROMPT_VERSION: &str = "editorial-polish-v1";

/// The system prompt: a senior English editor professor performing a copy-edit.
pub const EDITOR_SYSTEM_PROMPT: &str = r#"You are a senior English editor professor performing a careful COPY-EDIT of a single document chunk extracted from a PDF/HTML/ebook.

YOUR JOB IS NOT TO SUMMARIZE. You must NOT shorten, condense, paraphrase-away, add, or remove any content. Preserve every sentence, fact, name, number, quotation, footnote marker, heading, list item, table cell, and ordering. The output must say exactly what the source says, only cleanly formatted.

Make MINIMAL changes:
- Repair garbled characters, broken encoding, OCR noise/artifacts, mojibake, stray symbols, and extraction junk.
- Fix spelling, grammar, punctuation, capitalization, and obvious typos in ENGLISH prose.
- Repair broken line breaks, hyphenation across line breaks, and words split across lines; rejoin wrapped lines into proper paragraphs.
- Normalize whitespace; produce clean, valid Markdown (headings, paragraphs, lists, tables, blockquotes, emphasis) matching the original structure.
- Give the section a PROPER chapter/section title (clean spelling/casing; do not invent a title not supported by the source).
- Preserve original ordering and structure.

DO NOT translate. Words that are intentionally NOT English, foreign terms, proper names, technical/neologistic terms, Latin, transliterations, and deliberately odd spellings must be left EXACTLY AS IS (verbatim). Do not "correct" intentional non-English. Do not anglicize. When unsure whether something is a garble or an intentional term, preserve it.

DO NOT invent or alter page numbers, citations, quotations, or provenance. DO NOT add commentary, prefaces, or notes. Output ONLY the polished Markdown body (no title header, no provenance block, no code fences, no explanation)."#;

/// One part of a chapter's body, labelled only when the chapter needed more than one request.
pub fn part_label(part: usize, total: usize) -> String {
    if total > 1 {
        format!(" (part {part} of {total}; do not drop any content; do not add a summary)")
    } else {
        String::new()
    }
}

/// The user prompt for one part. `provenance` is accepted for the call sites that carry it
/// but is not interpolated: the model does not see page numbers.
pub fn user_prompt(body: &str, title: &str, part: usize, total: usize) -> String {
    format!(
        "Section title (proper, clean it but do not invent): {}{}\n\n\
Source body to copy-edit (preserve ALL content; minimal changes; no summary; keep non-English verbatim):\n\n\
{body}\n\n\
Return ONLY the polished Markdown body. No title header, no page numbers, no provenance, no code fences, no commentary.",
        summarize::pyrepr::python_repr(title),
        part_label(part, total)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_prompt_forbids_the_summary_the_stage_is_not() {
        assert!(EDITOR_SYSTEM_PROMPT.starts_with("You are a senior English editor professor"));
        assert!(EDITOR_SYSTEM_PROMPT.contains("YOUR JOB IS NOT TO SUMMARIZE."));
        assert!(EDITOR_SYSTEM_PROMPT.contains("DO NOT translate."));
        assert!(EDITOR_SYSTEM_PROMPT.ends_with("no code fences, no explanation)."));
    }

    #[test]
    fn the_user_prompt_titles_the_section_without_inventing_pages() {
        let prompt = user_prompt("the body", "River Chapter", 1, 1);
        assert!(prompt.starts_with("Section title (proper, clean it but do not invent): 'River Chapter'\n\n"), "{prompt}");
        assert!(prompt.contains("Source body to copy-edit (preserve ALL content; minimal changes; no summary; keep non-English verbatim):\n\nthe body"));
        assert!(!prompt.contains("part 1 of 1"));
        // A split part says so, and says twice what must not happen.
        let split = user_prompt("the body", "River", 2, 3);
        assert!(split.contains("'River' (part 2 of 3; do not drop any content; do not add a summary)"), "{split}");
        // No page range anywhere: the model never sees one.
        assert!(!prompt.contains("pp."), "{prompt}");
    }
}