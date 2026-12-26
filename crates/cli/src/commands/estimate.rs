//! `--estimate FILE`: how long this book will take, before it runs (task `00261`).
//!
//! **The figure is `00274`'s own** — one walk, one pricer (`phases::walk`, then `phases::plan`) — so the two
//! commands cannot give two numbers for one book. Measured over a 70-page, 70-chapter scan before they were
//! unified: **21 138.81 s (5 h 52 m)** against **22 538.81 s (6 h 15 m)**, a **6.6 %** gap between two shipped
//! commands. The estimate module that used to price this is gone, because it was a second walk over the same
//! document and its figures had already drifted apart.
//!
//! The reading pass is a text pass with **no OCR**: the estimate needs the page's own facts, and running the
//! leg it is pricing would make the estimate cost what it estimates. So the number is of *this* machine's
//! run — a leg that is not installed is not priced, and the report says which legs exist.

use std::path::Path;

use extract::engine::document_with;
use extract::engine::map::facts;
use extract::engine::route::Availability;
use extract::Document;
use phases::{human, MEASURED, Plan};

use crate::availability;

pub fn run(source: &Path) -> i32 {
    if !source.exists() {
        println!("  ✗ File not found: {}", source.display());
        return 1;
    }

    let available = availability::from_environment();

    match document_with(source, Some(false)) {
        Ok(Document::Ok { extraction, .. }) => {
            // `00280` step 4 — the same mapping the phases walk and the chunker's map pass make,
            // reached through the helper rather than written a third time here.
            let pages = facts(&extraction.pages);
            // One chapter per outline entry; a book with no outline is one chapter, which is what the fallback
            // leg produces (`AGENTS.md` → *Chunking Strategy*).
            let chapters = u32::try_from(extraction.outline.len()).unwrap_or(0).max(1);

            let schedule = phases::plan(&pages, chapters, &available, &MEASURED);
            report(source, &schedule, &available);
            0
        }
        Ok(Document::Error { stage, error, .. }) => {
            println!("  ✗ {stage}: {error}");
            1
        }
        Err(error) => {
            println!("  ✗ {error}");
            1
        }
    }
}

/// The estimate, printed the way the jobs panel would show it (`00297`): the phases in order, the pages
/// each drains and the seconds each costs, then the legs this install does not have.
fn report(source: &Path, schedule: &Plan, available: &Availability) {
    println!("\n{}", "=".repeat(60));
    println!("Estimated run");
    println!("{}", "=".repeat(60));
    println!("  Document: {}", source.display());
    println!("  {}", schedule.describe());

    let classes: Vec<String> = schedule
        .by_class()
        .iter()
        .map(|(class, count)| format!("{class:?} × {count}"))
        .collect();
    println!("  Pages by class: {}", classes.join(", "));

    println!(
        "  Legs available: ocr={}, vision={}, structure={}",
        available.ocr, available.vision, available.structure
    );

    // One line per phase that runs, with the unit its price is counted in — a phase priced per chapter has
    // no pages, and showing it as `0 page(s)` would read as free rather than as per-chapter.
    for step in &schedule.steps {
        let (unit, count) = if step.pages.is_empty() {
            ("chapter(s)", schedule.chapters)
        } else {
            ("page(s)", u32::try_from(step.pages.len()).unwrap_or(0))
        };
        println!(
            "  {:<12} {:>5} {:<11} {:>12}",
            format!("{:?}", step.kind),
            count,
            unit,
            human(step.seconds)
        );
    }

    if !schedule.unrouted.is_empty() {
        println!(
            "  Unrouted:     {} page(s) — no installed reader takes them, so they are reported and not dropped",
            schedule.unrouted.len()
        );
    }
    if !available.vision {
        println!("  Note: no vision leg on this endpoint, so the figure and non-Latin pages are not priced —");
        println!("        `DATA_CRUNCHER_VISION=1` names one, and the estimate then includes them.");
    }
    println!("  Total:        {}", human(schedule.seconds));
}