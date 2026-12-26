//! What the library's pages carry as decoration (task `00382`): the reader's guarantee names underline and
//! strike-through, and the reader chose to read the flag **now** (2026-12-21, question 4) — so the first fact is
//! whether any page prints either.
//!
//! **Why this is a measurement and not a code change.** Pdfium carries underline and strike-out as **annotations**
//! (`pdfium-render-0.9.7/src/pdf/document/page/annotation.rs:98`), and the character attributes the reading leg
//! takes are size, weight and slant (`engine/read.rs:151`) — no decoration among them. So a page's underline in a
//! scanned or typeset book may be an annotation, a drawn rule, or nothing, and the three are not the same fact.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example decoration -- data/archive/<entry>/original.pdf
//! ```

use std::path::PathBuf;

use extract::engine::native;
use pdfium_render::prelude::PdfPageAnnotation;

fn main() {
    let paths: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() {
        panic!("passing one or more PDFs: cargo run -p extract --example decoration -- <pdf>…");
    }

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));

    for path in &paths {
        let document = pdfium
            .load_pdf_from_file(path, None)
            .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

        let mut underline = 0usize;
        let mut strikeout = 0usize;
        let mut squiggly = 0usize;
        let mut highlight = 0usize;
        let mut links = 0usize;
        let mut other = 0usize;
        let mut pages = 0usize;

        for index in document.pages().as_range() {
            pages += 1;
            let page = document
                .pages()
                .get(index)
                .unwrap_or_else(|cause| panic!("page {} would not load: {cause}", index + 1));

            for annotation in page.annotations().iter() {
                match annotation {
                    PdfPageAnnotation::Underline(_) => underline += 1,
                    PdfPageAnnotation::Strikeout(_) => strikeout += 1,
                    PdfPageAnnotation::Squiggly(_) => squiggly += 1,
                    PdfPageAnnotation::Highlight(_) => highlight += 1,
                    PdfPageAnnotation::Link(_) => links += 1,
                    _ => other += 1,
                }
            }
        }

        println!(
            "{}  {} pages  underline {underline}  strikeout {strikeout}  squiggly {squiggly}  highlight {highlight}  links {links}  other {other}",
            path.file_name().unwrap_or_default().to_string_lossy(),
            pages
        );
    }
}