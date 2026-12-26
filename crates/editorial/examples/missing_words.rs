//! `cargo run -p editorial --example missing_words -- <entry>` — the original's words the edition does not carry,
//! named per page.
//!
//! **Why this exists, and what it answers.** `--agreement-entry` reports *how many* tokens of each page never reached
//! the edition (`missing`), and the reader, 2026-12-21, asked what is wrong: *"Revise text accuracy for david icke and
//! tell me what's wrong."* A count says a page lost three words; this names them, so the loss can be read against the
//! page that printed it.
//!
//! **The two sides, and the one difference from the command.** The command compares a page against **its own
//! chapter**; this compares a page against **the whole book**, because the question here is whether a word survived
//! anywhere — a word lifted into a neighbouring chapter is not lost, and the per-chapter figure would call it lost.
//! The tokeniser is [`editorial::report::tokens`], the same one the four figures are taken with, so the counts here
//! and the counts in `agreement.tsv` cannot drift apart on the tokenisation.
//!
//! **Uncompressed entries only.** The original is read off the entry's own `original.pdf`; a packed entry keeps it
//! inside `payload.lzma` and the reading route in `--agreement-entry` is where that is carried.

use std::collections::HashMap;
use std::path::PathBuf;

use editorial::report::tokens;

fn main() {
    let entry = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("passing an entry directory: cargo run -p editorial --example missing_words -- <entry>"));

    let original = entry.join("original.pdf");
    if !original.exists() {
        panic!("{} carries no original.pdf — a packed entry is measured by --agreement-entry", original.display());
    }

    let source = std::fs::read(&original).unwrap_or_else(|cause| panic!("reading {}: {cause}", original.display()));
    let scratch = std::env::temp_dir().join("cruncher-missing-words.pdf");
    std::fs::write(&scratch, &source).unwrap_or_else(|cause| panic!("writing {}: {cause}", scratch.display()));

    let extraction = extract::engine::extract_with(&scratch, None).unwrap_or_else(|cause| panic!("reading the book: {cause}"));
    std::fs::remove_file(&scratch).ok();

    // **The book is every canonical chapter**, in the order the entries list them, so a word that survived anywhere
    // is counted once per occurrence.
    let mut chapters: Vec<PathBuf> = Vec::new();
    let chunks_dir = entry.join("chunks_adoc");
    if chunks_dir.is_dir() {
        for dir in std::fs::read_dir(&chunks_dir).unwrap_or_else(|cause| panic!("reading {}: {cause}", chunks_dir.display())) {
            let path = dir.unwrap_or_else(|cause| panic!("reading {}: {cause}", chunks_dir.display())).path();
            if path.extension().is_some_and(|ext| ext == "adoc") {
                chapters.push(path);
            }
        }
    }
    chapters.sort();

    let mut book = String::new();
    for chapter in &chapters {
        book.push_str(&std::fs::read_to_string(chapter).unwrap_or_else(|cause| panic!("reading {}: {cause}", chapter.display())));
        book.push('\n');
    }

    let mut carried: HashMap<String, usize> = HashMap::new();
    for token in tokens(&book) {
        *carried.entry(token).or_insert(0) += 1;
    }

    let mut missing = 0usize;
    for page in &extraction.pages {
        let mut needed: HashMap<String, usize> = HashMap::new();
        for token in tokens(&page.text) {
            *needed.entry(token).or_insert(0) += 1;
        }

        // **A token is missing only past the copies the book carries** — the same multiplicity rule the agreement
        // walk holds, so a word printed once on the page and once anywhere in the book is not lost.
        let page_missing: Vec<(String, usize)> = needed
            .into_iter()
            .filter_map(|(token, count)| {
                let held = carried.get(&token).copied().unwrap_or(0);
                (count > held).then(|| (token, count - held))
            })
            .collect();

        if page_missing.is_empty() {
            continue;
        }

        missing += page_missing.iter().map(|(_, count)| count).sum::<usize>();
        println!("page {:>4}  {}", page.n, page_missing.iter().map(|(token, count)| format!("{token} ×{count}")).collect::<Vec<_>>().join(", "));
    }

    println!("total missing tokens: {missing} over {} pages", extraction.pages.len());
}