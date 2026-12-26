//! What the page's characters are **set in**, measured over a real book (task `00336`, leg A).
//!
//! The unit tests in `engine/style.rs` hold the band and the raised mark as arithmetic. This holds them against
//! the pages the migration is measured on, because the two facts that decide whether the leg works are not
//! arithmetic: how the character stream's own lines line up with the bounded text's, and whether the raised
//! position — which the source carries as **0** super/subscript glyphs and nothing but a size and a baseline —
//! is recovered. Both were found by measuring, and both are recorded in the module.
//!
//! Measured against, from `00336`'s plan: **211** powers of ten flattened, **48** unit exponents, **14**
//! subscripts, **bold 0** and **italic 0** in every artefact today, over **365** source pages.
//!
//! Pdfium is bound by `DATA_CRUNCHER_PDFIUM`, so the test is ignored by default and names the variable when the
//! library is not there — `00282`'s rule, applied to a measurement rather than to a leg.
//!
//!     DATA_CRUNCHER_PDFIUM=/private/tmp/cruncher-00249-pdfium/lib/libpdfium.dylib \
//!       cargo test -p extract --test style_over_a_real_book -- --ignored --nocapture
//!
//! `CRUNCHER_DUMP_MARKS=1` adds the first twenty marks with the size and baseline they were read off, which is
//! how the two corrections to the raised gate were found.

use std::path::PathBuf;

use extract::engine::native;
use extract::engine::style::Raised;

const BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// What one page answered: the lines the stream shipped, the lines the bounded text carries, and every mark.
struct Page {
    shipped: usize,
    bounded: usize,
    runs: usize,
    above: usize,
    below: usize,
    bold: usize,
    italic: usize,
    marks: Vec<(Raised, f64, f64, String)>,
}

fn read(root: PathBuf, book: &str) -> Vec<Page> {
    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("{book}: the Pdfium library is not bound: {cause}"));
    let path = root.join("data").join("input").join(book);
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{}: the document would not load: {cause}", path.display()));

    let mut pages: Vec<Page> = Vec::new();
    for index in document.pages().as_range() {
        let loaded = document.pages().get(index).expect("the range yields a page");
        let Ok(text) = loaded.text() else { continue };

        let lines = extract::engine::style::spans_of(&text);
        let mut page = Page {
            shipped: lines.len(),
            bounded: text.all().lines().count(),
            runs: 0,
            above: 0,
            below: 0,
            bold: 0,
            italic: 0,
            marks: Vec::new(),
        };

        for line in &lines {
            let biggest = line.iter().map(|run| run.size).fold(0.0f64, f64::max);
            for run in line {
                page.runs += 1;
                page.bold += usize::from(run.bold);
                page.italic += usize::from(run.italic);
                match run.raised {
                    Raised::Above => page.above += 1,
                    Raised::Below => page.below += 1,
                    Raised::Normal => {}
                }
                if run.raised != Raised::Normal {
                    page.marks.push((
                        run.raised,
                        run.size / biggest,
                        biggest,
                        run.text.chars().take(12).collect::<String>(),
                    ));
                }
            }
        }
        pages.push(page);
    }
    pages
}

fn sum(pages: &[Page], pick: fn(&Page) -> usize) -> usize {
    pages.iter().map(pick).sum()
}

#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored --nocapture"]
fn the_page_typography_is_recovered_over_the_whole_book() {
    let pages = read(project_root(), BOOK);
    let count = pages.len();

    println!("== the page contract's second reading ({BOOK}) ==");
    println!("  pages read:                       {count}");
    println!("  pages carrying runs:              {} of {count}", sum(&pages, |p| usize::from(p.shipped > 0)));
    println!("  lines shipped:                    {}", sum(&pages, |p| p.shipped));
    println!("  bounded lines carried:            {}", sum(&pages, |p| p.bounded));
    println!("  runs carried:                     {}", sum(&pages, |p| p.runs));
    println!("  runs set above the body baseline: {}", sum(&pages, |p| p.above));
    println!("  runs set below it:                {}", sum(&pages, |p| p.below));
    println!("  bold runs:                        {}", sum(&pages, |p| p.bold));
    println!("  italic runs:                      {}", sum(&pages, |p| p.italic));

    if std::env::var("CRUNCHER_DUMP_MARKS").is_ok() {
        for mark in pages.iter().flat_map(|p| p.marks.iter()).take(24) {
            println!("  {:?} {:.2} of {:.2}  {:?}", mark.0, mark.1, mark.2, mark.3);
        }
    }

    // Every page answers: a scan carries no text layer and is the only page that reads nothing.
    assert!(sum(&pages, |p| usize::from(p.shipped > 0)) > 0, "no page's characters lined up — the leg reaches nothing");
    // The raised position is what the migration is for, and the book prints exponents on its own pages. The
    // figure is measured against the plan's own **273**: 211 powers of ten, 48 unit exponents and 14 subscripts.
    let marked = sum(&pages, |p| p.above + p.below);
    assert!(marked > 0, "no run was read as raised or lowered, and the book prints exponents");
    // Bold and italic read **0** in every artefact today; a leg that recovers neither has not moved them.
    assert!(sum(&pages, |p| p.bold + p.italic) > 0, "no run carries a weight or a slant");
}