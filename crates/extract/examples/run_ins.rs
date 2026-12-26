//! **How many of a book's capitals titles are run-ins** (task `00394`, the finalised standard's heading rules 2 and 3).
//!
//! The standard says a heading's **role** is separated from its **appearance**, and that a run-in title stays inside
//! the paragraph it holds. Both need a fact the edition cannot supply: the edition holds the headings the pipeline
//! promoted, and an absence of evidence reads the same as an absence of the thing. The page carries the fact, so the
//! measurement is taken there.
//!
//! **Two readings, and why both.** A run-in is a capitals title closed by `.` or `:` with **prose on the same line** —
//! measured on the science book's page 19, which prints `THE FIRST HYPOTHESIS. Indeed, physics stands in relation to
//! the sciences as`, and the edition carries that title as a `===` section. The second reading is the size: a
//! set-apart title is printed larger than the page's own body, so a run-in's span size sits at the body's. A title
//! that is neither isolated nor larger is the same line's prose, and promoting it broke a paragraph.
//!
//! **What follows a run-in is prose, and a sentence opens with a capital** — the first version of this test required
//! a lower-case opening and read page 19's own run-in as nothing, returning **1** shape over the whole book against
//! the **805** the corrected test finds. The test in force is that the rest carries lower-case letters inside its
//! first forty characters: a sentence does, and a further capitals title or a caption line does not.
//!
//! ```bash
//! DATA_CRUNCHER_PDFIUM=/path/to/libpdfium.dylib \
//!   cargo run -p extract --release --example run_ins -- data/archive/<entry>/original.pdf [--show 19]
//! ```

use std::path::PathBuf;

use extract::engine::{native, read, structure::typography::LineFacts};

/// **Six characters is the smallest title worth reading.** Below that a capitals fragment is an abbreviation, an
/// initial or a name, and the run-in pattern would take all of them. The count is of the title's own characters, not
/// of its words, because a title runs to several words and the pattern takes them all.
const MIN_TITLE: usize = 6;

/// **A title seen more than this many times is furniture.** A running head repeats on every page of a section; a title
/// belongs to one place. The count is of how often the **same title string** appears, not of how many pages carry it,
/// because a wrapped title's halves differ page to page. The threshold is generous because a book's own repeated
/// sub-title is still a title.
const REPEATED: usize = 8;

/// **A title's characters**: capitals, digits, spaces and the punctuation a title carries. A lower-case letter in the
/// title means the line is prose, and the run-in never fires.
fn is_title_character(character: char) -> bool {
    character.is_uppercase()
        || character.is_numeric()
        || character.is_whitespace()
        || matches!(character, ',' | '-' | '\'' | '/' | '(' | ')' | '&')
}

/// The run-in shape: a capitals title closed by `.` or `:`, then prose opening lower-case on the same line.
fn run_in(text: &str) -> Option<(String, String)> {
    let trimmed = text.trim_start();
    let (offset, terminator) = trimmed
        .char_indices()
        .find(|(_, character)| *character == '.' || *character == ':')?;

    let title = &trimmed[..offset];
    if title.trim().len() < MIN_TITLE || !title.chars().all(is_title_character) {
        return None;
    }

    let rest = trimmed[offset + terminator.len_utf8()..].trim_start();
    if rest.is_empty() {
        return None;
    }

    // **What follows is prose, and a sentence opens with a capital** — page 19 prints
    // `THE FIRST HYPOTHESIS. Indeed, physics stands…`, so a lower-case opening test read the page's own run-in as
    // nothing. The test is that the rest carries lower-case letters inside its first forty characters: a sentence
    // does, and a further capitals title or a caption line does not.
    let opening: String = rest.chars().take(40).collect();
    if !opening.chars().any(|character: char| character.is_lowercase()) {
        return None;
    }

    Some((title.trim().to_string(), rest.to_string()))
}

/// **The page's body size is its modal span size**, the reading `levels::body_size` takes on the chunk side.
fn body_size(lines: &[&LineFacts]) -> Option<f64> {
    let mut counts: Vec<(f64, usize)> = Vec::new();
    for line in lines {
        match counts.iter_mut().find(|(size, _)| (size - line.size).abs() < 0.5) {
            Some((_, count)) => *count += 1,
            None => counts.push((line.size, 1)),
        }
    }
    counts.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.partial_cmp(&right.0).unwrap_or(std::cmp::Ordering::Equal)));
    counts.first().map(|(size, _)| *size)
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let show = arguments
        .iter()
        .position(|argument| argument == "--show")
        .and_then(|position| arguments.get(position + 1))
        .and_then(|value| value.parse::<usize>().ok());
    let paths: Vec<PathBuf> = arguments
        .iter()
        .filter(|argument| *argument != "--show" && argument.parse::<usize>().is_err())
        .map(PathBuf::from)
        .collect();

    if paths.is_empty() {
        panic!("passing one or more PDFs: cargo run -p extract --example run_ins -- <pdf>… [--show 19]");
    }

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));

    for path in &paths {
        let document = pdfium
            .load_pdf_from_file(path, None)
            .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));
        let evidence = read::read(&document).unwrap_or_else(|cause| panic!("{} would not read: {cause}", path.display()));

        let mut run_ins = 0usize;
        let mut at_body_size = 0usize;
        let mut pages_with_one = 0usize;
        let mut samples: Vec<(usize, String, String, bool)> = Vec::new();

        for page in &evidence.lines {
            let carried: Vec<&LineFacts> = page.lines.iter().filter(|line| !line.text.trim().is_empty()).collect();
            if carried.is_empty() {
                continue;
            }

            if show.is_some_and(|wanted| page.page + 1 == wanted) {
                let body = body_size(&carried).unwrap_or(0.0);
                for line in &carried {
                    let kind = match run_in(line.text.trim()) {
                        Some((title, rest)) => format!("RUN-IN {title:?} -> {rest:?}"),
                        None => "plain".to_string(),
                    };
                    println!("  {:>6.1} pt  {}", line.size, kind);
                }
                println!("  page body size: {body:.1} pt");
                continue;
            }

            let body = body_size(&carried).unwrap_or(0.0);
            let found: Vec<(&&LineFacts, (String, String))> = carried
                .iter()
                .filter_map(|line| run_in(line.text.trim()).map(|shape| (line, shape)))
                .collect();
            if found.is_empty() {
                continue;
            }
            pages_with_one += 1;
            run_ins += found.len();
            at_body_size += found
                .iter()
                .filter(|(line, _)| (line.size - body).abs() < 0.5)
                .count();

            for (line, (title, rest)) in &found {
                samples.push((page.page + 1, title.clone(), rest.clone(), (line.size - body).abs() < 0.5));
            }
        }

        // **A line printed on many pages is furniture, not a title.** The running head carries the book's own
        // capitals and closes with a colon, so the page-side reading takes it for a run-in — measured on the
        // science book's pages 4, 5 and 7, where `SCIENCE OF EVERYDAY THINGS VOLUME 2` reads as a title over the
        // page's roman numeral.
        let mut seen: Vec<(String, usize)> = Vec::new();
        for (_, title, _, _) in &samples {
            match seen.iter_mut().find(|(known, _)| known == title) {
                Some((_, count)) => *count += 1,
                None => seen.push((title.clone(), 1)),
            }
        }
        let repeated: Vec<String> = seen
            .iter()
            .filter(|(_, count)| *count > REPEATED)
            .map(|(title, _)| title.clone())
            .collect();

        let kept: Vec<&(usize, String, String, bool)> = samples
            .iter()
            .filter(|(_, title, _, at_body)| *at_body && !repeated.contains(title))
            .collect();

        println!("{}", path.display());
        println!("  run-in shapes:        {run_ins}");
        println!("  pages holding one:    {pages_with_one}");
        println!("  at the body size:     {at_body_size}");
        println!("  repeated lines:       {}", repeated.len());
        println!("  run-in titles kept:   {}", kept.len());
        for (page, title, rest, _) in kept.iter().take(8) {
            println!("    p{page:<4} {title} -> {rest}");
        }
        if kept.len() > 8 {
            println!("    … {} more", kept.len() - 8);
        }
    }
}