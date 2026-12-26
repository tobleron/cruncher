//! `cargo run -p editorial --example page_elements -- <entry>` — **what the book's own pages carry**, element by
//! element (task `00380`).
//!
//! **Why this exists, and the question it answers.** `--check-entry` counts every chapter against
//! `docs/base_book.adoc`, and the base model is a showcase, so it carries every element and a book with no mathematics
//! reports an absence of mathematics. **Whether an absence is a defect depends on whether the original page carried
//! the element** — which a front-matter file cannot answer and a rendered page can (`00380`'s own open work).
//!
//! **It prints [`page_side::read`] and nothing of its own.** The reading lives in one place and this tool is a view
//! on it, for the reason the check gives at its own call site: a measurement that carries a second copy of the rule
//! drifts from it the first time the rule moves, and the two moved together once already — `symbols` and `capitals`
//! became answerable mid-measurement and this file's own list went stale.
//!
//! **Both entry shapes are read.** The original is resolved through [`archive::resolve`], the same call `--check-entry`
//! makes, so a packed entry keeps its original inside `payload.lzma` and the tool does not refuse it.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// **Resolve the entry's archived original**, the same two calls `--check-entry` makes.
fn archived_original(entry: &std::path::Path) -> Result<(String, Vec<u8>), String> {
    let members = archive::resolve(entry).map_err(|cause| format!("resolving {}: {cause}", entry.display()))?;
    let cksum = archive::parse_cksum(entry.join("cksum")).ok_or_else(|| format!("{} carries no cksum", entry.display()))?;

    let bytes = members.get(&cksum.filename).ok_or_else(|| format!("{} names no {} in its payload", entry.display(), cksum.filename))?;

    Ok((cksum.filename, bytes.to_vec()))
}

fn main() {
    let entry = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("passing an entry directory: cargo run -p editorial --example page_elements -- <entry>"));

    let (name, bytes) = archived_original(&entry).unwrap_or_else(|cause| panic!("{cause}"));

    let scratch = std::env::temp_dir().join("cruncher-page-elements.pdf");
    std::fs::write(&scratch, &bytes).unwrap_or_else(|cause| panic!("writing {}: {cause}", scratch.display()));

    let extraction = extract::engine::extract_with(&scratch, None).unwrap_or_else(|cause| panic!("reading {name}: {cause}"));

    // **The same pictures the pipeline writes**, off the same file the extraction read (task `00391`) — so the
    // catalogue is opened before the scratch copy is taken away.
    let plates = extract::engine::plates::Catalog::open(&scratch)
        .map(|catalog| catalog.plates().to_vec())
        .unwrap_or_default();

    std::fs::remove_file(&scratch).ok();

    let side = editorial::page_side::read(&extraction.pages, &plates);
    let pages = side.pages();

    // **Every reading over the whole book** — `u32::MAX` as the far bound, so no page is skipped and the tool reports
    // the same figures the check would for a chapter claiming every page.
    let whole = side.over(1, u32::MAX);

    println!("{}\t{} pages\t{}", entry.file_name().unwrap_or_default().to_string_lossy(), pages, name);
    for (element, reading) in &whole {
        println!(
            "  {element:<14} pages carrying it {:>5} of {:>5}   marks {:>7}",
            reading.pages,
            pages,
            reading.marks
        );
    }

    // **The elements the contract carries no mark for**, printed as the honest finding and not left out, because the
    // reader's count of them is the ceiling on how far the check can fall.
    for element in editorial::page_side::UNANSWERED {
        println!("  {element:<14} no mark in the page contract");
    }

    // **The layout model's own labels**, which is what answers the elements the text layer does not.
    let mut labels: BTreeMap<&str, usize> = BTreeMap::new();
    for page in &extraction.pages {
        for region in &page.regions {
            *labels.entry(region.label.as_str()).or_default() += 1;
        }
    }
    println!("  region labels:");
    for (label, count) in &labels {
        println!("    {label:<24} {count}");
    }
}