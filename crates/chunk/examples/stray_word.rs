//! The stray word on page 276 of *Science of Everyday Things* (`00405`, criterion 3).
//!
//! The page's opening text line is `CYCLES AND FREQUENCY. A Resonance`: the running head `Resonance` is fused
//! to the **end** of the line, behind the run-in title and the body's first word. The question this probe
//! answers is whether the book's own running-head set carries `Resonance`, and whether [`RunningHeads::strip`]
//! takes it off — with the furniture set the route itself builds, titles taken off as the route takes them off.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p chunk --release --example stray_word -- \
//!   "data/input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf" [--pages 276-279]
//! ```

use std::ops::RangeInclusive;
use std::path::PathBuf;

use chunk::{prose, regions};
use extract::engine::native;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let path = arguments
        .iter()
        .find(|argument| argument.ends_with(".pdf"))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("passing the PDF: … --example stray_word -- <pdf> [--pages N-M]"));

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));
    let mut evidence = extract::engine::read::read(&document)
        .unwrap_or_else(|cause| panic!("{} would not read: {cause}", path.display()));

    // The route's own order: the layout leg, then the derivations.
    extract::engine::layout::apply(&document, &mut evidence.pages)
        .unwrap_or_else(|cause| panic!("the layout leg failed: {cause}"));
    extract::engine::folios::apply(&mut evidence.pages);
    extract::engine::indents::apply(&mut evidence.pages, &evidence.lines);
    extract::engine::columns::apply(&mut evidence.pages, &evidence.lines);

    let pages = evidence.pages;
    let page_texts: Vec<&str> = pages.iter().map(|page| page.text.as_str()).collect();
    let heads: Vec<Vec<String>> = pages
        .iter()
        .map(|page| {
            page.regions
                .iter()
                .filter(|region| region.label.as_str() == "doc_title")
                .map(|region| region.text.clone())
                .collect()
        })
        .collect();
    let furniture = prose::Furniture::from_book(&page_texts, &heads);

    // Two probes, so a refusal says which half failed: the shape is absent, or the strip's own gates refused.
    println!(
        "probe, head at the front: {:?}",
        furniture.fused.strip("Resonance the cycle of oscillation involves movement")
    );
    println!(
        "probe, head at the end:   {:?}",
        furniture.fused.strip("a cycle of oscillation involves movement from a Resonance")
    );

    for page in &pages {
        if !range.contains(&page.n) {
            continue;
        }

        let lines: Vec<&str> = page.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let page_text = extract::PageText {
            baseline_columns: false,
            n: page.n,
            text: page.text.clone(),
            ocr: page.ocr,
            images: page.images,
            folio: page.folio.clone(),
            indents: page.indents.clone(),
            columns: page.columns.clone(),
            regions: page.regions.clone(),
            edges: page.edges.clone(),
            spans: Vec::new(),
        };
        let titles = regions::titles(&page_text, &furniture);
        let without = furniture.without_titles(&titles);

        println!("== page {} ==  titles {titles:?}", page.n);
        for (position, line) in lines.iter().enumerate().take(3) {
            println!("  [{position}] {line}");
            println!("      strip_at: {:?}", furniture.fused.strip_at(line, position));
            println!("      without:  {:?}", without.fused.strip_at(line, position));
        }
    }
}

fn range_of(arguments: &[String]) -> RangeInclusive<u32> {
    let position = arguments.iter().position(|argument| argument == "--pages");
    let Some(value) = position.and_then(|index| arguments.get(index + 1)) else {
        return 1..=u32::MAX;
    };

    let mut parts = value.split('-');
    let from: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(1);
    let to: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(from);

    from..=to
}
