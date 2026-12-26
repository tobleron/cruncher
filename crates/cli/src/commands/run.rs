//! `--run FILE`: the phases, run — the seconds each took and the artefacts it left (`00274`, step 5).
//!
//! `--phases` prices a book; this drives it. The difference is the one `00274`'s verification asks for: a
//! phase that **ran** has measured seconds, a phase that **did not run** has none, and the reason it did not
//! is the answer rather than an error — a book with no vision endpoint and no structure model runs fewer
//! phases, and that is what the reader's own VRAM constraint produces.
//!
//! The reader's framing, 2026-12-15:
//!
//! > *"the same types of processing may all be stacked and queued together because with limited VRAM resources
//! > not all types of models can load together, so an image upscaling model may be loaded at a different time
//! > for a specific purpose."*
//!
//! So the run walks [`phases::plan`]'s order, one phase at a time, and **each phase holds one resident shape
//! for as long as it runs** — which is the checkable form of *"no model loaded twice"*: the load order is the
//! plan's own (`Plan::load_order`), it carries no duplicate, and nothing here loads a second one.
//!
//! ## What runs on this machine, and what is named
//!
//! Three legs exist as a call: **Classify** (`route::classify`, arithmetic), **Read** (Tesseract through
//! [`extract::engine::ocr_pages`], the narrowed engine read) and **Summarise** (`summarize::run::generate`,
//! over the chunks this command writes). The other five are **named, not run**, each with the task that owns
//! its leg — `Place` (`00279`, postponed), `ReadBack` and `Verify` (`00290`), `Repair` (`00298`), `Assemble`
//! (`00293`) — because inventing a leg is what `_python_scripts/run_book.py` was filed for not doing.
//!
//! ## The state is carried, so a re-run resumes
//!
//! [`JobState`] is written to `phases/state.json` after **every** phase, so a job that dies at phase *n*
//! loses phase *n* and nothing before it (`00274`, step 2 — the answer to `00215`'s "no resume"). A re-run
//! loads it and passes each phase only `state.remaining(kind)`, which is why the Read phase renders the pages
//! still to do and not the document again. A state file belonging to **another document** is not adopted: the
//! carried `document` field is checked, and a mismatch starts a fresh job and says so.
//!
//! The Summarise phase is `resumable: false` on the phase list — `00215`'s measured fact: one request per
//! chapter, 300 s, no retry, no resume — and `generate` takes a `checkpoint_dir`, so this run passes one.
//! The phase's own resumability stays false; the checkpoint is what makes a long run survivable inside it.
//!
//! **Measured against priced, per phase, and the gap is printed.** `00274`'s second finding is that the OCR
//! rate is not one number — a 72 ppi blur measures 8.97 s a page against a clean scan's 1.97 — so a phase's
//! measured seconds coming in *under* its priced ones is the finding showing up in the report rather than in
//! a claim about it.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};
use serde_json::{json, Value};

use chunk::map::{emit_document, MapEntry};
use chunk::{chunks_for_with_survivors, structure_for, fallback_target};
use extract::engine::confidence::over;
use extract::engine::document_with;
use extract::engine::map::{facts, PageFacts};
use extract::engine::route::{classify, Availability};
use extract::Document;
use phases::{human, phase_of, JobState, Kind, MEASURED, Shape};
use summarize::run::Section;

use crate::availability;
use crate::commands::summarise;
use crate::{titles, topics};

/// The job's state file, relative to the work directory.
const STATE: &str = "phases/state.json";

/// What one phase did.
///
/// Two shapes and not a `Result`, because a phase with no leg on this machine is a **fact to print** and not
/// a failure: `00274`'s step 5 asks for the seconds each phase took, and a phase that did not run has none.
enum Outcome {
    /// Ran, and did work: `count` pages, or chapters when the phase is priced per chapter.
    Ran(usize),
    /// Ran and found nothing to do — every item's artefact is already on disk. **Still drains the queue**,
    /// which is the difference from `Named`: the phase is finished, so the next run is not offered it again.
    Idle(usize),
    /// Did not run, and why — the task that owns the leg is named in the string.
    Named(&'static str),
}

/// One phase of a driven run: what was planned, what was measured, what it left.
struct Record {
    kind: Kind,
    shape: Shape,
    /// The pages the plan gave the phase. Empty for a phase priced per chapter.
    pages: usize,
    /// The measured seconds `rates.rs` priced it at (`--phases`), printed beside the measured figure.
    priced: f64,
    /// The seconds it actually took. `0.0` when it did not run.
    measured: f64,
    outcome: Outcome,
}

/// What a driven run needs, carried rather than passed nine ways.
///
/// `clippy::too-many-arguments` is the lint that says so: the phase loop and the phase dispatch share the
/// same seven facts, and threading them through two signatures is the drift the lint warns about. It is also
/// the shape `00274`'s own modules take — `phases::plan` takes the walk, the availability and the rates as
/// one set rather than as a long parameter list.
struct Run<'a> {
    source: &'a Path,
    extraction: &'a extract::Extraction,
    /// Every page as facts, the reading `route::classify` and `confidence::over` take.
    pages: &'a [PageFacts],
    /// The engine's `map.yaml` facts block, which the map the summariser reads is built over.
    map: &'a serde_json::Map<String, Value>,
    /// Where the artefacts and the carried state go.
    work: &'a Path,
    available: &'a Availability,
    budget: Option<f64>,
}

/// `--run FILE`: drive the phases over one document into `--output`, printing what each took.
pub fn run(source: &Path, job: Option<&Path>, budget: Option<f64>) -> Result<i32> {
    if !source.exists() {
        println!("  ✗ File not found: {}", source.display());
        return Ok(1);
    }
    let work = job.map_or_else(|| default_job(source), Path::to_path_buf);
    std::fs::create_dir_all(&work).with_context(|| format!("creating {}", work.display()))?;

    // The same probe `--estimate` and `--phases` run, so the three commands cannot disagree about which
    // legs this install has.
    let available = availability::from_environment();

    match document_with(source, Some(false)) {
        Ok(Document::Ok { extraction, map, .. }) => {
            // OCR is read **off** here: the Read phase is what puts it on, page by page, so the plan is
            // priced on the book as delivered and not as already read.
            let pages = facts(&extraction.pages);
            let chapters = u32::try_from(extraction.outline.len()).unwrap_or(0).max(1);
            let schedule = phases::plan(&pages, chapters, &available, &MEASURED);
            let name = source.file_name().map_or(source.display().to_string(), |file| file.to_string_lossy().into_owned());

            let (mut state, resumed) = load_state(&work, &name, &schedule);
            let carried = Run {
                source,
                extraction: &extraction,
                pages: &pages,
                map: &map,
                work: &work,
                available: &available,
                budget,
            };
            let records = drive(&carried, &schedule, &mut state)?;

            report(source, &work, &schedule, &state, &records, resumed, budget);
            Ok(0)
        }
        Ok(Document::Error { stage, error, .. }) => {
            println!("  ✗ {stage}: {error}");
            Ok(1)
        }
        Err(error) => {
            println!("  ✗ {error}");
            Ok(1)
        }
    }
}

/// Run every scheduled phase in the plan's order, in turn, carrying the state between them.
///
/// The state is saved **after each phase and not at the end**, which is the whole point: an interruption
/// anywhere leaves every phase before it finished on disk and marked.
fn drive(carried: &Run<'_>, schedule: &phases::Plan, state: &mut JobState) -> Result<Vec<Record>> {
    let mut records: Vec<Record> = Vec::new();

    for step in &schedule.steps {
        let started = Instant::now();
        let outcome = run_phase(step.kind, carried, state).with_context(|| format!("running the {:?} phase", step.kind))?;
        let measured = started.elapsed().as_secs_f64();

        // A phase that ran marks its pages, whether it did work or found the work already done; a phase
        // **named as not run** stays in the queue, so the next run is offered it again rather than being told
        // the book is finished. `Idle` is the case that has to be here: a run whose state file was lost and
        // whose artefacts were not would otherwise leave the queue un-drained forever.
        match &outcome {
            Outcome::Ran(_) | Outcome::Idle(_) => {
                for page in state.remaining(step.kind) {
                    state.mark(step.kind, page);
                }
                state.save(state_path(carried.work)).context("writing the job state")?;
            }
            Outcome::Named(_) => {}
        }

        records.push(Record {
            kind: step.kind,
            shape: step.shape,
            pages: step.pages.len(),
            priced: step.seconds,
            measured,
            outcome,
        });
    }

    Ok(records)
}

/// One phase, by kind. The three legs that exist as a call run; the rest are named.
fn run_phase(kind: Kind, carried: &Run<'_>, state: &JobState) -> Result<Outcome> {
    match kind {
        Kind::Classify => classify_phase(carried),
        Kind::Read => read_phase(carried, state),
        Kind::Summarise => summarise_phase(carried),
        Kind::Place => Ok(Outcome::Named("no structure model — DATA_CRUNCHER_DOCLING_MODEL is unset (00279, postponed)")),
        Kind::ReadBack => Ok(Outcome::Named(if carried.available.vision {
            "the vision leg is installed but not wired into a run yet (00290)"
        } else {
            "no vision leg on this endpoint — DATA_CRUNCHER_VISION names one (00290)"
        })),
        Kind::Verify => Ok(Outcome::Named("nothing has been read back yet, so there is nothing to verify (00290)")),
        Kind::Repair => Ok(Outcome::Named("the reader has not pointed at anything yet (00298)")),
        Kind::Assemble => Ok(Outcome::Named("the book is not assembled yet (00293)")),
    }
}

/// **Classify** — every page's class from the facts the extraction carries. Arithmetic, no model, and the
/// artefact every other phase reads (`phases/classified.json`).
fn classify_phase(carried: &Run<'_>) -> Result<Outcome> {
    let records: Vec<Value> = carried
        .pages
        .iter()
        .map(|page| json!({ "page": page.n, "class": format!("{:?}", classify(page)) }))
        .collect();

    let path = carried.work.join("phases/classified.json");
    std::fs::create_dir_all(path.parent().expect("the phases directory"))
        .with_context(|| format!("creating {}", path.display()))?;
    let payload = serde_json::to_vec_pretty(&records).context("serialising the classification")?;
    std::fs::write(&path, payload).with_context(|| format!("writing {}", path.display()))?;

    Ok(Outcome::Ran(records.len()))
}

/// **Read** — the pages the carried state has left, rendered and recognised, and nothing else.
///
/// This is the phase that makes the run resumable: `state.remaining(Kind::Read)` is what is passed to
/// [`extract::engine::ocr_pages`], so a re-run renders the pages still to do and not the document again.
fn read_phase(carried: &Run<'_>, state: &JobState) -> Result<Outcome> {
    if !carried.available.ocr {
        return Ok(Outcome::Named("tesseract is not on the PATH"));
    }
    let directory = carried.work.join("phases/ocr");
    std::fs::create_dir_all(&directory).with_context(|| format!("creating {}", directory.display()))?;
    let artefact = |page: u32| directory.join(format!("page_{:03}.txt", page));

    // A page whose artefact is already on disk is not rendered again — the same rule the phase list states
    // for the generative phases (*"a re-run reads what is already there rather than answering again and
    // producing a second answer"*). It fires when a run completed the phase and the state file was lost, and
    // **not** when a run was interrupted inside it, because the engine answers for the whole batch and the
    // artefacts are written once it returns. The resume is therefore at the **phase** grain, which is the
    // grain `00274` step 2 states: a job that dies at phase *n* loses phase *n* and nothing before it.
    let left = state.remaining(Kind::Read);
    let wanted: Vec<u32> = left.iter().copied().filter(|page| !artefact(*page).exists()).collect();
    if wanted.is_empty() {
        // Nothing left to read is a completed phase, not a phase with no leg — and it still drains the
        // queue, which is what a lost state file needs.
        return Ok(Outcome::Idle(left.len()));
    }

    let read_pages = extract::engine::ocr_pages(carried.source, &wanted, &ocr::policy::Policy::from_environment(Some(true)))
        .context("reading the pages the plan named")?;
    for page in &read_pages {
        std::fs::write(artefact(page.n), &page.text).with_context(|| format!("writing the reading of page {}", page.n))?;
    }
    Ok(Outcome::Ran(read_pages.len()))
}

/// **Summarise** — chunk the document, then every chapter's summary, into the job directory.
///
/// The chunks are written here because the phase reads them (`Phase::Summarise` reads `chunks_adoc/`), and the
/// section pairing is `crate::summarise`'s own rather than a second copy: `--summarize-entry` reads the same
/// two files the same way. The checkpoint directory is passed so a long run is survivable inside the phase,
/// which `00215`'s record says the pipeline's own run is not.
fn summarise_phase(carried: &Run<'_>) -> Result<Outcome> {
    let name = carried.source.file_name().map_or(String::new(), |file| file.to_string_lossy().into_owned());
    // `DATA_CRUNCHER_PDF_FALLBACK_CHARS` is read once, here, so the map and the chunks group on one
    // budget — the reading `commands/chunk.rs` and `commands/batch.rs` take.
    let override_chars = std::env::var("DATA_CRUNCHER_PDF_FALLBACK_CHARS").ok().and_then(|value| value.trim().parse().ok());
    let target = fallback_target(override_chars);

    let structure = structure_for(carried.extraction, target, &[]);
    let titles = titles::generate(&structure, &carried.extraction.pages);
    // `00288` — the same topics the `--chunk` run asks for, on the same structure, so a `--run` job and a
    // `--chunk` run mark a paragraph the same way.
    let topics = topics::per_entry(carried.extraction, &structure_for(carried.extraction, target, &titles));
    let records: Vec<MapEntry> = structure_for(carried.extraction, target, &titles)
        .iter()
        .map(|entry| {
            // `00288` — the second page number read off the pages, the same reading `commands/chunk.rs`
            // takes, so a `--run` map and a `--chunk` map carry the same printed folios.
            // **The text layer is measured here and not assumed** (`engine::layer`), the same reading
            // `commands/chunk.rs` takes, so a `--run` map and a `--chunk` map agree on it.
            MapEntry::from_structure(
                entry,
                chunk::map::printed_over(&carried.extraction.pages, entry.start_page, entry.end_page),
                over(carried.pages, entry.start_page, entry.end_page),
            )
            .with_raw_text(extract::engine::layer::over(carried.pages, entry.start_page, entry.end_page))
        })
        .collect();
    // `00287` — the plate catalogue, so the chunks written into the job directory cite the figures that
    // directory also carries.
    let catalogue = crate::figures::catalogue(carried.source, carried.extraction.paged);
    let plates_for_chunks = crate::figures::plates_of(&catalogue);
    // **The survivors come with the chunks** (task `00336`, leg 1, on this route). `chunks_for` threw the
    // indices away while the records above came off `structure_for` one per entry, so a `--run` job whose
    // carried tail merges wrote a `map.yaml` outcounting its `chunks_adoc/` — the count `entry_valid` compares.
    let (chunks, survivors) = chunks_for_with_survivors(carried.extraction, target, &titles, plates_for_chunks, &topics);
    // **The derived copy** (task `00336`, leg C) — `chunks_md/` beside `chunks_adoc/`, the same blocks read through
    // `Form::Markdown`, so a run's own artefacts carry both copies the way the archive entry does.
    let derived = chunk::llm::derive(carried.extraction, target, &titles, plates_for_chunks, &topics);
    // **One map record per chunk**, taken off [`chunk::merge::keep_survivors`] — the one `--chunk` had and this
    // route did not. The vocabulary lands after it, on the records that survived.
    let mut records = chunk::merge::keep_survivors(records, &chunks, &survivors);

    let chunks_dir = carried.work.join("chunks_adoc");
    std::fs::create_dir_all(&chunks_dir).with_context(|| format!("creating {}", chunks_dir.display()))?;
    // **Every file ends on a newline** (task `00339`, round 11), and the rule lives in `chunk::syntax` so the two
    // write routes cannot drift apart — measured over the carried entry: **1 184 of 1 249** derived files and
    // **31 of 31** canonical ones ended without one.
    for chunk in &chunks {
        std::fs::write(chunks_dir.join(&chunk.name), chunk::syntax::terminated(&chunk.content))
            .with_context(|| format!("writing {}", chunk.name))?;
    }
    let derived_dir = carried.work.join("chunks_md");
    std::fs::create_dir_all(&derived_dir).with_context(|| format!("creating {}", derived_dir.display()))?;
    for chunk in &derived {
        std::fs::write(derived_dir.join(&chunk.name), chunk::syntax::terminated(&chunk.content))
            .with_context(|| format!("writing {}", chunk.name))?;
    }
    let figures = crate::figures::artefacts(&catalogue);
    if !figures.is_empty() {
        let figures_dir = carried.work.join("figures");
        std::fs::create_dir_all(&figures_dir).with_context(|| format!("creating {}", figures_dir.display()))?;
        for (figure, bytes) in &figures {
            std::fs::write(figures_dir.join(figure), bytes).with_context(|| format!("writing {}", figure))?;
        }
    }
    // **The book's own vocabulary** (task `00339`, step 4) through [`crate::vocabulary`] — the one place all three
    // routes take it from, so a `--run` job's `map.yaml` carries the same vocabulary a `--chunk` run writes for the
    // same book. Cloned off the carried facts because the run holds a borrow of them, and the block is written
    // once for the whole book with the names on the records only.
    let tags = crate::vocabulary::over(carried.extraction);
    let mut facts = carried.map.clone();
    crate::vocabulary::carry(&tags, &mut records, &mut facts);

    let map_path = carried.work.join("map.yaml");
    std::fs::write(&map_path, emit_document(&name, &records, &facts))
        .with_context(|| format!("writing {}", map_path.display()))?;

    // **The derived copy, and not the canonical one**, because the summariser reads markdown and the reader's
    // decision 4 puts the summarising on what the chat reads. `read_sections` keeps `.md` only, so pointing it at
    // `chunks_adoc/` — AsciiDoc since task `00336` — found **0** files on the reference book and the ingest published
    // nothing. `--summarize-entry` already reads the derived copy through `archive::chunk_dir`.
    let (published, owned) = summarise::sections(&derived_dir, &map_path).context("reading the chunks back")?;
    let sections: Vec<Section<'_>> = owned.iter().map(|section| section.to_section()).collect();

    let config = llm::Config::from_environment();
    // `published` is the map the summariser is grounded in — the one read back off the file just written,
    // which is what `--summarize-entry` passes, and not the engine's own `map` block.
    let run = summarize::run::generate(
        &config,
        &sections,
        &published,
        Some(&carried.work.join("phases/checkpoints")),
        carried.budget,
        &|_, _, _| {},
    )
    .context("summarising the chapters")?;

    let (payload, markdown) = summarize::save::payloads(&run.document, &run.markdown).context("rendering the summaries")?;
    let summaries = carried.work.join("summaries");
    summarize::save::publish_pair(&summaries, &payload, &markdown).context("publishing the summary pair")?;

    Ok(Outcome::Ran(run.completed))
}

/// The carried state, or a fresh one. A state written for **another document** is not adopted — the
/// `document` field is checked, and the mismatch is printed rather than silently discarded, because a job
/// that resumed onto the wrong book would report pages it never read.
fn load_state(work: &Path, name: &str, schedule: &phases::Plan) -> (JobState, bool) {
    let path = state_path(work);
    match JobState::load(&path) {
        Ok(state) if state.document == name => (state, true),
        Ok(state) => {
            println!(
                "  Note: {} belongs to {}, not to this document, so the job starts fresh",
                path.display(),
                state.document
            );
            (JobState::start(name, schedule), false)
        }
        Err(_) => (JobState::start(name, schedule), false),
    }
}

fn state_path(work: &Path) -> PathBuf {
    work.join(STATE)
}

/// `DATA_CRUNCHER_PHASE_BUDGET`, in seconds — the ceiling the Summarise phase runs under.
///
/// `00215`'s measured cost is 67–77 s a chapter, one request, no retry, no resume, so an unbounded run over a
/// book with many chapters is days and not minutes. The variable is what makes a bounded run a choice rather
/// than a wait.
pub fn budget_from_environment() -> Option<f64> {
    std::env::var("DATA_CRUNCHER_PHASE_BUDGET").ok().and_then(|value| parse_budget(&value))
}

/// One budget value: a positive number of seconds, or no ceiling.
///
/// Blank, unparseable, zero and negative all mean **no ceiling** rather than a run that stops before it
/// starts, which is the reading the other budgets in the pipeline take.
fn parse_budget(value: &str) -> Option<f64> {
    value.trim().parse::<f64>().ok().filter(|seconds| *seconds > 0.0)
}

/// Where a run's artefacts go when `--output` does not name one: beside the derived output the other
/// pre-run commands leave, named for the document.
fn default_job(source: &Path) -> PathBuf {
    let stem = source
        .file_stem()
        .map_or(String::from("document"), |stem| stem.to_string_lossy().replace(['/', ' '], "_"));
    PathBuf::from("data").join("output").join(format!("{stem}.phases"))
}

/// The run, printed: what was planned against what was measured, the artefacts, and the load order.
fn report(
    source: &Path,
    work: &Path,
    schedule: &phases::Plan,
    state: &JobState,
    records: &[Record],
    resumed: bool,
    budget: Option<f64>,
) {
    println!("\n{}", "=".repeat(60));
    println!("Phase run");
    println!("{}", "=".repeat(60));
    println!("  Document: {}", source.display());
    println!("  Work directory: {}", work.display());
    println!("  {}", schedule.describe());
    if resumed {
        println!("  Resumed: {} — the carried state drained only what was left", state_path(work).display());
    }
    if let Some(seconds) = budget {
        println!("  Summarise budget: {}", human(seconds));
    }

    println!("\n  Phases, in the order they ran:");
    println!(
        "    {:<10} {:<16} {:>5} page(s)  {:>9} {:>9}  Detail",
        "Phase", "Shape", "Pages", "Measured", "Priced"
    );
    for record in records {
        let phase = phase_of(record.kind).expect("the plan only schedules declared phases");
        let artefacts = phase.writes.iter().map(|artefact| artefact.path).collect::<Vec<_>>().join(", ");
        // A phase priced per chapter has no page count, so its own count is what is printed — a chapter is
        // not a page and the two must not share a column.
        let detail = match &record.outcome {
            Outcome::Ran(count) if record.pages > 0 => format!("{count} of {} page(s) → {artefacts}", record.pages),
            Outcome::Ran(count) => format!("{count} chapter(s) → {artefacts}"),
            Outcome::Idle(count) => format!("{count} already on disk → {artefacts}"),
            Outcome::Named(reason) => format!("not run — {reason}"),
        };
        let seconds = match &record.outcome {
            Outcome::Named(_) => String::from("—"),
            Outcome::Ran(_) | Outcome::Idle(_) => human(record.measured),
        };
        println!(
            "    {:<10} {:<16} {:>5} page(s)  {:>9} {:>9}  {detail}",
            format!("{:?}", record.kind),
            record.shape.label(),
            record.pages,
            seconds,
            human(record.priced),
        );
    }

    let measured: f64 = records.iter().map(|record| record.measured).sum();
    println!("\n  Models loaded, once each: {}", load_order(schedule));
    println!("  Measured: {}", human(measured));
    println!("  Priced by the same rates: {}", human(schedule.seconds));
    // Signed, because the sign is the finding: `00274`'s second finding is that the OCR rate is not one
    // number, so a measured figure coming in **under** the priced one is the rates over-pricing a book and
    // not a run that went well. `phases::human` clamps at zero (`a_negative_duration_reads_as_nothing`),
    // which is right for a duration and wrong for a gap, so the sign is carried here.
    println!("  Difference, priced against measured: {}", signed(schedule.seconds - measured));
    let left: usize = state.steps.iter().map(|step| step.remaining().len()).sum();
    println!(
        "  Pages left in the queue: {} — {}",
        left,
        state.current().map_or(String::from("none, every phase drained"), |kind| format!("{kind:?}"))
    );

    let classes: Vec<String> = schedule
        .by_class()
        .iter()
        .map(|(class, count)| format!("{class:?} × {count}"))
        .collect();
    println!("  Pages by class: {}", classes.join(", "));
}

/// A **signed** difference in seconds, which `phases::human` deliberately is not.
///
/// `human` clamps at zero because a duration is not a signed quantity, and its own test says so
/// (`a_negative_duration_reads_as_nothing`). The gap between what the rates priced and what a run measured
/// *is* signed, and the sign is the finding — so it is carried here rather than lost at the formatter.
fn signed(seconds: f64) -> String {
    let direction = if seconds < 0.0 { "-" } else { "" };
    format!("{direction}{}", human(seconds.abs()))
}

/// The resident shapes, in the order they are first needed, with no duplicate — the checkable form of
/// *"no model loaded twice"* (`00274`'s verification), the same reading `--phases` prints.
fn load_order(schedule: &phases::Plan) -> String {
    let shapes = schedule.load_order();
    if shapes.is_empty() {
        return String::from("none — the reading is arithmetic");
    }
    shapes.iter().map(Shape::label).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_is_a_positive_number_of_seconds_and_anything_else_is_no_ceiling() {
        assert_eq!(parse_budget("90"), Some(90.0));
        assert_eq!(parse_budget(" 120.5 "), Some(120.5), "whitespace is not part of the number");
        assert_eq!(parse_budget("0"), None, "a zero ceiling would stop the run before it starts");
        assert_eq!(parse_budget("-30"), None);
        assert_eq!(parse_budget(""), None);
        assert_eq!(parse_budget("maybe"), None);
        assert_eq!(parse_budget("90s"), None, "a unit is not a number");
    }

    /// The gap between what the rates priced and what a run measured is signed, and the sign is the
    /// finding — `phases::human` clamps at zero, which is right for a duration and wrong for a gap.
    #[test]
    fn a_gap_between_priced_and_measured_keeps_its_sign() {
        assert_eq!(signed(81.0), "1 m 21 s");
        assert_eq!(signed(-81.0), "-1 m 21 s", "the measured figure came in under the priced one");
        assert_eq!(signed(0.0), "0 s");
    }

    #[test]
    fn the_work_directory_is_named_for_the_document_and_keeps_no_separators() {
        assert_eq!(default_job(Path::new("data/input/Sacred Geometry.pdf")), PathBuf::from("data/output/Sacred_Geometry.phases"));
        assert_eq!(
            default_job(Path::new("/tmp/التفسير الميسر.pdf")),
            PathBuf::from("data/output/التفسير_الميسر.phases"),
            "a non-Latin stem keeps its script and loses only the separators"
        );
        // A path with no stem at all is named rather than dropped, so two runs do not share a directory.
        assert_eq!(default_job(Path::new("/")), PathBuf::from("data/output/document.phases"));
    }

    /// The state file's owner is checked, because a job that resumed onto the wrong book would report
    /// pages it never read.
    #[test]
    fn a_state_written_for_another_document_is_not_adopted() {
        let directory = std::env::temp_dir().join("cruncher-00274-state");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the scratch directory");

        let schedule = phases::plan(&[], 1, &Availability { ocr: true, vision: false, structure: false }, &MEASURED);
        JobState::start("other.pdf", &schedule).save(directory.join(STATE)).expect("the state is written");

        let (state, resumed) = load_state(&directory, "this.pdf", &schedule);
        assert!(!resumed, "another document's state is not this job's");
        assert_eq!(state.document, "this.pdf");

        let (state, resumed) = load_state(&directory, "other.pdf", &schedule);
        assert!(resumed, "the same document's state is picked up");
        assert_eq!(state.document, "other.pdf");

        let _ = std::fs::remove_dir_all(&directory);
    }
}