//! `cargo run -p chunk --example asciidoc_check -- <file>` — the produced AsciiDoc read back with a parser.
//!
//! **Why this exists, and the reader's own request** (`00336`, 2026-12-19: *"maybe you need a rust asciidoc parser
//! to install so that you can review your own produced asciidoc, if so then do it"*). The pipeline **writes**
//! AsciiDoc by building strings, so nothing in the product parses it (`crates/chunk/src/syntax.rs`), and this is the
//! review leg that reads the output back — with `asciidoc-parser`, a **dev-dependency and never in the pipeline**.
//!
//! It reports the document's own header, its section levels and its warnings, which is what a reader of the file can
//! check: whether the title parsed, whether the section levels run in order, and whether the parser saw anything it
//! could not read.

use std::path::PathBuf;

use asciidoc_parser::blocks::{BlockSelector, FindBlocks};
use asciidoc_parser::parser::Parser;

fn main() {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("docs/base_book.adoc"));

    let text = std::fs::read_to_string(&path).unwrap_or_else(|cause| panic!("reading {}: {cause}", path.display()));

    let mut parser = Parser::new();
    let document = parser.parse(&text);

    println!("{}", path.display());
    println!("  title:      {}", document.doctitle().unwrap_or("(none)"));
    println!("  authors:    {}", document.authors().len());
    println!("  toc:        levels {}", document.toc_levels());

    // **The section levels are read off the source and not out of the document**, because the reader's own check is
    // whether the headings run in order from the biggest to the smallest, and that is a fact about the file.
    //
    // **Every heading is read, and the guard that kept only the largest was the bug.** `!trimmed.starts_with("==")`
    // excluded every deeper level, so the list could only ever hold ones and reported `[1, 1, 1, 1, 1, 1]` for a file
    // carrying five levels — which read as the document collapsing its headings and was the tool reading none of them.
    // A block delimiter is `====` with nothing after it, and a heading is `==== Title`, so the space decides it.
    let mut levels: Vec<usize> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();

        let marks = trimmed.chars().take_while(|character| *character == '=').count();
        let rest = &trimmed[marks..];

        if marks > 0 && rest.starts_with(' ') && !rest.trim().is_empty() {
            levels.push(marks);
        }
    }
    println!("  section levels seen: {:?}", levels);

    let blocks = document.find_blocks(&BlockSelector::new().traverse_documents(true)).count();
    println!("  blocks:     {blocks}");

    let warnings: Vec<_> = document.warnings().collect();
    println!("  warnings:   {}", warnings.len());
    for warning in warnings.iter().take(10) {
        println!("    {warning:?}");
    }
}