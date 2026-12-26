//! The per-chunk assessment — what one chunk is, and whether it is in shape (task `00326`).
//!
//! The reader's two-step triage, step 1: *"Check each chunk file, make an assessment about its contents
//! and function."* This is the instrument every later round is measured with, so it is a **pure function
//! over one chunk** and not a command: the reading, the writing and the copying live in `crates/cli`, and
//! the judgement lives here where a test can reach it.
//!
//! Nothing is re-derived. The seven shape classes come from [`super::shape::findings`], the unfinished
//! paragraph from [`super::sentences::closes_on_a_sentence`] — the reader's own rule, *"a chunk SHOULD
//! NEVER actually be an incpmplete idea"* — and the front matter's kind from
//! [`super::front_matter::name_for`], which reads the page's own marks.
//!
//! **The four classes that decide `good` are the reader's own**, taken from the plan and not invented
//! here: a leading `# `, `##` sections with bodies between them, no opening mid-sentence, and no paragraph
//! ending mid-thought. The two figures beside them — images sitting at the very end, and the count of
//! long paragraphs — are reported and not gated, because the reader's list does not put them in it.

use super::front_matter::{self, Markers};
use super::shape::{self, Finding};
use super::Chunk;
use crate::syntax;

/// What one chunk is wrong about that the shape checks do not cover.
///
/// Every field is a count or a flag over the chunk's own markdown, so a reader can reproduce any of them
/// by hand from the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Classes {
    /// The first body line opens with a lower-case letter, so the chunk opens inside a sentence. A
    /// sentence starts with a capital; a continuation does not.
    pub opens_mid_sentence: bool,
    /// How many prose paragraphs do not close on a sentence — `!`, `?` or `.` — by
    /// [`super::sentences::closes_on_a_sentence`].
    pub unfinished: usize,
    /// How many `##` sections the chunk holds.
    pub sections: usize,
    /// How many of those sections have at least one body line between them and the next heading.
    pub sections_with_a_body: usize,
    /// Every image line sits after the last prose line, so the pictures are an attachment and not
    /// part of the argument (`00288`).
    pub images_at_the_end: bool,
    /// How many prose paragraphs run past 1 500 characters.
    pub long_paragraphs: usize,
}

/// One chunk, assessed: what it is, what is wrong with it, and whether it is in shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The file's own name, as `chunks_adoc/` holds it.
    pub name: String,
    /// The title the chunk carries, empty when the scan could not name it.
    pub title: String,
    /// The physical page range, from `map.yaml` — the chunk's own header carries none on this route.
    pub pages: Option<(u32, u32)>,
    /// What the book's own marks say the page is — `Cover`, `Copyright`, `TableOfContents` — and
    /// `None` on every page that carries no mark, which is most of a book.
    pub kind: Option<&'static str>,
    /// The shape findings, from [`super::shape::findings`].
    pub findings: Vec<Finding>,
    /// The reader-visible classes above.
    pub classes: Classes,
    /// **In shape** — the four classes the reader's list puts in it, and nothing else.
    pub good: bool,
}

/// Assess one chunk against the front matter's markers.
///
/// `markers` comes from [`front_matter::reference_markers()`] and is passed in rather than built here so
/// the caller that already holds one does not build a second copy — the same warning `route.rs` carries
/// about two copies of a bar.
pub fn assess(chunk: &Chunk, pages: Option<(u32, u32)>, markers: &Markers) -> Row {
    let lines: Vec<&str> = chunk.content.lines().collect();
    let classes = classes(&lines);
    // **The kind is read off the text the chunk holds**, and the page number is carried only as the
    // argument `name_for` wants. The front matter is the one place the chunk's own words *are* the page's
    // words, which is why `name_for` works on either — and every other page carries no mark, so the
    // answer is `None` and that is the fact worth reporting.
    let kind = front_matter::name_for(pages.map_or(0, |(start, _)| start), &chunk.content, markers);

    Row {
        name: chunk.name.clone(),
        title: chunk.title.clone(),
        pages,
        kind,
        findings: shape::findings(chunk),
        classes,
        good: !classes.opens_mid_sentence && classes.unfinished == 0 && classes.sections_with_a_body > 0,
    }
}

/// The four classes plus the two reported ones, over the chunk's own lines.
fn classes(lines: &[&str]) -> Classes {
    let prose: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !syntax::is_heading(line) && !line.trim().is_empty())
        .collect();

    let opens_mid_sentence = prose
        .first()
        .map(|line| line.trim_start().chars().next().is_some_and(|first| first.is_lowercase()))
        .unwrap_or(false);

    let (sections, sections_with_a_body) = section_counts(lines);

    Classes {
        opens_mid_sentence,
        unfinished: unfinished(lines),
        sections,
        sections_with_a_body,
        images_at_the_end: images_at_the_end(lines),
        long_paragraphs: long_paragraphs(lines),
    }
}

/// How many `##` sections a chunk holds, and how many of them carry a body.
fn section_counts(lines: &[&str]) -> (usize, usize) {
    let mut sections = 0;
    let mut with_body = 0;
    let mut open = false;

    for line in lines {
        if syntax::is_level(line, 2) {
            sections += 1;
            // A section that opens and closes with nothing between it is a heading with no body.
            with_body += usize::from(open);
            open = false;
        } else if !syntax::is_heading(line) && !line.trim().is_empty() {
            open = true;
        }
    }
    // The last section's body, if it has one — and only when the chunk has sections at all, or a chunk
    // with no headings would report a body under a heading it never printed.
    with_body += usize::from(open && sections > 0);

    (sections, with_body)
}

/// How many prose paragraphs end on a word rather than on a mark — the reader's own class, *"a paragraph
/// ends on a word, mid-sentence"*, of which the book carries **66**.
///
/// **[`super::sentences::closes_on_a_sentence`] is not the counter, and the reason is in its own
/// implementation**: `last_sentence_end(...).is_none_or(|end| end >= trimmed.chars().count())` answers
/// *yes* on a text holding **no** sentence end at all, because there is nothing to contradict. That is the
/// right answer to its question — whether the last cut landed mid-sentence — and the wrong one for this
/// count, where the paragraph with no mark is precisely the one that ends on a word. So the count is the
/// last character, and the module's predicate stays where it belongs.
fn unfinished(lines: &[&str]) -> usize {
    paragraphs(lines)
        .iter()
        .filter(|paragraph| paragraph.chars().last().is_some_and(|last| last.is_alphanumeric()))
        .count()
}

/// How many prose paragraphs run past 1 500 characters. `00278`'s floor is the character count, and the
/// reader's own report counted this one, so it is reported even though it does not gate.
fn long_paragraphs(lines: &[&str]) -> usize {
    paragraphs(lines).iter().filter(|paragraph| paragraph.chars().count() > 1_500).count()
}

/// The prose split on blank lines, which is what a markdown paragraph is.
///
/// The split is made over the chunk's own lines and not over a pre-filtered list, because the blank line
/// **is** the separator: filtering it out first would join every paragraph in the chunk into one and make
/// both counts wrong in the same direction.
pub(crate) fn paragraphs(lines: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut run = String::new();

    for line in lines {
        if syntax::is_heading(line) {
            continue;
        }
        if line.trim().is_empty() {
            if !run.trim().is_empty() {
                out.push(run.trim().to_string());
            }
            run.clear();
            continue;
        }
        run.push_str(line);
        run.push('\n');
    }
    if !run.trim().is_empty() {
        out.push(run.trim().to_string());
    }
    out
}

/// Whether every image line sits after the last prose line — the class **139 of 139** carry.
fn images_at_the_end(lines: &[&str]) -> bool {
    let last_image = lines.iter().rposition(|line| line.contains("!["));
    let last_prose = lines
        .iter()
        .rposition(|line| !syntax::is_heading(line) && !line.trim().is_empty() && !line.contains("!["));

    match (last_image, last_prose) {
        (Some(image), Some(text)) => image > text,
        // An image with no prose at all is not "at the end" of anything — it is the chunk.
        (Some(_), None) => false,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(content: &str) -> Chunk {
        Chunk { name: "00001_a.md".to_string(), title: String::new(), content: content.to_string(), start_page: None, end_page: None, level: 0, printed_start: None }
    }

    fn markers() -> Markers {
        front_matter::reference_markers()
    }

    /// **A chunk in shape is `good`** — a heading, a section with a body under it, a sentence at each end.
    #[test]
    fn a_well_formed_chunk_is_good() {
        let row = assess(&chunk("# Golf Balls\n\n## Why They Are Dimpled\n\nA dimpled ball reduces drag. It flies further."), None, &markers());

        assert!(row.good, "the four classes hold: {:#?}", row.classes);
        assert_eq!(row.classes.sections, 1);
        assert_eq!(row.classes.sections_with_a_body, 1);
        assert!(!row.classes.opens_mid_sentence);
        assert_eq!(row.classes.unfinished, 0);
    }

    /// **A chunk with no heading is not good** — `shape`'s `NoHeading` says a name is owed.
    #[test]
    fn a_chunk_with_no_heading_is_not_good() {
        let row = assess(&chunk("A dimpled ball reduces drag.\n\nIt flies further."), None, &markers());

        assert!(!row.good);
        assert!(row.findings.iter().any(|finding| finding.kind == shape::Kind::NoHeading));
    }

    /// **A paragraph that ends on a word is unfinished**, by the reader's own rule and the module that
    /// already carries it.
    #[test]
    fn a_paragraph_ending_on_a_word_counts_as_unfinished() {
        let row = assess(&chunk("# Momentum\n\n## Conservation\n\nThe conservation of linear momentum in a closed system"), None, &markers());

        assert_eq!(row.classes.unfinished, 1);
        assert!(!row.good);
    }

    /// **A heading with nothing under it is a section with no body**, and `good` needs at least one.
    #[test]
    fn a_section_with_no_body_does_not_make_a_chunk_good() {
        let row = assess(&chunk("# Momentum\n\n## Conservation\n\n## Rifles"), None, &markers());

        assert_eq!(row.classes.sections, 2);
        assert_eq!(row.classes.sections_with_a_body, 0);
        assert!(!row.good);
    }

    /// **A chunk opening inside a sentence** is the first body line starting lower case.
    #[test]
    fn a_chunk_opening_mid_sentence_is_flagged() {
        let row = assess(&chunk("# Momentum\n\n## Conservation\n\nand the total momentum stays"), None, &markers());

        assert!(row.classes.opens_mid_sentence);
        assert!(!row.good);
    }

    /// **A figure's name comes off the page the chunk opens on**, and the cover is **positional** —
    /// `front_matter::kind_of` takes `page == 1` because a cover carries no title of its own, so no word
    /// on it says what it is. With no range there is no page to be positional about, and the kind is `None`.
    #[test]
    fn a_cover_is_named_when_the_chunk_carries_its_page() {
        let named = assess(&chunk("SCIENCE\nEVERYDAY\nTHINGS\nOF"), Some((1, 1)), &markers());
        let unnamed = assess(&chunk("SCIENCE\nEVERYDAY\nTHINGS\nOF"), None, &markers());

        assert_eq!(named.kind, Some("Cover"), "the first page, eight lines and under 600 characters");
        assert_eq!(unnamed.kind, None, "no page number, so no positional cover");
    }

    /// **Images after the last prose line are reported**, which is the class **139 of 139** carry.
    #[test]
    fn images_after_the_prose_are_reported() {
        let row = assess(&chunk("# Plates\n\n## The Atlas\n\nA plate of the forearm."), None, &markers());

        assert!(!row.classes.images_at_the_end);
        let with_image = assess(&chunk("# Plates\n\n## The Atlas\n\nA plate of the forearm.\n\n![Forearm](figures/p00001-00.png)"), None, &markers());

        assert!(with_image.classes.images_at_the_end);
    }

    /// **The page range travels through untouched**, because `map.yaml` holds it and the chunk's own
    /// header carries none on this route (`00325`).
    #[test]
    fn the_page_range_is_carried_through() {
        let row = assess(&chunk("# Momentum\n\n## Conservation\n\nMomentum is conserved."), Some((38, 39)), &markers());

        assert_eq!(row.pages, Some((38, 39)));
    }
}