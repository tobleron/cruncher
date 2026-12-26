//! Measure the heading rule over a real book — the body size, the ranks, and where every line lands
//! (task `00367`).
//!
//! Usage: `cargo run -p chunk --example levels -- <pdf> [first page] [last page]`
//!
//! **A claim about the finished edition is measured on a book, not asserted**, so the rule the hand cut was made
//! against is run over every page of the document and reported as a count, not as a table of one page.

use std::path::PathBuf;

use chunk::levels::{body_size, ladder, level, run_in, title_size, Line};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let source = PathBuf::from(arguments.first().cloned().expect("a PDF path"));
    let first: usize = arguments.get(1).map_or(1, |value| value.parse().expect("a page"));
    let last: usize = arguments.get(2).map_or(usize::MAX, |value| value.parse().expect("a page"));

    let pdfium = extract::engine::native::pdfium().unwrap_or_else(|cause| {
        eprintln!("the Pdfium library is not bound: {cause}");
        eprintln!("DATA_CRUNCHER_PDFIUM names it, and _python_scripts/setup.sh exports it when it finds one.");
        std::process::exit(2);
    });
    let document = pdfium
        .load_pdf_from_file(&source, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", source.display()));

    let evidence = extract::engine::read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    // **The page range is one chapter**, which is what the rule reads: a size printed on one page is the
    // chapter's own title and one printed on several is a section head, and only the chapter carries both. Measured
    // page by page, a chapter's own title ranked below its own section heads.
    let chapter: Vec<Vec<Line>> = evidence
        .lines
        .iter()
        .filter(|page| page.page < last && page.page + 1 >= first)
        .map(|page| {
            page.lines
                .iter()
                .map(|line| Line { size: line.size, chars: line.text.chars().count() })
                .collect()
        })
        .collect();

    let pages: Vec<&[Line]> = chapter.iter().map(Vec::as_slice).collect();
    let all: Vec<&Line> = chapter.iter().flat_map(|lines| lines.iter()).collect();

    let body = body_size(all.iter().copied());
    let above = ladder(&pages, body);
    let title = title_size(&pages);

    // **One page, every line** — a rule that mis-measures is read one page at a time.
    let detail = first == last;
    let mut headings = [0usize; 4];
    let mut run_ins = 0usize;
    let mut captions = 0usize;
    let mut pages = 0usize;

    for (index, lines) in chapter.iter().enumerate() {
        let page = evidence.lines.iter().filter(|page| page.page < last && page.page + 1 >= first).nth(index);
        let Some(page) = page else { continue };
        pages += 1;

        for line in lines {
            let depth = level(line.size, body, &above, title);
            if detail {
                let shown: String = page.lines[index].text.chars().take(48).collect();
                println!("  {:>5.1}  {:<9}  {}", line.size, depth.map_or_else(String::new, |level| format!("level {level}")), shown);
            }

            match depth {
                Some(1) => headings[0] += 1,
                Some(2) => headings[1] += 1,
                Some(3) => headings[2] += 1,
                Some(_) => headings[3] += 1,
                None => {
                    if run_in(line.size, body) {
                        run_ins += 1;
                    } else if line.size > 0.0 {
                        captions += 1;
                    }
                }
            }
        }
    }

    // **Per page, the sizes above the body** — the chapter reading is the only one that tells a title from a section
    // head, and a chapter that over-promotes is read page by page to find which page carries what.
    if !detail {
        for (index, lines) in chapter.iter().enumerate() {
            let printed: Vec<String> = lines
                .iter()
                .filter(|line| line.size > body + 0.005)
                .map(|line| format!("{:.1}", line.size))
                .collect();
            println!("  page {}: {}", index + first, if printed.is_empty() { "—".to_string() } else { printed.join(", ") });
        }
    }

    println!("pages measured: {pages}");
    println!("the chapter's body size: {body:.1}");
    println!("the chapter's repeating heading sizes: {}", fmt(&above));
    println!("level 1 (the chapter title): {}", headings[0]);
    println!("level 2: {}", headings[1]);
    println!("level 3: {}", headings[2]);
    println!("level 4 and deeper: {}", headings[3]);
    println!("lead-ins set below the body: {run_ins}");
    println!("lines below a lead-in, which belong to a figure: {captions}");
}

fn fmt(values: &[f64]) -> String {
    values
        .iter()
        .map(|value| format!("{value:.1}"))
        .collect::<Vec<_>>()
        .join(", ")
}