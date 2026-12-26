//! Pdfium's own segment tree, and the two line readings beside it (task `00322`).
//!
//! The measurement `read::span_lines` needs before it is rewritten. Pdfium merges the page's text boxes
//! into **segments** — *"the minimum number of spans of text that share text styles on the page"* — so a
//! segment is a **span**, not a line, and the question is how many of them sit on one baseline and what
//! that grouping produces against the two readings the pipeline has today:
//!
//! - `FPDFText_GetBoundedText`, one string per page — **68** lines on page 11;
//! - [`extract::engine::read`]`::span_lines`, a run of characters within a point of the run's first
//!   baseline — **82** on page 11 and **109** on page 39.
//!
//! `…real val` and `ues.` are **one** printed line and **two** span lines, which is why `split_word`
//! refuses the pair and the join takes a space. The three counts below are the evidence for whichever
//! reading replaces them.
//!
//! ```bash
//! cargo run -p extract --example segments -- --count --pages 9-39
//! cargo run -p extract --example segments -- --segments --pages 9
//! ```

use std::path::{Path, PathBuf};

use extract::engine::{native, read};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let detail = arguments.iter().any(|argument| argument == "--segments");

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let evidence = read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    let mut totals = (0usize, 0usize, 0usize);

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

        // **The page's own height, not the first page's.** The cover is taller than the body — measured
        // 889.5 against 791 pt on this book — so a height taken once offsets every page's `y` by a
        // constant and puts the running head in the footer. The counts below are unaffected, because a
        // grouping compares baselines within one page, but the printed coordinates are not.
        let height = page.height().value as f64;

        let segments: Vec<Segment> = text_layer
            .segments()
            .iter()
            .map(|segment| Segment::of(&segment, height))
            .collect();

        let grouped = group_on_baselines(&segments);
        let spanned = evidence
            .lines
            .get(number as usize)
            .map_or(0, |lines| lines.lines.len());
        let printed = page_text_lines(&text_layer.all());

        totals.0 += segments.len();
        totals.1 += grouped.len();
        totals.2 += spanned;

        println!(
            "== page {number} ==  {} segments, {} baselines, {} span lines, {} printed lines",
            segments.len(),
            grouped.len(),
            spanned,
            printed
        );

        if detail {
            for segment in &segments {
                println!(
                    "  x {:>7.2}   y {:>7.2}   baseline {:>7.2}   size {:>5.2}  {}",
                    segment.x, segment.y, segment.bottom, segment.size, segment.text
                );
            }
        }
    }

    println!(
        "over the range: {} segments, {} baselines, {} span lines",
        totals.0, totals.1, totals.2
    );
}

/// One of Pdfium's segments, reduced to the facts a line is grouped by.
struct Segment {
    /// The left edge, from the segment's own rectangle.
    x: f64,
    /// Distance from the top of the page to the segment's **top** edge.
    y: f64,
    /// The segment's lower edge, so a baseline can be recovered from it.
    bottom: f64,
    size: f64,
    text: String,
}

impl Segment {
    fn of(segment: &pdfium_render::prelude::PdfPageTextSegment<'_>, page_height: f64) -> Self {
        let bounds = segment.bounds();
        // Held, not chained: `chars()` hands back a collection that borrows the segment, and the first
        // character borrows the collection, so both stay bound for the length of this call.
        let chars = segment.chars().ok();
        let first = chars.as_ref().and_then(|chars| chars.iter().next());

        let (origin_x, baseline) = first
            .as_ref()
            .and_then(|character| character.origin().ok())
            .map(|(left, baseline)| (left.value as f64, baseline.value as f64))
            .unwrap_or((bounds.left().value as f64, bounds.bottom().value as f64));

        Self {
            x: origin_x,
            y: page_height - bounds.top().value as f64,
            bottom: page_height - baseline,
            size: first
                .as_ref()
                .map_or(0.0, |character| character.unscaled_font_size().value as f64),
            text: segment.text().trim().to_string(),
        }
    }
}

/// Segments sharing one baseline, in the order the document defines them.
///
/// The same rule `span_lines` applies to characters — within a point of the open run's baseline — and the
/// same split on a size change, because a segment is a span and a line may legitimately carry two of them.
fn group_on_baselines(segments: &[Segment]) -> Vec<String> {
    const BASELINE_TOLERANCE: f64 = 1.0;

    let mut lines: Vec<String> = Vec::new();
    let mut open: Option<(f64, f64, String)> = None;

    for segment in segments.iter().filter(|segment| !segment.text.is_empty()) {
        let continues = open.as_ref().is_some_and(|(baseline, size, _)| {
            (baseline - segment.bottom).abs() <= BASELINE_TOLERANCE && (size - segment.size).abs() < 0.01
        });

        if continues {
            if let Some(run) = open.as_mut() {
                // **A space, and the reason.** Two segments sharing a baseline and a size are ones Pdfium
                // did *not* merge, so they are disjoint runs of the same line and joining them without a
                // separator would fuse `real val` and `ues` into one word. The counts below are the
                // measurement; the joining is here only so the diagnostic prints readable text.
                run.2.push(' ');
                run.2.push_str(&segment.text);
            }
            continue;
        }

        if let Some((_, _, text)) = open.take() {
            lines.push(text);
        }
        open = Some((segment.bottom, segment.size, segment.text.clone()));
    }

    if let Some((_, _, text)) = open {
        lines.push(text);
    }

    lines
}

/// The page's own reading, counted the way `crates/chunk` counts it.
fn page_text_lines(all: &str) -> usize {
    all.lines().map(str::trim).filter(|line| !line.is_empty()).count()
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