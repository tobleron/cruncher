//! The page furniture a printout carries, and the lines that come out (task `00378`).
//!
//! **Why this leg exists, and what was measured to call it.** The reader opened the chapters of *Who Really Rules
//! the World* and called two of them garbage: *the final output is what matters, if it's bad then the assembled book
//! will be bad*. They were right, and the reason was measured rather than guessed. Over the same test, the page
//! furniture of the three entries reads **51%** on *Who Really Rules the World*, **1%** on *Science of Everyday
//! Things* and **1%** on *Encyclopedia Britannica* — the two books are clean and the third is a printout of a
//! website, and nothing in the pipeline removed any of it.
//!
//! **What the repair leg had been doing.** [`crate::restore`] fixed the *words inside* the furniture: thirty-three
//! lines of *Who Really Rules the World* came back better spelled, and the menus stayed. That is why the counts rose
//! and the output did not. Furniture is taken out **before** a line is repaired, because a repaired menu is still a
//! menu.
//!
//! **The bar is a shape and not a word list.** A stop list of menu words would be tuned to one book and would fail
//! on the next. Every rule here is a shape the page itself prints, and each is measured against a book that carries
//! none of them — so the false-positive count on *Science of Everyday Things* is the cost of the rule and not a
//! claim.
//!
//! **A repeated line is not furniture on a book**, and the measurement is why. *Science of Everyday Things* repeats
//! **97** lines across its chapters, **288** instances, the longest **419** characters — and every one of them is a
//! glossary definition the book prints once per chapter that uses the term. So repetition alone removes nothing; the
//! test is repetition **plus** the line not being a sentence, which is what separates *ORDER FROM BRIDGE OF LOVE
//! USA* from *The product of mass multiplied by acceleration.*
//!
//! **Nothing is thrown away.** The reader's answer, 2026-12-21, was to strip the furniture and keep every page, so
//! the leg removes lines and no page, and the count of what came out is reported per shape — a rule that silently
//! stops firing is the failure this leg would hide best.

use std::collections::{BTreeMap, HashSet};

use regex::Regex;
use std::sync::OnceLock;

/// **The shortest line a repeated label may be and still count.**
///
/// Eight is the bound because *Encyclopedia Britannica* repeats the single letter `A` **16** times over its first
/// hundred pages — a footnote mark and a column marker, not a label — while the shortest furniture label the
/// website prints is `MORE NEW ARRIVALS` at **17**. The bound sits between the two and takes neither.
pub const LABEL_MIN_CHARS: usize = 8;

/// A browser stamp — the date and the clock a web page prints beside a posting.
///
/// **The day is one or two digits and the pattern starts at it**, because the entry prints `32 6/16/2002
/// 1:12:17 PM` and `6/16/2002 12:58:05 PM` and the two are the same stamp. A pattern demanding two numbers before
/// the first slash read only the first: measured **21** stamps against **24**.
fn stamp() -> &'static Regex {
    static STAMP: OnceLock<Regex> = OnceLock::new();
    STAMP.get_or_init(|| Regex::new(r"\d{1,2}/\d{1,2}/\d{4}\s+\d{1,2}:\d{2}:\d{2}").expect("a valid pattern"))
}

/// Letters spaced out one character at a time — `H E A D L I N E S`, a page's own display setting.
fn spaced() -> &'static Regex {
    static SPACED: OnceLock<Regex> = OnceLock::new();
    SPACED.get_or_init(|| Regex::new(r"(?:[A-Z]\s){4,}[A-Z]").expect("a valid pattern"))
}

/// **A line the page cut into column fragments** — the leading pipe Pdfium's reader puts on each fragment of a
/// divided column.
///
/// Measured **43** times over *Who Really Rules the World* (`|AN`, `|INTRODUCTION`, `|TO THE DAVID`, `|ICKE
/// WEBSITE`) and **2** times over *Science of Everyday Things* (`|KINEMATICS AND PARTICLE`), where it is a heading
/// the page divided and not body. Both are furniture: a reader meets half a word.
///
/// **A run of them is not furniture** (task `00382`), because the cut writes a line block with the same mark —
/// [`crate::lines::block`] puts `|` on every row of a run the page holds apart. Measured on *A Selection of Poetry by
/// Rumi*, where the strip leg took **every** row of the verse and one chapter came back as a single line: the pipe is
/// two shapes wearing one mark, and the run is what tells them apart. A line block is consecutive rows with no blank
/// between them, so a lone pipe is the fragment and a run of them is the page's own line.
#[must_use]
pub fn is_a_column_fragment(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

/// **Whether a pipe is one of a run of them**, so the strip leg leaves a line block alone.
///
/// The same bar [`crate::lines::MINIMUM`] sets, for the same reason: two consecutive rows carry a block and one row
/// carries a fragment of a heading.
///
/// **Either neighbour counts, and the first measurement said why.** Reading only the line below took **41** rows out
/// of *A Selection of Poetry by Rumi* and every one of them was the **last** row of a block — `|the treasure that is
/// yours!`, `|that work is over.` — because nothing follows it but a blank. A block's closing row is part of the block.
#[must_use]
pub fn is_a_block_row(line: &str, preceding: Option<&str>, following: Option<&str>) -> bool {
    let pipe = |candidate: Option<&str>| candidate.is_some_and(|next| next.trim_start().starts_with('|'));

    line.trim_start().starts_with('|') && (pipe(preceding) || pipe(following))
}

/// **A date and a time on one line**, which is what a web page prints beside a posting.
#[must_use]
pub fn is_a_browser_stamp(line: &str) -> bool {
    stamp().is_match(line)
}

/// **Capitals spaced one character at a time**, which is a page's display setting and not the book's text.
#[must_use]
pub fn is_spaced_capitals(line: &str) -> bool {
    spaced().is_match(line)
}

/// **Whether a line is a sentence and not a label**, and the test the repeated-line rule reads.
///
/// A book's own repeated line is a sentence — *The product of mass multiplied by acceleration.* — and a page's
/// repeated line is a label — *ORDER FROM BRIDGE OF LOVE USA*. The sentence opens with a capital and closes with a
/// full stop, and both halves are required, because a label may open with a capital.
#[must_use]
pub fn is_a_sentence(line: &str) -> bool {
    line.ends_with('.') && line.chars().next().is_some_and(char::is_uppercase)
}

/// **What one line is**, by the shapes above, in the order the rules are read — the first that fires names the line.
///
/// [`repeated`] holds the lines the entry prints more than once, which no single line can know.
#[must_use]
pub fn kind(line: &str, repeated: &HashSet<String>) -> Option<&'static str> {
    kind_with(line, (None, None), repeated)
}

/// **What one line is, read against the line below it** — the run is what tells a line block from a column fragment,
/// and no single line can see it.
pub fn kind_with(line: &str, neighbours: (Option<&str>, Option<&str>), repeated: &HashSet<String>) -> Option<&'static str> {
    let stripped = line.trim();

    // **A row of a line block is not furniture at all** (task `00382`), and it is not merely excused from the fragment
    // test either: falling through let it reach the repeated-label test below, and a verse line the book prints twice
    // is a label by that test. Measured on *A Selection of Poetry by Rumi*, where the strip leg took **44** rows and
    // **393** words out of the verse it had just been given back.
    if is_a_block_row(stripped, neighbours.0, neighbours.1) {
        return None;
    }
    if is_a_column_fragment(stripped) {
        return Some("column fragment");
    }
    if is_a_browser_stamp(stripped) {
        return Some("browser stamp");
    }
    if is_spaced_capitals(stripped) {
        return Some("letter-spaced capitals");
    }
    if stripped.chars().count() >= LABEL_MIN_CHARS && repeated.contains(stripped) && !is_a_sentence(stripped) {
        return Some("repeated label");
    }

    None
}

/// **The lines an entry prints more than once**, over its own chapters — what [`kind`] needs and no one line holds.
///
/// **The bar is a repeated line of the entry's own making**, counted across every chapter, because the site-wide
/// furniture of a printout is printed once per page and so once per chapter. A line printed once is kept whatever
/// its shape, and that is the reason a heading is never taken out by this leg.
#[must_use]
pub fn repeats(chapters: &[&str]) -> HashSet<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();

    for chapter in chapters {
        for line in chapter.lines().map(str::trim) {
            if line.len() > 20 && !line.starts_with("[[") {
                *counts.entry(line.to_string()).or_default() += 1;
            }
        }
    }

    counts.into_iter().filter(|(_, count)| *count > 1).map(|(line, _)| line).collect()
}

/// **One chapter with its furniture taken out**, and the count of what came out by shape.
#[derive(Debug, Clone, PartialEq)]
pub struct Stripped {
    /// The chapter as it reads once the furniture is gone.
    pub text: String,
    /// Every line taken out, with the line number it came from and the shape it was.
    pub removed: Vec<(usize, String, &'static str)>,
    /// How many lines each shape took, in [`FURNITURE_KINDS`] order — a shape that took nothing is reported at
    /// zero, for the reason [`crate::suspicions::counts`] gives.
    pub counts: BTreeMap<&'static str, usize>,
}

/// **The shapes in the order [`kind`] reads them**, so a report can name a shape that fired nothing.
pub const FURNITURE_KINDS: [&str; 4] = ["column fragment", "browser stamp", "letter-spaced capitals", "repeated label"];

/// **One chapter stripped**, and the blank lines a removal leaves behind collapsed.
///
/// **The collapse is one blank line and not none**, because a blank line is the chapter's own paragraph break and
/// taking it out would run two paragraphs together — the failure [`crate::prose`] measures at zero blank lines
/// across a page. Removing a line between two blanks leaves three, so the run is closed to one.
#[must_use]
pub fn strip(chapter: &str, repeated: &HashSet<String>) -> Stripped {
    let mut kept: Vec<&str> = Vec::new();
    let mut removed: Vec<(usize, String, &'static str)> = Vec::new();
    let mut counts: BTreeMap<&'static str, usize> =
        FURNITURE_KINDS.iter().map(|&kind| (kind, 0usize)).collect();

    let lines: Vec<&str> = chapter.lines().collect();

    for (index, line) in lines.iter().enumerate() {
        let position = index + 1;

        // **A heading, an anchor and a blank line are the chapter's furniture of a different kind** and are never
        // taken out here: `=` opens a block, `[[` places one, and the blank line is the paragraph break.
        let trimmed = line.trim();
        let structural = trimmed.is_empty() || trimmed.starts_with('=') || trimmed.starts_with("[[");

        // **The lines beside it are what tell a line block from a column fragment** (task `00382`), and no single
        // line holds it — so the reader is handed both neighbours and the run decides.
        let neighbours = (lines.get(index.wrapping_sub(1)).copied(), lines.get(index + 1).copied());

        match kind_with(line, neighbours, repeated) {
            Some(shape) if !structural => {
                *counts.get_mut(shape).expect("every kind is counted") += 1;
                removed.push((position, trimmed.to_string(), shape));
            }
            _ => {
                let blank = trimmed.is_empty();
                if blank && kept.last().is_some_and(|previous| previous.trim().is_empty()) {
                    continue;
                }
                kept.push(line);
            }
        }
    }

    Stripped { text: kept.join("\n") + if kept.is_empty() { "" } else { "\n" }, removed, counts }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repeated(lines: &[&str]) -> HashSet<String> {
        lines.iter().map(|&line| (*line).to_string()).collect()
    }

    #[test]
    fn a_column_fragment_is_taken_out_and_a_headed_block_is_not() {
        let both = repeated(&["|AN"]);

        assert_eq!(kind("|AN", &both), Some("column fragment"));
        assert_eq!(kind("= A Heading", &both), None, "a heading opens a block and this leg does not touch it");
    }

    #[test]
    fn a_browser_stamp_is_furniture_and_a_date_in_prose_is_not() {
        assert_eq!(kind("32 6/16/2002 1:12:17 PM", &HashSet::new()), Some("browser stamp"));
        assert_eq!(kind("The site is averaging 3000 page views per hour", &HashSet::new()), None);
    }

    #[test]
    fn spaced_capitals_are_a_page_setting_and_plain_capitals_are_the_books_own() {
        assert_eq!(kind("H E A D L I N E S", &HashSet::new()), Some("letter-spaced capitals"));
        assert_eq!(kind("WELCOME!", &HashSet::new()), None, "the book prints capitals whole");
    }

    #[test]
    fn both_stamps_the_entry_prints_are_read_as_the_same_shape() {
        assert_eq!(kind("32 6/16/2002 1:12:17 PM", &HashSet::new()), Some("browser stamp"));
        assert_eq!(kind("6/16/2002 12:58:05 PM", &HashSet::new()), Some("browser stamp"), "a one-digit day is the same stamp");
    }

    #[test]
    fn a_repeated_definition_is_the_books_own_and_a_repeated_label_is_not() {
        let twice = repeated(&["ORDER FROM BRIDGE OF LOVE USA"]);

        assert_eq!(kind("ORDER FROM BRIDGE OF LOVE USA", &twice), Some("repeated label"));
        assert_eq!(
            kind("The product of mass multiplied by acceleration.", &twice),
            None,
            "a glossary definition is the book's own and repeats across the chapters that use the term"
        );
    }

    #[test]
    fn a_single_letter_is_not_a_label_however_many_times_it_prints() {
        let twice = repeated(&["A"]);

        assert_eq!(kind("A", &twice), None, "a footnote mark is not a label");
    }

    #[test]
    fn a_line_printed_once_is_kept_whatever_its_shape() {
        assert_eq!(kind("ORDER FROM BRIDGE OF LOVE USA", &HashSet::new()), None, "one page prints it once");
    }

    #[test]
    fn the_paragraph_break_survives_a_removal_and_two_blanks_close_to_one() {
        let chapter = "first paragraph\n\n|AN\n\nsecond paragraph\n";

        let stripped = strip(chapter, &repeated(&["|AN"]));

        assert_eq!(stripped.text, "first paragraph\n\nsecond paragraph\n", "the break is kept and the run is closed");
        assert_eq!(stripped.removed.len(), 1);
        assert_eq!(stripped.removed[0].0, 3, "the line number is the chapter's own");
        assert_eq!(stripped.counts["column fragment"], 1);
        assert_eq!(stripped.counts["repeated label"], 0, "a shape that took nothing is reported at zero");
    }

    #[test]
    fn every_shape_is_counted_in_order_so_a_silent_rule_is_visible() {
        let stripped = strip("prose\n", &HashSet::new());

        for name in FURNITURE_KINDS {
            assert_eq!(
                stripped.counts.get(name).copied(),
                Some(0),
                "{name} carries a count even when it took nothing"
            );
        }
    }

    #[test]
    fn repeats_counts_a_line_only_across_the_whole_entry() {
        let chapters = ["ORDER FROM BRIDGE OF LOVE USA\nprose", "ORDER FROM BRIDGE OF LOVE USA\nprose"];

        assert!(repeats(&chapters).contains("ORDER FROM BRIDGE OF LOVE USA"));
        assert!(repeats(&["prose\n"]).is_empty(), "a line printed once is not furniture");
    }
}