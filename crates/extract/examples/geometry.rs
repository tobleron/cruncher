//! The printed folio and the paragraph fragments, page by page (task `00288`).
//!
//! The diagnostic beside `digest`: both derivations of `engine/folios.rs` and `engine/indents.rs`
//! printed over the pages, so the figures a chunk is built from can be read rather than inferred from
//! a test name.
//!
//! ```bash
//! cargo run -p extract --example geometry -- --pages 36-37
//! cargo run -p extract --example geometry -- --summary
//! cargo run -p extract --example geometry -- --edges --pages 36-38
//! ```

use std::path::{Path, PathBuf};

use extract::engine::{folios, indents, read};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let summary = arguments.iter().any(|argument| argument == "--summary");
    let edges = arguments.iter().any(|argument| argument == "--edges");
    let xlines = arguments.iter().any(|argument| argument == "--lines");

    let pdfium = extract::engine::native::pdfium()
        .unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let mut evidence = read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));
    folios::apply(&mut evidence.pages);
    indents::apply(&mut evidence.pages, &evidence.lines);

    if summary {
        summarise(&evidence);
        return;
    }

    if arguments.iter().any(|argument| argument == "--raw") {
        raw_over(&evidence, &range);
        return;
    }

    if arguments.iter().any(|argument| argument == "--indents") {
        indents_over(&evidence, &range);
        return;
    }

    if arguments.iter().any(|argument| argument == "--marks") {
        marks_over(&evidence, &range);
        return;
    }

    if edges {
        for page in &evidence.lines {
            let number = page.page as u32 + 1;
            if !range.contains(&number) {
                continue;
            }
            println!("== page {number} ==  lines {}", page.lines.len());

            if xlines {
                for line in &page.lines {
                    println!("  {:>8}  {:>6}  {}", line.x, line.size, line.text);
                }
                continue;
            }

            let mut edges: Vec<i64> = page.lines.iter().map(|line| (line.x * 2.0).round() as i64).collect();
            // Sorted before the tally, so equal edges are contiguous and one pass counts them.
            edges.sort_unstable();

            let mut tally: Vec<(i64, usize)> = Vec::new();
            for edge in &edges {
                match tally.last_mut() {
                    Some((seen, count)) if *seen == *edge => *count += 1,
                    _ => tally.push((*edge, 1)),
                }
            }

            for (edge, count) in tally.iter().rev().take(6) {
                println!("  {:>8}  {:>4} lines", *edge as f64 / 2.0, count);
            }
            println!("  distinct edges: {}", tally.len());
        }
        return;
    }

    for page in &evidence.pages {
        if !range.contains(&page.n) {
            continue;
        }
        println!("== page {} ==\n", page.n);
        println!("  folio:    {}", page.folio.as_deref().unwrap_or("(none)"));
        println!("  fragments: {}", page.indents.len());
        for fragment in &page.indents {
            println!("    | {fragment}");
        }
        println!("\n  text:");
        for (index, line) in page.text.lines().enumerate() {
            println!("  {:>3}  {line}", index + 1);
        }
    }
}

/// Every line the indent rule would mark, and **how far right of the page's own margin** it sits.
///
/// The measurement the bound rests on: a paragraph indent is a few points, a second column is hundreds,
/// and the two are told apart only by the distance.
/// Every line of the pages in range, with the three readings' verdicts beside it — which line each rule
/// takes is the only way to see where they part company.
/// The page's own text, line by line as `FPDFText_GetBoundedText` emits it (task `00320`) — the source
/// `crates/chunk` joins, so the line ends are what a join reads.
fn raw_over(evidence: &read::Evidence, range: &std::ops::RangeInclusive<u32>) {
    for page in &evidence.pages {
        let number = page.n;
        if !range.contains(&number) {
            continue;
        }
        println!("== page {number} ==");
        for (index, line) in page.text.split('\n').enumerate() {
            println!("  {:>4}  {:?}", index + 1, line);
        }
    }
}

fn marks_over(evidence: &read::Evidence, range: &std::ops::RangeInclusive<u32>) {
    for page in &evidence.lines {
        let number = page.page as u32 + 1;
        if !range.contains(&number) {
            continue;
        }

        let mut edges: Vec<i64> = page.lines.iter().map(|line| (line.x * 2.0).round() as i64).collect();
        edges.sort_unstable();
        let mut tally: Vec<(i64, usize)> = Vec::new();
        for edge in &edges {
            match tally.last_mut() {
                Some((seen, count)) if *seen == *edge => *count += 1,
                _ => tally.push((*edge, 1)),
            }
        }
        let margin = tally.into_iter().max_by_key(|(_, count)| *count).map(|(edge, _)| (edge as f64) / 2.0).unwrap_or(0.0);

        println!("== page {number} ==  page margin {margin}");
        for line in &page.lines {
            let column = column_margin(&page.lines, line.x);
            let page_offset = line.x - margin;
            let column_offset = line.x - column;

            println!(
                "  {:>8}  page {:>7} {:>4}  column {:>7} {:>4}  {}",
                line.x,
                page_offset,
                if page_offset > 1.0 { "T" } else { "." },
                column_offset,
                if (1.0..=40.0).contains(&column_offset) { "T" } else { "." },
                line.text
            );
        }
    }
}

/// The most common left edge among the lines printed within `COLUMN_RADIUS` of `target`.
fn column_margin(lines: &[extract::engine::structure::typography::LineFacts], target: f64) -> f64 {
    let mut edges: Vec<i64> = lines
        .iter()
        .filter(|line| (line.x - target).abs() <= 20.0)
        .map(|line| (line.x * 2.0).round() as i64)
        .collect();
    edges.sort_unstable();

    let mut tally: Vec<(i64, usize)> = Vec::new();
    for edge in &edges {
        match tally.last_mut() {
            Some((seen, count)) if *seen == *edge => *count += 1,
            _ => tally.push((*edge, 1)),
        }
    }

    tally.into_iter().max_by_key(|(_, count)| *count).map_or(target, |(edge, _)| (edge as f64) / 2.0)
}

fn indents_over(evidence: &read::Evidence, range: &std::ops::RangeInclusive<u32>) {
    let detail = *range.end() != u32::MAX;
    let mut offsets: std::collections::BTreeMap<i64, usize> = std::collections::BTreeMap::new();
    let mut marked: Vec<usize> = Vec::new();
    let mut bounded: Vec<usize> = Vec::new();
    let mut per_column: Vec<usize> = Vec::new();

    for page in &evidence.lines {
        let mut edges: Vec<i64> = page.lines.iter().map(|line| (line.x * 2.0).round() as i64).collect();
        edges.sort_unstable();

        let mut tally: Vec<(i64, usize)> = Vec::new();
        for edge in &edges {
            match tally.last_mut() {
                Some((seen, count)) if *seen == *edge => *count += 1,
                _ => tally.push((*edge, 1)),
            }
        }
        let Some((margin, _)) = tally.into_iter().max_by_key(|(_, count)| *count) else {
            continue;
        };
        let margin = (margin as f64) / 2.0;

        let columns: Vec<(f64, usize)> = Vec::new();
        let today = page.lines.iter().filter(|line| line.x - margin > 1.0).inspect(|line| {
            let offset = ((line.x - margin).round() as i64).max(0);
            *offsets.entry(offset).or_default() += 1;
        }).count();

        let bounded_count = page.lines.iter().filter(|line| (1.0..=40.0).contains(&(line.x - margin))).count();

        // **Per column**: a line's margin is the modal edge among the lines printed within
        // `COLUMN_RADIUS` of it, so a second column is measured against itself.
        let column_count = page
            .lines
            .iter()
            .filter(|line| (1.0..=40.0).contains(&(line.x - column_margin(&page.lines, line.x))))
            .count();
        let _ = columns;

        marked.push(today);
        bounded.push(bounded_count);
        per_column.push(column_count);

        if detail && range.contains(&(page.page as u32 + 1)) {
            println!("page {}: today {}  bounded {}  per column {}  columns {}", page.page as u32 + 1, today, bounded_count, column_count, columns.len());
        }
    }

    let report = |name: &str, counts: &Vec<usize>| {
        let mut sorted = counts.clone();
        sorted.sort_unstable();
        let total: usize = sorted.iter().sum();
        let empty = sorted.iter().filter(|count| **count == 0).count();

        println!(
            "{name:>12}: {:>6} lines over the book, median {} per page, p90 {}, max {}, pages marking none: {}",
            total,
            sorted[sorted.len() / 2],
            sorted[sorted.len() * 9 / 10],
            sorted[sorted.len() - 1],
            empty
        );
    };

    println!("pages: {}", marked.len());
    report("today", &marked);
    report("bounded", &bounded);
    report("per column", &per_column);

    let total: usize = offsets.values().sum();
    println!("marked lines over the book: {total}");

    let mut buckets: Vec<usize> = vec![0; 20];
    for (offset, count) in &offsets {
        let bucket = ((*offset as usize) / 20).min(19);
        buckets[bucket] += *count;
    }
    for (index, count) in buckets.iter().enumerate() {
        println!("  {:>3}-{:>3} pt  {:>6} lines", index * 20, index * 20 + 19, count);
    }
}

fn summarise(evidence: &read::Evidence) {
    let with_folio = evidence.pages.iter().filter(|page| page.folio.is_some()).count();
    let romans = evidence
        .pages
        .iter()
        .filter_map(|page| page.folio.as_deref())
        .filter(|folio| !folio.chars().all(|character| character.is_ascii_digit()))
        .count();
    let recovered = evidence
        .pages
        .iter()
        .filter(|page| page.folio.is_none())
        .filter(|page| folios::opening(&page.text).is_some())
        .count();
    let fragments: usize = evidence.pages.iter().map(|page| page.indents.len()).sum();

    println!("pages:            {}", evidence.pages.len());
    println!("with a folio:     {with_folio}");
    println!("  of which roman: {romans}");
    println!("recovered by the opening line: {recovered}");
    println!("total:            {}", with_folio + recovered);
    println!("paragraph fragments across the book: {fragments}");
}

/// `--pages 36-37`, one number, or the whole book.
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