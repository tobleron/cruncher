//! **Whether the page prints both halves of a split on one line** (task `00410`, step 5).
//!
//! One concern. The seam's rules read the case of the letters — the previous block ends on a lower case and the next
//! opens on a capital — which is a mark on a line and not a fact about the page. The reader took them out of the
//! production of a reading, 2026-12-26: *"The case-and-length bounds: which reading replaces them?"* → **the page's own
//! line and the page's indent**, with the correction that *"if there is no text layer it is not processed until OCR is
//! done. So no text layer is not a given."*
//!
//! **The page's answer is the line, and `120 dB` is the measurement behind it.** Page 309 of *Science of Everyday
//! Things* prints `120 dB: a rock band, for instance, can generate` as **one line**, and the edition carried
//! `…much louder than 120 d` over `B: a rock band…` because the cut landed between the `d` and the `B`. The case tests
//! were right for a whole word and wrong here, and the fact that decides it is that **the page prints both halves on
//! one line** — which is this module's one test.
//!
//! **Measured over the six produced editions** (`.tmp/case_reach.py`): **881** places end mid-word and continue on a
//! letter, **754** of them opening on a capital — and the rule reaches **1** line, because the book's own printing
//! refuses the other **753**. So the case test was never load-bearing; the book's vocabulary is. The page's fact is
//! present on every book with a text layer, counted as tokens whose case changes inside them: Rumi **1**, the
//! encyclopedia's first hundred **71**, its pages **46-65** **13**, Icke **54** and *Science of Everyday Things* **54**.
//!
//! **A page with no lines to read has nothing to say**, and `carries` answers `None` so the caller keeps the reading
//! every rule was measured against. That is the shape of gate [`crate::panels::Panels`] runs, and it is not the same
//! fact: the panels leg reads the page's geometry and this reads the page's lines.
//!
//! **What is not here.** The page's indent, which is the other half of the reader's choice, is `seam::is_continuation`
//! and already a guard on `seam::split_word`; it is the page's fact for a break **across** pages, where one line cannot
//! carry both halves and so this module has nothing to answer.

/// **Whether one line of the page carries both halves**, one reading per page.
#[derive(Default)]
pub struct Halves {
    /// The page's own lines, reduced to letters and lowercased. Empty where the page carries none to read.
    lines: Vec<String>,
}

/// The three answers `carries` gives, counted across a run by [`CRUNCHER_HALVES_DEBUG`] — **cumulative**, since
/// the counters are static and a `Halves` is built per page, so the figure printed is the run's total and not
/// one page's.
static CARRIED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static REFUSED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static NO_PAGE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Drop for Halves {
    fn drop(&mut self) {
        if std::env::var("CRUNCHER_HALVES_DEBUG").is_ok() {
            eprintln!(
                "halves carried={} refused={} no page={}",
                CARRIED.load(std::sync::atomic::Ordering::Relaxed),
                REFUSED.load(std::sync::atomic::Ordering::Relaxed),
                NO_PAGE.load(std::sync::atomic::Ordering::Relaxed)
            );
        }
    }
}

impl Halves {
    /// **The letters alone** — the fallback for a page the cut carries no lines for, and for a seam with no page at
    /// all (`crates/chunk/src/chunk.rs`'s chunk seam, where the comment already says the character tests decide).
    #[must_use]
    pub fn case_only() -> Self {
        Self::default()
    }

    /// **The page's own lines are the reading**, in the order the text prints them.
    #[must_use]
    pub fn of(lines: &[&str]) -> Self {
        let lines = lines
            .iter()
            .map(|line| letters(line))
            .filter(|line| !line.is_empty())
            .collect();

        Self { lines }
    }

    /// **Whether one line of the page carries the two halves fused**, and `None` where the page carries no lines to
    /// read — the caller keeps its own reading rather than inventing one.
    ///
    /// Only letters are compared, for the reason [`crate::seam::Words::prints_join`] gives: the halves carry the
    /// typesetter's marks, and `dB` is `db` whether the page prints it as `dB`, `120 dB` or `d B`.
    #[must_use]
    pub fn carries(&self, previous: &str, following: &str) -> Option<bool> {
        if self.lines.is_empty() {
            NO_PAGE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return None;
        }

        let head = crate::seam::trailing_letters(crate::seam::close(previous.trim_end()));
        let tail = crate::seam::leading_letters(following.trim());

        if head.is_empty() || tail.is_empty() {
            return Some(false);
        }

        let joined = format!("{head}{tail}").to_lowercase();

        let carried = self.lines.iter().any(|line| line.contains(&joined));

        if carried {
            CARRIED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        } else {
            REFUSED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }

        Some(carried)
    }
}

/// Letters only, lowercased — the same reduction [`crate::seam::Words`] runs on the page's tokens, so the two readings
/// compare the same characters.
fn letters(text: &str) -> String {
    text.chars().filter(|character| character.is_alphanumeric()).collect::<String>().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Page 309 of the carried book**, which prints `120 dB: a rock band, for instance, can generate` on one line and
    /// whose edition carried `…much louder than 120 d` over `B: a rock band…`. The case tests refused the pair and the
    /// line it was printed on decides it.
    #[test]
    fn both_halves_on_one_line_are_carried() {
        let halves = Halves::of(&["much louder than 120 dB: a rock band, for instance, can generate"]);

        assert_eq!(halves.carries("much louder than 120 d", "B: a rock band"), Some(true), "the page prints the pair");
    }

    /// **Two lines of the page are not one line**, and that is the reading the case tests stood in for: the halves
    /// carry on separate lines, so the page has nothing to carry them on.
    #[test]
    fn halves_on_two_lines_are_not_carried() {
        let halves = Halves::of(&["The motion of an object around the centre", "of a circle is centripetal"]);

        assert_eq!(halves.carries("…around the centre", "of a circle…"), Some(false));
    }

    /// **A page with no lines answers nothing**, so the caller keeps the reading every rule was measured against.
    #[test]
    fn a_page_with_no_lines_answers_nothing() {
        assert_eq!(Halves::case_only().carries("…120 d", "B: a rock band"), None, "no page to read");
        assert_eq!(Halves::of(&["", "  "]).carries("…120 d", "B"), None, "a page whose lines carry no letters");
    }
}