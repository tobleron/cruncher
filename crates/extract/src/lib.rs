//! The extraction contract (task 00244, Phase 1).
//!
//! `_python_scripts/extract_service.py` answers one schema-versioned JSON document per
//! invocation; these are the types that document. The `extraction` block is the
//! Phase 0 capture's own shape — the keys `tests/fixtures/oracle/<entry>/extraction.json`
//! carries — so the Rust port is diffed against the frozen bytes and not against
//! a re-description of them.
//!
//! Two shapes in the frozen data are not the obvious ones and are handled here
//! rather than left to the reader:
//!
//! - an outline entry is a three-element **array** `[level, title, page]`, not an
//!   object, so [`OutlineEntry`] decodes from a sequence and encodes back to one;
//! - `source_locations` is a list of **file names** (`"page_0.html"`), and
//!   `start_page` / `end_page` are `null` on a sectioned source — both are
//!   optional in the wire type because the paged path may fill them later.

pub mod client;
/// The Rust PDF engine (task 00249): Pdfium behind the same contract the Python service
/// answers, reachable side by side so the parity job can run both over one book.
pub mod engine;
pub mod error;
pub mod interpreter;
/// **The scan with a text layer laid over it** (task `00347`, carried by `00361`, step 1): the reader's own
/// pages, given a layer they can be searched in — not the published edition, which is laid out from the
/// canonical AsciiDoc (`00295`, `00305`).
pub mod repaired;

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde::de::SeqAccess;

/// The schema version the service answers with.
///
/// **4 (task `00336`, leg A)**: `pages[].spans` — the page's characters as runs per line, carrying the
/// size, the weight, the slant and whether a run sits raised or lowered. Additive: every field a version-3
/// document carries is unchanged, and the field is `#[serde(default)]`, so a version-3 document reads as
/// pages with no spans.
///
/// **3 (Phase 7)**: a sibling `map` block — the `map.yaml` facts only the PDF engine can
/// supply (page numbering, extraction quality, structure detection, warnings) — so a
/// Rust-written entry carries the same map a Python one did. The `extraction` block is
/// unchanged.
///
/// **2 (Phase 3)**: `pages[].text` is the text the pipeline chunks — drop caps
/// restored from the page's word geometry, OCR text substituted where the quality pass
/// found images with no text — and `pages[].ocr` says which pages came from tesseract.
/// Version 1 recorded `page.get_text("text")`, which is not what the chunker consumes.
pub const SCHEMA_VERSION: u32 = 4;

/// The oldest version still readable. **2** carries no `map` block, which
/// [`Document::Ok::map`] reads as an empty object; every `tests/fixtures/oracle/*/extraction.json`
/// is one, and the Phase 0 parity tests still read them.
pub const MIN_SCHEMA_VERSION: u32 = 2;

/// Whether a document's version is one this crate can read.
pub fn accepts_schema(version: u32) -> bool {
    (MIN_SCHEMA_VERSION..=SCHEMA_VERSION).contains(&version)
}

/// A page carrying fewer than this many characters is **blank enough to end a fallback group
/// before it**: the text runs out, so the next group starts fresh rather than absorbing an empty
/// page. Defined once here because two legs break groups on it — `engine::map::fallback_groups`,
/// which decides `page_groups` and feeds the printed-contents cross-check, and `crates/chunk`'s
/// `page_groups`, which produces the published ranges — and two definitions of one boundary drift
/// the first time one is changed. `crates/chunk` re-exports it (`structure::BLANK_PAGE_CHARS`).
///
/// Measured over the stress library it is rare: **2 near-blank pages across 121** on the three
/// books with no outline, so the character target remains the definition of the leg on every book
/// measured (`00278` step 1).
pub const BLANK_PAGE_CHARS: usize = 40;

/// What the document says about the file it was asked about.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceRecord {
    pub path: String,
    pub name: String,
    pub format: String,
    /// Absent on an error document, where no checksum was reached.
    #[serde(default)]
    pub sha256: Option<String>,
}

/// One page of extracted text. `n` is the physical page number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageText {
    pub n: u32,
    /// The page's text as the pipeline yields it, so a chunk built from it is the
    /// chunk the pipeline built.
    pub text: String,
    /// Whether this page's text came from OCR rather than the PDF's own text layer.
    /// Absent on a version-1 document, which never marked it.
    #[serde(default)]
    pub ocr: bool,
    /// Direct image objects on the page, which is what tells a page of figures from a page of
    /// text (`00264`'s routing and `00261`'s estimate both read it). Absent on a version-1
    /// and version-2 document, where an empty object is the honest reading: none was supplied.
    #[serde(default)]
    pub images: usize,
    /// The **printed folio** the page carries, read off the page's own footer
    /// (`engine::folios`, task `00288`) — the second page number the reader asked a chunk to carry,
    /// beside this one's physical number.
    ///
    /// Not the same thing as the document's page-label tree, which is `FPDF_GetPageLabel` and is
    /// measured **empty on *Science of Everyday Things***: `label:` appears 0 times in that book's
    /// `map.yaml`. So the folio is derived from the text and travels on its own field. Absent on a
    /// version-1 and version-2 document, and on every page that prints none — measured **330 of 365**
    /// on the reference book, **4 of them in romans**, against a drift of **−6 to +7** that no
    /// constant stands in for.
    #[serde(default)]
    pub folio: Option<String>,
    /// The page's **paragraph fragments** (`engine::indents`, task `00288`): the leading characters
    /// of every line set in beside the page's modal margin, which is the only place a paragraph
    /// boundary survives — the page text carries no indentation, measured at **0** blank lines
    /// across 91 lines of page 36.
    ///
    /// Fragments and not offsets, because a fragment splits a justified line mid-word (`the clos` /
    /// `er`) and must be *located* in the page text rather than used as text. Empty on a page with
    /// no text layer, which is the honest reading: a scan has no indentation to recover. Absent on a
    /// version-1 and version-2 document, and on every source the text readers produce.
    #[serde(default)]
    pub indents: Vec<String>,
    /// The page's lines read **column by column** (`engine::columns`, task `00321`).
    ///
    /// `FPDFText_GetBoundedText` returns a page's text in the order the stream prints it, and a
    /// two-column page prints both columns interleaved by baseline — so the glossary column's closing
    /// sentence arrives *after* the body column's opening line and the page seam joins the wrong ends.
    /// Measured on *Science of Everyday Things*, page 38 carries **36** lines at x **178** and **34** at x
    /// **367**, page 39 **46** at **67** and **33** at **280**, and page 39 opens `the rocket, but the
    /// rocket moves…` because page 38's body column ran on under a glossary.
    ///
    /// **Empty where the page is one column**, which is the honest reading: a page with no second edge has
    /// no order to recover, and `crates/chunk` reads [`PageText::text`] instead. Absent on a version-1,
    /// version-2 and version-3 document written before this field, and on every source the text readers
    /// produce.
    #[serde(default)]
    pub columns: Vec<Vec<String>>,
    /// **Whether [`PageText::columns`] was read off a shared baseline and not off a repeated edge**
    /// (`engine::columns`, task `00384`).
    ///
    /// The two readings answer different pages and the cut reads them differently, so which one answered travels
    /// beside them: a page whose edges repeat is a prose page and keeps the order it prints, while a page where no
    /// edge carries a quarter of the lines and two lines share one baseline is the page the cut turns down.
    /// Measured over the four books those pages are **54 of 605** — poetry **1**, physics **19**, Icke **7**, the
    /// encyclopedia's first hundred **27**.
    ///
    /// `false` where the page is one column and on every source the text readers produce. Absent on a document
    /// written before this field.
    #[serde(default)]
    pub baseline_columns: bool,
    /// The page's **regions**, read from its picture by the layout model (`engine::layout`, task `00322`).
    ///
    /// What the page is *made of*, by position — `doc_title`, `paragraph_title`, `header`, `footer`,
    /// `figure_title`, `table_title`, `aside_text` — and the fact [`PageText::text`] does not carry. The
    /// measured case is page 9 of *Science of Everyday Things*, where the text layer fuses
    /// `Frame of Reference` with the `FRAME OF REFERENCE` printed under it and `crates/chunk` merges both
    /// into one heading, swallowing the page's first sentence; the model answers **one** region at
    /// y 82–103 holding both lines, with the prose beneath it as a region of its own.
    ///
    /// The boxes are in the **same point space** as `LineFacts.x` and `LineFacts.y`, measured at scale 1.0,
    /// and the regions arrive **in the reading order the model decodes** — measured **365 of 365** pages of
    /// the reference book, 5 956 regions across them.
    ///
    /// Empty where the leg did not run: `DATA_CRUNCHER_LAYOUT=off`, or a machine with no weights in
    /// `portable_tools/models/`. Absent on a version-1, version-2 and version-3 document written before this
    /// field, and
    /// on every source the text readers produce.
    #[serde(default)]
    pub regions: Vec<crate::engine::layout::Region>,
    /// The **left edge of every span line** in points (`00319`) — what a column crossing
    /// is decided by, carried beside `columns` because the two are different readings of
    /// the page. Absent on a document written before this field, and on every source the
    /// text readers produce.
    #[serde(default)]
    pub edges: Vec<f64>,
    /// The page's characters as **runs per line**, each carrying the size it is set at, whether it is bold
    /// or italic, and whether the run sits **raised or lowered** against its own line
    /// (`engine::style`, task `00336`, leg A).
    ///
    /// The fact the text layer does not carry, and the reason **bold reads 0** and **italic reads 0** in
    /// every artefact today (`grep -rn "italic" crates/ ui/src/` → **0 matches**): the raised position of a
    /// power of ten exists only as a size and a baseline, with **0** super/subscript glyphs in the source
    /// text, so `6.67 × 10⁻¹¹` arrives as `6.67 • 10-11` — **211** of them, over **48** unit exponents and
    /// **14** subscripts on the reference book.
    ///
    /// **Beside the line and not through it.** `crates/chunk` records that reading the span lines for
    /// *assembly* took `paragraph-ends-on-a-word` **72 → 165** — worse — so the assembly keeps reading
    /// [`PageText::text`], [`PageText::columns`] and [`PageText::indents`] exactly as it does, and this is a
    /// second reading of the same page.
    ///
    /// Empty where the band count is not the bounded text's own line count, and on a page with no text
    /// layer — a scan has no typography to recover. Absent on a version-1, version-2 and version-3 document
    /// written before this field, and on every source the text readers produce.
    #[serde(default)]
    pub spans: Vec<Vec<crate::engine::style::Span>>,
}

/// One table-of-contents entry, carried on the wire as `[level, title, page]`.
/// Both directions are written by hand so the array shape survives a round trip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineEntry {
    pub level: i32,
    pub title: String,
    pub page: i32,
}

impl Serialize for OutlineEntry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut sequence = serializer.serialize_seq(Some(3))?;
        sequence.serialize_element(&self.level)?;
        sequence.serialize_element(&self.title)?;
        sequence.serialize_element(&self.page)?;
        sequence.end()
    }
}

impl<'de> Deserialize<'de> for OutlineEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(OutlineVisitor)
    }
}

struct OutlineVisitor;

impl<'de> serde::de::Visitor<'de> for OutlineVisitor {
    type Value = OutlineEntry;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an outline entry [level, title, page]")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let level = seq
            .next_element::<i32>()
            .and_then(|value| value.ok_or_else(|| serde::de::Error::missing_field("level")))?;
        let title = seq
            .next_element::<String>()
            .and_then(|value| value.ok_or_else(|| serde::de::Error::missing_field("title")))?;
        let page = seq
            .next_element::<i32>()
            .and_then(|value| value.ok_or_else(|| serde::de::Error::missing_field("page")))?;
        Ok(OutlineEntry { level, title, page })
    }
}

/// One logical section of a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub title: String,
    pub content: String,
    /// `null` on a sectioned source (EPUB, DOCX), where pages are not physical.
    pub start_page: Option<i32>,
    pub end_page: Option<i32>,
    pub level: i32,
    /// A source range such as `"0-5"`, or `null` where the source has none.
    pub source_range: Option<String>,
    /// The source files or pages the section covers. A source with no per-file structure —
    /// a plain text file, or a DOCX — carries neither this nor `source_range`, so both are
    /// optional on the wire (measured: `data/input/*.txt` answers with `title`, `content`,
    /// `start_page`, `end_page`, `level` and nothing else).
    #[serde(default)]
    pub source_locations: Vec<String>,
}

/// The extraction itself: what Phase 1 has to reproduce exactly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Extraction {
    pub format: String,
    pub paged: bool,
    pub page_count: u32,
    pub pages: Vec<PageText>,
    pub outline: Vec<OutlineEntry>,
    pub sections: Vec<Section>,
}

/// **The share of a document's letters that may sit in another script before the document stops
/// being what it is written in** (`00361`, the reader's criterion: *a minority of foreign words never
/// decides the language*). One letter in twenty is the bar, and it is a **share** and not a count: an
/// English book carrying one Arabic plate does not move it, while a book written in Arabic moves it
/// on every page.
pub const NON_LATIN_SHARE: f64 = 0.05;

/// **What the whole document's letters say about its language** (`00361`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Written in a Latin language. On this tree that language is English: the dictionary the
    /// spelling leg reads (`data/dictionary`) and the OCR pack the reading leg route selects.
    Latin,
    /// Written in a script the English packs cannot read, which is the pair the reader excludes.
    Other,
    /// No letters at all — a document of plates, or one whose pages came back empty.
    Unread,
}

/// **The document's own language, measured over every page and not over one** (`00361`).
///
/// The reader's rule is that the language is detected **over the whole document**, so the measure is the
/// share of all the document's letters that sit in a script the `eng` OCR packs cannot read
/// (`engine::route::non_latin` counts the same blocks: Hebrew, Arabic, Cyrillic, Greek and CJK). Counting
/// characters and not words is that function's own reason — a page of Arabic type has few word-shaped
/// runs and many characters — and the same holds over a whole book.
///
/// **Nothing is named beyond the script.** A Latin document is not thereby English on evidence of its own
/// words; the naming is the tree's, recorded here so a reader can see what the entry's `language` rests on.
#[must_use]
pub fn language_of(pages: &[PageText]) -> Language {
    let (letters, other) = pages.iter().fold((0usize, 0usize), |(letters, other), page| {
        let counts = page.text.chars().fold((0usize, 0usize), |(letters, other), character| {
            if engine::route::in_non_latin_block(character) {
                (letters, other + 1)
            } else if character.is_alphabetic() {
                (letters + 1, other)
            } else {
                (letters, other)
            }
        });
        (letters + counts.0, other + counts.1)
    });

    match (letters, other) {
        // Nothing at all: no letters and no foreign letters, which is a book of plates or an empty one.
        (0, 0) => Language::Unread,
        // The share is over **every** letter, foreign ones included, so a book with no Latin letters at
        // all is read as the script it is written in rather than as an unread one.
        (_, other) if (other as f64 / (letters + other) as f64) >= NON_LATIN_SHARE => Language::Other,
        _ => Language::Latin,
    }
}

/// The document the service answers with. Tagged on `status`, so an `ok` answer
/// and an `error` answer are one type and neither is guessed at.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Document {
    Ok {
        schema_version: u32,
        source: SourceRecord,
        extraction: Extraction,
        /// The `map.yaml` facts the PDF engine supplies (version 3). Absent on a version-2
        /// document, where an empty object is the honest reading: no facts were supplied.
        #[serde(default)]
        map: serde_json::Map<String, serde_json::Value>,
    },
    Error {
        schema_version: u32,
        stage: String,
        error: String,
        source: SourceRecord,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROZEN: &str = r#"{
        "schema_version": 2,
        "status": "ok",
        "source": {"path": "/tmp/book.pdf", "name": "book.pdf", "format": ".pdf",
                   "sha256": "7e80ef8e884c030afb3d1ad6b337adb6ebc40e7dbae7939c85b729469eeb833a"},
        "extraction": {
            "format": ".pdf", "paged": true, "page_count": 2,
            "pages": [{"n": 1, "text": "Chapter One", "ocr": false},
                      {"n": 2, "text": "The river charter.", "ocr": true}],
            "outline": [[1, "Chapter One", 0], [2, "The river charter", 1]],
            "sections": [{"title": "EPUB source pages 0-5", "content": "body",
                          "start_page": null, "end_page": null, "level": 0,
                          "source_range": "0-5", "source_locations": ["page_0.html"]}]
        }
    }"#;

    #[test]
    fn a_frozen_document_parses_into_the_contract() {
        let document: Document = serde_json::from_str(FROZEN).expect("the frozen shape parses");
        let Document::Ok { schema_version, extraction, source, map } = &document else {
            panic!("expected an ok document, got {document:?}");
        };
        // The frozen capture is a version-2 document: readable, and with no map facts.
        assert!(accepts_schema(*schema_version), "{}", schema_version);
        assert_eq!(map.len(), 0, "a version-2 document supplies no map facts");
        assert_eq!(source.sha256.as_deref(), Some("7e80ef8e884c030afb3d1ad6b337adb6ebc40e7dbae7939c85b729469eeb833a"));
        assert!(extraction.paged);
        assert_eq!(extraction.page_count, 2);
        assert_eq!(extraction.pages[1].text, "The river charter.");
        assert!(extraction.pages[1].ocr, "the page is marked as OCR-derived");
        assert!(!extraction.pages[0].ocr);
    }

    /// A plain-text source: no per-file structure, so neither `source_range` nor
    /// `source_locations` is on the wire. Measured against `_python_scripts/extract_service.py` run
    /// over a `.txt` file, which is what made the fields optional.
    const TEXT_SECTION: &str = r#"{
        "schema_version": 4, "status": "ok",
        "source": {"path": "/tmp/charter.txt", "name": "charter.txt", "format": ".txt", "sha256": "cd"},
        "extraction": {"format": ".txt", "paged": false, "page_count": 0, "pages": [], "outline": [],
                       "sections": [{"title": "Chapter One", "content": "The river charter.",
                                     "start_page": null, "end_page": null, "level": 0}]}
    }"#;

    #[test]
    fn a_section_without_source_files_still_reads() {
        let document: Document = serde_json::from_str(TEXT_SECTION).expect("the text shape parses");
        let Document::Ok { extraction, .. } = &document else { panic!("expected ok") };
        assert!(!extraction.paged);
        let section = &extraction.sections[0];
        assert_eq!(section.title, "Chapter One");
        assert_eq!(section.source_range, None);
        assert!(section.source_locations.is_empty());
        assert_eq!(section.level, 0);
    }

    /// The shape the service answers with (task `00336`, leg A): the same extraction and the `map.yaml`
    /// blocks only the PDF engine can supply, plus `pages[].spans` — the page's own typography, a run per
    /// line, whose raised mark is read off the size and the baseline. No comments inside: the fixture is
    /// parsed as JSON and JSON has none.
    const CURRENT: &str = r#"{
        "schema_version": 4, "status": "ok",
        "source": {"path": "/tmp/book.pdf", "name": "book.pdf", "format": ".pdf", "sha256": "ab"},
        "extraction": {"format": ".pdf", "paged": true, "page_count": 1,
                       "pages": [{"n": 1, "text": "Chapter One", "ocr": false, "spans": [[{"text": "Chapter One", "size": 14.0, "bold": false, "italic": false, "raised": "normal"}]]}],
                       "outline": [[1, "Chapter One", 0]], "sections": []},
        "map": {"processed_at": "2026-12-14T05:17:57.969391", "total_pages": 476,
                "total_pdf_pages": 476, "page_numbering": {"content_start_pdf_page": 13},
                "warnings": ["Printed contents lists an index, but no index section was detected."]}
    }"#;

    #[test]
    fn a_current_document_carries_the_map_facts_beside_the_extraction() {
        let document: Document = serde_json::from_str(CURRENT).expect("the current shape parses");
        let Document::Ok { schema_version, extraction, map, .. } = &document else {
            panic!("expected an ok document, got {document:?}");
        };
        assert_eq!(*schema_version, SCHEMA_VERSION);
        assert_eq!(extraction.page_count, 1);
        // The spans travel, and the raised mark is read as one of the three.
        let spans = &extraction.pages[0].spans;
        assert!(!spans.is_empty(), "the page carries its runs");
        assert_eq!(spans[0][0].raised, crate::engine::style::Raised::Normal);
        // The facts come through as data, in the shape the writer merges.
        assert_eq!(map["total_pages"], serde_json::json!(476));
        assert_eq!(map["page_numbering"]["content_start_pdf_page"], serde_json::json!(13));
        assert_eq!(map["warnings"].as_array().map(Vec::len), Some(1));
        assert!(accepts_schema(2) && accepts_schema(3) && accepts_schema(4) && !accepts_schema(5));
    }

    #[test]
    fn an_outline_entry_is_a_three_element_array_on_the_wire() {
        let document: Document = serde_json::from_str(FROZEN).expect("parses");
        let Document::Ok { extraction, .. } = &document else { panic!("expected ok") };
        assert_eq!(extraction.outline[0],
                   OutlineEntry { level: 1, title: "Chapter One".to_string(), page: 0 });
        // Round-trips back to the array shape, not to an object.
        let back = serde_json::to_value(&extraction.outline[0]).expect("encodes");
        assert_eq!(back, serde_json::json!([1, "Chapter One", 0]));
    }

    #[test]
    fn a_sectioned_source_carries_null_pages_and_named_locations() {
        let document: Document = serde_json::from_str(FROZEN).expect("parses");
        let Document::Ok { extraction, .. } = &document else { panic!("expected ok") };
        let section = &extraction.sections[0];
        assert_eq!(section.start_page, None);
        assert_eq!(section.source_range.as_deref(), Some("0-5"));
        assert_eq!(section.source_locations, vec!["page_0.html".to_string()]);
    }

    #[test]
    fn an_error_document_is_the_same_type_as_an_ok_one() {
        let raw = r#"{"schema_version": 2, "status": "error", "stage": "checksum",
                      "error": "OSError: no such file", "source": {"path": "/tmp/x.pdf",
                      "name": "x.pdf", "format": ".pdf"}}"#;
        let document: Document = serde_json::from_str(raw).expect("an error document parses");
        let Document::Error { stage, error, source, .. } = &document else { panic!("expected error") };
        assert_eq!(stage, "checksum");
        assert!(error.contains("no such file"));
        assert_eq!(source.sha256, None);
    }

    #[test]
    fn a_truncated_outline_entry_is_a_named_failure_not_a_panic() {
        let raw = r#"{"schema_version": 2, "status": "ok",
                      "source": {"path": "/t", "name": "t", "format": ".pdf"},
                      "extraction": {"format": ".pdf", "paged": true, "page_count": 0,
                      "pages": [], "outline": [[1, "only a title"]], "sections": []}}"#;
        let result: Result<Document, _> = serde_json::from_str(raw);
        assert!(result.is_err(), "a two-element outline entry must not decode");
    }

    /// An extraction built from page text only, the way the wire carries it, so the language tests
    /// read the same fields the pipeline reads.
    fn extraction_with(pages: &[&str]) -> Extraction {
        let body: Vec<String> = pages
            .iter()
            .enumerate()
            .map(|(index, text)| format!(r#"{{"n": {}, "text": "{}"}}"#, index + 1, text))
            .collect();
        let wire = format!(
            r#"{{"format": ".pdf", "paged": true, "page_count": {}, "pages": [{}], "outline": [], "sections": []}}"#,
            pages.len(),
            body.join(",")
        );
        serde_json::from_str::<Extraction>(&wire).expect("the extraction shape parses")
    }

    #[test]
    fn a_minority_of_foreign_letters_never_decides_the_language() {
        // The reader's criterion, `00361`: a foreign word inside an English book is a minority and
        // does not move the language. Measured over a page-sized sample — **three** pages of prose and
        // one Arabic phrase, which is **27** letters against **2 247** — the share is **1.2 %** and the
        // book stays what it is written in.
        let prose = "The river charter, printed in London. ".repeat(20);
        let pages = [prose.as_str(), prose.as_str(), "التفسير الميسر", prose.as_str()];
        assert_eq!(language_of(&extraction_with(&pages).pages), Language::Latin);
    }

    #[test]
    fn a_book_written_in_another_script_is_not_named_as_english() {
        let pages = ["التفسير الميسر", "والحمد لله رب العالمين", "科学的探求"];
        assert_eq!(language_of(&extraction_with(&pages).pages), Language::Other);
    }

    #[test]
    fn a_document_with_no_letters_names_no_language() {
        // Plates only, and the empty book: neither carries letters to read a language off.
        assert_eq!(language_of(&extraction_with(&[]).pages), Language::Unread);
        assert_eq!(language_of(&extraction_with(&["— 4 —", "12"]).pages), Language::Unread);
    }
}