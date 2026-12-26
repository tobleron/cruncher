//! `--chat DOC QUESTION` (task 00244, Phase 7): `DataCruncher.chat_query` from
//! `_python_scripts/processing/crunch.py`.
//!
//! Retrieval, scoring and the citation each hit carries are `crates/chat` — the same code the
//! web app's chat runs on. What lands here is the console half: the header, one block per hit,
//! and the lines a reader sees. **No model call.** `chat_query` is retrieval and printing; the
//! grounded answer with its sources is `DocumentChat.answer_question`, which `_python_scripts/crunche.sh`
//! runs and which is not this command.
//!
//! A document with no entry, or an entry with no `chunks_adoc/`, prints the same line on both sides —
//! Python's `resolve_archive` returns the path as given for a directory that is not there, and
//! the existence check reports it. The exit code is 0 either way, which is what `main()` does
//! after `chat_query` returns.

use std::path::Path;

use anyhow::Result;

use chat::{Hit, Retriever};

/// `top_n` is the command's own default: three chunks.
const TOP_N: usize = 3;

/// Run `--chat`, printing what `chat_query` prints.
pub fn run(archive_dir: &Path, document: &str, question: &str) -> Result<i32> {
    let retriever = Retriever::new(archive_dir);
    let entry = match retriever.entry(document) {
        // An entry that is not on disk, or one with no chunks: the same line either way, which
        // is what `chat_query`'s existence check prints before it delegates.
        Err(error) => {
            println!("  ✗ No chunks found for: {document}");
            let _ = error;
            return Ok(0);
        }
        Ok(entry) => entry,
    };
    if !entry.has_chunks() {
        println!("  ✗ No chunks found for: {document}");
        return Ok(0);
    }
    let hits = retriever.retrieve(&chat::Request::keyword(document, question, TOP_N))?;

    if hits.is_empty() {
        println!("  No relevant chunks found for: {question}");
        return Ok(0);
    }

    println!("\n{}", "=".repeat(60));
    println!("Query: {question}");
    println!("{}", "=".repeat(60));
    println!();

    for (position, hit) in hits.iter().take(TOP_N).enumerate() {
        println!("--- Chunk {} (relevance: {:.3}) ---", position + 1, hit.score);
        println!("File: {}", hit.file);
        println!("Citation: {}; {}", citation(hit), page_label(hit));
        // `content[:500]` is a character slice, so the excerpt is counted in characters.
        let excerpt: String = hit.content.chars().take(500).collect();
        println!("\n{excerpt}...");
        println!("\n{}\n", "─".repeat(40));
    }
    Ok(0)
}

/// `hit.get("chapter") or hit.get("title") or "Untitled"`.
fn citation(hit: &Hit) -> &str {
    if !hit.chapter.is_empty() {
        return hit.chapter.as_str();
    }
    if !hit.title.is_empty() {
        return hit.title.as_str();
    }
    "Untitled"
}

/// `f"pages {a}-{b}"` when the hit carries physical pages, else its source range, else the
/// phrase the pipeline prints for a chunk with neither.
fn page_label(hit: &Hit) -> String {
    match hit.page_range {
        Some((start, end)) => format!("pages {start}-{end}"),
        None => hit.source_range.clone().unwrap_or_else(|| "no page range".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(chapter: &str, title: &str, pages: Option<(u32, u32)>, source: Option<&str>) -> Hit {
        Hit {
            document: "book".into(),
            file: "chunk_001_Chapter.md".into(),
            title: title.into(),
            chapter: chapter.into(),
            page_range: pages,
            source_range: source.map(str::to_string),
            score: 1.5,
            text_score: 1.5,
            content: "The river charter says the mill keeps its own ledger.".into(),
            full_content: String::new(),
            match_kind: chat::MatchKind::Scored,
        }
    }

    #[test]
    fn a_citation_falls_back_through_the_title_to_the_word_the_pipeline_uses() {
        assert_eq!(citation(&hit("Chapter 3", "Chapter 3", None, None)), "Chapter 3");
        assert_eq!(citation(&hit("", "The river charter", None, None)), "The river charter");
        assert_eq!(citation(&hit("", "", None, None)), "Untitled");
    }

    #[test]
    fn a_page_label_states_physical_pages_then_a_source_range_then_the_phrase() {
        assert_eq!(page_label(&hit("", "x", Some((12, 30)), Some("0-5"))), "pages 12-30");
        assert_eq!(page_label(&hit("", "x", None, Some("0-5"))), "0-5");
        assert_eq!(page_label(&hit("", "x", None, None)), "no page range");
    }
}