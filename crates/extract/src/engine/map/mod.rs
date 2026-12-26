//! The `map` block (task 00249, step 6): the facts only the PDF engine can supply.
//!
//! Ported from `_python_scripts/processing/crunch.py::create_map_yaml` (line 716) with
//! `_finalize_ocr_quality` (868) folded in, because the reference runs the two in sequence and
//! the second rewrites warnings the first raised. Two keys the writer owns are not here —
//! `document` (the file name) and `entries` (the page ranges) — which is what `map_facts`
//! strips, so the block is `processed_at`, `total_pages`, `total_pdf_pages`, `page_numbering`,
//! `warnings`, `extraction_quality` and the three optional ones.
//!
//! **This module owns no clock and reads no file.** [`Request`] carries every input, the
//! timestamp included, so the same book assembles the same block twice; `engine::document`
//! supplies the time. That is what makes the block testable without a PDF.
//!
//! The warning order is the reference's and it is load-bearing: structure first, then the
//! contents cross-check, then the quality pass, then one warning per grouped heading, then the
//! OCR line — after which `_finalize_ocr_quality` rewrites the image-only warning **in place**,
//! keeping its position rather than appending a corrected one.

pub mod entries;
pub mod metadata;
pub mod quality;

use serde_json::{json, Map, Value};

use crate::engine::structure;
use crate::engine::structure::text;
use crate::OutlineEntry;

pub use entries::{fallback_groups, from_outline, MapEntry};
pub use metadata::page_metadata;
pub use quality::TextQuality;

/// What the non-paged block needs: a clock, a section count, and the EPUB grouping flag.
///
/// A source with no physical pages has no page numbering, no quality pass and no printed labels
/// — `create_map_yaml` writes `extraction_quality` only under `is_pdf` (line 781), and
/// `page_numbering` carries `non_pdf_locations` instead of the PDF facts (line 731).
pub struct SourceRequest<'a> {
    pub processed_at: &'a str,
    /// `total_pages`, which is 0 on a source the pipeline reads as sections.
    pub total_pages: u32,
    pub sections: &'a [crate::Section],
    /// `self._epub_page_groups` — a scan-style EPUB with one XHTML file per source page.
    pub epub_page_groups: bool,
    /// `DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS`, floored as the reference floors it.
    pub target_characters: usize,
}

/// The map block for a source with no physical pages.
pub fn source_block(request: &SourceRequest<'_>) -> Map<String, Value> {
    let mut numbering = Map::new();
    numbering.insert("start_page_end_page_semantics".into(), Value::Null);
    numbering.insert("start_page_end_page_aliases".into(), Value::Null);
    numbering.insert("printed_page_labels".into(), Value::Null);
    numbering.insert(
        "non_pdf_locations".into(),
        json!("logical section order; page numbers are unavailable"),
    );

    let mut warnings: Vec<Value> = Vec::new();
    let mut blocks: Map<String, Value> = Map::new();
    blocks.insert("processed_at".into(), json!(request.processed_at));
    blocks.insert("total_pages".into(), json!(request.total_pages));
    blocks.insert("total_pdf_pages".into(), Value::Null);
    blocks.insert("page_numbering".into(), Value::Object(numbering));

    if request.epub_page_groups {
        blocks.insert("structure_detection".into(), json!({
            "method": "epub_source_page_groups",
            "confidence": "source pages preserved; semantic chapter boundaries unavailable",
            "target_characters": request.target_characters.max(1000),
        }));
        warnings.push(json!("This scan-style EPUB has one XHTML file per source page and no reliable article-level structure; chunks group consecutive EPUB source pages and must not be treated as chapters."));
    }

    blocks.insert("warnings".into(), Value::Array(warnings));
    blocks
}

/// An extraction's pages as the facts every leg reads, in physical order.
///
/// Four callers built this mapping for themselves — `--estimate`, `--phases`, the chunker's map pass
/// (`00280` step 4) and the ingest driver — each writing `PageFacts { n, text, ocr, label: None, … }`
/// by hand, and `label` is the field that differs: a page's printed label comes from `FPDF_GetPageLabel`,
/// which only the engine has, so a CLI command carries `None` and the engine carries the real one.
/// **`None` here is the CLI's reading and not a gap**, which is why the helper is named for what it does
/// rather than for the field it leaves out.
///
/// `folio` and `indents` (`00288`) are the opposite case and travel: both are derived from the page's
/// own text, so the wire carries them and a CLI command reconstructs them rather than losing them.
///
/// The remaining `PageFacts { … }` literals are **test fixtures**, which build synthetic pages rather
/// than mapping an extraction's, so the helper does not reach them.
pub fn facts(pages: &[crate::PageText]) -> Vec<PageFacts> {
    pages
        .iter()
        .map(|page| PageFacts {
            n: page.n,
            text: page.text.clone(),
            ocr: page.ocr,
            label: None,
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

/// One page's facts, in physical order: the text the pipeline chunks, the PDF's own printed
/// label for it, and how many image objects it carries. `n` is **1-based** — the physical page
/// the reader names — while the contract's outline pages are 0-based.
// **No `Eq`, and the reason** (task `00322`): [`Self::regions`] carries the layout model's confidence as
// an `f32`, and a float is `PartialEq` and not `Eq`. Nothing compared two pages for equality, so the bound
// came off rather than the region being rounded to make it stand.
#[derive(Debug, Clone, PartialEq)]
pub struct PageFacts {
    pub n: u32,
    pub text: String,
    /// Whether this page's text came from Tesseract rather than the page's own text layer
    /// ([`crate::engine::ocr`]). It is set on the way in, so the page count and the map agree
    /// on it without a second pass.
    pub ocr: bool,
    /// `FPDF_GetPageLabel`, which is the same source PyMuPDF's `get_label()` reads.
    pub label: Option<String>,
    /// Direct image objects on the page. PyMuPDF's `get_images(full=True)` counts the page's
    /// resource dictionary, which reaches images nested inside form XObjects, so the reference
    /// can report an image this count misses — recorded in the task file, not smoothed here.
    pub images: usize,
    /// The **printed folio** the page carries, read off the page's own footer
    /// ([`crate::engine::folios`], task `00288`). Distinct from [`Self::label`], which is
    /// `FPDF_GetPageLabel` and is measured **empty on *Science of Everyday Things*** — `label:`
    /// appears 0 times in that book's `map.yaml` — so the two are not interchangeable and the
    /// folio is derived from the text rather than from the document's label tree.
    ///
    /// `None` where the page prints no folio: measured **330 of 365** pages do on the reference
    /// book, 4 of them in romans, and the drift against the physical page runs **−6 to +7**
    /// (p31 → 25, p346 → 353), so no constant stands in for one.
    pub folio: Option<String>,
    /// The page's **paragraph fragments** — the leading characters of every line set in beside the
    /// page's modal margin ([`crate::engine::indents`], task `00288`).
    ///
    /// Fragments and not offsets, because a fragment splits a justified line mid-word (`the clos`
    /// / `er`) and has to be *located* in the page text rather than used as text. Empty on a page
    /// with no text layer, which is the honest reading: a scan has no indentation to recover.
    pub indents: Vec<String>,
    /// The page's lines read **column by column** ([`crate::engine::columns`], task `00321`).
    ///
    /// Empty on a page with one column, which is the honest reading: a page with no second edge has
    /// no order to recover, and the reader downstream takes [`Self::text`].
    pub columns: Vec<Vec<String>>,
    /// **Whether [`Self::columns`] was read off a shared baseline and not off a repeated edge**
    /// ([`crate::engine::columns`], task `00384`).
    ///
    /// The two readings answer different pages and the cut reads them differently, so which one answered travels
    /// beside them: a page whose edges repeat is a prose page and keeps the order it prints, while a page where no
    /// edge carries a quarter of the lines and two lines share one baseline is the page the cut turns. Measured over
    /// the four books those pages are **54 of 605** — poetry **1**, physics **19**, Icke **7**, the encyclopedia's
    /// first hundred **27**. Read down on every other page the prose books moved by **+87 words** across **21**
    /// chapters, with the columns landing in the wrong block.
    ///
    /// `false` where the page is one column, where the leg did not run, and on every source the text readers
    /// produce.
    pub baseline_columns: bool,
    /// The page's **regions**, read from its picture by the layout model
    /// ([`crate::engine::layout`], task `00322`).
    ///
    /// The fact the text layer does not carry: what the page is *made of*, by position. Measured on page
    /// 9 of *Science of Everyday Things*, where `page.text` fuses `Frame of Reference` with the
    /// `FRAME OF REFERENCE` under it — the two lines are **1.53 pt** apart at x 66.63 and x 96.67 — the
    /// model answers **one** `doc_title` region at y 82–103 holding both, with `paragraph_title` at
    /// y 240–253 and `abstract` at y 257–409 beneath. The boxes are in the same point space as
    /// `LineFacts.x` and `LineFacts.y`, measured at scale 1.0.
    ///
    /// Empty where the leg did not run — `DATA_CRUNCHER_LAYOUT=off`, or a machine with no weights in
    /// `portable_tools/models/` — which is the same category as [`Self::indents`] on a page with no text layer: the fact
    /// is absent rather than wrong. Measured **365 of 365** pages of the reference book in the model's
    /// reading order, 5 956 regions across them.
    pub regions: Vec<crate::engine::layout::Region>,
    /// The **left edge of every span line**, in points (`00319`): the geometry a column
    /// crossing is decided by. `PageText.columns` carries the column lines' *text*, but a
    /// kept line comes from `FPDFText_GetBoundedText` and rarely matches that text
    /// exactly (109 span lines against 68 bounded ones on the reference book), so the
    /// edge is what travels. Empty where the page has no line geometry.
    pub edges: Vec<f64>,
    /// The page's characters as **runs per line**, with the size, the weight, the slant and whether a run
    /// sits raised or lowered against its own line ([`crate::engine::style`], task `00336`, leg A).
    ///
    /// The fact the text layer does not carry and the one **bold and italic read 0** in every artefact
    /// today for lack of: `6.67 × 10⁻¹¹` arrives as `6.67 • 10-11` because the raised position exists only
    /// as a size and a baseline, and **0** super/subscript glyphs are in the source text.
    ///
    /// **Style travels beside the line and not through it.** `chunk.rs` records that reading the span lines
    /// for *assembly* took `paragraph-ends-on-a-word` **72 → 165** — worse — so the assembly keeps reading
    /// [`Self::text`], [`Self::columns`] and [`Self::indents`] exactly as it did, and this is a second
    /// reading of the same page.
    ///
    /// Empty where the band count is not the bounded text's own line count, and on a page with no text
    /// layer — a scan has no typography to recover. Absent on a document written before this field, and on
    /// every source the text readers produce.
    pub spans: Vec<Vec<crate::engine::style::Span>>,
}

/// Everything [`build`] needs, produced elsewhere.
pub struct Request<'a> {
    /// The timestamp, from the caller: an engine that reads a clock is not pure.
    pub processed_at: &'a str,
    pub total_pages: u32,
    pub pages: &'a [PageFacts],
    /// The page ranges the outline or fallback leg produced, 1-based.
    pub entries: &'a [MapEntry],
    /// The embedded bookmarks that survived validation — `Validation::accepted` — 0-based. The
    /// reference's `_has_embedded_outline` is `bool(result)` over exactly this list.
    pub embedded: &'a [OutlineEntry],
    /// The destination check's outcome, over the embedded bookmarks.
    pub validation: &'a structure::Validation,
    /// Candidates the embedded outline was supplemented with (from [`structure::supplement`]).
    pub supplemented: &'a [Value],
    /// The typography leg's proposals, for the case with no usable outline.
    pub layout_candidates: &'a [Value],
    /// **Whether the boundaries came off the layout model's own labels** (task `00336`, leg 4), which is the
    /// method the record names. Read before the typography case, because the two are different readings of the
    /// same question and the reader has to be told which one spoke.
    pub layout_read: bool,
    /// Whether the entries came from physical page groups rather than an outline.
    pub page_groups: bool,
    /// The `DATA_CRUNCHER_PDF_FALLBACK_CHARS` target the groups were built toward.
    pub target_characters: usize,
    /// The pages that actually received OCR text.
    pub ocr_pages: &'a [u32],
    /// `extraction_quality.restored_drop_caps`, when any drop cap was restored.
    pub restored_drop_caps: &'a [Value],
}

/// The map block, as the reference's `map_facts` returns it.
pub fn build(request: &Request<'_>) -> Map<String, Value> {
    let mut warnings: Vec<Value> = Vec::new();
    let mut blocks: Map<String, Value> = Map::new();

    let mut numbering = Map::new();
    // The four semantics keys are present on a PDF and never null — the reference writes them
    // unconditionally, and `"non_pdf_locations": … if not is_pdf else None` keeps the key.
    numbering.insert("start_page_end_page_semantics".into(), json!("1-based physical page positions in the source PDF"));
    numbering.insert("start_page_end_page_aliases".into(), json!("start_page/end_page are retained; start_pdf_page/end_pdf_page are authoritative for PDFs"));
    numbering.insert("printed_page_labels".into(), json!("explicit PDF page labels are preserved; printed numbering is not inferred"));
    numbering.insert("non_pdf_locations".into(), Value::Null);
    for (key, value) in page_metadata(request.pages, request.entries, request.total_pages) {
        numbering.insert(key, value);
    }

    blocks.insert("processed_at".into(), json!(request.processed_at));
    blocks.insert("total_pages".into(), json!(request.total_pages));
    blocks.insert("total_pdf_pages".into(), json!(request.total_pages));
    blocks.insert("page_numbering".into(), Value::Object(numbering));

    structure_blocks(request, &mut blocks, &mut warnings);

    // The printed contents cross-check: a printed index with no index section is a completeness
    // question, and only the printed list can raise it.
    if lists_an_index(request.pages) && !has_index_entry(request.entries) {
        warnings.push(json!("Printed contents lists an index, but no index section was detected in source text; verify source completeness."));
    }

    let quality = TextQuality::analyse(request.pages).resolved(request.ocr_pages);
    if let Some(outstanding) = non_empty(&quality, "image_only_pages") {
        warnings.push(json!(quality::needs_ocr_warning(&numbers(outstanding))));
    }
    if let Some(garbled) = non_empty(&quality, "garbled_pages") {
        warnings.push(json!(quality::garbled_warning(&numbers(garbled))));
    }

    for entry in request.entries {
        if entry.outline_headings.len() > 1 {
            warnings.push(json!(format!(
                "Multiple outline headings start on physical page {}; their text is grouped because page-level extraction cannot separate them.",
                entry.start_page
            )));
        }
    }

    // `_finalize_ocr_quality`: the pages that received OCR are recorded at the top level, and
    // the image-only warning is rewritten in place or removed. Both are read before `quality`
    // and `warnings` are moved into the block.
    let mut done: Vec<u32> = request.ocr_pages.to_vec();
    done.sort_unstable();
    let ocr_ran = !done.is_empty();
    // `resolved` already filtered the image-only list to what is outstanding, so this is the
    // same list the reference recomputes inside `_finalize_ocr_quality`.
    let remaining: Vec<u32> = if ocr_ran {
        quality["image_only_pages"].as_array().map(|pages| numbers(pages)).unwrap_or_default()
    } else {
        Vec::new()
    };

    blocks.insert("extraction_quality".into(), quality);

    if ocr_ran {
        blocks.insert("ocr_pages".into(), json!(done));
        warnings.push(json!(format!("OCR-derived text was used on physical pages: {}", join(&done))));
        blocks.insert("warnings".into(), Value::Array(rewrite(warnings, &remaining)));
    } else {
        blocks.insert("warnings".into(), Value::Array(warnings));
    }

    if !request.restored_drop_caps.is_empty() {
        if let Some(quality) = blocks.get_mut("extraction_quality").and_then(Value::as_object_mut) {
            quality.insert("restored_drop_caps".into(), json!(request.restored_drop_caps));
        }
    }

    blocks
}

/// The three structure-detection cases and the destination checks, in the reference's order
/// and precedence (lines 740–779).
fn structure_blocks(request: &Request<'_>, blocks: &mut Map<String, Value>, warnings: &mut Vec<Value>) {
    if request.page_groups {
        blocks.insert("structure_detection".into(), json!({
            "method": "physical_page_groups",
            "confidence": "low; pages were grouped for retrieval because no reliable chapter boundaries were found",
            "target_characters": request.target_characters.max(1000),
        }));
        warnings.push(json!("No reliable chapter/section starts were detected. Chunks follow physical page groups for retrieval and must not be treated as semantic chapters; use OCR if pages contain scanned text."));
    }

    let has_embedded_outline = !request.embedded.is_empty();
    if !request.validation.rejected.is_empty() || !request.validation.unverified.is_empty() {
        blocks.insert("outline_destination_checks".into(), json!({
            "rejected_candidates": request.validation.rejected,
            "unverified_candidates": request.validation.unverified,
        }));
        if !request.validation.rejected.is_empty() {
            warnings.push(json!("Some embedded outline bookmarks had no text support at dense destination pages and were omitted as likely false chapter boundaries; review outline_destination_checks."));
        }
        if !request.validation.unverified.is_empty() {
            warnings.push(json!("Some embedded outline titles were only partially supported by nearby extracted text; review outline_destination_checks."));
        }
    }

    if has_embedded_outline && !request.supplemented.is_empty() {
        blocks.insert("structure_detection".into(), json!({
            "method": "embedded_outline_supplemented_with_text_and_layout",
            "confidence": "outline is primary; supplemental starts need source review",
            "supplemental_candidates": request.supplemented,
        }));
        warnings.push(json!("The embedded PDF outline was supplemented with text/layout heading candidates because it may omit sections; review supplemental starts against the source."));
    } else if request.layout_read && !has_embedded_outline {
        // **The model's own labels cut the book** (task `00336`, leg 4, the reader: *"Padlock's own labels cut
        // the book"*). Measured over the reference book the model returns **5 956** regions over **19** labels —
        // `doc_title` **48**, `paragraph_title` **437** — against **1** boundary from the legs below it. The
        // chapter boundaries are the `doc_title` boxes and the sub-headings stay inside their chapter, which is
        // where `chunk::regions::titles` already reads `paragraph_title`.
        blocks.insert("structure_detection".into(), json!({
            "method": "layout_model_boundaries",
            "confidence": "the layout model's own chapter labels; sub-headings stay inside their chapter",
            "boundary_label": structure::layout::CHAPTER_LABELS[0],
            "boundary_pages": request.entries.iter().map(|entry| entry.start_page).collect::<Vec<_>>(),
        }));
        warnings.push(json!("Chapter boundaries were read off the layout model's own labels, one per page; review them against the source. Sub-headings are inside their chapter and are not separate chunks."));
    } else if !request.layout_candidates.is_empty() && !has_embedded_outline {
        blocks.insert("structure_detection".into(), json!({
            "method": "typography_fallback",
            "confidence": "low; manually review candidate boundaries",
            "candidates": request.layout_candidates,
        }));
        warnings.push(json!("PDF sections were inferred from typography because no usable embedded outline or numbered chapter headings were found; review the proposed boundaries."));
    } else if has_embedded_outline {
        // `00276` measured that this is the case that **said nothing**: the outline leg ran cleanly, so
        // nothing was rejected, nothing was unverified and nothing was supplemented, and the reader was left
        // without a record of which leg produced the structure. It is the best case and the quietest one.
        blocks.insert("structure_detection".into(), json!({
            "method": "embedded_outline_as_written",
            "confidence": "the document's own outline; every destination resolved against the pages it names",
        }));
    } else if !request.page_groups {
        // Reaches here only when `has_embedded_outline` is false — every branch above that could
        // have taken an outline book has already declined to. `page_groups` is the exception: that
        // case wrote its own method in the `if` at the top of this function, and writing here would
        // overwrite it.
        // The other hole, measured on *The Deep Self*: no embedded bookmark survived, so the starts
        // came off the page text — numbered appendix markers, and the front matter the first one
        // implies — and the typography leg proposed nothing. Nothing recorded that either.
        blocks.insert("structure_detection".into(), json!({
            "method": "detected_text_starts",
            "confidence": "no embedded outline; the starts were read off the page text",
        }));
    }
}

/// The image-only warning rewritten to the pages still outstanding, or taken out entirely.
/// Position is kept, because the reference rewrites the list in place.
fn rewrite(warnings: Vec<Value>, remaining: &[u32]) -> Vec<Value> {
    warnings
        .into_iter()
        .filter_map(|warning| match warning.as_str() {
            Some(text) if text.starts_with(quality::NEEDS_OCR_PREFIX) => {
                if remaining.is_empty() {
                    None
                } else {
                    Some(json!(quality::needs_ocr_warning(remaining)))
                }
            }
            _ => Some(warning),
        })
        .collect()
}

/// A printed contents list carrying an index: `Index` alone on a line, a number under it. The
/// reference's pattern (line 786), over the first twenty pages.
fn lists_an_index(pages: &[PageFacts]) -> bool {
    let window = pages.iter().take(text::CONTENTS_WINDOW).map(|page| page.text.as_str()).collect::<Vec<_>>().join("\n");
    text::lists_index(&window)
}

fn has_index_entry(entries: &[MapEntry]) -> bool {
    entries.iter().any(|entry| text::is_index_title(&entry.title))
}

fn non_empty<'a>(block: &'a Value, key: &str) -> Option<&'a Vec<Value>> {
    block[key].as_array().filter(|pages| !pages.is_empty())
}

fn numbers(pages: &[Value]) -> Vec<u32> {
    pages.iter().filter_map(Value::as_u64).map(|page| page as u32).collect()
}

fn join(pages: &[u32]) -> String {
    pages.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr: false, label: None, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    fn entry(title: &str, start: u32, end: u32) -> MapEntry {
        MapEntry { title: title.to_string(), level: 1, start_page: start, end_page: end, outline_headings: vec![title.to_string()] }
    }

    /// A validation with nothing in it, held by the caller so the borrow outlives the request.
    fn quiet() -> structure::Validation {
        structure::Validation::default()
    }

    fn request<'a>(pages: &'a [PageFacts], entries: &'a [MapEntry], validation: &'a structure::Validation) -> Request<'a> {
        Request {
            processed_at: "2026-12-14T05:17:57.969391",
            total_pages: pages.len() as u32,
            pages,
            entries,
            embedded: &[],
            validation,
            supplemented: &[],
            layout_candidates: &[],
            layout_read: false,
            page_groups: false,
            target_characters: 2000,
            ocr_pages: &[],
            restored_drop_caps: &[],
        }
    }

    fn warnings_of(block: &Map<String, Value>) -> Vec<String> {
        block["warnings"]
            .as_array()
            .map(|warnings| warnings.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default()
    }

    #[test]
    fn a_book_with_no_structure_still_carries_the_numbering_and_the_clock() {
        let pages = vec![page(1, "Chapter One opens here")];
        let block = build(&request(&pages, &[entry("Chapter One", 1, 1)], &quiet()));

        assert_eq!(block["processed_at"], json!("2026-12-14T05:17:57.969391"), "the clock is the caller's");
        assert_eq!(block["total_pages"], json!(1));
        assert_eq!(block["total_pdf_pages"], json!(1));
        assert_eq!(block["page_numbering"]["pdf_page_index_base"], json!(1));
        assert_eq!(block["page_numbering"]["start_page_end_page_semantics"], json!("1-based physical page positions in the source PDF"));
        assert!(block.get("entries").is_none() && block.get("document").is_none(), "the writer owns those two");
        assert!(warnings_of(&block).is_empty());
    }

    #[test]
    fn a_printed_index_with_no_index_entry_raises_the_completeness_warning() {
        let pages = vec![page(1, "Contents\nIndex\n210"), page(2, "body")];
        let block = build(&request(&pages, &[entry("Chapter One", 1, 2)], &quiet()));
        assert!(warnings_of(&block).iter().any(|warning| warning.contains("Printed contents lists an index")));
    }

    #[test]
    fn an_index_entry_answers_the_cross_check() {
        let pages = vec![page(1, "Contents\nIndex\n210")];
        let block = build(&request(&pages, &[entry("Index", 2, 1)], &quiet()));
        assert!(warnings_of(&block).iter().all(|warning| !warning.contains("Printed contents")));
    }

    #[test]
    fn a_grouped_page_is_reported_once_per_page() {
        let pages = vec![page(1, "text"), page(2, "text"), page(3, "text")];
        let mut grouped = entry("Chapter One", 2, 3);
        grouped.outline_headings = vec!["Chapter One".to_string(), "The River".to_string()];

        let block = build(&request(&pages, &[grouped], &quiet()));
        assert!(warnings_of(&block).iter().any(|warning| warning.contains("Multiple outline headings start on physical page 2")));
    }

    #[test]
    fn rejected_and_unverified_candidates_are_reported_as_one_block() {
        let pages = vec![page(1, "text")];
        let mut validation = structure::Validation::default();
        validation.rejected.push(json!({ "title": "The Hidden Chapter", "physical_page": 1 }));
        validation.unverified.push(json!({ "title": "Partly supported", "physical_page": 1 }));

        let block = build(&Request { validation: &validation, ..request(&pages, &[entry("Chapter One", 1, 1)], &quiet()) });
        assert_eq!(block["outline_destination_checks"]["rejected_candidates"].as_array().map(Vec::len), Some(1));
        assert_eq!(block["outline_destination_checks"]["unverified_candidates"].as_array().map(Vec::len), Some(1));
        assert_eq!(warnings_of(&block).len(), 2, "one warning per case");
    }

    #[test]
    fn the_page_groups_case_names_its_target() {
        let pages = vec![page(1, "text")];
        let block = build(&Request { page_groups: true, target_characters: 500, ..request(&pages, &[], &quiet()) });
        assert_eq!(block["structure_detection"]["method"], json!("physical_page_groups"));
        assert_eq!(block["structure_detection"]["target_characters"], json!(1000), "raised to the floor");
    }

    #[test]
    fn the_typography_case_needs_no_embedded_outline() {
        let pages = vec![page(1, "text")];
        let candidates: Vec<Value> = vec![json!({ "physical_page": 3, "title": "The River" })];
        let block = build(&Request { layout_candidates: &candidates, ..request(&pages, &[], &quiet()) });
        assert_eq!(block["structure_detection"]["method"], json!("typography_fallback"));

        // With an outline present the same candidates are not the fallback.
        let outline = vec![OutlineEntry { level: 1, title: "Chapter One".to_string(), page: 0 }];
        let with_outline = build(&Request { layout_candidates: &candidates, embedded: &outline, ..request(&pages, &[entry("Chapter One", 1, 1)], &quiet()) });
        assert_eq!(with_outline["structure_detection"]["method"], json!("embedded_outline_as_written"));
    }

    /// **The model's own labels name themselves** (task `00336`, leg 4), and the record carries the label and
    /// the pages — the reader's question was *which* leg spoke, and today's `structure_detection` answered it for
    /// two of the three. `00276` measured that the outline case *said nothing*; the modelled case says which
    /// label and on which pages, so the boundary can be checked against the source.
    #[test]
    fn the_modelled_case_names_the_label_and_the_pages_it_cut_on() {
        let pages = vec![page(1, "text"), page(9, "text")];
        let entries = vec![entry("Front matter", 1, 8), entry("FRAME OF REFERENCE", 9, 9)];
        let block = build(&Request { layout_read: true, ..request(&pages, &entries, &quiet()) });

        assert_eq!(block["structure_detection"]["method"], json!("layout_model_boundaries"));
        assert_eq!(block["structure_detection"]["boundary_label"], json!("doc_title"));
        assert_eq!(block["structure_detection"]["boundary_pages"], json!([1, 9]));
        assert!(
            warnings_of(&block).iter().any(|warning| warning.contains("layout model's own labels")),
            "the warning names the leg: {:?}",
            warnings_of(&block)
        );

        // With an outline present the document's own bookmarks stay primary, and the modelled reading is not
        // the method — the same precedence `00276`'s chain already holds.
        let outline = vec![OutlineEntry { level: 1, title: "Chapter One".to_string(), page: 0 }];
        let with_outline = build(&Request { layout_read: true, embedded: &outline, ..request(&pages, &entries, &quiet()) });
        assert_eq!(with_outline["structure_detection"]["method"], json!("embedded_outline_as_written"));
    }

    #[test]
    fn starts_read_off_the_page_text_name_themselves_too() {
        // `00277` step 2's second hole: *The Deep Self* carries no embedded bookmark that survived
        // validation, so its starts came off the page text and the typography leg proposed nothing.
        // Neither branch above it fires, and the record used to be absent.
        let pages = vec![page(1, "Appendix II — The Contained Mind")];
        let block = build(&request(&pages, &[entry("Front matter", 1, 1)], &quiet()));

        assert_eq!(block["structure_detection"]["method"], json!("detected_text_starts"));
        assert_eq!(
            block["structure_detection"]["confidence"],
            json!("no embedded outline; the starts were read off the page text"),
        );
    }

    #[test]
    fn a_clean_outline_names_the_leg_that_produced_the_structure() {
        // `00276`: *The Deep Self* and *Quran Al-Muyasar* carried no `structure_detection` at all. Both are
        // outline books whose destination check rejected nothing and whose supplement added nothing — the
        // clean case, and the one that used to be silent.
        let pages = vec![page(1, "Chapter One opens here")];
        let outline = vec![OutlineEntry { level: 1, title: "Chapter One".to_string(), page: 0 }];
        let block = build(&Request { embedded: &outline, ..request(&pages, &[entry("Chapter One", 1, 1)], &quiet()) });

        assert_eq!(block["structure_detection"]["method"], json!("embedded_outline_as_written"));
        assert_eq!(
            block["structure_detection"]["confidence"],
            json!("the document's own outline; every destination resolved against the pages it names"),
        );
        assert!(warnings_of(&block).is_empty(), "nothing was corrected, so nothing is raised for review");
    }

    #[test]
    fn the_ocr_line_is_appended_and_the_image_warning_keeps_its_place() {
        let pages: Vec<PageFacts> = (1..=2).map(|n| PageFacts { baseline_columns: false, n, text: "thin".to_string(), ocr: false, label: None, images: 2, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }).collect();
        let block = build(&Request { ocr_pages: &[1], ..request(&pages, &[entry("Chapter One", 1, 2)], &quiet()) });

        let warnings = warnings_of(&block);
        assert_eq!(block["ocr_pages"], json!([1]));
        assert!(warnings.iter().any(|warning| warning.starts_with("OCR-derived text was used on physical pages: 1")));
        assert!(
            warnings.iter().any(|warning| warning.starts_with("Pages with images but little/no extractable text may need OCR: 2")),
            "page 1 received OCR, so only page 2 is left"
        );
        assert_eq!(block["extraction_quality"]["remaining_image_only_pages"], json!([2]));
    }

    #[test]
    fn restored_drop_caps_land_inside_the_quality_block() {
        let pages = vec![page(1, "Chapter One")];
        let caps: Vec<Value> = vec![json!({ "physical_page": 1, "restored": "A" })];
        let block = build(&Request { restored_drop_caps: &caps, ..request(&pages, &[entry("Chapter One", 1, 1)], &quiet()) });
        assert_eq!(block["extraction_quality"]["restored_drop_caps"].as_array().map(Vec::len), Some(1));
    }
}