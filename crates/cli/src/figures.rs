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
/// The entry's picture table, written by a re-cut and read by the image leg (`00326`, Round 6).
pub const FIGURES_TABLE: &str = "figures.tsv";

pub fn plates_of<'a>(catalog: &'a Option<Catalog<'static>>) -> &'a [Plate] {
    match catalog {
        Some(catalog) => catalog.plates(),
        None => &[],
    }
}

/// The entry's picture table (`task 00326`, Round 6): *the ppi recorded where a later round can read it.*
///
/// **It is not written into the reader's copy.** [`crate::figures::cite`] leaves the resolution out on purpose —
/// *"The resolution is not written, because a chunk is read for its text"* — and that ruling stands. A later round
/// reads this, not the page: the image leg needs each picture's resolution to judge whether a 4× upscale was the
/// right one, and `00386` measured **150** figures all carrying a size, so the pixels are already carried while the
/// resolution was not.
///
/// **`None` is written as `None` and not as a zero**, for the reason `Plate::coverage` gives: a coverage of 0.0 would
/// read as *covers nothing*. The table is empty (no header, no rows) when the entry carries no picture, which is the
/// same reading as `00286`'s **1 105** traveling plates over thirteen books — most of them carry none.
pub fn plates_report(plates: &[Plate]) -> String {
    if plates.is_empty() {
        return String::new();
    }

    let mut out = String::from("page\tobject\twidth\theight\tdpi\tcoverage\n");
    for plate in plates {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            plate.page,
            plate.index,
            plate.width,
            plate.height,
            plate.dpi,
            match plate.coverage {
                Some(area) => format!("{area:.4}"),
                None => "None".to_string(),
            },
        ));
    }
    out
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
    use extract::engine::plates::{BLANK, Kind};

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

    #[test]
    fn a_picture_table_carries_the_resolution_and_no_entry_carries_no_table() {
        let plate = |coverage: Option<f64>| Plate {
            page: 14,
            index: 0,
            width: 1200,
            height: 800,
            dpi: 300.0,
            coverage,
            kind: Kind::Figure,
            fingerprint: BLANK,
        };

        let table = plates_report(&[plate(Some(0.42)), plate(None)]);
        let rows: Vec<&str> = table.lines().collect();

        assert_eq!(rows[0], "page\tobject\twidth\theight\tdpi\tcoverage");
        assert_eq!(rows[1], "14\t0\t1200\t800\t300\t0.4200");
        // The unavailable area is named and not defaulted to zero — a 0.0 would read as *covers nothing*.
        assert_eq!(rows[2], "14\t0\t1200\t800\t300\tNone");
        assert_eq!(
            plates_report(&[]),
            "",
            "an entry carrying no picture carries no table, header included"
        );
    }
}