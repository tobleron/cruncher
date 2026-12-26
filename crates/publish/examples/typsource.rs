//! The printed edition's own source, written out, and the compiler's own answer.
//!
//! `build_pdf` compiles the book in memory, so a Typst diagnostic names a line of a source that nothing on disk
//! holds — measured: *Britannica Volume 7, first 100 pages* fails with `unclosed delimiter @line 490` and the entry's
//! `book.adoc` line 490 is a heading, so the two cannot be read against each other. This writes the source the
//! compiler is handed, so the line it names can be read, and prints the diagnostic's own span so the number is read
//! as what it is and not as a line.
//!
//! ```bash
//! cargo run -p publish --offline --example typsource -- <entry>/book.adoc .tmp/book.typ
//! ```

use std::path::PathBuf;

fn main() {
    let input = PathBuf::from(std::env::args().nth(1).expect("an AsciiDoc book"));
    let output = PathBuf::from(std::env::args().nth(2).expect("an output path"));

    let adoc = std::fs::read_to_string(&input).unwrap_or_else(|cause| panic!("{} would not read: {cause}", input.display()));
    let converted = publish::pdf::convert(&adoc);

    std::fs::write(&output, &converted).unwrap_or_else(|cause| panic!("writing {}: {cause}", output.display()));
    println!("{} lines -> {}", converted.lines().count(), output.display());

    for (message, kind) in publish::pdf::diagnostics(&converted) {
        println!("{message} | span {kind}");
    }

    // A prefix, so the search can bisect: the first N lines compiled on their own.
    if let Ok(prefix) = std::env::var("TYP_PREFIX_LINES") {
        let keep: usize = prefix.parse().expect("TYP_PREFIX_LINES is a count of lines");
        let cut: String = converted.lines().take(keep).collect::<Vec<_>>().join("\n");
        let answer = publish::pdf::diagnostics(&cut);
        println!("first {keep} lines: {}", if answer.is_empty() { "compiles".to_string() } else { answer.iter().map(|(m, _)| m.clone()).collect::<Vec<_>>().join("; ") });
    }
}