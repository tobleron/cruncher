//! Assembling the book: one markdown edition from the entry's chapters (task `00293`).
//!
//! The chunks are pipeline units — one file per `map.yaml` entry, each opening with
//! `#` at its own top heading (the contract `crates/chunk`'s `shape` checks). The
//! edition is the reader's artefact: the book as one document, in the document's
//! order, front matter included because front matter is entries in the map like any
//! other. Assembly is therefore a pure rearrangement over chapter texts the caller
//! already resolved (map order in, map order out) — reading the entry, and the CLI
//! command that will drive it, are the caller's; this module owns only the ladder.
//!
//! **The ladder** (the reader, 2026-12-16, choosing the edition route from three):
//! `#` the book's main title **once**, the chapter at `##`, the book's own
//! sub-headings at `###`, and the cruncher's generated topic titles **smallest**.
//! Measured reason: 357 of 357 entries of *Science of Everyday Things* carry
//! `title_generated: true`, so aggregating chunks as they stand would print 357
//! largest-size headings over the author's own 841. The mapping applied here:
//!
//! - an entry whose title the pipeline generated heads at `####` — below the
//!   sub-heading tier, because it names a topic the chunker found, not a chapter
//!   the author titled;
//! - every other entry heads at `##`;
//! - the chunk's own leading `#` title line is dropped (the assembly heading
//!   replaces it, never duplicates it) and its remaining ATX headings shift one
//!   level down, capped at `######` — so an author chapter's `##` sub-headings
//!   land at `###` under either tier;
//! - each chapter carries its page range as an HTML comment
//!   (`<!-- pages 12-14 -->`) when the map has physical pages — machine-readable
//!   for the readers that follow (`00316` speed reading walks these paragraphs),
//!   and no second visible source line beside the chunk's own.
//!
//! Fenced code blocks are not shifted: a `#` inside a sample is text, not a
//! heading, and re-levelling it would corrupt the sample the reader asked to see.

/// One chapter of the edition, as the caller resolved it from the entry: the map
/// title and its provenance, the physical page range when the source has pages,
/// and the chapter's markdown (polished when the entry carries it, else the chunk).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chapter<'a> {
    pub title: &'a str,
    /// Whether the pipeline generated this title (`map.yaml`'s `title_generated`).
    pub title_generated: bool,
    /// Physical source pages, 1-based; both `None` on a sectioned source.
    pub start_page: Option<u32>,
    pub end_page: Option<u32>,
    /// The chapter's markdown, leading `#` title line included.
    pub markdown: &'a str,
}

/// The heading level a chapter heads at in the edition: the author's chapters at
/// `##`, the pipeline's generated topic titles smallest at `####`.
fn entry_level(title_generated: bool) -> usize {
    if title_generated {
        4
    } else {
        2
    }
}

/// Re-level one chapter body for aggregation: drop its leading `#` title line
/// (the assembly heading replaces it) and shift every remaining ATX heading one
/// level down, capped at six, leaving fenced code untouched.
fn relevel_body(markdown: &str) -> String {
    let mut lines: Vec<&str> = markdown.lines().collect();
    if let Some(first) = lines.iter().position(|line| !line.trim().is_empty()) {
        if lines[first].starts_with("# ") {
            lines.remove(first);
        }
    }
    let mut in_fence = false;
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    for line in lines {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            out.push(line.to_string());
            continue;
        }
        if in_fence {
            out.push(line.to_string());
            continue;
        }
        let hashes = line.chars().take_while(|c| *c == '#').count();
        let rest = &line[hashes..];
        if (1..=6).contains(&hashes) && (rest.is_empty() || rest.starts_with(' ')) {
            out.push(format!("{}{}", "#".repeat((hashes + 1).min(6)), rest));
        } else {
            out.push(line.to_string());
        }
    }
    out.join("\n").trim().to_string()
}

/// One chapter in the edition: its ladder heading, its page-range comment when
/// the map carries physical pages, then its re-levelled body.
fn render_chapter(chapter: &Chapter<'_>) -> String {
    let title = chapter.title.trim();
    let title = if title.is_empty() { "Untitled" } else { title };
    let mut out = format!("{} {}\n", "#".repeat(entry_level(chapter.title_generated)), title);
    if let (Some(start), Some(end)) = (chapter.start_page, chapter.end_page) {
        out.push_str(&format!("<!-- pages {start}-{end} -->\n"));
    }
    let body = relevel_body(chapter.markdown);
    out.push('\n');
    out.push_str(&body);
    out.push('\n');
    out
}

/// Assemble `book.md`: the book title once, then every chapter in the order
/// given — which is `map.yaml`'s order, the document's own — front matter
/// entries included as the chapters they are in the map.
///
/// The chapters' figures travel as their chunks cite them: chunk markdown
/// references `figures/…` relative to the entry root, and `book.md` written at
/// the entry root keeps those paths valid with no rewriting.
pub fn assemble_book(book_title: &str, chapters: &[Chapter<'_>]) -> String {
    let mut out = format!("# {}\n\n", book_title.trim());
    for chapter in chapters {
        out.push_str(&render_chapter(chapter));
        out.push('\n');
    }
    out
}

/// Assemble the summary edition: the same ladder over the per-chapter summary
/// texts, one section per chapter, each grounded in its chapter by carrying
/// that chapter's own rendered summary under its heading (prose the summarising
/// run wrote, arranged — never generated here).
pub fn assemble_summaries(book_title: &str, chapters: &[Chapter<'_>]) -> String {
    // The summary edition is the book's ladder over summary texts; the chapter
    // bodies fed in are the rendered per-chapter summaries, whose own headings
    // (if any) re-level by the same rule as the book's.
    assemble_book(book_title, chapters)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter<'a>(title: &'a str, generated: bool, pages: (Option<u32>, Option<u32>), markdown: &'a str) -> Chapter<'a> {
        Chapter { title, title_generated: generated, start_page: pages.0, end_page: pages.1, markdown }
    }

    #[test]
    fn the_book_title_appears_once_and_chapters_follow_the_given_order() {
        let book = assemble_book(
            "Science of Everyday Things",
            &[
                chapter("Front matter", true, (Some(1), Some(4)), "# Front matter\n\nCover words.\n"),
                chapter("Kinematics", false, (Some(5), Some(9)), "# Kinematics\n\n## Motion\n\nBody.\n"),
            ],
        );
        assert_eq!(book.matches("\n# ").count() + usize::from(book.starts_with("# ")), 1, "one book title: {book}");
        assert!(book.find("Front matter").unwrap() < book.find("Kinematics").unwrap(), "map order kept: {book}");
        assert!(book.contains("<!-- pages 1-4 -->") && book.contains("<!-- pages 5-9 -->"), "ranges: {book}");
    }

    #[test]
    fn generated_titles_head_smallest_and_author_subheadings_land_at_three() {
        let book = assemble_book(
            "Book",
            &[
                chapter("Real Chapter", false, (Some(1), Some(2)), "# Real Chapter\n\n## Section\n\nText.\n"),
                chapter("Invented Topic", true, (Some(3), Some(4)), "# Invented Topic\n\n## Detail\n\nText.\n"),
            ],
        );
        assert!(book.contains("\n## Real Chapter\n"), "author chapter at ##: {book}");
        assert!(book.contains("\n### Section\n"), "its sub-heading at ###: {book}");
        assert!(book.contains("\n#### Invented Topic\n"), "generated title smallest: {book}");
        assert!(book.contains("\n### Detail\n"), "and its body still shifts by one: {book}");
        assert!(!book.contains("# Real Chapter\n\n##"), "the chunk's own title line is replaced, not kept: {book}");
    }

    #[test]
    fn relevel_caps_at_six_and_leaves_fenced_code_alone() {
        let body = "# T\n\n###### Deep\n\n```\n# not a heading\n## also not\n```\n\n## Real\n";
        let out = relevel_body(body);
        assert!(out.contains("###### Deep"), "capped: {out}");
        assert!(out.contains("# not a heading") && out.contains("## also not"), "fenced untouched: {out}");
        assert!(out.contains("### Real"), "shifted: {out}");
        assert!(!out.starts_with('#') || !out.starts_with("# T"), "title dropped: {out}");
    }

    #[test]
    fn a_sectioned_source_gets_no_page_comment() {
        let book = assemble_book("Book", &[chapter("Chapter", false, (None, None), "# Chapter\n\nText.\n")]);
        assert!(!book.contains("<!-- pages"), "no physical pages, no range: {book}");
        assert!(book.contains("\n## Chapter\n"), "the chapter still heads: {book}");
    }

    #[test]
    fn the_summary_edition_has_one_grounded_section_per_chapter() {
        let summaries = assemble_summaries(
            "Book",
            &[
                chapter("Alpha", false, (Some(1), Some(2)), "Alpha is summarised here."),
                chapter("Beta", true, (Some(3), Some(6)), "Beta is summarised there."),
            ],
        );
        assert_eq!(summaries.matches("<!-- pages").count(), 2, "one section per chapter: {summaries}");
        let alpha = summaries.find("Alpha is summarised here.").expect("alpha grounded");
        let beta = summaries.find("Beta is summarised there.").expect("beta grounded");
        assert!(summaries.find("## Alpha").unwrap() < alpha && alpha < beta, "sections in order, text under its heading: {summaries}");
        assert!(summaries.contains("#### Beta"), "the ladder applies to summaries too: {summaries}");
    }

    #[test]
    fn an_empty_book_is_its_title_alone() {
        assert_eq!(assemble_book("Empty", &[]), "# Empty\n\n");
    }
}
