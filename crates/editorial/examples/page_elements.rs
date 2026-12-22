//! `cargo run -p editorial --example page_elements -- <entry>` — **what the book's own pages carry**, element by
//! element (task `00380`).
//!
//! **Why this exists, and the question it answers.** `--check-entry` counts every chapter against
//! `docs/base_book.adoc`, and **862 of its 871 rows are absences** — elements the base model carries and a chapter
//! does not. The base model is a showcase, so it carries every element, and a book with no mathematics reports an
//! absence of mathematics. **Whether an absence is a defect depends on whether the original page carried the
//! element**, which a front-matter file cannot answer and a rendered page can (`00380`'s own open work).
//!
//! **What the page contract carries, and what it does not.** `PageText` carries `spans` — one run per line, each
//! with `bold`, `italic` and `raised` — plus `images`, `indents`, `columns` and `regions`, whose labels are the
//! layout model's own (`doc_title`, `paragraph_title`, `header`, `footer`, `text`, `abstract`, `number`,
//! `display_formula`, `table`). So **bold, italics, superscript, images, indentation, titles, sub-titles and
//! mathematics have a page-side answer**. **Underline, line-through, bullets, numbered points, captions and links
//! have none**, because the contract carries no mark for any of them and the model labels no region for them —
//! which is the honest reading and not a gap in this pass.
//!
//! **Uncompressed entries only.** The original is read off the entry's own `original.pdf`; a packed entry keeps it
//! inside `payload.lzma`, and `--agreement-entry` is where that reading is carried.

use std::collections::BTreeMap;
use std::path::PathBuf;

use extract::engine::style::Raised;

/// **One element's page-side reading**: how many pages carry it, and how many of the whole.
#[derive(Default)]
struct Reading {
    pages: usize,
    marks: usize,
}

/// **One element counted over one page.** A function and not a closure, because the closure needs a lifetime the
/// map's own `&str` keys do not carry.
fn bump(readings: &mut BTreeMap<&'static str, Reading>, name: &'static str, marks: usize) {
    let held = readings.entry(name).or_default();
    if marks > 0 {
        held.pages += 1;
    }
    held.marks += marks;
}

fn main() {
    let entry = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("passing an entry directory: cargo run -p editorial --example page_elements -- <entry>"));

    let original = entry.join("original.pdf");
    if !original.exists() {
        panic!("{} carries no original.pdf — a packed entry is measured by --agreement-entry", original.display());
    }

    let source = std::fs::read(&original).unwrap_or_else(|cause| panic!("reading {}: {cause}", original.display()));
    let scratch = std::env::temp_dir().join("cruncher-page-elements.pdf");
    std::fs::write(&scratch, &source).unwrap_or_else(|cause| panic!("writing {}: {cause}", scratch.display()));

    let extraction = extract::engine::extract_with(&scratch, None).unwrap_or_else(|cause| panic!("reading the book: {cause}"));
    std::fs::remove_file(&scratch).ok();

    let mut readings: BTreeMap<&'static str, Reading> = BTreeMap::new();
    let mut labels: BTreeMap<&str, usize> = BTreeMap::new();

    for page in &extraction.pages {
        let mut bold = 0usize;
        let mut italic = 0usize;
        let mut raised = 0usize;

        for line in &page.spans {
            for span in line {
                if span.bold {
                    bold += 1;
                }
                if span.italic {
                    italic += 1;
                }
                if !matches!(span.raised, Raised::Normal) {
                    raised += 1;
                }
            }
        }

        bump(&mut readings, "bold", bold);
        bump(&mut readings, "italics", italic);
        bump(&mut readings, "superscript", raised);
        bump(&mut readings, "images", page.images);
        bump(&mut readings, "indentation", page.indents.len());

        for region in &page.regions {
            *labels.entry(region.label.as_str()).or_default() += 1;
        }
    }

    println!("{}\t{} pages", entry.file_name().unwrap_or_default().to_string_lossy(), extraction.pages.len());
    for (name, reading) in &readings {
        println!(
            "  {name:<14} pages carrying it {:>5} of {:>5}   marks {:>7}",
            reading.pages,
            extraction.pages.len(),
            reading.marks
        );
    }
    println!("  region labels:");
    for (label, count) in &labels {
        println!("    {label:<24} {count}");
    }

    // **The four the contract carries no mark for**, printed as the honest zero rather than left out.
    for name in ["underline", "line_through", "bullets", "numbered_points", "captions", "links"] {
        println!("  {name:<14} no mark in the page contract");
    }
}