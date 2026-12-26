//! The DOCX source (task 00249): `word/document.xml` into text records.
//!
//! The reference is the `.docx` branch of `extract_text_sections`
//! (`_python_scripts/processing/crunch.py`, line 1074), which walks the body's children in
//! document order and does three things (task 093's note, kept in the port):
//!
//! - a **paragraph** becomes a record of its concatenated `w:t` text, stripped;
//! - a **heading** is a paragraph whose `pPr` carries a `pStyle` whose `w:val` starts with
//!   `heading`, **or** an `w:outlineLvl` at all — either signal, and the outline level's
//!   value is never read, only its presence;
//! - a **table** becomes markdown, with every cell's text whitespace-collapsed and `|`
//!   escaped, rows padded to the widest row, and a `|---|` separator under the first.
//!
//! Two structural facts are reproduced rather than tidied:
//!
//! - `w:body` is looked up as a **direct child** of the document root, and when there is no
//!   body the fallback is `list(root.iter(w:p)) + list(root.iter(w:tbl))` — every paragraph
//!   first, then every table, **not** document order;
//! - the table walk takes `w:tr` from **any depth** (`child.iter`) but `w:tc` only as a
//!   **direct child** of its row (`tr.findall`), so a nested table's rows join the outer
//!   table's rows.
//!
//! `python-docx` is not involved: `extract_docx_text` (line 1033) is a different reader that
//! returns a flat string, and nothing on the non-PDF path calls it.

use std::path::Path;

use roxmltree::{Document, Node};

use crate::error::ExtractError;

use super::sections::TextRecord;
use super::zipfile;
use super::failed;

/// `http://schemas.openxmlformats.org/wordprocessingml/2006/main` — the reference builds its
/// tags as `W + "p"`, which is the same qualified name this module compares by namespace.
const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

const DOCUMENT: &str = "word/document.xml";

/// Read one `.docx` source into text records.
///
/// The whole leg is one named failure: the reference folds all three of its failure modes —
/// a bad zip, a missing part, an unparseable one — into a single message,
/// `malformed DOCX: missing or invalid word/document.xml: {exc}`, and so does this.
pub fn read(source: &Path) -> Result<Vec<TextRecord>, ExtractError> {
    let markup = document_xml(source)?;
    let document = Document::parse(&markup)
        .map_err(|cause| failed(format!("malformed DOCX: missing or invalid {DOCUMENT}: {cause}")))?;
    Ok(collect(&document))
}

fn document_xml(source: &Path) -> Result<String, ExtractError> {
    let mut archive = zipfile::open(source)
        .map_err(|cause| failed(format!("malformed DOCX: missing or invalid {DOCUMENT}: {cause}")))?;
    let bytes = zipfile::read_bytes(&mut archive, DOCUMENT)
        .map_err(|cause| failed(format!("malformed DOCX: missing or invalid {DOCUMENT}: {cause}")))?;
    Ok(zipfile::decode(&bytes))
}

/// The body's children when there is a body, and the paragraph-then-table fallback when
/// there is not.
fn collect(document: &Document<'_>) -> Vec<TextRecord> {
    let root = document.root_element();
    match child(root, "body") {
        Some(body) => body.children().filter(|node| node.is_element()).flat_map(collect_child).collect(),
        None => root
            .descendants()
            .filter(|node| node.has_tag_name((WORD, "p")))
            .chain(root.descendants().filter(|node| node.has_tag_name((WORD, "tbl"))))
            .flat_map(collect_child)
            .collect(),
    }
}

/// `child.tag.rsplit("}", 1)[-1]` — the local name, whatever namespace the element is in.
fn collect_child(node: Node<'_, '_>) -> Vec<TextRecord> {
    match node.tag_name().name() {
        "p" => paragraph(node),
        "tbl" => table(node),
        _ => Vec::new(),
    }
}

fn paragraph(node: Node<'_, '_>) -> Vec<TextRecord> {
    let value = para_text(node);
    if value.is_empty() {
        return Vec::new();
    }
    vec![TextRecord { value, is_heading: is_heading(node), level: 0 }]
}

/// `_para_text`: every `w:t` under the element, concatenated, stripped. No tab or break
/// handling — the reference joins the text nodes and nothing else.
fn para_text(node: Node<'_, '_>) -> String {
    node.descendants()
        .filter(|descendant| descendant.has_tag_name((WORD, "t")))
        .map(|descendant| descendant.text().unwrap_or(""))
        .collect::<String>()
        .trim()
        .to_string()
}

/// `pPr` → `pStyle` whose value starts with `heading`, or an `outlineLvl` present at all.
fn is_heading(node: Node<'_, '_>) -> bool {
    let Some(properties) = child(node, "pPr") else { return false };

    if let Some(style) = child(properties, "pStyle") {
        if style.attribute((WORD, "val")).unwrap_or("").to_lowercase().starts_with("heading") {
            return true;
        }
    }
    child(properties, "outlineLvl").is_some()
}

/// The table as markdown: rows, padded to the widest, with the first row headed.
fn table(node: Node<'_, '_>) -> Vec<TextRecord> {
    let rows: Vec<Vec<String>> = node
        .descendants()
        .filter(|descendant| descendant.has_tag_name((WORD, "tr")))
        .map(|row| {
            row.children()
                .filter(|child| child.is_element() && child.has_tag_name((WORD, "tc")))
                .map(cell)
                .collect::<Vec<String>>()
        })
        .filter(|cells| cells.iter().any(|cell| !cell.is_empty()))
        .collect::<Vec<Vec<String>>>();

    if rows.is_empty() {
        return Vec::new();
    }

    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let padded: Vec<Vec<String>> = rows.iter().map(|row| padded(row, width)).collect();

    // `"|" + "---|" * width` — the separator column, one `---|` per cell.
    let separator = format!("|{}", "---|".repeat(width));
    let mut lines = vec![row_line(&padded[0]), separator];
    lines.extend(padded[1..].iter().map(|row| row_line(row)));
    vec![TextRecord { value: lines.join("\n"), is_heading: false, level: 0 }]
}

/// `_para_text` collapsed and escaped: `" ".join(text.split()).replace("|", "\\|")`.
fn cell(node: Node<'_, '_>) -> String {
    para_text(node).split_whitespace().collect::<Vec<_>>().join(" ").replace('|', "\\|")
}

/// A row padded to the table's width.
fn padded(row: &[String], width: usize) -> Vec<String> {
    let mut cells = row.to_vec();
    cells.resize(width, String::new());
    cells
}

/// `"| " + " | ".join(row) + " |"` — the reference's row shape, with the cell separator
/// taking both spaces.
fn row_line(row: &[String]) -> String {
    format!("| {} |", row.join(" | "))
}

/// `element.find(W + name)` — the first **direct child** in that namespace.
fn child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.children().filter(|child| child.is_element()).find(|child| child.has_tag_name((WORD, name)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A whole `word/document.xml` around a body, which is what the reader is given.
    fn document(body: &str) -> String {
        format!(
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
               <w:body>{body}</w:body></w:document>"#
        )
    }

    /// Write a fixture archive under a name the caller chooses and read it back.
    fn read_fixture(name: &str, body: &str) -> Vec<TextRecord> {
        let path = std::env::temp_dir().join(format!("cruncher-00249-{name}.docx"));
        let markup = document(body);
        fs::write(&path, zipfile::fixture(&[(DOCUMENT, markup.as_bytes())])).expect("the fixture writes");
        read(&path).expect("the fixture reads")
    }

    fn paragraph(text: &str, style: Option<&str>, outline: bool) -> String {
        let properties = match (style, outline) {
            (Some(value), _) => format!(r#"<w:pPr><w:pStyle w:val="{value}"/></w:pPr>"#),
            (None, true) => r#"<w:pPr><w:outlineLvl w:val="2"/></w:pPr>"#.to_string(),
            (None, false) => String::new(),
        };
        format!(r#"<w:p>{properties}<w:r><w:t>{text}</w:t></w:r></w:p>"#)
    }

    #[test]
    fn a_paragraph_of_text_becomes_a_record() {
        let records = read_fixture("paragraph", &paragraph("The river charter.", None, false));
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].value, "The river charter.");
        assert!(!records[0].is_heading);
    }

    #[test]
    fn an_empty_paragraph_is_not_a_record() {
        assert!(read_fixture("empty", &paragraph("   ", None, false)).is_empty());
    }

    #[test]
    fn a_heading_style_is_a_heading_case_insensitively() {
        for style in ["Heading1", "heading 2", "HEADING"] {
            let records = read_fixture("heading", &paragraph("Chapter One", Some(style), false));
            assert!(records[0].is_heading, "{style} should be a heading");
        }
    }

    #[test]
    fn an_outline_level_is_a_heading_whatever_its_value() {
        let records = read_fixture("outline", &paragraph("Chapter One", None, true));
        assert!(records[0].is_heading);
    }

    #[test]
    fn another_style_is_body_text() {
        let records = read_fixture("style", &paragraph("A caption", Some("Title"), false));
        assert!(!records[0].is_heading);
    }

    #[test]
    fn a_table_becomes_markdown_with_escaped_cells_and_padded_rows() {
        let table = r#"<w:tbl>
            <w:tr><w:tc><w:p><w:r><w:t>a | b</w:t></w:r></w:p></w:tc>
                  <w:tc><w:p><w:r><w:t>  c   d </w:t></w:r></w:p></w:tc></w:tr>
            <w:tr><w:tc><w:p><w:r><w:t>e</w:t></w:r></w:p></w:tc></w:tr>
        </w:tbl>"#;
        let records = read_fixture("table", table);
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0].value,
            "| a \\| b | c d |\n|---|---|\n| e |  |"
        );
        assert!(!records[0].is_heading);
    }

    #[test]
    fn a_table_of_only_empty_cells_is_not_a_record() {
        let table = r#"<w:tbl><w:tr><w:tc><w:p><w:r><w:t>  </w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#;
        assert!(read_fixture("empty-table", table).is_empty());
    }

    #[test]
    fn a_malformed_docx_names_the_file_it_could_not_read() {
        let path = std::env::temp_dir().join("cruncher-00249-broken.docx");
        fs::write(&path, zipfile::fixture(&[("word/styles.xml", b"<w:styles/>")])).expect("the fixture writes");
        let error = read(&path).expect_err("no document part is a failure");
        assert!(error.to_string().contains(DOCUMENT), "the failure names the part: {error}");
    }

    #[test]
    fn a_docx_with_no_body_falls_back_to_paragraphs_then_tables() {
        // No `w:body`: the reference reads every `w:p` first and every `w:tbl` after it, so
        // the table's record comes last even though the paragraph is written after it.
        let path = std::env::temp_dir().join("cruncher-00249-no-body.docx");
        let markup = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
               <w:p><w:r><w:t>a paragraph</w:t></w:r></w:p>
               <w:tbl><w:tr><w:tc><w:p><w:r><w:t>a cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
               <w:p><w:r><w:t>another paragraph</w:t></w:r></w:p>
               </w:document>"#
            .to_string();
        fs::write(&path, zipfile::fixture(&[(DOCUMENT, markup.as_bytes())])).expect("the fixture writes");
        let records = read(&path).expect("the fixture reads");
        // The fallback walks `root.iter(w:p)`, which reaches the paragraph *inside* the table
        // cell as well — so its text is a record in its own right, ahead of the table's.
        assert_eq!(records.iter().map(|record| record.value.as_str()).collect::<Vec<_>>(),
                   vec!["a paragraph", "a cell", "another paragraph", "| a cell |\n|---|"]);
    }
}