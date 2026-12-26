//! The source's own text layer, written out page by page (`00336`, the reader's default rule).
//!
//! The reader, 2026-12-24: *"Asciidoc being the canonical format DO NOT compare it with markdown AT ALL,
//! compare asciidoc directly with the pdfium output, and if the pdfium output is not clear, take a
//! screenshot of the PDF page and run it with model vision pass."* **No instrument did that.** Every example
//! in `crates/extract/examples/` prints a *derivation* of the page — labelled regions, edges and sizes,
//! folios, digests, run-in titles — and none writes the text the Pdfium library returns, so the comparison
//! the rule names had nothing to read against.
//!
//! **It writes what the library returns and nothing else**: no folio pass, no indent pass, no reordering.
//! The edition is compared against the source, and the source is this file.
//!
//! ```bash
//! cargo run -p extract --example text_dump -- data/archive/<entry>/original.pdf .tmp/source.txt
//! ```

use std::path::PathBuf;

fn main() {
    let input = PathBuf::from(std::env::args().nth(1).expect("a pdf"));
    let output = PathBuf::from(std::env::args().nth(2).expect("an output path"));

    let pdfium = extract::engine::native::pdfium()
        .unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let document = pdfium
        .load_pdf_from_file(&input, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", input.display()));

    let evidence = extract::engine::read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    let mut out = String::new();
    for (index, page) in evidence.pages.iter().enumerate() {
        // **The page marker is a comment**, so a reader comparing the file against the edition can tell a
        // page's text from a chapter's without the two running together.
        out.push_str(&format!("// page {}\n", index + 1));
        out.push_str(&page.text);
        out.push('\n');
    }

    std::fs::write(&output, &out).unwrap_or_else(|cause| panic!("writing {}: {cause}", output.display()));
    println!("{} pages, {} bytes -> {}", evidence.pages.len(), out.len(), output.display());
}