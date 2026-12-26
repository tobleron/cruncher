//! One page's own lines, each with the size the page sets it at (task `00374`).
//!
//! Usage: `cargo run -p chunk --example sizes -- <pdf> <first> <last>`
//!
//! The measurement instrument for the front matter's fused display lines. A cover page prints its title at one size
//! and its imprint at another, and the run test reads a page's body off the page's own text — so what the page is set
//! in has to be visible before the rule can be judged.

use std::path::PathBuf;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let source = PathBuf::from(arguments.first().cloned().expect("a PDF path"));
    let first: u32 = arguments.get(1).map_or(1, |value| value.parse().expect("a page"));
    let last: u32 = arguments.get(2).map_or(u32::MAX, |value| value.parse().expect("a page"));

    let pdfium = extract::engine::native::pdfium().unwrap_or_else(|cause| {
        eprintln!("the Pdfium library is not bound: {cause}");
        std::process::exit(2);
    });
    let document = pdfium
        .load_pdf_from_file(&source, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", source.display()));
    let evidence = extract::engine::read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    for page in evidence.pages.iter().filter(|page| page.n >= first && page.n <= last) {
        let lines: Vec<&str> = page.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let placed = chunk::spans::aligned(&lines, &page.spans);

        println!("== page {} — {} text lines, {} placed", page.n, lines.len(), placed.len());

        for (line, runs) in lines.iter().zip(placed.iter()) {
            let size = runs.iter().map(|span| span.size).fold(0.0f64, f64::max);
            println!("  {size:6.2}  {line}");
        }
    }
}