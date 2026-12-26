//! Write the printed edition's Typst source out, without compiling it (task `00368`).
//!
//! Usage: `cargo run -p publish --example dump_typst -- <in.adoc> <out.typ>`
//!
//! **The instrument for a Typst diagnostic.** `build_pdf` reports the line a diagnostic lands on, and that line is
//! in the **converted** source — not in the AsciiDoc the reader can see — so the cause is read off this file rather
//! than guessed at from the book. Taken on 2026-12-24 over *Who Really Rules the World*, whose print failed on ten
//! labels that the canonical edition carries no mark for.

use std::path::PathBuf;

fn main() {
    let input = PathBuf::from(std::env::args().nth(1).expect("an adoc file"));
    let output = PathBuf::from(std::env::args().nth(2).expect("an output path"));

    let adoc = std::fs::read_to_string(&input).expect("read the file");
    let typst = publish::pdf::convert(&adoc);

    std::fs::write(&output, &typst).expect("write the typst");
    println!("{} bytes -> {}", typst.len(), output.display());
}