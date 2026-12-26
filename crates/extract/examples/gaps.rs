//! What the text layer's break bytes are, over a real book (task `00322`, round 12).
//!
//! `engine/text.rs` drops every C0 control byte except `\n` and `\t`, and `\x02` among them is what
//! fuses `onethird`, `wellknown` and `measurements`. Before that is left alone the question is what the
//! byte **is**, and two readings of one page answer it:
//!
//! - `--census` prints every control byte the page emits with its context, so the byte is named and its
//!   population counted.
//! - `--breaks` measures the geometry **across** each one, which is what separates a line break from a
//!   boundary inside a line: a break that steps the page's own leading and jumps back to the column's
//!   left edge is a line break, and one that stays on a baseline is not.
//!
//! The measurement is recorded in `engine/text.rs`, and the half of it the book cannot answer — whether
//! the two sides of a break are one word — is `crates/chunk/examples/splits.rs`.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example gaps -- --pages 1-365 --census
//! cargo run -p extract --release --example gaps -- --pages 1-365 --breaks
//! ```

use std::path::{Path, PathBuf};

use extract::engine::native;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let census = arguments.iter().any(|argument| argument == "--census");
    let breaks = arguments.iter().any(|argument| argument == "--breaks");

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let mut collected: Vec<Break> = Vec::new();

    for index in document.pages().as_range() {
        let number = (index + 1) as u32;
        if !range.contains(&number) {
            continue;
        }

        let page = document
            .pages()
            .get(index)
            .unwrap_or_else(|cause| panic!("page {number} would not load: {cause}"));
        let text_layer = page
            .text()
            .unwrap_or_else(|cause| panic!("page {number} has no text layer: {cause}"));

        let height = page.height().value as f64;

        if census {
            census_over(&text_layer.all(), number);
        }

        if breaks {
            collected.extend(breaks_of(&text_layer, height));
        }
    }

    if breaks {
        report(&collected);
    }
}

/// Every control byte the page emits, with its context.
///
/// The population is the first fact: a byte printed hundreds of times a page is a word separator, and
/// one printed a handful of times is a marker for something rarer.
fn census_over(raw: &str, number: u32) {
    let characters: Vec<char> = raw.chars().collect();

    for (index, character) in characters.iter().enumerate() {
        if u32::from(*character) >= 0x20 || *character == '\n' || *character == '\t' {
            continue;
        }

        let from = index.saturating_sub(14);
        let to = (index + 15).min(characters.len());
        let context: String = characters[from..to]
            .iter()
            .map(|character| match character {
                '\n' => "⏎".to_string(),
                '\t' => "→".to_string(),
                other if u32::from(*other) < 0x20 => format!("<{:02X}>", u32::from(*other)),
                other => other.to_string(),
            })
            .collect();

        println!("  page {:>3}  byte {:02X}  …{context}…", number, u32::from(*character));
    }
}

/// One break, measured across it: the byte, and where the text lands on either side.
#[derive(Debug, Clone, Copy)]
struct Break {
    byte: char,
    /// The vertical step, `next.y - previous.y`. One leading is a line break; zero is one line.
    step: f64,
    /// The horizontal jump, `next.x - previous.right`. Negative is a move back to the left edge.
    jump: f64,
}

/// Every break in one page's characters, with the geometry on both sides of it.
///
/// `origin()` and `tight_bounds()` are per character, and a control byte carries the position of the
/// glyph it interrupted, so the step is read from the byte to the character after it.
fn breaks_of(text: &pdfium_render::prelude::PdfPageText<'_>, height: f64) -> Vec<Break> {
    let characters: Vec<Glyph> = text
        .chars()
        .iter()
        .filter_map(|character| {
            let glyph = character.unicode_string()?;
            let (origin_x, baseline) = character.origin().ok()?;

            Some(Glyph {
                glyph,
                x: origin_x.value as f64,
                right: character.tight_bounds().ok()?.right().value as f64,
                y: height - baseline.value as f64,
            })
        })
        .collect();

    characters
        .iter()
        .enumerate()
        .filter(|(_, glyph)| u32::from(glyph.glyph.chars().next().unwrap_or(' ')) < 0x20)
        .filter_map(|(index, glyph)| {
            let next = characters.get(index + 1)?;

            Some(Break {
                byte: glyph.glyph.chars().next().unwrap_or(' '),
                step: next.y - glyph.y,
                jump: next.x - glyph.right,
            })
        })
        .collect()
}

#[derive(Debug)]
struct Glyph {
    glyph: String,
    x: f64,
    right: f64,
    y: f64,
}

/// The middle of a sorted copy, so the caller's vector is not reordered by a measurement.
fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);

    if sorted.is_empty() {
        return 0.0;
    }

    sorted[sorted.len() / 2]
}

/// What each kind of break is, over the whole range.
///
/// The three are reported side by side because the comparison is the measurement: `\x0D` is the
/// zero-width half of a `\r\n` pair, `\x0A` is the break itself, and `\x02` is read against both.
fn report(breaks: &[Break]) {
    for byte in ['\u{2}', '\r', '\n'] {
        let measured: Vec<Break> = breaks.iter().filter(|candidate| candidate.byte == byte).copied().collect();
        if measured.is_empty() {
            continue;
        }

        let steps: Vec<f64> = measured.iter().map(|candidate| candidate.step).collect();
        let jumps: Vec<f64> = measured.iter().map(|candidate| candidate.jump).collect();
        let on_one_line = measured.iter().filter(|candidate| candidate.step.abs() < 1.0).count();

        println!(
            "  break {:02X}  n {:>6}  median step {:>7.2}  same baseline {:>6}  median jump {:>8.2}",
            u32::from(byte),
            measured.len(),
            median(&steps),
            on_one_line,
            median(&jumps)
        );
    }
}

fn range_of(arguments: &[String]) -> std::ops::RangeInclusive<u32> {
    let position = arguments.iter().position(|argument| argument == "--pages");
    let Some(value) = position.and_then(|index| arguments.get(index + 1)) else {
        return 1..=u32::MAX;
    };

    let mut parts = value.split('-');
    let from: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(1);
    let to: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(from);

    from..=to
}

const REFERENCE_BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

/// `--book <name>`, defaulting to the reference book.
fn book_of(arguments: &[String]) -> String {
    let position = arguments.iter().position(|argument| argument == "--book");

    position
        .and_then(|index| arguments.get(index + 1))
        .map(String::as_str)
        .unwrap_or(REFERENCE_BOOK)
        .to_string()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}