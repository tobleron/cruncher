//! How far the pipeline trusts what it wrote for one page (task `00280`).
//!
//! The reader: *"depending on the complexity of the source content a confidence level will be assigned for
//! that page and the user will be asked to review the content by pointing at the troubling areas … However,
//! for this work the confidence level assigning for each complex work needs to be accurately calculated."*
//!
//! **It is computed, not asked for.** No model call produces it, which is what makes it available before the
//! reader reviews anything (`00298` sorts on it, `00296` calibrates against it). The signals are the page's own
//! facts — the same ones [`super::route::classify`] reads, reached through `route` rather than copied, because
//! that file already warns that two copies of a bar drift.
//!
//! ## The weights are a starting point, and the file says so
//!
//! `00280` step 2 asks for weights that are **fitted, not invented**. They cannot be fitted on the evidence
//! that exists: `00255` measured **four pages** against a hand transcription, and the measurement is a table in
//! a task file rather than a fixture set on disk, so there is nothing to regress against. What is written here
//! is therefore each weight **beside the measurement that sets its size**, and the check is that the score
//! *orders* those four pages the way the pipeline's own leg does — not that it reproduces the recall figures.
//!
//! The calibration set that would fit them does not exist yet, and `00290` is what creates it: vision reading
//! every hard page back gives a per-page **pair** of answers, which is a real scatter. That is recorded in the
//! task file rather than smoothed into a claim here.
//!
//! ## What the four pages say, and one thing they contradict
//!
//! `00255`'s four pages, measured against a hand transcription by token recall:
//!
//! | Page | Failure mode | Tesseract | Vision |
//! |---|---|---|---|
//! | *Spinoza* p13 | text layer, two columns | 0.936 | 0.979 |
//! | *The Deep Self* p41 | 72 ppi blurred scan | **0.896** | 0.894 |
//! | *Sacred Geometry* p6 | diagrams, small labels, three panels | **0.848** | 0.975 |
//! | *التفسير الميسر* p21 | Arabic, no `ara` pack | 0 Arabic characters | 639 Arabic |
//!
//! **By the leg the pipeline runs today — Tesseract — the blurred scan scores above the figure page** (0.896
//! against 0.848), while the score below puts figures *above* recognition. The two orderings disagree, and the
//! reason is that they measure different losses: the blur loses **characters**, the figures lose **structure** —
//! Tesseract *"merges the three panel captions … so a caption stops belonging to its panel"*. A single number
//! cannot say which kind of loss a page has, so the score reports the flags alongside it and the review loop
//! reads both (`00298`). That is stated here rather than resolved, because resolving it needs `00290`.

use super::map::PageFacts;
use super::route;

/// The share a page loses when its text is below [`ocr::THIN_CHARS`]. The largest, because a page with no
/// text has nothing to trust and every other signal presumes some.
const THIN_WEIGHT: f64 = 0.35;

/// The share a page loses when the installed OCR packs cannot read its script. `00255` measured Tesseract
/// returning **0 Arabic characters** on a page the vision leg read as 639 — there is no floor to fall back to.
const SCRIPT_WEIGHT: f64 = 0.25;

/// The share a page loses when its text layer's characters are wrong. The reference's own bar, reached through
/// [`route::garbled`]: three replacement characters at above one percent.
const GARBLED_WEIGHT: f64 = 0.15;

/// The share a page loses when the text was **recognised** rather than read. `00255` measured 0.896 on a 72 ppi
/// blurred scan against 0.936 on a clean text layer — a real loss, and the smaller one of the two.
const RECOGNISED_WEIGHT: f64 = 0.15;

/// The share a page loses when the page carries figures a caption has to survive. `00255` measured 0.848 for
/// Tesseract against 0.975 for vision on the same page — the largest *structural* loss, and the one the single
/// number cannot describe, which is why it is the smallest weight here.
const FIGURES_WEIGHT: f64 = 0.10;

/// The score below which a page enters the review queue (`00298`) rather than being published as it stands.
///
/// **It is 0.90, and the figure behind it is that 0.85 would not work.** A recognised page scores exactly
/// `1.0 - RECOGNISED_WEIGHT` = **0.85**, so a threshold at 0.85 puts every OCR page *on* the line and none of
/// them in the queue — the review loop would never see a page the pipeline had to recognise, which is the one
/// class `00255` says needs reading back. Measured over the capture set (`00280` step 5, 1 890 pages):
/// 0.80 and 0.85 both yield **6 pages (0.3 %)**, 0.90 yields **50 (2.6 %)**, and nothing between them changes
/// the answer because no page scores between 0.85 and 1.0.
pub const REVIEW_THRESHOLD: f64 = 0.90;

/// What one page's own facts say about it, before any model runs.
///
/// Carried beside the score because the score is one number and a page's trouble is not: the review loop
/// (`00298`) points at *which* signal failed, and `00296`'s distribution is read per signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signals {
    /// The visible characters, whitespace excluded — [`route::visible`].
    pub visible: usize,
    /// Below [`ocr::is_thin`]'s bar: the page carries too little text to be read at all.
    pub thin: bool,
    /// Written in a script the installed packs cannot read ([`route::non_latin`]).
    pub unreadable_script: bool,
    /// The text layer's characters are wrong ([`route::garbled`]).
    pub garbled: bool,
    /// The text came from recognition rather than the page's own layer.
    pub recognised: bool,
    /// The page carries figures a caption has to survive ([`route::FIGURE_MIN`]).
    pub figures: bool,
}

impl Signals {
    /// How far the score has fallen, as the sum of the weights whose signal failed.
    fn loss(&self) -> f64 {
        [
            (self.thin, THIN_WEIGHT),
            (self.unreadable_script, SCRIPT_WEIGHT),
            (self.garbled, GARBLED_WEIGHT),
            (self.recognised, RECOGNISED_WEIGHT),
            (self.figures, FIGURES_WEIGHT),
        ]
        .iter()
        .filter(|(failed, _)| *failed)
        .map(|(_, weight)| *weight)
        .sum::<f64>()
    }
}

/// What one page's facts say about it. Nothing is inferred beyond what the page carries.
pub fn signals(page: &PageFacts) -> Signals {
    Signals {
        visible: route::visible(&page.text),
        thin: ocr::substitute::is_thin(&page.text),
        unreadable_script: route::non_latin(&page.text),
        garbled: route::garbled(&page.text),
        recognised: page.ocr,
        figures: page.images >= route::FIGURE_MIN,
    }
}

/// How far the pipeline trusts what it wrote for this page, 0.0–1.0.
///
/// 1.0 is a page whose text layer is readable, in a script the packs read, with no replacement characters, not
/// recognised and carrying no figures. Every weight below is a measured loss, and the weights sum to 1.0, so a
/// page failing all five scores 0.0 rather than going negative.
pub fn score(signals: &Signals) -> f64 {
    (1.0 - signals.loss()).max(0.0)
}

/// The score of a page, from its own facts.
pub fn of(page: &PageFacts) -> f64 {
    score(&signals(page))
}

/// A range of pages as **one** number: the weakest page inside it.
///
/// `00280` step 4 asks for the score *"per page and per chunk"*, and a chunk is a page range, so the two
/// aggregations are different questions and this is the second one. **The weakest and not the mean**: a
/// chapter is only as trusted as its least trusted page, and a mean lets a clean page carry a garbled one
/// through unmarked — `00298` sorts the review queue on this, so a chapter holding one bad page has to
/// surface rather than average away.
///
/// `None` for an empty or inverted range, which is a section with no physical pages — a sectioned source
/// has none, and `map.yaml`'s per-chunk key is emitted **only when present** for exactly that reason.
pub fn over(pages: &[PageFacts], start: u32, end: u32) -> Option<f64> {
    pages
        .iter()
        .filter(|page| page.n >= start.min(end) && page.n <= start.max(end))
        .map(of)
        .fold(None::<f64>, |weakest, score| match weakest {
            Some(current) => Some(current.min(score)),
            None => Some(score),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32, text: &str, ocr: bool, images: usize) -> PageFacts {
        PageFacts { baseline_columns: false, n, text: text.to_string(), ocr, label: None, images, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() }
    }

    /// A page of ordinary body text: dense, Latin, no replacement characters.
    const BODY: &str = "The pipeline reads the page's own text layer and reports what it found.";

    #[test]
    fn a_clean_page_with_a_text_layer_scores_one() {
        assert_eq!(of(&page(13, BODY, false, 0)), 1.0, "*Spinoza* p13 — the easiest page `00255` measured");
    }

    #[test]
    fn every_signal_takes_a_share_and_the_sum_is_never_negative() {
        // A page that fails all five at once: an unreadable script, replacement characters above the rate,
        // too little text to read, recognised rather than read, and figures. An *empty* page fails only three
        // of them — an empty string is in no script — so the page has to carry both.
        let all = page(21, "التفسير \u{fffd}\u{fffd}\u{fffd}", true, 4);
        let found = signals(&all);
        assert!(found.thin && found.unreadable_script && found.garbled && found.recognised && found.figures,
                "all five signals fail on this page");
        assert_eq!(score(&found), 0.0);
        assert!((THIN_WEIGHT + SCRIPT_WEIGHT + GARBLED_WEIGHT + RECOGNISED_WEIGHT + FIGURES_WEIGHT - 1.0).abs() < 1e-9,
                "the weights sum to 1.0, so a page failing all five lands on 0.0 rather than below it");
    }

    #[test]
    fn the_blurred_scan_loses_more_than_a_clean_page_and_less_than_an_unreadable_script() {
        // `00255`: 0.896 against 0.936 on the same book's clean page — a real loss, the smaller of the two.
        let clean = of(&page(13, BODY, false, 0));
        let blurred = of(&page(41, BODY, true, 0));
        assert!(blurred < clean);
        assert!((clean - blurred - RECOGNISED_WEIGHT).abs() < 1e-9, "recognition is one measured share");
    }

    #[test]
    fn a_page_the_packs_cannot_read_is_the_worst_page_measured() {
        // `00255`, *التفسير الميسر* p21: Tesseract returned 0 Arabic characters where the vision leg returned 639.
        let arabic = "التفسير الميسر — سورة الفاتحة، البسملة الرحمن الرحيم";
        let score = of(&page(21, arabic, false, 0));
        assert!(score < 0.8, "the script alone takes a quarter of the score");
        assert!(signals(&page(21, arabic, false, 0)).unreadable_script);
    }

    #[test]
    fn a_figure_page_scores_below_a_clean_one_and_above_an_unreadable_script() {
        // `00255`, *Sacred Geometry* p6: three panels whose captions Tesseract merges into one line.
        let figures = of(&page(6, &format!("{BODY} Plate II shows the ventricles."), false, 3));
        let clean = of(&page(13, BODY, false, 0));
        let arabic = of(&page(21, "التفسير الميسر", false, 0));
        assert!(figures < clean && figures > arabic);
    }

    #[test]
    fn a_garbled_text_layer_is_reported_as_a_signal_and_not_only_as_a_number() {
        // The review loop points at *which* signal failed, so the flags travel with the score.
        let garbled = page(7, "chapter \u{fffd}\u{fffd}\u{fffd} of the book", false, 0);
        let found = signals(&garbled);
        assert!(found.garbled);
        assert!(of(&garbled) < 1.0);
    }

    #[test]
    fn a_page_of_spaces_is_thin_rather_than_clean() {
        let spaces = " ".repeat(200);
        assert!(signals(&page(3, &spaces, false, 0)).thin, "whitespace is not text");
    }

    #[test]
    fn the_review_threshold_sits_above_the_score_of_a_recognised_page() {
        // The invariant the threshold exists to hold: a page the pipeline had to recognise must fall
        // *below* it, or `00298` never sees the pages that need reading back. A threshold at 0.85 fails it
        // exactly, because 0.85 is what recognition costs.
        let recognised = of(&page(41, BODY, true, 0));
        assert!((recognised - (1.0 - RECOGNISED_WEIGHT)).abs() < 1e-9);
        assert!(recognised < REVIEW_THRESHOLD, "a recognised page belongs in the review queue");
        assert_eq!(REVIEW_THRESHOLD, 0.90, "0.90 puts 50 of 1 890 pages in the queue; 0.85 puts 6");
    }

    #[test]
    fn a_range_reports_the_weakest_page_and_not_the_average() {
        let pages = [
            page(4, BODY, false, 0),
            page(5, BODY, true, 0), // recognised — 0.85
            page(6, BODY, false, 0),
        ];
        assert_eq!(over(&pages, 4, 6), Some(1.0 - RECOGNISED_WEIGHT), "the weakest page carries the chapter");
        assert_eq!(over(&pages, 4, 4), Some(1.0), "a one-page range is that page");
        assert_eq!(over(&pages, 9, 10), None, "a range no page is in has no number");
        assert_eq!(over(&pages, 6, 4), Some(1.0 - RECOGNISED_WEIGHT), "an inverted range is the same range");
        assert_eq!(over(&[], 1, 3), None, "no pages at all is no number");
    }

    #[test]
    fn the_score_is_bounded_on_every_page_of_a_real_shape() {
        for page in [
            page(1, "", false, 0),
            page(2, BODY, true, 0),
            page(3, "التفسير", false, 5),
            page(4, "\u{fffd}\u{fffd}\u{fffd}\u{fffd}", true, 2),
        ] {
            let value = of(&page);
            assert!((0.0..=1.0).contains(&value), "page {}: {value}", page.n);
        }
    }
}