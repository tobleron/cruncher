//! The book's own vocabulary, measured over the whole book (task `00339` step 4).
//!
//! The measurement behind `chunk::tags::TAG_MIN_PAGES`, and the instrument that re-reads it. **The frequency bar
//! is a decision the reader has not made**, so the figures are printed for every bar rather than one of them being
//! argued from a constant — the standing rule this project keeps: a number is measured, not rounded into a claim.
//!
//! A dedicated example rather than a flag on `furniture`, because that file already carries nine diagnostics and
//! the split rule in `AGENTS.md` is about a file's long-term shape and not its first draft. This one reads the
//! book once and prints one table.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=<the directory holding libpdfium.*> \
//!   cargo run -p chunk --example tags -- --bar 6
//! ```

use std::path::{Path, PathBuf};

use chunk::tags;
use extract::engine::native;

/// The book beside the code, so the measurement runs on a fresh clone with no argument.
const DEFAULT_BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = book_of(&arguments);
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    // **The whole book is read, in the route's own order** — the same legs `for_paged` runs, so this measures the
    // pages the pipeline reads and not pages of its own. A vocabulary is a book-wide arithmetic, so no page can be
    // read on its own.
    let mut evidence = extract::engine::read::read(&document)
        .unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    extract::engine::layout::apply(&document, &mut evidence.pages)
        .unwrap_or_else(|cause| panic!("the layout leg failed: {cause}"));

    extract::engine::folios::apply(&mut evidence.pages);
    extract::engine::indents::apply(&mut evidence.pages, &evidence.lines);
    extract::engine::columns::apply(&mut evidence.pages, &evidence.lines);

    let pages = evidence.pages;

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

    let readings: Vec<(u32, &str)> = pages.iter().map(|page| (page.n, page.text.as_str())).collect();

    // **The head leg, measured** (task `00339`, the fourth leg of `prose_of`). The vocabulary reads a page's head
    // off the layout model's own `doc_title` labels and drops the ones the book prints on more than two pages, so
    // three figures decide whether the leg does anything on a book: how many pages the model labels, how many
    // distinct texts those are, and how many of them clear the bar. `Furniture::from_book` is the arithmetic
    // itself rather than a second copy of it, so the figure printed here is the figure `prose_of` acts on.
    let texts: Vec<&str> = pages.iter().map(|page| page.text.as_str()).collect();
    let labelled = pages
        .iter()
        .filter(|page| page.regions.iter().any(|region| region.label.as_str() == "doc_title"))
        .count();
    let printed: std::collections::HashSet<String> = pages
        .iter()
        .flat_map(|page| {
            page.regions
                .iter()
                .filter(|region| region.label.as_str() == "doc_title")
                .map(|region| region.text.to_lowercase())
        })
        .collect();
    let repeated = chunk::prose::Furniture::from_book(&texts, &heads).heads.len();

    println!(
        "== the model labels {} page(s) as a head, {} distinct text(s), {} of them print on more than two pages",
        labelled,
        printed.len(),
        repeated
    );

    // **The book's furniture taken out first**, by the same leg the chunk route takes — a footer prints on every
    // page and would otherwise be the most repeated word in the book.
    let prose = tags::prose_of(&readings, &heads);
    let readings: Vec<(u32, &str)> = prose.iter().map(|(number, text)| (*number, text.as_str())).collect();

    println!(
        "== {} page(s) read, {} of them carrying prose once the book's own furniture is taken out",
        pages.len(),
        prose.iter().filter(|(_, text)| !text.is_empty()).count()
    );

    let subjects: std::collections::HashSet<String> = prose
        .iter()
        .flat_map(|(_, text)| tags::tokens_of(text))
        .filter(|word| tags::is_subject(word))
        .collect();

    println!("== {} distinct subject term(s), before any bar is applied", subjects.len());

    for bar in [2, 3, 4, 5, 6, 8, 10, 15, 20, 25] {
        let named = tags::vocabulary_at(&readings, bar);

        println!(
            "  bar {bar:>2}: {} tag(s) — {} page citation(s) — {} of them multi-word",
            named.len(),
            named.iter().map(|tag| tag.pages.len()).sum::<usize>(),
            named.iter().filter(|tag| tag.term.contains(' ')).count()
        );
    }

    let bar = value_of(&arguments, "--bar").unwrap_or(tags::TAG_MIN_PAGES);
    let named = tags::vocabulary_at(&readings, bar);

    println!("== the {} tag(s) a bar of {bar} names, most of the book first", named.len());

    for tag in named.iter().take(value_of(&arguments, "--top").unwrap_or(30)) {
        println!("  {:<30} {:>4} page(s) {:>6} printing(s)", tag.term, tag.pages.len(), tag.count);
    }
}

/// **The book to read**: a path given on the command line, or the one beside the code.
///
/// The value of a flag is not a path, so the walk skips it — `--bar 6` would otherwise hand `6` to Pdfium.
fn book_of(arguments: &[String]) -> PathBuf {
    let mut position = 0;

    while position < arguments.len() {
        let argument = &arguments[position];

        if argument == "--bar" || argument == "--top" {
            position += 2;
            continue;
        }

        if !argument.starts_with("--") {
            return PathBuf::from(argument);
        }

        position += 1;
    }

    project_root().join("data").join("input").join(DEFAULT_BOOK)
}

/// **One figure given on the command line.**
fn value_of(arguments: &[String], flag: &str) -> Option<usize> {
    let position = arguments.iter().position(|argument| argument == flag)?;
    arguments.get(position + 1)?.parse().ok()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}