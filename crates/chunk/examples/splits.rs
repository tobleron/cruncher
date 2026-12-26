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

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use chunk::seam::Words;
use extract::engine::native;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book(&arguments));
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

    // **The decision the book's own vocabulary makes** (task `00383`). The four cells above sort the halves
    // against each other; what the edition has to do with a break is a different question, and the seam
    // already answers it — [`Words::prints_join`] asks whether the book prints the two halves **fused**.
    // Measured here so the cost of the rule is known before it is written: a break whose fused form the book
    // prints stays joined, one whose halves are both printed on their own gains a space, and the rest is left
    // exactly as it is read today.
    let mut decisions: Vec<(&str, usize)> = vec![
        ("fused word printed — joined", 0),
        ("halves both printed — spaced", 0),
        ("one half only — joined", 0),
        ("neither printed — joined", 0),
    ];
    let mut spaced: Vec<String> = Vec::new();

    // **The vocabulary has to be read the way the page prints it, byte kept** — and the first measurement
    // said why. Built from the normalised pages the byte is already out of, so `attorneygeneral` is a token
    // the book "prints" and every break of the `attorney|general` kind reads as one word: measured
    // **4 305 joined, 0 spaced** over the encyclopedia, which is the reading today and not a rule.
    let raw: Vec<&str> = raw_pages.iter().map(String::as_str).collect();
    let as_printed = Words::from(&raw);

    for page in &raw_pages {
        for (offset, character) in page.char_indices() {
            if character != '\u{2}' {
                continue;
            }

            let head = trailing_letters(&page[..offset]);
            let tail = leading_letters(&page[offset + character.len_utf8()..]);

            let index = if as_printed.prints_join(&head, &tail) {
                0
            } else if as_printed.prints_token(&head) && as_printed.prints_token(&tail) {
                1
            } else if as_printed.prints_token(&head) || as_printed.prints_token(&tail) {
                2
            } else {
                3
            };

            decisions[index].1 += 1;

            if index == 1 && spaced.len() < 30 {
                spaced.push(format!("{head}|{tail}"));
            }
        }
    }

    // **The dictionary breaks the circle** (task `00383`). The book cannot answer the question on its own
    // twice over: read with the byte dropped every fused form is a word it "prints", and read with the byte
    // kept no fused form is one. The word list the spelling rule built (`00381`, `data/dictionary/`) is outside
    // the book, so it can say whether `watching` is a word and whether `attorneygeneral` is one.
    let dictionary = dictionary_of(&arguments);
    let mut words: Vec<(&str, usize)> = vec![
        ("fused in the list — joined", 0),
        ("halves both current — spaced", 0),
        ("otherwise — joined", 0),
    ];
    let mut taken: Vec<String> = Vec::new();

    for page in &raw_pages {
        for (offset, character) in page.char_indices() {
            if character != '\u{2}' {
                continue;
            }

            let head = trailing_letters(&page[..offset]);
            let tail = leading_letters(&page[offset + character.len_utf8()..]);
            let fused = format!("{head}{tail}").to_lowercase();

            // **The halves have to read as prose, and the first measurement said why.** The word list
            // alone takes `differ|Fig` and `large|Convolvulus` as word boundaries because both halves are
            // words — they are a heading cut in two and a caption's neighbour. A boundary inside a sentence
            // is lower-case on both sides, and that is the page's own case and not a word list's.
            let prose = head.chars().all(|character| !character.is_uppercase())
                && tail.chars().all(|character| !character.is_uppercase());

            let index = if dictionary.contains(&fused) {
                0
            } else if prose && dictionary.contains(&head.to_lowercase()) && dictionary.contains(&tail.to_lowercase()) {
                1
            } else {
                2
            };

            words[index].1 += 1;

            if index == 1 && taken.len() < 30 {
                taken.push(format!("{head}|{tail}"));
            }
        }
    }

    println!("\n== what the word list decides");
    for (name, count) in &words {
        println!("  {name:<28} {count:>6}");
    }

    println!("\n== the breaks the word list would space");
    for pair in &taken {
        println!("  {pair}");
    }

    println!("\n== what the book's own vocabulary decides");
    for (name, count) in &decisions {
        println!("  {name:<32} {count:>6}");
    }

    println!("\n== the breaks that would gain a space");
    for pair in &spaced {
        println!("  {pair}");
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

/// **The current word list, `--dictionary <path>`, defaulting to the project's own** (`00381` builds it).
fn dictionary_of(arguments: &[String]) -> HashSet<String> {
    let own = project_root().join("data").join("dictionary").join("wordlist-current.txt");
    let path = arguments
        .iter()
        .position(|argument| argument == "--dictionary")
        .and_then(|index| arguments.get(index + 1))
        .map(Path::new)
        .unwrap_or(own.as_path());

    std::fs::read_to_string(path)
        .unwrap_or_else(|cause| panic!("{} would not read: {cause}", path.display()))
        .lines()
        .map(|line| line.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

/// **`--book <name>`, and the reference book when none is given** — the same override the other
/// measuring examples take, so the break byte is read over more than one book (`00383`).
fn book(arguments: &[String]) -> String {
    arguments
        .iter()
        .position(|argument| argument == "--book")
        .and_then(|index| arguments.get(index + 1))
        .map(String::as_str)
        .unwrap_or("Science of Everyday Things - Volume 2 - Real-Life Physics.pdf")
        .to_string()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

