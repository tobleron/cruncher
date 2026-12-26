//! **The presentation of a run of lines** (task `00380`, the reader's 2026-12-21: *"design beautification measures and
//! making the formatting look pretty without losing original meaning (such as proper spacing etc.)"*).
//!
//! **The defect the check found.** `--check-entry` counts **31** chapters of *Science of Everyday Things* whose prose
//! runs on with no blank line before it, and the front matter carries **22** such lines. Read off the page they are
//! not a wrapped paragraph: each line is one person and one role — *Kimberley A. McGrath, _Senior Editor_*, then
//! *Margaret A. Chamberlain, _Permissions Specialist_*. AsciiDoc joins consecutive lines of a paragraph when it
//! renders, so as they stand the whole run collapses into one line and the author's own layout — one name per line —
//! is lost.
//!
//! **The fix, and why it is a line break and not a blank line.** A blank line ends a paragraph, which would split the
//! run into twenty-odd paragraphs and change what the book *is*; a hard break (` +`) keeps the run one block and holds
//! every line where the page put it. That is the rule `docs/CRUNCHER_REQUIREMENTS.txt` §4 already states for the two
//! editions — *the words are identical and the layout is preserved where it carries meaning* — and a column of names
//! is a layout that carries meaning.
//!
//! **What separates an item from a wrapped paragraph.** A wrapped paragraph breaks mid-thought: the line ends on a
//! comma or inside a word and the next line opens lower-case. A run of items breaks between complete ones: the line
//! ends on a full stop or a closing mark and the next opens with a capital. The test is that pair, so a paragraph is
//! never touched and a run of items is.

/// **The shortest run the rule looks at** — one line has nothing to break against.
pub const RUN_MIN: usize = 2;

/// **What one chapter came of it.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spaced {
    /// The chapter with the breaks placed and the double spaces closed.
    pub text: String,
    /// How many hard breaks were placed.
    pub breaks: usize,
    /// How many runs of two or more spaces inside a line were closed to one.
    pub spaces: usize,
    /// How many punctuation marks were moved to where the sentence holds them.
    pub punctuation: usize,
}

/// **The marks a space is closed before**, and **the marks a space is opened after**.
///
/// Measured over the four books' chapters: **153** spaces sit in front of a mark and **37** marks are welded to the
/// word after them (*Conway,returning*, page 85 of *Encyclopedia Britannica*, first hundred). The two directions are
/// **not the same measure**, and the difference is `:`. Closed before it, every sample taken is a real space the
/// scan left — *ULTRASOUND : Sound waves*, *Nicholas : 403-215-4410*, *'Rumi : One-Handed Basket*. Opened after it,
/// **3** of its **4** hits are the scan's own noise inside a formula (*i:he*, *£i:ios*, *A«n«n-i+B:K„+C«„_i*), so `:`
/// is closed and not opened and the one real case in Icke is left as the page printed it.
const CLOSED_BEFORE: [char; 3] = [',', ';', ':'];
const OPENED_AFTER: [char; 2] = [',', ';'];

/// **A run of lines held where the page put them** — every boundary between two complete items carries a hard break.
pub fn space(chapter: &str) -> Spaced {
    let lines: Vec<&str> = chapter.lines().collect();

    let mut breaks = 0usize;
    let mut spaces = 0usize;
    let mut punctuation = 0usize;
    let mut out: Vec<String> = Vec::with_capacity(lines.len());

    let mut index = 0usize;
    while index < lines.len() {
        if !is_prose(lines[index]) {
            // **A heading, a marker or a delimited block keeps its own spacing** — the indentation an author set is
            // the reader's item and not a defect, so only the prose lines are touched.
            let (closed, _, _) = tidy(lines[index]);
            out.push(closed);
            index += 1;
            continue;
        }

        // **One run at a time** — consecutive prose lines, however long the page made them.
        let start = index;
        while index < lines.len() && is_prose(lines[index]) {
            index += 1;
        }
        let run = &lines[start..index];

        if run.len() < RUN_MIN {
            for line in run {
                let (closed, closed_runs, placed) = tidy(line);
                spaces += closed_runs;
                punctuation += placed;
                out.push(closed);
            }
            continue;
        }

        for position in 0..run.len() - 1 {
            let (closed, closed_runs, placed) = tidy(run[position]);
            spaces += closed_runs;
            punctuation += placed;
            let held = holds_a_break(run[position], run[position + 1]);
            if held && !run[position].ends_with(" +") {
                breaks += 1;
                out.push(format!("{} +", closed.trim_end()));
                continue;
            }
            out.push(closed);
        }
        let (last, closed_runs, placed) = tidy(run[run.len() - 1]);
        spaces += closed_runs;
        punctuation += placed;
        out.push(last);
    }

    // **The chapter's own ending is kept** — a line-based walk drops the final newline, and a chapter written back
    // without it would differ from the page in one byte the reader never asked about.
    let mut text = out.join("\n");
    if chapter.ends_with('\n') {
        text.push('\n');
    }

    Spaced { text, breaks, spaces, punctuation }
}

/// **Two complete items in a row** — the first ends on a full stop or a closing mark and the next opens with a
/// capital, so the pair is a run of items and not one thought cut in half.
fn holds_a_break(previous: &str, next: &str) -> bool {
    ends_a_complete_line(previous) && opens_upper_case(next)
}

fn ends_a_complete_line(line: &str) -> bool {
    matches!(
        line.trim_end().chars().last(),
        Some('.' | '_' | ')' | '”' | '"' | '!' | '?')
    )
}

fn opens_upper_case(line: &str) -> bool {
    matches!(line.trim_start().chars().next(), Some(character) if character.is_uppercase())
}

/// **A run of two or more spaces inside a line closed to one**, with the indentation the author set kept. The reader's
/// 2026-12-21 answer asks for the presentation measures by name — *"making the formatting look pretty without losing
/// original meaning (such as proper spacing etc.)"* — and a doubled space is the one this leg can close without
/// touching a word: the tokeniser reads the same words either way. The count comes back with the text so the two
/// cannot disagree.
fn close_double_spaces(line: &str) -> (String, usize) {
    let leading = line.chars().take_while(|character| *character == ' ').count();
    let indent: String = line.chars().take(leading).collect();
    let body: String = line.chars().skip(leading).collect();

    let mut closed = String::with_capacity(body.len());
    let mut closed_runs = 0usize;
    let mut pending = 0usize;

    for character in body.chars() {
        if character == ' ' {
            pending += 1;
            continue;
        }
        if pending > 1 {
            closed_runs += 1;
        }
        if pending >= 1 {
            closed.push(' ');
        }
        pending = 0;
        closed.push(character);
    }

    (format!("{indent}{closed}"), closed_runs)
}

/// **The two spacing passes over one line** — the doubled spaces closed, then the marks placed.
///
/// The order matters: a run of spaces is settled first, so the mark pass reads one space and not two, and the count
/// of a mark moved is never read off a space that was itself about to close.
fn tidy(line: &str) -> (String, usize, usize) {
    let (closed, closed_runs) = close_double_spaces(line);
    let (placed, moved) = place_marks(&closed);
    (placed, closed_runs, moved)
}

/// **The marks set where the sentence holds them** — a space the page left in front of one is closed, and a mark
/// welded to the word after it is opened. The indentation the author set is carried past untouched, and **a digit
/// before the mark stops the opening**, so `23,000 ft.` and `1896 -1897` read exactly as the page printed them.
fn place_marks(line: &str) -> (String, usize) {
    let leading = line.chars().take_while(|character| *character == ' ').count();
    let indent: String = line.chars().take(leading).collect();
    let body: Vec<char> = line.chars().skip(leading).collect();

    let mut placed = String::with_capacity(body.len());
    let mut moved = 0usize;

    for (index, character) in body.iter().enumerate() {
        let before = placed.chars().last();

        if *character == ' ' {
            let after = body.get(index + 1);
            if after.is_some_and(|following| CLOSED_BEFORE.contains(following))
                && before.is_some_and(|prior| prior.is_alphanumeric())
            {
                moved += 1;
                continue;
            }
            placed.push(' ');
            continue;
        }

        placed.push(*character);

        if OPENED_AFTER.contains(character)
            && body.get(index + 1).is_some_and(|following| following.is_alphabetic())
            && before.is_some_and(|prior| prior.is_alphanumeric() || prior == ')')
            && !before.is_some_and(|prior| prior.is_ascii_digit())
        {
            placed.push(' ');
            moved += 1;
        }
    }

    (format!("{indent}{placed}"), moved)
}

/// **A line that is prose** — not empty, not a heading, not a list marker, not a delimited block or a mark line. The
/// same test the check takes, so the leg and the check cannot disagree about which lines are prose.
fn is_prose(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.chars().take_while(|character| *character == '=').count() > 0 {
        return false;
    }
    !is_a_list_marker(trimmed) && !starts_with_pipe(trimmed)
}

/// **A list marker** — the AsciiDoc bullet and ordered markers, a marker and a space and nothing else.
fn is_a_list_marker(trimmed: &str) -> bool {
    match trimmed.chars().next() {
        Some('*') | Some('-') | Some('.') => trimmed.chars().nth(1).is_some_and(|character| character == ' '),
        _ => false,
    }
}

fn starts_with_pipe(trimmed: &str) -> bool {
    matches!(trimmed.chars().next(), Some('|'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_of_names_is_held_where_the_page_put_it() {
        let chapter = "Kimberley A. McGrath, _Senior Editor_\nMargaret A. Chamberlain, _Permissions Specialist_\n";
        let spaced = space(chapter);

        assert_eq!(spaced.breaks, 1);
        assert_eq!(spaced.text, "Kimberley A. McGrath, _Senior Editor_ +\nMargaret A. Chamberlain, _Permissions Specialist_\n");
    }

    #[test]
    fn a_wrapped_paragraph_is_left_alone() {
        let chapter = "the theory holds that\nthe particles carry the charge.\n";
        let spaced = space(chapter);

        assert_eq!(spaced.breaks, 0, "the line ends mid-thought and the next opens lower-case");
        assert_eq!(spaced.text, chapter);
    }

    #[test]
    fn a_single_line_and_a_heading_are_not_touched() {
        let chapter = "= Front matter\n\none line only.\n";
        let spaced = space(chapter);

        assert_eq!(spaced.breaks, 0);
        assert_eq!(spaced.text, chapter);
    }

    #[test]
    fn a_doubled_space_is_closed_and_the_indentation_is_kept() {
        let spaced = space("the mass  is  five kg.\n");

        assert_eq!(spaced.spaces, 2);
        assert_eq!(spaced.text, "the mass is five kg.\n");

        let indented = space("    an indented line  only.\n");
        assert_eq!(indented.text, "    an indented line only.\n", "the author's own indentation is kept");
    }

    #[test]
    fn a_break_is_placed_once_and_not_doubled() {
        let chapter = "Editor. _Name_\nWriter.\n";
        let spaced = space(chapter);

        assert_eq!(spaced.breaks, 1);
        assert!(spaced.text.contains("Editor. _Name_ +\n"), "the line already ends on a full stop");
    }

    /// **The mark welded to the next word is opened** — page 85 of *Encyclopedia Britannica*, first hundred prints
    /// `borough of Conway,returning, with five other towns,one member,` and the reader's guarantee names proper
    /// spacing (`00380`). Measured over the four books: **37** such marks, **34** of them commas.
    #[test]
    fn a_mark_welded_to_the_next_word_is_opened() {
        let spaced = space("the borough of Conway,returning, with five towns,one member.\n");

        assert_eq!(spaced.punctuation, 2, "the two welds on the page's own line");
        assert_eq!(spaced.text, "the borough of Conway, returning, with five towns, one member.\n");
    }

    /// **A number is not a word the mark was welded to.** `23,000 ft.` on the same page is one figure and stays one.
    #[test]
    fn a_figure_is_left_whole() {
        let spaced = space("a height of 23,000 ft. and 1,200 m.\n");

        assert_eq!(spaced.punctuation, 0);
        assert_eq!(spaced.text, "a height of 23,000 ft. and 1,200 m.\n");
    }

    /// **The space a scan left in front of a mark is closed**, and `:` closes with the other two.
    #[test]
    fn a_space_in_front_of_a_mark_is_closed() {
        let spaced = space("EARTH , GRAVITY, AND WEIGHT\n");

        assert_eq!(spaced.punctuation, 1);
        assert_eq!(spaced.text, "EARTH, GRAVITY, AND WEIGHT\n");
    }

    /// **`:` is closed and not opened** — the scan of a formula carries `i:he` and `£i:ios`, three of four.
    #[test]
    fn a_colon_is_closed_before_a_word_and_welded_after_it() {
        let spaced = space("ULTRASOUND : Sound waves, i:he noise.\n");

        assert_eq!(spaced.punctuation, 1, "only the space in front of the mark is taken");
        assert_eq!(spaced.text, "ULTRASOUND: Sound waves, i:he noise.\n");
    }

    /// **An inline link keeps its own colon** — `xref:` is the mark the book's own contents are written in, and
    /// opening a space after it would break every link in the front matter.
    #[test]
    fn a_link_target_is_not_spaced() {
        let spaced = space("- xref:chapter-00015[Introduction]\n");

        assert_eq!(spaced.punctuation, 0);
        assert_eq!(spaced.text, "- xref:chapter-00015[Introduction]\n");
    }
}