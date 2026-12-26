//! The page's own text lines beside their left edges (`00405`, criterion 3).
//!
//! The stray word on page 276 of *Science of Everyday Things* is a running head the text layer prints as its own
//! line — `Resonance` at x **504.9**, against a body margin of **66.6** — and the join puts it into the sentence.
//! The question the fix answers is how many lines a page carries that sit off every edge the page's body opens at,
//! so the measurement is taken on the same two fields the chunk reads: [`PageFacts::text`] and
//! [`PageFacts::edges`], zipped line by line. Where the two do not align the page is printed as one, because a rule
//! built on them cannot see it either.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example edge_lines -- \
//!   "data/input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf" [--pages 276-276]
//! ```

use std::path::PathBuf;

use extract::engine::{native, read};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let paths: Vec<PathBuf> = arguments
        .iter()
        .filter(|argument| argument.ends_with(".pdf"))
        .map(PathBuf::from)
        .collect();

    if paths.is_empty() {
        panic!("passing one or more PDFs: cargo run -p extract --release --example edge_lines -- <pdf>… [--pages 276-276]");
    }

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));

    for path in &paths {
        let document = pdfium
            .load_pdf_from_file(path, None)
            .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));
        let evidence = read::read(&document).unwrap_or_else(|cause| panic!("{} would not read: {cause}", path.display()));

        for page in &evidence.pages {
            if !range.contains(&page.n) {
                continue;
            }

            let lines: Vec<&str> = page.text.split('\n').collect();
            println!(
                "== page {} ==  columns {}  text lines {}  edges {}  spans {}  indents {}  regions {}",
                page.n,
                page.columns.len(),
                lines.len(),
                page.edges.len(),
                page.spans.len(),
                page.indents.len(),
                page.regions.len()
            );

            for (index, line) in lines.iter().enumerate() {
                let edge = page.edges.get(index).copied();
                match edge {
                    Some(edge) => println!("  {:>4}  {:>8.1}  {}", index + 1, edge, line),
                    None => println!("  {:>4}  {:>8}  {}", index + 1, "-", line),
                }
            }
        }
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
