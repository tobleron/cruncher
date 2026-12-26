//! The page's columns, as the cut reads them (tasks `00319`, `00384`).
//!
//! One concern: **where a page's printed lines divide, and what the cut does at the divide.** The engine reads a
//! page's columns and carries them on [`extract::PageText::columns`]; this module is the other half of that fact —
//! what the cut does with it. It was three readings living inside [`crate::prose`], which by then carried a second
//! concern of its own, so it moved out rather than growing the file it was in.
//!
//! **The three readings, and the order they run in is the finding:**
//!
//! - [`edge_breaks`] — the page's own line geometry. [`extract::PageText::edges`] carries one left edge per line of
//!   the page's text, so a kept line is matched to its own edge by exact text and a line past the page's margin
//!   opens a block. **It arrives empty on most pages**, because `bounded_edges` refuses the reading whenever the
//!   band count and the printed line count part company — measured on **19 of 365** pages of *Science of Everyday
//!   Things* and **4 of 100** of the encyclopedia's first hundred, and a page carrying two columns on one baseline
//!   always parts them.
//! - [`column_breaks`] — the page's columns by text, run where the geometry finds nothing.
//! - [`split_columns`] — **the line the text layer fused** (task `00384`). Page 14 of *A Selection of Poetry by
//!   Rumi* prints `What is the mi'raj` at x **130.5** and `mi'raj according to Islamic tradition` at x **269.2** on
//!   one baseline at **429.0**, **138.7 pt** apart, and the text layer hands back one line carrying both. Neither
//!   reading above can act on it: both match a kept line against a line the page prints, and there is no such line.

/// Where a kept line crosses into another column, by the page's own columns (task `00319`).
///
/// An atlas prints labels down a column with no justified paragraph, so a line opening a new column has no word to
/// rejoin: it is a new block, and the separator between the two columns is a paragraph break rather than a space or
/// nothing. `columns` is the page's lines read column by column (`extract::engine::columns`, carried on
/// [`extract::PageText::columns`]), and the returned indices are the lines that open one.
///
/// The match walks the columns in order with one cursor each: a line is looked for from the current column's cursor
/// onward, a hit in a later column is a crossing (and moves there), a hit in the current one just advances, and a
/// line the columns do not carry (furniture already dropped, a caption, a heading the page prints between columns)
/// changes nothing. A page read as one column crosses nowhere.
#[must_use]
pub fn column_breaks(lines: &[&str], columns: &[Vec<String>]) -> Vec<usize> {
    if columns.len() < 2 {
        return Vec::new();
    }

    let trimmed: Vec<&str> = lines.iter().map(|line| line.trim()).collect();
    let mut cursors: Vec<usize> = vec![0; columns.len()];
    let mut current = 0;
    let mut breaks = Vec::new();

    for (index, line) in trimmed.iter().enumerate() {
        if line.is_empty() {
            continue;
        }

        let found = (current..columns.len()).find_map(|column| {
            columns[column][cursors[column]..]
                .iter()
                .position(|candidate| candidate.trim() == *line)
                .map(|offset| (column, offset))
        });

        let Some((column, offset)) = found else { continue };

        if column > current && index > 0 {
            breaks.push(index);
        }
        current = column;
        cursors[column] += offset + 1;
    }

    breaks
}

/// Where a kept line crosses into another column, by the page's line edges (task `00319`).
///
/// `text_lines` and `edges` are parallel — one left edge per line of the page's bounded text, as `read` computes
/// them — and each kept line is matched to its own edge by exact text, in order (a line printed twice matches the
/// next occurrence). The page's **modal edge** is its margin; a line whose edge is more than [`COLUMN_POINTS`] past
/// it is a column, and it opens a block when the line before it sat in a different edge cluster. This is the
/// geometry the text-matched [`column_breaks`] could not reach: the column reading and the bounded text are two
/// readings of the same page.
#[must_use]
pub fn edge_breaks(kept: &[&str], text_lines: &[&str], edges: &[f64]) -> Vec<usize> {
    if edges.len() != text_lines.len() || edges.is_empty() {
        return Vec::new();
    }

    let pairs: Vec<(&str, f64)> = text_lines.iter().map(|line| line.trim()).zip(edges.iter().copied()).collect();

    // The modal edge, at 1 pt: the margin the book's body is set at.
    let mut counts: std::collections::HashMap<i64, usize> = std::collections::HashMap::new();
    for (_, x) in &pairs {
        *counts.entry(x.round() as i64).or_default() += 1;
    }
    // **Two edges tied for the most lines are decided by the page and not by the hash table** (task `00388`).
    // [`std::collections::HashMap`] is seeded per process, so a plain `max_by_key` over the counts returns the
    // first maximum it meets and a page with two edges on the same count picks a different margin on every run.
    // The tie-break is the **leftmost** edge, `Reverse` putting the smaller x ahead: the body's opening margin is
    // the one the page sets its columns against. Measured over six re-cuts of *Who Really Rules the World* on one
    // binary before the fix: **507, 511, 509, 509, 504, 509** blocks, one chapter moving between runs and losing
    // a heading and its anchor at `THE BIONIC COW` on the runs that moved.
    let Some((&margin, _)) = counts.iter().max_by_key(|(x, count)| (**count, std::cmp::Reverse(**x))) else {
        return Vec::new();
    };
    let margin = margin as f64;

    let mut breaks = Vec::new();
    let mut cursor = 0;
    let mut previous: Option<f64> = None;

    for (index, line) in kept.iter().enumerate() {
        let wanted = line.trim();
        let Some(offset) = pairs[cursor..].iter().position(|(text, _)| *text == wanted) else { continue };

        let x = pairs[cursor + offset].1;
        cursor += offset + 1;

        if index > 0 && x - margin > COLUMN_POINTS && previous.is_none_or(|last| (last - x).abs() > SAME_COLUMN_POINTS) {
            breaks.push(index);
        }
        previous = Some(x);
    }

    breaks
}

/// **A printed line carrying two columns, written as the two lines the page printed** (task `00384`).
///
/// **The page prints two lines and the text layer hands back one.** Page 14 of *A Selection of Poetry by Rumi*
/// prints `What is the mi'raj` at x **130.5** and `mi'raj according to Islamic tradition` at x **269.2** on one
/// baseline at **429.0**, and the footnote **12** between them at x **254.4**, **423.5**. The text layer returns all
/// three as one line — `What is the mi'raj12 mi'raj according to Islamic tradition` — so [`column_breaks`] matches
/// neither half and the edition carries the two columns as one sentence.
///
/// **The page's own columns carry the fact**, so the split is read off them and not guessed: a line that opens with
/// one column's line and carries a later column's line further along is the two lines the page printed, joined. The
/// split lands at the start of the later one, **which keeps the footnote on the column it marks** — `12` belongs to
/// the left column's `mi'raj`, and it stays with it.
///
/// A line the columns do not carry is returned exactly as it came, and a page read as one column is untouched.
#[must_use]
pub fn split_columns(lines: &[&str], columns: &[Vec<String>]) -> Vec<String> {
    if columns.len() < 2 {
        return lines.iter().map(|line| (*line).to_string()).collect();
    }

    lines
        .iter()
        .flat_map(|line| split_carried(line, columns).unwrap_or_else(|| vec![(*line).to_string()]))
        .collect()
}

/// **The two halves of one printed line**, when the line opens with a column's line and carries a later column's.
///
/// `None` where the line is one column's, where the later line lands inside the opening one, or where the page
/// carries one column — all three are a line the page printed as one.
fn split_carried(line: &str, columns: &[Vec<String>]) -> Option<Vec<String>> {
    let printed = line.trim();

    columns.iter().enumerate().find_map(|(left, openings)| {
        openings.iter().find_map(|opening| {
            let opening = opening.trim();
            let head = (!opening.is_empty() && printed.starts_with(opening)).then_some(opening.len())?;

            columns[left + 1..]
                .iter()
                .flatten()
                .find_map(|carried| {
                    let carried = carried.trim();
                    let at = printed.find(carried)?;

                    // **Inside the opening line is the same line twice**, and `at == 0` is a line the page printed
                    // as one column's.
                    //
                    // **Two tests, and the measurement behind each.** The split has to land **where the page printed
                    // a space between the two lines**, and **what it prints between them carries no letter** — page
                    // 14 prints the footnote **12**, already written as a mark by this point (`^12^`), so prose
                    // between the lines means the split is not this page's. Measured on *Science of Everyday Things*,
                    // a split landing inside a superscript came back as `kg/m^3^` written `kg/m^ 3^`.
                    (at > head
                        && !printed[head..at].chars().any(char::is_alphabetic)
                        && printed[..at].ends_with(char::is_whitespace))
                        .then(|| vec![printed[..at].trim_end().to_string(), printed[at..].trim().to_string()])
                })
        })
    })
}

/// **The page's lines read down the columns** (task `00384`): the ordered lines, and where each column opens.
///
/// **A page printed in two columns arrives interleaved by baseline**, so the stream's order is left, right, left,
/// right and every reader downstream joins the wrong ends. [`column_breaks`] marks where the reader switches column
/// and leaves the order alone; this **orders** the lines — each is matched to the column whose next unread line it
/// is, and the columns are then written one after the other with a break at every hand-over.
///
/// **Measured on page 14 of *A Selection of Poetry by Rumi*.** The page prints `What is the mi'raj` at x **130.5**
/// and `mi'raj according to Islamic tradition` at x **269.2** on one baseline at **429.0**, and the cut now splits
/// that line into two ([`split_columns`]) — but the page's own lines still arrive left, right, left, left, right,
/// left, right, so the two columns were joined inside the block. Read down, they come back as **two blocks, each
/// reading its own column**, which is the reader's guarantee (`docs/CRUNCHER_REQUIREMENTS.txt` §4a).
///
/// **The reading runs only where the page's own columns carry every line it prints.** A line a column does not
/// carry is guessed into whichever column is open, and guessing is what cost the prose books: read down on every
/// baseline page, *Science of Everyday Things* moved **+87 words** across **21** chapters with the columns landing
/// in the wrong block, and the date `(1857-1894)` came back cut at `(1857-`. Carried whole-page or not at all, the
/// reading runs on the page it fixes and stops on the pages it would guess on — measured over the four books against
/// the same build with the rule off: **5 128 → 5 128**, **199 282 → 199 284**, **19 617 → 19 617**, **126 955 →
/// 126 958**, so **+5 words** over **381 pages**, every one of them a heading mark or a chapter anchor and none of
/// them prose.
///
/// `None` where the page carries one column, no line matches, or a line the columns do not carry — a page read as
/// one column is the page's own text, and [`column_breaks`] still answers it.
#[must_use]
pub fn read_down(lines: &[&str], columns: &[Vec<String>]) -> Option<(Vec<String>, Vec<usize>)> {
    if columns.len() < 2 {
        return None;
    }

    let trimmed: Vec<&str> = lines.iter().map(|line| line.trim()).collect();
    let mut cursors: Vec<usize> = vec![0; columns.len()];
    let mut groups: Vec<Vec<String>> = vec![Vec::new(); columns.len()];
    let mut placed = 0;
    let mut lines_read = 0;

    for line in &trimmed {
        if line.is_empty() {
            continue;
        }
        lines_read += 1;

        // **The next unread line of the column that carries it** — the page's own text is the reference, so a line
        // that opens with a column's line is that column's, and the footnote the split left on it stays with it.
        let found = columns.iter().enumerate().find_map(|(column, carried)| {
            carried[cursors[column]..]
                .iter()
                .position(|candidate| line.starts_with(candidate.trim()))
                .map(|offset| (column, offset))
        });

        if let Some((column, offset)) = found {
            groups[column].push((*line).to_string());
            cursors[column] += offset + 1;
            placed += 1;
        }
    }

    // **Every line the page prints belongs to a column, or the reading is guessing.**
    if placed == 0 || placed != lines_read {
        return None;
    }

    let mut ordered: Vec<String> = Vec::new();
    let mut seams = Vec::new();

    for group in groups {
        if group.is_empty() {
            continue;
        }
        if !ordered.is_empty() {
            seams.push(ordered.len());
        }
        ordered.extend(group);
    }

    (!seams.is_empty()).then_some((ordered, seams))
}

/// **The seams that fall inside one stretch of the block**, shifted to the stretch's own first line.
///
/// The paragrapher runs over the prose **between** the page's display runs, so a seam counted on the whole block has
/// to be read against the slice it lands in — and a seam outside it is not a break in that slice at all.
#[must_use]
pub fn seams_within(seams: &[usize], start: usize, length: usize) -> Vec<usize> {
    seams
        .iter()
        .copied()
        .filter(|seam| *seam >= start && *seam < start + length)
        .map(|seam| seam - start)
        .collect()
}

/// **Whether the pair is one range the page printed with a hyphen** — `(1738-` over `1822)` (task `00387`).
///
/// [`crate::seam::Words::prints_join`] does read the pair, and reads it to nothing: `close` takes the `-` off the
/// line above and the two halves come back as `"1738"` and `"1822"`, and the question it asks is whether the book
/// prints `17381822` — which no book does, because the two halves are **two numbers and not one word**. That is
/// `00385`'s named residue, and it is not a letters-only problem: the predicate carries digits already.
///
/// **Both halves are numeric and the line above closes on a hyphen**, and that is the whole test. It refuses a
/// caption ending `ELAS TOM -` because the half above the hyphen is letters, and it refuses a page seam whose next
/// line opens `ential Reflections…` because that half carries no digits.
fn hyphen_range(last: &str, next: &str) -> bool {
    let trimmed = last.trim_end();
    // **The hyphen is taken off before the half above it is read**, for the reason `seam::close` gives: read against
    // the line as printed, the reversed characters begin at the `-` and the run stops before a single digit.
    let above = trimmed.strip_suffix('-').unwrap_or(trimmed);
    let head: String = above
        .chars()
        .rev()
        .take_while(|character| character.is_numeric())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    let tail: String = next.trim().chars().take_while(|character| character.is_numeric()).collect();

    trimmed.ends_with('-') && !head.is_empty() && !tail.is_empty()
}

/// **A break does not land between two lines the page prints as one word** (task `00385`).
///
/// The page prints `(1627-` at the foot of one column and `1691)` at the head of the next, and
/// [`crate::prose::joins`] reads the pair as one token, so the break the columns found is the page's own line break
/// **inside** the date — and taking it turns `(1627-1691)` into two blocks with a space where the book printed one
/// word. Measured over the four books, this returns **+11** of *Science of Everyday Things*'s **+13** words.
///
/// **A range is the second half of the same fact** (`00387`), read by [`hyphen_range`] and not by the join: the two
/// halves of a date are two numbers and the book prints no token that is both of them at once.
#[must_use]
pub fn breaks_closing_a_word(breaks: &[usize], lines: &[&str], words: &crate::seam::Words) -> Vec<usize> {
    breaks
        .iter()
        .copied()
        .filter(|break_at| {
            if *break_at == 0 || *break_at >= lines.len() {
                return true;
            }

            let last = lines[*break_at - 1];
            let next = lines[*break_at];

            !(crate::prose::joins(words, last, next) || hyphen_range(last, next))
        })
        .collect()
}

/// The same **40 pt** bar `extract::engine::indents` measured and [`crate::prose`]'s hyphen rule carries: indents
/// under it, columns far over.
const COLUMN_POINTS: f64 = 40.0;

/// Two edges within this distance are the same column (`extract::engine::indents`' 20 pt radius).
const SAME_COLUMN_POINTS: f64 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// **A break does not land between two halves of one word** (task `00385`). The book prints `mer-cury` and
    /// `mercury`, so the pair is one token and the break the columns found between them is the page's own line
    /// break **inside** the word. [`crate::prose::joins`] is **letters only**, which is why the date `(1627-1691)`
    /// still comes back cut: the pair carries no letters for the test to read.
    #[test]
    fn a_break_does_not_land_between_two_halves_of_one_word() {
        let words = crate::seam::Words::from(&["mer-cury", "mercury"]);
        let lines = ["the mass of mer-", "cury is its own", "and the break stands"];

        assert_eq!(
            breaks_closing_a_word(&[1, 2], &lines, &words),
            vec![2],
            "the pair the book prints joined is one word, and the break after it stands"
        );
    }

    /// **A break with no pair to join onto is kept** — the first line opens the page, and a pair the book does not
    /// print joined is two words however the columns read them.
    #[test]
    fn a_break_with_no_pair_to_join_is_kept() {
        let words = crate::seam::Words::from(&["mer-cury", "mercury"]);
        let lines = ["the first column", "mer-cury", "mercury"];

        assert_eq!(
            breaks_closing_a_word(&[0, 1], &lines, &words),
            vec![0, 1],
            "the first line opens the page, and the pair below it is two words"
        );
    }

    /// **A break does not land inside a date range** (task `00387`). The page prints `(1738-` at the foot of one
    /// column and `1822)` at the head of the next, and the join reads the pair to nothing — the two halves are two
    /// numbers and no book prints `17381822`. The range is one token, so the break comes out.
    #[test]
    fn a_break_does_not_land_inside_a_date_range() {
        let words = crate::seam::Words::from(&["1738", "1822"]);
        let lines = ["William Herschel (1738-", "1822), first scientist", "and the next paragraph"];

        assert_eq!(
            breaks_closing_a_word(&[1, 2], &lines, &words),
            vec![2],
            "the range is one token, and the break after it stands"
        );
    }

    /// **Both halves numeric and a hyphen above** is the whole test, so a caption and a page seam are refused and a
    /// split word is left to the join that already reads it.
    #[test]
    fn a_caption_and_a_page_seam_are_not_a_range() {
        assert!(!hyphen_range(".POLYMERS AND ELAS TOM -", "image::../figures/p00152-00.png"), "the half above the hyphen is letters");
        assert!(
            !hyphen_range("Sadi Carnot (1796-", "ential Reflections on the Motive Power of Fire"),
            "the half below carries no digits, which is the page seam 00387 measured"
        );
        assert!(hyphen_range("William Herschel (1738-", "1822), first scientist"), "the range is one token");
        assert!(!hyphen_range("the mass of mer-", "cury is its own"), "a split word is the join's and not the range's");
    }

    /// Task `00319`: a kept line past the margin opens a block, by geometry.
    #[test]
    fn an_edge_past_the_margin_is_a_break_and_the_margin_is_not() {
        let text = ["Body line one", "Body line two", "Label A", "Label B", "Body line three"];
        let edges = [66.0, 66.0, 180.0, 180.0, 66.0];
        // Labels A and B are one column: only the crossing into it breaks.
        let kept = ["Body line one", "Body line two", "Label A", "Label B", "Body line three"];
        assert_eq!(edge_breaks(&kept, &text, &edges), vec![2]);
        // A kept line the text does not carry changes nothing.
        assert_eq!(edge_breaks(&["Body line one", "Unknown", "Label A"], &text, &edges), vec![2]);
        // A page with no edges crosses nowhere.
        assert_eq!(edge_breaks(&kept, &text, &[]), Vec::<usize>::new());
        assert_eq!(edge_breaks(&kept, &text[..3], &edges), Vec::<usize>::new(), "misaligned lengths are refused");
    }

    /// Task `00319`: a line that opens a new column is a new block.
    #[test]
    fn a_line_crossing_into_the_next_column_is_a_break() {
        let columns = vec![
            vec!["Ultrasound".to_string(), "Professor of Clinical Anatomy".to_string()],
            vec!["Acetabulum".to_string(), "Acromion".to_string()],
        ];
        let lines = ["Ultrasound", "Professor of Clinical Anatomy", "Acetabulum", "Acromion"];

        assert_eq!(column_breaks(&lines, &columns), vec![2], "the second column opens at index 2");
    }

    #[test]
    fn one_column_or_unknown_lines_cross_nowhere() {
        let one = vec![vec!["A".to_string(), "B".to_string()]];
        assert!(column_breaks(&["A", "B"], &one).is_empty(), "a single column is no crossing");

        let two = vec![vec!["A".to_string()], vec!["B".to_string()]];
        assert!(column_breaks(&["furniture", "A", "caption", "B"], &two).len() == 1, "unknown lines change nothing");
        assert!(column_breaks(&[], &two).is_empty());
    }

    /// **The reader's case** (task `00384`). Page 14 of *A Selection of Poetry by Rumi* prints two lines on one
    /// baseline and the text layer returns one line carrying both, with the footnote between them. The two columns
    /// are the fact, so the split is read off them — and the footnote stays on the column it marks.
    #[test]
    fn a_line_carrying_two_columns_is_written_as_two() {
        let columns = vec![
            vec!["What is the mi'raj".to_string(), "is the ascend of Muhammad".to_string()],
            vec!["mi'raj according to Islamic tradition".to_string(), "Non-existence.".to_string()],
        ];
        let lines = ["What is the mi'raj12 mi'raj according to Islamic tradition"];

        assert_eq!(
            split_columns(&lines, &columns),
            vec!["What is the mi'raj12".to_string(), "mi'raj according to Islamic tradition".to_string()],
            "the split lands at the start of the later column's line"
        );
    }

    /// **A line the columns do not carry is left exactly as it came** — the page printed one line and the cut
    /// writes one line, so a caption, a heading or a verse line is not taken apart by the rule.
    #[test]
    fn a_line_the_columns_do_not_carry_is_left_alone() {
        let columns = vec![
            vec!["Ultrasound".to_string(), "Professor of Clinical Anatomy".to_string()],
            vec!["Acetabulum".to_string(), "Acromion".to_string()],
        ];
        let lines = ["Be with those who mix with God", "as honey blends with milk, and say,"];

        assert_eq!(split_columns(&lines, &columns), vec!["Be with those who mix with God".to_string(), "as honey blends with milk, and say,".to_string()]);
    }

    /// **A page read as one column is untouched**, and a later column's line landing inside the opening one is the
    /// same line twice rather than two.
    #[test]
    fn one_column_or_an_overlapping_split_is_not_taken() {
        let one = vec![vec!["A".to_string(), "B".to_string()]];
        assert_eq!(split_columns(&["A and B"], &one), vec!["A and B".to_string()]);

        let overlapping = vec![vec!["What is the mi'raj".to_string()], vec!["mi'raj".to_string()]];
        assert_eq!(split_columns(&["What is the mi'raj"], &overlapping), vec!["What is the mi'raj".to_string()]);
    }

    /// **The reader's gate** (task `00384`). Page 14's lines arrive interleaved by baseline, and read in the stream's
    /// order the two columns join inside the block. Read down, they come back as two blocks, each reading its own
    /// column — the reader's guarantee, and the page's own lines below.
    #[test]
    fn two_columns_are_read_down_and_not_across() {
        let columns = vec![
            vec!["What is the mi'raj".to_string(), "is the ascend of Muhammad".to_string(), "The religion and creed".to_string()],
            vec!["mi'raj according to Islamic tradition".to_string(), "Non-existence.".to_string()],
        ];
        let lines = [
            "What is the mi'raj12",
            "mi'raj according to Islamic tradition",
            "is the ascend of Muhammad",
            "Non-existence.",
            "The religion and creed",
        ];

        let (ordered, seams) = read_down(&lines, &columns).expect("the page carries two columns");

        let expected = vec![
            "What is the mi'raj12".to_string(),
            "is the ascend of Muhammad".to_string(),
            "The religion and creed".to_string(),
            "mi'raj according to Islamic tradition".to_string(),
            "Non-existence.".to_string(),
        ];
        assert_eq!(ordered, expected);
        assert_eq!(seams, vec![3], "the second column opens at index 3");
    }

    /// **A line the columns do not carry stops the reading**, because placing it is a guess at which column it
    /// belongs to. Measured: read down on every baseline page, the prose books moved **+87 words** across **21**
    /// chapters with the columns landing in the wrong block, so the whole page is carried or nothing is.
    #[test]
    fn a_line_the_columns_do_not_carry_stops_the_reading() {
        let columns = vec![vec!["Body left".to_string()], vec!["Body right".to_string()]];
        let lines = ["Be with those who mix with God", "Body left", "Body right"];

        assert!(
            read_down(&lines, &columns).is_none(),
            "a line no column carries is a guess, and a guess is not the reading"
        );
    }

    /// **A page read as one column, and a page no line matches, are the page's own text** — the reading returns
    /// nothing and [`column_breaks`] answers instead.
    #[test]
    fn one_column_or_no_match_returns_nothing() {
        let one = vec![vec!["A".to_string(), "B".to_string()]];
        assert!(read_down(&["A", "B"], &one).is_none(), "a single column is no reading");

        let two = vec![vec!["A".to_string()], vec!["B".to_string()]];
        assert!(read_down(&["furniture", "caption"], &two).is_none(), "a line no column carries is no reading");
    }

    /// **A seam outside the stretch is not a break in it**, which is what the paragrapher's runs between the page's
    /// display blocks are read against.
    #[test]
    fn a_seam_is_read_against_the_stretch_it_lands_in() {
        assert_eq!(seams_within(&[2, 5], 0, 7), vec![2, 5]);
        assert_eq!(seams_within(&[2, 5], 6, 2), Vec::<usize>::new(), "the seams fall outside the stretch");
        assert_eq!(seams_within(&[2, 5], 2, 4), vec![0, 3], "the seams are shifted to the stretch's own lines");
    }
}