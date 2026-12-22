//! The book's own furniture — the words printed on most pages because the page is a page, not because of what this page
//! says (task `00296`, step 2).
//!
//! The reader, 2026-12-19: the measure is *"word accuracy resemblance"*, and any difference from the author's written
//! words makes the copy unusable for answers. A running head is not the author's prose. *Sacred Geometry* was measured
//! under the whole-page figure at **0.8958** with **720** tokens absent, and the most common of them were `Sacred ×15`,
//! `Body ×14`, `Cube ×10`, `Human ×9`, `Four ×9`, `Eight ×9` — the front-matter titles a running head repeats. Set
//! aside, the same book reads **0.9601**.
//!
//! ## The rule, and where the figure comes from
//!
//! **A run of [`RUN_WORDS`] words printed on more than a [`FURNITURE_PAGE_SHARE`]th of the book's pages is furniture.**
//! The bar is not new here: `crates/extract/src/engine/folios.rs` carries `FURNITURE_PAGE_SHARE = 4` for a folio shape
//! and `crates/extract/examples/digest.rs` carries `HEAD_PAGE_SHARE = 4` — *"heads print on 181, 173 and 181 pages of
//! 365, while the most repeated real title prints on 41"*. Both are the same claim: something on a quarter of the book
//! is the book's furniture and something on a twentieth of it is content.
//!
//! Counted at **page grain**, not occurrence grain — a head printed twice on one page is one page — because the claim
//! is *"printed on more than a quarter of the pages"*.
//!
//! ## The exclusion is a vocabulary, and that is measured rather than assumed
//!
//! The runs name a set of **words** (`Sacred`, `Geometry`, `Chapter`, …) and that set is taken out of the original side
//! before the two sides are compared ([`crate::agreement::agreement_tokens`]). It is not a text strip: a strip pulls
//! lines apart, and every page's prose carries some four-word sequence that repeats, so a line rule takes paragraphs
//! with the heads. The vocabulary rule is the one measured over the library — **55** words set aside on *Sacred
//! Geometry*, **0.8958 → 0.9601*.
//!
//! **The cost is that a common word can be caught.** *"The"* sits inside a repeated run and leaves the figure, and the
//! route reports how much vocabulary was set aside so the exclusion is visible rather than silent.
//!
//! ## What is *not* furniture
//!
//! A **two-column page becoming one column** is not drift, by the reader's own example: *"if the original PDF are 2
//! columns and asciidoc by nature of its simplicity is not, this does not count as DRIFT."* So `PageText::columns` is
//! never consulted here. Nor is a picture the page is designed with — the reader, 2026-12-19: *"skipped images that are
//! counted as a design of the book pages layout is not counted"* — and the tree already types them, `ocr::plates::Kind`
//! splitting `PageScan`, `Rule` and `Icon` from `Figure`, measured at **7 476 of 9 688** image objects over the library
//! not being pictures.

use std::collections::{HashMap, HashSet};

/// A run printed on more than this share of the book's pages is furniture, not content.
///
/// The figure `crates/extract/src/engine/folios.rs` and `crates/extract/examples/digest.rs` carry, taken rather than
/// restated so three legs cannot disagree about where furniture begins.
pub const FURNITURE_PAGE_SHARE: usize = 4;

/// The number of words a repeated run is measured over.
///
/// Two words are too few — every book repeats *"the"* and *"of"* and would set its whole prose aside. Four is the grain
/// both existing bars were measured at.
pub const RUN_WORDS: usize = 4;

/// The words a book prints over and over, at the run grain.
///
/// Built once over the whole book, because furniture is a property of the book and not of a page: a running head is
/// only recognisable as one when it is seen repeating. The route therefore reads every page's text before it measures
/// any of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Furniture {
    /// Every word the furniture is built from, lowercased.
    words: HashSet<String>,
}

impl Furniture {
    /// **The book's furniture, read off every page's text at once.**
    ///
    /// Each run is keyed by its lowercased words, because a running head prints in capitals on one page and in small
    /// caps on the next and the two are the same head.
    #[must_use]
    pub fn of(pages: &[String]) -> Self {
        let bar = pages.len().div_ceil(FURNITURE_PAGE_SHARE);

        // Page grain: a run is counted once per page it appears on, however often it is printed there.
        let mut on_pages: HashMap<String, HashSet<usize>> = HashMap::new();
        for (index, page) in pages.iter().enumerate() {
            // **Inside a line**, measured rather than assumed: a whole-page run took the head's last word together with
            // the body's first one, so *"treatise of solids the"* repeated on every page of the test book and made the
            // article *the* furniture. A running head is a line, and a run does not cross one.
            for line in page.lines() {
                let words: Vec<String> = crate::report::tokens(line)
                    .iter()
                    .map(|token| token.to_lowercase())
                    .collect();

                // `RUN_WORDS - 1` and not `RUN_WORDS`: the last window starts where `start + RUN_WORDS` still fits.
                for start in 0..words.len().saturating_sub(RUN_WORDS - 1) {
                    let run = words[start..start + RUN_WORDS].join(" ");
                    on_pages.entry(run).or_default().insert(index);
                }
            }
        }

        let mut words: HashSet<String> = HashSet::new();
        for (run, pages) in on_pages {
            if pages.len() > bar {
                words.extend(run.split(' ').map(str::to_string));
            }
        }

        Self { words }
    }

    /// **Whether a token is furniture** — case-folded, because the same word lands in a head and in a sentence.
    #[must_use]
    pub fn carries(&self, token: &str) -> bool {
        !self.words.is_empty() && self.words.contains(token.to_lowercase().as_str())
    }

    /// How many words the book's furniture is built from.
    #[must_use]
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// Whether the book carries no repeated runs at all — one page, or a book with no running head.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

/// **The original side with the book's furniture taken out**, at the token grain.
///
/// The edition side is not filtered, and that is deliberate: the chapter carries the book's headings as its own
/// structure, so filtering it would remove marks the writer put there on purpose. A token left on the original side that
/// the edition also carries only raises the coverage, which is the direction the reader's question asks about.
#[must_use]
pub fn prose(text: &str, furniture: &Furniture) -> Vec<String> {
    let tokens = crate::report::tokens(text);

    if furniture.is_empty() {
        return tokens;
    }

    tokens.into_iter().filter(|token| !furniture.carries(token)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A head every page carries, over a body whose own four-word runs differ from page to page — so the only run
    /// repeating across the book is the head's.
    fn book(head: &str, pages: usize) -> Vec<String> {
        (0..pages)
            .map(|page| format!("{head}\nthe {page}th chapter speaks of {page} figures and {page} proofs"))
            .collect()
    }

    /// **A head printed on every page is furniture** — the rule the two existing bars were measured at.
    #[test]
    fn a_head_on_a_quarter_of_the_book_is_furniture() {
        let furniture = Furniture::of(&book("Sacred Geometry   A Treatise   Of   Solids", 16));

        assert!(!furniture.is_empty(), "the head prints on every page");
        assert!(furniture.carries("Sacred"), "the head's words are recognised in any case");
        assert!(furniture.carries("TREATISE"));
    }

    /// **The prose is not furniture** — a word printed on one page out of sixteen stays in the figure.
    #[test]
    fn a_word_on_one_page_is_not_furniture() {
        let mut pages = book("Sacred Geometry   A Treatise   Of   Solids", 16);
        pages[3] = "Sacred Geometry   A Treatise   Of   Solids\ndodecahedron on one page only".to_string();

        let furniture = Furniture::of(&pages);

        assert!(!furniture.carries("dodecahedron"), "a word on one page of sixteen is content");
        assert!(prose(pages[3].as_str(), &furniture).contains(&"dodecahedron".to_string()));
    }

    /// **One page is not a book**, so nothing is furniture and the whole side is measured.
    #[test]
    fn one_page_carries_no_furniture() {
        let pages = ["Sacred Geometry   A Treatise   Of   Solids".to_string()];

        let furniture = Furniture::of(&pages);

        assert!(furniture.is_empty());
        assert_eq!(prose(pages[0].as_str(), &furniture).len(), 6);
    }

    /// **A head in a different case is the same head** — the runs are keyed lowercased.
    #[test]
    fn a_head_is_furniture_in_any_case() {
        let furniture = Furniture::of(&book("the river charter   of   the   abbey", 12));

        assert!(furniture.carries("Abbey"), "the same head under a different case");
    }

    /// **The body of every page is measured**, so the exclusion does not take the prose with the head.
    #[test]
    fn the_prose_survives_the_exclusion() {
        let pages = book("Sacred Geometry   A Treatise   Of   Solids", 16);

        let kept = prose(pages[0].as_str(), &Furniture::of(&pages));

        assert!(kept.contains(&"chapter".to_string()), "the page's own prose is kept");
        assert!(kept.contains(&"figures".to_string()));
        assert!(kept.contains(&"the".to_string()), "an article no head repeats is not set aside");
    }
}