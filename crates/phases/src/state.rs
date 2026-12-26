//! Where a job is, carried on disk (task `00274`, step 4).
//!
//! > *"Carry the job state — which phase, which pages remain in each class, which leg is running —
//! > which is what the jobs panel reports (`00297`) and what the estimate reads (`00261`)."*
//!
//! The state is a file, and that is the whole point of it: a job that dies at phase *n* loses phase
//! *n* and nothing before it, because every phase before it has already written its artefacts and
//! every page it finished is recorded here. [`JobState::remaining`] is the resume, and it is the
//! answer to `00215`'s measured leg — *"one request per chapter, 300 s timeout, no retry, no resume —
//! so a restart redoes every section"*.
//!
//! It records **which pages are done**, not which phase is running, because the phase follows from the
//! pages: [`JobState::current`] is the first step with anything left. A stored phase name and a stored
//! page list can disagree after an interruption, and the page list is the one that is true.

use std::path::{Path, PathBuf};

use crate::plan::{Plan, Scheduled};
use crate::phase::Kind;

/// One phase's progress: the pages it planned, and the ones it has finished.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StepState {
    pub kind: Kind,
    /// Every page the plan gave this phase.
    pub planned: Vec<u32>,
    /// The pages it has finished. A page appears in both lists only while it is in flight.
    pub done: Vec<u32>,
}

impl StepState {
    /// The pages this phase still has to do — the resume (`00274`'s step 2).
    pub fn remaining(&self) -> Vec<u32> {
        self.planned
            .iter()
            .copied()
            .filter(|page| !self.done.contains(page))
            .collect()
    }

    pub fn finished(&self) -> bool {
        self.remaining().is_empty()
    }
}

/// A job's state: the document it is working on and the progress of every phase.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct JobState {
    /// The document the job belongs to, so a state file cannot be mistaken for another's.
    pub document: String,
    pub steps: Vec<StepState>,
}

impl JobState {
    /// Start a job from a plan: every phase's pages are planned, none are done.
    pub fn start(document: impl Into<String>, plan: &Plan) -> JobState {
        JobState {
            document: document.into(),
            steps: plan
                .steps
                .iter()
                .map(|step: &Scheduled| StepState { kind: step.kind, planned: step.pages.clone(), done: Vec::new() })
                .collect(),
        }
    }

    /// The state of one phase, or [`None`] when the book does not run it.
    pub fn step(&self, kind: Kind) -> Option<&StepState> {
        self.steps.iter().find(|step| step.kind == kind)
    }

    /// Mark one page of one phase finished. A page already marked is left alone, so a re-run over an
    /// interrupted job does not double-count it.
    pub fn mark(&mut self, kind: Kind, page: u32) {
        if let Some(step) = self.steps.iter_mut().find(|step| step.kind == kind) {
            if !step.done.contains(&page) {
                step.done.push(page);
            }
        }
    }

    /// The phase a job is on: the first one with pages left (`00297`'s report reads this).
    pub fn current(&self) -> Option<Kind> {
        self.steps.iter().find(|step| !step.finished()).map(|step| step.kind)
    }

    /// The pages still to do in one phase.
    pub fn remaining(&self, kind: Kind) -> Vec<u32> {
        self.step(kind).map_or_else(Vec::new, StepState::remaining)
    }

    /// Whether every phase has drained.
    pub fn finished(&self) -> bool {
        self.steps.iter().all(StepState::finished)
    }

    /// Write the state to `path`, creating the parent directory if it is missing.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), StateError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|source| StateError::Write { path: path.to_path_buf(), source })?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|source| StateError::Parse { path: path.to_path_buf(), source })?;
        std::fs::write(path, json).map_err(|source| StateError::Write { path: path.to_path_buf(), source })
    }

    /// Read a state written by [`JobState::save`].
    pub fn load(path: impl AsRef<Path>) -> Result<JobState, StateError> {
        let path = path.as_ref();
        let json = std::fs::read_to_string(path).map_err(|source| StateError::Read { path: path.to_path_buf(), source })?;
        serde_json::from_str(&json).map_err(|source| StateError::Parse { path: path.to_path_buf(), source })
    }
}

/// What can go wrong with a job state, so a caller can tell a missing file from a malformed one
/// (`rust-best-practices` ch. 4: the pipeline reports *which* stage failed).
// `std::io::Error` and `serde_json::Error` are neither `Clone` nor `PartialEq`, so the error carries
// the variant and the path rather than deriving both — and a caller matches on the variant, which is
// the distinction that matters: a missing file is retryable, a malformed one is not.
#[derive(Debug, thiserror::Error)]
pub enum StateError {
    #[error("reading the job state at {path}: {source}")]
    Read { path: PathBuf, source: std::io::Error },
    #[error("writing the job state at {path}: {source}")]
    Write { path: PathBuf, source: std::io::Error },
    #[error("the job state at {path} is not one: {source}")]
    Parse { path: PathBuf, source: serde_json::Error },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rates::MEASURED;

    fn all_available() -> extract::engine::route::Availability {
        extract::engine::route::Availability { ocr: true, vision: true, structure: true }
    }

    fn plan_of(image_pages: u32, chapters: u32) -> Plan {
        let pages: Vec<extract::engine::map::PageFacts> = (1..=image_pages)
            .map(|n| extract::engine::map::PageFacts { baseline_columns: false,
                n,
                text: " ".to_string(),
                ocr: false,
                label: None,
                images: 4,
                folio: None,
                indents: Vec::new(),
                columns: Vec::new(),
                regions: Vec::new(), edges: Vec::new(), spans: Vec::new(),
            })
            .collect();
        crate::plan::plan(&pages, chapters, &all_available(), &MEASURED)
    }

    #[test]
    fn a_re_run_drains_only_the_pages_left() {
        let plan = plan_of(5, 0);
        let mut state = JobState::start("book.pdf", &plan);
        // Classification is a phase and it runs first, so the job is on it until it has drained.
        for page in 1..=5 {
            state.mark(Kind::Classify, page);
        }
        state.mark(Kind::Read, 1);
        state.mark(Kind::Read, 2);
        state.mark(Kind::Read, 3);
        assert_eq!(state.remaining(Kind::Read), vec![4, 5], "the resume is the pages not done");
        assert_eq!(state.current(), Some(Kind::Read));
    }

    #[test]
    fn marking_a_page_twice_does_not_double_count_it() {
        let plan = plan_of(3, 0);
        let mut state = JobState::start("book.pdf", &plan);
        for page in 1..=3 {
            state.mark(Kind::Classify, page);
        }
        state.mark(Kind::Read, 2);
        state.mark(Kind::Read, 2);
        assert_eq!(state.remaining(Kind::Read), vec![1, 3]);
    }

    #[test]
    fn the_current_phase_moves_on_when_one_drains() {
        let plan = plan_of(2, 1);
        let mut state = JobState::start("book.pdf", &plan);
        for page in 1..=2 {
            state.mark(Kind::Classify, page);
            state.mark(Kind::Read, page);
        }
        assert_eq!(state.current(), Some(Kind::ReadBack), "Read drained, so the next leg is on it");
        assert!(!state.finished());
    }

    #[test]
    fn a_job_is_finished_when_every_phase_has_drained() {
        let plan = plan_of(1, 0);
        let mut state = JobState::start("book.pdf", &plan);
        for step in &plan.steps {
            for page in &step.pages {
                state.mark(step.kind, *page);
            }
        }
        assert!(state.finished());
        assert_eq!(state.current(), None);
    }

    #[test]
    fn a_state_survives_a_round_trip_through_a_file() {
        let plan = plan_of(3, 0);
        let mut state = JobState::start("book.pdf", &plan);
        state.mark(Kind::Read, 2);
        let directory = std::env::temp_dir().join("cruncher-phases-state-test");
        let path = directory.join("job.json");
        state.save(&path).expect("the state writes");
        let loaded = JobState::load(&path).expect("the state reads back");
        assert_eq!(loaded, state);
        assert_eq!(loaded.remaining(Kind::Read), vec![1, 3]);
    }

    #[test]
    fn a_missing_state_file_is_reported_as_one() {
        let error = JobState::load("/tmp/cruncher-phases-absent/job.json").unwrap_err();
        assert!(matches!(error, StateError::Read { .. }), "{error}");
        assert!(error.to_string().contains("job.json"), "{error}");
    }

    #[test]
    fn a_malformed_state_file_is_reported_as_malformed() {
        let path = std::env::temp_dir().join("cruncher-phases-malformed.json");
        std::fs::write(&path, "{ not a job").expect("the file writes");
        let error = JobState::load(&path).unwrap_err();
        assert!(matches!(error, StateError::Parse { .. }), "{error}");
    }
}