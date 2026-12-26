//! How many lines the deterministic scan raises, and how many of them need the model.

use archive::{resolve, Edition};

fn main() {
    let directory = std::path::PathBuf::from(
        std::env::args().nth(1).expect("usage: suspects <entry>"),
    );
    let members = resolve(&directory).expect("resolving the entry");

    let mut chapters: Vec<(String, String)> = members
        .0
        .iter()
        .filter(|(path, _)| Edition::Canonical.is_chunk(path) && path.ends_with(".adoc"))
        .map(|(path, bytes)| {
            let text = String::from_utf8(bytes.clone()).expect("a chapter is text");
            (path.clone(), text)
        })
        .collect();
    chapters.sort_by(|left, right| left.0.cmp(&right.0));

    let mut flagged = 0usize;
    let mut free = 0usize;
    let mut modelled = 0usize;
    let mut thinking = 0usize;
    let mut straight = 0usize;
    let mut lengths: Vec<usize> = Vec::new();

    for (path, chapter) in &chapters {
        let suspects = chunk::suspicions::one_per_line(&chunk::suspicions::scan(chapter));
        flagged += suspects.len();

        for suspect in &suspects {
            let line = chapter.lines().nth(suspect.line.saturating_sub(1)).unwrap_or("");
            let (joined, seams) = chunk::marks::join_line(line);
            if seams > 0 && joined != line {
                free += 1;
            } else {
                modelled += 1;
                lengths.push(line.chars().count());
                if chunk::restore::thinks(line) {
                    thinking += 1;
                } else {
                    straight += 1;
                }
            }
        }

        println!("{}: {} suspect lines", path, suspects.len());
    }

    lengths.sort_unstable();
    let median = lengths.len() / 2;
    println!("TOTAL flagged {flagged}, repaired without the model {free}, needing the model {modelled}");
    println!(
        "of the modelled lines: thinking ON (over {} characters) {thinking}, straight {straight}, median length {}",
        chunk::restore::THINKING_CUTOFF,
        lengths.get(median).copied().unwrap_or(0)
    );
}