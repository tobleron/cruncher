//! The page's elements as the layout model reads them (task `00322`).
//!
//! The diagnostic beside `geometry`: `geometry` prints the text layer's own edges and sizes, and this one
//! prints **what the page is made of** — PP-DocLayoutV4's labelled regions over the page's pixels, in the
//! order the model decodes them. The two together are the comparison the chunking leg is built on, because
//! `headings::classify` infers a heading from a line's left edge and a repeated shape, and the model reads
//! it from where it sits.
//!
//! **The page is read from its picture, not from its text.** Nothing here goes through
//! `FPDFText_GetBoundedText`, so the running head that fuses into the body on page 9 is a region the model
//! labels `header` and the first sentence is a region it labels `text`.
//!
//! ```bash
//! cargo run -p extract --example layout -- --pages 9-11
//! cargo run -p extract --example layout -- --pages 1-365 --tally
//! ```

use std::path::{Path, PathBuf};

use extract::engine::native;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let tally = arguments.iter().any(|argument| argument == "--tally");
    let scale = number_of(&arguments, "--scale").unwrap_or(2.0);

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    // `--apply` runs the **wiring** rather than the session: `engine::layout::apply` over a slice of the
    // read's pages, which is what `crates/extract` does on a real run. The slice is the point — it maps
    // position to page index, so a twelve-page slice reads pages 1–12 and proves the leg fires in seconds
    // instead of the minutes a whole book costs.
    if arguments.iter().any(|argument| argument == "--apply") {
        let mut pages = evidence_of(&document, &range);
        apply_over(&document, &mut pages, range);
        return;
    }

    let weights = ocr::weights();
    let layout = ocr::Layout::open(weights.clone())
        .unwrap_or_else(|cause| panic!("{} would not build: {cause}", weights.display()));

    let mut labels: Vec<(String, usize)> = Vec::new();
    let mut ordered = 0;
    let mut read_pages = 0;

    for (index, pdf_page) in document.pages().iter().enumerate() {
        let number = (index + 1) as u32;
        if !range.contains(&number) {
            continue;
        }

        let config = pdfium_render::prelude::PdfRenderConfig::new()
            .set_target_width((pdf_page.width().value * scale) as i32)
            .set_target_height((pdf_page.height().value * scale) as i32);

        let bitmap = pdf_page
            .render_with_config(&config)
            .unwrap_or_else(|cause| panic!("page {number} would not render: {cause}"));

        let width = bitmap.width().max(0) as usize;
        let height = bitmap.height().max(0) as usize;

        let page = layout
            .read(width, height, &ocr::rgb(&bitmap.as_rgba_bytes()), number)
            .unwrap_or_else(|cause| panic!("page {number} would not be read: {cause}"));

        read_pages += 1;
        ordered += usize::from(page.reading_order);

        if tally {
            for element in &page.elements {
                count(&mut labels, element.label.clone());
            }
            continue;
        }

        println!(
            "== page {number} ==  {} regions{}  {}×{}",
            page.elements.len(),
            if page.reading_order { ", in reading order" } else { "" },
            width,
            height
        );

        for element in &page.elements {
            println!(
                "  {:>20}  {:>7.1} {:>7.1} {:>7.1} {:>7.1}  {:.3}",
                element.label, element.x, element.y, element.right, element.bottom, element.score
            );
        }
    }

    if tally {
        println!("read {read_pages} pages, {ordered} of them in the model's reading order");
        for (label, count) in labels {
            println!("  {:>20}  {:>6} regions", label, count);
        }
        return;
    }

    println!("read {read_pages} pages, {ordered} of them in the model's reading order");
}

/// The read's pages, narrowed to `range`, as the wiring takes them.
fn evidence_of(
    document: &pdfium_render::prelude::PdfDocument<'_>,
    range: &std::ops::RangeInclusive<u32>,
) -> Vec<extract::engine::map::PageFacts> {
    let evidence = extract::engine::read::read(document)
        .unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    evidence.pages.into_iter().filter(|page| range.contains(&page.n)).collect()
}

/// Run the leg over the slice and report what every page received.
fn apply_over(
    document: &pdfium_render::prelude::PdfDocument<'_>,
    pages: &mut [extract::engine::map::PageFacts],
    range: std::ops::RangeInclusive<u32>,
) {
    extract::engine::layout::apply(document, pages)
        .unwrap_or_else(|cause| panic!("the layout leg failed: {cause}"));

    let policy = extract::engine::layout::Policy::from_environment();
    println!(
        "the leg resolved {} — present: {}",
        policy.weights.display(),
        policy.weights.is_file()
    );

    let mut read_pages = 0;
    let mut regions = 0;
    let detail = std::env::args().any(|argument| argument == "--regions");

    for page in pages.iter().filter(|page| range.contains(&page.n)) {
        read_pages += usize::from(!page.regions.is_empty());
        regions += page.regions.len();
        println!(
            "  page {} — {} regions{}",
            page.n,
            page.regions.len(),
            if page.regions.is_empty() { ", none" } else { "" }
        );

        if detail {
            for region in &page.regions {
                let carried: String = region.text.trim().chars().take(72).collect();
                println!(
                    "    {:>20}  x {:>6.1}  y {:>6.1}  {:.3}  {}",
                    region.label, region.x, region.y, region.score, carried
                );
            }
        }
    }

    println!("{read_pages} of {} pages carry regions, {} regions between them", pages.len(), regions);
}

fn count(tally: &mut Vec<(String, usize)>, label: String) {
    match tally.iter_mut().find(|(seen, _)| *seen == label) {
        Some((_, count)) => *count += 1,
        None => tally.push((label, 1)),
    }
}

fn range_of(arguments: &[String]) -> std::ops::RangeInclusive<u32> {
    let position = arguments.iter().position(|argument| argument == "--pages");
    let Some(value) = position.and_then(|index| arguments.get(index + 1)) else {
        return 1..=u32::MAX;
    };

    let mut parts = value.split('-');
    let from: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(1);
    let to: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(from);

    from..=to
}

/// `--<flag> <value>`, a float. Absent or unparseable is `None` rather than a panic, so a diagnostic can
/// be run with a flag it does not carry. `f32` because `PdfPage::width().value` is one.
fn number_of(arguments: &[String], flag: &str) -> Option<f32> {
    arguments
        .iter()
        .position(|argument| argument == flag)
        .and_then(|index| arguments.get(index + 1))
        .and_then(|value| value.trim().parse().ok())
}

const REFERENCE_BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

/// `--book <name>`, defaulting to the reference book.
fn book_of(arguments: &[String]) -> String {
    arguments
        .iter()
        .position(|argument| argument == "--book")
        .and_then(|index| arguments.get(index + 1))
        .map(String::as_str)
        .unwrap_or(REFERENCE_BOOK)
        .to_string()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}