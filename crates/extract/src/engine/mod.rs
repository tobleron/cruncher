//! The Rust PDF engine (task 00249) — the stage `_python_scripts/extract_service.py` ran.
//!
//! Pdfium through `pdfium-render` 0.9.7, MIT/Apache, which is the licence the move is for
//! (`README.md` → Limits records PyMuPDF's AGPL). The engine answers the same schema-3
//! document the service does, so the client can run either and the parity job can compare
//! them over one book; nothing downstream moves.
//!
//! One concern per module:
//!
//! - [`native`] binds the library, once per process, from `DATA_CRUNCHER_PDFIUM`;
//! - [`read`] takes one pass over the pages into [`read::Evidence`];
//! - [`text`] normalises a page's bytes to the shape the reference emits;
//! - [`outline`] turns bookmarks into the contract's `[level, title, page]` entries;
//! - [`structure`] validates those bookmarks and detects the starts the outline misses;
//! - [`map`] turns page ranges and the quality pass into the `map` block;
//! - [`dropcaps`] puts a paragraph initial back where the page's geometry proves one;
//! - [`ocr`] renders the thin pages and substitutes what Tesseract reads back;
//! - [`folios`] reads the number a page prints in its own footer, the second page number a chunk
//!   carries;
//! - [`indents`] reads the lines set in beside the page's margin, which is the only place a paragraph
//!   boundary survives;
//! - [`sources`] reads the non-PDF formats — DOCX, EPUB, HTML, plain text — with no library;
//! - [`style`] reads what every character is **set in** — size, weight, slant, and whether a run sits
//!   raised or lowered — which is the fact the text layer does not carry (task `00336`, leg A).
//!
//! [`folios`] and [`indents`] both run **after** the read and after OCR, through [`derive_pages`],
//! because neither can be read per page: one needs the whole book's repeated lines and the other the
//! page's own geometry.
//!
//! Both legs run in the reference's order: the drop cap is restored on the page's own text
//! **before** OCR reads it, so the substitution rule compares against the restored text. The
//! words the geometry needs are rebuilt from Pdfium's characters rather than PyMuPDF's word
//! boxes, which is a difference the parity job measures rather than hides.

pub mod agreement;
pub mod columns;
pub mod confidence;
pub mod locate;
pub mod crops;
pub mod dropcaps;
pub mod figures;
pub mod folios;
pub mod indents;
pub mod layer;
pub mod layout;
pub mod map;
pub mod native;
pub mod ocr;
pub mod outline;
pub mod pictures;
pub mod plates;
pub mod read;
pub mod route;
pub mod sharpen;
pub mod sources;
pub mod structure;
pub mod style;
pub mod text;
pub mod tiles;
pub mod upscale;

use std::path::Path;

use pdfium_render::prelude::{PdfBookmark, PdfBookmarks, PdfDocument, Pdfium};

use crate::engine::sources::SourceExtraction;
use crate::error::ExtractError;
use crate::{Document, Extraction, OutlineEntry, PageText, SourceRecord, SCHEMA_VERSION};
use outline::{from_bookmarks, BookmarkRecord};

/// How deep a bookmark tree is walked. Pdfium does not bound the nesting, and a hostile
/// file could nest past the stack; past this depth a bookmark is still emitted, at this
/// level, so a deep tree degrades rather than crashing.
const MAX_DEPTH: i32 = 32;

/// Whether this engine reads the source. Pdfium reads PDFs; the other formats the service
/// handled (DOCX, TXT, HTML, EPUB) are pure text readers and stay with it.
pub fn handles(source: &Path) -> bool {
    source
        .extension()
        .map(|extension| extension.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false)
}

/// The extraction block the engine reads off a PDF, on the environment's OCR policy.
pub fn extract(source: &Path) -> Result<Extraction, ExtractError> {
    extract_with(source, None)
}

/// [`extract`] with the caller's own OCR request — `Some(true)` forces it, `Some(false)`
/// disables it, `None` is auto (the reference's `_ocr_policy`).
pub fn extract_with(source: &Path, ocr: Option<bool>) -> Result<Extraction, ExtractError> {
    let read = read_source(source, ocr)?;
    Ok(Extraction {
        format: format_of(source),
        paged: true,
        page_count: read.total_pages,
        pages: page_texts(&read.evidence.pages),
        outline: read.structure.outline,
        sections: Vec::new(),
    })
}

/// The whole document the engine answers with: the extraction, the source record, and the
/// `map` block built from the same read (see [`map`]).
///
/// Two shapes reach here: a PDF, which has physical pages and carries the whole set of map
/// facts, and the text formats, which have sections and carry the non-paged block
/// ([`map::source_block`]).
pub fn document(source: &Path) -> Result<Document, ExtractError> {
    document_with(source, None)
}

/// [`document`] with the caller's own OCR request, as [`extract_with`] takes it.
pub fn document_with(source: &Path, ocr: Option<bool>) -> Result<Document, ExtractError> {
    if !source.is_file() {
        return Err(ExtractError::Source { path: source.to_path_buf() });
    }
    let checksum = checksum_of(source)?;

    if sources::handles(source) {
        return Ok(source_document(source, &checksum));
    }

    let read = read_source(source, ocr)?;

    let extraction = Extraction {
        format: format_of(source),
        paged: true,
        page_count: read.total_pages,
        pages: page_texts(&read.evidence.pages),
        outline: read.structure.outline.clone(),
        sections: Vec::new(),
    };

    Ok(Document::Ok {
        schema_version: SCHEMA_VERSION,
        source: source_record(source, &checksum),
        extraction,
        map: map_of(&read),
    })
}

/// The **Read phase** over one source (`00274`, step 5): the named pages rendered and read, and
/// nothing else.
///
/// [`document_with`] runs the whole engine — read, drop caps, OCR over every thin page, structure —
/// and answers once, so a phase cannot take a part of it. This is the same read narrowed to the pages
/// a plan named, which is what makes the OCR leg resumable: a re-run passes the pages the carried job
/// state has left, and the ones already read are not rendered again
/// (`crates/phases/src/state.rs`).
///
/// The drop cap is restored first, on the page's own text, in the order [`read_source`] puts it, so
/// the substitution rule compares against the same text a whole-engine run compares against.
pub fn ocr_pages(source: &Path, wanted: &[u32], policy: &::ocr::Policy) -> Result<Vec<PageText>, ExtractError> {
    geometry(source, wanted, policy).map(|read| read.pages)
}

/// **The pages and the lines of one read, over the pages named** (task `00398`, step 3).
///
/// **Two readings of the same pages, and they arrive together because the crop needs both.** A region is the
/// layout model's box in points from the top-left ([`layout::Region`]) and the element's own line is a
/// [`structure::typography::LineFacts`] at the same measure, so a box tightened to one line compares the two
/// directly — [`chunk::crops::for_element`] takes both and converts nothing. Reading them in two passes would mean
/// two loads of the same file and two reads of the same text, which is the cost [`ocr_pages`] exists to avoid.
///
/// **The read is the whole document and the filter is the page list**, as [`ocr_pages`] makes it: the legs run
/// over every page and the named ones are selected out, because a derivation that reads the page's neighbours
/// cannot see a narrowed book.
///
/// **An empty request is the document's own rule**, and the difference is measured rather than assumed:
/// `ocr::apply` decides document-wide from the quality pass and recognises the thin pages, while `ocr::apply_to`
/// recognises **every** page the request names — **11½ minutes** against **94 s** on the reference book's 365 pages,
/// which is why a whole-book reading names no pages and a narrowed one does.
///
/// **[`PageLines::page`] is 0-based and [`PageText::n`] is 1-based**, and the two meet here and nowhere else — a
/// caller pairing them subtracts one and says so.
#[derive(Debug, Clone)]
pub struct PageGeometry {
    /// The pages the pipeline reads, 1-based, in the order the document carries them.
    pub pages: Vec<PageText>,
    /// Every page's lines with their typography, indexed by [`PageLines::page`], **0-based**.
    pub lines: Vec<structure::typography::PageLines>,
}

pub fn geometry(source: &Path, wanted: &[u32], policy: &::ocr::Policy) -> Result<PageGeometry, ExtractError> {
    if !source.is_file() {
        return Err(ExtractError::Source { path: source.to_path_buf() });
    }
    let pdfium = native::pdfium()?;
    let document = load(pdfium, source)?;
    // **One document is read one way** (`00383`): [`read::read`] resolves the page's break byte against the word
    // list, so this narrowed read carries the page's own words and not a second reading of them.
    let mut evidence = read::read(&document)?;

    let mut restored_drop_caps: Vec<serde_json::Value> = Vec::new();
    dropcaps::apply(&document, &mut evidence.pages, &mut restored_drop_caps)?;

    // **Naming pages narrows the OCR leg to them**, which is what makes it resumable (`crates/phases/src/state.rs`),
    // and naming none leaves the document's own rule to decide which pages are thin.
    if wanted.is_empty() {
        ocr::apply(&document, &mut evidence.pages, policy)?;
    } else {
        ocr::apply_to(&document, &mut evidence.pages, wanted, policy)?;
    }

    // The same leg, in the same order, so a narrowed read carries the regions a whole-engine read does.
    layout::apply(&document, &mut evidence.pages)?;
    derive_pages(&mut evidence);

    let read_pages = page_texts(&evidence.pages);
    let total = evidence.pages.len() as u32;
    let held: Vec<u32> = if wanted.is_empty() {
        (1..=total).collect()
    } else {
        wanted.to_vec()
    };

    Ok(PageGeometry {
        pages: read_pages.into_iter().filter(|page| held.contains(&page.n)).collect(),
        lines: evidence.lines.into_iter().filter(|page| held.contains(&(page.page as u32 + 1))).collect(),
    })
}

/// The non-PDF document: the sections the readers produce and the non-paged map block.
fn source_document(source: &Path, checksum: &str) -> Document {
    match sources::extract(source) {
        Ok(answer) => {
            let processed_at = timestamp();
            let SourceExtraction { extraction, epub_page_groups } = answer;
            Document::Ok {
                schema_version: SCHEMA_VERSION,
                source: source_record(source, checksum),
                map: map::source_block(&map::SourceRequest {
                    processed_at: &processed_at,
                    total_pages: extraction.page_count,
                    sections: &extraction.sections,
                    epub_page_groups,
                    target_characters: epub_group_target(),
                }),
                extraction,
            }
        }
        Err(failure) => Document::Error {
            schema_version: SCHEMA_VERSION,
            stage: "extraction".to_string(),
            error: failure.to_string(),
            source: source_record(source, checksum),
        },
    }
}

/// `DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS`, the same number the block reports as its target.
fn epub_group_target() -> usize {
    std::env::var("DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS")
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(8000)
}

/// One read of a document: the pages, the structure legs over them, the page count, and the
/// pages that received OCR text.
struct Read {
    evidence: read::Evidence,
    structure: Structure,
    total_pages: u32,
    /// 1-based physical pages whose text came from Tesseract, sorted.
    ocr_pages: Vec<u32>,
    /// The pages a drop capital was restored on, one record per page.
    restored_drop_caps: Vec<serde_json::Value>,
}

/// The structure legs, run once — the same sequence `process_document` runs for steps 4 and 5:
/// validate the embedded bookmarks, detect the starts they miss, merge, then take page ranges.
fn read_source(source: &Path, ocr: Option<bool>) -> Result<Read, ExtractError> {
    let pdfium = native::pdfium()?;
    let document = load(pdfium, source)?;
    // **The page's break byte is resolved against the word list** (`00383`), and an unset
    // `DATA_CRUNCHER_WORDLIST` gives the empty set, which is the reading the pipeline has always taken.
    let mut evidence = read::read_with(&document, &text::word_list())?;
    let total_pages = document.pages().len().max(0) as u32;
    let embedded = read_outline(&document);

    // The drop cap first, on the page's own text — `_read_pdf_page_text` (line 995) restores it
    // before OCR, so the substitution rule compares against the restored text.
    let mut restored_drop_caps: Vec<serde_json::Value> = Vec::new();
    dropcaps::apply(&document, &mut evidence.pages, &mut restored_drop_caps)?;

    // OCR runs over the pages before the structure legs, because the structure is read off the
    // text: a page whose text arrives from Tesseract is a page whose heading detection sees
    // different characters. `ocr::apply` decides document-wide from the quality pass.
    let ocr_pages = ocr::apply(&document, &mut evidence.pages, &::ocr::Policy::from_environment(ocr))?;

    // **The page's regions, over its pixels** (task `00322`), after OCR and before the derivations that
    // read the text layer. The order does not change what the model sees — it renders the page itself —
    // but it keeps one sequence for every derivation, and a forced run (`DATA_CRUNCHER_LAYOUT=on`) fails
    // here rather than halfway through the chunk leg.
    layout::apply(&document, &mut evidence.pages)?;

    // The printed folio and the paragraph fragments, after OCR: a page whose text arrives from OCR has
    // no text-layer geometry, so the order decides whether a page reports fragments at all.
    derive_pages(&mut evidence);

    // The structure legs borrow the pages, so they run before `evidence` is moved into `Read`.
    let structure = structure_of(&evidence, &embedded, total_pages);

    Ok(Read { evidence, structure, total_pages, ocr_pages, restored_drop_caps })
}

/// What the outline legs produced: the outline the wire carries and everything the map needs.
struct Structure {
    /// The merged outline, 0-based: the validated bookmarks first, then the detected starts.
    outline: Vec<OutlineEntry>,
    /// The bookmarks that survived the destination check, which is what the reference's
    /// `_has_embedded_outline` is taken from.
    embedded: Vec<OutlineEntry>,
    validation: structure::Validation,
    /// The page ranges, 1-based, from the outline leg or the fallback leg.
    entries: Vec<map::MapEntry>,
    supplemented: Vec<serde_json::Value>,
    layout_candidates: Vec<serde_json::Value>,
    /// **Whether the boundaries came off the layout model** (task `00336`, leg 4), which is what the map
    /// names as the method. The three legs are ordered by whose reading they are — the document's own
    /// bookmarks, then the model's own labels, then the page text and the font sizes — so the record has to
    /// say which one spoke, or the reader cannot tell a modelled chapter from a typography guess.
    layout_read: bool,
    page_groups: bool,
    target_characters: usize,
}

fn structure_of(evidence: &read::Evidence, embedded: &[OutlineEntry], total_pages: u32) -> Structure {
    let texts: Vec<String> = evidence.pages.iter().map(|page| page.text.clone()).collect();
    let validation = structure::validate(embedded, &texts);

    // **The model's own labels are read first** (task `00336`, leg 4), and the measurement is the reader's
    // question: *"so you run a padlock on the book and you found only 1 element called introduction???"* The
    // model labelled **437** heading boxes and **48** column heads over **365** pages, and the legs below read
    // none of them — the bookmarks gave **0**, the page text **0** and the font sizes **1**. A font-size rule is
    // a rule about one book's typography; the model's label is a fact about where the line sits, and it is the
    // same on every book the model can read.
    let modelled = structure::layout::boundaries(&evidence.pages);
    let layout_read = !modelled.is_empty();

    // **The model spoke, so its boundaries are the starts**; when it did not, the two legs below stand —
    // `00282`'s rule applied to the reader, so an absent model is the fact being absent and not a book with
    // no structure.
    let (starts, proposals) = if layout_read {
        (modelled, Vec::new())
    } else {
        let proposals = structure::typography::candidates(&evidence.lines);
        (structure::text::detect(&texts), proposals)
    };

    let detected = structure::combine(starts, &proposals);
    let (outline, supplemented) = structure::supplement(&validation.accepted, &detected);

    let target = fallback_target();
    let (entries, page_groups) = if outline.is_empty() {
        let pages: Vec<(u32, String)> = evidence.pages.iter().map(|page| (page.n, page.text.clone())).collect();
        (map::fallback_groups(&pages, target), true)
    } else {
        // The reference normalises every entry title here (`map_facts`, line 118).
        let entries = map::from_outline(&outline, total_pages);
        let entries = entries
            .into_iter()
            .map(|entry| map::MapEntry { title: map::metadata::normalise_title(&entry.title), ..entry })
            .collect();
        (entries, false)
    };

    Structure {
        outline,
        embedded: validation.accepted.clone(),
        validation,
        entries,
        supplemented,
        layout_candidates: proposals.iter().map(candidate_record).collect(),
        layout_read,
        page_groups,
        target_characters: target,
    }
}

/// The `map` block. The clock is the caller's, so the same book assembles the same block twice.
fn map_of(read: &Read) -> serde_json::Map<String, serde_json::Value> {
    let processed_at = timestamp();
    let structure = &read.structure;

    map::build(&map::Request {
        processed_at: &processed_at,
        total_pages: read.total_pages,
        pages: &read.evidence.pages,
        entries: &structure.entries,
        embedded: &structure.embedded,
        validation: &structure.validation,
        supplemented: &structure.supplemented,
        layout_candidates: &structure.layout_candidates,
        layout_read: structure.layout_read,
        page_groups: structure.page_groups,
        target_characters: structure.target_characters,
        // The pages Tesseract actually substituted, which is what `_finalize_ocr_quality`
        // rewrites the image-only warning from.
        ocr_pages: &read.ocr_pages,
        // The pages a drop capital was restored on, which is what the quality block records.
        restored_drop_caps: &read.restored_drop_caps,
    })
}

/// `datetime.now().isoformat()` — the local wall clock, to microseconds, no zone.
fn timestamp() -> String {
    chrono::Local::now().naive_local().format("%Y-%m-%dT%H:%M:%S%.f").to_string()
}

/// `DATA_CRUNCHER_PDF_FALLBACK_CHARS`, floored as the pipeline floors it — the same reading
/// `crates/chunk` and `crates/cli` make, so the map and the chunks share one budget.
fn fallback_target() -> usize {
    std::env::var("DATA_CRUNCHER_PDF_FALLBACK_CHARS")
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(2000)
}

/// One typography proposal, in the shape the map's `structure_detection` records.
fn candidate_record(candidate: &structure::typography::Candidate) -> serde_json::Value {
    serde_json::json!({
        "physical_page": candidate.physical_page,
        "title": candidate.title,
        "font_size": candidate.font_size,
        "bold": candidate.bold,
        "confidence": candidate.confidence,
    })
}

/// The read's pages as the **extraction contract's** pages — the single landing point, public so a caller
/// that narrows a read to a few pages lands on the same shape the whole engine does (task `00288`).
pub fn page_texts(pages: &[map::PageFacts]) -> Vec<PageText> {
    pages
        .iter()
        .map(|page| PageText {
            n: page.n,
            text: page.text.clone(),
            ocr: page.ocr,
            images: page.images,
            folio: page.folio.clone(),
            indents: page.indents.clone(),
            columns: page.columns.clone(),
            baseline_columns: page.baseline_columns,
            regions: page.regions.clone(),
            edges: page.edges.clone(),
            spans: page.spans.clone(),
        })
        .collect()
}

/// The two derivations that need the whole book, run once over the pages a read produced (task
/// `00288`).
///
/// Both take the geometry the read gathered and then dropped: [`folios`] reads the number a page
/// prints in its own furniture, [`indents`] the lines set in beside the page's margin. Neither can
/// run per page — one counts the shapes the whole book repeats, the other takes the modal edge of a
/// page's own lines — so both run here, after the drop cap and after OCR, which is the order
/// [`read_source`] and [`ocr_pages`] already put the other derivations in.
fn derive_pages(evidence: &mut read::Evidence) {
    folios::apply(&mut evidence.pages);
    indents::apply(&mut evidence.pages, &evidence.lines);
    columns::apply(&mut evidence.pages, &evidence.lines);
    // The lines' left edges (`00319`): the geometry the column crossing is decided by,
    // carried beside the column reading because a kept line's text rarely equals one of
    // the column lines'. Filled in `read` from the character stream, one per bounded line.
}

fn load<'a>(pdfium: &'a Pdfium, source: &Path) -> Result<PdfDocument<'a>, ExtractError> {
    pdfium
        .load_pdf_from_file(source, None)
        .map_err(|cause| unreadable(source, &cause))
}

/// The outline, in the order Pdfium walks it, filtered by [`outline::from_bookmarks`].
fn read_outline(document: &PdfDocument<'_>) -> Vec<OutlineEntry> {
    let records = read_bookmarks(document.bookmarks());
    let page_count = document.pages().len().max(0) as u32;
    from_bookmarks(&records, page_count)
}

fn read_bookmarks(bookmarks: &PdfBookmarks<'_>) -> Vec<BookmarkRecord> {
    let mut records = Vec::new();
    let mut sibling = bookmarks.root();
    while let Some(bookmark) = sibling {
        walk(&bookmark, 0, &mut records);
        sibling = bookmark.next_sibling();
    }
    records
}

/// Depth-first, prefix order — the order PyMuPDF's `get_toc()` returns, which the
/// reference keeps unsorted.
fn walk(bookmark: &PdfBookmark<'_>, depth: i32, into: &mut Vec<BookmarkRecord>) {
    into.push(BookmarkRecord {
        depth: depth.min(MAX_DEPTH),
        title: bookmark.title().unwrap_or_default(),
        // `-1` is what Pdfium reports for a bookmark with no destination; the filter in
        // `outline` drops it, but the value is kept honest rather than cast past zero.
        page: bookmark
            .destination()
            .and_then(|destination| destination.page_index().ok())
            .filter(|page| *page >= 0)
            .map(|page| page as u32),
    });

    let mut child = bookmark.first_child();
    while let Some(node) = child {
        walk(&node, depth + 1, into);
        child = node.next_sibling();
    }
}

fn source_record(source: &Path, checksum: &str) -> SourceRecord {
    SourceRecord {
        path: source.display().to_string(),
        name: source
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        format: format_of(source),
        sha256: Some(checksum.to_string()),
    }
}

fn format_of(source: &Path) -> String {
    match source.extension() {
        Some(extension) => format!(".{}", extension.to_string_lossy().to_lowercase()),
        None => String::new(),
    }
}

fn checksum_of(source: &Path) -> Result<String, ExtractError> {
    // The workspace has one implementation of the digest (`crates/archive`), and the
    // archive's own checksum is what this record carries, so it is not recomputed here.
    std::fs::read(source).map(|bytes| archive::sha256_of(&bytes)).map_err(ExtractError::from)
}

fn unreadable(source: &Path, cause: &pdfium_render::prelude::PdfiumError) -> ExtractError {
    failure(&format!("{} could not be read", source.display()), cause)
}

fn failure(message: &str, cause: &pdfium_render::prelude::PdfiumError) -> ExtractError {
    ExtractError::Engine { message: format!("{message}: {cause}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_pdf_is_taken_by_this_engine() {
        assert!(handles(Path::new("/tmp/book.PDF")));
        assert!(handles(Path::new("/tmp/book.pdf")));
        assert!(!handles(Path::new("/tmp/book.docx")));
        assert!(!handles(Path::new("/tmp/book")));
    }

    #[test]
    fn the_source_record_names_the_file_as_it_was_asked_about() {
        // The service's own shape: `path` as given, `name` as the file name, `format`
        // the lowercased suffix.
        let record = source_record(Path::new("data/input/Some Book.PDF"), "ab");
        assert_eq!(record.path, "data/input/Some Book.PDF");
        assert_eq!(record.name, "Some Book.PDF");
        assert_eq!(record.format, ".pdf");
        assert_eq!(record.sha256.as_deref(), Some("ab"));
    }

    #[test]
    fn a_document_without_an_extension_has_no_format() {
        assert_eq!(format_of(Path::new("/tmp/book")), "");
    }

    #[test]
    #[ignore = "needs the Pdfium library: DATA_CRUNCHER_PDFIUM and cargo test -- --ignored"]
    fn the_engine_reads_a_book_the_oracle_already_froze() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let source = root.join("data/input/David Icke - Alice In Wonderland And The Wtc Disaster.Pdf");
        let capture = root.join(
            "tests/fixtures/oracle/David_Icke_-_Alice_In_Wonderland_And_The_Wtc_Disaster_7e80ef8e884c030a/extraction.json",
        );
        if !source.is_file() || !capture.is_file() {
            eprintln!("skipped: {} / {}", source.display(), capture.display());
            return;
        }
        let extraction = extract(&source).expect("the engine reads the book");
        let captured: Extraction = serde_json::from_str(
            &std::fs::read_to_string(&capture).expect("the capture reads"),
        ).expect("the capture is the contract shape");

        // The page count is exact on every book the step-2 measurement ran (9 of 9), and
        // the text is normalised — so it is compared as content, not byte for byte.
        assert_eq!(extraction.page_count, captured.page_count);
        assert_eq!(extraction.pages.len(), captured.pages.len());
        assert!(extraction.pages.iter().all(|page| !page.text.is_empty()), "a blank page is a regression");
        assert!(extraction.outline.iter().all(|entry| entry.level >= 1), "levels are 1-based");
    }

    /// The whole document: the extraction **and** the `map` block, over a real book.
    #[test]
    #[ignore = "needs the Pdfium library: DATA_CRUNCHER_PDFIUM and cargo test -- --ignored"]
    fn the_document_carries_the_map_facts_of_a_real_book() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let source = root.join("data/input/David Icke - Alice In Wonderland And The Wtc Disaster.Pdf");
        if !source.is_file() {
            eprintln!("skipped: {}", source.display());
            return;
        }

        let Document::Ok { map, extraction, .. } = document(&source).expect("the engine reads the book") else {
            panic!("expected an ok document");
        };

        assert_eq!(map["total_pages"], serde_json::json!(extraction.page_count));
        assert_eq!(map["total_pdf_pages"], serde_json::json!(extraction.page_count));
        assert!(map["page_numbering"].is_object(), "the numbering block is always present on a PDF");
        assert!(map["extraction_quality"]["checked_pages"].as_u64() == Some(u64::from(extraction.page_count)));
        assert!(map["warnings"].is_array());
        assert!(map["processed_at"].as_str().is_some_and(|stamp| stamp.len() > 19), "the clock is the caller's");
        assert!(map.get("entries").is_none() && map.get("document").is_none(), "the writer owns those two");
    }
}