//! **The defect census over the real book** — the per-round instrument for the polish rounds (task `00339`).
//!
//! The reader, 2026-12-18: *"you can do any test on to repeat the same cycles we did earlier to see the
//! defects, and repeat rounds until all is polished as expected by the user (asciidoc chapters) and as
//! expected by the llm (which will process the markdown chunks)."*
//!
//! **Both copies, in one run, and the reason is the reader's two standards.** `chunks_adoc/*.adoc` is polished *for
//! the user* and is never handed to a model; `chunks_md/*.md` is polished *for the LLM* and is what it reads. A round
//! that moves one and not the other has not finished, so both censuses print side by side from one structure
//! pass.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=… DATA_CRUNCHER_LAYOUT_MODEL=portable_tools/models/inference.onnx \
//!   cargo run -p chunk --example polish
//! ```
//!
//! **The layout model is run, and not skipping it is the point.** The carried entry's **34** chapters come from
//! the model's own `doc_title` labels (`36cc72976`); a run without the weights falls to the fallback leg and the
//! chapters are cut somewhere else, so the head defect this instrument exists to measure would not be the one
//! the reader opens.
//!
//! **Every class is reported, including the ones reading zero.** `defects::defects` keeps `count > 0` at
//! `crates/chunk/src/defects.rs:79`, which is right for the entry's `defects.tsv` — a file of nothing wrong in
//! it — and wrong for a round, where a class that was already clean has to be shown clean. So the census
//! enumerates all **19** declared classes and prints the zeros.

use std::collections::BTreeMap;
use std::path::PathBuf;

use chunk::assess;
use chunk::defects::{self, Defect};
use chunk::front_matter;
use chunk::{chunks_for, llm, structure_for};

/// **The classes in the order they are declared**, so a round reads the same table every time and a class that
/// appears is not silently reordered under it.
const CLASSES: &[&str] = &[
    "title-carries-index",
    "title-all-caps",
    "title-underscored",
    "title-glued",
    "title-caps-after-lowercase",
    "opens-mid-sentence",
    "paragraph-ends-on-a-word",
    "run-in-heading-fused",
    "stacked-headings",
    "no-section",
    "images-at-end",
    "caption-fused-into-prose",
    "glossary-fused-into-prose",
    "long-paragraph",
    "very-long-paragraph",
    "contents-entries-glued",
    "front-page-empty",
    "page-range-absent",
    "preserved-terms-are-latin",
];

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let book = book_of(&arguments);
    let path = project_root().join("data").join("input").join(&book);

    // **The engine's own read, and not a hand-built one**, and the first run is what proved it: building the
    // `Extraction` by hand with an empty `outline` gave **357** structure entries against the carried
    // **34**, because `structure::layout::boundaries` reads the model's boundaries off the *outline* the engine
    // hands it (`crates/extract/src/engine/mod.rs:124`) and a hand-built extraction has none. So the fallback
    // leg cut the book and the census measured an edition the reader never carries.
    let extraction = extract::engine::extract_with(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not read: {cause}", path.display()));

    let target = chunk::fallback_target(std::env::var("DATA_CRUNCHER_PDF_FALLBACK_CHARS").ok().and_then(|value| value.trim().parse().ok()));
    let entries = structure_for(&extraction, target, &[]);

    println!("  book:        {}", book);
    println!("  pages:       {}", extraction.page_count);
    println!("  structure:   {} entries", entries.len());
    println!("  target:      {} characters", target);

    let markers = front_matter::reference_markers();

    census("the canonical edition — chunks_adoc/*.adoc, for the reader", chunks_for(&extraction, target, &[], &[], &[]), &entries, &markers);
    census("the derived copy — chunks_md/*.md, for the LLM", llm::derive(&extraction, target, &[], &[], &[]), &entries, &markers);
}

/// **One copy's census**: every declared class, the sum of its counts and the number of chunks carrying it.
fn census(label: &str, chunks: Vec<chunk::Chunk>, entries: &[chunk::StructureEntry], markers: &front_matter::Markers) {
    let mut sums: BTreeMap<&str, usize> = CLASSES.iter().map(|name| (*name, 0)).collect();
    let mut rows: BTreeMap<&str, usize> = CLASSES.iter().map(|name| (*name, 0)).collect();

    let mut in_shape = 0;
    let mut rows_total = 0;

    for (position, chunk) in chunks.iter().enumerate() {
        // **The page range is the entry's own**, which is what `defects` reads for `page-range-absent`. Past the
        // end of the entries — which the derived copy now reaches, because a chapter subdivides into more files
        // than there are entries — the chunk carries no range and the class reads it as absent.
        let pages = entries.get(position).map(|entry| (entry.start_page, entry.end_page));

        let found: Vec<Defect> = defects::defects(chunk, pages, markers);
        rows_total += found.len();

        for defect in found {
            *sums.entry(defect.name).or_insert(0) += defect.count;
            *rows.entry(defect.name).or_insert(0) += 1;
        }

        if assess::assess(chunk, pages, markers).good {
            in_shape += 1;
        }
    }

    println!();
    println!("== {label}");
    println!("   {} files · {} in shape · {} defect rows", chunks.len(), in_shape, rows_total);
    println!("   {:<30} {:>8} {:>8}", "class", "count", "chunks");

    for name in CLASSES {
        let sum = sums.get(*name).copied().unwrap_or(0);
        let row = rows.get(*name).copied().unwrap_or(0);
        println!("   {:<30} {:>8} {:>8}", name, sum, row);
    }
}

fn book_of(arguments: &[String]) -> String {
    arguments
        .iter()
        .position(|argument| argument == "--book")
        .and_then(|index| arguments.get(index + 1))
        .cloned()
        .unwrap_or_else(|| "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf".to_string())
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}