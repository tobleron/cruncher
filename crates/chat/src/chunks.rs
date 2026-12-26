//! Reading one chunk file into a scoring candidate (task 00244, Phase 4).
//!
//! Port of `chat.py::_cached_chunk` and the two chapter-number helpers beside it. A
//! chunk file is markdown whose first line is its title, whose first 500 characters may
//! carry the source page range, and whose first 200 may carry an EPUB source range —
//! the same three facts the retrieval scores against, read the same way.
//!
//! Page kinds stay distinct: a chunk's `page_range` is the physical span the map records,
//! an EPUB's `source_range` is a range in the source, and neither is invented from the
//! other. An EPUB carries no physical page range, which is why the page-range lookup is
//! skipped when the entry is an EPUB rather than allowed to miss.

use std::sync::OnceLock;

use regex::Regex;

use crate::question::parse_chapter_token;

/// One chunk, read and prepared for scoring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    /// The chunk file's name, which is the BM25 document id and the citation's file.
    pub file: String,
    pub content: String,
    pub title: String,
    /// Physical PDF page span, `None` on an EPUB or when the head carries no range.
    pub page_range: Option<(u32, u32)>,
    /// EPUB source range, `None` on every non-EPUB chunk.
    pub source_range: Option<String>,
    pub chapter_number: Option<u32>,
    /// `"Chapter 3"` when the title carries a number, `None` otherwise.
    pub chapter_label: Option<String>,
}

fn page_range_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)pages?\s+(\d+)\s*[-–]\s*(\d+)").expect("the page range pattern compiles")
    })
}

fn source_range_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)EPUB source pages\s+(\d+\s*[-–]\s*\d+)").expect("the source range pattern compiles")
    })
}

fn chapter_title_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?i)^\s*chapter\s+(\d{1,3}|[a-z]+(?:-[a-z]+)?)\b").expect("the chapter title pattern compiles")
    })
}

fn chapter_line_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?im)^\s*chapter\s+(\d{1,3}|[a-z]+(?:-[a-z]+)?)\b\s*:?\s*$").expect("the chapter line pattern compiles")
    })
}

/// Read the file's text and derive everything the scoring reads from it.
pub fn read_chunk(file: &str, content: &str, is_epub: bool) -> Chunk {
    let title = chunk_title(file, content);
    let page_range = if is_epub {
        None
    } else {
        page_range_regex()
            .captures(&head(content, 500))
            .and_then(|captures| {
                let (start, end) = (captures[1].parse::<u32>().ok()?, captures[2].parse::<u32>().ok()?);
                Some((start, end))
            })
    };
    let source_range = if is_epub {
        source_range_regex()
            .captures(&head(content, 200))
            .map(|captures| captures[1].to_string())
    } else {
        None
    };
    let title_number = chapter_title_number(&title);
    let chapter_number = title_number.or_else(|| body_chapter_number(content));
    Chunk {
        file: file.to_string(),
        content: content.to_string(),
        title,
        page_range,
        source_range,
        chapter_number,
        chapter_label: title_number.map(|number| format!("Chapter {number}")),
    }
}

/// The first line with its leading `#` and space characters stripped, or the file stem
/// when the file is empty.
fn chunk_title(file: &str, content: &str) -> String {
    if content.is_empty() {
        return file
            .trim_end_matches(".md")
            .to_string();
    }
    let first_line = content.lines().next().unwrap_or("");
    first_line.trim_start_matches(['#', ' ']).trim().to_string()
}

/// The first `limit` characters, counted in characters rather than bytes.
///
/// Python slices by characters; a byte slice would cut inside a multi-byte glyph and
/// change what the pattern sees.
fn head(content: &str, limit: usize) -> String {
    content.chars().take(limit).collect()
}

/// Numeric chapter number encoded directly in a chunk title.
pub fn chapter_title_number(value: &str) -> Option<u32> {
    chapter_title_regex()
        .captures(value)
        .and_then(|captures| parse_chapter_token(&captures[1]))
}

/// Chapter number from the title, falling back to a `CHAPTER N` line in the body.
fn body_chapter_number(content: &str) -> Option<u32> {
    chapter_line_regex()
        .captures_iter(&head(content, 1500))
        .next()
        .and_then(|captures| parse_chapter_token(&captures[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_carries_the_title_and_the_page_range_in_its_head() {
        let content = "# Chapter 3 The Abbey\n\nSource: pages 12-15\n\nBody text.";
        let chunk = read_chunk("chunk_003_x.md", content, false);
        assert_eq!(chunk.title, "Chapter 3 The Abbey");
        assert_eq!(chunk.page_range, Some((12, 15)));
        assert_eq!(chunk.chapter_number, Some(3));
        assert_eq!(chunk.chapter_label.as_deref(), Some("Chapter 3"));
        assert_eq!(chunk.source_range, None);
    }

    #[test]
    fn an_epub_reads_its_source_range_and_no_page_range() {
        let content = "# EPUB source pages 5-5\n\nEPUB source pages 5-5\n\nText.";
        let chunk = read_chunk("chunk_002.md", content, true);
        assert_eq!(chunk.page_range, None);
        assert_eq!(chunk.source_range.as_deref(), Some("5-5"));
    }

    #[test]
    fn a_page_range_beyond_the_first_500_characters_is_not_read() {
        let filler = "x".repeat(500);
        let chunk = read_chunk("c.md", &format!("# Title\n\n{filler}\nSource: pages 12-15"), false);
        assert_eq!(chunk.page_range, None);
    }

    #[test]
    fn a_spelled_out_chapter_in_the_body_counts() {
        let chunk = read_chunk("c.md", "# Front matter\n\nchapter twenty-one\n\nText.", false);
        assert_eq!(chunk.chapter_number, Some(21));
        assert_eq!(chunk.chapter_label, None);
    }
}