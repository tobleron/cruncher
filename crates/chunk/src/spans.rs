//! The page's runs, aligned to the page's own lines (task `00336`, leg E).
//!
//! One concern: **which run belongs to which line.** Leg A put the runs on the wire (`PageText.spans`, document
//! version 4) and nothing downstream read them, because the assembly reads `page.text` — and `chunk.rs:339-350`
//! records why it must keep doing so: reading the span lines for *assembly* took `paragraph-ends-on-a-word`
//! **72 → 165**, so the runs are a second reading of the same page and not a replacement for the first.
//!
//! **The alignment is measured, not assumed** (`crates/chunk/examples/style.rs`, the whole book): **365 of 365**
//! pages carry runs, **24 342** span lines against **23 988** text lines and **97 430** runs, and **23 961** of
//! the span lines open on one of their page's own text lines. So the two readings describe the same page and the
//! pairing is real — but the counts differ, which is why [`aligned`] pairs on what a line **starts with** rather
//! than on a position, and returns nothing for a run line it cannot place.
//!
//! What the pairing is for: [`super::syntax`] writes the marks, and a mark can only be written onto characters
//! that belong to a line the assembly already has. Marking before the assembly would put `^-11^` into every
//! comparison the leg runs on — `collapse`, `is_title_shape`, `joins_a_title` — which is the difference between
//! this module arriving beside the reading and arriving inside it.

use crate::syntax::Form;
use extract::engine::style::Raised;
use extract::engine::style::Span;

/// **The characters a run line is paired on.** Twelve is measured, not tuned: the shortest run in the book's own
/// pages is longer than this, and a shorter prefix would pair a heading's first word onto the wrong line of a
/// page that repeats one.
const PAIR_ON: usize = 12;

/// Every run of a page, placed against the page's own lines — one entry per line, empty where nothing lands.
///
/// `lines` are the page's own, trimmed and emptied of the blank ones, which is the reading `crates/chunk` already
/// assembles from. A run line whose opening does not appear at the front of any line carries **nothing**, so the
/// caller keeps the line as the page prints it and no style is invented for it.
#[must_use]
pub fn aligned<'s>(lines: &[&str], spans: &'s [Vec<Span>]) -> Vec<Vec<&'s Span>> {
    lines
        .iter()
        .map(|line| {
            spans
                .iter()
                .filter(|run_line| opens_like(run_line, line))
                .flat_map(|run_line| run_line.iter())
                .collect()
        })
        .collect()
}

/// Whether a run line opens on this line of the page. A run line with no characters opens on nothing and is
/// paired with nothing.
fn opens_like(run_line: &[Span], line: &str) -> bool {
    let opening = run_line.first().map(|run| run.text.trim());
    match opening {
        Some(opening) if !opening.is_empty() => {
            let prefix: String = opening.chars().take(PAIR_ON).collect();
            line.starts_with(&prefix)
        }
        _ => false,
    }
}

/// **A script is a raised run between two fractions of its line's largest run**, and both ends are measured.
///
/// The first version wrote every raised run and produced `^Structure of Matter^`, `^Thermodynamics^` and
/// `^Molecular Dynamics^`; two of the book's run-in headings went with them (`=== MatterSTRUCTURE OF MATTER`,
/// `=== THERMODYNAMICS Thermodynamics`), because a title that arrives marked no longer matches the reading
/// `headings::classify` compares it against. Tracing one gave the fact: page 201 prints
/// `Structure of MatterSTRUCTURE OF MAT TER` — the running head at **2.00 pt** on a line whose largest run is
/// **24.00**, which is *smaller* than the title, so a one-sided test admitted it.
///
/// `examples/style.rs -- --ratios` over the whole book shows the two populations do not meet:
///
/// | Size against the line's largest | Raised runs |
/// | --- | --- |
/// | 0.05–0.10 | **17** — another block of type on the same printed line |
/// | 0.10–0.45 | **0** — nothing |
/// | 0.45–0.80 | **459** — the scripts, 431 of them at 0.65–0.70 |
/// | above 0.80 | **0** — `style::SMALL_RATIO` assigns no raised mark above it |
///
/// So the floor is **0.4**, taken from the gap rather than from either population's edge, and the ceiling is the
/// engine's own `SMALL_RATIO`. Both are facts about type, not about this book.
const SCRIPT_FLOOR: f64 = 0.4;

/// **How many characters a script holds**, and the measurement is `examples/style.rs -- --lengths` over the
/// whole book: of the **464** raised runs the writer marks, **441** hold one or two characters, **19** hold three
/// to five, **4** hold six to ten and **none** holds more than ten.
///
/// **The ceiling is on the script and not on every mark**, and the same histogram is why: the runs above ten
/// characters are **361** at eleven to twenty and **467** at twenty-one to fifty, and every one of them is an
/// *italic* — a run that legitimately holds a phrase, `_syadvada_` or a whole clause set apart. One ceiling over
/// both kinds would either cut an italic down or admit `^sec2—it is easy to obtain her mass…^`, the sentence-sized
/// mark the size band let through.
const SCRIPT_CHARACTERS: usize = 10;

/// **How many words of prose a run-in head has to be followed by** — the third fact of
/// [`run_in_head`], and two because a line carrying one letter after the head is an initial and a period, not a
/// paragraph.
pub const MIN_RUN_IN_WORDS: usize = 2;

fn is_styled(run: &Span, biggest: f64) -> bool {
    run.bold
        || run.italic
        || (run.raised != Raised::Normal && run.size < biggest && run.size > SCRIPT_FLOOR * biggest)
}

/// The largest run on a line, in points — the size every other run of that line is read against.
fn biggest_of(runs: &[&Span]) -> f64 {
    runs.iter().map(|run| run.size).fold(0.0f64, f64::max)
}

/// The runs of one line worth writing as a mark — the ones carrying a weight, a slant, or a raised position set
/// **below** the line's own display type.
///
/// **A run that is set like the body is not a mark**, so a page of ordinary prose pairs to nothing and the line
/// comes back exactly as the page prints it. That is the whole of leg E's first preservation in one predicate.
#[must_use]
pub fn marked_runs<'a>(runs: &[&'a Span]) -> Vec<&'a Span> {
    let biggest = biggest_of(runs);
    runs.iter().copied().filter(|run| is_styled(run, biggest)).collect()
}

/// Whether any line of the page carries a run worth writing — the test the caller asks before it pays for the
/// pairing at all. **The same predicate, per line**, because a page's display type is raised against nothing and
/// has to be excluded line by line rather than over the page.
#[must_use]
pub fn carries_style(spans: &[Vec<Span>]) -> bool {
    spans.iter().any(|line| {
        let biggest = line.iter().map(|run| run.size).fold(0.0f64, f64::max);
        line.iter().any(|run| is_styled(run, biggest))
    })
}

/// **A heading the page prints inside its own prose** — the run-in test `00336` records as *not yet landed*, and
/// the reason it waited is now answered: *the page's own size*, which `read.rs`'s `unscaled_font_size()` reads as
/// **1.000 on every character** of the reference book. The **scaled** figure is the one the leg reads
/// (`style.rs:296`, `read.rs:171`), so the size is on the wire and the test can be written against it.
///
/// **Three facts, and each is measured on page 36** — `THE TRIPLE POINT. ` at **9.00 pt** inside a paragraph whose
/// largest run is **10.00**, with **false false** for bold and italic:
///
/// 1. **Smaller than the line's own largest run** — a display title is not smaller than itself, so the page's own
///    heads are excluded by this and not by a second rule.
/// 2. **Inside the lead-in bar** ([`crate::levels::run_in`], **1.5** points) — a caption at **6.0** is well below
///    the body and belongs to a figure, and `00336`'s own reading is why: *"9.0 against 10.0 on this book"*, with
///    the captions **2.0** below it.
/// 3. **Prose follows on the same line** — a run-in head that carries no prose after it is a title on its own
///    line, and [`crate::headings::classify`] owns that.
///
/// `body` is the page's own body size, read by [`crate::levels::body_size`] and **not assumed**, for the reason the
/// levels module gives: a reader carrying 12 would call every heading on a 10.0 page body text.
#[must_use]
pub fn run_in_head(runs: &[&Span], body: f64) -> bool {
    let Some(first) = runs.first() else {
        return false;
    };
    let biggest = biggest_of(runs);

    first.size < biggest && crate::levels::run_in(first.size, body) && words_after(&runs[1..]) >= MIN_RUN_IN_WORDS
}

/// **How many words the line carries after a run** — the prose a run-in head has to be followed by. A word is two
/// letters or more, because a run of initials and a period is not prose.
fn words_after(rest: &[&Span]) -> usize {
    rest.iter()
        .map(|run| run.text.as_str())
        .collect::<String>()
        .split_whitespace()
        .filter(|word| word.chars().filter(|character| character.is_alphabetic()).count() >= 2)
        .count()
}

/// **The level a heading takes when the page sets it inside its own prose** (task `00336`, leg D) — the reader's own
/// rule, *"the level comes from where the title sits in the book"*, read off the page's type rather than from the
/// text's own punctuation.
///
/// **The join is on the heading's own words**, the reading [`crate::levels::depth`] takes: a page reports its lines
/// as runs and the cut reads its lines as text, and the two are **24 342** against **23 988** over the reference book,
/// so a position does not join them and a word does.
///
/// **`None` where the page prints no such line**, and the caller keeps the answer it already has. A display title is
/// excluded by [`run_in_head`] itself — a title at **24.0** is not smaller than its own line — so this moves a run-in
/// and nothing else, and a page carrying no sizes to read moves nothing at all.
pub const RUN_IN_LEVEL: usize = 3;

#[must_use]
pub fn run_in_depth(spans: &[Vec<Span>], title: &str, body: f64) -> Option<usize> {
    let wanted: String = title.chars().filter(|character| !character.is_whitespace()).collect();
    if wanted.is_empty() {
        return None;
    }

    spans.iter().find_map(|line| {
        let shown: String = line.iter().map(|span| span.text.as_str()).collect::<String>();
        let compared: String = shown.chars().filter(|character| !character.is_whitespace()).collect();
        let runs: Vec<&Span> = line.iter().collect();

        if !compared.to_lowercase().contains(&wanted.to_lowercase()) || !run_in_head(&runs, body) {
            return None;
        }

        Some(RUN_IN_LEVEL)
    })
}

/// One line of the page, written with its own typography — `6.67 × 10^-11^` rather than `6.67 × 10-11`.
///
/// **A line carrying no style comes back exactly as the page prints it**, and that is the whole of leg E's first
/// preservation: **23 961** of the book's **24 342** span lines pair to a line of the page, but only the
/// **298** raised runs, the **1 806** italic and the **62** bold are written, so an ordinary page is untouched.
///
/// **The runs consume the line's own characters**, in reading order, and whatever the runs do not cover is
/// appended as printed. The cursor is characters and not bytes, because the book's pages carry em dashes and
/// `headings::squeezed` records what a byte index costs when one is used (`E0603`'s sibling: page 19's
/// `science—physics` shifted a table by two).
///
/// **Every run of the line is walked, and only the styled ones are marked** (task `00336`, leg E, found by the
/// reader in chunk `00044`). The first version walked [`marked_runs`] alone, so the marks were placed against
/// the front of the line and the prose in front of them was consumed into them. Page 45 is the measurement:
/// it prints `components of velocity and mass: ` + **p** + ` (momentum) is equal to ` + *m* + **v** + `,`, and
/// the two marked runs are the **third and fourth** of them, so the chunk came back `m_v_*,*` — a mark on a
/// character that is not the run's, and the `,` wrapped as `*,*`. Walking every run puts each mark on the
/// characters it belongs to, and [`mark`] already writes an unmarked run as itself, so nothing else moves.
#[must_use]
pub fn marked_line(line: &str, runs: &[&Span], form: Form) -> String {
    if marked_runs(runs).is_empty() {
        return line.to_string();
    }

    let biggest = biggest_of(runs);
    let mut written = String::with_capacity(line.len());
    let mut rest: Vec<char> = line.chars().collect();

    for run in runs {
        let taken: usize = run.text.chars().count().min(rest.len());
        let slice: String = rest.drain(..taken).collect();

        // **A run whose characters are only whitespace carries no mark**, and the test comes first — the
        // splitter emits the space between two sizes as its own run, so a run of nothing but a space has no
        // trimmed core at all and slicing for one inverted the range (measured: the whole book panicked on
        // `byte range starts at 1 but ends at 0`). Wrapping the space would put `* *` inside the sentence.
        if slice.trim().is_empty() {
            written.push_str(&slice);
            continue;
        }

        // **A run's own whitespace sits outside its mark**, and the measurement is the failure this replaced:
        // the splitter emits ` N/kg` with the space it carries, and trimming the whole run put `10^-11^N/kg` —
        // the exponent fused to the unit it belongs to. Whitespace is one byte per character, so the edges are
        // read as bytes and the core between them is the marked part.
        let before = slice.len() - slice.trim_start().len();
        let after = slice.len() - slice.trim_end().len();
        let core = &slice[before..slice.len() - after];

        written.push_str(&slice[..before]);
        written.push_str(&mark(run, core, biggest, form));
        written.push_str(&slice[slice.len() - after..]);
    }

    // Whatever the runs did not cover is the page's own, appended as printed.
    written.extend(rest);
    one_mark(&written)
}

/// **One phrase set in one style is one mark**, and the measurement is the reader's own line
/// (task `00374`).
///
/// Measured over the assembled edition, 2026-12-21: **217** places where the same mark opens, a space sits between
/// the two, and the mark closes again — `|Mary Beth Trimper, _Manager,_ _Composition and Electronic Prepress_`. The
/// page sets one slanted phrase; the splitter emits a run per character change, so the comma and the space after it
/// break one phrase into two runs and the writer marks each on its own characters.
///
/// **It is public and it runs after the paragrapher, and the measurement is why** (task `00374`, the re-cut). The
/// join used to run only inside [`marked_line`], on a single printed line — but the pair this book carries mostly
/// arrives from **two lines of the page**: `_(Duomo/Corbis. Reproduced by_` on one and `permission.)_` on the next,
/// each carrying one mark and none of them a pair, and the paragrapher then joins them into a line that does. So the
/// rule reads the paragraph and not the line. Measured on the re-cut before the move: **76** pairs across **24**
/// chapters, every one of them a title broken over a line of the page.
///
/// **The join takes the space inside the mark and no word is altered.** Both editions use the same marks
/// (`syntax::italic`, `syntax::bold`, `syntax::superscript`, `syntax::subscript` are form-free), so the rule reads the
/// written line and not the page, and a mark that opens and closes with nothing between it is left alone.
pub fn one_mark(written: &str) -> String {
    let mut joined = written.to_string();

    while let Some((close, open)) = pair_of(&joined) {
        // `_Manager,_` + ` ` + `_Composition…_` becomes one mark carrying the page's own space: the first mark's
        // close goes, the space comes inside it, and the second mark's open goes.
        joined = format!("{}{}{}", &joined[..close], &joined[close + 1..open], &joined[open + 1..]);
    }

    joined
}

/// **The closing mark of one phrase and the opening mark of the next**, where only whitespace sits between them.
///
/// `None` when the line carries no such pair, which is every line the page sets in one style — so the ordinary page
/// is written back byte-identical and the pass costs nothing where there is nothing to join.
fn pair_of(written: &str) -> Option<(usize, usize)> {
    for (index, character) in written.char_indices() {
        if !matches!(character, '*' | '_' | '^' | '~') {
            continue;
        }

        // The mark's own close is the next occurrence of the same character.
        let after = index + character.len_utf8();
        let Some(close) = written[after..].find(character) else { continue };
        let closed = after + close;

        // **The next mark opens after the close, and only whitespace sits between** — a mark closing on a word and
        // opening on another is two marks and stays two.
        let Some(open) = written[closed + 1..].find(character).map(|at| closed + 1 + at) else { continue };
        let between = &written[closed + 1..open];

        if !between.is_empty() && between.chars().all(char::is_whitespace) {
            return Some((closed, open));
        }
    }

    None
}

/// Whether a raised run is a script and not another block of type on the same printed line. **The one
/// predicate both the readers and the writer ask**, so a line cannot be paired as styled and then written
/// without the mark.
fn is_script(run: &Span, biggest: f64) -> bool {
    run.size < biggest
        && run.size > SCRIPT_FLOOR * biggest
        && run.text.trim().chars().count() <= SCRIPT_CHARACTERS
}

/// One run as a mark, by what the page's characters are set in. `biggest` is the line's own largest run, and a
/// raised run outside the script band is **display type** — the measurement is `SCRIPT_FLOOR`'s.
fn mark(run: &Span, text: &str, biggest: f64, form: Form) -> String {
    match run.raised {
        // **The raised position wins over a weight or a slant**, and the reason is what the book prints: an
        // exponent is set raised and often in another face at once, and `^*kg m³*^` is a mark inside a mark the
        // reader has to undo. The position is the fact the leg exists for.
        Raised::Above if is_script(run, biggest) => crate::syntax::superscript(form, text),
        Raised::Below if is_script(run, biggest) => crate::syntax::subscript(form, text),
        // **A raised run at the line's own size is the page's display type**, written as itself.
        Raised::Above | Raised::Below => text.to_string(),
        Raised::Normal if run.bold => crate::syntax::bold(form, text),
        Raised::Normal if run.italic => crate::syntax::italic(form, text),
        // **A run set like the body is written as itself**, and the mark is not invented for it.
        Raised::Normal => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(text: &str, size: f64, bold: bool, italic: bool, raised: Raised) -> Span {
        Span { text: text.to_string(), size, bold, italic, raised }
    }

    fn normal(text: &str) -> Span {
        span(text, 10.0, false, false, Raised::Normal)
    }

    #[test]
    fn one_phrase_set_in_one_style_is_one_mark_and_not_two() {
        // The reader's own line, measured over the assembled edition: 217 such places.
        assert_eq!(
            one_mark("_Manager,_ _Composition and Electronic Prepress_"),
            "_Manager, Composition and Electronic Prepress_"
        );
        assert_eq!(one_mark("_How_ _Products Are Made_"), "_How Products Are Made_");
    }

    /// **The shape the paragrapher makes** (task `00374`). The pair is not on any single printed line: the page
    /// breaks the credit over two lines, each carries one mark, and the join lands on the paragraph they become.
    #[test]
    fn a_credit_line_the_page_breaks_in_two_is_one_mark_once_the_paragrapher_has_joined_it() {
        assert_eq!(
            one_mark("THE GAS LAWS. _(Duomo/Corbis. Reproduced by_ _permission.)_"),
            "THE GAS LAWS. _(Duomo/Corbis. Reproduced by permission.)_"
        );
    }

    #[test]
    fn two_marks_that_are_not_adjacent_stay_two_marks() {
        assert_eq!(one_mark("_a_ prose _b_"), "_a_ prose _b_", "prose between them is not whitespace");
        assert_eq!(one_mark("_Manager_"), "_Manager_", "a single mark is not a pair");
        assert_eq!(one_mark("_ _"), "_ _", "an empty core is not a phrase");
        assert_eq!(one_mark("no marks at all"), "no marks at all", "the ordinary page comes back as printed");
    }

    #[test]
    fn three_runs_of_one_style_come_together_in_one_pass() {
        assert_eq!(
            one_mark("_Mary Beth Trimper,_ _Manager,_ _Composition and Electronic Prepress_"),
            "_Mary Beth Trimper, Manager, Composition and Electronic Prepress_"
        );
    }

    #[test]
    fn a_run_line_is_paired_to_the_line_it_opens_on() {
        let lines = ["DENSITY AND VOLUME", "CONCEPT", "Density and volume are simple topics."];
        let spans = vec![
            vec![normal("DENSITY AND VOLUME")],
            vec![normal("CONCEPT")],
            vec![normal("Density and volume are simple topics.")],
        ];

        let placed = aligned(&lines, &spans);
        assert_eq!(placed.len(), lines.len(), "one entry per line of the page");
        assert_eq!(placed[0].len(), 1, "the page's head carries its own run");
        assert_eq!(placed[2][0].text, "Density and volume are simple topics.");
    }

    #[test]
    fn a_run_line_that_lands_nowhere_pairs_to_nothing() {
        // The two readings describe the same page and not the same number of lines — 24 342 against 23 988 over
        // the book — so an unplaceable run line carries nothing rather than landing on the nearest line.
        let lines = ["The character of Salviati argued for Galileo's"];
        let spans = vec![vec![normal("A running head printed above the page")]];

        assert!(aligned(&lines, &spans)[0].is_empty(), "a run line that opens nowhere is not forced onto a line");
    }

    #[test]
    fn a_run_set_like_the_body_is_not_a_mark() {
        let runs = vec![normal("MOMENTUM")];
        let placed = aligned(&["MOMENTUM"], std::slice::from_ref(&runs));
        assert!(marked_runs(&placed[0]).is_empty(), "ordinary prose carries no style to write");
    }

    #[test]
    fn a_weight_a_slant_and_a_raised_position_are_marks() {
        let runs = vec![
            span("MOMENTUM", 12.0, true, false, Raised::Normal),
            span("syadvada", 10.0, false, true, Raised::Normal),
            span("-11", 7.0, false, false, Raised::Above),
            span("1", 7.0, false, false, Raised::Below),
        ];
        // **One printed line carries several runs** — `read::span_lines` splits a line on every size or bold
        // change, so a line set `MOMENTUM` in capitals and `6.67 × 10⁻¹¹` beside it arrives as **four runs in one
        // span line**, and the pairing hands all of them to the line they open on.
        let placed = aligned(&["MOMENTUM syadvada 6.67 x 10-11 H2O"], std::slice::from_ref(&runs));

        let marked = marked_runs(&placed[0]);
        assert_eq!(marked.len(), 4, "every styled run of the line is a mark, and the plain ones are not");
        assert!(carries_style(std::slice::from_ref(&runs)), "the page carries style");
        assert!(!carries_style(&[vec![normal("plain text")]]), "a page of ordinary prose carries none");
    }

    /// **The line comes back with its own typography and nothing else changed** (task `00336`, leg E). The
    /// reader's numbers are the ones this asserts against: **211** powers of ten, **48** unit exponents and
    /// **14** subscripts flattened in the artefacts today.
    #[test]
    fn a_raised_run_is_written_as_a_mark_and_the_line_keeps_its_own_characters() {
        let runs = vec![
            normal("6.67 x 10"),
            span("-11", 7.0, false, false, Raised::Above),
            normal(" N/kg"),
        ];
        let placed = aligned(&["6.67 x 10-11 N/kg"], std::slice::from_ref(&runs));

        assert_eq!(
            marked_line("6.67 x 10-11 N/kg", &placed[0], Form::AsciiDoc),
            "6.67 x 10^-11^ N/kg",
            "the exponent is the page's own, written as a mark"
        );
    }

    /// **A raised run holding a sentence is another block of type, not a superscript** (task `00336`, leg E,
    /// found by running the book). One survived the size band — `^sec2—it is easy to obtain her mass…^` — and
    /// `-- --lengths` shows why the ceiling sits on the script alone: **0** of the **464** raised runs the writer
    /// marks hold more than ten characters, and every run above ten in the book is an italic.
    #[test]
    fn a_raised_run_holding_a_sentence_is_not_a_superscript() {
        let runs = vec![
            span("sec2", 7.0, false, false, Raised::Above),
            span("— it is easy to obtain her mass: 45.4 kg.", 7.0, false, false, Raised::Above),
            span("The figure for g is a constant.", 10.0, false, false, Raised::Normal),
        ];
        let placed = aligned(&["sec2The figure for g is a constant."], std::slice::from_ref(&runs));

        let written = marked_line("sec2The figure for g is a constant.", &placed[0], Form::AsciiDoc);
        assert!(written.contains("^sec2^"), "a short script is still a mark: {written}");
        assert!(
            !written.contains("mass: 45.4 kg.^"),
            "a sentence-sized raised run is the page's own text, not a superscript: {written}"
        );
    }

    /// **A page title set in a larger face is display type and not a superscript** (task `00336`, leg E, found
    /// by running the book). The first version wrote every raised run and produced `^Structure of Matter^`,
    /// `^Thermodynamics^` and `^Molecular Dynamics^`, and two of the book's run-in headings went with them.
    #[test]
    fn a_raised_run_at_the_line_own_size_is_the_page_display_type() {
        let runs = vec![span("Structure of Matter", 14.0, false, false, Raised::Above)];
        let placed = aligned(&["Structure of Matter"], std::slice::from_ref(&runs));

        assert_eq!(
            marked_line("Structure of Matter", &placed[0], Form::AsciiDoc),
            "Structure of Matter",
            "a title is not a superscript"
        );
        assert!(marked_runs(&placed[0]).is_empty(), "the line carries no mark to write");
        assert!(!carries_style(std::slice::from_ref(&runs)), "a page whose only raised run is its title carries no mark");
    }

    /// **A run of nothing but a space is written as itself** (task `00336`, leg E, found by running the book).
    /// The splitter emits the space between two sizes as its own run, and the first version sliced for a
    /// trimmed core before asking whether there was one — `byte range starts at 1 but ends at 0`, over the whole
    /// book. The unit suite passed while the run panicked, which is why this test exists.
    #[test]
    fn a_run_of_only_whitespace_is_written_as_itself() {
        let runs = vec![span("10", 10.0, false, false, Raised::Normal), span(" ", 7.0, false, false, Raised::Above), span("N/kg", 10.0, false, false, Raised::Normal)];
        let placed = aligned(&["10 N/kg"], std::slice::from_ref(&runs));

        // The raised space is **written as the space it is** — a gap carries no mark — and it keeps its place
        // between the two runs, which is what the inverted slice lost.
        assert_eq!(marked_line("10 N/kg", &placed[0], Form::AsciiDoc), "10 N/kg", "the space keeps its place");
    }

    /// **The marks land on the characters they belong to, and not on the front of the line** (task `00336`,
    /// leg E, the reader's chunk `00044`). Page 45 prints `…mass: ` + **p** + ` (momentum) is equal to ` + *m* +
    /// **v** + `, and KE…`, so the two marked runs are the third and fourth of the line's and the prose in front
    /// of them has to be consumed as prose. The first version walked the marked runs alone and came back
    /// `m_v_*,*`.
    #[test]
    fn a_mark_is_placed_on_its_own_characters_and_not_on_the_front_of_the_line() {
        let runs = vec![
            normal("components of velocity and mass: "),
            span("p", 10.0, true, false, Raised::Normal),
            normal(" (momentum) is equal to "),
            span("m", 10.0, false, true, Raised::Normal),
            span("v", 10.0, true, false, Raised::Normal),
            normal(", and KE (kinetic energy) equals "),
        ];
        let line = "components of velocity and mass: p (momentum) is equal to mv, and KE (kinetic energy) equals ";
        let placed = aligned(&[line], std::slice::from_ref(&runs));

        assert_eq!(
            marked_line(line, &placed[0], Form::AsciiDoc),
            "components of velocity and mass: *p* (momentum) is equal to _m_*v*, and KE (kinetic energy) equals ",
            "every mark sits on the characters the page set it in"
        );
    }

    #[test]
    fn a_line_carrying_no_style_is_the_page_verbatim() {
        let runs = vec![normal("The faster an object is moving.")];
        let placed = aligned(&["The faster an object is moving."], std::slice::from_ref(&runs));

        assert_eq!(
            marked_line("The faster an object is moving.", &placed[0], Form::AsciiDoc),
            "The faster an object is moving.",
            "an ordinary line is not rewritten"
        );
    }

    #[test]
    fn a_subscript_and_a_weight_are_written_by_what_the_page_is_set_in() {
        let runs = vec![normal("H"), span("2", 7.0, false, false, Raised::Below), normal("O "), span("MOMENTUM", 12.0, true, false, Raised::Normal)];
        let placed = aligned(&["H2O MOMENTUM"], std::slice::from_ref(&runs));

        assert_eq!(
            marked_line("H2O MOMENTUM", &placed[0], Form::AsciiDoc),
            "H~2~O *MOMENTUM*",
            "a subscript and a weight are each written by what the run is set in"
        );
    }

    /// **The run-in test `00336` records as not yet landed** — page 36's own measurement, `THE TRIPLE POINT. ` at
    /// **9.00 pt** inside a paragraph whose largest run is **10.00**, bold and italic **false**. The size the test
    /// waited on is the **scaled** figure, and `read.rs` reads it per character.
    #[test]
    fn a_heading_set_inside_prose_at_a_smaller_size_is_a_run_in() {
        let runs = vec![
            span("THE TRIPLE POINT. ", 9.0, false, false, Raised::Normal),
            normal("the triple point of water is 273.16 K."),
        ];
        let placed = aligned(
            &["THE TRIPLE POINT. the triple point of water is 273.16 K."],
            std::slice::from_ref(&runs),
        );

        assert!(run_in_head(&placed[0], 10.0), "a 9.0 run inside a 10.0 line carrying prose is a run-in");
    }

    /// **A caption is well below the body and belongs to a figure**, and the bar is the one `levels` measured: a
    /// lead-in sits **0.5 to 1.0** under the body and this book's captions sit **2.0** under it.
    #[test]
    fn a_caption_under_a_figure_is_not_a_run_in_heading() {
        let runs = vec![
            span("Figure 4. ", 6.0, false, false, Raised::Normal),
            normal("The buoyant force acts upward."),
        ];
        let placed = aligned(&["Figure 4. The buoyant force acts upward."], std::slice::from_ref(&runs));

        assert!(!run_in_head(&placed[0], 10.0), "a caption is 2.0 under the body, outside the bar");
    }

    /// **A display title is not smaller than its own line**, so the page's own headings are excluded by the first
    /// fact and not by a second rule.
    #[test]
    fn a_display_title_is_not_a_run_in_heading() {
        let runs = vec![span("DENSITY AND VOLUME", 24.0, false, false, Raised::Normal)];
        let placed = aligned(&["DENSITY AND VOLUME"], std::slice::from_ref(&runs));

        assert!(!run_in_head(&placed[0], 10.0), "a title carries prose on no line of its own");
    }

    /// **A head with no prose after it is a title on its own line**, which `headings::classify` owns — the count
    /// after it is the fact this reads and not a guess.
    #[test]
    fn a_run_in_without_prose_after_it_is_not_a_run_in() {
        let runs = vec![
            span("MATTER ", 9.0, false, false, Raised::Normal),
            span(".", 9.0, false, false, Raised::Normal),
        ];
        let placed = aligned(&["MATTER ."], std::slice::from_ref(&runs));

        assert!(!run_in_head(&placed[0], 10.0), "a period is not prose");
    }

    /// **A heading the page sets inside its own prose takes level three**, and a heading on a line the page sets as
    /// display type keeps the depth the caller already has (`00336`, leg D).
    #[test]
    fn a_run_in_headings_depth_is_read_off_the_page_and_a_display_title_keeps_its_own() {
        let run_in = vec![
            span("THE TRIPLE POINT. ", 9.0, false, false, Raised::Normal),
            normal("the triple point of water is 273.16 K."),
        ];
        let display = vec![span("DENSITY AND VOLUME", 24.0, false, false, Raised::Normal)];

        assert_eq!(
            run_in_depth(std::slice::from_ref(&run_in), "THE TRIPLE POINT.", 10.0),
            Some(RUN_IN_LEVEL)
        );
        assert_eq!(
            run_in_depth(std::slice::from_ref(&display), "DENSITY AND VOLUME", 10.0),
            None,
            "a display title is not a run-in"
        );
        assert_eq!(run_in_depth(&[], "THE TRIPLE POINT.", 10.0), None, "a page carrying no line keeps the caller's");
        assert_eq!(
            run_in_depth(std::slice::from_ref(&display), "", 10.0),
            None,
            "an empty title is joined on nothing"
        );
    }
}
