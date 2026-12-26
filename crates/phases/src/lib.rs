//! The pipeline runs in model phases: a job is a queue of passes, each holding one resident model
//! (task `00274`).
//!
//! The reader's framing, 2026-12-15:
//!
//! > *"For those processing that needs LLM models to load before processing, the same types of processing may all
//! > be stacked and queued together because with limited VRAM resources not all types of models can load
//! > together, so an image upscaling model may be loaded at a different time for a specific purpose."*
//!
//! The hardware fixes the shape (`docs/feasibility-2026-12-15-model-phases.md`): the laptop is an **M4 with 16 GB
//! unified memory** holding a 6.2 GB text model whose `input_modalities` is `["text"]`, and **rubox** carries
//! `qwen4-35b-a3b` with vision. Six resident shapes cannot share one slot, so dispatching per page would load and
//! unload a model hundreds of times per book.
//!
//! ## What a phase is
//!
//! [`phase::PHASES`] is the ordered list. Each entry names the **resident shape** it needs
//! ([`phase::Shape`]), the **artefacts it reads** and the ones it **writes**, and whether a re-run picks up where it
//! stopped ([`phase::Phase::resumable`]). Those three fields are what make a phase a phase and not a step of a
//! driver:
//!
//! - a file-to-file transform means a job that dies at phase *n* loses phase *n* and nothing before it;
//! - a named shape means the scheduler can group every page that needs that leg into **one** pass, so the model is
//!   loaded once per book;
//! - a named resumability means the difference between a deterministic pass and a generative one is a fact on the
//!   list rather than a comment somewhere.
//!
//! ## The five modules, one concern each
//!
//! - [`phase`] — the vocabulary: what a phase is, what it holds, what it leaves.
//! - [`walk`] — the shared fact: which legs actually work on this book, decided once. `00261`'s estimate and
//!   this crate's plan each had their own copy, and they disagreed by **6.6 %** over one 70-page scan.
//! - [`plan`] — the scheduler: the walk in, an ordered list of phases with the pages each drains and the
//!   seconds each costs.
//! - [`state`] — the carried job state, on disk, so an interrupted job resumes.
//! - [`rates`] — the measured seconds per page and per chapter, shared with `00261`'s estimate so the two price on
//!   one set of numbers.
//!
//! ## What this crate is not
//!
//! **It runs nothing.** The legs live in `crates/extract`, `crates/ocr`, `crates/summarize` and `ui/`; this crate
//! decides *which* runs, in what order, holding what. So it takes no PDF library, no image encoder, no HTTP client
//! and no async runtime — it is arithmetic over files already on disk, and that is why it is testable without a
//! machine that has any of them.
//!
//! The measured costs behind it (`00253`, `00255`): 11 s for 844 text pages, 138 s for 70 image-only pages through
//! OCR, **1 516 s for 169 pages of a 72 ppi blur**, and **10 s for one vision page**. The phase that takes days is
//! [`phase::Kind::Summarise`] — one request per chapter, 300 s, no resume (`00215`).

pub mod floor;
pub mod phase;
pub mod plan;
pub mod rates;
pub mod state;
pub mod walk;

pub use floor::{gigabytes, Floor, Model, DEFAULT_BUDGET_BYTES, MEASURED_RESIDENT_BYTES, MODELS_DIRECTORY};
pub use phase::{phase_of, shape_of, Artefact, Kind, Phase, Shape, PHASES, SHAPES};
pub use plan::{plan, Plan, Scheduled};
pub use walk::{walk, Page, Walk};
pub use rates::{human, Rates, MEASURED};
pub use state::{JobState, StateError, StepState};