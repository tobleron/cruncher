//! The shared tail every non-PDF source ends in (task 00249): text records into the
//! contract's sections.
//!
//! `_python_scripts/processing/crunch.py`'s `extract_text_sections` (line 1074) collects
//! `(value, is_heading)` records from whichever reader ran, and then runs the same two
//! passes over them for **all four** formats — DOCX, TXT, HTML and an EPUB that was not
//! grouped by source page. Only the EPUB page-group branch returns early, with records of
//! its own (see [`super::epub`]). This module is that shared tail, so the four readers do
//! not each carry a copy of it.
//!
//! The passes are the reference's, including two quirks worth naming because they are what
//! a parity comparison will find:
//!
//! - a heading closes the body it follows and becomes the next title, so the **first**
//!   section is titled `"Document text"` unless a heading came before any body text;
//! - the 8000-character bound is applied per section and **numbers the parts from one**, so
//!   a section split in two is titled `… (part 1)` and `… (part 2)` — the split part keeps
//!   its own number rather than being the unnumbered original.
//!
//! The bound counts characters, not bytes: the reference measures `len(paragraph)`, which
//! is code points.

use crate::Section;

/// The bound a section may not exceed — `extract_text_sections`' hardcoded `8000`, not an
/// environment value (the EPUB group target is the configurable one, [`super::epub`]).
pub const SECTION_CHAR_BOUND: usize = 8_000;

/// The title a source with no heading before its first body text gets.
pub const UNTITLED: &str = "Document text";

/// One extracted text record: the reference's `(value, is_heading)` pair, **and the depth the markup sets a heading
/// at** (`00338` step 4, carried by `00369` criterion 1).
///
/// **The reference carries no depth and this field is the addition, so the divergence is named here rather than left
/// to a parity run to find.** `_python_scripts` collects `(value, is_heading)` and every section it builds is `level:
/// 0`; a tagged EPUB's `<h1>`/`<h2>` is read the same way on both sides and only this side keeps how deep the heading
/// was. The parity jobs pair **PDFs only** (`crates/extract/tests/engine_parity.rs` — *"an EPUB or DOCX original would
/// fail the bind"*), so no capture compares this key today, and the reference is still the stick the next one uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRecord {
    pub value: String,
    pub is_heading: bool,
    /// The markup's own depth of a heading — `1` for `<h1>`, `2` for `<h2>` — and **`0` on every record whose markup
    /// carries no depth**: a body record, a DOCX paragraph, a plain-text line, and an EPUB read as source-page groups.
    pub level: u32,
}

impl TextRecord {
    /// A body record.
    pub fn body(value: impl Into<String>) -> Self {
        TextRecord { value: value.into(), is_heading: false, level: 0 }
    }

    /// A heading record — the boundary a new section starts at.
    pub fn heading(value: impl Into<String>) -> Self {
        TextRecord { value: value.into(), is_heading: true, level: 0 }
    }
}

/// A section with no source structure: the reference's own result dict, whose keys are
/// `title`, `content`, `start_page`, `end_page`, `level` and nothing else — so `start_page`
/// and `end_page` are `null`, and neither `source_range` nor `source_locations` is filled.
///
/// **The level is the caller's and not zero** (`00338` step 4): a section built from a heading the markup set at
/// `<h2>` carries `2`, and a section the markup gave no depth to carries `0`, which is the reference's own reading.
pub fn plain(title: &str, content: &str, level: u32) -> Section {
    Section {
        title: title.to_string(),
        content: content.to_string(),
        start_page: None,
        end_page: None,
        level: level as i32,
        source_range: None,
        source_locations: Vec::new(),
    }
}

/// Records to sections: group them by heading, then bound every section's length.
///
/// The two passes run in the reference's order — grouping first, bounding second — because
/// the bound is applied to a finished section's content, not to the body it was built from.
pub fn assemble(records: &[TextRecord]) -> Vec<Section> {
    group(records).iter().flat_map(|(title, content, level)| bounded(title, content, *level)).collect()
}

/// The grouping pass: a heading closes the body behind it and names the next section, **and carries the depth the
/// markup set it at** (`00338` step 4). Before this the depth was read and thrown away twice — the HTML leg knew the
/// tag, `group` kept the words and dropped the number, and `chunk::for_sections` wrote every section at level 1 — so a
/// tagged EPUB's `<h1>`/`<h2>` arrived as one flat level.
fn group(records: &[TextRecord]) -> Vec<(String, String, u32)> {
    let mut sections: Vec<(String, String, u32)> = Vec::new();
    let mut body: Vec<&str> = Vec::new();
    let mut title = UNTITLED;
    let mut level = 0;

    for record in records {
        if record.is_heading && !body.is_empty() {
            sections.push((title.to_string(), body.join("\n\n"), level));
            body.clear();
        }
        if record.is_heading {
            title = &record.value;
            level = record.level;
        } else {
            body.push(&record.value);
        }
    }

    // The reference appends the trailing body when there is one, **or when nothing was
    // produced at all** — so a source with no records yields one empty `"Document text"`
    // section rather than an empty list.
    if !body.is_empty() || sections.is_empty() {
        sections.push((title.to_string(), body.join("\n\n"), level));
    }
    sections
}

/// The bounding pass: paragraphs are moved to a new part once the running size would pass
/// the bound, and **a single paragraph is never split** — one that exceeds the bound lands
/// alone in a part of its own. `size` accumulates paragraph lengths without the `\n\n`
/// separators, and the first paragraph always goes in whatever its size.
fn bounded(title: &str, content: &str, level: u32) -> Vec<Section> {
    let mut parts: Vec<Section> = Vec::new();
    let mut part: Vec<&str> = Vec::new();
    let mut size = 0usize;
    let mut part_number = 1usize;

    for paragraph in content.split("\n\n") {
        let length = paragraph.chars().count();
        if size > 0 && size + length > SECTION_CHAR_BOUND {
            parts.push(plain(&part_title(title, part_number), &part.join("\n\n"), level));
            part_number += 1;
            part.clear();
            size = 0;
        }
        part.push(paragraph);
        size += length;
    }

    if !part.is_empty() {
        let name = if part_number == 1 { title.to_string() } else { part_title(title, part_number) };
        parts.push(plain(&name, &part.join("\n\n"), level));
    }
    parts
}

/// The split section's title. The reference numbers parts from `1` and increments **after**
/// the flush, so the part it flushes is the numbered one and no part is ever unnumbered.
fn part_title(title: &str, number: usize) -> String {
    format!("{title} (part {number})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_with_no_records_yields_one_empty_untitled_section() {
        let sections = assemble(&[]);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].title, UNTITLED);
        assert_eq!(sections[0].content, "");
    }

    #[test]
    fn a_heading_closes_the_body_behind_it_and_names_the_next_section() {
        let records = [
            TextRecord::body("the river charter"),
            TextRecord::heading("Chapter One"),
            TextRecord::body("a body"),
        ];
        let sections = assemble(&records);
        assert_eq!(sections.iter().map(|section| section.title.as_str()).collect::<Vec<_>>(),
                   vec![UNTITLED, "Chapter One"]);
        assert_eq!(sections[0].content, "the river charter");
        assert_eq!(sections[1].content, "a body");
    }

    #[test]
    fn a_heading_before_any_body_text_sets_the_first_title() {
        let records = [TextRecord::heading("Chapter One"), TextRecord::body("a body")];
        let sections = assemble(&records);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].title, "Chapter One");
        assert_eq!(sections[0].content, "a body");
    }

    #[test]
    fn a_plain_section_carries_null_pages_and_no_source_structure() {
        let section = plain("Chapter One", "a body", 0);
        assert_eq!(section.start_page, None);
        assert_eq!(section.end_page, None);
        assert_eq!(section.level, 0);
        assert_eq!(section.source_range, None);
        assert!(section.source_locations.is_empty());
    }

    /// **A heading's own depth reaches the section it titles** (`00338` step 4, carried by `00369` criterion 1).
    /// The depth was read and thrown away in `group` before this, so the number never left the reader that knew it.
    #[test]
    fn a_heading_carries_its_depth_into_the_section_it_titles() {
        let records = [
            TextRecord::body("the river charter"),
            TextRecord { value: "Chapter One".to_string(), is_heading: true, level: 2 },
            TextRecord::body("a body"),
        ];
        let sections = assemble(&records);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].level, 0, "the untitled first section carries no depth");
        assert_eq!(sections[1].level, 2, "the <h2> section carries the tag's own depth");
    }

    /// The bound pass keeps the depth when a section is split, so a numbered part is written at the level
    /// the book set it at and not at one.
    #[test]
    fn a_split_part_keeps_the_depth_of_the_section_it_was_cut_from() {
        let long = "x".repeat(SECTION_CHAR_BOUND);
        let records = [
            TextRecord { value: "Chapter One".to_string(), is_heading: true, level: 3 },
            TextRecord::body(&long),
            TextRecord::body(&long),
        ];
        let sections = assemble(&records);
        assert_eq!(sections.len(), 2);
        assert!(sections.iter().all(|section| section.level == 3), "both parts carry level 3");
    }

    #[test]
    fn a_section_over_the_bound_is_split_at_paragraph_boundaries() {
        let long = "x".repeat(SECTION_CHAR_BOUND);
        // Two body records, so the section's content is two paragraphs at the bound — the
        // grouping pass joins them with `\n\n`, which is what the bound pass then splits on.
        let records =
            [TextRecord::heading("Chapter One"), TextRecord::body(&long), TextRecord::body(&long)];
        let sections = assemble(&records);
        // The second paragraph would take the size past the bound, so the first is flushed
        // and numbered, and the second keeps the next number.
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].title, "Chapter One (part 1)");
        assert_eq!(sections[1].title, "Chapter One (part 2)");
        assert_eq!(sections[0].content.len(), SECTION_CHAR_BOUND);
    }

    /// The one place the two sides are **not** the same on the wire, measured rather than
    /// assumed: `crate::Section` writes `source_range` and `source_locations` even when they
    /// carry nothing, while the reference's dict omits both keys. The values agree — `None`
    /// and `[]` against absent — and the difference is in the encoding, which is why the
    /// parity job compares values and not bytes.
    #[test]
    fn a_section_without_source_structure_still_writes_both_keys() {
        let encoded = serde_json::to_value(plain("Chapter One", "a body", 0)).expect("a section encodes");
        assert_eq!(encoded["source_range"], serde_json::Value::Null);
        assert_eq!(encoded["source_locations"], serde_json::json!([]));
        assert_eq!(encoded["start_page"], serde_json::Value::Null);
        assert_eq!(encoded["level"], serde_json::json!(0));
    }

    #[test]
    fn a_single_paragraph_over_the_bound_is_never_split() {
        let oversized = "x".repeat(SECTION_CHAR_BOUND + 500);
        let records = [TextRecord::body(&oversized)];
        let sections = assemble(&records);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].title, UNTITLED, "the unsplit part keeps the plain title");
        assert_eq!(sections[0].content.chars().count(), oversized.chars().count());
    }
}