//! **One page range, both copies, and the headings each one carries** (task `00399`).
//!
//! The two editions are meant to be *one assembly read two ways* (`crates/chunk/src/lib.rs` → *One assembly, two
//! renderings*), and the title check measured otherwise: **1 292** headings in `chunks_adoc/*.adoc` against **1 349** in
//! `chunks_md/*.md` over the same book. A cut that depends on the mark would make them disagree, so the question this
//! answers is **which leg drops a heading, and where**.
//!
//! **One page range, and not the whole book**, because the question is about one chapter. The entry's own chapters
//! are carried here as a single range — the re-cut reads `map.yaml`, and `--title` names the chapter the range
//! belongs to — so what runs is [`chunk::for_paged`] twice, once per form, over the same pages and the same
//! plates.
//!
//! **The plate catalogue is opened, and skipping it is not free.** `figures::block` takes the plates, and a page
//! carrying a picture is the page the two extra Resonance headings sit on, so a run with an empty catalogue would
//! measure a page the reader never carries.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=… DATA_CRUNCHER_LAYOUT_MODEL=portable_tools/models/inference.onnx \
//!   cargo run -p chunk --example two_copies -- --pages 275-282 --title Resonance
//! ```

use std::path::{Path, PathBuf};

use chunk::syntax::Form;
use chunk::{chunk::for_paged, descriptions::Descriptions, StructureEntry};
use extract::engine::plates::{Catalog, Plate};

/// The book the reference figures were taken from. A second one is named by `--book <file in data/input/>`.
const BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

fn main() {
    let first = flag("--pages").and_then(range_start).unwrap_or(275);
    let last = flag("--pages").and_then(range_end).unwrap_or(first);
    let title = flag("--title").unwrap_or_else(|| "Resonance".to_string());
    let book = flag("--book").unwrap_or_else(|| BOOK.to_string());
    let source = project_root().join("data").join("input").join(&book);

    // **The whole book is read and the range selects**, the same order `route.rs` takes: the furniture and the
    // folios are counted over the pages a document carries, so a narrowed read sees a narrowed book.
    let extraction = extract::engine::extract_with(&source, None)
        .unwrap_or_else(|cause| panic!("{} would not read: {cause}", source.display()));

    let catalog = Catalog::open(&source).ok();
    let plates: &[Plate] = match &catalog {
        Some(opened) => opened.plates(),
        None => &[],
    };

    let entries = vec![StructureEntry {
        title: title.clone(),
        level: 1,
        start_page: first,
        end_page: last,
        page_range: format!("{first}-{last}"),
        outline_headings: Vec::new(),
        content: None,
        generated: true,
        front_matter: false,
    }];

    println!("  book:      {}", book);
    println!("  pages:     {first}-{last}");
    println!("  chapter:   {title}");
    println!("  plates:    {}", plates.len());

    let canonical = for_paged(&extraction, &entries, plates, &[], Form::AsciiDoc, &Descriptions::empty());
    let derived = for_paged(&extraction, &entries, plates, &[], Form::Markdown, &Descriptions::empty());

    let held: Vec<String> = headings_of(&canonical);
    let cut: Vec<String> = headings_of(&derived);

    println!("\n  headings:    canonical {}, derived {}", held.len(), cut.len());

    println!("\n== the canonical edition, in the order the pages print them");
    held.iter().enumerate().for_each(|(index, heading)| println!("  {index:>3}  {heading}"));

    println!("\n== the derived copy");
    cut.iter().enumerate().for_each(|(index, heading)| println!("  {index:>3}  {heading}"));

    let folded = |title: &str| title.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();

    let only_canonical: Vec<&String> = held.iter().filter(|head| !cut.iter().any(|other| folded(other) == folded(head))).collect();
    let only_derived: Vec<&String> = cut.iter().filter(|head| !held.iter().any(|other| folded(other) == folded(head))).collect();

    println!("\n== the two differ on {} headings", only_canonical.len() + only_derived.len());

    for heading in &only_canonical {
        println!("  canonical only:  {heading}");
    }
    for heading in &only_derived {
        println!("  derived only:    {heading}");
    }

    // **`--content` dumps both copies**, because a heading list says which lines carry a mark and not what the two
    // copies did with the lines that carry none — and the front matter's divergence is exactly that case.
    // **A presence flag, and not [`flag`]**: `flag` reads the next argument as its value, and `--content` is last.
    if std::env::args().any(|argument| argument == "--content") {
        for (label, chunks) in [("canonical", &canonical), ("derived", &derived)] {
            println!("\n########## {label}");
            chunks.iter().for_each(|chunk| {
                println!("---- {}", chunk.name);
                println!("{}", chunk.content);
            });
        }
    }
}

/// **Every heading line one copy carries**, in the order the file writes them, with the depth the copy wrote it at.
///
/// **The depth travels with the title**, because the two copies can carry the same words at different depths and a
/// list of titles alone reads that as agreement.
fn headings_of(chunks: &[chunk::Chunk]) -> Vec<String> {
    chunks
        .iter()
        .flat_map(|chunk| chunk.content.lines())
        .filter_map(|line| {
            let depth = chunk::syntax::level_of(line)?;
            Some(format!("{depth}  {}", chunk::syntax::heading_title(line).unwrap_or("")))
        })
        .collect()
}

/// `--pages 275-282`, or a single page.
fn flag(name: &str) -> Option<String> {
    let mut arguments = std::env::args().skip(1).peekable();

    while let Some(argument) = arguments.next() {
        if argument == name {
            return arguments.next();
        }
    }

    None
}

fn range_start(specification: String) -> Option<u32> {
    specification.split('-').next()?.trim().parse().ok()
}

fn range_end(specification: String) -> Option<u32> {
    let (_, rest) = specification.split_once('-')?;
    rest.trim().parse().ok()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}