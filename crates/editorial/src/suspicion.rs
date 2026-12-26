//! **The finished book, read for what looks wrong** (task `00400`).
//!
//! Every measure the pipeline carries is taken on the **page** — the extraction's confidence, the layout model's
//! regions, the word agreement between a source and an edition. None is taken on the **output**, which is the thing
//! the reader judges. Their own words in `00378`: *"The final output is what matters, if it's bad then the assembled
//! book will be bad."*
//!
//! ## The reader's instruction, 2026-12-24
//!
//! > *"Can we add some heuristics to detect a suspicous defect on the final adoc output so that if we found some
//! > suspicious content, we can make an extra model vision pass on it to make sure whether it is correct or it is a
//! > defect?"* … *"the role of the model vision pass is to verify if the suspicion is correct that there is a problem,
//! > NOT to verify that the exact look and layout of the original PDF page must match the suspicious output."*
//!
//! So this module **flags**, and the vision pass **confirms**. Nothing here retouches anything: the reader's step 4 is
//! a deterministic rule change, and `00378` carries the precedent of a rule proposed, measured and **dropped** because
//! an all-capital display rule took **11%** of Britannica's own content lines with it.
//!
//! ## Why this is not [`chunk::suspicions`], and the two do not drift
//!
//! [`chunk::suspicions`] (task `00367`, **380** lines) is *"the one home of the rules"* for a **chapter's words** — a
//! suspicion carries a line, a **column** and a word, because its consumer is `--restore-entry`, which opens the file
//! at a character and puts a model there. This module carries **places** in the **assembled book**, because its
//! consumer is a vision pass on a page and the reader read `book.adoc`.
//!
//! The two were measured apart rather than merged, and the overlap is named: a **lowercase paragraph opening** is
//! `chunk::suspicions`' `lowercase-start` already, with a better rule than this file would write — its `opens()`
//! separates a paragraph opening from a **wrapped continuation line**, and the measurement is **89** of Science's
//! **619** flagged lines against **93** of Britannica's **320**, the samples being `prices`, `so`, `use`, `another`,
//! `likewise,`. **`another` is the reader's own `7.14` finding**, so the rule that catches it already exists and is
//! not written twice here.
//!
//! ## The two shapes, and the books they were measured on
//!
//! Each is run over every live entry, because a rule tuned to one book is what the reader's earlier worry named
//! (*"the adoc produced for britannica seems to have a lot of cut words, and it's probably because of the rules"*). The
//! two books `00378` measured at **1%** and **0%** page furniture are the control.
//!
//! | Shape | Physics | Britannica | Icke | What it is |
//! | --- | --- | --- | --- | --- |
//! | [`GLOSSARY_IN_PROSE`] | **5** | **0** | **0** | A glossary entry written **inside** a prose sentence, so the sentence is cut and the entry runs on inside it |
//! | [`STRAY_MARK`] | **46** | **0** | **21** | A `.` or `,` straight in front of a caption's first letter |
//!
//! **Both separate the books**, which is why these two and not four: the wider shapes this file first measured — a
//! paragraph opening lowercase at **135 / 53 / 28** and a paragraph ending on a comma at **16 / 12 / 12** — fire on
//! every book, so they carry the page breaks a book prints and not a defect, and they are left to
//! [`chunk::suspicions`] and to the page-break leg.
//!
//! ## The reader's own four, located
//!
//! The reader read `book.adoc` under the Science of Everyday archive and numbered sections by their heading path, so
//! **the numbers appear nowhere in the file** — **0** headings end in a dot and **0** `[0-9].[0-9]` strings are in the
//! derived copy. All four were found by the path and not by the text:
//!
//! - **`6.2.1 Mass`** — `book.adoc:526`, under *Density and Volume* → *HOW IT WORKS* → *Mass*: the sentence *"it would
//!   be expressed as —clearly, a much more complicated formula"* carries a dash joining two clauses with **no equation
//!   between them**, the first of the two places `00372` measured.
//! - **`7.8`** — `book.adoc:696`, *ROCKETING THROUGH SPACE*: the sentence is cut at *"…irrelevant to the operation
//!   of"* and `CONSERVATION LAWS:: A set of principles…` runs on inside it. That is `book.adoc:698`, the first of the
//!   **five** [`GLOSSARY_IN_PROSE`] flags.
//! - **`7.8`, the bold run** — an AsciiDoc description-list **term renders bold**, so an entry written as inline
//!   `TERM:: definition` prints a bolded run inside prose. The same line.
//! - **`7.14`** — `book.adoc:792`, *REDUCING ITS EFFECTS*: `book.adoc:812` carries `.WHEN PARACHUTISTS LAND, THEY KEEP
//!   THEIR KNEES`, a [`STRAY_MARK`], and `book.adoc:815` opens *"another so that they collide head-on."* — the
//!   `lowercase-start` rule of [`chunk::suspicions`], whose own measured sample carries `another`.

use std::collections::BTreeMap;

/// **A glossary entry written inside a prose line** — the description-list marker `::` preceded by lowercase prose.
///
/// A definition-list entry **starts its line with its own term**, so the marker is legitimate there: `book.adoc:2876`
/// opens `DALTON'S LAW OF PARTIAL PRESSURE:: A statement…` and carries no lowercase word before the marker. The defect
/// is prose running on before it, which is what the five flags are.
pub const GLOSSARY_IN_PROSE: &str = "glossary-inside-prose";

/// **A stray mark in front of a caption** — `.` or `,` with a letter straight after it, no space between.
pub const STRAY_MARK: &str = "stray-mark";

/// Every shape this file reads, in the order a report names them.
pub const SHAPES: &[&str] = &[GLOSSARY_IN_PROSE, STRAY_MARK];

/// **One suspicious place**, with the shape that flagged it and the line it is on.
///
/// The line number is the book's own, so the reader can put the flag beside the line without searching for it. There
/// is no column, because the consumer is a vision pass on a page and not a repair at a character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suspicion {
    /// Which shape raised it, one of [`SHAPES`].
    pub shape: &'static str,
    /// The 1-based line number in the text the scan was given.
    pub line: usize,
    /// The line itself, trimmed.
    pub text: String,
}

/// **How much of a flagged line a report carries**, so the file stays readable beside the book.
pub const EXCERPT_CHARS: usize = 80;

/// **A flagged line, cut to what a reader can match against the book** — at a character and not at a byte, the
/// measured case being a Greek title.
///
/// **One home and not two**, because `--suspicion-entry` and `--confirm-entry` both report a line and two cuts drift
/// the first time one is extended — the same reason this module carries [`is_mark`] rather than a second test of what
/// the edition's furniture is.
#[must_use]
pub fn excerpt(text: &str) -> String {
    let count = text.chars().count();

    if count <= EXCERPT_CHARS {
        return text.to_string();
    }

    let head: String = text.chars().take(EXCERPT_CHARS).collect();
    format!("{head}…")
}

/// **Whether a line is one of the edition's own marks and not prose.**
///
/// [`chunk::suspicions::machinery`] is taken rather than restated, so the two scans cannot disagree about what a
/// heading, an anchor or a figure is. **Two forms are added here and not there**: an AsciiDoc style line (`[stem]`,
/// `[latex]`) and a block delimiter (`----`, `....`), because the equation block's own lines are the page's text and
/// `00372` keeps them as the page prints them — so a mark inside one is not a caption defect.
#[must_use]
pub fn is_mark(line: &str) -> bool {
    let trimmed = line.trim_start();

    chunk::suspicions::machinery(line)
        || trimmed.starts_with("----")
        || trimmed.starts_with("....")
        || trimmed.starts_with("[stem]")
        || trimmed.starts_with("[latex]")
        || trimmed.starts_with("[latexdv]")
}

/// **A stray mark in front of a caption** — the measured case is `book.adoc:812`, `.WHEN PARACHUTISTS LAND, THEY KEEP
/// THEIR KNEES`. A line that is **only** the mark is not flagged: the page's own punctuation inside an equation box is
/// kept as the page prints it, which is `00372`'s measurement on pages 43, 183 and 270.
fn stray_mark(line: &str) -> Option<&'static str> {
    let mut characters = line.chars();
    let mark = characters.next()?;

    if mark != '.' && mark != ',' {
        return None;
    }

    characters.next().is_some_and(|next| next.is_alphabetic()).then_some(STRAY_MARK)
}

/// **A glossary entry written inside a prose line** — `::` preceded by a lowercase letter.
///
/// The test is the case and not the count: a term at the head of its line carries no lowercase word before the
/// marker, so the entry is a definition list, and prose running on before it is the sentence cut in two.
fn glossary_in_prose(line: &str) -> Option<&'static str> {
    let position = line.find("::")?;
    let before = line.get(..position)?;

    before.chars().any(char::is_lowercase).then_some(GLOSSARY_IN_PROSE)
}

/// **The finished edition, scanned** — every shape, over every line.
///
/// Read-only by construction: the scan writes nothing and changes nothing, because the reader's step 2 is a
/// confirmation and step 4 is a rule change, and the two sit behind this one.
#[must_use]
pub fn scan(text: &str) -> Vec<Suspicion> {
    let lines: Vec<&str> = text.lines().collect();

    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let number = index + 1;
            let trimmed = line.trim();

            if trimmed.is_empty() || is_mark(trimmed) {
                return None;
            }

            let shape = stray_mark(trimmed).or_else(|| glossary_in_prose(trimmed))?;

            // **A line straight above a figure is that figure's caption**, and there the leading mark is the caption
            // marker the writer puts there rather than a stray mark — `chunk::syntax` writes `.caption` above
            // `image::`. Measured on the reader's book: the page prints `THE FOUR ELEMENTS.` with **no** leading dot,
            // the vision pass answered **no**, and the mark is the edition's own. **46** flags of **51** were this.
            if shape == STRAY_MARK && above_a_figure(&lines, index) {
                return None;
            }

            Some(Suspicion { shape, line: number, text: trimmed.to_string() })
        })
        .collect()
}

/// **Whether a figure follows the line at `index`**, past any blank lines between them.
///
/// The blank lines are stepped over because the writer puts one between a caption and its figure, so a caption is read
/// against the figure it belongs to and not against the line below it.
fn above_a_figure(lines: &[&str], index: usize) -> bool {
    lines
        .iter()
        .skip(index + 1)
        .map(|line| line.trim_start())
        .find(|line| !line.is_empty())
        .is_some_and(|line| line.starts_with("image::"))
}

/// **The flags, counted by shape** — every shape named, including the ones that fired nowhere.
///
/// A count reported only where something fired reads as a clean book, and the control books are what tells the two
/// apart.
#[must_use]
pub fn counts(suspicions: &[Suspicion]) -> BTreeMap<&'static str, usize> {
    let mut out: BTreeMap<&'static str, usize> = SHAPES.iter().map(|shape| (*shape, 0)).collect();

    for suspicion in suspicions {
        *out.entry(suspicion.shape).or_default() += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader's own line, `book.adoc:698` — a sentence cut at *"the operation of"* with a glossary inside it.
    const CUT: &str = "Not only is \u{201c}pushing\u{201d} irrelevant to the operation of CONSERVATION LAWS:: A set of principles describing physical properties.";

    /// A definition-list entry at the head of its line, `book.adoc:2876` — the term carries no lowercase word.
    const ENTRY: &str = "DALTON\u{2019}S LAW OF PARTIAL PRESSURE:: A statement, derived by the English chemist John Dalton.";

    /// **A glossary written inside a prose sentence is flagged.**
    #[test]
    fn a_glossary_inside_a_sentence_is_a_flag() {
        assert_eq!(glossary_in_prose(CUT), Some(GLOSSARY_IN_PROSE));
        assert_eq!(scan(CUT).len(), 1);
    }

    /// **An entry at the head of its line is not** — the marker is legitimate where the term opens the line.
    #[test]
    fn a_definition_at_the_head_of_its_line_is_not_a_flag() {
        assert_eq!(glossary_in_prose(ENTRY), None);
        assert_eq!(scan(ENTRY).iter().filter(|s| s.shape == GLOSSARY_IN_PROSE).count(), 0);
    }

    /// **A stray mark in front of a caption is flagged** — the reader's `7.14`, `book.adoc:812`.
    #[test]
    fn a_mark_in_front_of_a_caption_is_a_flag() {
        assert_eq!(stray_mark(".WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES"), Some(STRAY_MARK));
        assert_eq!(stray_mark(",THE CARGO BAY OF THE SPACE SHUTTLE"), Some(STRAY_MARK));
    }

    /// **A line that is only the mark is not** — the page's own punctuation inside an equation box is kept.
    #[test]
    fn a_lone_mark_is_not_a_flag() {
        assert_eq!(stray_mark("."), None);
        assert_eq!(stray_mark(","), None);
        assert_eq!(stray_mark(". f = 1"), None, "the mark is followed by a space, not a letter");
    }

    /// **A heading, an anchor and an equation block are not prose**, so the block's own lines are read as the page
    /// prints them and a heading is not.
    #[test]
    fn the_marks_are_not_scanned_as_prose() {
        let text = "== A CHAPTER\n\n[[chapter-00005-x]]\n\n[stem]\n----\n.\na = \u{2206}v\n----\n";

        assert_eq!(scan(text).len(), 0, "the heading, the anchor and the block's own lines carry nothing");
    }

    /// **The reader's own caption line is flagged at its own line number.**
    #[test]
    fn the_flag_carries_the_line_it_was_read_from() {
        let text = "image::p00043-00.png[figure, 407, 538]\n\n.WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES\n";

        let flagged = scan(text);

        assert_eq!(flagged.len(), 1);
        assert_eq!(flagged[0].shape, STRAY_MARK);
        assert_eq!(flagged[0].line, 3);
    }

    /// **A caption above its figure is not a stray mark** — the leading dot is the caption marker the writer puts there,
    /// and the page's own reading of it came back **no**. Measured: **46** of the reader's **51** flags were this.
    #[test]
    fn a_caption_above_its_figure_is_not_a_flag() {
        let text = "(The Bettmann Archive. Reproduced by permission.)\n\n.THE FOUR ELEMENTS.\nimage::p00021-00.png[figure, 406, 532]\n";

        assert_eq!(scan(text).len(), 0, "the caption's own mark is the marker and not a defect");
    }

    /// **A blank line between them is stepped over**, because the writer puts one between a caption and its figure.
    #[test]
    fn a_caption_is_read_against_the_figure_and_not_the_next_line() {
        let text = ".THE FOUR ELEMENTS.\n\n\nimage::p00021-00.png[figure, 406, 532]\n";

        assert_eq!(scan(text).len(), 0);
        assert!(above_a_figure(&[".A", "", "image::x.png[]"], 0), "the figure is two lines down");
        assert!(!above_a_figure(&[".A", "body text"], 0), "a line above prose is not a caption");
    }

    /// **A mark above prose still fires**, so the rule narrows the caption and not the shape.
    #[test]
    fn a_stray_mark_above_prose_is_still_a_flag() {
        let text = ".WHEN PARACHUTISTS LAND, THEY KEEP THEIR KNEES\n\nthe body text that follows\n";

        let flagged = scan(text);

        assert_eq!(flagged.len(), 1);
        assert_eq!(flagged[0].shape, STRAY_MARK);
    }

    /// **The cut is at a character and not at a byte**, and a short line is carried whole.
    #[test]
    fn the_excerpt_is_cut_at_a_character() {
        let long = "x".repeat(EXCERPT_CHARS + 20);

        assert_eq!(excerpt(&long).chars().count(), EXCERPT_CHARS + 1, "the cut adds one marker and nothing else");
        assert_eq!(excerpt("short"), "short");
        assert_eq!(excerpt(CUT).chars().count(), EXCERPT_CHARS + 1, "the reader's own line runs past the cut");
    }

    /// **Every shape is named at zero**, so a clean book reports as measured and not as silent.
    #[test]
    fn every_shape_is_reported_even_where_nothing_fired() {
        let counts = counts(&[]);

        assert_eq!(counts.len(), SHAPES.len());
        for shape in SHAPES {
            assert_eq!(counts.get(*shape).copied(), Some(0), "{shape} is named at zero");
        }
    }
}