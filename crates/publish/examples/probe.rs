//! Write a small AsciiDoc file out as a PDF with the project's own route (task `00373`).
//!
//! Usage: `cargo run -p publish --example probe -- <in.adoc> <out.pdf>`
//!
//! The measurement instrument for the reader's remark, 2026-12-21: *"some links of the PDF page went out of the white
//! borders to infinity"* from an Asciidoc export. The question is whether the Rust route — Typst — carries the same
//! defect, because if it does the problem is in the links the book carries and not in the converter.

use std::path::PathBuf;

fn main() {
    let input = PathBuf::from(std::env::args().nth(1).expect("an adoc file"));
    let output = PathBuf::from(std::env::args().nth(2).expect("an output path"));

    let adoc = std::fs::read_to_string(&input).expect("read the file");

    match publish::pdf::build_pdf(&adoc, input.parent().unwrap_or(std::path::Path::new("."))) {
        Ok(bytes) => {
            std::fs::write(&output, &bytes).expect("write the pdf");
            println!("OK {} bytes -> {}", bytes.len(), output.display());
        }
        Err(cause) => println!("ERR {cause}"),
    }
}