//! **Does the page draw the marks** (task `00382`): the reader's guarantee names underline and strike-through, and the
//! annotations came back at **0** over **572** pages, so the second fact is whether the pages carry either as something
//! the renderer draws.
//!
//! **The measurement, and why it is a render and not a text read.** A typeset underline is a rule drawn under the
//! baseline and a strike-out a rule across it; neither is a character attribute, and `pdfium-render` 0.9.7 exposes the
//! font descriptor's flags only (`src/pdf/document/page/text/char.rs:173`) — serif, italic, bold, all caps. So the page
//! is rendered and the pixels are read: **a horizontal run of dark pixels spanning most of the text width is a rule**,
//! and the question the reader's guarantee turns on is answered with a number per book.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example rules -- data/archive/<entry>/original.pdf
//! ```
//!
//! **What the number is and is not.** A rule spanning the text width is an underline, a divider or a table line, and
//! the three are not told apart here — the count is the fact the flag waits on, and the reading of an individual rule
//! belongs to the page leg (`00290`) and not to this measurement.

use std::path::PathBuf;

use extract::engine::{native, plates};

/// **The scale a page is rendered at.** The plates leg's own reading calibration, so the count is taken at the scale
/// the other page legs already use and cannot drift from them.
const SCALE: f32 = plates::PAGE_READ_SCALE;

/// **The three widths a run is read at**, as fractions of the page: a run under a word, a run across a column, and a
/// run across the page. The reader's guarantee names the first, and the three are not the same fact — a divider and a
/// table line are not an underline, and the count has to say which it found.
const WIDTHS: &[(&str, f32)] = &[("under a word", 0.12), ("across a column", 0.25), ("across the page", 0.55)];

/// **A pixel counts as ink below this.** Greyscale, so a scan's paper is not ink and a typeset page's white is not.
const INK: u8 = 128;

fn main() {
    let paths: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() {
        panic!("passing one or more PDFs: cargo run -p extract --example rules -- <pdf>…");
    }

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));

    for path in &paths {
        let document = pdfium
            .load_pdf_from_file(path, None)
            .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));
        let pages = document.pages().len() as u32;

        let catalog = plates::Catalog::open(path).unwrap_or_else(|cause| panic!("{} would not open: {cause}", path.display()));

        let mut counts = [0usize; 3];
        let mut drawn_counts = [0usize; 3];
        let mut pages_with = [0usize; 3];
        let mut rendered = 0usize;

        for page in 1..=pages {
            // **The plates leg renders the page**, so the scale and the grey-to-rgba normalisation are the ones the
            // other page legs already read and the count cannot drift from them.
            let Ok(png) = catalog.page_png(page, SCALE) else { continue };
            let Ok(page_image) = image::load_from_memory(&png) else { continue };
            let rgba = page_image.to_rgba8();

            rendered += 1;

            for (index, (_, fraction)) in WIDTHS.iter().enumerate() {
                let (found, drawn) = rules_on(rgba.as_raw(), rgba.width() as usize, rgba.height() as usize, *fraction);

                counts[index] += found;
                drawn_counts[index] += drawn;
                pages_with[index] += usize::from(drawn > 0);
            }
        }

        let report: Vec<String> = WIDTHS
            .iter()
            .zip(counts.iter().zip(pages_with.iter()).zip(drawn_counts.iter()))
            .map(|((name, _), ((count, pages), drawn))| format!("{name}: {count} runs, {drawn} drawn over {pages} pages"))
            .collect();

        println!("{}  {pages} pages, {rendered} rendered — {}", path.display(), report.join(", "));
    }
}

/// **The rules a page carries** at one width — horizontal runs of ink spanning `fraction` of the page, counted once per
/// run and not once per row, because a two-pixel-thick line is one rule.
///
/// **A run has to be deep, not merely wide.** A line of text also produces long runs of ink — the strokes of a bold
/// heading chain across a row — so a rule is only counted where the run reaches into the row above **and** the row
/// below, which a one- or two-pixel line does and a line of type does not. Both figures are returned: every run, and
/// the runs that are deep enough to be drawn.
fn rules_on(rgba: &[u8], width: usize, height: usize, fraction: f32) -> (usize, usize) {
    let bar = width as f32 * fraction;
    let mut runs = 0usize;
    let mut deep = 0usize;

    let mut previous = 0usize;
    let mut armed = false;

    for row in 0..height {
        let run = longest_run(rgba, width, row);

        if run as f32 >= bar {
            runs += 1;

            // **The run reaches into both neighbours** — the mark of a drawn line and not of a line of type.
            if !armed && run >= previous && row + 1 < height && longest_run(rgba, width, row + 1) as f32 >= bar * 0.8 {
                deep += 1;
            }
            armed = true;
            previous = run;
            continue;
        }

        armed = false;
        previous = 0;
    }

    (runs, deep)
}

/// **The longest run of ink in one row**, so a rule is measured by how far it reaches and not by how dark it is.
fn longest_run(rgba: &[u8], width: usize, row: usize) -> usize {
    let mut longest = 0usize;
    let mut current = 0usize;

    for column in 0..width {
        let pixel = (row * width + column) * 4;
        let Some(luma) = rgba.get(pixel) else { break };

        if *luma < INK {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }

    longest
}