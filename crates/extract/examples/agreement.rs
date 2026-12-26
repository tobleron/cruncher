//! **Which layout classification agrees with the page** (task `00396`, the reader's measure).
//!
//! The reader, 2026-12-23, answering a three-way choice with a measurement instead of a pick: *"Test padlock + yolo
//! capability on some different PDFs to see which combo performs well."* The measure put to the reader and answered
//! (question 8) is **agreement with the page's own evidence** — spans, drawing, image objects — so the page is the
//! evidence the standard already puts first and the figure is the standard's and not a new one.
//!
//! ## What is measured, and what is not
//!
//! [`agreement::of`] answers the share of a page's printed lines that a region of the classification covers. **Drawing
//! is read by no leg today** (`get_drawings` has no hit in the workspace) and the image objects carry no position, so
//! the figure is over **spans** — the one of the three named sources that is positioned — and the image counts are
//! printed beside it rather than folded into it.
//!
//! **Both classifiers read the same render of the same page**, at the same scale, and both sets of boxes are reduced
//! by [`layout::to_points`] — one function, not two copies of the arithmetic. That is what makes the two figures
//! comparable rather than two readings of different pages.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   DATA_CRUNCHER_LAYOUT_MODEL=portable_tools/models/inference.onnx \
//!   cargo run -p extract --release --example agreement -- data/archive/<entry>/original.pdf
//! ```
//!
//! **Exit code: `0`** when every book was read; a book that will not load or read is named and stops, the way the
//! other measurement examples do.

use std::path::PathBuf;

use extract::engine::{agreement, layout, native, read, structure::typography::LineFacts};
use ocr::{rgb, Element, Layout, Yolo};
use pdfium_render::prelude::PdfRenderConfig;

/// **The render scale**, the same default the layout leg takes — the measured pipeline build is at 2.0, and page 9 of
/// the reference book renders to **1 241 × 1 582** px there and to **620 × 791** at 1.0.
const DEFAULT_SCALE: f32 = 2.0;

/// One book's figures, both classifications side by side.
struct Book {
    name: String,
    pages: usize,
    lines: usize,
    images: usize,
    first: Reading,
    second: Reading,
}

/// One classification's figures over one book.
struct Reading {
    /// Regions returned, over the whole book.
    regions: usize,
    /// The share of the printed lines a region covers, averaged over the pages that carry lines.
    share: f64,
    /// Pages the book was measured over, which is the pages that carry lines.
    pages: usize,
    /// The label the reader's own figure names for this classifier — `paragraph_title` for the first,
    /// `Section-header` for the second.
    sub_titles: usize,
    /// **The labels the classification returned, most first** — the histogram is what tells a decode problem from a
    /// confidence bar: a leg reading the wrong channel returns one label for every region, and a bar set too high
    /// returns the whole vocabulary thinned out.
    labels: Vec<(String, usize)>,
}

fn main() {
    let paths: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();

    if paths.is_empty() {
        panic!("passing one or more PDFs: cargo run -p extract --example agreement -- <pdf>…");
    }

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let scale = std::env::var("DATA_CRUNCHER_LAYOUT_DPI")
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(DEFAULT_SCALE);

    for path in &paths {
        let document = pdfium
            .load_pdf_from_file(path, None)
            .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

        let evidence = read::read(&document).unwrap_or_else(|cause| panic!("{} would not read: {cause}", path.display()));

        let first = Layout::open(ocr::weights()).unwrap_or_else(|cause| panic!("the first classifier would not open: {cause}"));
        let mut second = Yolo::open(ocr::yolo_weights()).unwrap_or_else(|cause| panic!("the second classifier would not open: {cause}"));

        let mut first_pages: Vec<Vec<Element>> = Vec::new();
        let mut second_pages: Vec<Vec<Element>> = Vec::new();

        let available = document.pages();

        for page in &evidence.lines {
            let index = page.page as i32;

            let pdf_page = available
                .get(index)
                .unwrap_or_else(|cause| panic!("page {} would not load: {cause}", page.page + 1));

            let config = PdfRenderConfig::new()
                .set_target_width((pdf_page.width().value * scale) as i32)
                .set_target_height((pdf_page.height().value * scale) as i32);

            let bitmap = pdf_page
                .render_with_config(&config)
                .unwrap_or_else(|cause| panic!("page {} would not render: {cause}", page.page + 1));

            let width = bitmap.width().max(0) as usize;
            let height = bitmap.height().max(0) as usize;
            let pixels = rgb(&bitmap.as_rgba_bytes());

            // **The same render, both classifiers, and one conversion** — the reason the two figures are comparable.
            // **The elements are held and not looked up** (recurring `00008`, run of 2026-12-27). Both were pushed
            // and then reached with `first_pages.last().unwrap()` in the same iteration, which is safe only because
            // the push happened — an `Option` unwrapped on a value that is already in hand. The two locals are the
            // values, and `dump` takes slices of them.
            let first_elements: Vec<Element> = first
                .read(width, height, &pixels, (page.page + 1) as u32)
                .unwrap_or_else(|cause| panic!("page {} would not be read by the first: {cause}", page.page + 1))
                .elements
                .iter()
                .map(|element| points(element, scale))
                .collect();
            let second_elements: Vec<Element> = second
                .read(width, height, &pixels, (page.page + 1) as u32)
                .unwrap_or_else(|cause| panic!("page {} would not be read by the second: {cause}", page.page + 1))
                .elements
                .iter()
                .map(|element| points(element, scale))
                .collect();

            first_pages.push(first_elements.clone());
            second_pages.push(second_elements.clone());

            // **The boxes themselves**, when asked for (`DATA_CRUNCHER_REGIONS=<pages>`). A share of agreement says a
            // classification covers the page; it does not say *what* it covered it with, and one region covering the
            // whole page scores the same as a dozen that box the prose. So the boxes are printed in points and the
            // page's own dimensions beside them.
            if let Some(limit) = dump_pages() {
                if page.page < limit {
                    dump(
                        page.page + 1,
                        width,
                        height,
                        first_elements.as_slice(),
                        second_elements.as_slice()
                    );
                }
            }
        }

        let lines: Vec<&[LineFacts]> = evidence.lines.iter().map(|page| page.lines.as_slice()).collect();

        let book = Book {
            name: path.file_stem().map_or_else(|| path.display().to_string(), |stem| stem.to_string_lossy().into_owned()),
            pages: evidence.lines.len(),
            lines: lines.iter().map(|page| page.len()).sum(),
            images: evidence.pages.iter().map(|page| page.images).sum(),
            first: reading(&first_pages, &lines, "paragraph_title"),
            second: reading(&second_pages, &lines, "Section-header"),
        };

        report(&book);
    }
}

/// **How many pages to dump the boxes of**, from `DATA_CRUNCHER_REGIONS`, and `None` when it says nothing.
fn dump_pages() -> Option<usize> {
    std::env::var("DATA_CRUNCHER_REGIONS")
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .filter(|count| *count > 0)
}

/// **One page's regions, both classifications, in points** — the boxes behind a share.
fn dump(page: usize, width: usize, height: usize, first: &[Element], second: &[Element]) {
    println!("\n-- page {page}, rendered {width}×{height} px");

    for (name, regions) in [("First", first), ("Second", second)] {
        println!("   {name}: {} regions", regions.len());

        for region in regions {
            println!(
                "     {:<18} score {:.3}   x {:.1}  y {:.1}  right {:.1}  bottom {:.1}",
                region.label, region.score, region.x, region.y, region.right, region.bottom
            );
        }
    }
}

/// **A classification's boxes in points**, by the one function the layout leg uses.
fn points(element: &Element, scale: f32) -> Element {
    let (x, y, right, bottom) = layout::to_points(element, scale);

    Element { label: element.label.clone(), score: element.score, x, y, right, bottom }
}

/// **One classification's figures over one book**, measured over the pages that carry lines.
fn reading(pages: &[Vec<Element>], lines: &[&[LineFacts]], sub_title: &str) -> Reading {
    let (share, measured) = agreement::over(pages.iter().zip(lines).map(|(regions, page)| (regions.as_slice(), *page)));

    let mut counts: Vec<(String, usize)> = Vec::new();

    for element in pages.iter().flatten() {
        match counts.iter_mut().find(|(label, _)| *label == element.label) {
            Some((_, seen)) => *seen += 1,
            None => counts.push((element.label.clone(), 1)),
        }
    }

    counts.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));

    Reading {
        regions: pages.iter().map(Vec::len).sum(),
        share,
        pages: measured,
        sub_titles: pages.iter().flatten().filter(|element| element.label == sub_title).count(),
        labels: counts,
    }
}

/// **The figures, side by side** — the reader's measure and the counts the task already recorded.
fn report(book: &Book) {
    println!("\n============================================================");
    println!("  Layout agreement — {}", book.name);
    println!("============================================================");
    println!("  Pages read:               {}", book.pages);
    println!("  Printed lines:            {}", book.lines);
    println!("  Image objects:            {}", book.images);
    println!("{:>24} {:>14} {:>14}", "", "First", "Second");
    println!("  {:<22} {:>14} {:>14}", "Agreement with the page", percent(book.first.share), percent(book.second.share));
    println!("  {:<22} {:>14} {:>14}", "Regions returned", book.first.regions, book.second.regions);
    println!("  {:<22} {:>14} {:>14}", "Sub-title equivalent", book.first.sub_titles, book.second.sub_titles);
    println!("  {:<22} {:>14} {:>14}", "Pages measured", book.first.pages, book.second.pages);
    println!("============================================================");

    for (name, reading) in [("First", &book.first), ("Second", &book.second)] {
        println!("  {name}: {} labels firing", reading.labels.len());

        for (label, seen) in reading.labels.iter().take(12) {
            println!("    {:<22} {:>7}", label, seen);
        }
    }

    println!("============================================================");
}

fn percent(share: f64) -> String {
    format!("{:.1} %", share * 100.0)
}