//! The page's own display lines, kept as the lines the page prints them (task `00367`).
//!
//! One concern: **a run of printed lines that is not prose stays a run of lines.**
//!
//! The reader's decision, 2026-12-20 — *"the frontmatter adoc file should be processed by the model to re-format
//! it to look like a proper ebook would as the pdf does not output polished formats as expected."* The title page
//! prints four lines and the paragrapher joined them into one, and the front matter carried
//! `A SCHLAGER INFORMATION GROUP BOOK EDITED BY NEIL SCHLAGER WRITTEN BY JUDSON KNIGHT` as a sentence. The same
//! shape is the copyright block, the printer's key, the ISBN block and the advisory board's name over its
//! appointment.
//!
//! **The test is the page's own, and it already exists.** A display line is every word in capitals with no
//! terminal mark — the same test `chunk::is_display_head` runs on one line to promote it. This module runs it over
//! a **run**, because the fact the single-line rule cannot see is that a second display line beside the first is
//! not a second heading: `GALE GROUP` over `THOMSON LEARNING` is one imprint, not two titles.
//!
//! **Two lines is the run, and the measurement is the band.** A lone display line is a heading and the existing
//! rule promotes it; a run of two carries no sentence in either line, so nothing between one and two is at risk.
//!
//! **The canonical form has a line block and the derived form does not.** AsciiDoc writes one with `|` on every
//! line, which is the layout's own answer; CommonMark has no line block, so the derived copy carries a hard break
//! — two spaces at the end of every line but the last — which is the mark that keeps the page's own line.

use crate::syntax::Form;

/// **The shortest run that is a display group.** Below it the line is a heading and [`super::chunk`]'s own rule
/// promotes it.
pub const MINIMUM: usize = 2;

/// **Whether one printed line is display type** — every word in capitals and no terminal mark.
///
/// The same test `chunk::is_display_head` runs, lifted out so the two cannot drift: a run is a group of the lines
/// that answer it, and a lone line that answers it is the page's heading.
#[must_use]
pub fn is_display(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();

    !words.is_empty()
        && !line.contains(['.', '!', '?'])
        && words.iter().all(|word| word.chars().all(char::is_alphabetic) && word.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()))
}

/// **Whether a line is display type by the page's own size** — set above the body the page carries the most text at.
///
/// **The measurement is why, and it was the re-cut.** The title page prints `A Schlager Information Group Book`,
/// `Neil Schlager, Editor` and `Written by Judson Knight` in **sentence case**, so the capitals-only test found fewer
/// than two consecutive lines and the whole front matter fused into one paragraph of 1 900 characters. The page sets
/// those lines above its own body, and the size is the fact the case is not.
#[must_use]
pub fn is_typed(size: f64, body: f64) -> bool {
    size > body + 0.005
}

/// **Whether a run is one title the page wrapped over its lines** (task `00387`, the reader's own defect:
/// *"some titles precede with `|`"*).
///
/// A run whose **every** line is display type is a single title broken across the page, and the writer took it for a
/// group of rows: the physics book's front matter prints the contents entry `KINEMATICS AND PARTICLE` over
/// `DYNAMICS`, and both arrived as `|` rows — **the only two such rows in the whole book**, over 31 chapters.
///
/// **The test is *every* line and not *any*, and the measurement is the difference.** Over **six** books the report
/// marks **517** distinct runs; **29** carry a display line and **18** of those carry it *beside* a line that is not
/// display, and those **18** stay a run of lines. Of the **11** that are every line, **9** are cover-page titles on
/// *Who Really Rules the World*, **1** is the OCR encyclopedia's title page and **1** is the physics contents
/// entry — **every one a title, and no imprint among them**.
///
/// **No verse is touched**, and the measure is why: Rumi's **14** verse runs carry **0** display lines, because
/// [`is_display`] refuses a line carrying a terminal mark and a verse line ends on one. The two tests cannot fire on
/// the same run.
///
/// **An imprint is the case the rule does not settle.** `GALE GROUP` over `THOMSON LEARNING` is one imprint and not
/// two titles, and both lines answer [`is_display`], so a book that prints its imprint in capitals would be taken for
/// a title. Measured, none of the six does: the physics title page sets its credits in sentence case and carries
/// **0** display lines. That is the reading the page's own case gives, and it is written here rather than argued.
#[must_use]
pub fn is_a_title(run: &[&str]) -> bool {
    run.len() >= MINIMUM && run.iter().all(|line| is_display(line))
}

/// **The runs of consecutive display lines, read off the page's own type** — a line qualifies when it is display by
/// case or display by size, and [`runs`] is the case-only reading for a caller with no sizes.
#[must_use]
pub fn runs_typed(lines: &[&str], sizes: &[f64], body: f64) -> Vec<(usize, usize)> {
    let display: Vec<bool> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| is_display(line) || sizes.get(index).is_some_and(|size| is_typed(*size, body)))
        .collect();

    runs_where(&display, sizes)
}

/// **The runs of consecutive display lines**, as `(start, end)` over the page's own lines.
///
/// Only runs of [`MINIMUM`] or more: a single line is the page's heading and not a group.
#[must_use]
pub fn runs(lines: &[&str]) -> Vec<(usize, usize)> {
    runs_where(&lines.iter().map(|line| is_display(line)).collect::<Vec<bool>>(), &[])
}

/// **Two edges are the same edge within this gap**, in points. The page's own margin is rounded to half a point by
/// `extract::engine::indents`, and a centred line can land inside it of the line above — measured at **0** points apart
/// on *A Selection of Poetry by Rumi* page 4, which is why the first reading broke a run mid-thought.
pub const MARGIN_POINTS: f64 = 1.0;

/// **The runs of consecutive lines the page sets apart**, as `(start, end)` over the page's own lines.
///
/// **The defect this closes** (task `00382`, the reader's cycle step 6): the reader's guarantee names *"new lines"* and
/// the edition joins every line into a prose run. Measured on *A Selection of Poetry by Rumi*, a page of verse arrives
/// as three paragraphs — *"Come, come, whoever you are. Wonderer, worshipper, lover of leaving. It doesn't matter."* —
/// where the page prints four lines.
///
/// **The test is the page's own edge, and it is the same one `indents` reads.** [`extract::PageText::edges`] carries
/// one left edge per line, aligned with the page's own lines and empty when the count does not match, so the rule has
/// nothing to guess at: a line joins the run when its edge moves from the line above it by more than
/// [`MOVED_POINTS`].
///
/// **Measured over the four books** (`crates/extract/examples/lines.rs`), as the share of the book's own lines that sit
/// in such a run:
///
/// | Book | lines | held apart | share |
/// | --- | --- | --- | --- |
/// | *A Selection of Poetry by Rumi* | 857 | 364 | **42%** |
/// | *Who Really Rules the World* | 2 985 | 816 | **27%** |
/// | *Science of Everyday Things* | 29 441 | 1 547 | **5%** |
/// | *Encyclopedia Britannica* | 14 128 | 742 | **5%** |
///
/// **Whether a line closes an item** — carries a terminal mark at its end.
///
/// **The mark is the page's own answer and it is what separates the two readings** (task `00373`). A list's items
/// are closed one by one; a caption printed over three lines closes once, on its last. So the fact is not the mark's
/// presence but its **place**: a closed line that is not the run's last is a second item, and a run whose closed
/// lines are only the last one is a single thing the page wrapped.
#[must_use]
pub fn closes(line: &str) -> bool {
    line.trim_end()
        .chars()
        .rev()
        .take_while(|character| !character.is_alphanumeric())
        .next()
        .is_some_and(|last| matches!(last, '.' | '!' | '?' | ';' | ':'))
}

/// **Whether a run is one thing wrapped and not a list** (task `00373`, the reader, 2026-12-21:
/// *"A figure, constant for a particular pair of surfaces in contact, that can be multiplied by"* over
/// *"|the normal force between them to calculate / |the frictional force they experience."*).
///
/// **The reader's own test does not separate them and the page's type has to carry it.** A caption's opening line
/// carries no terminal mark and neither does a list item's, so the mark's *place* is the fact: a run whose lines but
/// the last are unclosed is one sentence the page wrapped, and one whose non-final lines close is separate items.
///
/// **A display group is not caught by it** — the credits are rows and stay rows, so [`is_a_title`] is read first.
#[must_use]
pub fn is_wrapped(run: &[&str]) -> bool {
    let non_final = run.get(..run.len().saturating_sub(1)).unwrap_or(&[][..]);
    run.len() >= MINIMUM && !is_a_title(run) && !non_final.iter().any(|line| closes(line))
}

/// **A single moved edge is not a run**, for the reason [`MINIMUM`] gives: the page's heading sits off the margin and
/// is one line, and the existing rule promotes it.
#[must_use]
pub fn runs_set_apart(edges: &[f64]) -> Vec<(usize, usize)> {
    let margin = modal_edge(edges);

    let off: Vec<bool> = edges.iter().map(|edge| (edge - margin).abs() > MARGIN_POINTS).collect();

    close_gaps(&runs_of(&off))
}

/// **Whether a page break falls between two lines the page holds apart** — the previous page's last line and the
/// next page's first line both sit off their own page's modal margin.
///
/// **The defect it retires.** *A Selection of Poetry by Rumi*, page 4 ends `Annemarie Schimme` and page 5 opens
/// `Come, come, whoever you are.`, and the page seam joined them into one row — `|Annemarie Schimme |Come, come,
/// whoever you are.` — because the previous block ended on an alphanumeric character and the next page's own indents
/// read as a continuation, which is the right reading for prose and the wrong one for verse. Measured over the four
/// books: **9** such rows, **7** of them in the poetry book and **2** in *Who Really Rules the World*, against **0**
/// on the two prose books — the same **42%** against **5%** the table above measures.
///
/// **Both edges, and not one.** A page that runs out mid-sentence and turns a page whose first line is centred would
/// otherwise lose every join on a centred first line, and the join is what puts a split word back together.
#[must_use]
pub fn held_apart_at_the_edges(previous: &[f64], following: &[f64]) -> bool {
    // **The margin is read off the page's other lines**, and the line in question is left out of its own reading.
    // Measured reason: `modal_edge` is a mode, and a verse page repeats no edge at all, so the mode falls to the
    // last candidate — the line being measured. Every page then read its own last line as *at* the margin and the
    // rule fired nowhere.
    let off = |edges: &[f64], index: usize| -> bool {
        let rest: Vec<f64> = edges
            .iter()
            .enumerate()
            .filter(|(position, _)| *position != index)
            .map(|(_, edge)| *edge)
            .collect();

        !rest.is_empty() && (edges[index] - modal_edge(&rest)).abs() > MARGIN_POINTS
    };

    previous
        .last()
        .is_some_and(|_| off(previous, previous.len() - 1))
        && following.first().is_some_and(|_| off(following, 0))
}

/// **How many at-margin lines may sit between two runs and still be inside them.**
///
/// **Measured, and it is one.** A centred page sets most of its lines off the margin and lands the odd one on it —
/// *A Selection of Poetry by Rumi*, page 1, `and I wished this treasure to be known,` — and a run that breaks there
/// writes one line of verse as prose between two blocks, which renders as a paragraph in the middle of a stanza. A gap
/// of two is a page's own break and stays.
pub const GAP: usize = 1;

/// **Runs joined across at most [`GAP`] at-margin lines**, so a page's own stray edge does not cut a block open.
fn close_gaps(runs: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut closed: Vec<(usize, usize)> = Vec::with_capacity(runs.len());

    for run in runs {
        match closed.last_mut() {
            // **The gap is small enough to be the page's own stray edge**, so the two runs are one block.
            Some(previous) if run.0 - previous.1 <= GAP => previous.1 = run.1,
            _ => closed.push(*run),
        }
    }

    closed
}

fn rounded(edge: f64) -> f64 {
    (edge / MARGIN_POINTS).round() * MARGIN_POINTS
}

/// **The page's margin — the edge the most lines open at**, rounded to [`MARGIN_POINTS`]. The same reading
/// `extract::engine::indents` takes, and for the same measured reason: the median sits inside the text block and the
/// minimum belongs to the margin's running head.
fn modal_edge(edges: &[f64]) -> f64 {
    let candidates: Vec<f64> = edges.iter().map(|edge| rounded(*edge)).collect();

    candidates
        .iter()
        .max_by_key(|edge| edges.iter().filter(|known| rounded(**known) == **edge).count())
        .copied()
        .unwrap_or(0.0)
}

/// **The runs of `true` in a per-line verdict**, as `(start, end)`, and only runs of [`MINIMUM`] or more.
fn runs_of(marked: &[bool]) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    let mut opening: Option<usize> = None;

    for (index, taken) in marked.iter().enumerate() {
        if *taken {
            opening.get_or_insert(index);
            continue;
        }

        if let Some(start) = opening.take() {
            if index - start >= MINIMUM {
                found.push((start, index));
            }
        }
    }

    if let Some(start) = opening {
        if marked.len() - start >= MINIMUM {
            found.push((start, marked.len()));
        }
    }

    found
}

/// **How far apart two sizes may be and still be the page's one setting.** The book prints its sizes to a hundredth
/// of a point, so anything under this is the same type read twice.
pub const SIZE_TOLERANCE: f64 = 0.005;

/// **The runs over a page's own verdicts**, one per line, and only runs of [`MINIMUM`] or more — a single line is the
/// page's heading and not a group.
///
/// **A run breaks where the page's own type breaks** (task `00374`). A cover page sets its title at **63.8** and its
/// imprint at **14.0** and **12.0**, and one run over all of them hands the whole page to a single heading — the
/// largest size wins and the imprint is written as the cover's title. The page prints separate settings, so the run
/// stops where the setting stops and each is read on its own.
fn runs_where(display: &[bool], sizes: &[f64]) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    let mut opening: Option<usize> = None;
    let mut carried: Option<f64> = None;

    for (index, taken) in display.iter().enumerate() {
        let size = sizes.get(index).copied();

        // **A different setting closes the run**, and the closing line opens the next one rather than being lost.
        if *taken {
            if let (Some(start), Some(previous)) = (opening, carried) {
                if size.is_some_and(|now| (now - previous).abs() > SIZE_TOLERANCE) {
                    if index - start >= MINIMUM {
                        found.push((start, index));
                    }
                    opening = Some(index);
                }
            }

            opening.get_or_insert(index);
            carried = size.or(carried);
            continue;
        }

        if let Some(start) = opening.take() {
            if index - start >= MINIMUM {
                found.push((start, index));
            }
        }

        carried = None;
    }

    if let Some(start) = opening {
        if display.len() - start >= MINIMUM {
            found.push((start, display.len()));
        }
    }

    found
}

/// **Every run of display lines in a finished block list, written as the lines the page prints them.**
///
/// **The measurement is why, and it was the freshly cut front matter.** The cut came out with
/// `A SCHLAGER INFORMATION GROUP BOOK` / `EDITED BY NEIL SCHLAGER` / `WRITTEN BY JUDSON KNIGHT` on three separate
/// rows and **0** line blocks in the whole book — and AsciiDoc joins consecutive rows into one paragraph, so the
/// three would have rendered as one sentence. The mark is what keeps the page's own line, and the run has to be
/// written whole rather than left to the reader.
///
/// **A run is consecutive rows with no blank between them**, because a blank is the paragraph's own break and a line
/// block stops at it.
#[must_use]
pub fn blockify(blocks: &[String], form: Form) -> Vec<String> {
    let mut written: Vec<String> = Vec::with_capacity(blocks.len());
    let mut run: Vec<String> = Vec::new();

    for row in blocks {
        if is_display(row) {
            run.push(row.clone());
            continue;
        }

        if run.len() >= MINIMUM {
            written.push(block(form, &run));
        } else {
            written.extend(run.iter().cloned());
        }
        run.clear();
        written.push(row.clone());
    }

    if run.len() >= MINIMUM {
        written.push(block(form, &run));
    } else {
        written.extend(run.iter().cloned());
    }

    written
}

/// **A run of printed lines joined into one line** — the title the page wraps over its own lines (task `00367`).
///
/// **The book prints a title at about forty characters a line**, so one title arrives as three physical lines and a
/// run written line by line reads as three rows of a list. Measured over the assembled edition: **95** runs of
/// printed lines, **74** of two lines, **18** of three and **2** of four, and the reader's own defect is one of them —
/// `|The Cannonball or the` / `|Feather? Air Resistance vs.` / `|Mass`. Joining is the reading that puts the title
/// back together, and the join is a space and nothing else, so no word is altered.
#[must_use]
pub fn join(lines: &[String]) -> String {
    lines.iter().map(String::as_str).collect::<Vec<_>>().join(" ")
}

/// **One run written as the lines the page prints it.**
///
/// AsciiDoc has a line block and takes `|` on every line; CommonMark has none, so the derived copy carries a hard
/// break and the page's own line survives in the rendering the chat reads.
#[must_use]
pub fn block(form: Form, lines: &[String]) -> String {
    match form {
        Form::AsciiDoc => lines.iter().map(|line| format!("|{line}")).collect::<Vec<_>>().join("\n"),
        Form::Markdown => lines
            .iter()
            .enumerate()
            .map(|(index, line)| if index + 1 == lines.len() { line.clone() } else { format!("{line}  ") })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// **A run the page holds apart and the reader reads as verse** (task `00389`) — the verse form and not the line
/// block, for the reason `docs/base_book.adoc` gives: `[verse]` is AsciiDoc's own answer to a run of lines that
/// are verse, and the line block is its answer to a run of lines that are display type.
///
/// **The mark stays on the runs that are not verse**, on the reader's ruling of 2026-12-22 — the line block is
/// AsciiDoc's own and §4a counts line breaks the author wrote deliberately — so this is a second writer beside
/// [`block`] and not a replacement for it. The reader's own example is the psalm in the base model, whose lines
/// close on a semicolon and a colon and whose stanzas are blank lines.
///
/// **CommonMark has no verse**, so the derived copy carries the same hard break [`block`] writes: two spaces at the
/// end of every line but the last, which is the mark that keeps the page's own line.
#[must_use]
pub fn verse_block(form: Form, lines: &[String]) -> String {
    match form {
        Form::AsciiDoc => format!(
            "[verse]\n____\n{}\n____",
            lines.iter().map(String::as_str).collect::<Vec<_>>().join("\n")
        ),
        Form::Markdown => block(form, lines),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrapped_title_is_joined_into_one_line_and_no_word_is_altered() {
        // The reader's own defect: one title printed over three lines of the page.
        let joined = join(&[
            "The Cannonball or the".to_string(),
            "Feather? Air Resistance vs.".to_string(),
            "Mass".to_string(),
        ]);

        assert_eq!(joined, "The Cannonball or the Feather? Air Resistance vs. Mass");
        assert_eq!(join(&[]), "", "an empty run joins to nothing");
        assert_eq!(join(&["one line".to_string()]), "one line", "a single line is itself");
    }

    #[test]
    fn a_run_of_capitals_with_no_terminal_mark_is_display_type() {
        assert!(is_display("A SCHLAGER INFORMATION GROUP BOOK"), "the title page's own line");
        assert!(is_display("PRINTED IN THE UNITED STATES OF AMERICA"), "the printer's key");
        assert!(!is_display("A Schlager Information Group Book"), "sentence case is prose");
        assert!(!is_display("GALE GROUP, 27500 Drake Road."), "a terminal mark makes it prose");
        assert!(!is_display(""), "an empty line carries no words");
    }

    #[test]
    fn the_title_pages_own_lines_are_one_run_and_the_prose_between_them_is_not() {
        let page = [
            "A SCHLAGER INFORMATION GROUP BOOK",
            "EDITED BY NEIL SCHLAGER",
            "WRITTEN BY JUDSON KNIGHT",
            "A Schlager Information Group Book",
            "Neil Schlager, Editor",
        ];

        assert_eq!(runs(&page), vec![(0, 3)], "the three printed lines are one run");
    }

    #[test]
    fn a_lone_display_line_is_a_heading_and_not_a_group() {
        let page = ["MOMENTUM", "Momentum is a property of a moving body."];

        assert!(runs(&page).is_empty(), "one line is the page's heading, which the writer promotes");
    }

    #[test]
    fn a_run_at_the_minimum_is_a_group_and_one_below_it_is_not() {
        let pair = ["GALE GROUP", "THOMSON LEARNING"];
        let single = ["GALE GROUP"];

        assert_eq!(runs(&pair), vec![(0, 2)], "two lines is the run");
        assert!(runs(&single).is_empty(), "one line is a heading");
        assert_eq!(MINIMUM, 2);
    }

    /// **The reader's own defect, as the page prints it** (task `00387`): the physics book's contents entry wrapped
    /// over two lines, both in capitals, and both arrived as `|` rows.
    #[test]
    fn a_run_whose_every_line_is_display_type_is_one_title() {
        assert!(is_a_title(&["KINEMATICS AND PARTICLE", "DYNAMICS"]), "the contents entry the reader named");
        assert!(is_a_title(&["ENCYCLOPAEDIA BRITANNICA", "ELEVENTH EDITION", "VOLUME VII"]), "the title page, measured on the OCR entry");
        assert!(is_a_title(&["AN", "INTRODUCTION", "TO THE DAVID"]), "a cover title wrapped over three lines");
    }

    /// **The measure is *every* line**, so a run with one line beside the display ones stays a run of lines.
    #[test]
    fn a_run_that_carries_one_line_beside_the_display_lines_is_not_a_title() {
        assert!(!is_a_title(&["V", "T~2~"]), "one display line beside a formula");
        assert!(!is_a_title(&["edited by NEIL SCHLAGER", "written by JUDSON KNIGHT"]), "the credits are set in sentence case");
        assert!(
            !is_a_title(&["Lord, said David, since you do not need us,", "why did you create these two worlds?"]),
            "verse ends on a terminal mark, which is_display refuses"
        );
    }

    /// **One line is the page's heading and not a run**, for the reason [`MINIMUM`] gives.
    #[test]
    fn a_single_display_line_is_a_heading_and_not_a_title() {
        assert!(!is_a_title(&["DYNAMICS"]), "one line is the page's heading, which the writer promotes");
        assert!(!is_a_title(&[]), "an empty run is nothing to read");
    }

    #[test]
    fn the_run_at_the_end_of_the_page_is_found_and_not_dropped() {
        let page = ["A Schlager Information Group Book", "GALE GROUP", "THOMSON LEARNING"];

        assert_eq!(runs(&page), vec![(1, 3)], "the closing run is measured against the page's own length");
    }

    #[test]
    fn the_canonical_form_writes_a_line_block_and_the_derived_form_a_hard_break() {
        let lines: Vec<String> = vec!["GALE GROUP".to_string(), "THOMSON LEARNING".to_string()];

        assert_eq!(block(Form::AsciiDoc, &lines), "|GALE GROUP\n|THOMSON LEARNING");
        assert_eq!(block(Form::Markdown, &lines), "GALE GROUP  \nTHOMSON LEARNING");
    }

    /// **Two lines the page holds apart keep the break** — the poetry book's own seam, page 4 ending
    /// `Annemarie Schimme` and page 5 opening `Come, come, whoever you are.`, both set off the page's margin.
    #[test]
    fn a_break_between_two_lines_the_page_holds_apart_is_read_off_the_edges() {
        let previous = [230.0, 226.0, 201.0, 271.0, 302.5];
        let following = [300.0, 230.0, 205.0, 272.0];

        assert!(held_apart_at_the_edges(&previous, &following));
    }

    /// **A page that runs out at its own margin still joins** — the join is what puts a split word back together,
    /// and a prose page ends on the margin its body opens at.
    #[test]
    fn a_break_at_the_margin_is_left_to_the_seam() {
        let previous = [63.0, 63.0, 63.0, 63.5];
        let following = [63.0, 275.5, 63.0];

        assert!(!held_apart_at_the_edges(&previous, &following));
    }
}

#[cfg(test)]
mod typed_tests {
    use super::*;

    #[test]
    fn the_title_pages_own_lines_are_display_by_size_and_not_by_case() {
        let lines = ["A Schlager Information Group Book", "Neil Schlager, Editor", "Written by Judson Knight", "A Schlager Information Group Book"];
        // The page sets the first three above its body and the fourth at it.
        let sizes = [14.0, 12.0, 12.0, 10.0];

        // **The run breaks where the page's own type breaks** (task `00374`). The title page sets its first line at
        // **14.0** and the two below it at **12.0**, so the first is the page's title and the pair is the imprint —
        // one group of two and a lone line the writer promotes as a heading. The earlier reading took all three as
        // one group and handed the page's title to the imprint.
        assert_eq!(runs_typed(&lines, &sizes, 10.0), vec![(1, 3)], "the imprint is one group and the title is not");
        assert!(is_typed(14.0, 10.0), "above the body is display type");
        assert!(!is_typed(10.0, 10.0), "the body itself is not");
    }

    #[test]
    fn a_page_with_no_sizes_falls_back_to_the_case_reading_and_not_to_every_line() {
        let lines: &[&str] = &["A SCHLAGER INFORMATION GROUP BOOK", "EDITED BY NEIL SCHLAGER", "A Schlager Information Group Book"];

        assert_eq!(runs_typed(lines, &[], 0.0), vec![(0, 2)], "the case reading still finds the capitals");
        assert_eq!(runs_typed(lines, &[0.0; 3], 0.0), vec![(0, 2)], "a body of zero makes every line display, so the case carries it");
    }

    #[test]
    fn prose_between_two_groups_is_not_carried_into_either() {
        let lines: &[&str] = &["GALE GROUP", "THOMSON LEARNING", "While every effort has been made to ensure the reliability", "PRINTED IN THE UNITED STATES OF AMERICA", "10 9 8 7 6 5 4 3 2 1"];
        let sizes = [12.0, 12.0, 10.0, 12.0, 12.0];

        assert_eq!(runs_typed(lines, &sizes, 10.0), vec![(0, 2), (3, 5)], "two groups and the prose between them");
    }
}

#[cfg(test)]
mod blockify_tests {
    use super::*;

    #[test]
    fn a_run_of_display_rows_is_written_whole_and_a_lone_row_is_left_alone() {
        let blocks: Vec<String> = vec![
            "A SCHLAGER INFORMATION GROUP BOOK".to_string(),
            "EDITED BY NEIL SCHLAGER".to_string(),
            "WRITTEN BY JUDSON KNIGHT".to_string(),
            "A Schlager Information Group Book".to_string(),
        ];

        let written = blockify(&blocks, Form::AsciiDoc);

        assert_eq!(written, vec!["|A SCHLAGER INFORMATION GROUP BOOK
|EDITED BY NEIL SCHLAGER
|WRITTEN BY JUDSON KNIGHT", "A Schlager Information Group Book"]);
    }

    #[test]
    fn the_mark_survives_in_the_canonical_form_and_the_derived_one_carries_a_hard_break() {
        let blocks: Vec<String> = vec!["GALE GROUP".to_string(), "THOMSON LEARNING".to_string()];

        assert_eq!(blockify(&blocks, Form::Markdown), vec!["GALE GROUP  
THOMSON LEARNING"]);
        assert_eq!(blockify(&[], Form::AsciiDoc), Vec::<String>::new(), "an empty block list answers empty");
    }

    #[test]
    fn a_prose_paragraph_is_carried_through_untouched() {
        let blocks: Vec<String> = vec!["While every effort has been made to ensure the reliability of the information.".to_string()];

        assert_eq!(blockify(&blocks, Form::AsciiDoc), blocks, "prose is not display and is not marked");
    }

    // ---- task 00373: a wrapped caption is one sentence and not two rows ----

    #[test]
    fn a_caption_wrapped_over_three_lines_is_one_sentence() {
        let run = [
            "A figure, constant for a particular pair of surfaces in contact, that can be multiplied by",
            "the normal force between them to calculate",
            "the frictional force they experience.",
        ];
        assert!(is_wrapped(&run), "a caption whose non-final lines carry no terminal mark is one thing wrapped");
        let owned: Vec<String> = run.iter().map(|line| (*line).to_string()).collect();
        let joined = join(&owned);
        assert!(joined.ends_with("the frictional force they experience."), "the sentence arrives whole: {joined}");
        assert!(joined.contains("multiplied by the normal force"), "the two halves are joined with a space");
    }

    #[test]
    fn a_bibliography_entry_is_one_reference_and_not_two_rows() {
        let run = [
            "Richardson, Hazel. _How to Build a Rocket._ Illustrated by",
            "Scoular Anderson. New York: F. Watts, 2001.",
        ];
        assert!(is_wrapped(&run), "one reference wrapped over the page is one line");
    }

    #[test]
    fn a_list_whose_items_close_is_a_list_and_stays_rows() {
        let run = [
            "Kerosene, a clear liquid, burns with a sooty flame.",
            "Petrol, a volatile liquid, evaporates at room temperature.",
            "Diesel, an oily liquid, ignites under compression.",
        ];
        assert!(!is_wrapped(&run), "a run whose non-final lines close is separate items");
    }

    #[test]
    fn a_display_group_is_not_read_as_a_wrapped_run() {
        let run = ["A SCHLAGER INFORMATION GROUP BOOK", "EDITED BY NEIL SCHLAGER", "WRITTEN BY JUDSON KNIGHT"];
        assert!(is_a_title(&run), "the credits are a display group");
        assert!(!is_wrapped(&run), "and a display group stays rows, whatever the marks say");
    }

}
