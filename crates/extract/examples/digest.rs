//! The digest and the run-in titles over a real book (task `00288`, step 1).
//!
//! `00288` needs two readings of the same text layer, and this prints both so the shapes can be
//! judged before anything is built on them:
//!
//! - **the run-in titles** — [`runin::sections`] over every page, the third heading signal on a book
//!   whose titles are set in spaced capitals on the body line, where the outline leg reports 0 and the
//!   line-scoring leg reports 0 candidates.
//! - **the digest** — the largest-font and opening lines of each page, which is what makes a
//!   whole-book outline pass fit the window: the full text measures ~328 500 tokens against 128 000.
//!
//! Usage, with paths as arguments and nothing run from inside the data:
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example digest -- \
//!   "data/input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf" /tmp/digest-out
//! ```
//!
//! The token figure is **characters ÷ 4**, labelled as such: the workspace holds no tokenizer, and a
//! request is what turns an estimate into a measurement.

use std::path::{Path, PathBuf};

use extract::engine::{native, read, structure::runin};

/// A run printed on more than this share of the book is a **running head**, not a title.
///
/// Measured, not assumed: on this book the heads print on **181, 173 and 181** pages of 365, while
/// the most repeated real title — `KEY TERMS`, the per-entry furniture — prints on **41**. A quarter
/// of the book is the widest bar that separates them with room on both sides.
const HEAD_PAGE_SHARE: usize = 4;

/// How many titles one page contributes to the digest. The reference book repeats its furniture
/// across every entry, so an unbounded page line is mostly repetition.
const TITLES_PER_PAGE: usize = 6;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.len() != 2 {
        eprintln!("usage: digest <pdf path> <output directory>");
        std::process::exit(2);
    }

    let source = PathBuf::from(&arguments[0]);
    let destination = PathBuf::from(&arguments[1]);

    let pdfium = native::pdfium().unwrap_or_else(|cause| {
        eprintln!("the Pdfium library is not bound: {cause}");
        eprintln!("export DATA_CRUNCHER_PDFIUM at a libpdfium.* to read a PDF");
        std::process::exit(3);
    });
    let document = pdfium
        .load_pdf_from_file(&source, None)
        .unwrap_or_else(|cause| {
            eprintln!("{} would not load: {cause}", source.display());
            std::process::exit(4);
        });

    let evidence = read::read(&document).unwrap_or_else(|cause| {
        eprintln!("{} would not read: {cause}", source.display());
        std::process::exit(5)
    });

    std::fs::create_dir_all(&destination).unwrap_or_else(|cause| {
        eprintln!("{}: {cause}", destination.display());
        std::process::exit(6)
    });

    // --- the run-in titles -------------------------------------------------------------
    let pages: Vec<(u32, &str)> = evidence.pages.iter().map(|page| (page.n, page.text.as_str())).collect();
    let runs = runin::sections(&pages);
    write_runs(&destination.join("runs.tsv"), &runs);

    // --- the digest --------------------------------------------------------------------
    let digest = digest_lines(&runs, pages.len());
    write_digest(&destination.join("digest.txt"), &digest);

    // --- the page text the chunks are cut from -----------------------------------------
    // `pdftotext` in reading order interleaves this book's three columns line by line — the
    // running head arrives as `C O N S E R V AT I O N / Conservation / Laws / OF / MASS.` — so the
    // sample bodies come from the pipeline's own normalised text, one file per page.
    // Two readings, because neither is enough on its own. `pages/` is the normalised page text —
    // the prose, in reading order, with words intact (`closer` whole, lines breaking at word
    // boundaries). `marks/` is the paragraph signal from the line edges — the fragments themselves
    // split a justified line mid-word (`the clos` / `er`), so they locate a paragraph start rather
    // than carry the text.
    let pages_dir = destination.join("pages");
    let marks_dir = destination.join("marks");
    for directory in [&pages_dir, &marks_dir] {
        std::fs::create_dir_all(directory).unwrap_or_else(|cause| panic!("{}: {cause}", directory.display()));
    }

    for page in &evidence.pages {
        let name = format!("{:04}.txt", page.n);

        let body = pages_dir.join(&name);
        std::fs::write(&body, format!("{}\n", page.text)).unwrap_or_else(|cause| panic!("{}: {cause}", body.display()));

        let marks = marks_dir.join(&name);
        std::fs::write(&marks, marked_page(&evidence, page.n)).unwrap_or_else(|cause| panic!("{}: {cause}", marks.display()));
    }

    // The book's furniture, by the same measured rule the digest uses: a line printed on more than
    // a quarter of the pages is a running head and not body text. `Conservation` / `Laws` and
    // `Fluid` / `Mechanics` are the margin heads on this book; a length bar cannot separate them
    // from `CONSERVATION OF MASS.` or `Other Conservation Laws`, which are short and real.
    let furniture = furniture_lines(&evidence, FURNITURE_PAGES);
    let furniture_path = destination.join("furniture.txt");
    std::fs::write(&furniture_path, furniture.join("\n") + "\n").unwrap_or_else(|cause| panic!("{}: {cause}", furniture_path.display()));

    let digest_chars: usize = digest.iter().map(|line| line.chars().count()).sum();
    let body_chars: usize = pages.iter().map(|(_, page)| page.chars().count()).sum();

    println!("pages read        {}", pages.len());
    println!("run-in titles     {}  ({} distinct)", runs.len(), distinct_runs(&runs));
    println!("digest lines      {}  ({} chars, ~{} tokens at 4 chars/token)", digest.len(), digest_chars, digest_chars / 4);
    println!("whole text        {} chars, ~{} tokens at 4 chars/token", body_chars, body_chars / 4);
    println!("wrote             {}", destination.display());
}

/// The run-in titles with the page that printed each.
fn write_runs(path: &Path, runs: &[runin::RunInSection]) {
    let lines: Vec<String> = runs.iter().map(|run| format!("{}\t{}", run.page, run.printed)).collect();
    std::fs::write(path, lines.join("\n") + "\n").unwrap_or_else(|cause| panic!("{}: {cause}", path.display()));
}

/// How many titles repeat. The running head repeats on every page and is not filtered by the leg.
fn distinct_runs(runs: &[runin::RunInSection]) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    for run in runs {
        let printed = run.printed.trim();
        if !seen.contains(&printed) {
            seen.push(printed);
        }
    }
    seen.len()
}

/// A paragraph marker: what `normalise` throws away and the edge puts back.
/// How much of an indented fragment is kept, so it can be found in the page text.
const FRAGMENT_LOOKAHEAD: usize = 24;

/// The page's lines, each carrying its left edge, with an indented line marked `¶`.
///
/// [`read::Evidence`] holds both readings of a page: `pages` is the normalised text, which has no
/// blank lines and no indentation, and `lines` is [`read::PageLines`], whose `LineFacts` carry `x`.
/// The margin is the edge the majority of the page's lines sit at, so a paragraph start is a line
/// set in by more than a point beside it — measured rather than assumed from a constant.
fn marked_page(evidence: &read::Evidence, number: u32) -> String {
    let Some(page) = evidence.lines.iter().find(|page| (page.page + 1) as u32 == number) else {
        return String::new();
    };

    // The margin is the edge the body text **repeatedly** starts at — the most common one, rounded
    // to half a point. Two other readings were measured and both are wrong on this page: the median
    // sits inside the text block and marks every line to its right (**57** markers against roughly
    // five paragraphs), and the page's minimum belongs to the margin running head, which puts the
    // whole body right of it and marks **114** of them.
    let mut edges: Vec<i64> = page.lines.iter().map(|line| (line.x * 2.0).round() as i64).collect();
    edges.sort_unstable();
    let margin = edges
        .into_iter()
        .fold(Vec::<(i64, usize)>::new(), |mut tally, edge| {
            match tally.last_mut() {
                Some((seen, count)) if *seen == edge => *count += 1,
                _ => tally.push((edge, 1)),
            }
            tally
        })
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map_or(0.0, |(edge, _)| (edge as f64) / 2.0);

    // Only the indented fragments, each with enough of its own text to be found in the page text.
    page.lines
        .iter()
        .filter(|line| line.x - margin > 1.0)
        .map(|line| line.text.trim().chars().take(FRAGMENT_LOOKAHEAD).collect::<String>())
        .filter(|fragment| !fragment.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// A line printed on more than this many pages is furniture, not body text.
///
/// Measured, not assumed: the per-entry furniture prints **38–40** times over 365 pages
/// (`CONCEPT`, `HOW IT WORKS`, `APPLICATIONS`, `WHERE TO LEARN MORE`, `KEY TERMS`), the most
/// repeated ordinary line below it is **24**. Thirty is the bar with room on both sides. The
/// **margin** heads are not in this list at all — `Conservation` and `Laws` print 7 and 6 times,
/// indistinguishable from ordinary short lines by frequency — and are dropped by position instead.
const FURNITURE_PAGES: usize = 30;

/// The lines the whole book repeats, longest first.
fn furniture_lines(evidence: &read::Evidence, bar: usize) -> Vec<String> {
    let mut printed_on: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for page in &evidence.pages {
        for line in page.text.lines() {
            let stripped = line.trim();
            if !stripped.is_empty() {
                *printed_on.entry(stripped).or_default() += 1;
            }
        }
    }

    let mut repeated: Vec<String> = printed_on
        .into_iter()
        .filter(|(_, pages)| *pages > bar)
        .map(|(line, _)| line.to_string())
        .collect();
    repeated.sort_by_key(|line| std::cmp::Reverse(line.chars().count()));
    repeated
}

/// One line per page: the page number and the titles the page prints.
///
/// **The digest is built from the run-in titles, not from font size.** The largest-font route was
/// measured first and is wrong on this book: `p8` came back as `| 1 | SCIENCE OF EVERYDAY THINGS | 1 |
/// SCIENCE OF EVERYDAY THINGS`, the running head twice, because no line on a page is larger than any
/// other — the titles are set **inline**. Sorting by `size` therefore picks the header and repeats it.
///
/// The running head is dropped by [`HEAD_PAGE_SHARE`], the book's furniture is left in for the model
/// to group past, and a page repeats nothing: its titles are de-duplicated in reading order.
fn digest_lines(runs: &[runin::RunInSection], page_count: usize) -> Vec<String> {
    let bar = page_count / HEAD_PAGE_SHARE;

    let mut printed_on: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for run in runs {
        *printed_on.entry(run.printed.trim()).or_default() += 1;
    }

    let heads: Vec<&str> = printed_on
        .iter()
        .filter_map(|(printed, pages)| (*pages > bar).then_some(*printed))
        .collect();

    (1..=page_count)
        .map(|number| {
            let mut seen: Vec<&str> = Vec::new();
            for run in runs.iter().filter(|run| run.page as usize == number) {
                let printed = run.printed.trim();
                if !heads.contains(&printed) && !seen.contains(&printed) {
                    seen.push(printed);
                }
            }

            let mut parts = vec![format!("p{number}:")];
            parts.extend(seen.iter().take(TITLES_PER_PAGE).map(|printed| printed.to_string()));
            parts.join(" | ")
        })
        .collect()
}

fn write_digest(path: &Path, lines: &[String]) {
    std::fs::write(path, lines.join("\n") + "\n").unwrap_or_else(|cause| panic!("{}: {cause}", path.display()));
}