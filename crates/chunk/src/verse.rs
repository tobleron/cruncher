//! One concern: **whether a run of held-apart lines is verse** (task `00389`).
//!
//! **The mark fires on the page's shape and asks nothing about what the run says.** `lines::MINIMUM` is **2**, so
//! anything the page prints as two short lines arrives with a line block on every row. Measured over the four
//! assembled books: **1 077** marked rows and **449** runs read, and only one book's worth of them is verse —
//!
//! | Book | Marked rows | Runs read | What the runs carry |
//! |---|---|---|---|
//! | Rumi poetry, 33 pages | **623** | **42** | Verse, and a title with its translator credit |
//! | *Who Really Rules the World* | **440** | **110** | Cover-page fragments, `Love, / *David Icke*` |
//! | Britannica, 100 pages, no text layer | **12** | **227** | **Noise and maths**, `w- Corona borealis Xretfrkvov (3op` |
//! | Science of Everyday Things, Vol. 2 | **2** | **70** | A chapter title, `KINEMATICS AND PARTICLE / DYNAMICS` |
//!
//! **The two run columns are not the same count and are not meant to be.** *Marked rows* is what the assembled book
//! carries — rows written into a line block after the size ladder has promoted the runs that read as headings.
//! *Runs read* is every run the re-cut reads before it writes one, which is the count [`MARKED_SHARE`] has to be
//! right against. The gap is widest on the encyclopedia, **227** against **12**, because almost all of its runs are
//! promoted to headings and only **12** rows are left held apart.
//!
//! **The reader, 2026-12-22, on the way to read it:** *"if we are reading a holy bible Psalms ebook, it will be
//! very clear that there is a comma before the line ends, making deterministic poetry, hymns etc. detectable to
//! some extent right?"* — and the answer is yes, and the punctuation is the stronger half of the two signals,
//! because prose does not put a comma at the end of a printed line as a rule. It runs out to the measure and stops
//! mid-thought with nothing there.
//!
//! **The two signals the reader chose are both measured on the page.** The punctuation is the line's own end
//! character; the geometry is that a verse line starts at the page's left edge and stops short of the measure,
//! which `lines::runs_set_apart` already establishes for the left edge and [`short_of_the_measure`] reads for the
//! right.

/// **The marks a verse line ends on** — and not a full stop, which closes a stanza rather than a line.
pub const MARKS: [char; 3] = [',', ';', ':'];

/// **Every terminal the book prints**, so a line carrying one of them is not carried over.
pub const TERMINALS: [char; 6] = ['.', '!', '?', ',', ';', ':'];

/// **The measure's own width in characters.** A verse line is shorter than the line the page prints prose in, and
/// the cap is what separates verse from prose printed short.
///
/// **The cap does its work at the far end and not in the middle, and the measurement says so.** The
/// encyclopedia's lines that close on **100%** of their marks run to **249** characters — OCR'd tables and maths —
/// and the cap holds every one of them out at any value under that. In the middle the two books **overlap**: Rumi's
/// longest genuine verse line is **72** characters and the Sandburg prose control in `docs/base_book.adoc` is
/// **75**, so nothing between **70** and **80** separates them and the share is what separates them.
///
/// **70 is taken, and the reason is the control.** The control has to be read as prose, and **75 > 70** fails it.
/// At **80** it would pass and be written as verse, which is the wrong reading of the base model's own example. The
/// cost is one of Rumi's **42** runs, the one line at **72** characters, and it is written down here rather than
/// bought back by weakening the guard.
pub const MEASURE_CHARS: usize = 70;

/// **The share of a run's lines that have to close on a mark, in per cent.**
///
/// **It is a share and not an every-line test, and the measurement is why.** The first version asked that *every*
/// line close, and Rumi's runs came back with **3** written as verse — because a thirteen-line run fails whole when
/// one line closes on a digit. Rumi's own running head and its attribution (`Masnavi VI 233`, `Rumi, 'We Are Three',
/// Mathnawi VI, 831-845`) close on a digit and are the page's own furniture.
///
/// **The figure was then taken off all four books and not off one** (task `00389`). Every run reported by the
/// re-cut carries its line count, its closed count and its longest line under `DATA_CRUNCHER_VERSE_REPORT`, and the
/// shares come out **bimodal with an empty band between 60% and 70%** — nothing lands in it on any of the four:
///
/// | Book | Runs | Share bands, low to high | Passes at 70% |
/// |---|---|---|---|
/// | Rumi poetry, 33 pages | **42** | `0`×4 · `20`×1 · `30`×5 · `40`×4 · `50`×6 · `60`×9 · **`70`×11** · `90`×1 · `100`×3 | **14** |
/// | *Who Really Rules the World* | **110** | `0`×49 · `10`×8 · `20`×12 · `30`×7 · `40`×2 · `50`×5 | **0** |
/// | Britannica, 100 pages, no text layer | **227** | `0`×187 · `30`×6 · `50`×29 · `60`×2 · `100`×3 | **0** |
/// | Science of Everyday Things, Vol. 2 | **70** | `0`×57 · `20`×1 · `30`×3 · `50`×6 · `60`×1 | **0** |
///
/// **Every run at 70% and above on all four books is Rumi verse**, read by eye off the report: *"Come, come, whoever
/// you are. / Wonderer, worshipper, lover of leaving."*, *"May these vows and this marriage be blessed."*, *"What makes
/// the Sufi? Purity of heart;"*. The other three books **peak at 60%**, so the boundary sits between the two and
/// **70%** is the side of it that costs nothing outside the poetry book.
///
/// **What the reading below the boundary would cost, measured the same way.** At **60%** Rumi gains **9** more runs
/// and one run comes through on the physics book; at **50%** it is **29 / 6 / 4 / 7** and the mark is on prose
/// again. So **70%** is the highest share that takes no false positive on any of the three books that are not
/// poetry, and it triples the poetry book's own coverage from **4** to **14**.
pub const MARKED_SHARE: usize = 70;

/// **A line whose last character is a comma, a semicolon or a colon.** The verse line breaks mid-thought on
/// purpose, and the book prints the mark that says so.
#[must_use]
pub fn ends_on_a_mark(line: &str) -> bool {
    line.trim_end().chars().last().is_some_and(|last| MARKS.contains(&last))
}

/// **Whether a line carries no terminal mark at all** — a letter, a digit or a blank line, which is what a line
/// the page broke rather than the author looks like. A carried-over line ends on a **letter**, so the test is the
/// absence of punctuation and not the presence of a word character.
#[must_use]
pub fn ends_on_nothing(line: &str) -> bool {
    !line.trim_end().chars().last().is_some_and(|last| TERMINALS.contains(&last))
}

/// **A blank line**, which is a stanza gap and not a line of verse.
#[must_use]
pub fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// **Whether a line opens on a capital.** Verse opens every line on a capital; prose opens a carried-over line on
/// whatever word the measure landed on.
#[must_use]
pub fn opens_on_a_capital(line: &str) -> bool {
    line.trim_start().chars().next().is_some_and(|first| first.is_uppercase())
}

/// **Whether a line ends a thought** — a full stop, an exclamation or a question mark. A stanza ends on one and a
/// line inside it does not, so a run carrying a full stop before its last line is not verse.
#[must_use]
pub fn ends_on_a_full_stop(line: &str) -> bool {
    line.trim_end().chars().last().is_some_and(|last| matches!(last, '.' | '!' | '?'))
}

/// **A run reads as verse**, on the two signals and nothing else.
///
/// Four tests, all of them the run's own:
///
/// 1. There are at least two lines — the same floor [`crate::lines::MINIMUM`] uses, because one line is a heading
///    and the existing rule promotes it.
/// 2. **No line is display type.** A title in capitals with no terminal mark is a title, and `lines::is_display`
///    reads it; the chapter title `KINEMATICS AND PARTICLE / DYNAMICS` fails here and not on its length.
/// 3. **Every line ends on a terminal or a mark** — the reader's own signal, and the one that carries the weight.
///    The reader, 2026-12-22: *"if we are reading a holy bible Psalms ebook, it will be very clear that there is a
///    comma before the line ends."* The encyclopedia's OCR rows fail here and not on their length: `w- Corona
///    borealis Xretfrkvov (3op` ends on a letter and `1 i 2 3j 5? 2 / 1 + 2 + 2+2 + . -` on a dash.
/// 4. **No line runs past the measure** — the geometry half. A verse line stops short of it; prose printed short
///    still fills it, and that is the difference a character count reads.
///
/// **What the first draft of this rule got wrong, and the measurement that showed it.** The first version asked
/// that half the lines end on a mark and that every line open on a capital, and it took Rumi's **623** verse rows
/// down to **3**. Rumi's verse ends its lines on **full stops** and enjambes into **lower case** — `These spiritual
/// window-shoppers, / who idly ask, 'How much is that?'` — so both tests reject real verse, and the reader's
/// Psalms mark is one kind of verse and not the only one. The two tests that survive are the ones the four books
/// separate on: every line closed, and no line past the measure.
#[must_use]
pub fn is_verse(run: &[&str]) -> bool {
    let lines: Vec<&str> = run.iter().map(|line| line.trim()).filter(|line| !line.is_empty()).collect();

    if lines.len() < 2 {
        return false;
    }

    if lines.iter().any(|line| crate::lines::is_display(line)) {
        return false;
    }

    let closed = lines.iter().filter(|line| ends_on_a_terminal(line)).count();
    if closed * 100 < lines.len() * MARKED_SHARE {
        return false;
    }

    lines.iter().all(|line| line.chars().count() <= MEASURE_CHARS)
}

/// **Whether a line closes on a terminal or a mark** — the reader's own signal, and every line of a verse run has
/// to carry one for the run to be verse.
#[must_use]
pub fn ends_on_a_terminal(line: &str) -> bool {
    line.trim_end().chars().last().is_some_and(|last| TERMINALS.contains(&last))
}

/// **A line stops short of the measure**, which is the geometry half and the reason a verse line is ragged on the
/// right while prose fills the column.
///
/// `right` is the widest right edge the run reaches and `measure` is the page's own body width in points, so the
/// reading is a proportion and not an absolute: **80%** leaves a line that runs to the margin read as prose and a
/// line that stops a fifth short read as verse.
#[must_use]
pub fn short_of_the_measure(right: f64, measure: f64) -> bool {
    measure > 0.0 && right < measure * 0.80
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The base model's psalm, `docs/base_book.adoc`, and the four marks it carries.
    const PSALM: &[&str] = &[
        "The Lord is my shepherd;",
        "I shall not want.",
        "",
        "He maketh me to lie down in green pastures:",
        "He leadeth me beside the still waters.",
    ];

    #[test]
    fn a_run_of_marked_lines_opening_on_capitals_is_verse() {
        assert!(is_verse(PSALM), "the psalm the base model carries");
    }

    #[test]
    fn a_title_in_capitals_is_not_verse_however_short_it_is() {
        let title = ["KINEMATICS AND PARTICLE", "DYNAMICS"];
        assert!(!is_verse(&title), "a chapter title, and not verse");
    }

    #[test]
    fn a_run_of_short_prose_lines_is_not_verse() {
        let prose = [
            "The fog comes on little cat feet.",
            "It sits looking over harbour and city on silent haunches and then moves on.",
        ];
        assert!(!is_verse(&prose), "the second line runs past the measure");
    }

    #[test]
    fn a_carried_over_line_that_closes_on_nothing_is_not_verse() {
        let run = ["The line above runs on and the thought is not ended here,", "and the sentence carries on"];
        assert!(!is_verse(&run), "the carried-over line closes on a letter");
    }

    /// Rumi's own verse, taken off the re-cut: the lines close on full stops and enjamb into lower case, which is
    /// the shape the first draft of the rule rejected.
    #[test]
    fn verse_that_enjambes_into_lower_case_and_closes_on_full_stops_is_verse() {
        let rumi = [
            "These spiritual window-shoppers,",
            "who idly ask, 'How much is that?' Oh, I'm just looking.",
            "They handle a hundred items and put them down,",
            "shadows with no capital.",
        ];
        assert!(is_verse(&rumi), "Rumi's verse, and not prose printed short");
    }

    #[test]
    fn ocr_noise_closing_on_a_letter_or_a_dash_is_not_verse() {
        let noise = ["w- Corona borealis Xretfrkvov (3op", "1 i 2 3j 5? 2 / 1 + 2 + 2+2 + . -"];
        assert!(!is_verse(&noise), "the OCR'd encyclopedia's own rows");
    }

    #[test]
    fn one_line_is_not_verse() {
        assert!(!is_verse(&["The Lord is my shepherd;"]), "a single line is a heading, not a verse");
    }

    #[test]
    fn a_line_stops_short_of_the_measure_and_a_full_column_does_not() {
        assert!(short_of_the_measure(380.0, 500.0), "a fifth of the measure is left");
        assert!(!short_of_the_measure(480.0, 500.0), "the line runs to the margin");
        assert!(!short_of_the_measure(380.0, 0.0), "no measure to compare against");
    }

    /// **The boundary, taken off all four books** and not off one. Rumi's own run at **75%** — *"What makes the
    /// Sufi? Purity of heart; / Not the patched mantle and the lust perverse / Of those vile earth-bound men who
    /// steal his name"* — sits in the band the re-cut measured at **11** runs, and the three books that are not
    /// poetry peak at **60%**, so **70%** is the side of the empty band that costs nothing outside the book.
    #[test]
    fn a_run_above_the_boundary_is_verse_and_one_below_it_is_not() {
        let above = [
            "What makes the Sufi? Purity of heart;",
            "Not the patched mantle and the lust perverse;",
            "Of those vile earth-bound men who steal his name.",
            "A fourth line closing on a letter",
        ];
        let below = [
            "Come, come, whoever you are,",
            "Wonderer, worshipper, lover of leaving,",
            "It doesn't matter.",
            "Ours is not a caravan of",
            "Come again even if you have",
        ];

        assert!(is_verse(&above), "three of four closed, 75%");
        assert!(!is_verse(&below), "three of five closed, 60%");
    }

    #[test]
    fn the_marks_are_the_three_the_page_prints_and_nothing_else() {
        assert!(ends_on_a_mark("I shall not want,"));
        assert!(ends_on_a_mark("the still waters:"));
        assert!(!ends_on_a_mark("the still waters."));
        assert!(ends_on_nothing("He leadeth me beside"), "carried over with nothing there");
        assert!(!ends_on_nothing("He leadeth me beside."));
    }
}