//! **The element a page's own type set apart** (task `00410`).
//!
//! The reader, 2026-12-26: *"Rewrite it on the page's typography — size, alone, body underneath — and keep case only
//! as a fallback for pages with no usable size."* A printed page already says which line is a heading: it sets that
//! line larger than its own body and leaves body text under it. Reading the letters instead of the page is a
//! stand-in for that fact, and the measurement says how far the stand-in reaches.
//!
//! **Measured over the whole library before this leg was written** (`.tmp/route_guards.py`, `.tmp/per_page_sizes.py`):
//!
//! - Over **17 601** candidate lines the case reading and the page reading meet on **20** — **3.0 %** of the **675**
//!   where either fires. The page reading alone moves **253** and the case reading alone **402**.
//! - What makes a page's size usable is how many sizes the page prints. *A Selection of Poetry by Rumi* comes back at
//!   a median of **1.0** with **33** of **33** pages inside a limit of six, *Who Really Rules the World* **3.0** with
//!   **106** of **107**, *Science of Everyday Things* **6.0** with **245** of **365**. The two scanned Britannica
//!   volumes come back at **36.0** and **37.0** with **none** of their **120** pages inside it, and the scan with no
//!   text layer prints **0** sizes at all.
//!
//! So the page reading leads where [`crate::levels::scaled`] says the chapter carries a scale, and the case reading
//! stays primary on a chapter that does not — which is `Scale::case_only()`, and every existing test runs on it.
//!
//! **The size is read off the runs, not off the page's text**, on the constraint `crates/chunk/src/chunk.rs` records:
//! the page carries **109** span lines against the **68** `FPDFText_GetBoundedText` prints, and reading the spans as
//! text broke a word into `…real val` and `ues.` The pairing here is `spans::aligned`, which takes what a line
//! *opens with* and leaves a line with no run exactly as the page prints it.

use std::collections::HashSet;

use extract::engine::style::Span;

use crate::headings;
use crate::spans;

/// **A chapter's own type, read per line.**
///
/// The chapter and not the page, for the reason [`crate::levels::recurring`] gives: a page sets a size once and
/// reuses it, so a single page carries no evidence that a size is a heading's and a body's.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scale {
    /// Whether the chapter's pages carry a readable type scale at all — `crate::levels::scaled` over
    /// [`crate::levels::SCALE_LIMIT`]. `false` sends every reading to the case rule.
    pub chapter: bool,
    /// The size the chapter's body text is set at, so *above the body* has one answer for the whole chapter.
    pub body: f64,
    /// The size the largest run on each line is set at, one entry per line of the page, `None` where no run pairs
    /// to the line.
    sizes: Vec<Option<f64>>,
    /// The lines the page sets above its own body, by their own text.
    ///
    /// **By the words and not by the place**, because the write pass in `crates/chunk/src/chunk.rs` reads a heading
    /// by its text and not by its index — the name test runs there on the line the reader receives. The set is built
    /// from the chapter's own lines, so a line the page sets apart on any page of the chapter is one the chapter
    /// sets apart, which is the same chapter-level reading `crate::levels::ladder` already takes.
    set_apart: HashSet<String>,
}

impl Scale {
    /// **The case reading alone** — the fallback for a chapter whose pages carry no usable size, and the reading
    /// every rule in this tree was measured against.
    #[must_use]
    pub fn case_only() -> Self {
        Self::default()
    }

    /// **Whether a line is one the page set above its own body.**
    ///
    /// `false` on a chapter with no scale, which is what keeps the case rule primary there, and `false` on a line no
    /// run paired to, so a page's own reading is never second-guessed by an unmeasured size.
    #[must_use]
    pub fn is_set_apart(&self, index: usize) -> bool {
        if !self.chapter {
            return false;
        }
        self.sizes
            .get(index)
            .copied()
            .flatten()
            .is_some_and(|size| size > self.body)
    }

    /// **Whether a line's own text is one the page set apart** — the same answer, reachable by the words.
    #[must_use]
    pub fn carries(&self, line: &str) -> bool {
        self.chapter && self.set_apart.contains(line.trim())
    }

    /// **Whether a line reads as a title, on the chapter's own type and its own letters together** (task `00410`).
    ///
    /// **Where the chapter carries a scale both facts must fire, and where it does not the case reading stands
    /// alone** — the reader, 2026-12-26: *"size, alone, body underneath … and keep case only as a fallback for pages
    /// with no usable size."*
    ///
    /// **The page's fact is real and not sufficient**, measured before the conjunction was written: the page's size
    /// alone admits **38** lines on *Who Really Rules the World* and **2** on *A Selection of Poetry by Rumi*, and not
    /// one of the **40** is a title — they are paragraphs and verse (`"News is what someone, somewhere is trying to
    /// suppress,`, `Also download one or more of the following electronic publications`, `Plod on, plunge last in the
    /// great Sea, that so`), at **9** to **22** words against the **3** to **5** of a title. So the page ranks the
    /// line and the letters decide whether it is a name, and on a chapter with no readable size the letters decide
    /// alone — which is the whole of the case rule and every test in the tree.
    #[must_use]
    pub fn reads_as_title(&self, line: &str) -> bool {
        if self.chapter {
            self.carries(line) && headings::is_a_long_title(line)
        } else {
            headings::is_a_long_title(line)
        }
    }

    /// **The scale a chapter's pages print.**
    ///
    /// `lines` are the page's own reference lines and `spans` the runs above them, paired by [`spans::aligned`].
    #[must_use]
    pub fn of(lines: &[&str], spans: &[Vec<Span>], chapter: bool, body: f64) -> Self {
        let placed = spans::aligned(lines, spans);

        let sizes: Vec<Option<f64>> = placed
            .iter()
            .map(|runs| runs.iter().map(|run| run.size).reduce(f64::max))
            .collect();

        let set_apart: HashSet<String> = lines
            .iter()
            .zip(&sizes)
            .filter(|(_, size)| size.is_some_and(|value| value > body))
            .map(|(line, _)| (*line).to_string())
            .collect();

        Self { chapter, body, sizes, set_apart }
    }
}

#[cfg(test)]
mod tests {
    use extract::engine::style::Raised;

    use super::*;

    fn span(text: &str, size: f64) -> Span {
        Span { text: text.to_string(), size, bold: false, italic: false, raised: Raised::Normal }
    }

    /// A page as *A Selection of Poetry by Rumi* prints it, measured at **1.0** distinct sizes on a median page with
    /// **33** of **33** pages inside the limit.
    fn rumi_page() -> (Vec<&'static str>, Vec<Vec<Span>>) {
        let lines = vec!["This World Which Is Made of Our Love for", "Same Body — In the Arms of the Beloved"];
        let runs = vec![vec![span("This World Which Is Made of Our Love for", 18.0)], vec![span("Same Body — In the Arms of the Beloved", 14.0)]];
        (lines, runs)
    }

    #[test]
    fn a_line_printed_above_the_body_is_the_element_the_page_set_apart() {
        let (lines, runs) = rumi_page();
        let scale = Scale::of(&lines, &runs, true, 14.0);

        assert!(scale.is_set_apart(0), "18.0 is above the chapter's body of 14.0");
        assert!(!scale.is_set_apart(1), "14.0 is the body and not a heading");
        assert!(scale.carries("This World Which Is Made of Our Love for"), "and the write pass reaches it by the words");
    }

    #[test]
    fn a_chapter_with_no_scale_sends_every_reading_to_the_case_rule() {
        let (lines, runs) = rumi_page();
        let scale = Scale::of(&lines, &runs, false, 14.0);

        assert!(!scale.is_set_apart(0), "the scanned Britannica, 0 of 120 pages inside the limit");
        assert!(!scale.carries("This World Which Is Made of Our Love for"));
        assert!(!Scale::case_only().is_set_apart(0), "and the fallback answers nothing");
    }

    #[test]
    fn a_line_no_run_paired_to_carries_no_size_of_its_own() {
        let lines = vec!["A line the optical reading left unpaired"];
        let runs: Vec<Vec<Span>> = vec![Vec::new()];
        let scale = Scale::of(&lines, &runs, true, 10.0);

        assert!(!scale.is_set_apart(0), "an unmeasured size is not a fact the page printed");
        assert!(!scale.carries(lines[0]));
    }

    /// **The page ranks the line and the letters decide whether it is a name** (task `00410`). Both lines are set
    /// above the body on the page, so the page's fact fires on both — and only one of them is a title. The two lines
    /// are measured, from the **40** candidates the page's size alone admitted across the two books and none of which
    /// was a title: **9** to **22** words against the **3** to **5** of a title.
    #[test]
    fn the_page_sets_a_paragraph_apart_and_the_letters_hold_it() {
        let lines = vec![
            "Magnets for Projecting Sound: Microphones, Loudspeakers, Car Horns, and Electric Bells",
            "News is what someone, somewhere is trying to suppress,",
        ];
        let runs = vec![
            vec![span(lines[0], 18.0)],
            vec![span(lines[1], 18.0)],
        ];
        let scale = Scale::of(&lines, &runs, true, 14.0);

        assert!(scale.carries(lines[1]), "the page set the paragraph above its body too");
        assert!(scale.reads_as_title(lines[0]), "and the same page's title is a name");
        assert!(!scale.reads_as_title(lines[1]), "the letters hold the paragraph");
    }

    /// **A chapter with no readable size keeps the case reading as the only one** — the reader's own fallback, on the
    /// measured line above: the page has nothing to rank it with, so the letters answer alone.
    #[test]
    fn a_chapter_with_no_scale_reads_a_title_on_its_letters_alone() {
        let line = "Magnets for Projecting Sound: Microphones, Loudspeakers, Car Horns, and Electric Bells";

        assert!(Scale::case_only().reads_as_title(line), "the case rule stands where the page prints no size");
        assert!(
            Scale::of(&[line], &[vec![span(line, 18.0)]], false, 14.0).reads_as_title(line),
            "and a scanned chapter with the line measured but no scale reads the same way"
        );
    }
}