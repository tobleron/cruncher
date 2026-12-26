//! What the page's characters are **set in**, and how far that reaches the chunk leg (task `00336`, leg E).
//!
//! Leg A put the runs on the wire (`PageText.spans`, version 4) and nothing downstream reads them, so the first
//! question of leg E is not how the marks are written but **whether the runs line up with the page's own
//! lines**. `crates/chunk` assembles from `page.text`, and `crates/chunk/src/chunk.rs:339-350` records that
//! reading the span lines for assembly took `paragraph-ends-on-a-word` **72 → 165** — so the style has to arrive
//! *beside* the line, aligned to it, or it arrives on nothing.
//!
//! ```bash
//! cargo run -p chunk --example style -- --pages 9-22
//! ```
//!
//! Three numbers decide the leg: how many pages carry runs at all, how many of a page's span lines land on one
//! of its text lines, and how many runs carry a mark the writer could use.

use std::ops::RangeInclusive;
use std::path::PathBuf;

use extract::engine::native;
use extract::engine::style::Raised;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let mut evidence = extract::engine::read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));
    extract::engine::layout::apply(&document, &mut evidence.pages)
        .unwrap_or_else(|cause| panic!("the layout leg failed: {cause}"));
    extract::engine::folios::apply(&mut evidence.pages);
    extract::engine::indents::apply(&mut evidence.pages, &evidence.lines);
    extract::engine::columns::apply(&mut evidence.pages, &evidence.lines);

    // **The runs of one line, as they arrive** (task `00336`, leg E). `--find <text>` prints every run of every
    // span line whose characters open on a text line carrying that text, with the size the writer compares
    // against — which is how the display-type false mark was traced rather than reasoned about.
    let find = arguments.iter().position(|argument| argument == "--find")
        .and_then(|index| arguments.get(index + 1).cloned());

    // The histograms are locals: ratios one per 0.05 of the line's largest run, and lengths in the buckets
    // 0-2, 3-5, 6-10, 11-20, 21-50 and over characters.
    let mut ratios = [0usize; 21];
    let mut lengths = [0usize; 6];
    let mut raised_lengths = [0usize; 6];

    let mut total = Totals::default();
    for page in evidence.pages.iter() {
        let lines: Vec<&str> = page.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let spans: &[Vec<extract::engine::style::Span>] = &page.spans;

        total.pages += 1;
        total.pages_with_runs += usize::from(!spans.is_empty());
        total.text_lines += lines.len();
        total.span_lines += spans.len();

        for run_line in spans {
            let first = run_line.first().map(|run| run.text.as_str()).unwrap_or("");
            let trimmed = first.trim();
            total.runs += run_line.len();

            for run in run_line {
                total.bold += usize::from(run.bold);
                total.italic += usize::from(run.italic);
                match run.raised {
                    Raised::Above => total.above += 1,
                    Raised::Below => total.below += 1,
                    Raised::Normal => {}
                }
            }

            // **The alignment, measured and not assumed**: a run line whose first run's characters open a text
            // line of the same page. The page's own lines are the ones the assembly reads.
            if lines.iter().any(|line| line.starts_with(&trimmed.chars().take(12).collect::<String>())) {
                total.aligned += 1;
            }
        }

        // **The ratio of every raised run to its line's largest run, bucketed** (task `00336`, leg E). The
        // false marks were traced to a running head at 2.00 pt against a line whose largest run is 24.00, so
        // the question the writer has to answer is what separates an exponent from another block of type on the
        // same printed line — and that is a distribution, not a constant guessed from one page.
        if std::env::args().any(|argument| argument == "--ratios") {
            let placed = chunk::spans::aligned(&lines, &page.spans);
            for runs in placed.iter() {
                let biggest = runs.iter().map(|run| run.size).fold(0.0f64, f64::max);
                if biggest <= 0.0 {
                    continue;
                }
                for run in runs.iter() {
                    if run.raised == Raised::Normal {
                        continue;
                    }
                    let ratio = run.size / biggest;
                    let bucket = (ratio * 20.0).floor() as usize;
                    ratios[bucket.min(20)] += 1;
                }
            }
        }

        // **The length of every run the writer would mark** (task `00336`, leg E). One false mark survived the
        // size band — a whole sentence arriving as `^sec2—it is easy to obtain her mass…^` — so the question is
        // what separates a script from another block of type at a size inside the band.
        if std::env::args().any(|argument| argument == "--lengths") {
            let placed = chunk::spans::aligned(&lines, &page.spans);
            for runs in placed.iter() {
                // **The two kinds apart**, because an italic run legitimately holds a phrase and a script does
                // not — one ceiling over both would either cut `syadvada` down or admit the sentence.
                for run in chunk::spans::marked_runs(runs) {
                    let characters = run.text.trim().chars().count();
                    let bucket = match characters {
                        0..=2 => 0,
                        3..=5 => 1,
                        6..=10 => 2,
                        11..=20 => 3,
                        21..=50 => 4,
                        _ => 5,
                    };
                    let raised = run.raised != Raised::Normal;
                    lengths[bucket] += 1;
                    if raised {
                        raised_lengths[bucket] += 1;
                    }
                }
            }
        }

        if let Some(wanted) = find.as_deref() {
            for line in lines.iter() {
                if !line.contains(wanted) {
                    continue;
                }
                println!("== page {} — {:?}", page.n, line.chars().take(60).collect::<String>());
                let placed = chunk::spans::aligned(&lines, &page.spans);
                let index = lines.iter().position(|candidate| *candidate == *line).unwrap_or(0);
                let biggest = placed[index].iter().map(|run| run.size).fold(0.0f64, f64::max);
                println!("   largest run on the line: {:.2}", biggest);
                for run in placed[index].iter() {
                    println!(
                        "   {:?} size {:.2} {} {}  {:?}",
                        run.raised,
                        run.size,
                        run.bold,
                        run.italic,
                        run.text.chars().take(24).collect::<String>()
                    );
                }
            }
        }

        if range.contains(&page.n) {
            println!(
                "== page {} — {} text lines, {} span lines, {} runs, {} aligned",
                page.n,
                lines.len(),
                spans.len(),
                spans.iter().map(Vec::len).sum::<usize>(),
                lines
                    .iter()
                    .filter(|line| {
                        spans.iter().any(|run_line| {
                            run_line.first().is_some_and(|run| line.starts_with(run.text.trim()))
                        })
                    })
                    .count()
            );
            for run_line in spans.iter().take(6) {
                for run in run_line {
                    if run.raised != Raised::Normal || run.bold || run.italic {
                        println!(
                            "   {:?} size {:.2}  {:?}  {:?}",
                            run.raised,
                            run.size,
                            (run.bold, run.italic),
                            run.text.chars().take(20).collect::<String>()
                        );
                    }
                }
            }
        }
    }

    println!();
    println!("== the marked runs by how many characters they hold");
    let labels = ["0-2", "3-5", "6-10", "11-20", "21-50", "over 50"];
    for (bucket, count) in lengths.iter().enumerate() {
        if *count > 0 {
            println!("  {:>7}: {:>5} marked, {:>5} of them raised", labels[bucket], count, raised_lengths[bucket]);
        }
    }
    println!("== the raised runs by their size against the line's largest");
    for (bucket, count) in ratios.iter().enumerate() {
        if *count > 0 {
            println!("  {:.2}-{:.2}: {}", bucket as f64 / 20.0, (bucket + 1) as f64 / 20.0, count);
        }
    }
    println!("== the whole book ({} pages)", total.pages);
    println!("  pages carrying runs:      {} of {}", total.pages_with_runs, total.pages);
    println!("  text lines:               {}", total.text_lines);
    println!("  span lines:               {}", total.span_lines);
    println!("  runs:                     {}", total.runs);
    println!("  run lines aligned to one: {}", total.aligned);
    println!("  bold runs:                {}", total.bold);
    println!("  italic runs:              {}", total.italic);
    println!("  raised above:             {}", total.above);
    println!("  raised below:             {}", total.below);
}

#[derive(Default)]
struct Totals {
    pages: usize,
    pages_with_runs: usize,
    text_lines: usize,
    span_lines: usize,
    runs: usize,
    aligned: usize,
    bold: usize,
    italic: usize,
    above: usize,
    below: usize,
}

fn range_of(arguments: &[String]) -> RangeInclusive<u32> {
    let flag = arguments.iter().position(|argument| argument == "--pages");
    match flag.and_then(|index| arguments.get(index + 1)) {
        Some(spec) => {
            let halves: Vec<&str> = spec.split('-').collect();
            let from: u32 = halves.first().and_then(|half| half.parse().ok()).unwrap_or(1);
            let to: u32 = halves.get(1).and_then(|half| half.parse().ok()).unwrap_or(from);
            from..=to
        }
        None => 0..=0,
    }
}

fn book_of(arguments: &[String]) -> String {
    let flag = arguments.iter().position(|argument| argument == "--book");
    flag.and_then(|index| arguments.get(index + 1))
        .cloned()
        .unwrap_or_else(|| "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf".to_string())
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}



