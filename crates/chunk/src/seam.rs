//! The page seam: a word the page break split is rejoined (task `00315`).
//!
//! One concern. A composed page runs out mid-line, so the typesetter splits a word across the break and
//! the text layer hands back two halves: page 9's last line ends `…and the story of the blind men
//! beautifully illus` and page 10 resumes `trate the ways that frame of reference affects perceptions.`
//! Measured over *Science of Everyday Things*, the two halves land in **different chunks** — the first as
//! the carried tail of the sentence cut, the second as the next chunk's first body line — and `chunk.rs`
//! joins the blocks with `\n\n`, so the word never rejoins. The reader named it: a chunk that opens
//! `trate the ways…` is a chunk that opens mid-word.
//!
//! `prose.rs`'s [`prose::close_hyphens`] already closes a break **within** a page — U+00AD outright and the
//! ASCII rule between two word characters. This is the same arithmetic at the seam, and the seam has one
//! signal the interior does not: **whether the next page's first line is a paragraph start.** A book
//! indents a new paragraph, so a line that begins with an indented fragment opens a paragraph and the two
//! halves are unrelated; a line that begins with none continues the previous page's text and the split is
//! the seam's. Both halves of that signal are the page's own, read by `crates/extract` — `PageText.indents`
//! is the leading characters of each indented line — so nothing here knows a book's words.
//!
//! **Measured over five books, the class is universal and its size is not** (2026-12-16, the same route over
//! each book's chunks): seam wedges **115** (*Science of Everyday Things*, 357 chunks), **1 784** (*Netter
//! Atlas*, 183), **3** (*Sacred Geometry*, 15), **24** (*Spinoza*, 60), **68 645** (*Britannica* vol 7, 2
//! chunks — the collapse `00314` records). A rule written against one book's wedges would be wrong on the
//! other four, which is why the decision is a page's own geometry and not a word list.
//!
//! **What is not here.** A page with no text layer — an image the OCR leg substituted text into — has no
//! line geometry, so `crates/ocr` writes no `indents` and this module has nothing to read: the split has no
//! mark to close and the paragraph signal is absent. Those pages are `00289`/`00290`'s, not this one.

use std::collections::HashSet;

use crate::prose::{kept_lines, Furniture, MIN_FRAGMENT_CHARS};
use crate::syntax;

/// The book's own vocabulary — the tokens it prints, taken from its pages.
///
/// **One concern: deciding whether two lines are one word** (task `00315`, residue 1). At the seam the page
/// can answer it, because a new paragraph indents ([`is_continuation`]). **Inside a page it cannot**, and the
/// measurement is why: `…resistance of an object to a` + `change in its motion`, `Quantum Mechanics: Princi` +
/// `ples of Modern Physics` and `…at speeds` + `approaching c` are the same shape, because every line of a
/// justified paragraph ends on a letter and the next opens lowercase. A rule reading that shape fuses
/// `speeds` onto `approaching`, which is the failure the first version of `prose::join_lines` produced.
///
/// **The test is the book itself: the two halves are one word when the book prints the word.** Measured on
/// *Science of Everyday Things*, page 10 runs out at `…beautifully illus` and resumes `trate the ways…`, and
/// **`illustrate` appears 13 times across 36 chunks** of that same book — so the concatenation is a word the
/// book prints. `most` + `important` is not, and neither is `the` + `metric`.
///
/// **Built from the pages, not from the chunks.** The chunks are this leg's own output, so a vocabulary
/// taken from them carries the fusions it would go on to make: the first measurement of the rule read
/// `offorce`, `footand` and `thegovernor` as words, and every one of them is a pair this leg had already
/// fused. The pages hold the halves apart, which is what makes them a reference.
#[derive(Default)]
pub struct Words {
    tokens: HashSet<String>,
}

impl Words {
    /// Every token the pages print, lowercased and reduced to letters.
    #[must_use]
    pub fn from(pages: &[&str]) -> Self {
        let tokens = pages
            .iter()
            .flat_map(|page| page.split(|character: char| !character.is_alphanumeric()))
            .filter(|token| !token.is_empty())
            .map(|token| token.to_lowercase())
            .collect::<HashSet<String>>();

        Self { tokens }
    }

    /// Whether the two halves form a word the book prints.
    ///
    /// Only letters are compared, because the halves carry the typesetter's marks: `Co-noniste` +
    /// `contemporain.` is `co-nonistecontemporain`, and neither half is a word on its own.
    #[must_use]
    pub fn prints_join(&self, previous: &str, following: &str) -> bool {
        let head = trailing_letters(previous.trim_end());
        let tail = leading_letters(following.trim());

        if head.is_empty() || tail.is_empty() {
            return false;
        }

        self.tokens.contains(&format!("{head}{tail}").to_lowercase())
    }

    /// Whether the book prints `token` on its own, letters only.
    ///
    /// **The diagnostic beside the join rule** (`crates/chunk/examples/splits.rs`): the page's own break
    /// byte is sorted into four cells against this — **922** both halves printed, **615** head only,
    /// **784** tail only, **2 006** neither over **4 327** breaks — and the cells overlap, which is the
    /// measurement that says the break does not carry the word boundary. See `engine/text.rs`.
    #[must_use]
    pub fn prints_token(&self, token: &str) -> bool {
        let letters: String = token
            .chars()
            .filter(|character| character.is_alphanumeric())
            .collect::<String>()
            .to_lowercase();

        !letters.is_empty() && self.tokens.contains(&letters)
    }
}

fn trailing_letters(text: &str) -> String {
    text.chars()
        .rev()
        .take_while(|character| character.is_alphanumeric())
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

fn leading_letters(text: &str) -> String {
    text.chars().take_while(|character| character.is_alphanumeric()).collect()
}

/// The shortest tail a split word can have and still be a fragment rather than a whole word.
///
/// **The bound is three, and it refuses `of`, `an`, `in` and `is`.** A page whose text ends `a matter of`
/// and whose next page opens `thing itself.` is not a split word, and two characters is below the bound.
///
/// **Length does not reach `the`, and the measurement says so.** `…the English system, the` + `metric
/// system is neatly…` is a word boundary, not a split — `the` is three characters, exactly the bound — so
/// the second guard is the page's own: a new paragraph indents on the new page, so [`is_continuation`]
/// answers false and the two blocks stay apart. The two guards are not redundant: length takes the short
/// words wherever the page marks nothing, and the indent takes the word boundary wherever the page marks a
/// paragraph.
pub const MIN_FRACTURED_CHARS: usize = 3;

/// Rejoin the previous page's last block with the next page's first block when the break split a word.
///
/// `None` is the answer whenever the two blocks are separate, and the caller keeps them separate — so a
/// wrong `None` costs a paragraph break and a wrong `Some` costs a fused word. That asymmetry is why every
/// guard here is a **page fact** and not a guess:
///
/// - `continuation` — the next page's first kept line is not an indented paragraph start
///   ([`is_continuation`]);
/// - the previous block ends on a letter, so no sentence, heading, citation or source line is joined;
/// - the following block starts lowercase, so a capitalised line — a heading, a caption, a run-in title —
///   is not fused onto the tail;
/// - the previous block's last token is at least [`MIN_FRACTURED_CHARS`] characters, so a two-letter word
///   at the break is not fused onto the next page's first word.
pub fn split_word(previous: &str, following: &str, continuation: bool) -> Option<String> {
    let previous = previous.trim_end();
    let following = following.trim();

    if !continuation || !ends_mid_word(previous) || !starts_lowercase(following) {
        return None;
    }

    let tail = previous.split_whitespace().next_back().unwrap_or_default();
    if tail.chars().count() < MIN_FRACTURED_CHARS {
        return None;
    }

    Some(join(previous, following))
}

/// Whether the carried tail runs on into the next block, **at a word boundary**.
///
/// **The cut can land between two whole words** (task `00315`, residue 1), and the measurement is what
/// separates it from a split. Of the eleven wedges that survived *Science of Everyday Things*, every one ends
/// the carry on a whole short word — `…the resistance of an object to a`, `…throughout the universe, there
/// is`, `Rather, it` — and the next chunk opens lowercase, so the sentence runs on and the paragraph break is
/// the defect. [`split_word`] refuses those by length, and without this they would stay broken: the sentence
/// is whole and the two words are separate, so the join takes **no space out** and only the break away.
///
/// A heading, a citation and a source line are not prose, and a capitalised opening — a run-in title, a new
/// sentence — is not a continuation.
#[must_use]
pub fn continues(previous: &str, following: &str) -> bool {
    let previous = previous.trim_end();
    let following = following.trim();

    if syntax::is_heading(following) || syntax::is_emphasis(following) || syntax::is_figure(following) {
        return false;
    }

    ends_on_a_mark(previous) && following.chars().next().is_some_and(char::is_lowercase)
}

/// Whether the previous block stopped **inside a sentence**, and not at its end.
///
/// **A comma, a semicolon and a colon carry on; a full stop does not**, and `00015` is the measurement. The
/// reader named that chunk: p15's last line is `…Galileo and later Newton,` and p16's first is
/// `through their studies…`, so one sentence is printed as two paragraphs — and the reason the seam missed it is
/// that `is_alphanumeric` refuses a comma, which is the mark the sentence stops *on* rather than *at*.
///
/// **`Mass is conserved.` + `and charge is conserved.` stays apart**, and that is the test the full stop keeps:
/// a sentence ending on a full stop is a sentence ending, and joining it would run two thoughts together.
// **The ellipsis carries on too, and the measurement is the reader's own chunk** (task `00331`, rule 17). The
/// text layer prints it two ways — U+2026 and three ASCII dots — and `00015` carries the second: its last line
/// ends `…for most people, to whom Newtonian physics...` and `00016` opens `were perfectly comprehensible…`, so one
/// sentence is printed as two paragraphs. Measured over the **362** page breaks of the carried **363**: **35** open
/// lower-case, **30** of them end on a full stop and stay apart by the test above, **4** carry a figure citation
/// as the page's last prose block, and the **1** left is this one.
fn ends_on_a_mark(previous: &str) -> bool {
    let tail = previous.trim_end();

    tail.ends_with('…') || tail.ends_with("...") || tail.chars().last().is_some_and(|character| {
        character.is_alphanumeric() || matches!(character, ',' | ';' | ':')
    })
}

/// Whether a page's first kept line continues the previous page rather than opening a paragraph.
///
/// True when the line is not the start of an indented paragraph, and false when the page marks no
/// paragraph starts at all — a page with no `indents` cannot say, and **a page that cannot say is read as a
/// continuation**, because the alternative reading is that every page opens a new paragraph and no split
/// word is ever rejoined. The book's own furniture is taken out first (`prose::kept_lines`), so a running
/// head or a section name does not answer the question in place of the body's first line.
pub fn is_continuation(text: &str, fragments: &[String], furniture: &Furniture) -> bool {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

    kept_lines(&lines, furniture)
        .first()
        .map(|line| !paragraph_start(line, fragments))
        .unwrap_or(false)
}

/// A line opens a paragraph when the page indented it: one of the page's fragments leads the line.
fn paragraph_start(line: &str, fragments: &[String]) -> bool {
    fragments
        .iter()
        .map(|fragment| fragment.trim())
        .filter(|fragment| fragment.chars().count() >= MIN_FRAGMENT_CHARS)
        .any(|fragment| line.starts_with(fragment))
}

/// The previous block ran out inside a word, so the page ended mid-word.
///
/// A heading, a citation and a source line all fail this: `## Frame of Reference` ends on a letter too, so
/// the heading is refused by its own marker and the citation by its closing parenthesis. **A trailing
/// hyphen passes**, because that hyphen is the typesetter's mark on the same split — `conser-` at the foot
/// of a page is `conservation` continued, and [`join`] closes it the way `close_hyphens` closes it.
fn ends_mid_word(previous: &str) -> bool {
    let ends = previous.chars().last();

    !syntax::is_heading(previous)
        && ends.is_some_and(|character| character.is_alphanumeric() || character == '-' || character == '\u{ad}')
}

fn starts_lowercase(following: &str) -> bool {
    following.chars().next().is_some_and(|character| character.is_lowercase())
}

/// The two halves, without a space — the break fell **inside** the word, so a space would be wrong.
///
/// A trailing hyphen is the same case with a mark on it: `conser-` + `vation` is `conservation`, and the
/// hyphen goes with it, which is `prose::close_hyphens`' own rule applied at the seam.
fn join(previous: &str, following: &str) -> String {
    let tail = previous.trim_end();
    let head = following.trim_start();

    let stripped: String = tail
        .chars()
        .rev()
        .skip_while(|character| *character == '-' || *character == '\u{ad}')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    format!("{stripped}{head}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The measured case (task `00315`, residue 1): page 9 ends `…beautifully illus`, page 10 resumes
    /// `trate the ways…`, and `trate` is not one of page 10's indented paragraph starts.
    #[test]
    fn a_word_split_across_the_seam_rejoins() {
        let joined = split_word(
            "On a complex level, syadvada is an illustration of relativity. And the story of the blind men beautifully illus",
            "trate the ways that frame of reference affects perceptions.",
            true,
        )
        .expect("the seam split a word and the next line continues it");

        assert!(joined.ends_with("illustrate the ways that frame of reference affects perceptions."));
    }

    /// The two guards, each measured on its own case: a short whole word by length, a word boundary by the
    /// page's own indent.
    #[test]
    fn a_short_whole_word_is_refused_by_length() {
        assert!(split_word("a matter of", "thing itself.", true).is_none());
    }

    #[test]
    fn a_word_boundary_is_refused_by_the_pages_own_indent() {
        assert!(split_word("the English system, the", "metric system is neatly described.", false).is_none());
    }

    /// A paragraph start on the next page is a new paragraph, not a continuation.
    #[test]
    fn a_paragraph_start_stops_the_join() {
        assert!(split_word("…beautifully illus", "trate the ways…", false).is_none());
    }

    /// A heading, a citation and a source line are not prose tails.
    #[test]
    fn a_heading_a_citation_and_a_source_line_are_not_joined() {
        assert!(split_word("## Frame of Reference", "trate the ways…", true).is_none());
        assert!(split_word("![figure](figures/p00009-00.png)", "trate the ways…", true).is_none());
        assert!(split_word("*Title added by the pipeline*", "trate the ways…", true).is_none());
    }

    /// A capitalised first line — a heading, a caption, a run-in title — is not fused onto the tail.
    #[test]
    fn a_capitalised_line_is_not_fused() {
        assert!(split_word("…beautifully illus", "FRAME OF REFERENCE", true).is_none());
    }

    /// A sentence end is not a split word: the tail already closed.
    #[test]
    fn a_closed_sentence_is_not_joined() {
        assert!(split_word("Mass is conserved at rest.", "The momentum of a system", true).is_none());
    }

    /// The hyphen case, closed at the seam the way `close_hyphens` closes it inside a page.
    #[test]
    fn a_trailing_hyphen_is_closed_at_the_seam() {
        let joined = split_word("the conser-", "vation of both linear momentum", true).expect("the hyphen closes");

        assert!(joined.ends_with("conservation of both linear momentum"));
    }

    /// An indented line opens a paragraph; an unindented one continues.
    #[test]
    fn the_paragraph_signal_reads_the_pages_own_indents() {
        let fragments = vec!["These two terms, of cour".to_string(), "AMERICA AND CHINA: FRAME".to_string()];

        assert!(paragraph_start("These two terms, of course, are not", &fragments));
        assert!(!paragraph_start("trate the ways that frame of reference affects perceptions.", &fragments));
    }

    /// **The book prints the whole word, so the two halves are one word** (task `00315`, residue 1). The
    /// measured case: page 10 of *Science of Everyday Things* runs out at `…beautifully illus` and resumes
    /// `trate the ways…`, and the book uses `illustrate` elsewhere.
    #[test]
    fn a_split_word_is_a_word_the_book_prints() {
        let words = Words::from(&[
            "the story of the blind men beautifully illus",
            "trate the ways that frame of reference affects perceptions.",
            "a topic that can illustrate the principle in another way",
        ]);

        assert!(words.prints_join("…beautifully illus", "trate the ways…"));
    }

    /// **Two whole words beside each other are not one word** — the shape that made the first version of the
    /// join fuse `speeds` onto `approaching`.
    #[test]
    fn an_ordinary_pair_is_not_a_word_the_book_prints() {
        let words = Words::from(&["Mass itself is relative at speeds", "approaching c, and becomes greater"]);

        assert!(!words.prints_join("…at speeds", "approaching c"));
        assert!(!words.prints_join("the English system, the", "metric system is neatly"));
    }

    /// **A vocabulary taken from the chunks would carry this leg's own fusions**, so the pages are the
    /// reference and an empty one answers nothing.
    #[test]
    fn an_empty_vocabulary_answers_nothing() {
        assert!(!Words::default().prints_join("…beautifully illus", "trate the ways…"));
    }

    /// **A word boundary at the cut is a sentence continuing** (task `00315`, residue 1). Measured on *Science
    /// of Everyday Things*, `…the resistance of an object to a` + `change in its motion` and `Rather, it` +
    /// `reaches its maximum density at 39.2°F` are both mid-sentence, and `split_word` refuses them by length.
    #[test]
    fn a_word_boundary_at_the_cut_continues_the_sentence() {
        assert!(continues("…the resistance of an object to a", "change in its motion—including a calculation."));
        assert!(continues("Rather, it", "reaches its maximum density at 39.2°F"));
    }

    /// A capitalised opening, a citation and a heading are not continuations.
    #[test]
    fn a_capitalised_or_marked_opening_is_not_a_continuation() {
        assert!(!continues("…the judgment is made.", "These two terms, of course, have…"));
        assert!(!continues("…beautifully illus", "![figure](figures/p00009-00.png)"));
        assert!(!continues("…beautifully illus", "## Frame of Reference"));
        assert!(!continues("Mass is conserved.", "and charge is conserved."), "a full stop ends a sentence");
        // **The reader's `00015`**, and the marks that carry on are a comma, a semicolon and a colon.
        assert!(continues("…Galileo and later Newton,", "through their studies of the heavens…"));
        assert!(continues("…three states of matter;", "and the fourth is plasma"));
        assert!(!continues("…Newton,", "## Frame of Reference"), "a heading is not a continuation");
        assert!(!continues("…Newton,", "![figure](figures/p00016-00.png)"), "a figure is not a continuation");
    }

    /// **The ellipsis carries on** (task `00331`, rule 17), in both shapes the text layer prints it. The reader's
    /// `00015` is the second: the carried chunk ends `…to whom Newtonian physics...` and `00016` opens
    /// `were perfectly comprehensible…`, so one sentence was printed as two paragraphs.
    #[test]
    fn an_ellipsis_carries_the_sentence_on() {
        assert!(continues("…for most people, to whom Newtonian physics...", "were perfectly comprehensible…"));
        assert!(continues("…for most people, to whom Newtonian physics…", "were perfectly comprehensible…"));
        // **The full stop still ends the sentence**, so the ellipsis is not a licence to join anything.
        assert!(!continues("…the road forward would be a long one.", "one of the world's greatest…"));
    }

    /// A page the book prints no paragraph starts for is read as a continuation.
    #[test]
    fn a_page_with_no_indents_is_read_as_a_continuation() {
        let furniture = Furniture::default();

        assert!(is_continuation("Frame of\nReference\ntrate the ways that frame of reference affects.", &[], &furniture));
        assert!(!is_continuation("", &[], &furniture));
    }
}