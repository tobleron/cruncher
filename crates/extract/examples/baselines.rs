//! **Two columns printed on one baseline** (task `00384`).
//!
//! `extract::engine::columns` finds a page's columns by **frequency** — an edge carrying a quarter of the
//! page's lines — and returns nothing where no edge repeats. *A Selection of Poetry by Rumi* page 14 is that
//! page: its twenty lines open at 208, 198, 209, 249, 151, 183, 116, 273, 301, 299, 230, 130, 254, 269, 142,
//! 169, 269, 135, 250, 301, so no edge carries a quarter of them and the page is read as one column.
//!
//! **The fact the frequency reading cannot see is the baseline.** `What is the mi'raj` at x **130.5** and
//! `mi'raj according to Islamic tradition` at x **269.2** are printed on one baseline at **429.0**, and two
//! lines on one baseline at different left edges are two columns — a test that needs no margin and no share.
//!
//! So this example measures the two readings side by side over a book, because the change is only safe where
//! they do not disagree:
//!
//! - **pages** — how many the frequency reading returns columns for, and how many the baseline reading finds.
//! - **the overlap** — pages where the frequency reading finds **nothing** and the baseline reading finds a
//!   pair. Those are the pages a baseline rule would touch, and every other page keeps its reading.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example baselines -- \
//!     --book "data/archive/<entry>/original.pdf" --pages 14 --dump
//! cargo run -p extract --release --example baselines -- --summary --pages 1-400
//! ```

use std::path::{Path, PathBuf};

use extract::engine::{columns, native, read, structure::typography::LineFacts};

/// Two lines sit on one baseline within this distance, in points — the bar `read` groups its bands on.
const BASELINE_TOLERANCE: f64 = 1.0;

/// Two left edges further apart than this are two columns, not one line's indent.
const COLUMN_POINTS: f64 = 40.0;

/// **One baseline and every line printed on it.** Two columns are two lines here, not one line with a gap
/// inside it: a footnote, a caption or a raised mark between them ends the run, so the two arrive as separate
/// lines in the stream and are gathered back together by their baseline.
#[derive(Debug, Clone)]
struct Baseline {
    y: f64,
    lines: Vec<LineFacts>,
}

impl Baseline {
    /// The lines' left edges on this baseline, sorted.
    fn edges(&self) -> Vec<f64> {
        let mut edges: Vec<f64> = self.lines.iter().map(|line| line.x).collect();
        edges.sort_by(f64::total_cmp);
        edges
    }

    /// **The two edges more than [`COLUMN_POINTS`] apart**, when the baseline carries two columns.
    fn pair(&self) -> Option<(f64, f64)> {
        self.edges()
            .windows(2)
            .find(|pair| pair[1] - pair[0] > COLUMN_POINTS)
            .map(|pair| (pair[0], pair[1]))
    }
}

/// Group the lines by their baseline. **Not by contiguity**: the two columns of page 14 are separated in the
/// stream by the footnote printed between them, so a baseline is gathered from every line on it wherever it
/// arrives, and the group keeps the order the baselines were first seen in.
fn baselines_of(lines: &[LineFacts]) -> Vec<Baseline> {
    let mut out: Vec<Baseline> = Vec::new();

    for line in lines {
        match out.iter_mut().find(|open| (open.y - line.y).abs() <= BASELINE_TOLERANCE) {
            Some(open) => open.lines.push(line.clone()),
            None => out.push(Baseline { y: line.y, lines: vec![line.clone()] }),
        }
    }

    out
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let summary = arguments.iter().any(|argument| argument == "--summary");
    let dump = arguments.iter().any(|argument| argument == "--dump");

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let evidence = read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    let mut seen = 0usize;
    let mut aligned = 0usize;
    let mut by_frequency = 0usize;
    let mut by_baseline = 0usize;
    let mut overlap = 0usize;
    let mut pairs = 0usize;
    let mut gaps: Vec<f64> = Vec::new();

    for (page, page_lines) in evidence.pages.iter().zip(&evidence.lines) {
        let number = page.n;
        if !range.contains(&number) {
            continue;
        }

        let seen_bands = columns::columns_of(&page_lines.lines);
        let read_bands = baselines_of(&page_lines.lines);
        let found: Vec<&Baseline> = read_bands.iter().filter(|baseline| baseline.pair().is_some()).collect();

        if !summary && !dump {
            println!(
                "== page {number} ==  printed lines {}  lines {}  baselines {}  columns by frequency {}  by baseline {}",
                page.text.lines().count(),
                page_lines.lines.len(),
                read_bands.len(),
                seen_bands.len(),
                found.len()
            );
            continue;
        }

        seen += 1;
        aligned += usize::from(read_bands.len() == page.text.lines().count());
        by_frequency += usize::from(seen_bands.len() >= 2);
        by_baseline += usize::from(!found.is_empty());
        overlap += usize::from(seen_bands.len() < 2 && !found.is_empty());
        pairs += found.len();

        for baseline in &found {
            if let (Some(left), Some(right)) = (baseline.edges().first().copied(), baseline.edges().last().copied()) {
                gaps.push(right - left);
            }
        }

        if dump {
            for baseline in &read_bands {
                let marked = baseline.pair().map_or(String::new(), |(left, right)| format!("   <- {} / {:.1}", left, right));
                println!(
                    "  {:>7.1}  {} lines  edges {}{}",
                    baseline.y,
                    baseline.lines.len(),
                    baseline.edges().iter().map(|edge| format!("{edge:.1}")).collect::<Vec<String>>().join(", "),
                    marked
                );
            }
        }
    }

    if !summary {
        return;
    }

    gaps.sort_by(f64::total_cmp);
    println!(
        "pages {}  geometry arrives {}  columns by frequency {}  by baseline {}  overlap {}  two-column baselines {}",
        seen, aligned, by_frequency, by_baseline, overlap, pairs
    );
    if !gaps.is_empty() {
        println!(
            "widest pair on a two-column baseline: median {:.1} pt, narrowest {:.1}, widest {:.1}",
            gaps[gaps.len() / 2],
            gaps[0],
            gaps[gaps.len() - 1]
        );
    }
}

fn range_of(arguments: &[String]) -> std::ops::RangeInclusive<u32> {
    let position = arguments.iter().position(|argument| argument == "--pages");
    let Some(value) = position.and_then(|index| arguments.get(index + 1)) else {
        return 1..=10;
    };

    let bounds: Vec<u32> = value.split('-').filter_map(|part| part.trim().parse().ok()).collect();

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