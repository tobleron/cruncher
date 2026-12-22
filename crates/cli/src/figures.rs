//! The plate catalogue a run carries (task `00287`).
//!
//! `crates/extract`'s [`Catalog`] is the seam — the Pdfium document, the page walk and the bitmap
//! normalisation stay inside it — and this module is the one place the CLI decides **when** a run holds
//! one. Two decisions, both about a book that has already been read:
//!
//! - a source with **no pages** — EPUB, DOCX, TXT, HTML — gets no catalogue, because there is no page to
//!   place a plate on;
//! - a source Pdfium cannot open gets no catalogue and **says so**. That is `00282`'s rule applied to a leg
//!   rather than to a pipeline: the document has already been read, so this is a degraded figure leg and
//!   not a stopped run, and there is no second engine to fall into.
//!
//! **The walk is taken in full, and the cost is measured, not assumed** (`rust-best-practices` ch. 3,
//! `crates/extract/tests/plates_over_a_real_book.rs`, debug build): **12.2 s** over *The Complete Works of
//! Osho*'s 39 883 pages and **102.0 s** over *Encyclopedia Britannica, Volume 21*'s 1 019 — 0.000 31 s and
//! 0.100 s a page, against the OCR leg's measured 2.8 s (`00286` step 3). The two differ per page because
//! the cost is enumerating the objects a **dense** page carries and not the pages a book has, so a
//! filter down to the pictured pages would visit the same pages on the book that costs the most.

use std::path::Path;

use extract::engine::plates::{Catalog, Plate};

/// The plate catalogue of a paged source, `None` on a source with no pages and on one the library cannot
/// open.
///
/// `paged` is the extraction's own reading rather than the file's suffix, so a source the engine took
/// through a reader other than Pdfium is not asked for a catalogue it cannot have.
pub fn catalogue(source: &Path, paged: bool) -> Option<Catalog<'static>> {
    if !paged {
        return None;
    }
    match Catalog::open(source) {
        Ok(catalog) => Some(catalog),
        Err(cause) => {
            println!("  ! figures: the plate catalogue could not be read — {cause}");
            None
        }
    }
}

/// The plates of a catalogue, empty when the run holds none.
pub fn plates_of<'a>(catalog: &'a Option<Catalog<'static>>) -> &'a [Plate] {
    match catalog {
        Some(catalog) => catalog.plates(),
        None => &[],
    }
}

/// The artefacts an entry archives: every traveling plate's PNG, in page order, named by
/// [`Plate::name`] so the path a chunk cites is the path written.
///
/// Failures are counted rather than printed one by one — `00286` step 1 measured **1 105** traveling plates
/// across thirteen books and put 68 % of them in two, so a book can carry hundreds and a per-plate line
/// would drown the run's own output.
pub fn artefacts(catalog: &Option<Catalog<'static>>) -> Vec<(String, Vec<u8>)> {
    let Some(catalog) = catalog else {
        return Vec::new();
    };
    let mut figures: Vec<(String, Vec<u8>)> = Vec::new();
    let mut failed = 0usize;
    for plate in catalog.traveling() {
        match catalog.png(plate) {
            Ok(bytes) => figures.push((format!("{}.png", plate.name()), bytes)),
            Err(_) => failed += 1,
        }
    }
    if failed > 0 {
        println!("  ! figures: {failed} plate(s) would not encode");
    }
    figures
}

/// The number of plates a catalogue carries and the number of them that travel — what the run reports,
/// and the two figures `00286` step 1 measured per class.
pub fn counted(catalog: &Option<Catalog<'static>>) -> (usize, usize) {
    match catalog {
        Some(catalog) => (catalog.plates().len(), catalog.traveling().count()),
        None => (0, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_with_no_pages_is_not_asked_for_a_catalogue() {
        // The sectioned leg: `catalogue` returns before it touches the library, so an EPUB run does not
        // depend on `DATA_CRUNCHER_PDFIUM` being bound at all.
        let missing = Path::new("/nonexistent/book.epub");
        assert!(catalogue(missing, false).is_none());
        assert_eq!(plates_of(&None), &[] as &[Plate]);
        assert!(artefacts(&None).is_empty());
        assert_eq!(counted(&None), (0, 0));
    }
}