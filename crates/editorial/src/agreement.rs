//! **How close the edition is to the original** (task `00296`, step 1).
//!
//! The reader's claim needs a number behind it (`docs/Objectives.md`, quoted in the task): *"once an equivalent polished
//! markdown ebook is generated matching 100 % accuracy with the original then chatting with it will give ACCURATE
//! results."* This module is the arithmetic. The route that reads an entry is
//! [`cli`'s `commands::agreement`], and the split is the one `00290` carries — the judgement here, the reading
//! there.
//!
//! ## The three figures this module carries are the ones the step names
//!
//! `00296` step 1 named three, and the reader's redefinition added a fourth — the **order** of the information — which
//! is not a bag fact and lives in [`crate::order`]. [`crate::fidelity`] carries all four together.
//!
//! | `00296` step 1 names | the figure |
//! | --- | --- |
//! | content present | [`Agreement::present`] — tokens the original carries and the edition also carries |
//! | content absent | [`Agreement::missing`] — the original's tokens the edition does not carry |
//! | content invented | [`Agreement::added`] — the edition's tokens the original does not carry |
//!
//! and [`Agreement::coverage`] is present over the original's own count, the figure a reader reads as "how much of
//! the book reached the edition". `faithfulness` is the same numerator over the edition's count, which is the other
//! direction of the same fact: an edition that pads itself will hold a high coverage and a low faithfulness.
//!
//! ## The grain is the token, and it is the correction report's own tokeniser
//!
//! [`crate::report::tokens`] — every run of letters and digits, in any script, in document order — taken rather than
//! written a second time, so **an agreement figure and a correction count cannot disagree about what a token is**.
//! The reason the grain is the token and not the character is `report`'s, measured there: the pipeline reformats, so
//! a character comparison reports hundreds of differences that are formatting.
//!
//! ## A bag measure, and the measured reason it is not an alignment
//!
//! [`crate::difflib`] aligns, and an alignment costs **one cell per pair of tokens**. Measured over the stress
//! library's own chapters: *The Deep Self*'s largest chapter carries **82 339** tokens, which is **6 779 710 921**
//! cells; *Spinoza*'s largest is **5 663** (**32 069 569**); *Sacred Geometry*'s is **841** (**707 281**). The
//! alignment is therefore available on a booklet and not on this library, so the figure is a **bag** measure — how
//! much of each side's text the other side also holds — and the reason is written here rather than left to a reader
//! who will assume the alignment.
//!
//! **What the bag measure does not catch is order**, and two editions carrying the same tokens in a different order
//! score identically here. The reader, 2026-12-19: *"the ORDER of information matters … if a caption of an image in the
//! original ebook comes after the image, and in our asciidoc it comes before the image, that is a mis-representation."*
//! So [`crate::order`] measures sequence beside this, and [`crate::fidelity`] reports both — the bag answers *did the
//! words reach the edition*, the sequence answers *did they reach it in the order the author put them*. Neither is the
//! whole answer, and neither is offered alone.
//!
//! ## A page is measured against the chapter that carries it
//!
//! The edition has no per-page text — a chunk is the whole outline entry — so a page's own tokens are counted
//! against **the chapter written for it**. That answers the question a reader asks of a page (*did this page's text
//! reach the edition*) and not the question of a chapter, which is why the route also takes a figure per chapter,
//! from the chapter's whole page range against the chapter's whole text.

use std::collections::HashMap;

/// What the two sides share, and what each holds alone.
///
/// Counts, not shares: the shares are derived ([`Agreement::coverage`], [`Agreement::faithfulness`]) so a caller
/// cannot pass one a numerator that disagrees with the counts beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agreement {
    /// The original side's token count — the denominator a coverage is read against.
    pub original: usize,
    /// The edition side's token count.
    pub edition: usize,
    /// Tokens both sides carry, counted **with multiplicity**: `a a` against `a` shares one, not two.
    pub present: usize,
}

impl Agreement {
    /// **Content absent** — the original's tokens the edition does not carry.
    #[must_use]
    pub fn missing(&self) -> usize {
        self.original.saturating_sub(self.present)
    }

    /// **Content invented** — the edition's tokens the original does not carry.
    #[must_use]
    pub fn added(&self) -> usize {
        self.edition.saturating_sub(self.present)
    }

    /// **Content present as a share of the original**, `1.0` when the original side carries no tokens.
    ///
    /// The empty case is `1.0` and not `0.0`, because a page with nothing on it is not a page the edition failed to
    /// carry: a blank plate has no text to lose. The route reports the count beside the share so a reader can tell
    /// the two apart.
    #[must_use]
    pub fn coverage(&self) -> f64 {
        if self.original == 0 {
            return 1.0;
        }

        self.present as f64 / self.original as f64
    }

    /// **Content present as a share of the edition**, `1.0` when the edition side carries no tokens.
    #[must_use]
    pub fn faithfulness(&self) -> f64 {
        if self.edition == 0 {
            return 1.0;
        }

        self.present as f64 / self.edition as f64
    }
}

/// The agreement between two bodies of text, at the token grain.
///
/// The tokeniser is [`crate::report::tokens`] and the arithmetic is [`agreement_tokens`], which is where the walk
/// lives — so a figure taken over a filtered side (**only the numbers**, [`crate::fidelity`]) and the figure taken over
/// the whole page cannot drift apart.
#[must_use]
pub fn agreement(original: &str, edition: &str) -> Agreement {
    agreement_tokens(&crate::report::tokens(original), &crate::report::tokens(edition))
}

/// **The same arithmetic over token runs already taken**, so a side can be filtered before it is counted.
///
/// The smaller side is the one counted, so the walk is over the smaller set of keys and the larger side is streamed
/// once — the measure is linear in the two lengths, which is what makes it available on a chapter of **82 339**
/// tokens.
#[must_use]
pub fn agreement_tokens(original: &[String], edition: &[String]) -> Agreement {
    let (counted, streamed) = if original.len() <= edition.len() { (original, edition) } else { (edition, original) };

    let mut held: HashMap<&str, usize> = HashMap::with_capacity(counted.len());
    for token in counted {
        *held.entry(token.as_str()).or_insert(0) += 1;
    }

    let mut present = 0usize;
    for token in streamed {
        if let Some(remaining) = held.get_mut(token.as_str()).filter(|count| **count > 0) {
            *remaining -= 1;
            present += 1;
        }
    }

    Agreement {
        original: original.len(),
        edition: edition.len(),
        present,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The same text on both sides is complete agreement** — nothing missing, nothing added, both shares `1.0`.
    #[test]
    fn identical_sides_agree_completely() {
        let text = "The river charter mentions the abbey and the mill.";

        let figures = agreement(text, text);

        assert_eq!(figures.present, figures.original);
        assert_eq!(figures.missing(), 0);
        assert_eq!(figures.added(), 0);
        assert_eq!(figures.coverage(), 1.0);
        assert_eq!(figures.faithfulness(), 1.0);
    }

    /// **A page whose words all reach the chapter is complete**, and the chapter's own further pages are reported as
    /// added rather than silently absorbed — that is the difference between the two figures.
    #[test]
    fn a_page_inside_its_chapter_is_complete_and_the_chapters_other_pages_are_added() {
        let page = "the river and the charter";
        let chapter = "the river and the charter, the mill, the abbey and the closing of the year";

        let page_figures = agreement(page, chapter);

        assert_eq!(page_figures.coverage(), 1.0, "every word of the page is in the chapter");
        assert_eq!(page_figures.missing(), 0);
        assert!(page_figures.added() > 0, "the chapter holds more than this page, and that is reported");

        let chapter_figures = agreement(chapter, chapter);

        assert_eq!(chapter_figures.coverage(), 1.0);
        assert_eq!(chapter_figures.added(), 0, "nothing outside the original when the sides match");
    }

    /// **A repeated word is shared once**, so a page that says a word twice and a chapter that says it once is
    /// missing one — a bag count, and the count is what makes the figure honest.
    #[test]
    fn a_repeated_token_is_shared_once() {
        let figures = agreement("a a b", "a");

        assert_eq!(figures.original, 3);
        assert_eq!(figures.edition, 1);
        assert_eq!(figures.present, 1);
        assert_eq!(figures.missing(), 2);
        assert_eq!(figures.added(), 0);
    }

    /// **A page with nothing on it is complete**, with its count reported beside the share.
    #[test]
    fn an_empty_page_carries_nothing_to_lose() {
        let figures = agreement("", "the chapter goes on");

        assert_eq!(figures.coverage(), 1.0);
        assert_eq!(figures.original, 0);
        assert_eq!(figures.faithfulness(), 0.0, "the edition holds text the original does not");
    }

    /// **Every script counts**, so a book in another language is measured and not skipped — the same reason
    /// `report` tokenises on `is_alphanumeric` rather than on ASCII.
    #[test]
    fn another_script_is_measured() {
        let page = "التفسير الميسر";
        let chapter = "التفسير الميسر commentary";

        let figures = agreement(page, chapter);

        assert_eq!(figures.original, 2, "two runs, one per word");
        assert_eq!(figures.coverage(), 1.0, "the page's own words are inside the chapter");
        assert_eq!(figures.added(), 1, "the chapter's extra word is reported");
    }

    /// **Punctuation and layout are not content**, so reflowing a page does not move the figure.
    #[test]
    fn layout_is_not_agreement() {
        let reflowed = agreement("the river\n\ncharter — mentions the abbey.", "the river charter mentions the abbey.");

        assert_eq!(reflowed.coverage(), 1.0);
        assert_eq!(reflowed.added(), 0);
    }
}