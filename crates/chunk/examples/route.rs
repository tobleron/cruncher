//! The chunk route over a page range of a real book (task `00288`).
//!
//! The reader asked to see the route in real action rather than to be told about it: *"Ok, now in order to
//! make sure that this technique is working I want to see it in real action over the 'Science of Everyday
//! things' book to see actual chunks in this pipeline method."* So this prints what the route produces and
//! counts what the reader's rules bind, over the pages named.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=… cargo run -p chunk --example route -- --pages 36-37
//! ```
//!
//! **What is handed over and what is computed.** The page range and the title are the three facts the
//! sample's one temp-0 request supplied; everything else — the margin head, the furniture, the paragraph
//! breaks from the page's indents, the run-in titles promoted to `##`, the hyphens closed, the chunk closed
//! on a sentence — is the route's own.

use std::path::{Path, PathBuf};

use chunk::{chunk::for_paged, sentences, StructureEntry};

/// The book the sample was taken from. A second one is named by `--book <file in data/input/>`.
const BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

/// The strings the reader's rules put at **zero** in a chunk.
const FORBIDDEN: [&str; 4] = ["PAGE BREAK", "Unstructured", "title_generated", "Title added by the pipeline"];

fn main() {
    let pages = parse_pages(std::env::args().skip(1));
    let book = book_argument();
    let source = project_root().join("data").join("input").join(&book);

    let pdfium = extract::engine::native::pdfium().unwrap_or_else(|cause| {
        eprintln!("the Pdfium library is not bound: {cause}");
        eprintln!("DATA_CRUNCHER_PDFIUM names it, and _python_scripts/setup.sh exports it when it finds one.");
        std::process::exit(2);
    });
    let document = pdfium
        .load_pdf_from_file(&source, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", book));

    let mut evidence = extract::engine::read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));
    extract::engine::folios::apply(&mut evidence.pages);
    extract::engine::indents::apply(&mut evidence.pages, &evidence.lines);

    // **The whole book, and the entry narrows it** — not the other way round. The furniture is counted over
    // the pages a document carries, so a document narrowed to two pages sees a two-page book and no
    // footer clears the bar; the pipeline hands `for_paged` the whole extraction and the entry's page range
    // selects, which is what this reproduces.
    let first = pages.first().copied().unwrap_or(1);
    let last = pages.last().copied().unwrap_or(first);

    let extraction = extract::Extraction {
        format: ".pdf".to_string(),
        paged: true,
        page_count: evidence.pages.len() as u32,
        pages: extract::engine::page_texts(&evidence.pages),
        outline: Vec::new(),
        sections: Vec::new(),
    };

    // The three facts the sample's one request supplied: the range, the title, and the part the book
    // prints above it. The route decides everything else. **`--title` and `--part` take them, so a second
    // book can be run over without editing this file** — a book whose front matter carries no outline and no
    // headings is the case that decides whether the route works universally, and hard-coding one book's
    // title and part made that case unrunnable.
    let entries = vec![StructureEntry {
        title: title_argument(),
        level: 1,
        start_page: first,
        end_page: last,
        page_range: format!("{first}-{last}"),
        outline_headings: part_argument(),
        content: None,
        generated: true, front_matter: false,
    }];

    let chunks = for_paged(&extraction, &entries, &[], &[], chunk::syntax::Form::Markdown, &chunk::descriptions::Descriptions::empty());

    for chunk in &chunks {
        println!("{}", chunk.content);
        println!();
        println!("---- {}", chunk.name);
        println!("  headings:    {}", headings_of(chunk));
        println!("  paragraphs:  {}", paragraphs_of(chunk));
        println!("  characters:  {}", chunk.content.chars().count());
        for forbidden in FORBIDDEN {
            println!("  {:<13}{}", forbidden, chunk.content.matches(forbidden).count());
        }
        println!("  closes on a sentence: {}", sentences::closes_on_a_sentence(&chunk.content));
    }
}

fn headings_of(chunk: &chunk::Chunk) -> usize {
    chunk.content.lines().filter(|line| line.starts_with("## ")).count()
}

fn paragraphs_of(chunk: &chunk::Chunk) -> usize {
    chunk
        .content
        .split("\n\n")
        .map(str::trim)
        .filter(|block| !block.is_empty())
        .filter(|block| !block.starts_with('#') && !block.starts_with('*'))
        .count()
}

/// `--book <file>`, defaulting to the book the sample was taken from.
fn book_argument() -> String {
    flag("--book").unwrap_or_else(|| BOOK.to_string())
}

/// `--title <name>`, defaulting to the title the sample's one request named.
fn title_argument() -> String {
    flag("--title").unwrap_or_else(|| "Conservation Laws of Mass".to_string())
}

/// `--part "A · B"`, `·`-separated, defaulting to the part *Science of Everyday Things* prints above the
/// sample's pages. **Empty by default is not the case**: a book whose front matter carries no outline takes
/// no part line, and that is what `--part ""` runs.
fn part_argument() -> Vec<String> {
    match flag("--part") {
        Some(list) => list.split('·').map(str::trim).filter(|part| !part.is_empty()).map(str::to_string).collect(),
        None => vec!["General Concepts".to_string(), "Conservation Laws".to_string()],
    }
}

/// The value of a flag, or `None` when it was not given.
fn flag(name: &str) -> Option<String> {
    let mut arguments = std::env::args().skip(1).peekable();

    while let Some(argument) = arguments.next() {
        if argument == name {
            return arguments.next();
        }
    }

    None
}

/// `--pages 36-37`, or `--pages 36-38,40-41`.
fn parse_pages(arguments: impl Iterator<Item = String>) -> Vec<u32> {
    let mut collected: Vec<u32> = Vec::new();
    let mut arguments = arguments.peekable();

    while let Some(argument) = arguments.next() {
        if argument != "--pages" {
            continue;
        }
        let Some(specification) = arguments.next() else {
            eprintln!("--pages takes a range, as in --pages 36-37");
            std::process::exit(2);
        };
        for stretch in specification.split(',') {
            let mut bounds = stretch.split('-').flat_map(str::parse::<u32>);
            match (bounds.next(), bounds.next()) {
                (Some(first), Some(last)) => collected.extend(first..=last),
                (Some(page), None) => collected.push(page),
                _ => {
                    eprintln!("--pages {stretch} is not a page range");
                    std::process::exit(2);
                }
            }
        }
    }

    collected.sort_unstable();
    collected.dedup();
    collected
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}