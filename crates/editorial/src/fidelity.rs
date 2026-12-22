//! **The four figures the reader's definition names**, taken over one page of the original and the chapter written for
//! it (task `00296`, step 2).
//!
//! The reader, 2026-12-19: *"when I initially meant to measure how close is the asciidoc document to the original PDF, I
//! did not mean in terms of LOOK and LAYOUT, but I meant in terms of word accuracy resemblance and equation or number
//! resemblance. Why? Because any difference from the original author's written words means that the new copy is no
//! longer suitable for answers."* And, mid-turn: *"the ORDER of information matters."*
//!
//! | Figure | What it answers |
//! | --- | --- |
//! | [`Fidelity::whole`] | how much of the page reached the edition, furniture included — the figure the bar was set on |
//! | [`Fidelity::prose`] | the same over **the author's words**, the book's running heads set aside |
//! | [`Fidelity::numbers`] | the same over **the digits and equations alone** — the reader's second clause |
//! | [`Fidelity::order`] | how much of the page's **sequence** reached the edition |
//!
//! The four are computed over one tokenisation of each side, so they cannot disagree about what a token is — every one of
//! them runs through [`crate::agreement::agreement_tokens`] or [`crate::order::order_tokens`], and the arithmetic lives
//! in those two modules and nowhere here.
//!
//! ## Why `whole` is kept beside `prose` rather than replaced by it
//!
//! `whole` is the figure the bar was set on and the library was measured with (**48 of 2 305** pages under 0.95), so
//! replacing it would make the new figures incomparable with the old ones. Both are written, and the task file records
//! which one the bar reads.
//!
//! ## What is measured apart and what is not yet measured
//!
//! The reader's five layout classes — lists and indentation, quotations, italics and bold, images and captions, titles
//! and chapter names — are **not** in this module, and the reason is that four of them need a page fact and not page
//! text: the indent fragments, the style runs, the image count and the region labels all live on `extract::PageText` and
//! the layout-gated regions. [`crate::furniture`] covers the one they share (a picture the page is *designed* with is not
//! drift), and the five are recorded in `00296` as the next step with the fact each needs. **Quotations have no reader in
//! the tree at all** — `chunk::syntax::quote` is a writer with a test-only call site — so that class cannot be measured
//! until one exists, and is named here rather than silently omitted.

use crate::agreement::{agreement_tokens, Agreement};
use crate::furniture::{prose, Furniture};
use crate::order::{order_tokens, Order};

/// The four figures over one page against the chapter written for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fidelity {
    /// Every token of the page — the figure the bar was set on.
    pub whole: Agreement,
    /// The same, with the book's repeated furniture taken out of the original side.
    pub prose: Agreement,
    /// The same, over the tokens carrying a digit.
    pub numbers: Agreement,
    /// How much of the page's sequence reached the edition.
    pub order: Order,
}

/// **Measure one page against the chapter written for it.**
///
/// [`Furniture`] is passed in because furniture is a property of the whole book and not of a page, so the route reads
/// every page's text once before it measures any of them. An empty [`Furniture`] leaves [`Fidelity::prose`] equal to
/// [`Fidelity::whole`].
#[must_use]
pub fn measure(original: &str, edition: &str, furniture: &Furniture) -> Fidelity {
    let original_tokens = crate::report::tokens(original);
    let edition_tokens = crate::report::tokens(edition);

    let author_words = prose(original, furniture);
    let numbers_original: Vec<String> = digits(&original_tokens);
    let numbers_edition: Vec<String> = digits(&edition_tokens);

    Fidelity {
        whole: agreement_tokens(&original_tokens, &edition_tokens),
        prose: agreement_tokens(&author_words, &edition_tokens),
        numbers: agreement_tokens(&numbers_original, &numbers_edition),
        // **The author's words, not the page as printed** — the reader's order is the order of the information, and a
        // letter-spaced running head landing late in its chapter is not information out of order. Measured: the
        // page-as-printed figure read **0.0114** on *Science of Everyday Things*'s page 154 for that reason alone.
        order: order_tokens(&author_words, &edition_tokens),
    }
}

/// The tokens carrying a digit, on either side — the reader's equation-and-number clause.
fn digits(tokens: &[String]) -> Vec<String> {
    tokens
        .iter()
        .filter(|token| crate::report::numeric(token))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(head: &str, pages: usize) -> Vec<String> {
        (0..pages).map(|page| format!("{head}\nthe {page}th chapter speaks of {page} proofs")).collect()
    }

    /// **A page wholly carried reads complete on every figure** — nothing missing, nothing out of order.
    #[test]
    fn a_carried_page_is_complete_on_every_figure() {
        let page = "the plate of the cell and its caption below";
        let chapter = "an opening page, then the plate of the cell and its caption below, then the closing";
        let furniture = Furniture::of(&book("An Opening   Page", 8));

        let figures = measure(page, chapter, &furniture);

        assert_eq!(figures.whole.coverage(), 1.0);
        assert_eq!(figures.prose.coverage(), 1.0);
        assert_eq!(figures.numbers.coverage(), 1.0, "no digits, so nothing to lose");
        assert_eq!(figures.order.share(), 1.0);
    }

    /// **A page whose only loss is the running head** — the whole figure falls and the author's words do not, which is
    /// the reader's point about what the two figures mean.
    #[test]
    fn a_lost_running_head_moves_one_figure_and_not_the_other() {
        let pages = book("Sacred   Geometry   A   Treatise", 16);
        let furniture = Furniture::of(&pages);

        let figures = measure("Sacred   Geometry   A   Treatise", "the closing of the year", &furniture);

        assert!(figures.whole.coverage() < 1.0, "the head's words are absent from the edition");
        assert_eq!(figures.prose.coverage(), 1.0, "the head was furniture, so nothing of the prose is missing");
    }

    /// **The digits are measured apart** — a page that keeps every word and loses its exponent still has a weak number
    /// figure, which is the reader's second clause.
    #[test]
    fn an_exponent_lost_moves_the_numbers_figure_only() {
        let page = "the volume of the cube is 8 times the edge cubed";
        let chapter = "the volume of the cube is the edge cubed, with the closing of the year";

        let figures = measure(page, chapter, &Furniture::default());

        assert_eq!(figures.numbers.original, 1, "one digit on the page");
        assert!(figures.numbers.coverage() < 1.0, "the exponent did not reach the edition");
        assert!(figures.whole.coverage() > 0.5, "the words themselves are largely carried");
    }

    /// **A caption moved above its picture moves the order figure**, with the words themselves intact — the reader's own
    /// mis-representation, and the case the bag measure cannot see.
    #[test]
    fn a_moved_caption_moves_the_order_figure_only() {
        let page = "the plate of the cell and its caption below";
        let chapter = "an opening page, then its caption below, then the plate of the cell and the closing";

        let figures = measure(page, chapter, &Furniture::default());

        assert!(figures.order.share() < 1.0, "the caption now precedes the picture");
        assert_eq!(figures.whole.coverage(), 1.0, "every word still reached the edition");
    }

    /// **An empty page carries nothing to lose**, on every figure at once.
    #[test]
    fn an_empty_page_is_complete_on_every_figure() {
        let figures = measure("", "the river charter", &Furniture::default());

        assert_eq!(figures.whole.coverage(), 1.0);
        assert_eq!(figures.prose.coverage(), 1.0);
        assert_eq!(figures.numbers.coverage(), 1.0);
        assert_eq!(figures.order.share(), 1.0);
    }
}