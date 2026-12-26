//! **One element's own confidence** (task `00397`) — the figure a gate reads on a single element and not on the page
//! holding it.
//!
//! The reader, 2026-12-23 (question 5): a confidence figure **per element**, on the same **0.90** bar. Question 10
//! chose how it is computed: **both numbers — the element's own evidence agreement and the classifier's own score —
//! with the lower one deciding**, and both reported when they disagree.
//!
//! ## Why a page figure cannot serve, and the measurement behind it
//!
//! **26** of **527** pages sit between 0.50 and 0.80, and a page figure lumps good and bad elements together inside
//! them — so an element sitting in a page at 0.95 never opens a gate however wrong it is. The figure here is taken at
//! the element's own place: the element's tokens against the page's tokens **at that place**, which is
//! [`crate::agreement`]'s arithmetic narrowed to one element and not written a second time.
//!
//! ## The bar is reused and not copied
//!
//! [`REVIEW_THRESHOLD`] is `extract`'s own **0.90**, and `verify.rs` already carries the reason for reaching it rather
//! than naming a second number: two copies of a bar drift, and then two routes disagree about which pages qualify.
//!
//! ## Two gaps, recorded rather than papered over
//!
//! - **An element with no tokens carries no figure, and that is not a perfect one.** A drawn rule or an underline has
//!   nothing to compare — measured, **365** pages read **0** annotations of every kind — so [`evidence_for`] returns
//!   `None` and not the `1.0` [`crate::agreement::Agreement::coverage`] gives an empty side. The gate then **opens**, because no
//!   evidence that the element is right is the weakest case and not the strongest.
//! - **The classifier's own score was offered alone and passed over**, because it scores the classifier's own output —
//!   a bad region can score well — and the second classifier has never run, so there is no figure to compare against.
//!   It arrives here as an input and nothing in this module produces it.

use extract::engine::confidence::REVIEW_THRESHOLD;

use crate::agreement::agreement_tokens;
use crate::report::tokens;

/// **Two figures for one element**, and the one a gate reads.
///
/// **Both are carried, whichever is absent**, because the reader asked for the pair and not the verdict: a report that
/// shows only the lower number cannot tell a contested element from one the two readings agree on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementConfidence {
    /// **The element's own evidence agreement** — its tokens against the page's tokens at that place, as a share of
    /// the element's own count. `None` where the element carries no tokens to compare.
    pub evidence: Option<f64>,
    /// **The classifier's own score** for the region the element sits in. `None` where no region was returned, which
    /// is the case the crop falls back to the element's own box (`00398`).
    pub classifier: Option<f32>,
}

impl ElementConfidence {
    /// **The figure a gate reads** — the **lower** of the two (question 10), and `None` where neither exists.
    ///
    /// **Where one is absent the other decides**, and the absence is carried beside it, so a page can tell an element
    /// the two readings agree on from one only one reading spoke for.
    #[must_use]
    pub fn figure(&self) -> Option<f64> {
        let classifier = self.classifier.map(f64::from);

        match (self.evidence, classifier) {
            (Some(evidence), Some(score)) => Some(evidence.min(score)),
            (Some(evidence), None) => Some(evidence),
            (None, Some(score)) => Some(score),
            (None, None) => None,
        }
    }

    /// **Whether the two point a gate in opposite directions** — one under the bar and one at or above it.
    ///
    /// **This is the disagreement that changes an outcome**, and it is why the pair is reported rather than folded:
    /// under the bar a pass runs and above it stays shut, so a pair straddling the bar is read differently depending on
    /// which number is taken. A pair entirely on one side is reported as agreeing and no choice turns on it.
    #[must_use]
    pub fn crosses_the_bar(&self) -> bool {
        let Some(figure) = self.figure() else {
            return false;
        };

        let below = figure < REVIEW_THRESHOLD;

        [self.evidence, self.classifier.map(f64::from)]
            .into_iter()
            .flatten()
            .any(|side| (side < REVIEW_THRESHOLD) != below)
    }

    /// **Whether a pass runs on this element** — the figure under the bar (question 5), **or no figure at all**.
    ///
    /// **The empty case opens the gate**, and the reason is written here rather than left to a reader: an element with
    /// nothing to compare has no evidence that it is right, which is the weakest case and not the strongest, so it is
    /// the one a reading is for.
    #[must_use]
    pub fn opens_the_gate(&self) -> bool {
        self.figure().is_none_or(|figure| figure < REVIEW_THRESHOLD)
    }
}

/// **The element's own evidence figure** — its tokens against the page's tokens at that place.
///
/// **The element is the claim and the page is the evidence**, so the share is taken over the element's own count: how
/// much of what the pipeline holds for this element the page itself carries. The tokeniser is
/// [`crate::report::tokens`] and the arithmetic is [`agreement_tokens`], both taken and not rewritten, so an element
/// figure and a page figure cannot disagree about what a token is.
///
/// `None` where the element carries no tokens — see the module header.
#[must_use]
pub fn evidence_for(element: &str, place: &str) -> Option<f64> {
    let element_tokens = tokens(element);
    if element_tokens.is_empty() {
        return None;
    }

    let figures = agreement_tokens(&element_tokens, &tokens(place));

    Some(figures.coverage())
}

/// **Both figures for one element**, the evidence taken from the page and the classifier's score passed in.
#[must_use]
pub fn for_element(element: &str, place: &str, classifier: Option<f32>) -> ElementConfidence {
    ElementConfidence {
        evidence: evidence_for(element, place),
        classifier,
    }
}

#[cfg(test)]
mod tests {
    use super::{ElementConfidence, evidence_for, for_element};
    use extract::engine::confidence::REVIEW_THRESHOLD;

    /// **An element the page carries in full scores a whole figure**, and both numbers are carried beside it.
    #[test]
    fn an_element_the_page_carries_in_full_scores_whole() {
        let figures = for_element("coefficient of friction", "The coefficient of friction of the surface", Some(0.95));

        assert_eq!(figures.evidence, Some(1.0));
        assert_eq!(figures.classifier, Some(0.95));
        assert!(!figures.crosses_the_bar(), "both sit above the bar");
    }

    /// **The lower of the two decides** (question 10), so a well-scored region does not lift a weak element.
    #[test]
    fn the_lower_of_the_two_is_the_figure() {
        let figures = ElementConfidence {
            evidence: Some(0.98),
            classifier: Some(0.42),
        };

        // **The widening is written out**, because `f32` 0.42 is not `f64` 0.42 and the figure is the widened one.
        assert_eq!(figures.figure(), Some(f64::from(0.42_f32)));
        assert!(figures.opens_the_gate(), "the weak reading opens the gate");
        assert!(figures.crosses_the_bar(), "the pair straddles the bar and is reported");
    }

    /// **An element with no tokens carries no figure, and that is not a perfect one.** A drawn rule has nothing to
    /// compare, so it does not inherit the `1.0` an empty side gives.
    #[test]
    fn an_element_with_no_tokens_carries_no_figure() {
        assert_eq!(evidence_for("───", "the page carries a drawn rule"), None);
        assert_eq!(
            evidence_for("", "any words at all"),
            None,
            "an empty element is not the page's whole text"
        );
    }

    /// **A drawn rule opens the gate**, because no evidence that it is right is the weakest case and not the strongest.
    #[test]
    fn an_element_with_nothing_to_compare_opens_the_gate() {
        let figures = for_element("───", "a rule drawn across the page", None);

        assert_eq!(figures.figure(), None);
        assert!(figures.opens_the_gate());
        assert!(!figures.crosses_the_bar(), "nothing to disagree about");
    }

    /// **Where one figure is absent the other decides**, and the absence is carried beside it.
    #[test]
    fn where_one_figure_is_absent_the_other_decides() {
        let only_classifer = ElementConfidence { evidence: None, classifier: Some(0.55) };
        let only_evidence = ElementConfidence { evidence: Some(0.75), classifier: None };

        assert_eq!(only_classifer.figure(), Some(f64::from(0.55_f32)));
        assert_eq!(only_evidence.figure(), Some(0.75));
        assert!(only_classifer.opens_the_gate());
        assert!(only_evidence.opens_the_gate());
    }

    /// **A pair entirely on one side of the bar agrees**, so no choice turns on which number is taken.
    #[test]
    fn a_pair_on_one_side_of_the_bar_is_not_a_disagreement() {
        let above = ElementConfidence { evidence: Some(0.97), classifier: Some(0.93) };
        let below = ElementConfidence { evidence: Some(0.40), classifier: Some(0.60) };

        assert!(!above.crosses_the_bar());
        assert!(!below.crosses_the_bar());
        assert!(!above.opens_the_gate());
        assert!(below.opens_the_gate());
    }

    /// **The bar is `extract`'s own and not a second copy**, so two routes cannot disagree about which elements qualify.
    #[test]
    fn the_bar_is_the_one_the_page_route_reads() {
        assert_eq!(REVIEW_THRESHOLD, 0.90);

        let at_the_bar = ElementConfidence { evidence: Some(REVIEW_THRESHOLD), classifier: None };
        let under_the_bar = ElementConfidence { evidence: Some(REVIEW_THRESHOLD - 0.01), classifier: None };

        assert!(!at_the_bar.opens_the_gate(), "the bar is a floor and an element at it stays shut");
        assert!(under_the_bar.opens_the_gate());
    }
}