//! What the page's own break byte is made of, over the whole book (task `00322`, round 12).
//!
//! `engine/text.rs` established that `\x02` is a **line break** — it steps the page's own leading and
//! jumps back to the column's left edge, measured with `crates/extract/examples/gaps.rs --breaks`. What
//! is still open is what the two halves are: a word boundary (`it is one` / `third that of…`) needs a
//! space, and an intra-word break (`volume measure` / `ments can be obtained`) needs none.
//!
//! The pipeline has no word list, so the question is put to the book: is each half a token the book
//! prints on its own? The four cells below are the population the join rule has to serve, and the
//! samples are what each cell actually looks like on the page.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p chunk --release --example splits
//! ```

use std::path::{Path, PathBuf};

use chunk::seam::Words;
use extract::engine::native;

fn main() {
    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("input").join(book());
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let mut raw_pages: Vec<String> = Vec::new();

    for index in document.pages().as_range() {
        let page = document
            .pages()
            .get(index)
            .unwrap_or_else(|_cause| panic!("page {} would not load", index + 1));
        let text = page.text().unwrap_or_else(|_cause| panic!("page {} has no text layer", index + 1));
        raw_pages.push(text.all());
    }

    // **The vocabulary is the book's own, read the way the pipeline now reads it.**
    let broken: Vec<String> = raw_pages.iter().map(|page| normalise(page)).collect();
    let references: Vec<&str> = broken.iter().map(String::as_str).collect();
    let words = Words::from(&references);

    let mut cells: Vec<(&str, usize)> = vec![
        ("both halves printed", 0),
        ("head printed, tail not", 0),
        ("head not, tail printed", 0),
        ("neither printed", 0),
    ];
    let mut samples: Vec<(String, &'static str)> = Vec::new();

    for page in &raw_pages {
        for (offset, character) in page.char_indices() {
            if character != '\u{2}' {
                continue;
            }

            let head = trailing_letters(&page[..offset]);
            let tail = leading_letters(&page[offset + character.len_utf8()..]);

            let head_printed = words.prints_token(&head);
            let tail_printed = words.prints_token(&tail);

            let cell = match (head_printed, tail_printed) {
                (true, true) => 0,
                (true, false) => 1,
                (false, true) => 2,
                (false, false) => 3,
            };

            cells[cell].1 += 1;

            if samples.len() < 40 {
                samples.push((format!("{}|{}", head, tail), cell_name(cell)));
            }
        }
    }

    println!("== the four cells over the whole book");
    for (name, count) in &cells {
        println!("  {name:<24} {count:>6}");
    }

    println!("\n== samples");
    for (pair, cell) in &samples {
        println!("  {pair:<24} {cell}");
    }
}

fn cell_name(cell: usize) -> &'static str {
    match cell {
        0 => "both printed",
        1 => "head only",
        2 => "tail only",
        _ => "neither",
    }
}

/// **The vocabulary is read the way the pipeline read the page before this round** — the break byte
/// dropped — because that reading carries the whole word. Read the way it is read now, `prin` and
/// `ciples` are each tokens on their own and every cell collapses into the first one, which measures
/// nothing.
fn normalise(raw: &str) -> String {
    raw.replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|character| matches!(character, '\n' | '\t') || *character >= '\u{20}')
        .collect()
}

fn trailing_letters(text: &str) -> String {
    text.chars()
        .rev()
        .take_while(|character| character.is_alphanumeric())
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

fn leading_letters(text: &str) -> String {
    text.chars().take_while(|character| character.is_alphanumeric()).collect()
}

fn book() -> String {
    "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf".to_string()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

