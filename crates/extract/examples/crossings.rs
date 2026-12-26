//! **Where a column crosses a line the text layer closes it up** (task `00319`).
//!
//! An atlas prints labels down two columns on the same baseline, and `FPDFText_GetBoundedText` hands the page back
//! **in the order the stream prints it** — so the right column's first word arrives inside the left column's line,
//! with no space between them: `Anatomy` + `Executive`, `Machado` + `Head`. The reader of the text cannot see the
//! join, because the text carries one token; the page can, because the two words are **tens of points apart** on the
//! baseline.
//!
//! So the measurement is the same one `tracking.rs` takes, read the other way round. That example asks whether a
//! space is wider than a letter gap; this one asks about a gap where the text carries **no space at all** — a
//! crossing the text layer closed up.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example crossings -- --book "Netter Atlas of Human Anato_ .pdf" --pages 20-24
//! ```
//!
//! The three figures it prints decide the rule: how many crossings there are, how wide they are against the line's
//! own letter advance, and how many land between a lowercase letter and a capital — which is the shape the fused-word
//! count reads.

use std::path::{Path, PathBuf};

use pdfium_render::prelude::PdfPageText;

/// A gap is a **crossing** when it sits this far over the line's own median letter advance. A column gutter is tens
/// of points against a letter advance of a few, so the ratio is loose on purpose and the figures are printed rather
/// than asserted.
const CROSSING_RATIO: f64 = 3.0;

/// One glyph on a line, with the horizontal origin Pdfium reports for it.
struct Glyph {
    character: char,
    x: f64,
}

/// One baseline's worth of glyphs.
struct Line {
    glyphs: Vec<Glyph>,
}

impl Line {
    /// **Every pair with no space between it but a wide gap across it** — the crossing, as `(from, to, advance)`.
    fn crossings(&self, median: f64) -> Vec<(char, char, f64)> {
        self.glyphs
            .windows(2)
            .filter(|pair| !pair[0].character.is_whitespace() && !pair[1].character.is_whitespace())
            .filter(|pair| pair[1].x - pair[0].x > median * CROSSING_RATIO)
            .map(|pair| (pair[0].character, pair[1].character, pair[1].x - pair[0].x))
            .collect()
    }

    /// The line's own letter advance at its median, which is the yardstick a crossing is measured against.
    fn median_letter_advance(&self) -> Option<f64> {
        median(
            &self
                .glyphs
                .windows(2)
                .filter(|pair| !pair[0].character.is_whitespace() && !pair[1].character.is_whitespace())
                .map(|pair| pair[1].x - pair[0].x)
                .collect::<Vec<f64>>(),
        )
    }

    fn text(&self) -> String {
        self.glyphs.iter().map(|glyph| glyph.character).collect()
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let fused = arguments.iter().any(|argument| argument == "--fused");
    let dump = arguments.iter().any(|argument| argument == "--dump");

    let pdfium = extract::engine::native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let pages = document.pages();
    let mut lines = 0usize;
    let mut crossings = 0usize;
    let mut word_shaped = 0usize;
    let mut widest: Vec<f64> = Vec::new();
    let mut samples: Vec<String> = Vec::new();

    for index in pages.as_range() {
        let number = index.max(0) as u32 + 1;

        if !range.contains(&number) {
            continue;
        }

        let page = pages
            .get(index)
            .unwrap_or_else(|cause| panic!("page {} would not load: {cause}", number));
        let Ok(text_layer) = page.text() else { continue };
        let height = page.height().value as f64;

        for line in lines_of(&text_layer, height).iter() {
            lines += 1;

            if fused {
                let found = count_shaped(&line.text());

                if found > 0 {
                    println!("p{number} {found}  {}", line.text().chars().take(96).collect::<String>());
                }
            }

            // **The page's own advances, on the lines that carry the shape**, because a crossing that reads zero is
            // either a rule that is wrong or a page whose geometry never arrived — and the two are different work.
            if dump {
                let text = line.text();

                if count_shaped(&text) > 0 {
                    println!("p{number}  {}", text.chars().take(80).collect::<String>());

                    let advances: Vec<String> = line
                        .glyphs
                        .windows(2)
                        .filter(|pair| !pair[0].character.is_whitespace())
                        .map(|pair| format!("{}→{}:{:.1}", pair[0].character, pair[1].character, pair[1].x - pair[0].x))
                        .collect();

                    println!("      {}", advances.join(" "));
                }
            }

            let Some(median) = line.median_letter_advance() else { continue };

            for (from, to, advance) in line.crossings(median).iter() {
                crossings += 1;
                widest.push(*advance);

                // **The shape the fused-word count reads** — a lowercase letter meeting a capital with no space,
                // which is `AnatomyExecutive` and `MachadoHead`.
                if from.is_lowercase() && to.is_uppercase() {
                    word_shaped += 1;
                }

                if samples.len() < 12 {
                    samples.push(format!("p{} [{:.1}pt] …{}…", number, advance, around(&line.text(), *from, *to)));
                }
            }
        }
    }

    widest.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));

    println!("lines read: {lines}");
    println!("crossings: {crossings}");
    println!("of those, lowercase meeting a capital: {word_shaped}");

    if !widest.is_empty() {
        println!("widest crossing: {:.1}pt, median {:.1}pt, narrowest {:.1}pt", widest[widest.len() - 1], widest[widest.len() / 2], widest[0]);
    }

    for sample in samples.iter() {
        println!("  {sample}");
    }
}

/// **How many `[a-z]{2,}[A-Z][a-z]` shapes a line carries** — the count the fused-word measurement reads, so the
/// pages that carry the defect are named before anything is measured on them.
fn count_shaped(text: &str) -> usize {
    let characters: Vec<char> = text.chars().collect();
    let mut count = 0usize;

    for window in characters.windows(4) {
        let shaped = window[0].is_lowercase() && window[1].is_lowercase() && window[2].is_uppercase() && window[3].is_lowercase();

        count += usize::from(shaped);
    }

    count
}

/// The line's text around the crossing, so the sample says what the join is made of.
fn around(text: &str, from: char, to: char) -> String {
    let position = text
        .char_indices()
        .rev()
        .take_while(|(_, character)| *character != from)
        .map(|(index, _)| index)
        .next();

    match position {
        Some(index) => {
            let start = index.saturating_sub(24);
            let end = (index + from.len_utf8() + to.len_utf8() + 24).min(text.len());
            text[start..end].to_string()
        }
        None => text.chars().take(48).collect(),
    }
}

fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));

    let middle = sorted.len() / 2;
    Some(if sorted.len() % 2 == 1 { sorted[middle] } else { (sorted[middle - 1] + sorted[middle]) / 2.0 })
}

/// Group the page's characters into baselines, the way [`crate::engine::read::span_lines`] does.
fn lines_of(text: &PdfPageText<'_>, page_height: f64) -> Vec<Line> {
    const BASELINE_TOLERANCE: f64 = 1.0;

    let mut lines: Vec<Line> = Vec::new();
    let mut open: Option<(f64, Vec<Glyph>)> = None;

    for character in text.chars().iter() {
        let Some(glyph) = character.unicode_string() else { continue };
        let (x, baseline) = character
            .origin()
            .map(|(left, baseline)| (left.value as f64, baseline.value as f64))
            .unwrap_or((0.0, 0.0));
        let y = page_height - baseline;

        let continues = open.as_ref().is_some_and(|(open_y, _)| (open_y - y).abs() <= BASELINE_TOLERANCE);

        if continues {
            if let Some((_, glyphs)) = open.as_mut() {
                glyphs.extend(glyph.chars().map(|taken| Glyph { character: taken, x }));
            }
            continue;
        }

        if let Some((_, glyphs)) = open.take() {
            if !glyphs.is_empty() {
                lines.push(Line { glyphs });
            }
        }

        open = Some((y, glyph.chars().map(|taken| Glyph { character: taken, x }).collect()));
    }

    if let Some((_, glyphs)) = open {
        if !glyphs.is_empty() {
            lines.push(Line { glyphs });
        }
    }

    lines
}

fn range_of(arguments: &[String]) -> std::ops::RangeInclusive<u32> {
    let position = arguments.iter().position(|argument| argument == "--pages");
    let Some(value) = position.and_then(|index| arguments.get(index + 1)) else {
        return 1..=10;
    };

    let bounds: Vec<u32> = value
        .split('-')
        .filter_map(|part| part.trim().parse().ok())
        .collect();

    match bounds.as_slice() {
        [from, to] => *from..=*to,
        [only] => *only..=*only,
        _ => 1..=10,
    }
}

fn book_of(arguments: &[String]) -> String {
    let position = arguments.iter().position(|argument| argument == "--book");

    position
        .and_then(|index| arguments.get(index + 1).cloned())
        .unwrap_or_else(|| "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf".to_string())
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}