//! `--floor`: the hardware budget, and the models on disk against it (task `00281`).
//!
//! `00281` measured the floor in `/tmp/cruncher-00281/floor.py` and its verification's second half was
//! never delivered — *"the app states its floor, and says which leg it ran when the floor forced a
//! choice"* — because a grep over `crates/`, `ui/` and `scripts/` found `portable_tools/models/` in
//! tests and `docs/` and **nowhere in the product**. The five model directories were downloaded and
//! unreached. This is that wiring.
//!
//! **It takes no document and runs no leg.** The floor is a fact about the install, in the same
//! register as [`crate::availability`], so `--floor` sits beside `--estimate` and `--phases` and ahead
//! of the ingest branch. `DATA_CRUNCHER_VRAM_BUDGET` and `DATA_CRUNCHER_RESIDENT_BYTES` override the
//! measured figures; `DATA_CRUNCHER_MODELS` names another directory.
//!
//! The line the floor forces is printed at the end, and it is the finding rather than a footer: with
//! 192 656 416 bytes of headroom a leg whose model is larger than that runs **instead of** the resident
//! text model, not beside it — which is why `00274`'s phase schedule is forced by the hardware and not
//! merely convenient.

use phases::{gigabytes, Floor, SHAPES};

/// `--floor`: the budget, the inventory, and the leg the floor forces. Returns `0` — an install with no
/// models directory is a fresh clone and not a failure, and the report says so.
pub fn run() -> i32 {
    let floor = Floor::from_environment();

    println!("\n{}", "=".repeat(60));
    println!("Hardware floor");
    println!("{}", "=".repeat(60));
    for line in floor.report() {
        println!("{line}");
    }

    println!("\n  What the floor carries:");
    println!("    every phase with no model — extraction, structure, map.yaml, chunking, the search index");
    println!("    the recognition binary on the PATH, which holds no model of its own");
    println!("    the readers on disk under the headroom, listed above");
    println!("    the text model at reduced offload rather than -ngl 99");

    println!("\n  What it does not carry:");
    println!("    the text model plus any second model, when the headroom is under the smaller one");
    for (model, over) in floor.over() {
        println!("    {} — over by {} bytes ({:.2} GB)", model.name, over, gigabytes(over));
    }
    if floor.models.is_empty() {
        println!("    nothing: no models directory is on disk, so every model-held leg is a download");
    }

    // **The forced choice, named, per leg.** Each leg is asked for the model that serves *it*, because
    // "a model on disk fits" is one global fact — and reporting it per leg would claim the vision leg is
    // installed when `00281` step 3 measured that it is not.
    let held: Vec<phases::Shape> = SHAPES.iter().copied().filter(|shape| shape.loads_something()).collect();
    println!("\n  The leg the floor forces, per leg:");
    for shape in &held {
        match floor.serving(*shape) {
            Some(model) if floor.fits(model) => println!(
                "    {:<16} {} on disk, {} bytes, inside the headroom — resident in its own phase",
                shape.label(),
                model.name,
                model.bytes
            ),
            Some(model) => println!(
                "    {:<16} {} on disk, {} bytes, {} over the headroom — runs instead of the text model",
                shape.label(),
                model.name,
                model.bytes,
                model.bytes - floor.headroom().max(0) as u64
            ),
            // The text model *is* the budget, so "runs instead of the text model" would be a sentence
            // about itself — the absence is stated on its own line for that leg and not for the others.
            None if *shape == phases::Shape::Text => println!("    {:<16} {}", shape.label(), absence(shape)),
            None => println!(
                "    {:<16} {} — runs instead of the text model, not beside it",
                shape.label(),
                absence(shape)
            ),
        }
    }
    println!(
        "  {} legs hold something, and the endpoint has one slot, so the phases run one at a time (`00274`).",
        held.len()
    );
    0
}

/// Why a leg has no model on disk, which is three different facts and not one absence.
fn absence(shape: &phases::Shape) -> &'static str {
    match shape {
        phases::Shape::Text => "the resident model is the budget, so nothing runs beside it",
        phases::Shape::Ocr => "the recognition binary holds no model of its own (`00284` would give it one)",
        _ => "no model on disk, so the leg is a download and not a directory (`00281` step 3)",
    }
}