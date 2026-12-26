//! What a page's own text layer says when it is read column by column (task `00322`, round 13).
//!
//! `engine/columns.rs` groups the page's **span** lines by edge, and the module note records why that is the
//! wrong reading of the text: `read::span_lines` splits a printed line on every size or bold change, so
//! `…real val` and `ues.` arrive as two lines and `split_word` refuses the pair. `page.text` is the page's own
//! reading — `FPDFText_GetBoundedText` over the whole page — and it is what `crates/chunk` joins.
//!
//! `PdfPageText::inside_rect` is the same reading over a **box**, so the question this asks is whether the
//! column order can be recovered without leaving the page's own text: read each column's rectangle and print
//! the ends of each. If the previous page's closing column line is the sentence the next page opens with, the
//! order is the fact and the leg is worth writing.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=… cargo run -p extract --release --example columns -- --pages 20-21
//! ```

use std::path::{Path, PathBuf};

use extract::engine::native;

/// Two edges are the same column when they are within this many points — `columns.rs`'s own tolerance.
const EDGE_TOLERANCE: f64 = 1.0;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    for index in document.pages().as_range() {
        let number = (index + 1) as u32;
        if !range.contains(&number) {
            continue;
        }

        let page = document
            .pages()
            .get(index)
            .unwrap_or_else(|cause| panic!("page {number} would not load: {cause}"));
        let text = page.text().unwrap_or_else(|cause| panic!("page {number} has no text layer: {cause}"));
        let height = page.height().value as f64;
        let width = page.width().value as f64;

        let tally = cluster(&text);
        let printed = lines_of(&text).len();
        let share = (printed as f64) * 0.10;
        let edges: Vec<f64> = tally
            .iter()
            .filter(|entry| (entry.1 as f64) >= share)
            .map(|entry| entry.0)
            .collect();

        println!(
            "== page {number} — {printed} printed lines, {} distinct left edges, {} carry a tenth",
            tally.len(),
            edges.len()
        );

        for (position, edge) in edges.iter().enumerate() {
            let points = |value: f64| pdfium_render::prelude::PdfPoints { value: value as f32 };
            let rect = pdfium_render::prelude::PdfRect::new(
                points(0.0),
                points(*edge),
                points(height),
                points((edges[position..].get(1).copied().unwrap_or(width)) - EDGE_TOLERANCE),
            );

            let column = text.inside_rect(rect);
            let lines: Vec<&str> = column.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

            println!("  column {position} at x {edge:.1} — {} lines", lines.len());
            for line in lines.iter().take(3) {
                println!("    first  {}", line.chars().take(70).collect::<String>());
            }
            for line in lines.iter().rev().take(3) {
                println!("    last   {}", line.chars().take(70).collect::<String>());
            }
        }
    }
}

/// The page's printed lines, from the characters' own baselines.
///
/// A line is the characters sharing a baseline, in the order the stream prints them, and its left edge is the
/// first character's x. This is the reading `page.text` comes from — the page's own — and not
/// `read::span_lines`, which splits one printed line on every size or bold change.
fn lines_of(text: &pdfium_render::prelude::PdfPageText<'_>) -> Vec<(f64, String)> {
    let mut lines: Vec<(f64, f64, String)> = Vec::new();

    for character in text.chars().iter() {
        let glyph = character.unicode_string().unwrap_or_default();
        let Ok((origin, baseline)) = character.origin() else {
            continue;
        };

        let x = origin.value as f64;
        let y = baseline.value as f64;

        match lines.iter_mut().find(|(_, seen, _)| (*seen - y).abs() < 1.0) {
            Some((left, _, text_so_far)) => {
                *left = (*left).min(x);
                text_so_far.push_str(&glyph);
            }
            None => lines.push((x, y, glyph)),
        }
    }

    lines.into_iter().map(|(left, _, text)| (left, text)).collect()
}

/// The page's column edges, left to right, from the printed lines' own left edges.
///
/// The clustering is `columns.rs`'s: an edge within [`EDGE_TOLERANCE`] is the same edge. Every edge is
/// reported rather than filtered by a share, because a caption beside the body is a column the reader can see
/// even where it carries too few lines to be one.
fn cluster(text: &pdfium_render::prelude::PdfPageText<'_>) -> Vec<(f64, usize)> {
    let mut tally: Vec<(f64, usize)> = Vec::new();

    for (left, _) in lines_of(text) {
        let edge = (left / EDGE_TOLERANCE).round() * EDGE_TOLERANCE;

        match tally.iter_mut().find(|(seen, _)| (*seen - edge).abs() <= EDGE_TOLERANCE) {
            Some((_, count)) => *count += 1,
            None => tally.push((edge, 1)),
        }
    }

    tally.sort_by(|(left, _), (right, _)| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    tally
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

fn book_of(arguments: &[String]) -> String {
    arguments
        .iter()
        .position(|argument| argument == "--book")
        .and_then(|index| arguments.get(index + 1))
        .map(String::as_str)
        .unwrap_or(REFERENCE_BOOK)
        .to_string()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}