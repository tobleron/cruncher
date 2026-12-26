//! **Does the page hold the lines apart** (task `00382`, the reader's cycle step 6): the reader's guarantee names
//! *"new lines, paragraphs (by means of a block or chunk of information inter-related so they have to stay together
//! regardless if it spans several columns or pages but the author decided it to be in one block of info)"*, and the
//! edition today joins every line into a prose run — measured on *A Selection of Poetry by Rumi*, where a page of verse
//! arrives as three paragraphs.
//!
//! **Why this is a page-side measurement and not a reading of the edition.** The check reports `line_breaks` absent from
//! every chapter of every book, and an absence cannot say whether the mark was dropped or never existed. The page
//! carries the fact: [`LineFacts`] holds every printed line with its own left edge, so the question the edition turns on
//! is whether the page **broke** the text apart or **wrapped** it.
//!
//! **The two figures, and why both are needed.** A wrapped line runs to the column's full width and the next line
//! continues the sentence; a broken line stops short and the next line opens a new thought. So the measurement is the
//! share of lines that stop short of the page's own widest line, beside the share that ends mid-sentence and hands the
//! sentence to the line below. A book of prose is the first figure and low in the second; a book of verse is the
//! opposite, and the two together are the fact a hard-break rule would be built on.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example lines -- data/archive/<entry>/original.pdf
//! ```

use std::path::PathBuf;

use extract::engine::{native, read, structure::typography::LineFacts};

/// **Two edges are the same edge within this gap**, in points. `chunk::indents` rounds a page's margin to half a
/// point, and a centred line can land inside it of the line above — measured at **0** points apart on the poetry
/// book's page 4, which is why the consecutive-gap reading broke a run mid-thought.
const MARGIN: f64 = 1.0;

/// **Three consecutive off-margin lines are a run and not a stray indent.** A paragraph's opening line is set in
/// beside the margin on its own; a page of verse is off the margin on every line.
const RUN: usize = 3;

/// **`--show N` prints one page's own lines**, so a rule is written against what the page sets and not against a
/// share of it. The figures are the measurement; this is the reading behind them.
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let show = number_of(&arguments, "--show");
    let paths: Vec<PathBuf> = arguments
        .iter()
        .filter(|argument| *argument != "--show" && argument.parse::<usize>().is_err())
        .map(PathBuf::from)
        .collect();

    if paths.is_empty() {
        panic!("passing one or more PDFs: cargo run -p extract --example lines -- <pdf>… [--show 5]");
    }

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));

    for path in &paths {
        let document = pdfium
            .load_pdf_from_file(path, None)
            .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

        let evidence = read::read(&document).unwrap_or_else(|cause| panic!("{} would not read: {cause}", path.display()));

        let mut lines = 0usize;
        let mut pages = 0usize;
        let mut held = 0usize;
        let mut wrapped = 0usize;
        let mut held_pages = 0usize;
        let mut longest_run = 0usize;

        for page in &evidence.lines {
            let carried: Vec<&LineFacts> = page.lines.iter().filter(|line| !line.text.trim().is_empty()).collect();
            if carried.is_empty() {
                continue;
            }

            if show.is_some_and(|wanted| page.page + 1 == wanted) {
                // **To a tenth of a point, not to a whole one** (`00384`): the column test asks whether two lines
                // share a baseline, and the two columns of a verse page sit a fraction apart — a rounded figure
                // hides exactly the distance the rule reads.
                for line in &carried {
                    println!("  {:>7.1} {:>7.1}  {}", line.x, line.y, line.text.trim());
                }
                continue;
            }

            pages += 1;
            lines += carried.len();

            // **Ends mid-sentence, and the line below opens lower-case** — the sentence was wrapped, not broken.
            wrapped += carried
                .windows(2)
                .filter(|pair| !ends_a_sentence(&pair[0].text) && opens_lower_case(&pair[1].text))
                .count();

            // **The page's margin is its modal edge**, the same reading `indents` takes, and a line whose edge is not
            // the margin is set apart — which is what centred verse is and what justified prose is not.
            let margin = modal_edge(&carried);
            let in_run = held_in_runs(&carried, margin, RUN);

            held += in_run;
            held_pages += usize::from(in_run > 0);
            longest_run = longest_run.max(longest_run_of(&carried, margin));
        }

        if pages == 0 {
            println!("{}  no readable lines", path.display());
            continue;
        }

        println!(
            "{}  {} pages, {} lines ({} a page), {} of them held apart ({:.0}%) on {} pages, longest run {}, {} wrapped on ({:.0}%)",
            path.display(),
            pages,
            lines,
            lines / pages,
            held,
            (held as f32 / lines as f32) * 100.0,
            held_pages,
            longest_run,
            wrapped,
            (wrapped as f32 / lines.saturating_sub(1) as f32) * 100.0
        );
    }
}

/// **The page's margin — the edge the most lines open at**, rounded to [`MARGIN`]. The same reading
/// `extract::engine::indents` takes, and for the same measured reason: the median sits inside the text block and the
/// minimum belongs to the margin's running head.
fn modal_edge(carried: &[&LineFacts]) -> f64 {
    let mut edges: Vec<f64> = carried.iter().map(|line| (line.x / MARGIN).round() * MARGIN).collect();
    edges.sort_by(f64::total_cmp);
    edges.dedup();

    edges
        .into_iter()
        .max_by(|left, right| {
            carried.iter().filter(|line| rounded(line.x) == *left).count().cmp(&carried.iter().filter(|line| rounded(line.x) == *right).count())
        })
        .unwrap_or(0.0)
}

fn rounded(edge: f64) -> f64 {
    (edge / MARGIN).round() * MARGIN
}

/// **The lines that sit inside a run of [`RUN`] or more consecutive off-margin lines** — the figure the rule reads,
/// because an off-margin line on its own is a paragraph indent and not a page held apart.
fn held_in_runs(carried: &[&LineFacts], margin: f64, minimum: usize) -> usize {
    let off: Vec<bool> = carried.iter().map(|line| (line.x - margin).abs() > MARGIN).collect();
    let mut held = 0usize;
    let mut start: Option<usize> = None;

    for (index, taken) in off.iter().enumerate() {
        if *taken {
            start.get_or_insert(index);
            continue;
        }

        if let Some(opening) = start.take() {
            if index - opening >= minimum {
                held += index - opening;
            }
        }
    }

    if let Some(opening) = start {
        held += off.len() - opening;
    }

    held
}

/// **The longest run of consecutive lines set off the page's margin**, counted as the lines it holds.
fn longest_run_of(carried: &[&LineFacts], margin: f64) -> usize {
    let mut best = 0usize;
    let mut run = 0usize;

    for line in carried {
        if (line.x - margin).abs() > MARGIN {
            run += 1;
            best = best.max(run);
        } else {
            run = 0;
        }
    }

    best
}

/// **A line ends a sentence** — `.` `?` `!` and the marks that close a thought in the books this project reads.
fn ends_a_sentence(line: &str) -> bool {
    line.chars()
        .rev()
        .find(|character| !character.is_whitespace() && !matches!(character, '"' | '\'' | ')' | ',' | ';' | ':'))
        .is_some_and(|character| matches!(character, '.' | '!' | '?' | '…' | '—'))
}

/// **The next line opens lower-case**, so a sentence carried over from the line above is a wrap and not a new thought.
fn opens_lower_case(line: &str) -> bool {
    line.chars().next().is_some_and(char::is_lowercase)
}

/// **One argument read as a number**, so `--show 5` takes its own value.
fn number_of(arguments: &[String], flag: &str) -> Option<usize> {
    let position = arguments.iter().position(|argument| argument == flag)?;
    arguments.get(position + 1)?.parse().ok()
}