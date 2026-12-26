//! `--phases FILE`: the phase schedule for this book, before it runs (task `00274`).
//!
//! `--estimate` answers *how long*; this answers *what runs, in what order, holding what*. It reads the
//! document's pages with **no OCR** — the same reading pass `--estimate` uses — classifies them with the routing
//! the run uses (`extract::engine::route`), and hands them to [`phases::plan`], which groups every page that
//! needs one leg into a single pass so no model is loaded twice for one book.
//!
//! The reader's framing, 2026-12-15:
//!
//! > *"with limited VRAM resources not all types of models can load together, so an image upscaling model may be
//! > loaded at a different time for a specific purpose."*
//!
//! So the report names the **resident shapes** rather than models: `route` names readers, `phases` names the
//! capability each reader needs, and the schedule is made of those.

use std::path::Path;

use extract::engine::document_with;
use extract::engine::map::facts;
use extract::engine::route::Availability;
use extract::Document;
use phases::{human, Kind, MEASURED, Plan, Shape};

use crate::availability;

pub fn run(source: &Path) -> i32 {
    if !source.exists() {
        println!("  ✗ File not found: {}", source.display());
        return 1;
    }

    // The same probe `--estimate` runs (`crate::availability`), so the two commands cannot disagree about
    // which legs this install has.
    let available = availability::from_environment();

    match document_with(source, Some(false)) {
        Ok(Document::Ok { extraction, .. }) => {
            // `00280` step 4 — the same mapping `--estimate` and the chunker's map pass make, reached
            // through the helper rather than written a fourth time here.
            let pages = facts(&extraction.pages);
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

/// The schedule, printed the way the jobs panel would show it (`00297`): the phases in order, the pages each
/// drains, the resident shape each holds, and the ones this book does not run.
fn report(source: &Path, schedule: &Plan, available: &Availability) {
    println!("\n{}", "=".repeat(60));
    println!("Phase schedule");
    println!("{}", "=".repeat(60));
    println!("  Document: {}", source.display());
    println!("  {}", schedule.describe());

    println!("\n  Phases, in the order they run:");
    for step in &schedule.steps {
        let phase = phases::phase_of(step.kind).expect("the plan only schedules declared phases");
        println!(
            "    {:<10} {:<18} {:>5} page(s)  {:>12}   {}",
            format!("{:?}", step.kind),
            step.shape.label(),
            step.pages.len(),
            human(step.seconds),
            phase.writes.iter().map(|artefact| artefact.path).collect::<Vec<_>>().join(", "),
        );
    }

    println!("\n  Models loaded, once each: {}", load_order(schedule));
    println!("  Phases this book does not run: {}", skipped(schedule));

    let classes: Vec<String> = schedule
        .by_class()
        .iter()
        .map(|(class, count)| format!("{class:?} × {count}"))
        .collect();
    println!("  Pages by class: {}", classes.join(", "));

    if !schedule.unrouted.is_empty() {
        println!(
            "  Unrouted pages: {} — no installed reader takes them, so they are reported and not dropped",
            schedule.unrouted.len(),
        );
    }
    if !available.vision {
        println!("  Note: no vision leg on this endpoint, so `DATA_CRUNCHER_VISION=1` would add one phase —");
        println!("        the read-back and the verification, which are the two the hard pages need (`00255`).");
    }
    println!("  Total: {}", human(schedule.seconds));
}

/// The resident shapes, in the order they are first needed, with no duplicate — the checkable form of
/// *"no model loaded twice"* (`00274`'s verification).
fn load_order(schedule: &Plan) -> String {
    let shapes: Vec<Shape> = schedule.load_order();
    if shapes.is_empty() {
        return String::from("none — the reading is arithmetic");
    }
    shapes
        .iter()
        .map(Shape::label)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The phases a book does not run, which is the reader's own point: a clean book does not load the models,
/// it does not run their phases.
fn skipped(schedule: &Plan) -> String {
    let kinds: Vec<Kind> = schedule.skipped.clone();
    if kinds.is_empty() {
        return String::from("none");
    }
    kinds.iter().map(|kind| format!("{kind:?}")).collect::<Vec<_>>().join(", ")
}