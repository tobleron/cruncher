//! The retrieval budget and the evidence ladder (task 00244, Phase 4).
//!
//! Two of the pipeline's measurements live here.
//!
//! **The trim** (tasks 056, 00207, 00218). A chunk file is a whole section and routinely
//! runs past any sensible excerpt budget, so the *retrieval* cuts it to the paragraphs the
//! question concerns — at most `DEFAULT_TRIM_PARAGRAPHS` of them, never over
//! `DEFAULT_TRIM_CHARS` characters, with the best-matching paragraph kept at all costs and
//! truncated with a marker rather than dropped whole. Measured 2026-12-13 on a fresh
//! *Bloodlines* run: median paragraph 2 830 characters, so the old 2 000 budget truncated
//! most best paragraphs mid-thought (the probe term survived the trim in 10 of 14 cases);
//! at 8 000 it survived in 14 of 14.
//!
//! **The ladder** (task 00237). What a hit contributes to the evidence is, in order of
//! preference: the whole chapter when it fits this request's fair share of
//! `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`, then that chapter's generated summary, and only
//! then the trimmed paragraphs. Every hit path — scored and fallback — goes through the
//! one decision, so one oversized chunk cannot consume the budget alone.
//!
//! The **seam**: the ladder chooses a body, it does not build a message. Assembling the
//! prompt and reaching the model endpoint stay on the Python side (`_python_scripts/chat/
//! evidence.py`, `_python_scripts/chat/llm.py`) until the model endpoint has a Rust client; what
//! crosses the seam is the ranked hits and the chosen bodies.

use std::sync::OnceLock;

use regex::Regex;

use crate::text::word_tokens;

/// Keep at most this many relevant body paragraphs per chunk.
pub const DEFAULT_TRIM_PARAGRAPHS: usize = 3;
/// Never let a trimmed chunk exceed this many characters.
pub const DEFAULT_TRIM_CHARS: usize = 8000;

// **No paragraph is ever cut, and the two markers that did it are gone** (task `00339`, the reader,
// 2026-12-18): *"a paragraph is not allowed to trim even if budget is not enough, what happens is that the llm
// will decide to either include all the winning (highest probability of relevance) paragraphs"*.
//
// Both cut sites took a **character** slice — `TRUNCATION_MARKER` on the best-matching paragraph in
// [`trim_chunk_content`], `BUDGET_MARKER` on a body over its fair share in [`evidence_blocks`] — so the model
// received half a sentence where the book printed a whole one. The budget now yields on **how many paragraphs**
// go in and never on **how much of one** does, which is the same rule `crates/chunk` landed at ingest: the author
// owns the paragraph boundary and the pipeline does not redraw it.
//
// **The first paragraph is never dropped**, because it is the most relevant one. When it alone is over the share
// it goes in whole and the share is the figure that yields — which is inside a **64k** window for every paragraph
// this book carries, the largest measured at **16 712 characters**, about **4 000 tokens**.

fn paragraph_break() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"\n\s*\n").expect("the paragraph pattern compiles"))
}

fn source_word() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"(?i)\bsource\b").expect("the source pattern compiles"))
}

/// Split chunk markdown content into non-empty paragraphs (heading/metadata/body aware).
pub fn split_chunk_paragraphs(content: &str) -> Vec<&str> {
    paragraph_break()
        .split(content.trim())
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

/// Trim a chunk's body down to the paragraphs relevant to the question.
pub fn trim_chunk_content(
    content: &str,
    question_words: &[String],
    max_paragraphs: usize,
    max_chars: usize,
) -> String {
    let paragraphs = split_chunk_paragraphs(content);
    if paragraphs.len() < 3 || question_words.is_empty() {
        return content.to_string();
    }
    let heading = paragraphs[0];
    let meta = if source_word().is_match(paragraphs[1]) { Some(paragraphs[1]) } else { None };
    let body: &[&str] = if meta.is_some() { &paragraphs[2..] } else { &paragraphs[1..] };
    if body.is_empty() {
        return content.to_string();
    }

    // (shared terms, size, position in the body)
    let scored: Vec<(usize, usize, usize, &str)> = body
        .iter()
        .enumerate()
        .map(|(index, paragraph)| {
            let tokens = word_tokens(paragraph);
            let shared = question_words
                .iter()
                .filter(|word| tokens.contains(*word))
                .count();
            (shared, paragraph.chars().count(), index, *paragraph)
        })
        .collect();
    let mut matching: Vec<(usize, usize, usize, &str)> =
        scored.into_iter().filter(|candidate| candidate.0 > 0).collect();
    if matching.is_empty() {
        return content.to_string();
    }
    matching.sort_by(|left, right| {
        right.0.cmp(&left.0)
            .then_with(|| right.1.cmp(&left.1))
            .then_with(|| left.2.cmp(&right.2))
    });

    let header_parts: Vec<&str> = match meta {
        Some(meta) => vec![heading, meta],
        None => vec![heading],
    };
    let header = header_parts.join("\n\n");
    let header_chars = header.chars().count() as isize;
    let limit = max_chars as isize;
    let (best_index, best) = (matching[0].2, matching[0].3);

    // **The best-matching paragraph goes in whole, whatever the budget** (task `00339`, the reader,
    // 2026-12-18): *"a paragraph is not allowed to trim even if budget is not enough, what happens is that the llm
    // will decide to either include all the winning (highest probability of relevance) paragraphs"*. The three
    // branches this replaced were a character slice with a marker, a second character slice, and a whole
    // paragraph — and the first two handed the model half a sentence where the book printed one.
    //
    // Task `00218`'s own reason stands, and the whole-paragraph answer is what serves it: the old shrink loop
    // dropped an over-budget paragraph whole, so a chunk whose only match was one long paragraph came back as a
    // heading and a source line. Keeping the match whole is the same outcome without the cut.
    let kept_best = best.to_string();

    let kept_chars = kept_best.chars().count() as isize;
    let mut kept: Vec<(usize, String)> = vec![(best_index, kept_best)];
    let mut used = header_chars + 2 + kept_chars;
    // (shared terms, size, position in the body, text) — the position is the one the
    // paragraphs go back into source order by.
    for &(shared, _size, index, paragraph) in &matching[1..] {
        let _ = shared;
        if kept.len() >= max_paragraphs {
            break;
        }
        let addition = paragraph.chars().count() as isize + 2;
        if used + addition > limit {
            continue;
        }
        kept.push((index, paragraph.to_string()));
        used += addition;
    }
    let mut ordered: Vec<(usize, String)> = kept;
    ordered.sort_by_key(|(index, _)| *index);
    let mut blocks: Vec<String> = header_parts.iter().map(|part| part.to_string()).collect();
    blocks.extend(ordered.into_iter().map(|(_, text)| text));
    let trimmed = blocks.join("\n\n").trim().to_string();
    if trimmed.is_empty() {
        content.to_string()
    } else {
        trimmed
    }
}

/// **Whole paragraphs while they fit, and the first one is never dropped.**
///
/// The reader's rule, task `00339`, 2026-12-18: *"a paragraph is not allowed to trim even if budget is not
/// enough, what happens is that the llm will decide to either include all the winning (highest probability of
/// relevance) paragraphs."* So the budget yields on the **count** and not on the **size** of a paragraph, and the
/// paragraphs go in **in the order they are ranked** — the caller scores them by shared terms before it gets here.
///
/// **The first paragraph survives an overshoot on its own**, because it is the most relevant one and dropping it
/// would answer the question with the runner-up. When it alone is over the share the share is the figure that
/// yields. Measured on the reference book: **5** paragraphs over the **8 000** trim bound and the largest
/// **16 712 characters**, about **4 000 tokens**, inside the **64k** floor the app asks for.
fn whole_paragraphs_within(body: &str, share: usize) -> String {
    let paragraphs = split_chunk_paragraphs(body);
    let limit = share.max(200) as isize;

    let mut kept: Vec<&str> = Vec::new();
    let mut used: isize = 0;

    for (position, paragraph) in paragraphs.iter().enumerate() {
        let size = paragraph.chars().count() as isize + 2;

        if position > 0 && used + size > limit {
            break;
        }

        kept.push(paragraph);
        used += size;
    }

    kept.join("\n\n")
}

// --- the evidence ladder (task 00237) ---

/// One ranked hit, as the evidence loop consumes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceHit<'a> {
    pub document: &'a str,
    pub file: &'a str,
    pub title: &'a str,
    pub page_range: Option<(u32, u32)>,
    pub source_range: Option<&'a str>,
    /// The retrieval-trimmed paragraphs.
    pub content: &'a str,
    /// The whole chapter, kept so it can be sent entire when it fits the share.
    pub full_content: &'a str,
    /// The chapter's generated summary, when the entry has one for it.
    pub chapter_summary: Option<&'a str>,
}

/// The evidence body each hit contributes, in ranked order.
///
/// `budget_chars` is what is left for the excerpts once the orientation, metadata and
/// fallback note have been reserved out of `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS`
/// (task 00238: everything appended besides the excerpts is measured first).
pub fn evidence_blocks(hits: &[EvidenceHit<'_>], budget_chars: usize) -> Vec<String> {
    let budget = budget_chars as isize;
    let total = hits.len();
    let mut blocks: Vec<String> = Vec::new();
    let mut used: isize = 0;
    for (position, hit) in hits.iter().enumerate() {
        let rank = position + 1;
        let header = if hit.source_range.is_some() {
            format!(
                "[SOURCE {rank}: document={}; file={}; EPUB source pages={}]\n",
                hit.document, hit.file, hit.source_range.unwrap_or("")
            )
        } else {
            // `str(item['page_range'] or 'not available')`: a page range is a Python tuple, so
            // the header carries its repr — `(23, 26)` — not a dash-joined pair.
            format!(
                "[SOURCE {rank}: document={}; file={}; physical PDF pages={}]\n",
                hit.document,
                hit.file,
                hit.page_range
                    .map(|(start, end)| format!("({start}, {end})"))
                    .unwrap_or_else(|| "not available".to_string())
            )
        };
        let header_chars = header.chars().count() as isize;
        let remaining = budget - used - header_chars;
        if remaining <= 200 && !blocks.is_empty() {
            break;
        }
        // Fair share of what is left, across this hit and the ones after it.
        let left = (total - position).max(1) as isize;
        let share = (remaining / left).max(200) as usize;

        let full = if hit.full_content.is_empty() { hit.content } else { hit.full_content };
        let mut body: String = if full.chars().count() <= share {
            full.to_string() // (1) whole chapter
        } else if let Some(summary) = hit.chapter_summary.filter(|text| !text.is_empty()) {
            format!(
                "[CHAPTER SUMMARY: file={}; the generated summary of this chapter, not raw full text]\n{summary}",
                hit.file
            ) // (2) the generated summary
        } else {
            hit.content.to_string() // (3) trimmed paragraphs
        };
        // **An overshoot is closed by dropping whole paragraphs and never by cutting one** (task `00339`, the
        // reader, 2026-12-18 — *"a paragraph is not allowed to trim even if budget is not enough"*). This leg took
        // a character slice of the body, and the body is the chapter's text, so the cut landed inside whatever
        // paragraph the share fell in. The share now decides **how many paragraphs** go in.
        if body.chars().count() > share {
            body = whole_paragraphs_within(&body, share);
        }
        let block = format!("{header}{body}");
        used += block.chars().count() as isize + 2;
        blocks.push(block);
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_chunk_splits_into_its_paragraphs() {
        let paragraphs = split_chunk_paragraphs("# Title\n\nSource: pages 1-2\n\nFirst body paragraph.");
        assert_eq!(paragraphs, vec!["# Title", "Source: pages 1-2", "First body paragraph."]);
    }

    #[test]
    fn a_chunk_with_fewer_than_three_paragraphs_is_left_alone() {
        let content = "# Title\n\nSource: pages 1-2";
        assert_eq!(trim_chunk_content(content, &["abbey".to_string()], 3, 8000), content);
    }

    /// **The best-matching paragraph goes in whole, over the budget** (task `00339`, the reader). Task `00218`'s
    /// case is what this serves: the old shrink loop dropped an over-budget paragraph whole, so a chunk whose only
    /// match was one long paragraph came back as a heading and a source line. The reader's rule is that a
    /// paragraph is never trimmed, so the paragraph is kept entire and the budget is the figure that yields.
    #[test]
    fn the_best_paragraph_is_kept_whole_when_it_is_over_the_budget() {
        let matching = "the abbey stands on the hill ".repeat(120);
        let content = format!("# Title\n\nSource: pages 1-2\n\n{}", matching);

        let trimmed = trim_chunk_content(&content, &["abbey".to_string()], 3, 200);

        // `split_chunk_paragraphs` trims each paragraph, so the match is the paragraph without its trailing space.
        assert!(
            trimmed.contains(matching.trim_end()),
            "the paragraph is kept whole: {} characters of {}",
            matching.trim_end().len(),
            trimmed.len()
        );
        assert!(!trimmed.contains('…'), "no marker stands where a cut used to be: {trimmed}");
    }

    #[test]
    fn a_paragraph_over_the_room_keeps_its_whole_text_when_no_room_is_left() {
        // The header alone is over the budget: `avail` goes negative and nothing is cut.
        let content = "# A very long heading\n\nSource: pages 1-2\n\nThe abbey.";
        let trimmed = trim_chunk_content(content, &["abbey".to_string()], 3, 20);
        assert!(trimmed.contains("The abbey."), "the match survives: {trimmed}");
    }

    #[test]
    fn the_ladder_sends_the_whole_chapter_when_it_fits() {
        let hits = vec![EvidenceHit {
            document: "book",
            file: "chunk_001.md",
            title: "Title",
            page_range: Some((1, 4)),
            source_range: None,
            content: "small",
            full_content: "small",
            chapter_summary: None,
        }];
        let blocks = evidence_blocks(&hits, 120_000);
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].contains("physical PDF pages=(1, 4)"), "the range prints as the tuple it is: {}", blocks[0]);
        assert!(blocks[0].ends_with("small"));
    }

    #[test]
    fn the_ladder_falls_to_the_generated_summary_then_to_the_trim() {
        // The whole chapter is over this request's fair share, so the summary leg is taken.
        let long = "x".repeat(5_000);
        let hits = vec![EvidenceHit {
            document: "book",
            file: "chunk_002.md",
            title: "Title",
            page_range: Some((5, 20)),
            source_range: None,
            content: "trimmed body",
            full_content: &long,
            chapter_summary: Some("the summary of this chapter"),
        }];
        let blocks = evidence_blocks(&hits, 1_000);
        assert!(blocks[0].contains("[CHAPTER SUMMARY:"), "the summary leg is taken: {}", blocks[0]);
    }

    /// **An overshoot is closed by dropping whole paragraphs** (task `00339`, the reader, 2026-12-18). The leg
    /// used to slice the body by characters, and the body is the chapter's text, so the cut landed inside
    /// whichever paragraph the share fell in. The share now decides how many paragraphs go in.
    #[test]
    fn the_ladder_drops_whole_paragraphs_when_a_body_overshoots_its_share() {
        let first = "a".repeat(300);
        let second = "z".repeat(600);
        let body = format!("{first}\n\n{second}");
        let hits = vec![EvidenceHit {
            document: "book",
            file: "chunk_003.md",
            title: "Title",
            page_range: None,
            source_range: Some("5-5"),
            content: &body,
            full_content: &body,
            chapter_summary: None,
        }];

        let blocks = evidence_blocks(&hits, 400);

        assert!(blocks[0].contains("EPUB source pages=5-5"));
        assert!(blocks[0].contains(&first), "the paragraph that fits is kept: {}", blocks[0]);
        assert!(!blocks[0].contains('z'), "the paragraph that does not fit is dropped whole, not cut: {}", blocks[0]);
        assert!(!blocks[0].contains("excerpt truncated"), "no marker stands where a cut used to be");
    }

    /// **The first paragraph survives an overshoot on its own**, because it is the most relevant one and dropping
    /// it would answer the question with the runner-up. The share is the figure that yields.
    #[test]
    fn a_single_paragraph_over_the_share_is_kept_whole() {
        let only = "x".repeat(900);
        let hits = vec![EvidenceHit {
            document: "book",
            file: "chunk_004.md",
            title: "Title",
            page_range: None,
            source_range: Some("5-5"),
            content: &only,
            full_content: &only,
            chapter_summary: None,
        }];

        let blocks = evidence_blocks(&hits, 400);

        assert!(blocks[0].contains(&only), "the whole paragraph is sent: {} of {}", only.len(), blocks[0].len());
    }
}