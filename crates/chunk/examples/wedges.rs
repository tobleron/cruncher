//! **The two fusion counts, over a cut edition** (tasks `00315`, `00319`).
//!
//! One instrument, two figures, because the two books' defects are named by different shapes and a single number
//! hides which of them moved.
//!
//! - **Seam shapes** — one chapter ending on a letter and the next opening lowercase on a tail of three characters
//!   or more. That is the shape a page break splits a word into, and [`chunk::seam::split_word`] answers whether the
//!   two halves are one word. `continuation` is read as **true** because the chunk carries no page indents: this is
//!   the count of the *shape*, which is what the archive figures were taken with.
//! - **Fused shapes** — `[a-z]{2,}[A-Z][a-z]` inside a chapter: a lowercase letter run meeting a capital with no
//!   space, which is `AnatomyExecutive`, `MachadoHead` and `sinusTransverse`, and equally `HarperPerennial` and
//!   `ExploreScience.com`. So the figure is read **with its samples**, never alone.
//!
//! ```bash
//! cargo run -p chunk --release --example wedges -- <entry directory>
//! ```
//!
//! Measured 2026-12-21, over the chapters each entry holds: *Science of Everyday Things* **28** fused shapes, every
//! one a publisher name or a URL path, and **0** seam shapes; *Who Really Rules the World* **30** fused shapes, most
//! of them the author's own domain names.

use std::path::{PathBuf};

fn main() {
    let directory = std::env::args().nth(1).expect("an entry directory");
    let root = PathBuf::from(directory);

    let chapters = read(&root.join("chunks_adoc"));

    // **The book decides whether the two halves are one word** (task `00383`), so the measurement reads the
    // seam the way the pipeline now reads it and not the way it read it before the rule.
    let words = chunk::seam::Words::from(&chapters.iter().map(String::as_str).collect::<Vec<&str>>());

    let mut seam = 0usize;
    let mut fused = 0usize;
    let mut samples: Vec<String> = Vec::new();

    for pair in chapters.windows(2) {
        if let Some(shape) = seam_shape(&pair[0], &pair[1], &words) {
            seam += 1;
            if samples.len() < 8 {
                samples.push(shape);
            }
        }
    }

    for chapter in chapters.iter() {
        let found = count_fused(chapter);
        fused += found;
    }

    println!("chapters read: {}", chapters.len());
    println!("seam shapes: {seam}");
    println!("fused shapes: {fused}");

    for sample in samples.iter() {
        println!("  seam  {sample}");
    }
}

/// **One chapter's blocks, blank lines apart and the marks taken off**, so the seam is read the way the page
/// prints it and not the way the file is written.
fn read(directory: &std::path::Path) -> Vec<String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .unwrap_or_else(|cause| panic!("{} could not be read: {cause}", directory.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "adoc" || kind == "md"))
        .collect();

    paths.sort();

    paths
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap_or_default())
        .map(|text| text.lines().map(str::trim).filter(|line| !line.is_empty()).map(String::from).collect::<Vec<String>>().join("\n"))
        .collect()
}

/// **The seam shape between two chapters**: one ending on a letter, the next opening lowercase, and the tail of the
/// first at least [`chunk::seam::MIN_FRACTURED_CHARS`] characters.
fn seam_shape(previous: &str, following: &str, words: &chunk::seam::Words) -> Option<String> {
    let tail_of = previous.lines().next_back()?.trim_end();
    let head_of = following.lines().next()?.trim();

    chunk::seam::split_word(tail_of, head_of, true, words).map(|joined| {
        format!("…{tail_of} / {head_of} → {joined}")
    })
}

/// **How many `[a-z]{2,}[A-Z][a-z]` shapes a chapter carries.**
fn count_fused(chapter: &str) -> usize {
    let characters: Vec<char> = chapter.chars().collect();

    characters
        .windows(4)
        .filter(|window| window[0].is_lowercase() && window[1].is_lowercase() && window[2].is_uppercase() && window[3].is_lowercase())
        .count()
}