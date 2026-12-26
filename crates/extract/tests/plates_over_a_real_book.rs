//! `crates/extract`'s plate classification over two real books (task `00287`).
//!
//! The unit tests in `engine/plates.rs` hold the bars as arithmetic. This holds them against the pages
//! `00286` measured, because a bar that reproduces a number on paper and mislabels a real page is the
//! failure the first pass made — `line-art` 7 110 was a **scanned page**, and area and colour said so.
//!
//! Two books, two pages, and the measurement each is checked against:
//!
//! | Book | Page | `00286` measured | What this test holds |
//! |---|---|---|---|
//! | Spinoza, *Practical Philosophy* | 1 | `6592×5120`, one component, 600 ppi, **coverage 1.00** | a `PageScan`, and it does not travel |
//! | *Netter Atlas of Human Anato_ .* | 184 | `916×1188`, three components, 144 ppi, **coverage 0.56** | a `Figure`, it travels, and it is a blur |
//!
//! Pdfium is bound by `DATA_CRUNCHER_PDFIUM`, so the test is ignored by default and the run names the
//! variable when the library is not there — `00282`'s rule, applied to a check rather than to a leg.

use std::path::{Path, PathBuf};

use pdfium_render::prelude::PdfPageObjectsCommon;

use extract::engine::{native, plates};
use extract::engine::plates::{Kind, Plate};

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One page's plates, by physical page number.
fn plates_on(root: &Path, book: &str, page: u32) -> Vec<Plate> {
    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("{book}: the Pdfium library is not bound: {cause}"));
    let path = root.join("data").join("input").join(book);
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{}: the document would not load: {cause}", path.display()));
    let pages = document.pages();
    let loaded = pages
        .get(page as i32 - 1)
        .unwrap_or_else(|cause| panic!("{} page {page}: {cause}", path.display()));
    plates::classify(&loaded, page)
}

#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn a_whole_page_scan_is_not_read_as_a_figure() {
    let plates = plates_on(&project_root(), "Spinoza Practical Philosophy (Gilles Deleuze) .pdf", 1);
    assert!(!plates.is_empty(), "Spinoza page 1 carries image objects — `00286` measured 70 of them over 70 pages");

    let scan = plates
        .iter()
        .find(|plate| plate.kind == Kind::PageScan)
        .unwrap_or_else(|| panic!("page 1 has no page scan among {:#?}", plates));

    // `00286` step 1 measured coverage 1.00 on this object.
    let coverage = scan.coverage.unwrap_or_else(|| panic!("the coverage is unknown, and unknown is not zero"));
    assert!(coverage >= plates::SCAN_COVERAGE, "measured 1.00, got {coverage}");
    assert_eq!(scan.width, 6_592, "`00286` measured 6592×5120");
    assert_eq!(scan.height, 5_120);
    assert!((scan.dpi - 600.0).abs() < 1.0, "`00286` measured 600 ppi, got {}", scan.dpi);

    // Step 5 of `00287` asks what a whole scanned page becomes; the answer is not "carry the pixels".
    assert!(!scan.travels(), "a page scan is a render or a recognised text, not an archived figure");
}

#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn a_figure_travels_and_is_flagged_as_a_blur() {
    let plates = plates_on(&project_root(), "Netter Atlas of Human Anato_ .pdf", 184);
    assert!(!plates.is_empty(), "*Table 2.12* is an image object — `00286` step 2 looked at it");

    let figure = plates
        .iter()
        .find(|plate| plate.kind == Kind::Figure)
        .unwrap_or_else(|| panic!("page 184 has no figure among {:#?}", plates));

    // `00286` step 2 measured 916×1188 at 144 ppi and coverage 0.56.
    assert_eq!(figure.width, 916);
    assert_eq!(figure.height, 1_188);
    assert!((figure.dpi - 144.0).abs() < 1.0, "measured 144 ppi, got {}", figure.dpi);
    let coverage = figure.coverage.unwrap_or(0.0);
    assert!((coverage - 0.56).abs() < 0.01, "measured 0.56, got {coverage}");

    assert!(figure.travels(), "a figure travels — `00287` step 3");
    assert!(figure.blurry(), "144 ppi is under the 200 dpi print target, so `realesrgan` is its leg");
    assert_eq!(figure.name(), format!("p{:05}-{:02}", figure.page, figure.index));
}

#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_bytes_of_a_traveling_plate_are_the_size_it_claims() {
    let root = project_root();
    let book = "Netter Atlas of Human Anato_ .pdf";
    let plates = plates_on(&root, book, 184);
    let figure = plates
        .iter()
        .find(|plate| plate.kind == Kind::Figure)
        .unwrap_or_else(|| panic!("page 184 has no figure among {:#?}", plates));

    let bytes = plates::extract(&page_of(&root, book, 184), figure.index)
        .unwrap_or_else(|cause| panic!("the plate would not extract: {cause}"));

    // `crates/extract`'s `four_per_pixel` normalises every pixel format into RGBA — including the grey
    // case `as_rgba_bytes()` hands back unchanged — so the length is the size times four whatever the ink
    // was. *Netter* p184 is three components, so this plate went through the conversion, not the expansion.
    let expected = figure.width as usize * figure.height as usize * 4;
    assert_eq!(bytes.len(), expected, "RGBA over {}×{}", figure.width, figure.height);
}

/// The catalogue walk, timed over the two heaviest books in the library.
///
/// `00287` asks whether the pipeline can hold a plate catalogue beside the extraction it already ran, and
/// the answer has to be **measured rather than assumed** (`rust-best-practices` ch. 3): the catalogue walks
/// every page's image objects, so on a 39 883-page collected works it is the same walk the reader already
/// paid for once.
///
/// **Measured 2026-12-15, debug build:** *The Complete Works of Osho* (39 883 pages) **12.2 s**, *Encyclopedia
/// Britannica, Volume 21* (1 019 pages) **102.0 s**. The two are not per page — Osho is 0.000 31 s a page and
/// Britannica 0.100 — because the cost is enumerating the objects a **dense** page carries, and Britannica
/// holds 8 976 187 characters over those 1 019 pages. Against the OCR leg's measured **2.8 s a page**
/// (`00286` step 3), the worst case is 28× cheaper, so the walk is taken in full and not filtered to the
/// pictured pages. Britannica's 2 038 image objects are **0** of them traveling, which is `00286` step 1's
/// finding that the Britannica volumes carry no figures at all, reproduced here.
#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_catalogue_walk_is_timed_over_the_heaviest_books() {
    let root = project_root();
    for book in ["The Complete Works of Osho (Osho) .pdf", "Encyclopedia Britannica, Volume 21.pdf"] {
        let started = std::time::Instant::now();
        let catalog = plates::Catalog::open(&root.join("data").join("input").join(book))
            .unwrap_or_else(|cause| panic!("{book}: {cause}"));
        let plates = catalog.plates().len();
        let traveling = catalog.traveling().count();
        println!(
            "  {book}: {} plate(s), {} traveling, {:.1} s",
            plates,
            traveling,
            started.elapsed().as_secs_f64()
        );
    }
}

/// The encoded figures, measured over the book that carries the most of them.
///
/// `00286` step 1 measured **1 105** traveling plates across thirteen books and put **68 %** of them in
/// *Netter Atlas* and *Science of Everyday Things*, so the question `00287` step 2 has to answer is how
/// many bytes an entry grows by: `writer::Entry` carries the figures as bytes, and a book whose figures run
/// to hundreds of megabytes is a different storage decision from one whose figures run to hundreds of
/// kilobytes. Encoded one at a time, so this measures the artefacts and not the peak.
#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_encoded_figures_are_measured_over_the_book_that_carries_the_most() {
    let root = project_root();
    let catalog = plates::Catalog::open(&root.join("data").join("input").join("Netter Atlas of Human Anato_ .pdf"))
        .unwrap_or_else(|cause| panic!("*Netter*: {cause}"));

    let started = std::time::Instant::now();
    let mut bytes = 0usize;
    let mut count = 0usize;
    for plate in catalog.traveling() {
        let png = catalog.png(plate).unwrap_or_else(|cause| panic!("{}: {cause}", plate.name()));
        bytes += png.len();
        count += 1;
    }
    println!(
        "  *Netter Atlas*: {} figure(s), {} bytes ({} each), {:.1} s",
        count,
        bytes,
        bytes.checked_div(count).unwrap_or(0),
        started.elapsed().as_secs_f64()
    );
}

/// The whole library's figures, encoded and totalled.
///
/// `00287` leaves the figures rebuildable and asks whether they ship in git, which is a decision about **size**
/// and `00251` Fix 3's rule is that the archive ships because the originals do not. One book's figure was
/// measured at 2.15 GiB, so the question is what the thirteen books together cost — `data/input/` is 810 MB of
/// sources, and the figures are derived from them.
#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_figures_of_the_whole_library_are_measured() {
    let root = project_root();
    let mut books: Vec<PathBuf> = std::fs::read_dir(root.join("data").join("input"))
        .unwrap_or_else(|cause| panic!("data/input/: {cause}"))
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("pdf")))
        .collect();
    books.sort();

    let started = std::time::Instant::now();
    let mut plates = 0usize;
    let mut traveling = 0usize;
    let mut bytes = 0usize;
    let mut unreadable: Vec<String> = Vec::new();
    for book in &books {
        let name = book.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // A book the library cannot read contributes nothing and is **named**, not panicked on: the CLI's
        // `figures::catalogue` prints `! figures: …` on exactly this case, which is `00282`'s rule applied
        // to the leg rather than to a pipeline.
        let catalog = match plates::Catalog::open(book) {
            Ok(catalog) => catalog,
            Err(cause) => {
                unreadable.push(name.clone());
                println!("  {name}: not readable — {cause}");
                continue;
            }
        };
        let held = catalog.plates().len();
        let mut carried = 0usize;
        for plate in catalog.traveling() {
            let png = catalog.png(plate).unwrap_or_else(|cause| panic!("{}: {cause}", plate.name()));
            bytes += png.len();
            carried += 1;
        }
        plates += held;
        traveling += carried;
        println!("  {name}: {held} plate(s), {carried} traveling");
    }

    println!(
        "  library: {} book(s), {} plate(s), {} traveling, {} bytes ({:.2} GiB), {:.0} s",
        books.len() - unreadable.len(),
        plates,
        traveling,
        bytes,
        bytes as f64 / (1024.0 * 1024.0 * 1024.0),
        started.elapsed().as_secs_f64()
    );
    for name in &unreadable {
        println!("  not readable: {name}");
    }
}

fn page_of(root: &Path, book: &str, page: u32) -> pdfium_render::prelude::PdfPage<'static> {
    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("{book}: the Pdfium library is not bound: {cause}"));
    let document = pdfium
        .load_pdf_from_file(&root.join("data").join("input").join(book), None)
        .unwrap_or_else(|cause| panic!("{}: {cause}", book));
    document
        .pages()
        .get(page as i32 - 1)
        .unwrap_or_else(|cause| panic!("{} page {page}: {cause}", book))
}

#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_archived_artefact_is_a_png_of_the_size_the_plate_claims() {
    let root = project_root();
    let book = "Netter Atlas of Human Anato_ .pdf";
    let catalog = plates::Catalog::open(&root.join("data").join("input").join(book))
        .unwrap_or_else(|cause| panic!("{book}: {cause}"));

    let figure = catalog
        .traveling()
        .find(|plate| plate.page == 184)
        .unwrap_or_else(|| panic!("page 184 carries no traveling plate — `00286` step 2 looked at *Table 2.12*"));

    let png = catalog.png(figure).unwrap_or_else(|cause| panic!("the plate would not encode: {cause}"));
    assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a], "the artefact is a PNG");

    let decoded = image::load_from_memory(&png).unwrap_or_else(|cause| panic!("the artefact decodes: {cause}"));
    assert_eq!(
        (decoded.width(), decoded.height()),
        (figure.width as u32, figure.height as u32),
        "the encoded artefact is the plate's own size",
    );
}

/// **Every** traveling plate in *Netter Atlas* is the size it claims, four bytes to the pixel.
///
/// `four_per_pixel` normalises the buffer and `Plate`'s contract is `width × height × 4`, so the whole book is
/// the check: the first pass failed on `p02317-00` (grey, tight) and then on `p02322-00` (grey, **padded
/// rows**), and a per-page test would have found neither. The first pass over the book is printed so the
/// measurement is on the record and not only in the assertion.
#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn every_traveling_plate_is_the_size_it_claims() {
    let root = project_root();
    let catalog = plates::Catalog::open(&root.join("data").join("input").join("Netter Atlas of Human Anato_ .pdf"))
        .unwrap_or_else(|cause| panic!("*Netter*: {cause}"));

    let mut checked = 0usize;
    let mut bytes = 0usize;
    for plate in catalog.traveling() {
        let picture = catalog.bytes(plate).unwrap_or_else(|cause| panic!("{}: {cause}", plate.name()));
        let claimed = plate.width as usize * plate.height as usize * 4;
        assert_eq!(
            picture.len(),
            claimed,
            "{} is {}×{} and came back with {} bytes, not {}",
            plate.name(),
            plate.width,
            plate.height,
            picture.len(),
            claimed
        );
        if checked < 3 {
            println!("  {} — {}×{} plate, {} bytes, as claimed", plate.name(), plate.width, plate.height, picture.len());
        }
        bytes += picture.len();
        checked += 1;
    }

    println!("  *Netter Atlas*: {} traveling plate(s), {} bytes", checked, bytes);
    assert!(checked > 0, "the book carries traveling plates — `00286` step 1 put 68 % of the library's in this one");
}

#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_objects_a_page_carries_are_named() {
    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("{cause}"));
    let document = pdfium
        .load_pdf_from_file(&project_root().join("data").join("input").join("Science of Everyday Things - Volume 2 - Real-Life Physics.pdf"), None)
        .unwrap_or_else(|cause| panic!("{cause}"));
    let pages = document.pages();
    for index in pages.as_range().take(6) {
        let page = pages.get(index).unwrap_or_else(|cause| panic!("{cause}"));
        let objects = page.objects();
        let range = objects.as_range();
        let mut named: Vec<String> = Vec::new();
        for position in range.clone() {
            named.push(match objects.get(position) {
                Ok(pdfium_render::prelude::PdfPageObject::Image(_)) => "image".to_string(),
                Ok(_) => "other".to_string(),
                Err(cause) => format!("err: {cause}"),
            });
        }
        println!(
            "page {}: {} object(s) — {} | classified {}",
            index + 1,
            range.len(),
            named.join(", "),
            plates::classify(&page, (index + 1) as u32).len()
        );
    }
}
