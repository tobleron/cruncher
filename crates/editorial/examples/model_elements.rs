//! `cargo run -p editorial --example model_elements -- [file]` — **what the base model itself carries**, element by
//! element (task `00379`).
//!
//! **Why this exists, and why it prints [`check::inventory`] and nothing of its own.** `--check-entry` counts every
//! chapter against `docs/base_book.adoc`, so the model is the reference the whole cycle is judged against — and the
//! count of what it carries had never been read off the model with the same function that reads a chapter. A second
//! copy of the list would drift the first time an element moves, which is the reason `page_elements` prints
//! [`page_side::read`] rather than a reading of its own.
//!
//! **The figure it reports is the ceiling on the check.** An element the model does not carry is an element no chapter
//! can be short of, so the number of elements the model carries is how much of the count the check can ever drive down.

use std::path::PathBuf;

fn main() {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("docs/base_book.adoc"));

    let text = std::fs::read_to_string(&path).unwrap_or_else(|cause| panic!("reading {}: {cause}", path.display()));

    let elements = editorial::check::inventory(&text);
    let carried = elements.iter().filter(|element| element.lines > 0).count();

    println!("{}\t{} of {} elements carried", path.display(), carried, elements.len());

    for element in &elements {
        let mark = if element.lines > 0 { "carried" } else { "ABSENT" };
        println!("  {:<18} {mark} {:>7}", element.name, element.lines);
    }
}