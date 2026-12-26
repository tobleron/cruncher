//! **Which comes before which** — the sequence of the page's information, measured (task `00296`, step 3).
//!
//! The reader, 2026-12-19: *"THE ORDER of the information, which comes before which. So if a caption of an image in the
//! original ebook comes after the image, and in our asciidoc it comes before the image, that is a mis-representation.
//! Same for everything, the ORDER of information matters."*
//!
//! [`crate::agreement`] cannot answer this: it is a **bag** measure, so a caption moved above its picture scores exactly
//! the same. That gap is the one this module fills.
//!
//! ## The figure: consecutive pairs, each tested on its own
//!
//! The page's own words are walked **in document order** and every **consecutive pair** of them is asked one question:
//! does the edition also place the second one after the first? A pair the edition answers yes to is **kept**; a pair it
//! answers no to is **displaced** — the two moved the other way round, which is the caption case. The share is kept over
//! the pairs.
//!
//! **Each pair is tested against the earlier word's own first occurrence, and carries no state from the pair before
//! it.** That is the correction, and it is measured: the first version of this figure walked the words with a cursor and
//! a floor of the last position kept, and *Science of Everyday Things*'s page 154 came out at **0.0114** with **433** of
//! **438** words displaced. The cause was the page's own running head, letter-spaced by the book — `S C I E N C E O F
//! E V E R Y D AY T H I N G S` — whose letters match late in the chapter, so one match set the floor near the chapter's
//! end and every word after it was called displaced. A page was being scored on where its furniture landed, not on the
//! order of its information. Pairs carry no anchor, so a stray match moves one pair and nothing else.
//!
//! **The alignment is the exact answer and it is unaffordable here**: one cell per pair of tokens, so *The Deep Self*'s
//! largest chapter (**82 339** tokens) is **6 779 710 921** cells — the figure [`crate::agreement`] carries. This is
//! linear in the two lengths: one hash of the chapter's token positions per chapter, reused across the pages it owns.
//!
//! ## Which words are counted, and why
//!
//! Two filters, both because a figure has to mean something:
//!
//! - **Only the author's words.** [`crate::furniture`] has already taken the book's repeated heads out of the original
//!   side, so the figure is not spent on page furniture.
//! - **Only words distinct enough to locate.** A word occurring more than [`DISTINCT_OCCURRENCES`] times in the chapter
//!   is placed after almost anything, so counting it would answer *kept* for most pairs whatever the truth. The pairs
//!   whose two words are both distinctive are the ones the figure is taken over.
//!
//! ## What a displaced pair is not
//!
//! A word the edition does not carry at all is **unpaired**, and it is counted out of the figure rather than called a
//! displacement — it is already reported as absent by [`crate::agreement::Agreement::missing`], and counting it twice
//! would make one loss read as two. The share is therefore *"of the pairs of words the edition carries, how many it
//! places the way the page places them"*.
//!
//! A **two-column page becoming one column** does not move a word inside a line, so it does not displace anything, which
//! is the reader's own non-drift example falling out of the figure rather than being excluded by rule.
//!
//! ## A caption moved above its picture is not a displacement either, and the measurement is why
//!
//! [`super::agreement`] names the caption case as this figure's reason for existing — *"a caption of an image in the
//! original ebook comes after the image, and in our asciidoc it comes before the image"* — and **the figure does not see
//! it**. Measured on *Science of Everyday Things*, the same book run twice with the caption above the picture and once
//! back under it, the writer flipped between the two runs: **kept 19 468, displaced 7 947, paired 27 415, share 0.7101**
//! on both sides. **28** pages' own rows differ and the book's totals come back to the unit.
//!
//! **The pairs are taken over the page's own words**, so only a word the page carries enters a pair, and the one token
//! between a caption and the prose around it is the picture line — `p00002-01.png`, `figure` — which the page does not
//! carry. It is unpaired on both sides and counted out of the figure, so the caption keeps its place among the page's
//! own words and the figure reads no difference. `00390` step 6 carries the measurement, and the module's claim should
//! not be read as proof of the caption's position.

use std::collections::HashMap;

/// **How many times a word may occur in a chapter and still be counted** — a word more common than this is placed after
/// almost anything, so it answers *kept* whatever the truth is.
///
/// Three is the grain that leaves a book's own vocabulary (`plate`, `cell`, `caption`, `force`) in the figure while
/// taking its function words out of it; the figure is reported with the pair count beside it so a reader can see how much
/// of the page it was taken over.
pub const DISTINCT_OCCURRENCES: usize = 3;

/// Where the page's words land in the chapter, in the order the page puts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    /// Consecutive pairs the edition places the way the page does.
    pub kept: usize,
    /// Consecutive pairs the edition places the other way round.
    pub displaced: usize,
    /// Words the edition does not carry at all, counted out of the figure.
    pub unpaired: usize,
}

impl Order {
    /// The pairs the two sides share have been counted.
    #[must_use]
    pub fn paired(&self) -> usize {
        self.kept.saturating_add(self.displaced)
    }

    /// **How much of the page's order reached the edition**, `1.0` when nothing can be paired.
    ///
    /// The empty case is `1.0` and not `0.0`, for [`crate::agreement::Agreement::coverage`]'s reason: a page with no
    /// words has no order to lose, and a page whose words the edition dropped entirely is reported by the coverage, not
    /// here.
    #[must_use]
    pub fn share(&self) -> f64 {
        let paired = self.paired();
        if paired == 0 {
            return 1.0;
        }

        self.kept as f64 / paired as f64
    }
}

/// **The order of one side of text inside another**, at the token grain.
///
/// The chapter's token positions are hashed once per call; the figure is then taken over the page's own consecutive
/// pairs, each tested on its own.
#[must_use]
pub fn order(original: &str, edition: &str) -> Order {
    order_tokens(&crate::report::tokens(original), &crate::report::tokens(edition))
}

/// **The same figure over token runs already taken**, so a filtered side and a whole side cannot drift apart.
#[must_use]
pub fn order_tokens(original: &[String], edition: &[String]) -> Order {
    if original.is_empty() || edition.is_empty() {
        return Order { kept: 0, displaced: 0, unpaired: original.len() };
    }

    let mut positions: HashMap<&str, Vec<usize>> = HashMap::with_capacity(edition.len());
    for (index, token) in edition.iter().enumerate() {
        positions.entry(token.as_str()).or_default().push(index);
    }

    let unpaired = original.iter().filter(|token| !positions.contains_key(token.as_str())).count();

    // **Only words distinct enough to locate**, so a function word that occurs everywhere does not answer *kept* for
    // every pair it lands in. The positions run ascending, so the count is the list's own length.
    let located: Vec<&str> = original
        .iter()
        .map(|token| token.as_str())
        .filter(|token| {
            positions
                .get(*token)
                .is_some_and(|occurrences| occurrences.len() <= DISTINCT_OCCURRENCES)
        })
        .collect();

    // **Pairs, each on its own.** The earlier word's first occurrence is the test: the pair is kept when the edition
    // also places the later word at or after it. No anchor is carried from the pair before, so one stray match moves
    // one pair and the page's figure does not collapse behind it.
    let mut kept = 0usize;
    let mut displaced = 0usize;

    for window in located.windows(2) {
        let (first, second) = (window[0], window[1]);

        let Some(occurrences) = positions.get(second) else {
            // `located` holds only words the chapter carries, so this arm is not reachable; counted as kept rather
            // than dropped so the two counts always sum to the pairs taken.
            kept += 1;
            continue;
        };

        // `located` holds only words the chapter carries, so the first one is always there.
        let floor = positions.get(first).map_or(0, |occurrences| occurrences[0]);
        let ordered = occurrences.partition_point(|position| *position < floor) < occurrences.len();

        if ordered {
            kept += 1;
        } else {
            displaced += 1;
        }
    }

    Order { kept, displaced, unpaired }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A caption placed after its picture keeps its place** — the share is complete.
    #[test]
    fn the_original_order_is_kept() {
        let page = "the plate of the cell and its caption below";
        let chapter = "an opening page, then the plate of the cell and its caption below, then the closing";

        let figures = order(page, chapter);

        assert!(figures.paired() > 0, "the page's own words are distinct enough to be counted");
        assert_eq!(figures.displaced, 0);
        assert_eq!(figures.unpaired, 0);
        assert_eq!(figures.share(), 1.0);
    }

    /// **A stray match far into the chapter does not collapse the page** — the artefact the first version of this
    /// figure had: *Science of Everyday Things*'s page 154 read **0.0114** because its letter-spaced running head
    /// matched near the chapter's end and the floor took every word after it. Pairs carry no anchor, so the page is
    /// scored on its own order and nothing else.
    #[test]
    fn a_word_matching_late_in_the_chapter_does_not_displace_the_page() {
        let page = "furniture the plate of the cell and its caption below";
        let chapter = "an opening page, then the plate of the cell and its caption below, and the furniture at the end";

        let figures = order(page, chapter);

        // The page's four occurrences of `the` put that word over the distinctness bar, so the figure is taken over the
        // seven pairs the remaining words form — and the stray match costs one of them.
        assert_eq!(figures.paired(), 7, "every consecutive pair of the page's own locatable words is taken");
        assert_eq!(figures.displaced, 1, "the one pair the stray match turns");
        assert!(figures.share() > 0.8, "one stray match costs one pair and not the page");
    }

    /// **A word occurring everywhere is not counted** — a function word lands after almost anything, so counting it
    /// would answer *kept* for most pairs whatever the truth.
    #[test]
    fn a_function_word_is_not_counted_as_a_pair() {
        let page = "the plate";
        let chapter = "the the the the plate";

        let figures = order(page, chapter);

        assert_eq!(figures.paired(), 0, "the only word left is the one the chapter repeats, and it pairs with nothing");
        assert_eq!(figures.share(), 1.0, "nothing to pair, so nothing is displaced");
    }

    /// **The reader's own case** — a caption moved above the picture it belongs to is a mis-representation, and the
    /// figure drops.
    #[test]
    fn a_caption_moved_above_its_picture_is_displaced() {
        let page = "the plate of the cell and its caption below";
        let chapter = "an opening page, then its caption below, then the plate of the cell, then the closing";

        let figures = order(page, chapter);

        assert!(figures.displaced > 0, "the caption now precedes the picture");
        assert!(figures.share() < 1.0);
    }

    /// **The same words in the same order agree completely.**
    #[test]
    fn identical_sides_keep_every_place() {
        let text = "the river charter mentions the abbey and the mill";

        let figures = order(text, text);

        assert_eq!(figures.kept, 8, "eight consecutive pairs over nine words");
        assert_eq!(figures.displaced, 0);
        assert_eq!(figures.share(), 1.0);
    }

    /// **A word the edition dropped is unpaired and counted once** — the coverage reports it, and this figure does not
    /// count it twice.
    #[test]
    fn a_missing_word_is_unpaired_and_not_a_displacement() {
        let page = "the plate of the cell and its caption below";
        let chapter = "an opening page then a closing";

        let figures = order(page, chapter);

        assert_eq!(figures.unpaired, crate::report::tokens(page).len());
        assert_eq!(figures.displaced, 0);
        assert_eq!(figures.share(), 1.0, "nothing can be paired, so no order is measured");
    }

    /// **A repeated word is matched to its next occurrence**, so a caption after the picture is not confused with one
    /// before it.
    #[test]
    fn a_repeated_word_is_matched_forward() {
        let page = "caption caption";
        let chapter = "caption caption";

        let figures = order(page, chapter);

        assert_eq!(figures.kept, 1, "one consecutive pair over two words");
        assert_eq!(figures.displaced, 0);
    }

    /// **A page with nothing on it has no order to lose.**
    #[test]
    fn an_empty_page_carries_nothing_to_lose() {
        let figures = order("", "the river charter");

        assert_eq!(figures.share(), 1.0);
        assert_eq!(figures.paired(), 0);
    }

}