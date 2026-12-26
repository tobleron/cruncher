//! **One figure per element, over every scope** (task `00397`, step 4).
//!
//! [`crate::element`] computes the figure for one element at one place. This is the report that takes it over the
//! **20** elements and the **5** classes of the look — **25** scopes — and publishes it as measured, so Gate B of the
//! model pass reads a number and not a claim.
//!
//! ## The two readings, per scope
//!
//! | side | what it is | where it comes from |
//! | --- | --- | --- |
//! | evidence | the share of the chapter's own copy of the element the book's pages carry | [`crate::element::evidence_for`] |
//! | classifier | the mean score of the layout model's regions labelled for it | [`extract::engine::layout::Region::score`] |
//!
//! and the figure is the **lower** of the two, which [`crate::element::ElementConfidence`] already decides and which
//! nothing here recomputes.
//!
//! ## The place is the chapter's page range, and it cannot be narrower
//!
//! **A chapter is the whole outline entry** and no line of it carries a page number, so the finest place an element's
//! tokens can be read against is the pages the chapter's own map entry claims. That is a fact of the data and not a
//! choice, and it is written here because it bounds the figure: a wide place carries more of any element, so the
//! evidence reading runs high and the reading that discriminates is the classifier's own score. The route publishes
//! both, so a reader can see which of the two moved a figure.
//!
//! ## Nothing carried is nothing measured, and the gate opens on it
//!
//! Where a chapter carries **no** line of an element there is nothing to be wrong about, so both readings are `None`
//! and [`Scope::opens_the_gate`] is true — the recorded pick [`crate`] carries for an element with no tokens. The
//! region count is still reported, because Gate A reads it and the two are different facts: the model labelled a place
//! and the chapter held nothing of it.
//!
//! ## The lines are the check's and not a second list
//!
//! [`crate::check::carried_lines`] runs each element's own detector over one line, and the five classes of the look come
//! off [`crate::check::Presentation`]'s own lines, so a report and a check cannot disagree about what an element is.
//! The label map is [`crate::page_side::labels_for`], the same table the page verdict reads.

use extract::PageText;

use crate::check;
use crate::element::ElementConfidence;
use crate::page_side;
use crate::report::tokens;

/// **Whether a scope is an element of the reader's guarantee or a class of the look.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One of the **20** elements the reader's guarantee names.
    Element,
    /// One of the **5** classes of the look — spacing, indentation, the runs the writer has not held apart.
    Presentation,
}

/// **One scope: the lines it holds, and the two readings of them.**
///
/// The same shape serves a chapter's own reading and an entry's, because [`weighted`] folds one into the other and a
/// second struct would carry the same fields twice.
#[derive(Debug, Clone, PartialEq)]
pub struct Scope {
    pub name: &'static str,
    pub kind: Kind,
    /// **How many lines carry it** — lines for an element, lines for a class of the look.
    pub instances: usize,
    /// **The weight the two figures are averaged over**: the tokens of those lines, so a chapter carrying four hundred
    /// bold lines is not outvoted by one carrying three.
    pub tokens: usize,
    /// **How many regions the layout model returned** for it over the pages.
    pub regions: usize,
    pub evidence: Option<f64>,
    pub classifier: Option<f32>,
}

impl Scope {
    /// **Both readings, as the figure is built from them.**
    #[must_use]
    pub fn confidence(&self) -> ElementConfidence {
        ElementConfidence { evidence: self.evidence, classifier: self.classifier }
    }

    /// **The figure a gate reads** — the lower of the two, and `None` where neither exists.
    #[must_use]
    pub fn figure(&self) -> Option<f64> {
        self.confidence().figure()
    }

    /// **Whether the two point a gate in opposite directions**, so the pair is reported rather than folded.
    #[must_use]
    pub fn crosses_the_bar(&self) -> bool {
        self.confidence().crosses_the_bar()
    }

    /// **Whether a pass runs on it** — the figure under the bar, **or no figure at all**.
    #[must_use]
    pub fn opens_the_gate(&self) -> bool {
        self.confidence().opens_the_gate()
    }

    /// **Gate A — the classification does not apply to the element**: the layout models returned no region for it, so it
    /// has no classified place.
    #[must_use]
    pub fn gate_a(&self) -> bool {
        self.regions == 0
    }

    /// **Gate B — the element's confidence is under the bar**, read per element and on the same `0.90` as the page's.
    #[must_use]
    pub fn gate_b(&self) -> bool {
        self.opens_the_gate()
    }

    /// **Whether the model pass runs on it.** When a gate opens the pass **runs** rather than being offered — the
    /// reader, 2026-12-23 — so this is the one figure the reader reads.
    #[must_use]
    pub fn runs_the_pass(&self) -> bool {
        self.gate_a() || self.gate_b()
    }
}

/// **One chapter's readings, over every scope**, against the pages its own map entry claims.
///
/// `from` and `to` are the book's own page numbers, both inclusive, and a range naming no page reads as no pages — the
/// reading [`page_side::over`] makes, taken here by position so a report and a page verdict cannot disagree about which
/// pages a chapter is.
#[must_use]
pub fn over(chapter: &str, pages: &[PageText], from: u32, to: u32) -> Vec<Scope> {
    let held = in_range(pages, from, to);

    // **The evidence, as the page's own text.** One reading for every scope, taken once, because the place is the same
    // for all 25 and re-tokenising it per scope would be 25 walks over the same pages.
    let place: String = held.iter().map(|page| page.text.as_str()).collect::<Vec<_>>().join("\n");
    let place_tokens = tokens(&place);

    let regions: Vec<&extract::engine::layout::Region> = held.iter().flat_map(|page| page.regions.iter()).collect();

    let looked = check::presentation(chapter);

    check::scopes()
        .into_iter()
        .map(|(name, element)| {
            let lines: Vec<&str> = if element {
                check::carried_lines(chapter, name)
            } else {
                looked.lines.get(name).map_or(Vec::new(), Clone::clone)
            };

            let carried = lines.join("\n");
            let carried_tokens = tokens(&carried);
            let labels = page_side::labels_for(name);
            let scores: Vec<f32> =
                regions.iter().filter(|region| labels.contains(&region.label.as_str())).map(|region| region.score).collect();

            // **Nothing carried is nothing measured** — see the module header.
            let measured = !lines.is_empty();

            Scope {
                name,
                kind: if element { Kind::Element } else { Kind::Presentation },
                instances: lines.len(),
                tokens: carried_tokens.len(),
                regions: scores.len(),
                evidence: measured.then(|| share(&carried_tokens, &place_tokens)),
                classifier: measured.then(|| mean_of(&scores)).flatten(),
            }
        })
        .collect()
}

/// **One entry, every scope** — each chapter's figure weighted by the tokens it was taken over.
///
/// **The weight is the tokens and not the chapters**, so a chapter carrying four hundred bold lines is not outvoted by
/// one carrying three, and the output is **one figure per scope** — the **25** the task names — and not one per chapter.
/// The order is [`check::scopes`]'s, so the rows are stable across runs.
#[must_use]
pub fn weighted(readings: &[Vec<Scope>]) -> Vec<Scope> {
    check::scopes()
        .into_iter()
        .map(|(name, element)| {
            let held: Vec<&Scope> =
                readings.iter().flat_map(|chapter| chapter.iter()).filter(|scope| scope.name == name).collect();

            let evidence: Vec<(f64, usize)> =
                held.iter().filter_map(|scope| scope.evidence.map(|figure| (figure, scope.tokens))).collect();
            let classifier: Vec<(f64, usize)> =
                held.iter().filter_map(|scope| scope.classifier.map(|score| (f64::from(score), scope.regions))).collect();

            Scope {
                name,
                kind: if element { Kind::Element } else { Kind::Presentation },
                instances: held.iter().map(|scope| scope.instances).sum(),
                tokens: held.iter().map(|scope| scope.tokens).sum(),
                regions: held.iter().map(|scope| scope.regions).sum(),
                evidence: weighted_mean(&evidence),
                // **The mean is taken in `f64` and carried as the model's own `f32`**, which is the same gap
                // [`crate::element`] records: `0.42` as an `f32` is not `0.42` as an `f64`.
                classifier: weighted_mean(&classifier).map(|taken| taken as f32),
            }
        })
        .collect()
}

/// **The share of one side's tokens the other carries**, over the element's own count — [`evidence_for`]'s arithmetic,
/// taken over a token run already read so the pages are not re-walked per scope.
fn share(element: &[String], place: &[String]) -> f64 {
    crate::agreement::agreement_tokens(element, place).coverage()
}

/// **The mean of a set of scores**, and `None` where the set is empty.
fn mean_of(scores: &[f32]) -> Option<f32> {
    if scores.is_empty() {
        return None;
    }

    Some(scores.iter().sum::<f32>() / scores.len() as f32)
}

/// **A weighted mean**, `None` where nothing carries weight.
fn weighted_mean(weights: &[(f64, usize)]) -> Option<f64> {
    let total: usize = weights.iter().map(|(_, weight)| *weight).sum();

    if total == 0 {
        return None;
    }

    let taken: f64 = weights.iter().map(|(figure, weight)| figure * *weight as f64).sum::<f64>() / total as f64;

    Some(taken)
}

/// **The pages one chapter's range names**, taken by position — the same reading [`page_side::over`] makes.
fn in_range(pages: &[PageText], from: u32, to: u32) -> Vec<&PageText> {
    pages
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            let number = u32::try_from(*index + 1).unwrap_or(u32::MAX);
            number >= from && number <= to
        })
        .map(|(_, page)| page)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use extract::engine::layout::Region;
    use page_side::fixture;

    /// **A tolerance on a figure**, so a test compares the arithmetic and not a rounded literal.
    ///
    /// **The tolerance is the `f32` grain and not `1e-9`**: a score widened from `f32` to `f64` sits `6e-8` off its own
    /// decimal at this magnitude, so a tighter tolerance compares a widened `f32` against an `f64` literal and fails on
    /// arithmetic that is right — the same gap [`crate::element`]'s tests write the widening out for.
    fn abs_close(taken: f64, expected: f64) -> bool {
        (taken - expected).abs() < 1.0e-6
    }

    fn region(label: &str, score: f32) -> Region {
        Region {
            label: label.to_string(),
            score,
            x: 0.0,
            y: 0.0,
            right: 0.0,
            bottom: 0.0,
            text: String::new(),
        }
    }

    fn page(number: u32, text: &str, regions: &[Region]) -> PageText {
        PageText { n: number, text: text.to_string(), regions: regions.to_vec(), ..fixture(&[], 0, 0, &[]) }
    }

    /// **Every scope is reported, 25 of them**, and an element the tables carry cannot go unmeasured.
    #[test]
    fn every_scope_is_reported() {
        let readings = over("= A Title\n\nthe *mass* is measured.\n", &[page(1, "A Title the mass is measured", &[])], 1, 1);

        assert_eq!(readings.len(), 25);
        assert_eq!(readings.iter().filter(|scope| scope.kind == Kind::Presentation).count(), 5);
    }

    /// **The element's own lines are what the figure is taken over**, so a chapter carrying nothing of an element
    /// carries no figure and opens the gate — the recorded pick.
    #[test]
    fn an_element_the_chapter_carries_nothing_of_carries_no_figure() {
        let readings = over("ordinary prose\n", &[page(1, "ordinary prose", &[])], 1, 1);

        let bold = readings.iter().find(|scope| scope.name == "bold").expect("bold is reported");

        assert_eq!(bold.instances, 0);
        assert_eq!(bold.evidence, None);
        assert_eq!(bold.classifier, None);
        assert!(bold.opens_the_gate(), "nothing was held, so nothing is measured and the pass runs");
    }

    /// **The evidence reading is the share of the chapter's own words the page carries** (`00397`, step 1).
    #[test]
    fn the_evidence_is_the_share_of_the_element_the_page_carries() {
        let chapter = "the *mass* is *five* kilograms.\n";
        let pages = [page(1, "the mass is five kilograms and the weight is measured", &[])];

        let readings = over(chapter, &pages, 1, 1);

        let bold = readings.iter().find(|scope| scope.name == "bold").expect("bold is reported");

        assert_eq!(bold.instances, 1, "one line carries the closed pairs");
        assert_eq!(bold.evidence, Some(1.0), "every word the chapter holds is on the page");
        assert_eq!(bold.tokens, 5, "the marks are not tokens");
    }

    /// **The classifier's score is the model's own, read off the regions labelled for that element** (`00397`, step 2),
    /// and `headings` takes both title labels because it is their union.
    #[test]
    fn the_classifier_score_is_read_off_the_regions_labelled_for_the_element() {
        let chapter = "= A Title\n\n=== A Sub-title\n";
        let pages = [page(1, "A Title A Sub-title", &[region("doc_title", 0.80), region("paragraph_title", 0.60)])];

        let readings = over(chapter, &pages, 1, 1);

        let titles = readings.iter().find(|scope| scope.name == "titles").expect("titles is reported");
        assert_eq!(titles.regions, 1);
        assert_eq!(titles.classifier, Some(0.80));

        let headings = readings.iter().find(|scope| scope.name == "headings").expect("headings is reported");
        assert_eq!(headings.regions, 2, "both title labels answer it");
        // **The mean is taken in the model's own `f32`**, so it is compared with a tolerance and not against a literal —
        // `0.80` and `0.60` averaged as `f32` give `0.70000005`, which is the same gap [`crate::element`] records.
        assert!(abs_close(f64::from(headings.classifier.expect("a score")), 0.70), "the mean of the two");
    }

    /// **An element no label answers has no region, so Gate A opens on it** — the classification does not apply.
    #[test]
    fn an_element_no_label_answers_opens_gate_a() {
        let readings = over("the *mass* is measured.\n", &[page(1, "the mass is measured", &[])], 1, 1);

        let bold = readings.iter().find(|scope| scope.name == "bold").expect("bold is reported");

        assert!(bold.gate_a(), "the layout model labels no region for it");
        assert!(!bold.gate_b(), "the evidence reading is whole, so Gate B stays shut");
    }

    /// **The lower of the two decides, and the pair straddling the bar is reported** (`00397`, step 3).
    #[test]
    fn the_lower_figure_decides_and_the_pair_is_reported() {
        let chapter = "= A Title\n";
        let pages = [page(1, "an unrelated page of prose about the mill", &[region("doc_title", 0.40)])];

        let readings = over(chapter, &pages, 1, 1);

        let titles = readings.iter().find(|scope| scope.name == "titles").expect("titles is reported");

        assert!(titles.evidence.is_some());
        assert_eq!(titles.classifier, Some(0.40));
        assert!(titles.figure().unwrap_or(1.0) < 0.90, "the lower of the two is the figure");
        assert!(titles.runs_the_pass());
    }

    /// **The weight is the tokens and not the chapters**, so a chapter carrying a great deal of an element is not
    /// outvoted by one carrying almost none (`00397`, step 4).
    #[test]
    fn the_entry_figure_is_weighted_by_the_tokens_and_not_by_the_chapters() {
        let heavy = Scope {
            name: "bold",
            kind: Kind::Element,
            instances: 1,
            tokens: 100,
            regions: 0,
            evidence: Some(0.50),
            classifier: None,
        };
        let light = Scope {
            name: "bold",
            kind: Kind::Element,
            instances: 1,
            tokens: 1,
            regions: 0,
            evidence: Some(1.00),
            classifier: None,
        };

        let entry = weighted(&[vec![heavy], vec![light]]);

        let bold = entry.iter().find(|scope| scope.name == "bold").expect("bold is reported");

        assert_eq!(bold.instances, 2);
        assert_eq!(bold.tokens, 101);
        assert!(abs_close(bold.evidence.expect("a figure"), 0.504_950_495_049_505), "the heavy chapter outweighs");
    }

    /// **The order is stable across runs**, because the rows are read by position.
    #[test]
    fn the_entry_report_keeps_the_order_of_the_two_tables() {
        let entry = weighted(&[vec![]]);

        assert_eq!(entry.len(), 25);
        assert_eq!(entry.iter().map(|scope| scope.name).take(20).collect::<Vec<_>>(), check::scopes().iter().map(|(name, _)| *name).take(20).collect::<Vec<_>>());
        assert_eq!(entry.iter().map(|scope| scope.name).skip(20).collect::<Vec<_>>(), check::PRESENTATION_CLASSES.to_vec());
    }
}
