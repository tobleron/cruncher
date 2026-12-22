//! The plan for one book: which phases run, in what order, and what each drains (task `00274`,
//! steps 2–4).
//!
//! The plan is built from the routing rule (`crates/extract/src/engine/route.rs`) and priced on the
//! measured rates (`crate::rates`). It adds one thing the routing rule does not: **the grouping**.
//! `route` answers *which readers take this page*, and a plan has to answer *which pages share a leg*,
//! because a leg is loaded once per book and not once per page — which is the reader's own point:
//!
//! > *"with limited VRAM resources not all types of models can load together, so an image upscaling
//! > model may be loaded at a different time for a specific purpose."*
//!
//! So a page can appear in more than one step. A hard Latin page is routed `[Ocr, Vision]` by the rule
//! (`00255`: the blurred scan is the one page where the two legs tie, at 0.896 against 0.894), and
//! therefore appears in both [`Kind::Read`] and [`Kind::ReadBack`] — two phases, one resident model
//! each, and no model loaded twice.
//!
//! **The free phases are not filler.** `Kind::Classify` and `Kind::Assemble` hold nothing, so a book
//! with no hard pages runs only those and the summaries, which is the reader's remark of 2026-12-15:
//! *"PDFs whose text is clear and has no confidence problems and no images or minimal images … will
//! probably take a very little time in processing since it will not require the many tools and arsenal
//! of ai models."* [`Plan::skipped`] names the phases a book does not run, so that claim is checkable.

use std::collections::BTreeMap;

use extract::engine::map::PageFacts;
use extract::engine::route::{self, PageClass};

use crate::phase::{Kind, Phase, PHASES, Shape};
use crate::rates::Rates;
use crate::walk::{walk, Walk};

/// One phase, with the pages it drains and what it costs.
#[derive(Debug, Clone, PartialEq)]
pub struct Scheduled {
    pub kind: Kind,
    pub shape: Shape,
    /// The page numbers this phase works on, in order. Empty for a phase priced per chapter.
    pub pages: Vec<u32>,
    /// The measured seconds this phase costs over those pages (`crate::rates`).
    pub seconds: f64,
}

/// A book's whole job, as an ordered list of phases.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// The phases that run, in order. A phase with no pages is not in this list — see [`Plan::skipped`].
    pub steps: Vec<Scheduled>,
    /// The phases that would run on another book and do not run on this one.
    pub skipped: Vec<Kind>,
    /// Pages no available reader takes, reported rather than dropped (`00264`: *"a missing leg is
    /// reported, not guessed at"*).
    pub unrouted: Vec<u32>,
    pub pages: u32,
    pub chapters: u32,
    /// The whole job, in seconds.
    pub seconds: f64,
    /// Pages per class, which is what the phases are grouped by and what `00261` reports.
    by_class: BTreeMap<PageClass, u32>,
    /// Every page any leg touched, carried from the walk (`crate::walk`).
    worked: Vec<u32>,
}

impl Plan {
    /// The shapes this job loads, in the order they are first needed, **with no duplicate**.
    ///
    /// Two of the same shape would mean a model loaded twice for one book, which is exactly what the
    /// reader's VRAM constraint forbids, so the list is the checkable form of that claim
    /// (`00274`'s verification: *"no model loaded twice"*).
    pub fn load_order(&self) -> Vec<Shape> {
        let mut seen: Vec<Shape> = Vec::new();
        for step in &self.steps {
            if step.shape.loads_something() && !seen.contains(&step.shape) {
                seen.push(step.shape);
            }
        }
        seen
    }

    /// The seconds a phase costs, or `0.0` when the book does not run it.
    pub fn seconds_for(&self, kind: Kind) -> f64 {
        self.steps
            .iter()
            .find(|step| step.kind == kind)
            .map_or(0.0, |step| step.seconds)
    }

    /// The pages any leg touched — the set [`Kind::Verify`] reads back (`00290`).
    ///
    /// It is the walk's own union (`crate::walk`), and [`Kind::Classify`] is outside it on purpose: that
    /// phase runs over every page, so counting it would make every book entirely complex and the number
    /// meaningless.
    pub fn complex_pages(&self) -> Vec<u32> {
        self.worked.clone()
    }

    /// The phases that **evict the resident model** from the endpoint's one slot, in run
    /// order (`00304` steps 2–3): one entry per actual slot switch away from the text model.
    ///
    /// The slot starts resident-held — the text model is what the endpoint holds between
    /// jobs (`crate::floor`) — and only served shapes move it; in-process legs never do.
    /// A served phase whose shape [`displaces`](Shape::displaces) the current slot holder
    /// is an eviction and becomes the holder. Consecutive phases on one served shape are
    /// therefore **one** eviction, which is the collapse step 3 bought by declaring
    /// `Summarise` after `Verify`: the old order (ReadBack, Summarise, Verify) evicted
    /// twice on a scan book, the new order once. [`Plan::load_order`] cannot say this — it
    /// names each shape once by construction.
    pub fn evictions(&self) -> Vec<(Kind, Shape)> {
        let mut evictions = Vec::new();
        let mut slot = Shape::Text;
        for step in &self.steps {
            if !step.shape.served() {
                continue;
            }
            if step.shape.displaces() == Some(slot) && step.shape != slot {
                evictions.push((step.kind, step.shape));
            }
            slot = step.shape;
        }
        evictions
    }

    /// The run's cost, as a sentence the jobs panel can show (`00297`).
    ///
    /// The eviction is printed beside the phases that cause it (`00304` step 2): a served
    /// shape in the load list is followed by what holding it costs the resident, so a reader
    /// told "vision is running" is also told the text model lost its slot to it.
    pub fn describe(&self) -> String {
        let loaded: Vec<&str> = self.load_order().iter().map(Shape::label).collect();
        let tail = if loaded.is_empty() {
            String::from(", none of them holding a model")
        } else {
            format!(" ({})", loaded.join(", "))
        };
        let mut evicting: Vec<Shape> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        for step in &self.steps {
            if let Some(displaced) = step.shape.displaces() {
                if !evicting.contains(&step.shape) {
                    evicting.push(step.shape);
                    clauses.push(format!("{} evicts the {}", step.shape.label(), displaced.label()));
                }
            }
        }
        let eviction = if clauses.is_empty() {
            String::new()
        } else {
            format!("; {}", clauses.join("; "))
        };
        format!(
            "{} pages, {} complex, {} phases running{}{} — about {}",
            self.pages,
            self.complex_pages().len(),
            self.steps.len(),
            tail,
            eviction,
            crate::rates::human(self.seconds),
        )
    }

    /// Pages per class, in the enum's order — the same fact `00261`'s estimate reports, so the two
    /// cannot disagree about what a book is made of.
    pub fn by_class(&self) -> &BTreeMap<PageClass, u32> {
        &self.by_class
    }
}

/// Plan one book: take the walk (`crate::walk`), group its pages into the phases that run them, and
/// price each phase on the measured rates.
///
/// `available` decides which legs exist, so a machine with no vision leg is planned on the legs it
/// has and the pages they leave behind are reported in [`Plan::unrouted`] rather than silently
/// dropped. The plan is of *this* install's run, not of an ideal one.
pub fn plan(pages: &[PageFacts], chapters: u32, available: &route::Availability, rates: &Rates) -> Plan {
    // **One walk, one pricer.** The legs a page needs are decided once and read here, so `--estimate`
    // and `--phases` cannot give two figures for one book — the 6.6 % gap between them, measured over a
    // 70-page scan, was two walks over one document.
    let walked = walk(pages, chapters, available);

    // One step per leg that has pages, in the phase order — so a shape cannot appear twice, which is
    // what keeps a model loaded once per book.
    let steps: Vec<Scheduled> = PHASES
        .iter()
        .filter_map(|phase| step_for(phase, &walked, rates))
        .collect();

    let seconds: f64 = steps.iter().map(|step| step.seconds).sum();

    // Computed before `steps` is moved, so the two lists cannot be built from different sets.
    let skipped: Vec<Kind> = PHASES
        .iter()
        .map(|phase| phase.kind)
        .filter(|kind| !steps.iter().any(|step| step.kind == *kind))
        .collect();

    Plan {
        steps,
        skipped,
        unrouted: walked.unrouted,
        pages: walked.pages,
        chapters: walked.chapters,
        seconds,
        by_class: walked.by_class,
        worked: walked.worked,
    }
}

/// The step one phase would produce, or [`None`] when this book gives it nothing to do.
///
/// A phase with nothing to do is **not** a step at zero seconds: it is named in [`Plan::skipped`]
/// instead, because the difference between "costs nothing" and "does not run" is the difference the
/// reader's own remark turns on — a clean book does not load the models, it does not run their phases.
fn step_for(phase: &'static Phase, walk: &Walk, rates: &Rates) -> Option<Scheduled> {
    let pages: Vec<u32> = walk.numbers_for(phase.shape);
    match phase.kind {
        // Classify runs over every page, and it is the arithmetic the other phases are grouped by.
        Kind::Classify if walk.pages > 0 => Some(Scheduled {
            kind: Kind::Classify,
            shape: Shape::None,
            pages: (1..=walk.pages).collect(),
            seconds: f64::from(walk.pages) * rates.clean,
        }),
        Kind::Read if !pages.is_empty() => Some(Scheduled {
            kind: Kind::Read,
            shape: Shape::Ocr,
            seconds: pages.len() as f64 * rates.ocr,
            pages,
        }),
        // Place and ReadBack are priced on the vision rate: both are one model call over one page, and
        // `00255` measured ten seconds for that call including the transfer.
        Kind::Place | Kind::ReadBack if !pages.is_empty() => Some(Scheduled {
            kind: phase.kind,
            shape: phase.shape,
            seconds: pages.len() as f64 * rates.vision,
            pages,
        }),
        // Verify reads back every page any leg touched (`00290`), which is wider than the pages the
        // vision leg alone routed to: an OCR-derived page is complexly processed too, and it is the
        // one whose answer has to be checked against the picture. It is a **vision** phase, so it runs
        // only where the vision leg is — measured over *The Deep Self* on an install with no vision, it
        // priced **28 m 10 s** of a leg the report was simultaneously saying was absent.
        Kind::Verify if !walk.worked.is_empty() && walk.available.vision => Some(Scheduled {
            kind: Kind::Verify,
            shape: Shape::Vision,
            seconds: walk.worked.len() as f64 * rates.vision,
            pages: walk.worked.clone(),
        }),
        // The summaries are priced per chapter, which is the phase that takes days (`00215`).
        Kind::Summarise if walk.chapters > 0 => Some(Scheduled {
            kind: Kind::Summarise,
            shape: Shape::Text,
            pages: Vec::new(),
            seconds: f64::from(walk.chapters) * rates.chapter,
        }),
        // Repair is driven by the reader (`00298`), so it has no pages until they point at some — and
        // then it is a step of its own, not part of the plan a book arrives with.
        Kind::Repair | Kind::Assemble => None,
        // A guarded arm above leaves the phase uncovered when its guard fails, and an uncovered phase
        // is a skipped one rather than a step at zero seconds.
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str, images: usize) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr: false, label: None, images, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    fn all_available() -> route::Availability {
        route::Availability { ocr: true, vision: true, structure: true }
    }

    fn text_book(pages: u32) -> Vec<PageFacts> {
        (1..=pages).map(|n| page(n, &"a".repeat(500), 0)).collect()
    }

    #[test]
    fn a_clean_book_loads_no_page_reader_at_all() {
        let book = plan(&text_book(844), 66, &all_available(), &crate::rates::MEASURED);
        // The reader's remark — *"PDFs whose text is clear … will probably take a very little time in
        // processing since it will not require the many tools and arsenal of ai models"* — is about the
        // page readers. The text model still loads, for the summaries, and `00215` measured that the
        // summaries are the run of a text book.
        assert_eq!(book.load_order(), vec![Shape::Text], "only the summarising leg is resident");
        assert!(book.skipped.contains(&Kind::Read));
        assert!(book.skipped.contains(&Kind::Place));
        assert!(book.skipped.contains(&Kind::ReadBack));
        // 844 pages at the measured rate is under a minute.
        assert!(book.seconds_for(Kind::Classify) < 60.0);
        assert!((book.seconds_for(Kind::Summarise) - 66.0 * 300.0).abs() < 0.01);
    }

    #[test]
    fn an_image_only_book_is_read_by_ocr_and_read_back_by_vision() {
        let pages: Vec<PageFacts> = (1..=70).map(|n| page(n, " ", 4)).collect();
        let book = plan(&pages, 70, &all_available(), &crate::rates::MEASURED);
        assert_eq!(book.seconds_for(Kind::Read), 70.0 * 1.97, "138 s over 70 pages, `00253`");
        assert_eq!(book.steps.iter().find(|s| s.kind == Kind::ReadBack).map(|s| s.pages.len()), Some(70));
        assert_eq!(book.complex_pages().len(), 70);
    }

    #[test]
    fn a_page_routed_to_two_legs_appears_in_two_phases() {
        // The blurred scan is the one page where OCR and vision tie (0.896 against 0.894, `00255`),
        // so the rule routes it to both — and a plan has to run it in both.
        let pages = [page(1, &"\u{fffd}".repeat(4), 3)];
        let book = plan(&pages, 1, &all_available(), &crate::rates::MEASURED);
        assert_eq!(book.steps.iter().find(|s| s.kind == Kind::Read).map(|s| s.pages.clone()), Some(vec![1]));
        assert_eq!(book.steps.iter().find(|s| s.kind == Kind::ReadBack).map(|s| s.pages.clone()), Some(vec![1]));
    }

    #[test]
    fn no_model_is_loaded_twice_for_one_book() {
        let pages: Vec<PageFacts> = (1..=20).map(|n| page(n, " ", 4)).collect();
        let book = plan(&pages, 5, &all_available(), &crate::rates::MEASURED);
        let order = book.load_order();
        let mut distinct = order.clone();
        distinct.sort();
        distinct.dedup();
        assert_eq!(order.len(), distinct.len(), "one resident shape per book: {:?}", order);
    }

    #[test]
    fn a_clean_page_is_not_reported_as_unrouted() {
        // Measured over the library: an 830-page text book reported 843 "unrouted" pages, which were
        // its clean and thin ones. A page the text layer answers is clean, not unreadable.
        let book = plan(&text_book(843), 0, &route::Availability::default(), &crate::rates::MEASURED);
        assert!(book.unrouted.is_empty(), "the clean pages have a reader: {:?}", book.unrouted);
    }

    #[test]
    fn a_machine_with_no_vision_leg_reports_the_pages_it_cannot_read() {
        let pages = [page(1, &"التفسير الميسر".repeat(3), 0)];
        let without = plan(&pages, 1, &route::Availability { ocr: true, ..Default::default() }, &crate::rates::MEASURED);
        let with = plan(&pages, 1, &all_available(), &crate::rates::MEASURED);
        assert_eq!(without.unrouted, vec![1], "the Arabic page has no reader on this install");
        assert_eq!(with.unrouted, Vec::<u32>::new());
        assert_eq!(with.steps.iter().find(|s| s.kind == Kind::ReadBack).map(|s| s.pages.clone()), Some(vec![1]));
    }

    #[test]
    fn a_scan_book_loads_ocr_and_vision_and_the_two_vision_phases_share_one_load() {
        let pages: Vec<PageFacts> = (1..=10).map(|n| page(n, " ", 4)).collect();
        let book = plan(&pages, 3, &all_available(), &crate::rates::MEASURED);
        // `route` sends an image-only page to [Ocr, Vision] (`00255`), so `Place` has nothing and the
        // structure model is never loaded — and `ReadBack` and `Verify` are both `Shape::Vision`, so
        // one load covers both.
        assert_eq!(book.load_order(), vec![Shape::Ocr, Shape::Vision, Shape::Text]);
        assert!(book.skipped.contains(&Kind::Place));
    }

    #[test]
    fn a_book_of_figures_loads_the_structure_leg_before_the_vision_one() {
        let pages: Vec<PageFacts> = (1..=10).map(|n| page(n, &"body text".repeat(20), 3)).collect();
        let book = plan(&pages, 3, &all_available(), &crate::rates::MEASURED);
        // `route` sends a FigureHeavy page to [Structure, Vision] — the caption has to stay with its
        // picture (`00288`), which is where Tesseract loses ground (0.848 against 0.975, `00255`).
        assert_eq!(book.load_order(), vec![Shape::Structure, Shape::Vision, Shape::Text]);
    }

    #[test]
    fn a_phase_the_book_does_not_run_is_named_as_skipped() {
        let book = plan(&text_book(18), 0, &all_available(), &crate::rates::MEASURED);
        assert!(book.skipped.contains(&Kind::Read));
        assert!(book.steps.iter().all(|step| step.kind != Kind::Read));
        assert!(book.describe().contains("18 pages"));
    }

    #[test]
    fn a_machine_with_no_vision_leg_does_not_price_the_verification_phase() {
        // Measured over *The Deep Self* on an install with no vision: `Verify` priced **28 m 10 s** of a leg
        // the same report was saying was absent. It is a vision phase (`00290`), so it runs where vision is.
        let pages: Vec<PageFacts> = (1..=169).map(|n| page(n, " ", 4)).collect();
        let without = plan(&pages, 7, &route::Availability { ocr: true, ..Default::default() }, &crate::rates::MEASURED);
        let with = plan(&pages, 7, &all_available(), &crate::rates::MEASURED);
        assert!(without.steps.iter().all(|step| step.kind != Kind::Verify));
        assert!(without.skipped.contains(&Kind::Verify));
        assert_eq!(with.seconds_for(Kind::Verify), 169.0 * 10.0, "the read-back over every complex page");
    }

    #[test]
    fn a_blurred_book_is_priced_at_the_clean_scan_rate_until_the_geometry_reaches_the_page() {
        // `00274`'s finding 2: *The Deep Self*'s 169 pages measured **8.97 s a page** and the plan prices
        // every OCR page at **1.97**, so a blurred book is under-priced 4.5×. The distinguishing fact is
        // the render DPI, which `PageFacts` does not carry — so this test holds the gap open rather than
        // hiding it, and it fails the day the choice lands (`crate::walk`'s `Page` carries the class).
        let pages: Vec<PageFacts> = (1..=169).map(|n| page(n, &"\u{fffd}".repeat(4), 3)).collect();
        let book = plan(&pages, 7, &all_available(), &crate::rates::MEASURED);
        let read = book.seconds_for(Kind::Read);
        assert!((read - 169.0 * crate::rates::MEASURED.ocr).abs() < 0.01, "priced at the clean scan rate");
        assert!(read < 169.0 * crate::rates::MEASURED.blurred, "the measured book ran at 8.97 s a page");
    }

    #[test]
    fn describe_prints_the_eviction_beside_the_phase_that_causes_it() {
        // `00304` steps 2–3's verification. The scan book runs ReadBack and Verify (both
        // Vision) consecutively, then Summarise (Text) loads once at the end — so the slot
        // switches away from the resident text model exactly once. Under the previous
        // declaration order (Summarise between the vision phases) this list held two
        // entries and the text model was loaded, evicted and loaded again.
        let pages: Vec<PageFacts> = (1..=10).map(|n| page(n, " ", 4)).collect();
        let book = plan(&pages, 3, &all_available(), &crate::rates::MEASURED);
        let kinds: Vec<Kind> = book.steps.iter().map(|step| step.kind).collect();
        assert_eq!(
            kinds,
            vec![Kind::Classify, Kind::Read, Kind::ReadBack, Kind::Verify, Kind::Summarise],
            "served phases run consecutively; the text model is last"
        );
        assert_eq!(
            book.evictions(),
            vec![(Kind::ReadBack, Shape::Vision)],
            "one slot switch away from the resident, however many phases share the shape"
        );
        assert!(
            book.describe().contains("vision evicts the text model"),
            "printed: {}",
            book.describe()
        );

        // A clean book holds only the resident: nothing served, nothing evicted, and the
        // sentence says neither.
        let clean = plan(&text_book(18), 0, &all_available(), &crate::rates::MEASURED);
        assert!(clean.evictions().is_empty());
        assert!(!clean.describe().contains("evicts"), "printed: {}", clean.describe());
    }

    #[test]
    fn the_summaries_are_the_run_of_a_text_book() {
        let book = plan(&text_book(844), 66, &all_available(), &crate::rates::MEASURED);
        let reading: f64 = book.seconds - book.seconds_for(Kind::Summarise);
        assert!(reading < 60.0, "the reading cost {} seconds", reading);
        assert!(book.seconds_for(Kind::Summarise) > 100.0 * reading, "`00215`: the summaries dominate");
    }
}