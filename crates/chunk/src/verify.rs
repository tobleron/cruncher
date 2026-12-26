//! **Which pages the verification leg reads back** (task `00290`, step 1).
//!
//! `docs/Objectives.md` → *What "restored" means*, item 5: *"Every hard page is read back."* This module answers the
//! half of that which is arithmetic: **which pages are hard**. The reading itself is `cli::commands::read_back`,
//! the same split `00289` carries — the judgement here, the vision call there.
//!
//! ## The four signals are already computed, and this is a threshold over them
//!
//! `00290` step 1 names four kinds of page. Three of them are **weights in `00280`'s score**, not a second pass
//! over the page facts (`crates/extract`'s `engine::confidence`), so the set is a bar over a number the entry
//! already keeps:
//!
//! | `00290` step 1 names | where it lives |
//! |---|---|
//! | pages that were OCR'd | `RECOGNISED_WEIGHT` **0.15** — a recognised page scores at most **0.85** |
//! | pages whose text layer was thin | `THIN_WEIGHT` **0.35**, the largest weight there is |
//! | pages whose text layer was garbled | `GARBLED_WEIGHT` **0.15**, through `route::garbled` |
//! | pages a figure was redrawn for | the vectors `00289` wrote, read off `figures.tsv` |
//!
//! **The bar is `REVIEW_THRESHOLD`, 0.90, and it is reused rather than copied** — `confidence.rs` already warns
//! that two copies of a bar drift, and the figure behind it is that **0.85 would not work**: a recognised page
//! scores exactly `1.0 - 0.15` = **0.85**, so a bar at 0.85 puts every OCR page *on* the line and none of them in
//! the set, and the leg would never read back a page the pipeline had to recognise.
//!
//! ## One signal is not in the entry, and that is recorded rather than filled
//!
//! **Pages Docling read.** Measured 2026-12-19: `DATA_CRUNCHER_DOCLING_MODEL` names the layout model
//! (`docling-layout-heron`, reached through `crates/phases`' `Shape::Structure`) and **no artefact in an entry
//! carries which pages it touched**, so such a page joins the set only when its own score puts it there. Filling
//! the gap would mean re-deriving the leg's bookkeeping, and the score is the number the other three signals are
//! already weighed with — so the honest set is the smaller one, and this paragraph is where the difference lives.
//!
//! ## The two legs are disjoint, and that is why the set is small
//!
//! `00289` reads every **picture** the book cites — **91** of them over the carried entry. This leg reads back the
//! **pages**: **16 of 365** under the bar on the same entry, measured 2026-12-19, plus the pages a vector was drawn
//! for. A page carrying a photograph and a good text layer is in neither leg, which is the point: the vector pass
//! costs **94.6 s** and the reading **24.6 s** (`00289`, 2026-12-19), so the set earns its size by excluding what
//! the other leg already settled.

use extract::engine::confidence::REVIEW_THRESHOLD;

/// **Why one page is in the set** — a page can carry more than one, and the reasons are reported together because
/// the reader reviews the page once (`00298`).
#[derive(Debug, Clone, PartialEq)]
pub enum Reason {
    /// The page's own confidence sits under [`REVIEW_THRESHOLD`], with the score that put it there.
    Confidence(f64),
    /// `00289` drew a vector for this page, named by the vector's file.
    Vector(String),
    /// **The page was named by the caller** (`00399`), so the set is the caller's own list and not the score's.
    Named(u32),
}

impl Reason {
    /// **The reason's own name**, for the report — `confidence` or `vector`, so a printed set says why in one word.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Confidence(_) => "confidence",
            Self::Vector(_) => "vector",
            Self::Named(_) => "named",
        }
    }
}

/// **One page the verification leg reads back**, and every reason it is there.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// The page number, as `confidence.tsv` and the figure file names carry it.
    pub page: u32,
    /// Every reason this page is in the set, in the order [`set_of`] adds them.
    pub reasons: Vec<Reason>,
}

/// **The set** — the pages under the review bar and the pages a vector was drawn for, in page order, each carrying
/// every reason it has.
///
/// **A page appears once however many reasons it has.** The reading costs one call per page, so two entries for one
/// page would be two calls for one answer — the same deduplication `00289`'s route does over the pictures.
///
/// `confidence` is the entry's own per-page line and may be empty (an entry predating `00302`); `vectors` is
/// `(page, file)` for every vector `00289` wrote and is empty where the redraw ran over nothing. Either may be
/// empty; both empty gives an empty set, which the route reports as an empty run.
#[must_use]
pub fn set_of(confidence: &[(u32, f64)], vectors: &[(u32, String)]) -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();

    let add = |pages: &mut Vec<Page>, page: u32, reason: Reason| {
        match pages.iter_mut().find(|known| known.page == page) {
            Some(found) => found.reasons.push(reason),
            None => pages.push(Page { page, reasons: vec![reason] }),
        }
    };

    for (page, score) in confidence.iter().filter(|(_, score)| *score < REVIEW_THRESHOLD) {
        add(&mut pages, *page, Reason::Confidence(*score));
    }

    for (page, file) in vectors {
        add(&mut pages, *page, Reason::Vector(file.clone()));
    }

    pages.sort_by_key(|page| page.page);
    pages
}

/// **The set a named page list gives** (`00399`) — one page per number, in the order given, each carrying the reason
/// that it was named.
///
/// **The score and the vectors are not consulted**, because the caller has already decided what to read. The reader's
/// answer 13 bound a vision pass to the unexplained part only, and the unexplained part is named by measurement — so
/// the leg reads the pages it was pointed at and no others, and a page under the bar that was not named stays unread.
#[must_use]
pub fn set_of_named(pages: &[u32]) -> Vec<Page> {
    pages
        .iter()
        .map(|page| Page { page: *page, reasons: vec![Reason::Named(*page)] })
        .collect()
}

/// **The review queue** — the same pages [`set_of`] names under the same bar, **worst first**, so the reader's loop
/// (`00298`) starts on the page that most needs looking at.
///
/// **Two orders over one bar, and that is the point.** The reading leg walks a book from front to back, because a run
/// over an entry is a run over a book; the queue hands the reader one page at a time and wants the worst of them
/// first. `confidence.rs` warns that two copies of a bar drift, so the queue takes [`REVIEW_THRESHOLD`] rather than
/// naming a second number — the two routes cannot disagree about which pages qualify.
///
/// Equal scores keep **page order**, so the queue is deterministic: two runs over the same entry name the same first
/// page, and the reader can come back to a half-finished queue and find it where they left it.
///
/// An empty line gives an empty queue, which is an entry predating `00302` rather than a book with nothing wrong on it
/// — the route reports the two apart.
#[must_use]
pub fn review_queue(confidence: &[(u32, f64)]) -> Vec<(u32, f64)> {
    let mut queue: Vec<(u32, f64)> = confidence
        .iter()
        .filter(|(_, score)| *score < REVIEW_THRESHOLD)
        .copied()
        .collect();

    // Lowest score first, and page order between equals.
    queue.sort_by(|left, right| {
        left
            .1
            .partial_cmp(&right.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.0.cmp(&right.0))
    });

    queue
}

/// **The placeholder the read-back carries** where a page has nothing missing and nothing invented
/// (`llm::vision::READ_BACK`, line 2 and line 3).
pub const NONE: &str = "none";

/// **One page's read-back** — the three lines [`crate`] asks the endpoint for, and the three measures `00290` step 3
/// scores: agreement, missing content, invented content.
///
/// **An absent line is not `NONE`.** A page whose answer carried no `MISSING:` line has not agreed with anything;
/// [`Answer::agrees`] says so and the route reports it as an answer it could not read rather than as a clean page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    /// What the page actually says and shows, in the fifteen words the prompt asks for.
    pub what: String,
    /// What the page has that the written text omits, or [`NONE`].
    pub omits: String,
    /// What the written text claims that the page does not show, or [`NONE`].
    pub claims: String,
}

impl Answer {
    /// **Is a line the placeholder**, or its empty form — the answer to "has the page anything wrong with the text".
    fn none(value: &str) -> bool {
        value.trim().eq_ignore_ascii_case(NONE)
    }

    /// **Both failure lines arrived**, so the page's agreement means something.
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.omits.is_empty() && !self.claims.is_empty()
    }

    /// **The page agrees with the text written from it** — nothing missing and nothing invented, and both lines
    /// present to say so.
    #[must_use]
    pub fn agrees(&self) -> bool {
        self.complete() && Self::none(&self.omits) && Self::none(&self.claims)
    }

    /// **The text is missing something the page has.**
    #[must_use]
    pub fn omits_something(&self) -> bool {
        self.complete() && !Self::none(&self.omits)
    }

    /// **The text claims something the page does not show.**
    #[must_use]
    pub fn claims_something(&self) -> bool {
        self.complete() && !Self::none(&self.claims)
    }
}

/// **One answer line past any list marker the model added** — `2. MISSING: …` and `MISSING: …` are the same line,
/// and a dot inside the answer (`the 3.5 scale bar`) is not a marker.
///
/// `crate`-visible so [`crate::keypoints`] reads the same rule rather than carrying a copy: both legs ask the
/// endpoint for a labelled line and both have to survive a model that numbers it.
pub(crate) fn past_marker(line: &str) -> &str {
    let trimmed = line.trim();
    let (head, rest) = trimmed.split_once('.').unwrap_or(("", trimmed));

    if head.trim().parse::<u32>().is_ok() { rest.trim() } else { trimmed }
}

/// **The three lines out of one answer**, by their labels and not by their positions.
///
/// **A label has to open the line**, so an answer that writes `MISSING: what the page omits` does not have its
/// `WHAT` line answered by the `MISSING` one. The rest of the line after the first colon is the answer, so a model
/// that numbers its lines (`2. MISSING: the scale bar`) still comes back with the content, and a model that drops a
/// line leaves it empty rather than shifting the next line into its place.
#[must_use]
pub fn answer_of(answer: &str) -> Answer {
    let line_for = |label: &str| {
        answer
            .lines()
            .map(past_marker)
            .find(|line| line.to_uppercase().starts_with(label))
            .map(|line| line.split_once(':').map_or("", |(_, rest)| rest).trim().to_string())
            .unwrap_or_default()
    };

    Answer {
        what: line_for("WHAT"),
        omits: line_for("MISSING"),
        claims: line_for("INVENTED"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(n: u32) -> (u32, f64) {
        (n, 1.00)
    }

    /// **A page under the bar is in the set, carrying the score that put it there** — the reason is the number and
    /// not a flag, so the report can say how far under it is.
    #[test]
    fn a_page_under_the_bar_is_in_the_set_with_its_score() {
        let set = set_of(&[(1, 0.65), page(2)], &[]);

        assert_eq!(set.len(), 1, "only the low page is in the set, got {:?}", set);
        assert_eq!(set[0].page, 1);
        assert_eq!(set[0].reasons, vec![Reason::Confidence(0.65)]);
    }

    /// **A page exactly on the bar is not in the set.** The bar is `<`, not `<=`, and the difference is load
    /// bearing: a page scoring the threshold is the pipeline's own definition of trustworthy enough.
    #[test]
    fn a_page_on_the_bar_is_not_in_the_set() {
        let set = set_of(&[(1, REVIEW_THRESHOLD)], &[]);

        assert!(set.is_empty(), "a page at the bar stays out, got {:?}", set);
    }

    /// **A recognised page is in the set**, and this is the case `00280`'s threshold was written for: the score a
    /// recognised page reaches is `1.0 - RECOGNISED_WEIGHT`, which is **0.85** and sits under **0.90**.
    #[test]
    fn a_recognised_page_is_in_the_set() {
        let recognised = 1.0 - 0.15;

        let set = set_of(&[(41, recognised)], &[]);

        assert_eq!(set.len(), 1, "an OCR page must reach the set, got {:?}", set);
        assert!(set[0].reasons[0].name() == "confidence");
    }

    /// **A page carries both reasons when it is under the bar and has a vector** — one page, one reading, every
    /// reason reported with it.
    #[test]
    fn a_page_carries_both_reasons_when_it_has_both() {
        let set = set_of(&[(11, 0.80)], &[(11, "p00011-00.svg".to_string())]);

        assert_eq!(set.len(), 1, "one page, not two, got {:?}", set);
        assert_eq!(
            set[0].reasons,
            vec![Reason::Confidence(0.80), Reason::Vector("p00011-00.svg".to_string())]
        );
    }

    /// **A vector page is in the set with no confidence line for it** — the two sources are independent, and an
    /// entry predating `00302` still has figures to check.
    #[test]
    fn a_vector_page_is_in_the_set_without_a_confidence_line() {
        let set = set_of(&[], &[(7, "p00007-00.svg".to_string())]);

        assert_eq!(set.len(), 1, "got {:?}", set);
        assert_eq!(set[0].page, 7);
        assert_eq!(set[0].reasons, vec![Reason::Vector("p00007-00.svg".to_string())]);
    }

    /// **The set is in page order and carries no repeats**, whatever order the two sources arrive in.
    #[test]
    fn the_set_is_in_page_order_with_no_repeats() {
        let set = set_of(&[(30, 0.50), (3, 0.70)], &[(30, "p00030-00.svg".to_string())]);

        assert_eq!(set.iter().map(|entry| entry.page).collect::<Vec<u32>>(), vec![3, 30]);
    }

    /// **A named page is read whether or not the score put it there** (`00399`) — the pass covers what the caller
    /// named, so a page over the bar is read when it is on the list.
    #[test]
    fn a_named_page_is_in_the_set_whatever_its_score_is() {
        let set = set_of_named(&[365, 9]);

        assert_eq!(set.iter().map(|entry| entry.page).collect::<Vec<u32>>(), vec![365, 9], "the order given is kept");
        assert_eq!(set[0].reasons, vec![Reason::Named(365)]);
        assert_eq!(Reason::Named(365).name(), "named");
    }

    /// **An empty list names nothing**, so the leg falls through to the entry's own set rather than reading no pages
    /// and reporting a run.
    #[test]
    fn an_empty_page_list_names_no_pages() {
        assert!(set_of_named(&[]).is_empty());
    }

    /// **Nothing in, nothing out** — an entry predating `00302` with no redraw is an empty run, not a failure.
    #[test]
    fn an_empty_source_gives_an_empty_set() {
        assert!(set_of(&[], &[]).is_empty());
    }

    /// **The worst page comes first** — the order the reader's review is built on (`00298`, step 1).
    #[test]
    fn the_worst_page_heads_the_queue() {
        let queue = review_queue(&[(1, 0.70), (2, 0.40), (3, 0.95)]);

        assert_eq!(queue.iter().map(|entry| entry.0).collect::<Vec<u32>>(), vec![2, 1]);
        assert!(queue[0].1 < queue[1].1, "the lower score leads");
    }

    /// **A page on the bar is not queued**, under the same `<` as [`set_of`] — the two routes take the same pages.
    #[test]
    fn a_page_on_the_bar_is_not_queued() {
        assert!(review_queue(&[(7, REVIEW_THRESHOLD)]).is_empty());
    }

    /// **Equal scores keep page order**, so a queue repeated over the same entry names the same first page.
    #[test]
    fn equal_scores_keep_page_order() {
        let queue = review_queue(&[(30, 0.60), (3, 0.60)]);

        assert_eq!(queue.iter().map(|entry| entry.0).collect::<Vec<u32>>(), vec![3, 30]);
    }

    /// **The queue and the set carry the same pages** — the two orders of one bar, not two judgements.
    #[test]
    fn the_queue_and_the_set_name_the_same_pages() {
        let confidence = [(12, 0.50), (4, 0.85), (9, 0.99)];

        let set = set_of(&confidence, &[]);
        let queue = review_queue(&confidence);

        assert_eq!(set.len(), queue.len(), "the same pages, got {:?}", set);
        assert_eq!(set[0].page, 4, "the set keeps page order");
        assert_eq!(queue[0].0, 12, "the queue puts the worst first, 0.50 under 0.85");
    }

    /// **An empty line queues nothing** — an entry predating `00302`, reported by the route as lacking the line and
    /// not as a book with nothing wrong on it.
    #[test]
    fn an_empty_line_queues_nothing() {
        assert!(review_queue(&[]).is_empty());
    }

    /// **A clean page is the three lines with `none` twice**, and it is the only shape that counts as agreement.
    #[test]
    fn a_clean_page_agrees() {
        let answer = answer_of("WHAT: a beam, a fulcrum and a labelled lever.\nMISSING: none\nINVENTED: none");

        assert!(answer.agrees(), "the page agrees, got {:?}", answer);
        assert_eq!(answer.what, "a beam, a fulcrum and a labelled lever.");
    }

    /// **A page whose text omits something does not agree**, and the omission is what the report names.
    #[test]
    fn an_omission_is_not_agreement() {
        let answer = answer_of("WHAT: three labelled levers.\nMISSING: the fulcrum's scale bar\nINVENTED: none");

        assert!(!answer.agrees());
        assert!(answer.omits_something());
        assert!(!answer.claims_something());
        assert_eq!(answer.omits, "the fulcrum's scale bar");
    }

    /// **An invention is its own failure and not the same failure as an omission** — the two are counted apart
    /// because `00290` step 3 scores them apart.
    #[test]
    fn an_invention_is_counted_apart_from_an_omission() {
        let answer = answer_of("WHAT: a pendulum.\nMISSING: none\nINVENTED: a digital clock the page does not show");

        assert!(answer.claims_something());
        assert!(!answer.omits_something());
    }

    /// **A missing line is not the placeholder** — an unreadable answer does not pass as a clean page.
    #[test]
    fn a_dropped_line_is_not_agreement() {
        let answer = answer_of("WHAT: a pendulum.\nINVENTED: none");

        assert!(!answer.complete(), "one line is missing, got {:?}", answer);
        assert!(!answer.agrees());
        assert_eq!(answer.omits, "", "the absent line stays empty rather than inheriting the next one");
    }

    /// **A numbered line is read past its marker**, so a model that numbers its answers is still read.
    #[test]
    fn a_numbered_line_is_read_past_its_marker() {
        let answer = answer_of("1. WHAT: a pendulum.\n2. MISSING: the pivot\n3. INVENTED: none");

        assert_eq!(answer.what, "a pendulum.");
        assert_eq!(answer.omits, "the pivot");
    }

    /// **A dot inside the answer is not a marker**, so `the 3.5 scale bar` survives intact.
    #[test]
    fn a_dot_inside_an_answer_is_not_a_list_marker() {
        let answer = answer_of("MISSING: the 3.5 scale bar under the beam");

        assert_eq!(answer.omits, "the 3.5 scale bar under the beam");
    }
}