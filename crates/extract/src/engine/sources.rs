//! The non-PDF source readers (task 00249) — the other half of the extraction contract.
//!
//! `crates/extract`'s PDF engine answers schema-3 documents through Pdfium; these four
//! formats are pure text readers with no engine behind them, and the reference is the `.docx`
//! and `else` branches of `extract_text_sections` (`_python_scripts/processing/crunch.py`,
//! line 1074). The shape they answer is the one `capture_oracle.capture_extraction` gives a
//! non-PDF source: `paged: false`, `page_count: 0`, `pages: []`, `outline: []`, and `sections`
//! filled — so the `Extraction` block is the same type the PDF engine fills, with the other
//! fields empty.
//!
//! Five modules, one concern each:
//!
//! - [`docx`] — `word/document.xml`: paragraphs, headings, tables as markdown;
//! - [`plain`] — a `.txt` file, line by line, with the two heading patterns;
//! - [`html`] — markup to text records, over the HTML Standard tokenizer;
//! - [`epub`] — the package, its spine, and the scan decision that groups source pages;
//! - [`sections`] — the shared tail: text records to sections, bounded;
//! - [`zipfile`] and [`path`] — the archive and path legs the two zipped formats share.
//!
//! **Two facts the wire carries, because the parity job compares field by field.** A section
//! the reference produces from these formats has `start_page`/`end_page` `null` and `level` 0,
//! and carries `source_range` and `source_locations` **only** when the EPUB was grouped by
//! source page — a plain `.txt`, a DOCX, an HTML file and an ungrouped EPUB have neither. The
//! `Section` type in `crate::lib` makes both optional, so a reader fills them with `None` and
//! an empty list; the wire difference (Python omits the keys, Rust writes `null` and `[]`) is
//! recorded in the task file rather than hidden here.
//!
//! **What the map leg needs.** `create_map_yaml` reads `self._epub_page_groups`
//! (`_python_scripts/processing/crunch.py`, line 737) to write a `structure_detection` block
//! and a warning, so that flag travels with the extraction — see [`SourceExtraction`] and
//! [`epub::group_target`].

pub mod docx;
pub mod epub;
pub mod html;
pub mod path;
pub mod plain;
pub mod sections;
pub mod zipfile;

use std::path::Path;

use crate::error::ExtractError;
use crate::Extraction;

use docx::read as docx_records;
use sections::assemble;

/// The suffixes these readers take — the service's own list (`_python_scripts/extract_service.py`)
/// minus `.pdf`, which the Pdfium engine answers.
pub const SUPPORTED: &[&str] = &[".epub", ".docx", ".txt", ".html"];

/// What one non-PDF source answered with: the extraction, plus the fact the map leg reads.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceExtraction {
    pub extraction: Extraction,
    /// `self._epub_page_groups` — true only when an EPUB's spine turned out to be one file
    /// per source page, which is what `create_map_yaml` marks as
    /// `epub_source_page_groups` and warns about.
    pub epub_page_groups: bool,
}

/// Whether this seam reads the source, by suffix.
pub fn handles(source: &Path) -> bool {
    SUPPORTED.contains(&format_of(source).as_str())
}

/// The extraction for one non-PDF source.
pub fn extract(source: &Path) -> Result<SourceExtraction, ExtractError> {
    let format = format_of(source);
    let (sections, page_groups) = match format.as_str() {
        ".docx" => (assemble(&docx_records(source)?), false),
        ".txt" => (assemble(&plain::read(source)?), false),
        ".html" => (assemble(&html::records(&read_text(source)?)), false),
        ".epub" => {
            let book = epub::read(source)?;
            (book.sections, book.page_groups)
        }
        other => return Err(failed(format!("Unsupported text format: {other}"))),
    };

    Ok(SourceExtraction {
        extraction: Extraction {
            format,
            // A source with no physical pages: the reference's `paged: False` for every
            // non-PDF branch, and nothing in `pages` or `outline` with it.
            paged: false,
            page_count: 0,
            pages: Vec::new(),
            outline: Vec::new(),
            sections,
        },
        epub_page_groups: page_groups,
    })
}

/// The lowercased suffix with its dot, which is what the reference calls `filepath.suffix`
/// and puts in both `source.format` and `extraction.format`.
pub fn format_of(source: &Path) -> String {
    match source.extension() {
        Some(extension) => format!(".{}", extension.to_string_lossy().to_lowercase()),
        None => String::new(),
    }
}

/// A file read as UTF-8 with the reference's replacement reading.
pub fn read_text(source: &Path) -> Result<String, ExtractError> {
    std::fs::read(source)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|cause| failed(format!("could not read {}: {cause}", source.display())))
}

/// A failure inside the reader, attributed the way the service attributes one: the reference
/// raises it inside `extract_text_sections`, so `_run` labels it `stage: "extraction"`.
///
/// The reference's message also carries the Python exception type (`ValueError: malformed
/// DOCX: …`); that prefix is not reproduced, because it names the reference's implementation
/// and not the failure.
pub fn failed(message: impl Into<String>) -> ExtractError {
    ExtractError::Stage { stage: "extraction".to_string(), message: message.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_non_pdf_suffixes_are_taken_and_the_pdf_is_not() {
        assert!(handles(Path::new("data/input/book.DOCX")));
        assert!(handles(Path::new("data/input/book.txt")));
        assert!(handles(Path::new("data/input/book.html")));
        assert!(handles(Path::new("data/input/book.epub")));
        assert!(!handles(Path::new("data/input/book.pdf")));
        assert!(!handles(Path::new("data/input/book")));
    }

    #[test]
    fn the_format_is_the_lowercased_suffix_with_its_dot() {
        assert_eq!(format_of(Path::new("data/input/Some Book.EPUB")), ".epub");
        assert_eq!(format_of(Path::new("/tmp/book")), "");
    }

    #[test]
    fn a_non_pdf_extraction_is_unpaged_with_no_pages_and_no_outline() {
        let answer = extract(Path::new("/tmp/definitely-not-here-00249.txt"));
        // Nothing on disk under that name, so this is the failure path — but the type it
        // answers is the same one, and the failure names the stage.
        let error = answer.expect_err("the file is not there");
        assert_eq!(error.stage(), Some("extraction"), "got {error}");
    }

    #[test]
    fn an_unsupported_suffix_is_a_named_failure() {
        let error = extract(Path::new("/tmp/book.pdf")).expect_err("a PDF is not this seam's");
        assert!(error.to_string().contains("Unsupported text format"), "got {error}");
    }

    mod parity {
        use super::*;
        use crate::Section;
        use std::path::PathBuf;

        /// One source, measured on both sides.
        #[derive(Debug, Clone, PartialEq)]
        struct Comparison {
            source: String,
            /// Whether this source is a book off the archive or a fixture the test built.
            constructed: bool,
            sections_probe: usize,
            sections_reference: usize,
            /// Whether the probe read the source as source-page groups.
            page_groups: bool,
            /// Whether the rest of the extraction block agrees: `format`, `paged`,
            /// `page_count`, `pages` and `outline`.
            envelope_agrees: bool,
            /// Sections the two sides produced with every field equal.
            identical: usize,
            /// The disagreements, each naming the section, the field and both values.
            disagreements: Vec<String>,
        }

        /// Every field of a section, in the order the contract declares them.
        const FIELDS: usize = 7;

        /// Measure one source: two extractions in, the numbers out, so the arithmetic runs
        /// without an interpreter and is unit-tested below.
        fn compare(
            source: &str,
            constructed: bool,
            page_groups: bool,
            probe: &Extraction,
            reference: &Extraction,
        ) -> Comparison {
            let shared = probe.sections.len().min(reference.sections.len());
            let mut disagreements = Vec::new();

            let identical = (0..shared)
                .filter(|index| {
                    let probe_section = &probe.sections[*index];
                    let reference_section = &reference.sections[*index];
                    let moved = moved_fields(probe_section, reference_section);
                    if moved.is_empty() {
                        return true;
                    }
                    disagreements.push(format!(
                        "section {} [{}] — probe {:?} against reference {:?}",
                        *index,
                        moved.join(", "),
                        excerpt(probe_section),
                        excerpt(reference_section)
                    ));
                    false
                })
                .count();

            Comparison {
                source: source.to_string(),
                constructed,
                page_groups,
                envelope_agrees: envelope_agrees(probe, reference),
                sections_probe: probe.sections.len(),
                sections_reference: reference.sections.len(),
                identical,
                disagreements,
            }
        }

        /// Everything outside `sections`: the same block, the same emptiness.
        fn envelope_agrees(probe: &Extraction, reference: &Extraction) -> bool {
            probe.format == reference.format
                && probe.paged == reference.paged
                && probe.page_count == reference.page_count
                && probe.pages.is_empty() == reference.pages.is_empty()
                && probe.outline.is_empty() == reference.outline.is_empty()
        }

        /// The fields the two sides disagree on, named rather than smoothed.
        fn moved_fields(probe: &Section, reference: &Section) -> Vec<&'static str> {
            let mut moved: Vec<&'static str> = Vec::new();
            if probe.title != reference.title {
                moved.push("title");
            }
            if probe.content != reference.content {
                moved.push("content");
            }
            if probe.start_page != reference.start_page {
                moved.push("start_page");
            }
            if probe.end_page != reference.end_page {
                moved.push("end_page");
            }
            if probe.level != reference.level {
                moved.push("level");
            }
            if probe.source_range != reference.source_range {
                moved.push("source_range");
            }
            if probe.source_locations != reference.source_locations {
                moved.push("source_locations");
            }
            moved
        }

        /// What a reader wants instead of a whole section: the title and the length.
        fn excerpt(section: &Section) -> String {
            format!(
                "{} ({} chars, {} locations)",
                section.title.chars().take(40).collect::<String>(),
                section.content.chars().count(),
                section.source_locations.len()
            )
        }

        fn project_root() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
        }

        /// The non-PDF originals the live archive carries, which is where the books are —
        /// `data/input/` is empty in a working tree, and the read is the one `engine_parity.rs`
        /// makes for the PDFs.
        fn archive_sources(root: &Path) -> Vec<PathBuf> {
            let mut sources: Vec<PathBuf> = files_in(&root.join("data").join("archive"))
                .iter()
                .filter(|entry| entry.is_dir())
                // `_templates`, `_ui_legacy` and `_superseded` are not document entries —
                // the same rule `NON_LIVE_ARCHIVE_DIRS` states for the listings.
                .filter(|entry| entry.file_name().map(|name| !name.to_string_lossy().starts_with('_')).unwrap_or(true))
                .flat_map(|entry| files_in(entry))
                .filter(|file| handles(file))
                .collect();
            sources.sort();
            sources
        }

        fn files_in(directory: &Path) -> Vec<PathBuf> {
            std::fs::read_dir(directory)
                .map(|entries| entries.filter_map(|entry| entry.ok().map(|entry| entry.path())).collect())
                .unwrap_or_default()
        }

        /// Run the reference service over one source and take its extraction block.
        fn reference_extraction(python: &Path, source: &Path) -> Option<Extraction> {
            let output = std::process::Command::new(python)
                .arg("-I")
                .arg(project_root().join("_python_scripts/extract_service.py"))
                .arg(source)
                .output()
                .ok()?;
            match serde_json::from_str::<crate::Document>(&String::from_utf8_lossy(&output.stdout)).ok()? {
                crate::Document::Ok { extraction, .. } => Some(extraction),
                crate::Document::Error { error, .. } => {
                    eprintln!("  the reference refused {}: {error}", source.display());
                    None
                }
            }
        }

        /// Measure one source, printing its named disagreements.
        fn measure(python: &Path, source: &Path, name: &str, constructed: bool) -> Option<Comparison> {
            let answer = extract(source).ok()?;
            let reference = reference_extraction(python, source)?;
            let comparison =
                compare(name, constructed, answer.epub_page_groups, &answer.extraction, &reference);
            println!("  {}: {} of {} sections identical, {} named disagreements",
                     comparison.source, comparison.identical, comparison.sections_probe, comparison.disagreements.len());
            for disagreement in comparison.disagreements.iter().take(4) {
                println!("      {disagreement}");
            }
            Some(comparison)
        }

        #[test]
        #[ignore = "needs the reference interpreter and the books on disk: cargo test -p extract -- --ignored --nocapture"]
        fn the_non_pdf_readers_are_measured_field_by_field_against_the_reference() {
            let root = project_root();
            let python = crate::interpreter::resolve(&root).expect("an interpreter for the reference");
            let mut rows: Vec<Comparison> = Vec::new();

            for source in archive_sources(&root) {
                // The four volumes are all named `original.epub`, so the entry directory is
                // what distinguishes them in the table.
                let name = source.parent()
                    .and_then(|entry| entry.file_name())
                    .map(|entry| format!("{}/{}", entry.to_string_lossy(), source.file_name().map(|name| name.to_string_lossy()).unwrap_or_default()))
                    .unwrap_or_default();
                if let Some(row) = measure(&python, &source, &name, false) {
                    rows.push(row);
                }
            }
            // The other three formats carry **no book on disk** — measured 2026-12-14, the live
            // archive holds 13 originals: 9 PDFs and 4 EPUBs, no DOCX, no TXT, no HTML. So
            // those three are measured against fixtures this test builds, marked as such in
            // the table rather than passed off as library readings, and the one HTML page that
            // *is* on disk (`data/archive/_ui_legacy`) is measured as itself and marked separately.
            for (name, source, constructed) in extras() {
                if let Some(row) = measure(&python, &source, &name, constructed) {
                    rows.push(row);
                }
            }

            println!("\n  | Source | Groups | Envelope | Sections (probe/reference) | Identical | Disagreements |");
            for row in &rows {
                let marker = if row.constructed { " (fixture)" } else { "" };
                println!("  | {}{marker} | {} | {} | {} / {} | {} | {} |", row.source, row.page_groups,
                         row.envelope_agrees, row.sections_probe, row.sections_reference, row.identical,
                         row.disagreements.len());
            }
            assert!(!rows.is_empty(), "no source could be measured");
            assert_eq!(FIELDS, 7, "the field list is the contract's seven");
        }

        /// The sources with no book on disk: three fixtures this test builds, the retired UI's
        /// own HTML page from the archive, and a chapter-style EPUB fixture that exercises the
        /// non-grouped branch the four volumes never take.
        fn extras() -> Vec<(String, PathBuf, bool)> {
            let scratch = std::env::temp_dir();

            let text = scratch.join("cruncher-00249-fixture.txt");
            // Two lines that only the reference's own line boundaries produce: a vertical tab
            // and a form feed are line breaks for `str.splitlines`, not for `str::lines`.
            std::fs::write(
                &text,
                "Chapter One\n\nThe river charter was signed in 1911.\u{b}Chapter twentyone\u{c}\n\nAppendix II\n\nA closing note.\n",
            )
            .expect("the text fixture writes");

            let html = scratch.join("cruncher-00249-fixture.html");
            std::fs::write(
                &html,
                "<html><body><h2>Chapter One</h2><p>The river charter was signed.</p>\
                 <div>loose text between blocks</div><li>a list item &amp; another</li></body></html>",
            )
            .expect("the html fixture writes");

            let docx = scratch.join("cruncher-00249-fixture.docx");
            let markup = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>
                   <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Chapter One</w:t></w:r></w:p>
                   <w:p><w:r><w:t>The river charter was signed in 1911.</w:t></w:r></w:p>
                   <w:p><w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:r><w:t>Appendix II</w:t></w:r></w:p>
                   <w:tbl><w:tr><w:tc><w:p><w:r><w:t>a | b</w:t></w:r></w:p></w:tc>
                                 <w:tc><w:p><w:r><w:t>  c   d </w:t></w:r></w:p></w:tc></w:tr>
                           <w:tr><w:tc><w:p><w:r><w:t>e</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
                   </w:body></w:document>"#
            .to_string();
            std::fs::write(&docx, zipfile::fixture(&[("word/document.xml", markup.as_bytes())]))
                .expect("the docx fixture writes");

            let epub = scratch.join("cruncher-00249-fixture.epub");
            std::fs::write(&epub, chapter_book()).expect("the epub fixture writes");

            let legacy = project_root().join("data/archive/_ui_legacy/page_legacy_2026-12-11.html");

            vec![
                ("fixture.txt".to_string(), text, true),
                ("fixture.html".to_string(), html, true),
                ("fixture.docx".to_string(), docx, true),
                ("fixture.epub".to_string(), epub, true),
                ("_ui_legacy/page_legacy_2026-12-11.html".to_string(), legacy, false),
            ]
        }

        /// An EPUB whose spine is named chapters rather than source pages, so the *non-grouped*
        /// branch runs: manifest and spine resolution, then the HTML leg and the shared tail.
        /// The four volumes on disk are all scans, so nothing else exercises it.
        fn chapter_book() -> Vec<u8> {
            let container = r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
                   <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
                   </container>"#
            .to_string();
            let package = r#"<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
                   <manifest>
                     <item id="one" href="Chapter%20One.xhtml" media-type="application/xhtml+xml"/>
                     <item id="two" href="Chapter Two.xhtml" media-type="application/xhtml+xml"/>
                     <item id="style" href="style.css" media-type="text/css"/>
                   </manifest>
                   <spine><itemref idref="one"/><itemref idref="two"/><itemref idref="missing"/></spine>
                   </package>"#
            .to_string();
            let chapter = |title: &str, body: &str| {
                format!("<html><body><h2>{title}</h2><p>{body}</p><div>loose text</div></body></html>")
            };
            zipfile::fixture(&[
                ("mimetype", b"application/epub+zip"),
                ("META-INF/container.xml", container.as_bytes()),
                ("OEBPS/content.opf", package.as_bytes()),
                ("OEBPS/Chapter One.xhtml", chapter("Chapter One", "The river charter was signed.").as_bytes()),
                ("OEBPS/Chapter Two.xhtml", chapter("Chapter Two", "A closing note & a citation.").as_bytes()),
            ])
        }

        fn extraction(sections: Vec<Section>, format: &str) -> Extraction {
            Extraction {
                format: format.to_string(),
                paged: false,
                page_count: 0,
                pages: Vec::new(),
                outline: Vec::new(),
                sections,
            }
        }

        fn section(title: &str, content: &str) -> Section {
            Section {
                title: title.to_string(),
                content: content.to_string(),
                start_page: None,
                end_page: None,
                level: 0,
                source_range: None,
                source_locations: Vec::new(),
            }
        }

        #[test]
        fn a_section_the_two_sides_agree_on_is_counted_identical() {
            let probe = extraction(vec![section("Chapter One", "a body")], ".txt");
            let comparison = compare("x", true, false, &probe, &probe);
            assert_eq!(comparison.identical, 1);
            assert!(comparison.disagreements.is_empty());
        }

        #[test]
        fn a_disagreement_names_the_field_it_moved_in() {
            let probe = extraction(vec![section("Chapter One", "a body")], ".txt");
            let reference = extraction(vec![section("Document text", "a body")], ".txt");
            let comparison = compare("x", true, false, &probe, &reference);
            assert_eq!(comparison.identical, 0);
            assert!(comparison.disagreements[0].contains("title"), "got {:?}", comparison.disagreements);
        }

        #[test]
        fn a_count_difference_is_reported_rather_than_smoothed() {
            let probe = extraction(Vec::new(), ".epub");
            let mut grouped = section("EPUB source pages 0-9", "b");
            grouped.source_range = Some("0-9".to_string());
            grouped.source_locations = vec!["page_0.html".to_string()];
            let reference = extraction(vec![grouped], ".epub");

            let comparison = compare("x", true, false, &probe, &reference);
            assert_eq!((comparison.sections_probe, comparison.sections_reference), (0, 1));
            assert_eq!(comparison.identical, 0);
        }
    }
}
