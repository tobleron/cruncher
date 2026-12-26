//! What a phase is, and what has to be resident for it to run (task `00274`, step 1).
//!
//! The reader's framing, 2026-12-15:
//!
//! > *"For those processing that needs LLM models to load before processing, the same types of
//! > processing may all be stacked and queued together because with limited VRAM resources not all
//! > types of models can load together, so an image upscaling model may be loaded at a different
//! > time for a specific purpose."*
//!
//! The hardware fixes the shape: the laptop is an M4 with **16 GB unified memory** holding a 6.2 GB
//! text model whose `input_modalities` is `["text"]`, and **rubox** carries `qwen4-35b-a3b` with
//! vision (`docs/feasibility-2026-12-15-model-phases.md`). Six resident shapes cannot share one
//! slot, so per-page dispatch would load and unload a model hundreds of times per book. A phase is
//! therefore a **pass over every page that needs one leg**, and each pass holds that leg once.
//!
//! Two properties make a phase a phase rather than a step of a driver, and both are stated here so
//! a caller can check them:
//!
//! - **It is a file-to-file transform** over the previous phase's artefacts ([`Phase::reads`] and
//!   [`Phase::writes`]), so a job that dies at phase *n* loses phase *n* and nothing before it. This
//!   is the answer to `00215`'s summarising leg running with *"300 s timeout, no retry, no resume —
//!   so a restart redoes every section"*.
//! - **It says whether it can resume** ([`Phase::resumable`]), which is a fact about the leg and not
//!   a preference: the deterministic passes resume per page, and a generative one has to be *cached*
//!   per page because it drifts (the vision leg measured **0.974** between two identical runs,
//!   `docs/model-choices.md` §0).

use extract::engine::route::Reader;

/// The kinds of work a book's job is made of, in the order they run.
///
/// The order is the declaration order, and `Plan` relies on it: a phase runs after every phase
/// declared before it, because each reads what the one before it wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// Every page classified from the facts the extraction carries. No model — arithmetic.
    Classify,
    /// A page whose text layer is thin, absent or wrong is read: [`Reader::Ocr`].
    Read,
    /// A page's elements are placed and its pictures described: [`Reader::Structure`].
    Place,
    /// A page is read by the endpoint's vision: [`Reader::Vision`].
    ReadBack,
    /// Every complexly processed page is read back against what was written (`00290`), which is
    /// what makes the edition *verified* rather than merely processed.
    Verify,
    /// The gaps the reader pointed at are repaired (`00298`): an upscaled crop, a corrected line, a
    /// sharper redraw. The phase a reader drives, not one the pipeline runs unasked.
    Repair,
    /// Every chapter summarised. **The phase that takes days** — one request per chapter, 300 s,
    /// no resume (`00215`). Declared after the served phases so the text model loads **once, at
    /// the end** (`00304` step 3): Place, ReadBack, Verify and Repair hold the slot before it
    /// consecutively — Verify reads vision output and confidence, Summarise reads chunks and the
    /// classified walk, and neither reads the other — where the previous declaration put
    /// Summarise between the two vision phases and swapped the slot twice.
    Summarise,
    /// The book is assembled — cover, index, preface, chapters in the document's own order (`00293`).
    Assemble,
}

/// What has to be resident for a phase to run. This is the key the queue is made of (`00274`,
/// step 3: *"Key the queue by capability, not by model"*), so it names a capability and never a
/// model: the small local model and qwen4 35B A3B on rubox are both [`Shape::Vision`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Shape {
    /// Nothing. The phase is arithmetic over files already on disk.
    None,
    /// The OCR leg — the in-process model by default (`00284`: oar-ocr through `ort`, no
    /// subprocess and no endpoint slot; the C++ binary is reached only by
    /// `DATA_CRUNCHER_OCR_ENGINE=tesseract`).
    Ocr,
    /// The document-understanding model, for a page's structure and every caption (`00279`).
    Structure,
    /// The vision-capable endpoint. Absent on the development model, which answers
    /// `500 image input is not supported`.
    Vision,
    /// The text model — the summarising and answering leg.
    Text,
}

/// Every shape the vocabulary carries, in the order the phases name them.
///
/// A list and not a loop over `PHASES`, because the two are not the same question: a phase's shape is
/// what that phase holds, and this is what the vocabulary holds. `00281`'s floor report names every
/// leg against the budget, including one no phase in [`PHASES`] runs today.
pub const SHAPES: &[Shape] = &[Shape::None, Shape::Ocr, Shape::Structure, Shape::Vision, Shape::Text];

impl Shape {
    /// Whether a model or process has to be loaded at all. [`Shape::None`] is the only one that is
    /// free, and it is the reason a clean book is fast: `00253` measured 11 s for 844 text pages.
    pub fn loads_something(&self) -> bool {
        !matches!(self, Shape::None)
    }

    /// Whether this shape is **served** — it holds the endpoint's one slot while it runs
    /// (`00304` step 2, on the pass table measured 2026-12-15: passes 4–8 are served, passes
    /// 1–3 are in-process ONNX and hold no slot).
    ///
    /// Served is the slot axis, not the bytes axis: [`crate::floor::Floor::fits`] asks whether a
    /// model's weights fit the headroom beside the resident, and a shape can fit by bytes yet
    /// still take the slot while it runs. `Ocr` is never served — its model is in process
    /// (`00284`) beside whatever else is resident.
    pub fn served(&self) -> bool {
        matches!(self, Shape::Structure | Shape::Vision | Shape::Text)
    }

    /// What loading this shape **evicts** from the slot (`00304` step 2): a served shape other
    /// than the resident displaces the resident text model, which is the *Evicts* column of the
    /// pass table for passes 4 and 6.
    ///
    /// [`Shape::Text`] displaces nothing by name: it *is* the resident, and when its phase
    /// follows a served phase it evicts whichever leg held the slot — unnamed, because the
    /// plan's order, not the shape, decides which leg that was. [`Plan::evictions`]
    /// ([`crate::plan::Plan`]) reads the sequence per phase.
    ///
    /// [`Shape::None`] and [`Shape::Ocr`] hold no slot and evict nothing.
    pub fn displaces(&self) -> Option<Shape> {
        match self {
            Shape::Structure | Shape::Vision => Some(Shape::Text),
            Shape::None | Shape::Ocr | Shape::Text => None,
        }
    }

    /// What this shape is called in a report. The jobs panel shows this (`00297`), and a reader who
    /// is told "the vision leg is running on page 34" is told something they can check.
    pub fn label(&self) -> &'static str {
        match self {
            Shape::None => "no model",
            Shape::Ocr => "OCR",
            Shape::Structure => "structure model",
            Shape::Vision => "vision",
            Shape::Text => "text model",
        }
    }
}

/// The reader that needs a shape — the one place that turns a reader into what must be resident.
///
/// The direction matters: `Reader` lives in `crates/extract`, which must not depend on this crate, so
/// the mapping is here and not on the enum.
pub fn shape_of(reader: Reader) -> Shape {
    match reader {
        Reader::TextLayer => Shape::None,
        Reader::Ocr => Shape::Ocr,
        Reader::Structure => Shape::Structure,
        Reader::Vision => Shape::Vision,
    }
}

/// One artefact a phase leaves or takes, named relative to the job's work directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Artefact {
    /// The path, relative to the job's directory — `phases/classified.json`, `chunks_adoc/`.
    pub path: &'static str,
    /// What it carries, so a reader can tell an artefact from a log file.
    pub note: &'static str,
}

/// One phase of a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Phase {
    pub kind: Kind,
    /// The resident shape. Two phases sharing one shape is the case the reader's VRAM constraint
    /// forbids, and [`crate::plan`] groups by it so it cannot happen.
    pub shape: Shape,
    /// What this phase reads — the artefacts the phase before it wrote.
    pub reads: &'static [Artefact],
    /// What this phase leaves behind.
    pub writes: &'static [Artefact],
    /// Whether a re-run picks up where it stopped rather than starting again.
    ///
    /// A deterministic pass resumes per page. A generative one is **cached** per page, which is the
    /// same property seen from the other side: the archive's rule is that an identical file processed
    /// twice produces an identical entry, and a leg that drifts 2.6 % between runs satisfies it only
    /// when the answer is stored (`docs/model-choices.md` §0).
    pub resumable: bool,
}

const CLASSIFY_OUT: Artefact = Artefact {
    path: "phases/classified.json",
    note: "every page, its class, and the readers it is routed to",
};
const READ_OUT: Artefact = Artefact {
    path: "phases/ocr/<page>.txt",
    note: "the recognised text of one page, prefixed the way `crates/ocr` marks it",
};
const PLACE_OUT: Artefact = Artefact {
    path: "phases/structure/<page>.json",
    note: "one page's elements with their boxes, and every caption beside its picture",
};
const VISION_OUT: Artefact = Artefact {
    path: "phases/vision/<page>.md",
    note: "one page read by vision, with the confidence of its complex elements",
};

/// The phases, in the order they run.
///
/// `Classify` and `Assemble` hold nothing and cost nothing, which is why a clean book takes seconds:
/// `00253` measured 11 s for 844 text pages and 2 s for a 18-page book with no outline. Everything
/// between them holds a leg.
pub const PHASES: &[Phase] = &[
    Phase {
        kind: Kind::Classify,
        shape: Shape::None,
        reads: &[Artefact { path: "extraction.json", note: "the schema-versioned document the engine answers" }],
        writes: &[CLASSIFY_OUT],
        resumable: true,
    },
    Phase {
        kind: Kind::Read,
        shape: Shape::Ocr,
        reads: &[CLASSIFY_OUT],
        writes: &[READ_OUT],
        resumable: true,
    },
    Phase {
        kind: Kind::Place,
        shape: Shape::Structure,
        reads: &[CLASSIFY_OUT],
        writes: &[PLACE_OUT],
        // Cached per page: the structure model is generative, so a re-run reads what is already
        // there rather than answering again and producing a second answer.
        resumable: true,
    },
    Phase {
        kind: Kind::ReadBack,
        shape: Shape::Vision,
        reads: &[CLASSIFY_OUT],
        writes: &[VISION_OUT],
        // The same: measured 0.974 between two identical runs of one page.
        resumable: true,
    },
    Phase {
        kind: Kind::Verify,
        shape: Shape::Vision,
        reads: &[VISION_OUT, Artefact { path: "phases/confidence.json", note: "`00280`'s per-page confidence" }],
        writes: &[Artefact { path: "phases/verified.json", note: "what was written, checked against the page" }],
        resumable: true,
    },
    Phase {
        kind: Kind::Repair,
        shape: Shape::Vision,
        reads: &[Artefact { path: "phases/review/", note: "the reader's own pointers, `00298`" }],
        writes: &[Artefact { path: "phases/repaired/", note: "the repaired edition, and the gaps closed" }],
        resumable: true,
    },
    // Summarise runs here, after every served phase, so the text model loads once at the end
    // (`00304` step 3 — see the `Kind::Summarise` declaration for the dependency argument).
    Phase {
        kind: Kind::Summarise,
        shape: Shape::Text,
        reads: &[
            CLASSIFY_OUT,
            Artefact { path: "chunks_adoc/", note: "one AsciiDoc file per map entry, `crates/chunk`" },
            Artefact { path: "chunks_md/", note: "the derived markdown the chat and the index read" },
        ],
        writes: &[Artefact { path: "summaries/summary.json", note: "every chapter's summary and the document's" }],
        // **False, and it is the measured fact of `00215`:** one request per chapter, 300 s timeout,
        // no retry, no resume — so a restart redoes every section. The phases around it make each
        // other phase resumable; this one is the reason `00274` exists.
        resumable: false,
    },
    Phase {
        kind: Kind::Assemble,
        shape: Shape::None,
        reads: &[Artefact { path: "phases/repaired/", note: "the repaired chapters" }],
        writes: &[Artefact { path: "book/", note: "cover, index, preface and the chapters in order, `00293`" }],
        resumable: true,
    },
];

/// The phase of one kind, or [`None`] when the kind is not in the list.
pub fn phase_of(kind: Kind) -> Option<&'static Phase> {
    PHASES.iter().find(|phase| phase.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phases_run_in_declaration_order() {
        let kinds: Vec<Kind> = PHASES.iter().map(|phase| phase.kind).collect();
        assert_eq!(kinds.len(), PHASES.len(), "every kind appears exactly once");
        assert!(kinds.windows(2).all(|pair| pair[0] < pair[1]), "the order is the phase order");
    }

    #[test]
    fn the_free_phases_hold_nothing_and_the_rest_hold_a_leg() {
        let free: Vec<Kind> = PHASES
            .iter()
            .filter(|phase| !phase.shape.loads_something())
            .map(|phase| phase.kind)
            .collect();
        assert_eq!(free, vec![Kind::Classify, Kind::Assemble]);
    }

    #[test]
    fn only_the_summarising_leg_resumes_nothing() {
        let stuck: Vec<Kind> = PHASES
            .iter()
            .filter(|phase| !phase.resumable)
            .map(|phase| phase.kind)
            .collect();
        assert_eq!(stuck, vec![Kind::Summarise], "`00215`'s leg is the one that cannot resume");
    }

    #[test]
    fn a_reader_names_the_shape_that_has_to_be_resident() {
        assert_eq!(shape_of(Reader::TextLayer), Shape::None);
        assert_eq!(shape_of(Reader::Ocr), Shape::Ocr);
        assert_eq!(shape_of(Reader::Structure), Shape::Structure);
        assert_eq!(shape_of(Reader::Vision), Shape::Vision);
    }

    #[test]
    fn the_served_shapes_are_the_endpoint_passes_and_they_name_what_they_evict() {
        // `00304`'s pass table (measured 2026-12-15): passes 4–8 hold the endpoint slot,
        // passes 1–3 are in-process and hold none. At shape grain that is
        // Structure/Vision/Text served, Ocr/None not — and the served non-resident legs
        // evict the resident text model, passes 4 and 6 in the table's own words.
        assert!(!Shape::None.served() && Shape::None.displaces().is_none());
        assert!(!Shape::Ocr.served() && Shape::Ocr.displaces().is_none(), "in process (`00284`)");
        assert!(Shape::Structure.served());
        assert_eq!(Shape::Structure.displaces(), Some(Shape::Text));
        assert!(Shape::Vision.served());
        assert_eq!(Shape::Vision.displaces(), Some(Shape::Text));
        assert!(Shape::Text.served());
        assert_eq!(Shape::Text.displaces(), None, "the resident evicts no named resident");
    }

    #[test]
    fn every_phase_says_what_it_reads_and_what_it_leaves() {
        for phase in PHASES {
            assert!(!phase.reads.is_empty(), "{:?} reads nothing", phase.kind);
            assert!(!phase.writes.is_empty(), "{:?} leaves nothing", phase.kind);
        }
    }
}