//! What the page's own lines and the layout model's furniture regions say about one page (task `00322`).
//!
//! The diagnostic beside `crates/extract`'s `geometry` and `layout`: those two print what the page is made
//! of, this one prints what `crates/chunk` does with it — the page's own lines, which of them the model's
//! furniture regions carry, and what survives. The comparison is the measurement the furniture drop is
//! built on, because the drop is equality against the bounded text of a box and a box's text is not
//! necessarily the page's own line for line.
//!
//! ```bash
//! cargo run -p chunk --example furniture -- --pages 8-9
//! ```

use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use chunk::{design, prose, regions, seam};
use extract::engine::native;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);

    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    // **The whole book is read, and the range only decides what is printed** (task `00322`). `for_paged`
    // builds `Furniture::from_book` over **every** page (`chunk.rs:131`), and the count route is a book-wide
    // arithmetic: a line printed on more than `FURNITURE_PAGES` is furniture. Filtering first made this
    // diagnostic disagree with the route it measures — `CONCEPT` on page 9 survived here and was taken as
    // furniture by the run — so a line can be traced only against the same set the route compares against.
    let mut evidence = extract::engine::read::read(&document)
        .unwrap_or_else(|cause| panic!("the read failed: {cause}"));

    // **The derivations the route runs, run here too** (task `00322`, round 13). `derive_pages`
    // (`crates/extract/src/engine/mod.rs`) runs `folios`, `indents` and `columns` over the read's own
    // evidence, and this example read only `layout` — so it printed `0 columns` on pages 9, 41, 78 and 79
    // while the run's `Evidence` carried two or more, and the diagnostic reported a fact the route never
    // had. The order is the route's: the layout leg first, then the derivations.
    extract::engine::layout::apply(&document, &mut evidence.pages)
        .unwrap_or_else(|cause| panic!("the layout leg failed: {cause}"));

    extract::engine::folios::apply(&mut evidence.pages);
    extract::engine::indents::apply(&mut evidence.pages, &evidence.lines);
    extract::engine::columns::apply(&mut evidence.pages, &evidence.lines);

    let pages = evidence.pages;

    let furniture = prose::Furniture::from_book(
        &pages.iter().map(|page| page.text.as_str()).collect::<Vec<_>>(),
        &{pages.iter().map(|page| page.regions.iter().filter(|region| region.label.as_str() == "doc_title").map(|region| region.text.clone()).collect::<Vec<_>>()).collect::<Vec<_>>()}
    );

    // **Every label the model gives a region, counted over the whole book** (task `00339`, `--labels`). The label
    // sets in `regions.rs` are written against the labels this model produces, and the question a round keeps
    // asking is whether a line the pipeline reads as a note, a heading or a caption arrives under a label the
    // set carries — so the census is printed rather than assumed.
    if std::env::args().any(|argument| argument == "--labels") {
        let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();

        for region in pages.iter().flat_map(|page| page.regions.iter()) {
            *counts.entry(region.label.as_str()).or_insert(0) += 1;
        }

        println!(
            "== the model gives {} region(s) over {} page(s), under {} label(s)",
            counts.values().sum::<usize>(),
            pages.len(),
            counts.len()
        );

        for (label, count) in counts {
            println!("  {label}: {count}");
        }
    }

    // **The plates and their fingerprints** (task `00339`, round 21). The design rule reads the fingerprint the
    // plate carries, so the set the rule sees is printed rather than assumed — the standalone measurement over
    // the written PNGs takes **55** of **147** as the page's design and the pipeline took **82**, and the two
    // cannot be reconciled without the numbers beside each other.
    if std::env::args().any(|argument| argument == "--fingerprints") {
        use extract::engine::plates::{Catalog, FINGERPRINT_SIDE};

        let catalog = Catalog::open(&path).expect("the book could not be opened");

        for plate in catalog.plates().iter().filter(|plate| plate.travels()) {
            let fingerprint = format!("{:016x}{:016x}{:016x}{:016x}", plate.fingerprint[0], plate.fingerprint[1], plate.fingerprint[2], plate.fingerprint[3]);

            println!("  {} — page {} object {} — {}×{} — {fingerprint} — {}", plate.name(), plate.page, plate.index, plate.width, plate.height, plate.kind.name());
        }

        let designs = design::Designs::over(catalog.plates());
        let taken = catalog.plates().iter().filter(|plate| plate.travels() && designs.is(plate)).count();

        println!(
            "== {} traveling plate(s) over {} plate(s), grid {}, {} taken as the page's design",
            catalog.plates().iter().filter(|plate| plate.travels()).count(),
            catalog.plates().len(),
            FINGERPRINT_SIDE,
            taken
        );
    }

    // **Every picture region, with its own box** (task `00339`, the reader, 2026-12-18: *"is that the best
    // rule?"* — about the page's design being kept out of the edition). The picture leg names a figure by page
    // and object, so a picture can be matched back to the region the model read it from, and the question is
    // whether the model gives a page's ornament a label of its own or the same `image` it gives a photograph.
    if std::env::args().any(|argument| argument == "--images") {
        let mut labels: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();

        for page in pages.iter() {
            for region in page.regions.iter().filter(|region| region.label.as_str().contains("image")) {
                *labels.entry(region.label.as_str()).or_insert(0) += 1;
                println!(
                    "  page {} — {} — x {:.1}-{:.1}, y {:.1}-{:.1}, score {:.2}, {:?}{}",
                    page.n,
                    region.label,
                    region.x,
                    region.right,
                    region.y,
                    region.bottom,
                    region.score,
                    region.text.trim().chars().take(40).collect::<String>(),
                    if region.text.trim().is_empty() { "" } else { "  carries text" }
                );
            }
        }

        for (label, count) in labels {
            println!("== {label}: {count}");
        }
    }

    // **The page's own numbers, printed** (task `00339`, the reader, 2026-12-18: *"page number leaks"*).
    // `FURNITURE_LABELS` already carries `footer` and `number`, and the rule that reads them takes a line only
    // when **every** word of it is a furniture word — so a folio printed beside body text is not taken. The
    // census is printed rather than assumed: one number per page under `number`, and what `footer` carries
    // beside it.
    if std::env::args().any(|argument| argument == "--folios") {
        let mut numbers = 0usize;
        let mut footers = 0usize;

        for page in pages.iter() {
            for region in page.regions.iter() {
                match region.label.as_str() {
                    "number" => {
                        numbers += 1;
                        println!("  page {}: number  {:?}", page.n, region.text.trim());
                    }
                    "footer" => {
                        footers += 1;
                        println!("  page {}: footer  {:?}", page.n, region.text.trim());
                    }
                    _ => {}
                }
            }
        }

        println!("== {} number and {} footer region(s) over {} pages", numbers, footers, pages.len());
    }

    // **The repetition set, measured** (task `00336`, leg D): how many patterns the book carries at the head's
    // bar, and how many of the page's own `doc_title` regions they reach. `--heads` prints them.
    if std::env::args().any(|argument| argument == "--heads") {
        let matchers: Vec<regex::Regex> = furniture
            .repeated
            .iter()
            .filter_map(|pattern| regex::Regex::new(&format!("(?i){}", pattern.as_str())).ok())
            .collect();
        println!(
            "== the book carries {} repeated pattern(s), {} of them case-folded, and {} counted column head(s)",
            furniture.repeated.len(),
            matchers.len(),
            furniture.heads.len()
        );
        for page in pages.iter() {
            for region in page.regions.iter().filter(|region| region.label.as_str() == "doc_title") {
                let title = region.text.split_whitespace().collect::<Vec<_>>().join(" ");
                println!(
                    "  page {} — {:?}  pattern: {}  counted head: {}",
                    page.n,
                    title.chars().take(40).collect::<String>(),
                    matchers.iter().any(|matcher| matcher.is_match(&title)),
                    furniture.heads.contains(&title.to_lowercase())
                );
            }
        }
    }

    // The accumulators for the two diagnostics below, and locals so nothing references a mutable static.
    let mut terms: Vec<String> = Vec::new();
    let mut edge_pages = 0usize;
    let mut front_fragments = 0usize;
    let mut body_fragments = 0usize;

    // **The indented and centred lines, measured before written** (task `00336`, leg E step 4). `0` indented
    // lines reach a chunk today. `--indents` counts, per page, how many of the page's own lines sit in from the
    // margin or are centred on it — which is the fact a layout block would have to be built on, and the reason
    // `PageText.indents` is a reading rather than a shape.
    if std::env::args().any(|argument| argument == "--indents") {
        let mut pages_with = 0usize;
        let mut set_in = 0usize;
        let mut centred = 0usize;
        let mut fragments = 0usize;

        for page in pages.iter() {
            let page_text = extract::PageText { baseline_columns: false,
                n: page.n,
                text: page.text.clone(),
                ocr: page.ocr,
                images: page.images,
                folio: page.folio.clone(),
                indents: page.indents.clone(),
                columns: page.columns.clone(),
                regions: page.regions.clone(),
                edges: page.edges.clone(),
                spans: Vec::new(),
            };
            fragments += page_text.indents.len();
            if page.n <= 8 { front_fragments += page_text.indents.len() } else { body_fragments += page_text.indents.len() }
            edge_pages += usize::from(!page_text.edges.is_empty());
            if !page_text.indents.is_empty() {
                pages_with += 1;
            }

            // **A line is set in when its left edge is right of the page's own modal edge**, and centred when
            // the space it leaves on the left is within a point of the space it leaves on the right.
            let edges: Vec<f64> = page_text.edges.clone();
            if edges.is_empty() {
                continue;
            }
            let mut tally: Vec<(f64, usize)> = Vec::new();
            for edge in &edges {
                match tally.iter_mut().find(|(seen, _)| (*seen - edge).abs() < 1.0) {
                    Some((_, count)) => *count += 1,
                    None => tally.push((*edge, 1)),
                }
            }
            tally.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
            let margin = tally.first().map_or(0.0, |(edge, _)| *edge);
            set_in += edges.iter().filter(|edge| **edge > margin + 1.0).count();

            let lines: Vec<&str> = page_text.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
            let width = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
            centred += lines
                .iter()
                .filter(|line| {
                    let length = line.chars().count();
                    length > 4 && length < width && line.chars().all(|c| !c.is_alphanumeric())
                })
                .count();
        }

        println!("== the page's own indentation, over {} pages", pages.len());
        println!("  pages carrying indents:   {} of {}", pages_with, pages.len());
        println!("  pages carrying edges:     {} of {}", edge_pages, pages.len());
        println!("  indent fragments:         {}  — {} on the front matter (pages 1-8), {} in the body", fragments, front_fragments, body_fragments);
        println!("  lines set in from the margin: {}", set_in);
        println!("  lines set apart by punctuation alone: {}", centred);
        for page in pages.iter().filter(|page| page.n > 20 && !page.indents.is_empty()).take(4) {
            println!("  == page {} — {} indents", page.n, page.indents.len());
            for fragment in page.indents.iter().take(4) {
                println!("     {:?}  ({} characters)", fragment.chars().take(50).collect::<String>(), fragment.chars().count());
            }
        }
    }

    // **The table regions, measured before written** (task `00336`, leg E step 3). `table` is in no label set
    // today, so the plan's figure is **0** of **7** boxes reaching a chunk. `--tables` prints every one with the
    // page's own lines inside its box, which is what the cell recovery would have to work from.
    if std::env::args().any(|argument| argument == "--tables") {
        let mut boxes = 0usize;
        for page in pages.iter() {
            let lines: Vec<&str> = page.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
            for region in page.regions.iter().filter(|region| region.label.as_str() == "table") {
                boxes += 1;
                let inside: Vec<&str> = lines
                    .iter()
                    .copied()
                    .filter(|line| {
                        let opening: String = line.chars().take(12).collect();
                        region.text.contains(&opening)
                    })
                    .collect();
                println!(
                    "== page {} — a table box at x {:.1}-{:.1}, y {:.1}-{:.1}, score {:.2}, carrying {} lines",
                    page.n,
                    region.x,
                    region.right,
                    region.y,
                    region.bottom,
                    region.score,
                    inside.len()
                );
                for line in inside.iter().take(10) {
                    println!("     {:?}", line.chars().take(70).collect::<String>());
                }
                println!("     box text: {:?}", region.text.chars().take(90).collect::<String>());

                // **How many of the box's lines open a term**, and how many carry a second column — the two
                // facts that decide whether the box is a grid at all. A grid needs two cells on a line.
                let pairs = inside.iter().filter(|line| opens_a_term(line)).count();
                let divided = inside
                    .iter()
                    .filter(|line| {
                        line.split_whitespace().count() >= 2
                            && line.chars().any(|character| character.is_whitespace())
                            && line.matches(' ').count() >= 2
                    })
                    .count();
                println!("     {} of the {} lines open a term, {} carry more than one column", pairs, inside.len(), divided);
                for line in inside.iter().filter(|line| opens_a_term(line)) {
                    let term = line.split_once(':').map_or("", |(head, _)| head).trim();
                    terms.push(term.to_string());
                }
            }
        }
        println!("== {} table box(es) over {} pages, carrying {} term(s)", boxes, pages.len(), terms.len());
        for term in &terms {
            println!("  term: {:?}", term);
        }
    }

    // **The bar, measured** (task `00336`, leg D): the plan's rule is *"a `doc_title` that repeats across
    // pages is furniture; a `doc_title` that does not is a level-1 heading"*, and that rule only decides a
    // heading depth if it does not promote the running heads the label set was narrowed to avoid. So every
    // column head is counted by how many pages carry it, and the counts are printed most frequent first.
    if std::env::args().any(|argument| argument == "--head-counts") {
        let mut counts: Vec<(String, usize, Vec<u32>)> = Vec::new();
        for page in pages.iter() {
            for region in page.regions.iter().filter(|region| region.label.as_str() == "doc_title") {
                let title = region.text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
                match counts.iter_mut().find(|(seen, ..)| *seen == title) {
                    Some((_, seen, on)) => {
                        *seen += 1;
                        on.push(page.n);
                    }
                    None => counts.push((title, 1, vec![page.n])),
                }
            }
        }
        counts.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));

        let at = |bar: usize| counts.iter().filter(|(_, pages, _)| *pages >= bar).count();
        println!("== {} distinct column-head text(s) over {} pages", counts.len(), pages.len());
        for bar in [2, 3, 4, 5, 8, 13] {
            println!("  at the bar of {} pages: {} head(s)", bar, at(bar));
        }
        for (title, pages, on) in counts.iter().take(20) {
            let shown: Vec<u32> = on.iter().copied().take(12).collect();
            println!("  {:>3} pages — {:?} on {:?}", pages, title.chars().take(38).collect::<String>(), shown);
        }
    }

    for page in pages.iter().filter(|page| range.contains(&page.n)) {
        let lines: Vec<&str> = page.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        // The wire shape the chunk leg reads, so the example compares what `crates/chunk` sees rather
        // than the read's own evidence type.
        let page_text = extract::PageText { baseline_columns: false,
            n: page.n,
            text: page.text.clone(),
            ocr: page.ocr,
            images: page.images,
            folio: page.folio.clone(),
            indents: page.indents.clone(),
            columns: page.columns.clone(),
            regions: page.regions.clone(),
            edges: page.edges.clone(), spans: Vec::new(),
        };

        // **The two routes, measured apart** — the count route first and then the positions, which is the
        // order the route runs them in, and the position route over the page's own lines, which is what the
        // rule itself takes.
        let by_count = prose::kept_lines(&lines, &furniture.without_titles(&regions::titles(&page_text, &furniture)));
        let kept = regions::without(&page_text, &by_count.iter().map(String::as_str).collect::<Vec<_>>());
        let by_position = regions::without(&page_text, &lines);
        let taken = lines.len() - kept.len();

        println!(
            "== page {} — {} lines, {} columns, {} taken by the route, {} by the positions alone",
            page.n,
            lines.len(),
            page.columns.len(),
            taken,
            lines.len() - by_position.len()
        );

        // The set the rule compares against, so a line that goes can be traced to the box that carried it.
        for label in regions::furniture(&page_text) {
            println!("  furniture: {}", label.chars().take(60).collect::<String>());
        }

        for line in &lines {
            let mark = if kept.contains(line) { "" } else { "   taken" };
            println!("    {}{}", line.chars().take(64).collect::<String>(), mark);
        }

        println!("  {} by count, {} kept", by_count.len(), kept.len());

        // **The route's own blocks**, over the same page and the same furniture, with the regions present and
        // with them taken off — the two readings side by side, because a chunk's head is built here and not in
        // `regions`.
        let page_text = page_text.clone();
        println!("  with regions:");
        for block in chunk::chunk::blocks_of(&page_text, &furniture, &seam::Words::from(&[page_text.text.as_str()]), &chunk::roots::Roots::from(&[page_text.text.as_str()]), chunk::syntax::Form::Markdown, &chunk::chunk::Ladder::of(&[&page_text])) {
            println!("    {}", block.chars().take(70).collect::<String>());
        }

        let bare = extract::PageText { baseline_columns: false, regions: Vec::new(), edges: Vec::new(), spans: Vec::new(), ..page_text };
        println!("  without:");
        for block in chunk::chunk::blocks_of(&bare, &furniture, &seam::Words::from(&[bare.text.as_str()]), &chunk::roots::Roots::from(&[bare.text.as_str()]), chunk::syntax::Form::Markdown, &chunk::chunk::Ladder::of(&[&bare])) {
            println!("    {}", block.chars().take(70).collect::<String>());
        }
    }
}

fn range_of(arguments: &[String]) -> RangeInclusive<u32> {
    let position = arguments.iter().position(|argument| argument == "--pages");
    let Some(value) = position.and_then(|index| arguments.get(index + 1)) else {
        return 1..=u32::MAX;
    };

    let mut parts = value.split('-');
    let from: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(1);
    let to: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(from);

    from..=to
}

fn book_of(arguments: &[String]) -> String {
    arguments
        .iter()
        .position(|argument| argument == "--book")
        .and_then(|index| arguments.get(index + 1))
        .map(String::as_str)
        .unwrap_or("Science of Everyday Things - Volume 2 - Real-Life Physics.pdf")
        .to_string()
}

/// Whether a line opens a glossary term — capitals, then a colon, then the definition.
fn opens_a_term(line: &str) -> bool {
    match line.split_once(':') {
        Some((term, _)) => {
            let letters = term.chars().filter(|character: &char| character.is_uppercase()).count();
            !term.is_empty() && letters * 2 > term.chars().count()
        }
        None => false,
    }
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}