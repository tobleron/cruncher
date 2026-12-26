//! The editorial assembly: a page's lines back into prose (task `00288`).
//!
//! One concern, ported from `/tmp/cruncher-chunkwork/scripts/assemble.py` — the reader asked for this
//! route to be **native to the Rust app** (*"we need this pipeline to be native to our rust app as
//! well"*), and this is the leg that turns a page of Pdfium lines into paragraphs.
//!
//! Four operations, each measured on *Science of Everyday Things* rather than assumed:
//!
//! - **`close_hyphens`** — the book hyphenates with **U+00AD**, which the ASCII rule alone left as
//!   `conser vation`. Both are closed: the soft hyphen is removed outright and the ASCII break is
//!   joined.
//! - **the margin head, dropped by position** — a leading line shorter than
//!   [`MARGIN_HEAD_CHARS`] is furniture, and it stops at the first real line. `Conservation` and `Laws`
//!   print **7 and 6** times over the book, indistinguishable from ordinary short lines by frequency, so
//!   frequency cannot separate them and position can.
//! - **the furniture, dropped by count and by pattern** — a line printed on more than [`FURNITURE_PAGES`]
//!   pages, plus whatever pattern the book's own repeated footer matches. The per-entry furniture prints
//!   **38–40** times over 365 pages (`CONCEPT`, `HOW IT WORKS`, `APPLICATIONS`, `WHERE TO LEARN MORE`,
//!   `KEY TERMS`) and the most repeated ordinary line below it is **24**, so thirty is the bar with room on
//!   both sides. **The patterns come from two readers** (task `00312`): the page's ends at the footer's bar,
//!   and the page's **head region** — its first [`HEAD_REGION_LINES`] lines — at a bar of two, because the
//!   section-name heads (`Frame of` / `Reference`, nine pages each) and the mixed-case running head (nine
//!   part openers) print on too few pages to reach thirty and fused into the prose at every page seam.
//! - **the paragraph breaks, located from `indents`** — the page text carries no indentation at all,
//!   measured at **0** blank lines across 91 lines of page 36, so the boundary is recovered from the
//!   lines' left edges and then **located** in the joined prose. A fragment that cannot be found is
//!   dropped rather than guessed at: `2` and `ω,` are superscripts, not paragraph starts, and they are
//!   the ones that do not locate.
//!
//! The breaks are inserted **back to front**, so an earlier offset does not move the later ones.

use std::sync::OnceLock;

use regex::Regex;

/// A leading line of a page carrying no more than this many words is the **margin head**, not body text.
///
/// **The bound is a word count and not a character count** (task `00321`). At 20 characters the walk stopped
/// at the first line with **two** words, so a section name printed one word to a line survived past its
/// second half — `Mechanical` / `Advantage` / `and Simple` / `Machines` — and `Machines` was fused into the
/// prose beside it. Four is the widest display line the book prints (`GENERAL CONCEPTS GENERAL CONCEPTS`)
/// and the body's shortest leading line is eight words, so the bound sits between the two.
pub const HEAD_DISPLAY_WORDS: usize = 4;

/// A line printed on more than this many pages is furniture, not body text.
pub const FURNITURE_PAGES: usize = 30;

/// How many lines a page prints as its **head region** — the lines at the top of the page, where a book
/// prints its running head and its section name.
pub const HEAD_REGION_LINES: usize = 3;

/// A head-region shape printed on at least this many pages is the running head, not body text.
///
/// **The bar is two, against the footer's thirty** (task `00312`), and the measurement is why: over
/// *Science of Everyday Things* the head region carries the two full running heads at **61 and 54** pages,
/// the mixed-case running head `SCIENCE OF EVERYDAY THINGS real-life Physics` at **9** — every part opener —
/// and the section-name heads at **5 to 14** each (`Motion`, `Electromagnetic`, `Frame of` / `Reference`,
/// `Density and` / `Volume`). A section's even pages print its name, and the book has more sections than
/// thirty pages, so none of the section names clears the footer's bar; all of them survived into the chunks
/// and fused into the prose at every page seam — `perh` / `Frame of Reference` / `trate`, wedged between the
/// halves of a word split across pages. A head-position repeat is the stronger signal: a line printed
/// identically in two pages' heads is furniture, and the one-page shapes — the section openers' doubled
/// headings, the part listings — are shapes of their own and survive.
pub const HEAD_FURNITURE_PAGES: usize = 2;

/// A fragment has to be at least this long to be located in the prose. Below it, a superscript or a
/// single digit matches somewhere by accident — `2` occurs throughout the book's equations.
pub const MIN_FRAGMENT_CHARS: usize = 8;

/// A line of this many characters or fewer, carrying **nothing of the book's own alphabet**, is a glyph the
/// font has no character for — a decorative mark, the running head, the folio.
///
/// Measured over *A Selection of Poetry by Rumi*: **68** such lines across 33 pages, **34** of them `Ý`
/// (U+00DD) and **34** of them the replacement character, **18** at a page's head and **16** at its foot.
/// The count rule cannot reach them because a page's mark is not another page's mark, and the margin-head
/// rule takes only the leading ones — so this is the third source, and it is positional as well as
/// content-based: the glyph is furniture wherever it sits.
///
/// **The bound is generous, and the letters are not the test.** `La` is two characters and is a word;
/// `Ý` is a *letter* too — U+00DD is in the Latin Extended-A block — so `is_alphanumeric` keeps it and the
/// first version of this rule did nothing at all. What separates the two is that a book's own alphabet is
/// **ASCII**, so `La` has letters and `Ý` has none.
pub const GLYPH_ONLY_CHARS: usize = 4;

/// The lines a page prints as furniture, and the pattern its repeated footer matches.
///
/// Both are supplied by the caller because both are **the book's own**, not the pipeline's: the count
/// comes from the whole book and the pattern from the footer the book prints. `crates/chunk` holds no
/// book's words.
#[derive(Debug, Clone, Default)]
pub struct Furniture {
    /// Lines printed on more than [`FURNITURE_PAGES`] pages.
    pub lines: Vec<String>,
    /// The patterns the book's own repeated lines match — **the footer's ends and the head region** (task
    /// `00312`). **A book prints more than one shape**, and the reference book's two are measured at **166
    /// and 164** of 365 pages — `SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 31` and `30 VOLUME
    /// 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS` — so one pattern left the second shape in the prose.
    /// The head-region patterns are anchored to the whole line and carry the section-name heads and the
    /// mixed-case running head, which print on too few pages to reach the footer's bar. Empty where the book
    /// prints no repeated line.
    pub repeated: Vec<Regex>,
    /// **The column heads the book prints on more than [`HEAD_FURNITURE_PAGES`] pages**, case-folded and
    /// collapsed (task `00336`, leg D).
    ///
    /// The second reader of the repetition question, and the one that reaches a head the text layer prints in
    /// another shape: `regions::titles` asks this set, not [`Furniture::lines`], because the footer's bar is
    /// **30** pages and a section's even pages print the section's name at **5 to 14**.
    pub heads: std::collections::HashSet<String>,
    /// The book's **running head, where it is fused into a body line** (task `00331`, rule 5) — the fourth
    /// source, and the only one that takes part of a line rather than a whole line. A head prints at the top of a
    /// page, so the text layer reads it onto the body's baseline and it arrives at the front or the end of the
    /// page's own opening line: `they simply bounce off one another, only to col- Gas Laws` and `Gas Laws the
    /// pressure of the propellant forces the product`, measured on pages 185 and 186. Empty where the book prints
    /// no repeated head, and then [`kept_lines`] does exactly what it did before.
    pub fused: crate::running_head::RunningHeads,
}

/// A line the text layer read as a glyph and nothing else.
///
/// `Ý` and the replacement character are **the book's own marks printed in a font with no character for
/// them**: 34 of each across 33 pages of *A Selection of Poetry by Rumi*, one at a page's head and one at
/// its foot. A line that is only such characters carries no words, so it carries nothing a chunk can use,
/// and keeping it puts `Ý` in the middle of the reader's prose.
///
/// **A short word is not one.** `La` is two characters and is a word, and so is `Ý` — U+00DD is a letter —
/// so the test is not whether the character is a letter but whether the line has anything in **the book's
/// own alphabet**. `La` does; `Ý` and the replacement character do not.
fn glyph_only(line: &str) -> bool {
    let characters: Vec<char> = line.chars().collect();

    characters.len() <= GLYPH_ONLY_CHARS && !characters.iter().any(|character| character.is_ascii_alphanumeric())
}

/// One page's prose: the margin head and the furniture dropped, the paragraphs broken where the page
/// indents, the hyphens closed.
///
/// `text` is the page's own text and `fragments` the leading characters of its indented lines, from
/// [`extract::PageText::indents`]. A page with no fragments returns one paragraph — the whole page joined
/// — which is the honest reading of a page that marks no paragraph starts.
pub fn page_prose(text: &str, fragments: &[String], furniture: &Furniture, words: &crate::seam::Words) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let kept = kept_lines(&lines, furniture);
    let references: Vec<&str> = kept.iter().map(String::as_str).collect();

    paragraphs(&references, fragments, words)
}

/// The page's lines with the margin head and the furniture gone.
///
/// Public because the chunk route classifies the lines **before** it joins them — `headings::classify`
/// runs on the lines, not on the prose — so the two legs share this one step rather than each repeating
/// it. `assemble.py` did the opposite order, which is why a title wrapping across three lines was
/// reflowed into body text.
pub fn kept_lines(lines: &[&str], furniture: &Furniture) -> Vec<String> {
    // **The whole-line routes go first** (task `00331`, rule 5), so a line they already take is never cut into:
    // the leg's own test page carries the book's footer at index 2, inside the head region, and stripping the
    // running head off it left `1 VOLUME 2: REAL-LIFE PHYSICS` standing where the pattern had taken the line.
    let kept = kept_positions(lines, furniture);
    let references: Vec<&str> = kept
        .iter()
        .map(|&position| furniture.fused.strip_at(lines[position], position).unwrap_or(lines[position]))
        .collect();

    dedupe(&references)
}

/// The page's lines the whole-line routes keep, **by their own position in the page**.
///
/// The positions are kept because the fused running head (task `00331`, rule 5) is read **by position** — it
/// only cuts a line inside the page's head region — and a filter that returns the surviving lines has thrown
/// those positions away. `drop_margin_head` takes a leading *run*, so its length is the offset.
///
/// **Three sources and none reaches another**, which is why all three are here: the count takes a line the
/// book prints identically on more than [`FURNITURE_PAGES`] pages, the pattern takes a line whose **number
/// changes** — this book's footer prints `10`, `30` and `100` on different pages, so no single shape clears the
/// count bar and only a pattern reaches it — and [`glyph_only`] takes a line the text layer read as **a mark
/// and nothing else**, which no count reaches because a page's mark is not another page's mark.
///
/// An **all-caps rule was measured and rejected**: it took **877 of 23 988** lines, **272** of them distinct
/// and not the footer, and the largest class among those is the book's **figure captions** set in small
/// capitals — `A REFRIGERATOR IS A TYPE OF REVERSE HEAT ENGINE`, `ACOUSTICS` — which are content and which the
/// sample keeps.
fn kept_positions(lines: &[&str], furniture: &Furniture) -> Vec<usize> {
    let start = lines.len() - drop_margin_head(lines).len();

    (start..lines.len())
        .filter(|&position| !glyph_only(lines[position]))
        .filter(|&position| !furniture.lines.iter().any(|printed| printed == lines[position]))
        .filter(|&position| !furniture.repeated.iter().any(|pattern| pattern.is_match(lines[position])))
        .collect()
}

/// A line whose words repeat immediately, and the lone marker line above the line that carries them.
///
/// Two sources, both **deduplications** — neither loses a word, which is why neither can be wrong about
/// content: the marker's word survives in the line below it, and the doubled run survives as its first half.
///
/// **The marker, measured over five books** (task `00315`, residue 2): **3** in *Science of Everyday
/// Things*, **2** in *Netter Atlas* (`Distribution` / `Distribution Vertebral Column`, `swallowing` /
/// `swallowing`), **0** in *Sacred Geometry*, *Spinoza* and *Britannica* vol 7. The shape is a section
/// marker printed in mixed case above the run-in title that repeats it in capitals — `Momentum` above
/// `MOMENTUM The faster an object is moving…` — and `drop_margin_head` cannot reach it because it is not at
/// a page's head, and `Furniture::of` cannot because a marker prints on the pages of one section.
///
/// **The doubled head, measured the same way**: `GENERAL CONCEPTS GENERAL CONCEPTS` and `KINEMATICS AND
/// PARTICLE DYNAMICS KINEMATICS AND PARTICLE DYNAMICS` on *Science of Everyday Things*, the part opener's
/// own section list printed twice. **The run has to be two words or more** — `had had` and `that that` are
/// English, and a single-word repetition is not a printing accident.
pub const MARKER_MIN_WORDS: usize = 2;

/// The kept lines with the marker lines gone and the doubled heads collapsed.
fn dedupe(lines: &[&str]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut index = 0;

    while index < lines.len() {
        if !is_marker(lines[index], lines.get(index + 1).copied()) {
            kept.push(collapse_repeats(lines[index]));
        }
        index += 1;
    }

    kept
}

/// A lone word whose duplicate opens the next line is the section marker, and the next line carries it.
///
/// **Public because the marker is not only a page's fact** (task `00315`, residue 2). Measured on *Science of
/// Everyday Things*, `00034` opens with a lone `Momentum` and the line under it is `MOMENTUM The faster an
/// object is moving…` — and the two are **not on one page**: the marker is the carried tail of the previous
/// page and the run-in title is the next entry's opening. `dedupe` runs inside a page's kept lines, so it
/// cannot see the pair, and `prepend` consults this instead.
pub fn is_marker(line: &str, following: Option<&str>) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    let head: Option<&str> = words.first().copied();

    words.len() == 1
        && head.is_some_and(|word| {
            following.is_some_and(|next| {
                next.split_whitespace()
                    .next()
                    .is_some_and(|first| first.eq_ignore_ascii_case(word))
            })
        })
}

/// One word printed twice at a line's head, the second half set in capitals.
///
/// **The second half has to be capitals and the first has to not be**, which is the shape the three measured
/// markers have — `Momentum MOMENTUM`, `Acoustics ACOUSTICS`, `Magnetism MAGNETISM` — and the shape that
/// *A Selection of Poetry by Rumi* does not: `Come, come, whoever you are` is prose, and a rule that read only
/// "the same word twice" ate its first `Come`. The comparison ignores case and takes the letters only, so the
/// punctuation of a margin marker (`Come,`) does not decide it.
fn case_doubling(first: &str, second: &str) -> bool {
    let letters = |word: &str| word.chars().filter(|character| character.is_alphanumeric()).collect::<Vec<char>>();

    let first_letters = letters(first);
    let second_letters = letters(second);

    !first_letters.is_empty()
        && first_letters.len() == second_letters.len()
        && first_letters
            .iter()
            .zip(&second_letters)
            .all(|(left, right)| left.eq_ignore_ascii_case(right))
        && second_letters.iter().all(|character| character.is_uppercase())
        && !first_letters.iter().all(|character| character.is_uppercase())
}

/// Whether a line's first `run` words are the next `run` printed again **in capitals**.
///
/// The same discipline as [`case_doubling`], extended past one word: the letters compare case-insensitively,
/// the second half is capitals and the first is not. Measured over *Science of Everyday Things*, the
/// multi-word shape is the running head fused to the entry's title — `Frame of Reference FRAME OF REFERENCE`
/// (p9) and `Density and Volume DENSITY AND VOLUME` (p20) — and neither is a one-word marker.
fn case_differing_run(words: &[&str], run: usize) -> bool {
    let letters = |word: &str| word.chars().filter(|character| character.is_alphanumeric()).collect::<Vec<char>>();

    let first: Vec<Vec<char>> = words[..run].iter().map(|word| letters(word)).collect();
    let second: Vec<Vec<char>> = words[run..2 * run].iter().map(|word| letters(word)).collect();

    !first.is_empty()
        && first.iter().zip(&second).all(|(left, right)| {
            left.len() == right.len()
                && left.iter().zip(right).all(|(a, b)| a.eq_ignore_ascii_case(b))
        })
        && second.iter().flatten().all(|character| character.is_uppercase())
        && !first.iter().flatten().all(|character| character.is_uppercase())
}

/// Drop a run of words printed twice in a row at a line's head, and keep what follows it.
///
/// **The remainder is kept, and that is the part that matters.** The part opener's line is `GENERAL
/// CONCEPTS GENERAL CONCEPTS FRAME OF REFERENCE KINEMATICS AND DYNAMICS DENSITY AND VOLUME CONSERVATION
/// LAWS` — collapsing the repeat and dropping the rest would leave `GENERAL CONCEPTS` and lose the book's
/// own six section names, so the tail after the second run stays.
///
/// **The repeat is read at the line's head**, where both measured cases are, and not anywhere in the line:
/// a repetition further in is prose (`he had had enough`), and a rule that reached it would eat it.
fn collapse_repeats(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();

    // **A case-differing doubling at the head is the section name printed twice** (task `00315`, residue 2),
    // and the measured case is one line carrying both halves: page 41 of *Science of Everyday Things* prints
    // `Momentum MOMENTUM`, the mixed-case margin marker and the capitals head on the same line, with `CONCEPT`
    // — furniture, dropped by count — under it. The indent fragment is `MOMENTUM`, so `insert_breaks` located
    // it *inside* that line and split the marker from the head it belongs to, which is how the chunk came to
    // open with a lone `Momentum` over `MOMENTUM The faster an object is moving…`.
    //
    // **The capitals half is the one kept**, because it is the half the book sets apart, and **the two halves
    // have to differ in case**: `had had` and `that that` are English and a same-case doubling is prose. The
    // three measured markers are this shape — `Momentum MOMENTUM` (p41), `Acoustics ACOUSTICS` and
    // `Magnetism MAGNETISM` — and no other line in the book matches it.
    if words.len() >= 2 && case_doubling(words[0], words[1]) {
        return words[1..].join(" ");
    }

    // **The doubling runs past one word** (task `00322`), and the measured shape is the running head fused to
    // the entry's title on one baseline: page 9 prints `Frame of Reference FRAME OF REFERENCE` and page 20
    // `Density and Volume DENSITY AND VOLUME`. Neither is a one-word marker, and the exact-equality run test
    // below reads neither because the two halves **differ in case** — which is why both survived as bare
    // paragraphs beside the sub-titles, counted as a paragraph ending on a word.
    //
    // **The capitals half is kept**, for the reason [`case_doubling`] gives: it is the half the book sets
    // apart, and once it stands alone the display test promotes it to the page's own heading.
    for run in (MARKER_MIN_WORDS..=words.len() / 2).rev() {
        if case_differing_run(&words, run) {
            return words[run..].join(" ");
        }
    }

    // **A section marker printed more than once is the same doubling** (task `00315`, residue 3). Measured on
    // *Science of Everyday Things*, `00124` prints `STATICS` three times before `AND EQUILIBRIUM`, and a
    // two-word run test reads `[STATICS, STATICS]` against `[STATICS, AND]` and finds nothing. The run is
    // counted instead, and only over **capitals**, because `had had` and `that that` are English.
    let dropped = leading_mark_count(&words);

    if dropped > 0 {
        return words[dropped..].join(" ");
    }

    for run in (MARKER_MIN_WORDS..=words.len() / 2).rev() {
        if words[..run] == words[run..2 * run] {
            let head = words[..run].join(" ");
            let tail = words[2 * run..].join(" ");

            return if tail.is_empty() { head } else { format!("{head} {tail}") };
        }
    }

    line.to_string()
}

/// **A title carrying the same name twice in two cases carries it once** (task `00339`, round 12).
///
/// Measured over the carried entry: **10** of the **31** canonical chapters open `= FRICTION Friction`,
/// `= TORQUE Torque`, `= PRESSURE Pressure` — the page's running head in capitals fused with the chapter's own
/// name on one baseline, and [`crate::regions::chapter_titles`] promotes that region to a level-1 heading.
///
/// **Both orders are read and the capitals half is kept**, which is [`collapse_repeats`] own choice and not a new
/// one: the book sets the running head apart in capitals. The chunk's own head is the mixed-case name the opener
/// prints, so the two settle as the same heading by **words rather than by case** — `title_shape::same_heading`,
/// which already owns that test — and the duplicate is settled there rather than here.
///
/// **The run starts at one word and not at [`MARKER_MIN_WORDS`], and the measurement is why**: a chapter's name is
/// two words at most in this book, and `MARKER_MIN_WORDS..=words.len() / 2` over `FRICTION Friction` is the empty
/// range `2..=1`, so [`collapse_repeats`] reads a two-word title as nothing at all. A title is a name and not a
/// line of prose, and the floor that keeps a number out of a marker's start test has no work to do here.
#[must_use]
pub fn collapse_title(title: &str) -> String {
    let words: Vec<&str> = title.split_whitespace().collect();

    for run in 1..=(words.len() / 2) {
        if let Some((start, end)) = doubled_run(&words, run) {
            return words[start..end].join(" ");
        }
    }

    title.to_string()
}

/// **Which half of a doubled run is the capitals**, as a slice of the words.
///
/// `None` when the two runs are not the same words, or when both halves are set the same way — `KEY TERMS` and
/// `REAL-LIFE APPLICATIONS` are a name in one case and there is nothing to choose between.
fn doubled_run(words: &[&str], run: usize) -> Option<(usize, usize)> {
    let letters = |word: &str| word.chars().filter(|character| character.is_alphanumeric()).collect::<Vec<char>>();

    let first: Vec<Vec<char>> = words[..run].iter().copied().map(letters).collect();
    let second: Vec<Vec<char>> = words[run..2 * run].iter().copied().map(letters).collect();

    let matches = !first.is_empty()
        && first
            .iter()
            .zip(&second)
            .all(|(left, right)| left.len() == right.len() && left.iter().zip(right).all(|(a, b)| a.eq_ignore_ascii_case(b)));

    if !matches {
        return None;
    }

    let uppercase = |group: &[Vec<char>]| group.iter().flatten().all(|character| character.is_uppercase());

    match (uppercase(&first), uppercase(&second)) {
        (false, true) => Some((run, 2 * run)),
        (true, false) => Some((0, run)),
        _ => None,
    }
}

/// How many of a line's leading **identical capitals** are a marker printed again.
fn leading_mark_count(words: &[&str]) -> usize {
    let mut dropped = 0;

    while dropped + 1 < words.len() && words[dropped] == words[dropped + 1] && is_capitals(words[dropped]) {
        dropped += 1;
    }

    dropped
}

fn is_capitals(word: &str) -> bool {
    word.chars().any(char::is_alphabetic) && word.chars().all(|c| !c.is_alphabetic() || c.is_uppercase())
}

// The three readings of a page's columns — the geometry, the columns by text, and the one line the text layer
// fused out of two — moved to [`crate::columns`] (task `00384`), which is the one concern they share and this file
// had grown past. They are named here so a reading of this file still finds them.

///
/// `words` is the book's own vocabulary, [`crate::seam::Words`] — the reference that decides a split **inside
/// a page**, where the page's geometry cannot.
/// Join kept lines and break them where the page indents, closing the hyphens in each part.
///
/// `words` is the book's own vocabulary, [`crate::seam::Words`] — the reference that decides a split **inside
/// a page**, where the page's geometry cannot.
pub fn paragraphs(lines: &[&str], fragments: &[String], words: &crate::seam::Words) -> Vec<String> {
    paragraphs_split(lines, fragments, words, &[])
}

/// [`paragraphs`] with block breaks at given line indices (task `00319`) — the column
/// crossings [`column_breaks`] finds: each column is joined on its own, so a label
/// column never fuses into its neighbour's prose.
pub fn paragraphs_split(
    lines: &[&str],
    fragments: &[String],
    words: &crate::seam::Words,
    breaks: &[usize],
) -> Vec<String> {
    let mut bounds: Vec<usize> = breaks
        .iter()
        .copied()
        .filter(|bound| *bound > 0 && *bound < lines.len())
        .collect();
    bounds.sort_unstable();
    bounds.dedup();
    let mut out = Vec::new();
    let mut start = 0;
    for end in bounds.into_iter().chain(std::iter::once(lines.len())) {
        out.extend(paragraphs_one(&lines[start..end], fragments, words));
        start = end;
    }

    join_across_breaks(out, fragments)
}

/// **A break inside the page carries no test, and the sentence runs on** (task `00387`).
///
/// [`paragraphs_split`] takes the page's column and edge crossings as **segment bounds**, and every segment's
/// paragraphs are pushed into one list — so each crossing lands in the book as a paragraph break, and nothing
/// asks whether the sentence above it ended. [`breaks_in`] below does ask, for the breaks a layout fragment
/// locates; the crossings never reach it.
///
/// **Measured over the four assembled books: 1 093** paragraph breaks with no mark above and a lower-case word
/// below — **609** on *Science of Everyday Things*, **455** on the encyclopedia, **24** on *Who Really Rules the
/// World* and **5** on Rumi. The reader's own example, one chapter of the physics book:
/// `…beside the elephant's slowly flapping ear, felt of the ear itself and` over `determined that the elephant
/// was a sort of living fan.` — one sentence on the page, printed as two paragraphs.
///
/// **The page seam already asks the same question**, at a page boundary, through [`crate::seam::continues`]
/// (`crates/chunk/src/chunk.rs`). This is that question asked inside a page, and it carries the gates that go
/// with it: a heading, an item, a figure and emphasis are not a continuation, and a block ending on a full stop
/// is a thought ended. `continuation` is **false** here because a crossing is not the page saying a paragraph
/// starts — so the character tests hold, which is the reading the page seam uses where the page cannot speak.
///
/// **It also runs over the whole page, and not only over one segment** (task `00387`, measured 2026-12-24). A page
/// whose columns are read down is cut **segment by segment**, so the hand-over from one column's last paragraph to
/// the next column's first never met this test — and that hand-over is where the sentence runs on. Measured on the
/// encyclopedia's first hundred pages after the re-cut: **410** breaks over six chapters, and replicating this
/// predicate over them, **248** of **307** countable pairs satisfy it. So the join is called once on the page's
/// whole list at [`crate::chunk`]'s write site, and the per-segment call stays for the segments' own crossings.
/// **Whether a block carries the page's own mark**, so it is not prose to be joined into (task `00387`).
///
/// The four marks are [`crate::restore::BLOCK_MARKS`] — a heading, an anchor, an item and a figure — and the cut
/// adds the line block's `|`. [`crate::seam::continues`] refuses a **following** block that carries one; this is
/// the same question asked of the block **above** the join, which is the side that took the marks into prose:
/// measured on the re-cut, `== WHY THEY ARE OBSESSED WITH BLOODLINE AND RITUAL` was carried into `by David Icke AN
/// OTHERDIMENSIONAL VIEW` and `=== theories` into the paragraph below it, because a heading above a join is not
/// refused by any test the join had.
#[must_use]
pub fn carries_a_mark(line: &str) -> bool {
    let trimmed = line.trim_start();

    trimmed.starts_with(['=', '#', '|', '*', '!']) || trimmed.starts_with("[[") || trimmed.starts_with("Picture (")
}

/// **Whether a block is a figure's furniture** — the picture's own mark, or the caption written over it.
///
/// One question, asked by both legs that meet a picture: the page seam, which aims at the page's prose and not at
/// the furniture the picture sits in, and [`join_across_breaks`], which carries the prose across it. The book prints
/// the picture **inside** the sentence, so the furniture is not a paragraph boundary in either direction.
#[must_use]
pub fn is_furniture(block: &str) -> bool {
    crate::syntax::is_figure_furniture(block) || crate::captions::is_caption_paragraph(block)
}

/// **A figure and its caption are furniture, and furniture is not a paragraph boundary** (the reader, 2026-12-24,
/// on the finished edition: *"the seat. in 8.2.2 starts a paragraph in adoc"*).
///
/// Page 51 prints *"When you are riding in a car and the car accelerates, your body tends to move backward
/// against"* with the picture and its caption under it, and page 52 opens *"the seat. Likewise, if the car stops
/// suddenly…"* — one sentence printed across the page with the picture inside it. The join stopped at the caption,
/// because a caption is not prose and the paragraph below it opened a new one, so the sentence's tail arrived as a
/// paragraph of its own and the reader saw it.
///
/// **The furniture is carried across instead**: it stands on its own line, and the prose on either side of it is
/// one paragraph. Measured over the carried book, **138** of the **364** page breaks carry the page's last prose
/// line with no full stop while the next page opens lower-case, and page 51 is one of them.
///
/// **The reader's second report the same day** — *"9.3 weird beginning"* — is page 57, where the text layer prints
/// *"…one in which coefficients are so low as to be neg"* with the caption glued onto it and no space between, so
/// the caption's first half is inside the prose line and the sentence's tail is on the next page.
#[must_use]
pub fn join_across_breaks(paragraphs: Vec<String>, fragments: &[String]) -> Vec<String> {
    if paragraphs.len() < 2 {
        return paragraphs;
    }

    let mut out: Vec<String> = Vec::with_capacity(paragraphs.len());
    // **The furniture waiting to stand on its own line**, position for position.
    let mut held: Vec<String> = Vec::new();
    // **The last paragraph the join may run into.** A figure or a caption is passed over, not taken as the head,
    // so the prose above a picture and the prose below it meet.
    let mut carried: Option<usize> = None;

    for paragraph in paragraphs {
        // **A block carrying the page's own mark is a boundary**, and nothing joins across one (task `00387`).
        // **A figure's credit is a boundary as well**, on the reader's ruling of 2026-12-24: the page's indents let
        // the sentence run on, and the credit stands under the picture and is not the sentence's tail. Measured:
        // **10** of the **34** joins the page's indents made were a credit glued onto a prose line.
        if carries_a_mark(&paragraph) || crate::captions::is_a_credit_block(&paragraph) {
            out.append(&mut held);
            out.push(paragraph);
            carried = None;
            continue;
        }

        if is_furniture(&paragraph) {
            held.push(paragraph);
            continue;
        }

        // **The page decides inside the page as well as across it** (the reader, 2026-12-24: *"Let the page decide,
        // inside the page too"*), and the measurement is the reader's own 14.3: page prints *"…today—including the
        // fearsome"* over *"B-2 “Stealth” bomber—do not have tails."* — one sentence, printed as two paragraphs, and
        // the capital `B` alone held them apart. The page's indents answer whether the block below opens a paragraph,
        // so the character test gives way to the page wherever the page has something to say.
        // **An empty set of indents is the page saying nothing, and not the page saying a paragraph continues** —
        // measured: taken as a continuation, the two columns of a two-column page joined into one block, against the
        // geometry that holds them apart.
        // **`None` is the page saying nothing**, and the measurement is the encyclopedia's page 95 — no indents on the
        // page, so the sentence at `…by The Sea Lions (1849)` was read as a paragraph start and split (task `00410`,
        // step 5). The page's answer is three-state here and not a bool, because "the page marked a paragraph" and
        // "the page carries nothing to say" are different facts and the mark stands on the second.
        let continuation = (!fragments.is_empty()).then(|| !crate::seam::paragraph_start(paragraph.lines().next().unwrap_or(""), fragments));

        let joins = carried
            .map(|index| {
                {
                    let marked = carries_a_mark(&out[index]);
                    let carries = crate::seam::continues(&out[index], &paragraph, continuation);

                    if std::env::var("CRUNCHER_SEAM_DEBUG").is_ok() {
                        eprintln!(
                            "prose marked={} carries={} continuation={:?} above=…{} below={}…",
                            marked,
                            carries,
                            continuation,
                            &out[index][out[index].len().saturating_sub(30)..],
                            &paragraph[..paragraph.len().min(30)]
                        );
                    }

                    !marked && carries
                }
            })
            .unwrap_or(false);

        if joins {
            let index = carried.expect("a carried paragraph was just read");
            out[index] = format!("{} {}", out[index].trim_end(), paragraph.trim_start());
            // **The picture stands after the sentence it was printed inside**, so the words stay in the order the
            // page prints them and the figure keeps its own line.
            out.append(&mut held);
        } else {
            out.append(&mut held);
            carried = Some(out.len());
            out.push(paragraph);
        }
    }

    out.append(&mut held);

    out
}

fn paragraphs_one(lines: &[&str], fragments: &[String], words: &crate::seam::Words) -> Vec<String> {
    join_lines(lines, words)
        .into_iter()
        .flat_map(|stretch| {
            paragraphs_in(&insert_breaks(&stretch, &breaks_in(&stretch, fragments)))
                .into_iter()
                .map(|paragraph| collapse_section_list(&paragraph))
                // **Where no layout fragment located, the stretch stays one paragraph** (task `00339`, round 8).
                // This leg used to run `sentences::break_long` over it, because the page's breaks were lost and the
                // largest paragraph measured on the reference book was **16 712 characters carrying 107
                // sentences**. The reader took the rule out, 2026-12-18: *"why do we break paragraphs that the
                // original author did not intend to break?"* — and the answer is that the paragraph was long
                // because **the fragment did not locate a break**, not because the book wrote an essay. The missing
                // break is a measurement of the layout leg (`crates/chunk/src/regions.rs`), and the fix belongs
                // there rather than in a cut taken downstream of it.
                .collect::<Vec<String>>()
        })
        .collect()
}

/// **A section list is collapsed on the paragraph, not on the line** (task `00315`, residue 3).
///
/// `dedupe` runs on a page's kept lines, before `join_lines` puts them back together, so a doubling that
/// straddles two lines is never seen as one — measured on *Science of Everyday Things*, where `00033` prints
/// `KINEMATICS AND PARTICLE DYNAMICS` twice and `00124` prints `STATICS` three times, and both survived into
/// the chunk whole. The paragraph is where the two halves meet, and a paragraph that is **only spaced
/// capitals with no sentence terminator** is a section list rather than prose, so the collapse is safe on it.
fn collapse_section_list(paragraph: &str) -> String {
    if is_section_list(paragraph) {
        collapse_repeats(paragraph)
    } else {
        paragraph.to_string()
    }
}

/// Whether a block is a **section list**: two words or more, every word in capitals, no sentence terminator.
fn is_section_list(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();

    words.len() >= 2
        && !text.contains(['.', '!', '?'])
        && words
            .iter()
            .all(|word| word.chars().any(char::is_alphabetic) && word.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()))
}

/// Join a page's kept lines, **concatenating the pairs the text layer split**.
///
/// The same arithmetic as the page seam, inside one page (task `00315`, residue 1), and two signals decide it
/// — measured on *Science of Everyday Things*, whose wedges went **115 → 20** on the first of them alone.
///
/// **A reference carries its own mark.** `…glos` / `sary/ff/frameref.html`, `…meas` / `ure.ht` / `ml` and
/// `…densi` / `ty/density_coke.html` are URLs the text layer broke across lines, and a URL carries no spaces,
/// so a break inside one is the text layer's and not the book's: **a token carrying a `/` or a `.` is part of
/// a reference**.
///
/// **An ordinary split is decided by the book's own words.** `…beautifully illus` / `trate the ways…` has no
/// mark to read, and the shape cannot carry it either — inside a justified paragraph **every** line pair has
/// the previous line ending on a letter and the next opening lowercase, so a rule reading that shape fuses
/// `speeds` onto `approaching`, which is the failure the first version of this function produced. The page's
/// indent signal does not separate them either: in the measured fixture the only fragment is
/// `ELECTRIC CHARGE.`, so `approaching` is not a paragraph start and the two readings come out the same. What
/// is left is the book: `illustrate` is a word it prints, and `speedsapproaching` is not.
fn join_lines(lines: &[&str], words: &crate::seam::Words) -> Vec<String> {
    // **A caption is not prose** (task `00315`, [`crate::captions`]). The book prints it under its figure,
    // at its own vertical position, and Pdfium returns it among the body lines — so joining it into the
    // paragraph put the caption's own full stop inside a sentence and left that sentence's tail dangling at
    // the foot of the chunk. Measured over the archive entry: **104 of 357** chunks carry one. The marks come
    // from the run, because a caption wraps and only the run carries the full stop.
    let marked = crate::captions::marks(lines);

    // **The page's own lines are the reading** (task `00410`, step 5, [`crate::halves`]): the seam's case and length
    // bounds were character tests, and the fact that replaces them is whether one line of this page carries both
    // halves. `lines` are the page's kept lines, so the page is at hand and no thread carries it.
    let halves = crate::halves::Halves::of(lines);

    let mut stretches: Vec<String> = Vec::new();
    let mut prose = String::new();
    let mut caption: Option<String> = None;
    let mut previous: Option<&str> = None;

    for (index, line) in lines.iter().enumerate() {
        if marked[index] {
            close(&mut prose, &mut stretches);
            caption = Some(match caption {
                Some(open) => format!("{open} {line}"),
                None => line.to_string(),
            });
            previous = Some(line);
            continue;
        }

        close_caption(&mut caption, &mut stretches);

        match previous {
            // **A line ending inside a reference is joined with no space** (task `00321`). The book's
            // bibliography wraps its URLs across lines, and the break is the typesetter's: page 154 prints
            // `<http://www.steelmill.` and resumes `com/DICTIONARY/Diction-ary.htm>`. Measured over the
            // archive's 357 chunks, **24** carry such a line — and `split_word` refuses every one of them,
            // because the next line opens on `~`, `com` or a digit and not on a lowercase letter.
            Some(last) if ends_inside_a_reference(last) => prose.push_str(line),
            // **The split straddles the break with a case change** (task `00405`). Page 309 prints
            // `120 dB: a rock band, for instance, can generate` as **one line** and the edition carried
            // `…much louder than 120 d` over `B: a rock band…`, so the arm below took a space and left the word
            // cut in half. [`seam::split_word`] refuses the pair on the capital and on the one-character tail;
            // the book's own printing of `dB` is the fact that decides it, and the join takes no space out.
            Some(last) if crate::seam::completes_a_split_word(last, line, words, &halves) => prose.push_str(line),
            // `split_word` is the shape test — the previous line ran out mid-word and this one opens
            // lowercase with a fragment rather than a whole word — and either signal below decides it.
            Some(last) if crate::seam::split_word(last, line, true, words).is_some() && joins(words, last, line) => {
                // `prose` already ends with the previous line, so appending with no space is the join.
                prose.push_str(line);
            }
            Some(_) => {
                prose.push(' ');
                prose.push_str(line);
            }
            None => prose.push_str(line),
        }

        previous = Some(line);
    }

    close(&mut prose, &mut stretches);
    close_caption(&mut caption, &mut stretches);

    // **An address carries no whitespace** (task `00339`, the reader, 2026-12-18: *"In where to learn more
    // chapter 002 asciidoc one of the links was not detected properly as hyper link so I guess this might be a
    // defect."*). The page breaks the address across its own lines and the typesetter's space lands inside it:
    // page 11 prints `<http://id.mind.net/~zona/mstm/physics/mechan-` and resumes
    // `ics/framesOfReference /inertialFrame.html>`, so the join closed the bracket and kept the space. Measured
    // over the carried copy: **155** angle-bracket spans, **all** of them addresses — **153** opening `http` and
    // **2** `www.Gravity.org` — and **13** carrying a space.
    stretches.into_iter().map(|stretch| closed_reference(&stretch)).collect()
}

/// **Every angle-bracketed address with its whitespace taken out** (task `00339`).
///
/// **A bracket that never closes is not an address**, so the page's own spacing stands and a stray `<` in the
/// body does not swallow the rest of the paragraph. [`ends_inside_a_reference`] is the same fact read at the
/// join: an open bracket means the line continues, and an unclosed one means the page printed a mark.
#[must_use]
pub fn closed_reference(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);

        let after = &rest[open + 1..];
        let Some(close) = after.find('>') else {
            out.push('<');
            rest = after;
            continue;
        };

        out.push('<');
        out.extend(after[..close].chars().filter(|character| !character.is_whitespace()));
        out.push('>');
        rest = &after[close + 1..];
    }

    out.push_str(rest);
    out
}

/// Append the open prose block, if there is one.
fn close(prose: &mut String, stretches: &mut Vec<String>) {
    if !prose.trim().is_empty() {
        stretches.push(std::mem::take(prose));
    }
}

/// Append the open caption block, if there is one.
fn close_caption(caption: &mut Option<String>, stretches: &mut Vec<String>) {
    if let Some(open) = caption.take() {
        stretches.push(open);
    }
}

/// Whether the two lines are one word: a **reference** carries its own mark, and an ordinary split is the
/// book's own fact.
pub fn joins(words: &crate::seam::Words, last: &str, next: &str) -> bool {
    continues_a_reference(next) || words.prints_join(last, next)
}

/// Whether `text` ends **inside** a reference — an angle bracket left open.
///
/// The book's bibliography wraps a URL across lines and the break is the typesetter's, so the two halves
/// are one token: `<http://www.steelmill.` + `com/DICTIONARY/Diction-ary.htm>` is one address, and joining
/// them with a space would give the reader two broken ones. Measured over the archive's 357 chunks, **24**
/// carry a line ending this way.
fn ends_inside_a_reference(text: &str) -> bool {
    let opened = text.rfind('<');
    let closed = text.rfind('>');

    opened.is_some() && closed.is_none_or(|position| position < opened.expect("the opening was found"))
}

/// Whether the next line opens a **reference token** — one carrying a `/`, or a `.` **inside** it.
///
/// **A sentence full stop is not a reference mark** (task `00320`, measured). The test read any `.` in the
/// head, so every line whose first token ended on a full stop counted as a reference and `join_lines` fused
/// it into the line above with no space — which is where two of the fused tokens came from, read off the
/// page's own lines:
///
/// - `"be measured by separating them into regular"` + `"shapes. Calculus may be employed with more"` →
///   `regularshapes`;
/// - `"pounds per cubic foot, and a density of 1,030"` + `"kilograms-per-cubic-meter."` →
///   `1,030kilograms-per-cubic-meter`.
///
/// A reference's mark is internal — `www.exa` + `mple.com`, `1.013`, `e.g.` — and `split_word` already
/// refuses a pair whose second half opens on a capital, so `Fig. 3` and `1.013` never reach this test.
pub(crate) fn continues_a_reference(next: &str) -> bool {
    let head = next.split_whitespace().next().unwrap_or("");

    head.contains('/') || (head.contains('.') && !head.ends_with('.'))
}

/// Drop the page's leading short lines, stopping at the first line that is not.
///
/// A line carrying a **run-in title** is never dropped however short it is — `Laws` is six characters and
/// is the second half of a title — so [`super::headings::run_in`] is consulted here.
///
/// **A line carrying more than one word is not a running head**, and the measurement is why. The walk
/// stopped at the first long line, so a page whose opening line is a **short continuation of the previous
/// page's cut** lost it: `isolated system.` is 16 characters, under [`MARGIN_HEAD_CHARS`], and the page's
/// opening line was the remainder of `Charge is conserved in an`.
///
/// **The word count and not the sentence, and the reason is four failures.** `closes_on_a_sentence` keeps a
/// bare word — `Conservation`, `Laws`, `One`, `Two` — because a word has no unfinished sentence, and those
/// four are the book's own margin heads: they print 7 and 6 times over the reference book and are
/// indistinguishable from ordinary short lines by frequency, which is why position takes them. A running
/// head is one word or a run-in; **two words of prose is body text** however short it is.
fn drop_margin_head<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let mut kept = lines;

    while let Some(first) = kept.first() {
        if !is_head(first) {
            break;
        }
        kept = &kept[1..];
    }

    kept.to_vec()
}

/// Whether a leading line is the page's **head** and not its body (task `00321`).
///
/// **The head is the leading run of lines that carry no sentence**, and the measurement is why the word
/// count alone was wrong. A section's name prints at the head of every page of the section, one word to a
/// line — page 159 prints `Mechanical` / `Advantage` / `and Simple` / `Machines` — and the walk stopped at
/// the first line with **two** words, so `Machines` survived as a bare line and was fused into the prose
/// beside it: `(the bucket containing the firefight` / `Machines er, for example)`. Measured over the
/// archive's 357 chunks, **16** carry such a line and **9** distinct words do it.
///
/// **The bound is four words, and the two readings that fix it.** A display line runs to four (`GENERAL
/// CONCEPTS GENERAL CONCEPTS`, the part opener's own head), and the body's shortest line is longer — page
/// 32 resumes `cific gravities of gases are usually determined in`, eight words, and page 31 opens its
/// shortest body line at eight as well. So the bound sits between the two and takes neither.
///
/// **A line carrying a sentence is body text however short it is** — `isolated system.` is the carried
/// remainder of `Charge is conserved in an`, and the full stop is what says so. That is the case the
/// character bound lost, and the punctuation is the signal it did not have.
fn is_head(line: &str) -> bool {
    // A run-in title is the author's heading, not furniture, so it stops the walk and is kept.
    if super::headings::run_in().is_match(line) {
        return false;
    }

    // **A figure's citation is content and not furniture** (task `00321`, the failing test). `Table 2.12`
    // is two words with no terminal mark, so the display test took it — and the caption under it lost its
    // number. The marker is the same pattern `shape.rs:81` reads.
    if figure_reference().is_match(line) {
        return false;
    }

    if line.ends_with(['.', '?', '!', ',']) {
        return false;
    }

    line.split_whitespace().count() <= HEAD_DISPLAY_WORDS
}

/// A line opening on a figure's citation — the same pattern `shape.rs` reads.
fn figure_reference() -> &'static Regex {
    static REFERENCE: OnceLock<Regex> = OnceLock::new();
    REFERENCE.get_or_init(|| {
        Regex::new(r"(?im)^\s*(?:figure|fig\.?|plate|table|chart|diagram|photo|exhibit)\s+[0-9IVX]+\b")
            .expect("the pattern is valid")
    })
}

/// **Whether the text before a break closes a sentence**, and a closing quote or bracket sits outside the mark.
///
/// A comma and a semicolon do not close one: `…the scientific principle or` / `theory around which the entry…` is one
/// sentence run through the page. **A colon does**, and the measurement is a line on the same page — `TO OUR NEW
/// VISITORS An Introduction from David Icke:` over the introduction below it. Without the colon the title fused into
/// the paragraph; with it the two stay apart and the counts do not move (**222** and **2 051** rows either way).
fn closes_a_sentence(before: &str) -> bool {
    // **A closing quote or bracket sits outside the mark** — `…the judgment is made."` closes the sentence the
    // quote carries, and reading the last character alone would take the quote for the end.
    let core = before.trim_end().trim_end_matches(['"', '\u{2019}', '\u{201D}', ')', ']']);

    matches!(core.chars().next_back(), Some('.' | '!' | '?' | ':')) || core.ends_with('…')
}

/// **Whether a line opens in capitals**, which is the page setting a section name or a display line rather than
/// running the paragraph on.
///
/// **It is the second half of the break rule, and the measurement is why the indent is not** (task `00367`). The
/// reader chose *"only a sentence mark, or a real indent"*, and the two cases the rule has to separate are **both**
/// indented fragments, so the indent cannot tell them apart: `…becomes greater` over `ELECTRIC CHARGE. The
/// conservation of both` is two paragraphs on the page and `…presenter from` over `England who has spent the last
/// ten years…` is one sentence, and both fragments locate. What separates them is the type — a run of capitals is
/// the page's own section name, and a capitalised word is ordinary prose.
fn opens_in_capitals(after: &str) -> bool {
    let first = after.split_whitespace().next().unwrap_or("");

    first.chars().any(char::is_alphabetic) && first.chars().all(|character| !character.is_alphabetic() || character.is_uppercase())
}

/// The offsets in `prose` where the page indents — the fragments that **locate**, sorted and deduplicated.
fn breaks_in(prose: &str, fragments: &[String]) -> Vec<usize> {
    let mut offsets: Vec<usize> = fragments
        .iter()
        .map(|fragment| fragment.trim())
        .filter(|fragment| fragment.chars().count() >= MIN_FRAGMENT_CHARS)
        .filter_map(|fragment| prose.find(fragment))
        // **A break has to fall at a word boundary** (task `00315`, residue 1). Locating a fragment is a
        // substring search, so a fragment that continues a split word is found *inside* the word it completes —
        // `ples of Modern Physics` locates inside `Principles of Modern Physics` — and a break there cuts the
        // word in two. The character before the offset is the test: whitespace means the fragment opens a word,
        // and a letter means it is the tail of one.
        .filter(|offset| {
            *offset == 0 || prose[..*offset].chars().next_back().is_some_and(char::is_whitespace)
        })
        // **A paragraph opens where a sentence closes, and not where a capital begins** (task `00367`, the
        // reader, 2026-12-21: *"Only a sentence mark, or a real indent"*). What the old test let through is the
        // case the reader's own book prints: `…I am a former journalist and television presenter from` over
        // `England who has spent the last ten years…` is **one sentence on one page**, and the break was kept
        // because the continuation happens to open on a capital. The rule that protects a sentence from being cut
        // was cutting it there, and the class it lands in is `paragraph-ends-on-a-word` — **123** on *Science of
        // Everyday Things* and **49** on *Who Really Rules the World*.
        //
        // **The old test and the case it missed** (task `00315`, residue 1): a break was dropped only where the
        // text before it ended on a letter *and* the text after it opened lowercase, so `…the scientific
        // principle or` / `theory around which…` was caught and `…presenter from` / `England who…` was not. The
        // mark is the fact the page prints — a paragraph ends on a full stop — so the test reads the mark and not
        // the case of the next letter.
        .filter(|offset| *offset == 0 || closes_a_sentence(&prose[..*offset]) || opens_in_capitals(&prose[*offset..]))
        .collect();

    offsets.sort_unstable();
    offsets.dedup();
    offsets
}

/// Insert a break at each offset, **back to front**, so an earlier offset does not move a later one.
///
/// The offsets are **byte** offsets, taken from `str::find` on the same string, so the slices land on
/// character boundaries — which matters on this book, whose body carries `ω` and `–` and whose byte and
/// character counts differ.
fn insert_breaks(prose: &str, offsets: &[usize]) -> String {
    offsets.iter().rev().fold(prose.to_string(), |current, offset| {
        let end = (*offset).min(current.len());

        format!("{}{}{}", &current[..end], "\n\n", &current[end..])
    })
}

/// Split on the breaks, closing the hyphens in each part.
fn paragraphs_in(broken: &str) -> Vec<String> {
    broken
        .split("\n\n")
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(close_hyphens)
        .collect()
}

/// `conser- vation` is one word broken across a line, and the book hyphenates with **U+00AD**.
///
/// Both are closed: the soft hyphen is removed outright — the ASCII rule alone left it as a space — and
/// an ASCII break between two word characters is joined.
pub fn close_hyphens(text: &str) -> String {
    let without_soft_hyphens: String = text.chars().filter(|character| *character != '\u{ad}').collect();
    let pattern = Regex::new(r"(\w)-\s+(\w)").expect("a valid pattern");

    pattern.replace_all(&without_soft_hyphens, "$1$2").into_owned()
}

/// The furniture a whole book prints, counted over its pages.
///
/// `Furniture::of` is here rather than in the caller because the count is the measurement the bar rests
/// on: a line printed on more than [`FURNITURE_PAGES`] pages, counted **per page** so a page that prints
/// the same line twice counts once.
impl Furniture {
    /// The furniture a whole book prints, **every half derived from the book's own pages**.
    ///
    /// The counted lines and the patterns are sources and none reaches another, which is why the book's
    /// footer survived the route and the sample dropped it. The footer prints a **different number on every
    /// page** — `10 VOLUME 2: …`, `100 VOLUME 2: …`, `30 VOLUME 2: …` — so no single shape clears the count
    /// bar, and a caller passing `None` for the pattern leaves nothing to catch it. The reference
    /// (`/tmp/cruncher-chunkwork/scripts/assemble.py:21`) carries the book's own words as a literal
    /// pattern; this derives the same shape from the pages instead of naming the book here.
    ///
    /// **The patterns come from two readers** (task `00312`): [`footer_patterns`] over the page's ends at the
    /// footer's bar, and [`head_patterns`] over the page's **head region** at a bar of two — the section-name
    /// heads and the mixed-case running head print on too few pages to reach thirty, and both fused into the
    /// prose at every page seam.
    ///
    /// **`heads` is the second reader of the same question** (task `00336`, leg D): the column heads the layout
    /// model reads as `doc_title`, per page. [`head_patterns`] reads the page's **text**, so a head the model
    /// labels but the text layer prints in another shape is not in the set — measured over pages 2–97, the
    /// book's **73** patterns reach **3** of the **19** column heads and page 9's `FRAME OF REFERENCE` reads
    /// **false**. Counting the model's own labels answers the question with the reading that made it.
    pub fn from_book(pages: &[&str], heads: &[Vec<String>]) -> Furniture {
        let counted = Furniture::of(pages, Vec::new());

        Furniture {
            lines: counted.lines,
            repeated: footer_patterns(pages).into_iter().chain(head_patterns(pages)).collect(),
            heads: repeated_heads(heads),
            fused: crate::running_head::RunningHeads::from_book(pages),
        }
    }

    /// The furniture with the lines a page's own reading labels sub-titles taken out of it (task `00322`).
    ///
    /// **A sub-title is not furniture however many pages print it**, and the two routes disagree on exactly
    /// that line. Page 9 of *Science of Everyday Things* prints `CONCEPT` and `HOW IT WORKS` across the book,
    /// so both clear the count bar, while the model reads both as `paragraph_title` at **0.965** and
    /// **0.960** — inside the page's own column, at the body's edge and not at its margin. The count route
    /// took them, the chunk lost two headings with them, and with `CONCEPT` gone the line under the running
    /// head became index 1 and took the page's first sentence into the heading as the title's completion:
    /// `## Frame of Reference FRAME OF REFERENCE Among the many specific concepts the student of`.
    ///
    /// **Both halves are filtered**, because either can carry the line: the counted lines are the identical
    /// printings and [`head_patterns`] is the shape at a bar of two.
    pub fn without_titles(&self, titled: &[String]) -> Furniture {
        let is_title = |line: &str| titled.iter().any(|title| title.as_str() == line);
        let is_titled = |pattern: &Regex| titled.iter().any(|title| pattern.is_match(title));

        Furniture {
            lines: self.lines.iter().filter(|line| !is_title(line)).cloned().collect(),
            repeated: self.repeated.iter().filter(|pattern| !is_titled(pattern)).cloned().collect(),
            // **A head the page's own reading labels is not furniture however many pages print it** — the same
            // rule `lines` and `repeated` carry, over the model's own reading of the head.
            heads: self
                .heads
                .iter()
                .filter(|head| !titled.iter().any(|title| title.to_lowercase() == **head))
                .cloned()
                .collect(),
            fused: self.fused.without(titled),
        }
    }

    /// Build the furniture from every page's text, and the repeated-footer pattern from `repeated`.
    pub fn of(pages: &[&str], repeated: Vec<Regex>) -> Furniture {
        let bar = FURNITURE_PAGES;

        let mut printed_on: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for page in pages {
            let shapes: std::collections::HashSet<&str> = page.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
            for shape in shapes {
                *printed_on.entry(shape).or_default() += 1;
            }
        }

        let mut lines: Vec<String> = printed_on
            .into_iter()
            .filter(|(_, count)| *count > bar.max(1))
            .map(|(line, _)| line.to_string())
            .collect();
        lines.sort();

        Furniture {
            lines,
            repeated,
            // `of` is given the patterns by the caller and reads no book, so it reads no column head either.
            heads: std::collections::HashSet::new(),
            // **`of` is given the patterns by the caller and reads no book**, so it reads no running head either;
            // the caller that has the book's pages goes through `from_book` (`crates/chunk/src/chunk.rs:132`).
            fused: crate::running_head::RunningHeads::default(),
        }
    }
}

/// The pattern a whole book's repeated **head and foot** match, with the folio standing for itself.
///
/// The foot is the footer and the head is the running head, and a book prints its furniture at both ends —
/// which is exactly the case the count cannot reach, because the folio changes on every page. Both ends are
/// read, each shape counted **once per page**, so a page whose head and foot share a shape counts once.
///
/// **The folio is a digit run or a roman token** (task `00312`), and the measurement is why: the front
/// matter of *Science of Everyday Things* is numbered in romans on the same footer — p4's head `…iii`, p5's
/// `…v`, p6's foot `vi VOLUME 2: …`, p7's `…vii` — and the digit-only collapse left every one of them a
/// shape of its own, printed on one page each, under the bar of thirty, so all four survived into the
/// chunks. Collapsing romans to the same sentinel as the digits puts them in the body's shapes — **169** and
/// **165** pages against the bar — and the pattern's folio position accepts either.
/// **The column heads printed on more than [`HEAD_FURNITURE_PAGES`] pages**, case-folded (task `00336`, leg D).
///
/// **Once per page**, as the footer and the head counts are — a page whose model reads the same head twice
/// counts once, which is the read `Furniture::of` already makes. Case-folded because the book prints a section's
/// name two ways, `Frame of Reference` on its opener and `FRAME OF REFERENCE` in the running head, and a
/// case-sensitive comparison moved **nothing at all** when it was tried first.
fn repeated_heads(heads: &[Vec<String>]) -> std::collections::HashSet<String> {
    let mut printed_on: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    for page in heads {
        let distinct: std::collections::HashSet<String> = page
            .iter()
            .map(|title| title.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase())
            .filter(|title| !title.is_empty())
            .collect();
        for title in distinct {
            *printed_on.entry(title).or_default() += 1;
        }
    }

    printed_on
        .into_iter()
        .filter(|(_, count)| *count >= HEAD_FURNITURE_PAGES)
        .map(|(title, _)| title)
        .collect()
}

fn footer_patterns(pages: &[&str]) -> Vec<Regex> {
    let bar = FURNITURE_PAGES;

    let mut printed_on: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for page in pages {
        let lines: Vec<&str> = page.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let (Some(head), Some(last)) = (lines.first().copied(), lines.last().copied()) else {
            continue;
        };

        // **Once per page**, so a page whose head and foot are the same shape counts once — the same
        // per-page read `Furniture::of` makes.
        for shape in [shapes_to(head), shapes_to(last)].into_iter().collect::<std::collections::HashSet<_>>() {
            *printed_on.entry(shape).or_default() += 1;
        }
    }

    printed_on
        .into_iter()
        .filter(|(_, count)| *count > bar.max(1))
        .filter_map(|(shape, _)| Regex::new(&pattern_of(&shape)).ok())
        .collect()
}

/// A line with its **folio** collapsed to one sentinel, so lines differing only in their folio share a
/// shape.
///
/// Two folios, and both are measured: a **digit run** collapses character by character (`10`, `30` and
/// `100` share a shape, and `VOLUME 2:` keeps its colon), and a **roman token** collapses as a whole word —
/// `iii`, `v`, `vi` and `vii` share a shape with the digits — because the front matter is numbered in
/// romans on the same footer. A token is collapsed only when **every** character of it is a roman letter,
/// so `VOLUME` keeps its `V` and `live` keeps its `e`: the book's own literals stay literal.
fn shapes_to(line: &str) -> String {
    let mut out = String::new();

    // **`split_inclusive`, so the line's own spacing survives** — the pattern is built from the shape and
    // matched against the page's line, and a shape that collapsed two spaces into one would miss it.
    for token in line.split_inclusive(char::is_whitespace) {
        let body = token.trim_end();
        let trailing = &token[body.len()..];

        if !body.is_empty() {
            // **The whole token is the folio** — digits or romans — and it collapses to one sentinel.
            if body.chars().all(|character| character.is_ascii_digit()) || body.chars().all(is_roman) {
                out.push('\u{0}');
            } else {
                // **A digit run inside a mixed token still collapses** — `VOLUME 2:` carries the folio
                // inside the literal, and the character walk is the one the body's footer measurement
                // rests on.
                let mut in_digits = false;
                for character in body.chars() {
                    if character.is_ascii_digit() {
                        in_digits = true;
                        continue;
                    }
                    if in_digits {
                        out.push('\u{0}');
                        in_digits = false;
                    }
                    out.push(character);
                }
                if in_digits {
                    out.push('\u{0}');
                }
            }
        }

        out.push_str(trailing);
    }

    out
}

/// Whether a character is a lower-case roman numeral — the shape the front matter prints its folios in.
///
/// `pub(crate)` because [`super::running_head`] reads the same test: a bare folio at a page's head is taken by
/// the margin head and is not a running head, and two copies of the letter list drift the first time one is
/// extended.
pub(crate) fn is_roman(character: char) -> bool {
    matches!(character, 'i' | 'v' | 'x' | 'l' | 'c' | 'd' | 'm')
}

/// The pattern a collapsed shape becomes: the literals escaped and every sentinel a folio — **digits or
/// romans**, because the same shape carries both (task `00312`).
///
/// **Escaped piece by piece**, because the shape is the book's own text and a metacharacter in it is
/// literal — escaping the assembled pattern would escape the folio inserted between the pieces.
fn pattern_of(shape: &str) -> String {
    shape.split('\u{0}').map(regex::escape).collect::<Vec<_>>().join("(\\d+|[ivxlcdm]+)")
}

/// The pattern a whole book's **head region** matches, anchored to the whole line (task `00312`).
///
/// The head region is the page's first [`HEAD_REGION_LINES`] lines, where a book prints its running head and
/// its section name, and the bar is [`HEAD_FURNITURE_PAGES`] — two pages, against the footer's thirty —
/// because a section's even pages print the section's name and the book has more sections than that.
/// Measured over *Science of Everyday Things*: the section-name heads at **5 to 14** pages each
/// (`Motion` 14, `Electromagnetic` 13, `Frame of` / `Reference` 9, `Density and` / `Volume` 5) and the
/// mixed-case running head at **9** — every part opener — all of which survived the footer's bar and fused
/// into the prose at every page seam.
///
/// **The match is the whole line, and the anchor is why.** A section's name prints on its opener as content
/// — `Frame of Reference FRAME OF REFERENCE`, one page — and so does every part listing; both are shapes of
/// their own, under the bar, and kept. The anchor is also what keeps a body line that merely **contains** a
/// section name: `contrary to Momentum popular belief` is prose, and the running head `Momentum` is the
/// line. Unanchored, the one-word pattern would have taken every line carrying the word.
///
/// **A shape made only of folios is not a head pattern.** The bare folio on a part opener (`1`, `35`, `131`)
/// collapses to the sentinel and repeats across nine pages, but the all-digit pattern would take any body
/// line that is a number; the bare folio at a page's head is already the margin head, and
/// [`drop_margin_head`] takes it.
fn head_patterns(pages: &[&str]) -> Vec<Regex> {
    let mut printed_on: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    for page in pages {
        let lines: Vec<&str> = page.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let head: Vec<&str> = lines.iter().take(HEAD_REGION_LINES).copied().collect();

        // **Once per page**, as the footer count is — a page printing the same head line twice counts once.
        for shape in head.iter().copied().map(shapes_to).collect::<std::collections::HashSet<_>>() {
            *printed_on.entry(shape).or_default() += 1;
        }
    }

    printed_on
        .into_iter()
        .filter(|(shape, count)| *count >= HEAD_FURNITURE_PAGES && !only_folios(shape))
        .filter_map(|(shape, _)| Regex::new(&format!("^(?:{})$", pattern_of(&shape))).ok())
        .collect()
}

/// Whether a collapsed shape is **nothing but folios** — every token collapsed to the sentinel.
fn only_folios(shape: &str) -> bool {
    shape.chars().all(|character| character == '\u{0}' || character.is_ascii_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn furniture_of(pages: &[&str]) -> Furniture {
        Furniture::of(pages, Vec::new())
    }

    /// Task `00319`: a column break splits the stretch before joining.
    ///
    /// **The two halves end on a full stop, and the split is the fact under test** (task `00387`). The fixture
    /// first read `alpha beta` over `gamma alpha`, which is a sentence running on — so [`join_across_breaks`]
    /// carries it and the crossing stops being a break. A thought that ended stays two paragraphs.
    #[test]
    fn a_column_break_splits_the_paragraphs() {
        let words = crate::seam::Words::from(&["alpha", "beta", "gamma"]);
        let joined = paragraphs(&["alpha beta.", "gamma alpha"], &[], &words);
        let split = paragraphs_split(&["alpha beta.", "gamma alpha"], &[], &words, &[1]);
        assert_eq!(joined.len(), 1, "one stretch without a break: {joined:?}");
        assert_eq!(split.len(), 2, "two stretches at the column crossing: {split:?}");
        assert_eq!(split[0], "alpha beta.");
        assert_eq!(split[1], "gamma alpha");
        // A break outside the slice changes nothing.
        assert_eq!(paragraphs_split(&["alpha beta."], &[], &words, &[0, 5]).len(), 1);
    }

    /// **A crossing inside the page does not cut a sentence** (task `00387`, the reader's own book).
    ///
    /// One sentence printed as two paragraphs, measured **1 093** times over the four assembled books: the page's
    /// crossing became a paragraph break and nothing asked whether the sentence above it ended.
    #[test]
    fn a_crossing_inside_the_page_does_not_cut_a_sentence() {
        let words = crate::seam::Words::from(&["the ear itself and", "determined that the elephant"]);
        let lines = [
            "blind man, standing beside the elephant's slowly flapping ear, felt of the ear itself and",
            "determined that the elephant was a sort of living fan.",
        ];

        assert_eq!(paragraphs_split(&lines, &[], &words, &[1]).len(), 1, "one sentence on the page");
    }

    /// **A heading, an item and a figure are not a continuation** — the page seam's own gates, carried inside the
    /// page (task `00387`).
    #[test]
    fn a_crossing_does_not_run_prose_into_a_heading_or_a_list() {
        let words = crate::seam::Words::from(&["the body runs on", "and the section begins"]);
        let lines = ["the body runs on", "== THE SECTION BEGINS"];
        assert_eq!(paragraphs_split(&lines, &[], &words, &[1]).len(), 2, "a heading stays a heading");

        let list = ["the body runs on", "* a point of the list"];
        assert_eq!(paragraphs_split(&list, &[], &words, &[1]).len(), 2, "a list stays a list");
    }

    /// **The hand-over between two columns is one sentence** (task `00387`, measured 2026-12-24).
    ///
    /// A page whose columns are read down is cut **segment by segment**, so the join ran inside a column and never
    /// between two of them — and the hand-over is where the book's sentence runs on. The pair is the real one, off
    /// the encyclopedia's first hundred pages: `…Lagrange used simple continued fractions to approximate to the`
    /// over `solutions of numerical equations;`.
    #[test]
    fn a_column_handover_is_one_sentence_and_not_two_paragraphs() {
        let joined = join_across_breaks(vec![
            "Lagrange used simple continued fractions to approximate to the".to_string(),
            "solutions of numerical equations; thus, if an equation has a root".to_string(),
        ], &[]);

        assert_eq!(joined.len(), 1, "the sentence runs on across the hand-over: {joined:?}");
        assert!(joined[0].ends_with("root"), "both halves are carried: {joined:?}");
    }

    /// **The reader's own 8.2.2** (2026-12-24). Page 51 prints the sentence's head with the picture and its caption
    /// under it, and page 52 opens with the tail, so the tail arrived as a paragraph of its own.
    #[test]
    fn a_figure_does_not_break_the_sentence_printed_across_it() {
        let joined = join_across_breaks(vec![
            "When you are riding in a car and the car accelerates, your body tends to move backward against"
                .to_string(),
            "A CLOTHOID LOOP IN A ROLLER COASTER IN HAINES CITY, FLORIDA. AT THE TOP OF A LOOP, YOU FEEL LIGHTER"
                .to_string(),
            "THAN NORMAL; AT THE BOTTOM, YOU FEEL HEAVIER. _(The Purcell Team/Corbis. Reproduced by permission.)_"
                .to_string(),
            "image::../figures/p00051-00.png[figure, 851, 854]".to_string(),
            "the seat. Likewise, if the car stops suddenly, your body tends to move forward".to_string(),
        ], &[]);

        assert_eq!(joined.len(), 4, "one paragraph and the furniture on its own line: {joined:?}");
        assert!(joined[0].starts_with("When you are riding"), "the sentence is whole: {}", joined[0]);
        assert!(joined[0].ends_with("move forward"), "the tail is carried into it: {}", joined[0]);
        assert!(
            joined[1..]
                .iter()
                .all(|block| crate::syntax::is_figure_furniture(block) || crate::captions::is_caption_paragraph(block)),
            "the furniture stands on its own line: {joined:?}"
        );
    }

    /// **The page decides inside the page too** (the reader, 2026-12-24, on the finished edition: *"Gap of new line
    /// between fearsome and B-2 deserves analysis. Is this a defect can it be solved?"*). Section 14.3 prints
    /// *"…some of the most sophisticated craft in the sky today—including the fearsome"* over *"B-2 “Stealth”
    /// bomber—do not have tails."* — one sentence, printed as two paragraphs, and the capital `B` held them apart.
    #[test]
    fn the_page_speaks_inside_the_page_and_a_capital_does_not_hold_the_sentence() {
        let joined = join_across_breaks(
            vec![
                "But as noted by Ken Blackburn, some of the most sophisticated craft in the sky today—including the fearsome".to_string(),
                "B-2 “Stealth” bomber—do not have tails.".to_string(),
            ],
            // **The page carries indents, and the block below is not one of them** — so the page has spoken and the
            // line continues the paragraph above.
            &["the plane".to_string()],
        );

        assert_eq!(joined.len(), 1, "one sentence, and the capital is not a boundary: {joined:?}");
        assert!(joined[0].ends_with("do not have tails."), "the tail is carried into it: {}", joined[0]);
    }

    /// **A block the page indented opens a paragraph, and the sentence above it ends** — the page's own evidence,
    /// read where it has some.
    #[test]
    fn an_indented_block_below_a_break_stays_a_paragraph_of_its_own() {
        let joined = join_across_breaks(
            vec![
                "…the most sophisticated craft in the sky today—including the fearsome".to_string(),
                "B-2 Stealth bomber—do not have tails.".to_string(),
            ],
            &["B-2 Stealth".to_string()],
        );

        assert_eq!(joined.len(), 2, "the page indented it, so it is a new paragraph: {joined:?}");
    }

    /// **A page with no indents says nothing**, and then the character tests hold — the reading the page seam uses
    /// where the page cannot speak. Measured: taken as a continuation, the two columns of a two-column page joined
    /// into one block against the geometry that holds them apart.
    #[test]
    fn with_no_indents_the_page_says_nothing_and_the_characters_hold() {
        let joined = join_across_breaks(
            vec![
                "…the most sophisticated craft in the sky today—including the fearsome".to_string(),
                "B-2 “Stealth” bomber—do not have tails.".to_string(),
            ],
            &[],
        );

        assert_eq!(joined.len(), 2, "the page has no evidence, so the capital holds: {joined:?}");
    }

    /// **A heading between two halves is a boundary and not furniture** (task `00387`), so the carry does not run
    /// across one — the caption case widens the join and does not reopen the heading's.
    #[test]
    fn a_heading_between_two_halves_still_stops_the_carry() {
        let joined = join_across_breaks(vec![
            "the reader is referred to G. Chrystal's Algebra, (see".to_string(),
            "== THE THEORIES".to_string(),
            "the paragraph below the heading".to_string(),
        ], &[]);

        assert_eq!(joined.len(), 3, "the heading stays a boundary: {joined:?}");
        assert!(!joined[0].contains("THE THEORIES"), "nothing is carried into the heading: {joined:?}");
    }

    /// **The mark test reads every mark the writer writes** (task `00387`).
    #[test]
    fn every_mark_the_writer_writes_is_carried() {
        for marked in ["= title", "== title", "=== theories", "# title", "|row", "* item", "!figure", "[[anchor]]", "Picture (x)"] {
            assert!(carries_a_mark(marked), "{marked:?} should carry a mark");
        }

        for prose in ["the body text", "\u{b0}^ ^e fail ures counted", "1738-1822"] {
            assert!(!carries_a_mark(prose), "{prose:?} is not a mark");
        }
    }

    /// **A line block is the page holding lines apart, and it is not prose to be joined** (task `00387`). The cut
    /// writes `|` on every row, so without the mark the run and the paragraph beside it read as one sentence.
    #[test]
    fn a_line_block_is_not_prose_to_be_joined() {
        let joined = join_across_breaks(vec![
            "the page holds a run apart".to_string(),
            "|kinematics and particle dynamics".to_string(),
        ], &[]);

        assert_eq!(joined.len(), 2, "the run stays a run: {joined:?}");
    }

    /// **A heading above the join is not prose to be carried into** (task `00387`, measured on the re-cut). The
    /// join's own tests refuse a heading *below* it and nothing refused one above, so *Who Really Rules the World*
    /// took `== WHY THEY ARE OBSESSED WITH BLOODLINE AND RITUAL` into `by David Icke AN OTHERDIMENSIONAL VIEW`.
    #[test]
    fn a_heading_is_not_carried_into_the_paragraph_below_it() {
        let joined = join_across_breaks(vec![
            "== WHY THEY ARE OBSESSED WITH BLOODLINE AND RITUAL".to_string(),
            "by David Icke AN OTHERDIMENSIONAL VIEW".to_string(),
        ], &[]);

        assert_eq!(joined.len(), 2, "the heading stays a heading: {joined:?}");
    }

    /// **An anchor carries the page's own mark**, and the block above it may leave a bracket open — which is the
    /// path that took `[[chapter-00005-theories]]` into the prose before it on the encyclopedia.
    #[test]
    fn an_anchor_is_not_carried_into_the_prose_above_it() {
        let joined = join_across_breaks(
            ["the reader is referred to G. Chrystal's Algebra, (see", "[[chapter-00005-theories]]"]
                .into_iter()
                .map(str::to_string)
                .collect(),
            &[],
        );

        assert_eq!(joined.len(), 2, "the anchor stays an anchor: {joined:?}");
    }

    /// The book hyphenates with U+00AD, and the ASCII rule alone left it as `conser vation`.
    #[test]
    fn a_soft_hyphen_is_closed_and_an_ascii_break_with_it() {
        assert_eq!(close_hyphens("conser\u{ad}vation"), "conservation");
        assert_eq!(close_hyphens("conser- vation"), "conservation");
        assert_eq!(close_hyphens("no break here"), "no break here");
    }

    /// A hyphen between two word characters joins; one at a word's edge does not.
    #[test]
    fn only_a_break_inside_a_word_is_closed() {
        assert_eq!(close_hyphens("well- known"), "wellknown");
        assert_eq!(close_hyphens("real-life Physics"), "real-life Physics");
    }

    /// `Conservation` and `Laws` are six and seven characters and print 7 and 6 times, so frequency
    /// cannot separate them from ordinary short lines — position does.
    #[test]
    fn a_short_leading_line_is_the_margin_head_and_stops_at_the_first_real_line() {
        let lines = ["Conservation", "Laws", "CONSERVATION OF MASS.", "Mass itself is relative"];

        assert_eq!(drop_margin_head(&lines), vec!["CONSERVATION OF MASS.", "Mass itself is relative"]);
    }

    /// A line carrying a run-in title stops the walk however short it is, and everything after it is
    /// kept — the walk stops at the first real line and does not continue.
    #[test]
    fn a_run_in_title_stops_the_walk_and_the_rest_is_kept() {
        let lines = ["Conservation", "Laws", "ELECTRIC CHARGE.", "The body that runs long enough to stay"];

        assert_eq!(
            drop_margin_head(&lines),
            vec!["ELECTRIC CHARGE.", "The body that runs long enough to stay"],
            "the margin head is `Conservation` and `Laws`, and the walk stops at the run-in"
        );
    }

    /// A short line **after** a real line is body text: the walk stops at the first real line and does
    /// not go on dropping.
    #[test]
    fn a_short_line_after_a_real_line_is_body_text() {
        let lines = ["A long enough leading line here", "Laws", "The body"];

        assert_eq!(drop_margin_head(&lines), lines.to_vec());
    }

    /// The measured bar: the per-entry furniture prints **38–40** times over 365 pages and the most
    /// repeated ordinary line below it is **24**, so a line has to clear **30** pages. Counted **per page**,
    /// so a page printing the same line twice counts once.
    #[test]
    fn the_furniture_is_counted_per_page() {
        let pages: Vec<&str> = (1..=40)
            .map(|n| if n == 40 { "body\nKEY TERMS\nOnce\n" } else { "body\nKEY TERMS\n" })
            .collect();

        let furniture = furniture_of(&pages);

        assert!(furniture.lines.contains(&"KEY TERMS".to_string()), "printed on 40 pages, over the bar of 30");
        assert!(!furniture.lines.contains(&"Once".to_string()), "printed on one page, under it");
    }

    /// A book shorter than the bar has no counted furniture at all, so nothing is dropped by count — the
    /// bar is an absolute number of pages, not a share of them.
    #[test]
    fn a_book_shorter_than_the_bar_has_no_counted_furniture() {
        let pages: Vec<&str> = (1..=10).map(|_| "body\nKEY TERMS\n").collect();

        assert!(!furniture_of(&pages).lines.contains(&"KEY TERMS".to_string()), "10 pages is under the bar of 30");
    }

    /// **A sentence running onto a capitalised line is one sentence** (task `00367`, the reader's own book). Page 1
    /// of *Who Really Rules the World* prints `…I am a former journalist and television presenter from` over
    /// `England who has spent the last ten years…`, and both lines are indented fragments, so the break was taken
    /// and the paragraph came back cut on a word — `paragraph-ends-on-a-word`, **49** over that book.
    #[test]
    fn a_paragraph_break_does_not_land_on_a_capitalised_continuation() {
        let prose = "I am a former journalist and television presenter from England who has spent the last ten years";
        let fragments = vec!["England who has spent".to_string()];

        let found = breaks_in(prose, &fragments);

        assert!(found.iter().all(|offset| *offset == 0), "the sentence is not cut, got {found:?}");
        assert!(!closes_a_sentence("…presenter from"), "the line before ends on a word, not a mark");
        assert!(closes_a_sentence("…the judgment is made."), "a full stop closes it");
        assert!(closes_a_sentence("…the judgment is made.\""), "a closing quote sits outside the mark");
    }

    /// **A run of capitals is the page's own section name**, so a paragraph does open after one — the case the
    /// sentence-mark test alone would merge, measured on the page fixture below where `ELECTRIC CHARGE.` follows
    /// `…and becomes greater`.
    #[test]
    fn a_capitals_run_after_prose_still_opens_a_paragraph() {
        let prose = "Mass itself is relative at speeds approaching c, and becomes greater ELECTRIC CHARGE. The conservation of both";

        assert!(opens_in_capitals("ELECTRIC CHARGE. The conservation of both"), "a run of capitals is display type");
        assert!(!opens_in_capitals("England who has spent the last ten years"), "a capitalised word is prose");
        assert!(breaks_in(prose, &["ELECTRIC CHARGE. The".to_string()]).last().is_some_and(|offset| *offset > 0), "the section name opens its own paragraph");
    }

    /// The measured case: `2` and `ω,` are superscripts, not paragraph starts, and they are the
    /// fragments that do not locate.
    #[test]
    fn a_superscript_fragment_is_dropped_rather_than_guessed_at() {
        let prose = "Angular momentum is equal to mr2 omega where m is mass";
        let fragments = vec!["2".to_string(), "ω,".to_string(), "Angular momentum is equal".to_string()];

        assert_eq!(breaks_in(prose, &fragments), vec![0]);
    }

    /// A fragment below the minimum length is never located, however common its characters are.
    #[test]
    fn a_fragment_too_short_to_locate_is_dropped() {
        let prose = "The conservation of mass states that total mass is constant";
        let fragments = vec!["cons".to_string(), "The conservation of mass".to_string()];

        assert_eq!(breaks_in(prose, &fragments), vec![0]);
    }

    /// The breaks are inserted back to front, so an earlier offset does not move a later one. The
    /// offsets are byte offsets from `str::find`, so they land on a character boundary.
    #[test]
    fn the_breaks_do_not_move_each_other() {
        let prose = "aaaabbbbcccc";
        let broken = insert_breaks(prose, &[4, 8]);

        assert_eq!(broken, "aaaa\n\nbbbb\n\ncccc");
    }

    /// A break lands on a **non-ASCII** boundary without panicking: the book's body carries `ω` and `–`,
    /// and its byte and character counts differ.
    #[test]
    fn a_break_lands_on_a_non_ascii_boundary() {
        let prose = "mr2ω where m is mass";
        let at = prose.find("where").expect("the fragment locates");

        let broken = insert_breaks(prose, &[at]);

        assert_eq!(broken, "mr2ω \n\nwhere m is mass");
    }

    /// The whole page: the margin head and the furniture gone, the paragraphs broken where the page
    /// indents, the hyphens closed.
    #[test]
    fn a_page_assembles_into_paragraphs() {
        let text = "Conservation\nLaws\nCONSERVATION OF MASS.\nMass itself is relative at speeds\napproaching c, and becomes greater\nELECTRIC CHARGE. The conservation of both\n30 VOLUME 2: REAL-LIFE PHYSICS\n";
        let furniture = Furniture { lines: vec!["30 VOLUME 2: REAL-LIFE PHYSICS".to_string()], repeated: Vec::new(), ..Default::default() };

        // `ELECTRIC CHARGE.` is the page's second paragraph start; the margin head is `Conservation` and
        // `Laws`, which the walk drops before any of this.
        let paragraphs = page_prose(text, &["ELECTRIC CHARGE.".to_string()], &furniture, &crate::seam::Words::default());

        // **`CONSERVATION OF MASS.` is its own block now** (task `00315`, [`crate::captions`]): a run of
        // capitals carrying a full stop is a caption, and the book prints it under its figure rather than
        // inside the paragraph below it. In the route this fixture stands in for, `headings::classify` takes
        // the run-in first and promotes it to a `##`, so the block never reaches `page_prose` — the fixture
        // hands the line over directly and the caption rule is what answers.
        assert_eq!(paragraphs.len(), 3, "the page breaks where it indents, got {paragraphs:?}");
        assert_eq!(paragraphs[0], "CONSERVATION OF MASS.");
        assert_eq!(paragraphs[1], "Mass itself is relative at speeds approaching c, and becomes greater");
        assert_eq!(paragraphs[2], "ELECTRIC CHARGE. The conservation of both");
    }

    /// A page with no fragments returns one paragraph — the whole page joined — which is the honest
    /// reading of a page that marks no paragraph starts.
    #[test]
    fn a_page_with_no_fragments_is_one_paragraph() {
        let text = "Mass itself is relative.\nAnd charge is conserved.\n";
        let furniture = Furniture::default();

        assert_eq!(page_prose(text, &[], &furniture, &crate::seam::Words::default()), vec!["Mass itself is relative. And charge is conserved."]);
    }

    /// The repeated footer is dropped by pattern, so a book whose footer varies in its number still
    /// loses it — the count would not catch a line that changes every page.
    #[test]
    fn the_repeated_footer_is_dropped_by_pattern() {
        let pattern = Regex::new(r"VOLUME 2: REAL-LIFE PHYSICS").expect("a valid pattern");
        let furniture = Furniture { lines: Vec::new(), repeated: vec![pattern], ..Default::default() };

        // The body line is long enough to stop the margin-head walk, so it is body text and not furniture.
        let pages = page_prose(
            "Body text of a length the margin head does not take\nSCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 30\n",
            &[],
            &furniture,
            &crate::seam::Words::default(),
        );

        assert_eq!(pages, vec!["Body text of a length the margin head does not take"]);
    }

    /// **The front matter is numbered in romans on the same footer** (task `00312`): p4's head `…iii`, p5's
    /// `…v`, p6's foot `vi VOLUME 2: …` and p7's `…vii` were shapes of their own, printed on one page each,
    /// under the bar of thirty, and all four survived into the chunks fused with the prose. Collapsing a
    /// roman token to the same sentinel as a digit run puts them in the body's shapes — the folio position
    /// of the pattern accepts either.
    #[test]
    fn a_roman_folio_shares_the_footer_shape_with_the_digits() {
        let bar = FURNITURE_PAGES;

        // The body's pages: the folio-first footer with a digit, and one front-matter page whose head is
        // the same shape with a roman in the folio position.
        let mut pages: Vec<String> = (1..=bar + 1)
            .map(|n| format!("body text on page {n}\n{n} VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS\n"))
            .collect();
        pages.push("vi VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS\nINTRODUCTION\n".to_string());
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();

        let patterns = footer_patterns(&pages);

        assert!(
            patterns.iter().any(|pattern| pattern.is_match("vi VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS")),
            "the roman footer matches the shape the digits build, got {patterns:?}"
        );
        assert!(
            patterns.iter().any(|pattern| pattern.is_match("30 VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS")),
            "the digit footer still matches"
        );
    }

    /// **The running head carries a roman folio too** (task `00312`): the front matter's heads — p4's `…iii`,
    /// p5's `…v`, p7's `…vii` — are the title-first shape with a roman where the body prints a digit, and
    /// they are read off the page's **head** as well as its foot, because the front matter's pages end on
    /// their own text and never on a footer.
    #[test]
    fn a_roman_running_head_is_read_off_the_page_s_head() {
        let bar = FURNITURE_PAGES;

        let mut pages: Vec<String> = (1..=bar + 1)
            .map(|n| format!("SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS {n}\nbody text on page {n}\n"))
            .collect();
        pages.push("SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS iii\nIntroduction\n".to_string());
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();

        let patterns = footer_patterns(&pages);

        assert!(
            patterns.iter().any(|pattern| pattern.is_match("SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS iii")),
            "the roman head matches the shape the digits build, got {patterns:?}"
        );
        assert!(
            patterns.iter().any(|pattern| pattern.is_match("SCIENCE OF EVERYDAY THINGS VOLUME 2: REAL-LIFE PHYSICS 31")),
            "the digit head still matches"
        );
    }

    /// **A roman token is collapsed as a whole word, and the book's literals stay literal** (task `00312`):
    /// `VOLUME` keeps its `V` and `live` keeps its `e`, because only a token made entirely of roman letters
    /// is the folio.
    #[test]
    fn only_a_whole_roman_token_collapses_and_the_literals_survive() {
        assert_eq!(shapes_to("iii"), "\u{0}");
        assert_eq!(shapes_to("vi VOLUME 2: REAL-LIFE PHYSICS"), "\u{0} VOLUME \u{0}: REAL-LIFE PHYSICS");
        assert_eq!(shapes_to("VOLUME"), "VOLUME");
        assert_eq!(shapes_to("live and civil"), "live and \u{0}");
        assert_eq!(shapes_to("Gale, 2000-2001"), "Gale, \u{0}-\u{0}");
    }

    /// **The section-name head is furniture, and whole-line** (task `00312`): the book prints `Frame of` /
    /// `Reference` at the head of every even page of the section — nine pages each — under the footer's bar
    /// of thirty, and they fused into the prose at every seam, wedged between the halves of a word split
    /// across pages. Two pages is enough for a head-region shape, and the anchor keeps a body line that
    /// merely contains the words.
    #[test]
    fn a_head_line_repeated_on_two_pages_is_furniture_and_only_whole_line() {
        let pages: Vec<String> = (1..=2)
            .map(|n| format!("Frame of\nReference\n{n} VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS\nBody text of page {n}.\n"))
            .collect();
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();

        let patterns = head_patterns(&pages);

        assert!(
            patterns.iter().any(|pattern| pattern.is_match("Frame of")),
            "the section-name head is furniture, got {patterns:?}"
        );
        assert!(
            !patterns.iter().any(|pattern| pattern.is_match("contrary to Frame of reference popular belief")),
            "a body line containing the words is prose, got {patterns:?}"
        );
    }

    /// **A shape of its own is not furniture**: the section opener prints its name doubled —
    /// `Frame of Reference FRAME OF REFERENCE` — once, and so does every part listing. One page each, under
    /// the bar of two, and the anchor keeps them out of the way of the head pattern's substring.
    #[test]
    fn a_shape_printed_on_one_page_survives_the_head_bar() {
        let pages = [
            "Frame of\nReference\nFrame of Reference FRAME OF REFERENCE\nBody text.\n",
            "Frame of\nReference\nA different section's body wording.\n",
        ];

        let patterns = head_patterns(&pages);

        assert!(
            !patterns.iter().any(|pattern| pattern.is_match("Frame of Reference FRAME OF REFERENCE")),
            "the doubled opener heading is content, got {patterns:?}"
        );
    }

    /// **A shape made only of folios yields no head pattern** (task `00312`): the bare folio on a part opener
    /// collapses to the sentinel and repeats across nine pages, but the all-digit pattern would take any body
    /// line that is a number. The reader still reaches every other repeated head shape.
    #[test]
    fn a_bare_folio_head_yields_no_pattern_for_a_numeric_body_line() {
        let pages: Vec<String> = (1..=2)
            .map(|n| format!("{n}\nUnique body wording for page {n}.\n2002\n"))
            .collect();
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();

        let patterns = head_patterns(&pages);

        assert!(
            patterns.iter().all(|pattern| !pattern.is_match("2002")),
            "a numeric body line is not furniture, got {patterns:?}"
        );
        assert!(
            patterns.iter().any(|pattern| pattern.is_match("Unique body wording for page 2.")),
            "the reader is not dead — the repeated head shape still yields a pattern"
        );
    }

    /// **The whole leg, over the book's own page shape** (task `00312`): the section-name head at the top of
    /// an even page, the verso full head under it, and the body — the head lines are furniture, the body is
    /// prose, and the page-seam word split is no longer wedged around a head.
    #[test]
    fn the_head_region_furniture_is_dropped_and_the_body_is_prose() {
        let pages: Vec<String> = (1..=2)
            .map(|n| format!("Frame of\nReference\n{n} VOLUME 2: REAL-LIFE PHYSICS SCIENCE OF EVERYDAY THINGS\ntrate the ways that frame of reference affects perceptions.\n"))
            .collect();
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();

        let furniture = Furniture::from_book(&pages, &[]);
        let prose = page_prose(pages[0], &[], &furniture, &crate::seam::Words::default());

        assert_eq!(
            prose,
            vec!["trate the ways that frame of reference affects perceptions."],
            "got {prose:?}"
        );
    }

    /// **The glyph-only line is dropped, and it is the third source.** Measured over *A Selection of Poetry
    /// by Rumi*: **68** such lines across 33 pages, **34** `Ý` (U+00DD) and **34** the replacement
    /// character, **18** at a page's head and **16** at its foot. The count cannot reach them — a page's mark
    /// is not another page's mark — and the margin-head walk takes only the leading ones, so the one at a
    /// page's foot stayed in the prose until this rule.
    #[test]
    fn a_mark_with_no_glyph_in_the_font_is_furniture_wherever_it_sits() {
        let furniture = Furniture::default();

        // The book's own page shape: a mark at the head, body text, then a mark at the foot.
        let words = crate::seam::Words::default();
        let pages = page_prose("Ý\nCome, come, whoever you are.\nCome, yet again, come, come.\n\n", &[], &furniture, &words);
        assert_eq!(pages, vec!["Come, come, whoever you are. Come, yet again, come, come."]);
    }

    /// **A short word is not a mark.** `La` is two characters, so the length bound alone would take it, and
    /// the test is that the line carries no alphanumeric character at all.
    #[test]
    fn a_short_word_survives_and_only_a_line_with_no_letters_is_dropped() {
        let furniture = Furniture::default();

        let kept = kept_lines(
            &["A body long enough that the margin head walk stops here", "La", "Ý"],
            &furniture,
        );

        assert_eq!(kept, vec!["A body long enough that the margin head walk stops here", "La"]);
    }

    /// The measured marker (task `00315`, residue 2): a lone `Momentum` above the run-in title that repeats
    /// it. The walk stops on the first long line, so the marker is interior and [`drop_margin_head`] cannot
    /// reach it.
    #[test]
    fn a_marker_line_is_dropped_and_the_line_that_carries_it_survives() {
        let furniture = Furniture::default();

        let kept = kept_lines(
            &[
                "A body long enough that the margin head walk stops here",
                "Momentum",
                "MOMENTUM The faster an object is moving, the greater its momentum",
            ],
            &furniture,
        );

        assert_eq!(
            kept,
            vec![
                "A body long enough that the margin head walk stops here",
                "MOMENTUM The faster an object is moving, the greater its momentum"
            ]
        );
    }

    /// **A sub-title is not furniture however many pages print it** (task `00322`). The measured case is page
    /// 9: `CONCEPT` and `HOW IT WORKS` clear the count bar and the model reads both as `paragraph_title` at
    /// **0.965** and **0.960**, inside the page's own column.
    #[test]
    fn a_sub_title_the_model_labelled_survives_the_count_route() {
        let furniture = Furniture {
            lines: vec!["CONCEPT".to_string(), "HOW IT WORKS".to_string(), "SCIENCE OF EVERYDAY THINGS".to_string()],
            repeated: Vec::new(),
            ..Default::default()
        };
        let titled = vec!["CONCEPT".to_string(), "HOW IT WORKS".to_string()];

        // **Page 9's own shape**: the running head's title fused to the entry's title on one baseline, then
        // the two sub-titles, then the body. The fused line is mixed case, so [`drop_margin_head`]'s walk
        // breaks on it and the sub-titles are interior — the position they print in.
        let kept = kept_lines(
            &["Frame of Reference FRAME OF REFERENCE", "CONCEPT", "HOW IT WORKS", "Among the many specific concepts"],
            &furniture.without_titles(&titled),
        );

        assert_eq!(
            kept,
            vec![
                "FRAME OF REFERENCE".to_string(),
                "CONCEPT".to_string(),
                "HOW IT WORKS".to_string(),
                "Among the many specific concepts".to_string()
            ]
        );
    }

    /// The same lines with **no reading protecting them** are furniture, which is the disagreement the rule
    /// resolves: the count route's own arithmetic takes both, and the chunk loses two headings with them.
    #[test]
    fn a_sub_title_no_reading_protects_is_furniture_by_count() {
        let furniture = Furniture {
            lines: vec!["CONCEPT".to_string(), "HOW IT WORKS".to_string()],
            repeated: Vec::new(),
            ..Default::default()
        };

        let kept = kept_lines(
            &["Frame of Reference FRAME OF REFERENCE", "CONCEPT", "HOW IT WORKS", "Among the many specific concepts"],
            &furniture,
        );

        assert_eq!(kept, vec!["FRAME OF REFERENCE".to_string(), "Among the many specific concepts".to_string()]);
    }

    /// A marker whose word is **not** repeated below it is body text, and stays.
    #[test]
    fn a_lone_word_that_is_not_repeated_survives() {
        let furniture = Furniture::default();

        let kept = kept_lines(
            &["A body long enough that the margin head walk stops here", "Momentum", "The faster an object is moving"],
            &furniture,
        );

        assert_eq!(kept.len(), 3);
    }

    /// The measured doubled head, and the part that must not be lost with it: the book's own section names
    /// after the repeat stay.
    #[test]
    fn a_doubled_head_is_collapsed_and_the_section_names_after_it_are_kept() {
        let furniture = Furniture::default();

        let kept = kept_lines(
            &["GENERAL CONCEPTS GENERAL CONCEPTS FRAME OF REFERENCE KINEMATICS AND DYNAMICS"],
            &furniture,
        );

        assert_eq!(kept, vec!["GENERAL CONCEPTS FRAME OF REFERENCE KINEMATICS AND DYNAMICS"]);
    }

    /// **The doubling runs past one word** (task `00322`). Page 9 prints `Frame of Reference FRAME OF
    /// REFERENCE` and page 20 `Density and Volume DENSITY AND VOLUME` — the running head fused to the entry's
    /// title on one baseline — and both survived as bare paragraphs until the capitals half was taken.
    #[test]
    fn a_multi_word_case_differing_doubling_keeps_the_capitals_half() {
        let kept = kept_lines(
            &["Frame of Reference FRAME OF REFERENCE", "Among the many specific concepts"],
            &Furniture::default(),
        );

        assert_eq!(
            kept,
            vec!["FRAME OF REFERENCE".to_string(), "Among the many specific concepts".to_string()]
        );
    }

    /// **A same-case doubling is untouched by the new rule**, which is the part opener's own line and the one
    /// [`case_doubling`] does not cover: `GENERAL CONCEPTS GENERAL CONCEPTS` keeps its first half.
    #[test]
    fn a_multi_word_same_case_doubling_is_not_taken_by_the_capitals_rule() {
        let kept = kept_lines(
            &["Density and Volume DENSITY AND VOLUME"],
            &Furniture::default(),
        );

        assert_eq!(kept, vec!["DENSITY AND VOLUME".to_string()]);
    }

    /// **The case-differing doubling is the section name printed twice** (task `00315`, residue 2). Page 41 of
    /// *Science of Everyday Things* prints `Momentum MOMENTUM` on one line — the margin marker and the capitals
    /// head — and the capitals half is the one the book sets apart. The three measured markers are this shape.
    /// The stretches of one page, as the assertions read them. None of these fixtures holds a caption, so
    /// there is exactly one stretch and joining them with the paragraph break is the string they expect.
    fn join_one(lines: &[&str], words: &crate::seam::Words) -> String {
        join_lines(lines, words).join("\n\n")
    }

    /// **A word split across a case change is joined with no space** (task `00405`). Page 309 prints
    /// `120 dB: a rock band, for instance, can generate` as one line, and the two halves arrive as
    /// `…much louder than 120 d` over `B: a rock band…` — the arm below `split_word` put a space inside it.
    #[test]
    fn a_word_split_across_a_case_change_is_joined_with_no_space() {
        let words = crate::seam::Words::from(&[
            "Of course, sounds can be much louder than 120 d",
            "B: a rock band, for instance, can generate sounds of 125 dB",
        ]);

        let joined = join_one(
            &[
                "Of course, sounds can be much louder than 120 d",
                "B: a rock band, for instance, can generate sounds of 125 dB",
            ],
            &words,
        );

        assert!(joined.contains("120 dB: a rock band"), "the word is whole: {joined}");
        assert!(!joined.contains("120 d B"), "no space was put inside it: {joined}");
    }

    /// **A sentence full stop is not a reference mark** (task `00320`). Both halves are the reference book's
    /// own lines, read off the page: the first fused `regularshapes` and the second fused
    /// `1,030kilograms-per-cubic-meter`, because `continues_a_reference` read the `.` in `shapes.` and in
    /// `meter.` as a reference and `join_lines` then joined with no space.
    #[test]
    fn a_line_opening_on_a_sentence_does_not_join_into_the_line_above() {
        let words = crate::seam::Words::from(&["be measured by separating them into regular"]);

        let joined = join_one(
            &["be measured by separating them into regular", "shapes. Calculus may be employed with more"],
            &words,
        );

        assert_eq!(joined, "be measured by separating them into regular shapes. Calculus may be employed with more");
    }

    /// The same rule on a figure whose first token ends on a full stop after digits.
    #[test]
    fn a_numbered_line_does_not_join_into_the_line_above() {
        let words = crate::seam::Words::from(&["pounds per cubic foot, and a density of 1,030"]);

        let joined = join_one(&["pounds per cubic foot, and a density of 1,030", "kilograms-per-cubic-meter."], &words);

        assert_eq!(joined, "pounds per cubic foot, and a density of 1,030 kilograms-per-cubic-meter.");
    }

    /// **A reference still joins**, which is the case the rule was written for: the mark is inside the token.
    #[test]
    fn a_reference_inside_a_token_still_joins() {
        let words = crate::seam::Words::from(&["see www.example.com for the figure"]);

        let joined = join_one(&["see www.exa", "mple.com for the figure"], &words);

        assert_eq!(joined, "see www.example.com for the figure");
    }

    #[test]
    fn a_case_differing_doubling_keeps_the_capitals_half() {
        assert_eq!(collapse_repeats("Momentum MOMENTUM"), "MOMENTUM");
        assert_eq!(collapse_repeats("Acoustics ACOUSTICS The area of physics"), "ACOUSTICS The area of physics");
        assert_eq!(collapse_repeats("Magnetism MAGNETISM Most people are familiar with magnetism"), "MAGNETISM Most people are familiar with magnetism");
    }

    /// **A break inside a reference is the text layer's, not the book's** (task `00315`, residue 1). Measured
    /// on *Science of Everyday Things*, the reference pages carry `…glos` / `sary/ff/frameref.html` and
    /// `…densi` / `ty/density_coke.html`.
    #[test]
    fn a_reference_split_across_two_lines_of_one_page_rejoins() {
        let words = crate::seam::Words::default();
        let joined = join_one(
            &[
                "see the glossary at https://www.example.org/glos",
                "sary/ff/frameref.html> (March 2002)",
                "A landing in San Francisco.",
            ],
            &words,
        );

        assert!(joined.contains("glossary/ff/frameref.html"), "the reference rejoins: {joined}");
        assert!(joined.contains("(March 2002) A landing"), "the next line keeps its own space: {joined}");
    }

    /// **An ordinary line pair keeps its space** — inside a justified paragraph every pair has the previous
    /// line ending on a letter and the next opening lowercase, so the shape alone is not a split.
    #[test]
    fn an_ordinary_line_pair_of_a_page_keeps_its_space() {
        let words = crate::seam::Words::default();
        let joined = join_one(
            &[
                "Quantum Mechanics: Princi",
                "ples of Modern Physics.",
                "Mass itself is relative at speeds",
                "approaching c, and becomes greater",
            ],
            &words,
        );

        assert!(joined.contains("Princi ples"), "the plain pair keeps its space: {joined}");
        assert!(joined.contains("speeds approaching c"), "the plain pair keeps its space: {joined}");
    }

    /// **An ordinary split is decided by the book's own words** (task `00315`, residue 1). Measured on *Science
    /// of Everyday Things*, page 10 runs out at `…beautifully illus` and resumes `trate the ways…`, and the
    /// book prints `illustrate` elsewhere — 13 times across 36 chunks.
    #[test]
    fn a_split_word_is_joined_when_the_book_prints_the_word() {
        let words = crate::seam::Words::from(&[
            "both syadvada and the story of the blind men beautifully illus",
            "trate the ways that frame of reference affects perceptions.",
            "a topic that can illustrate the principle in another way",
        ]);
        let joined = join_one(
            &[
                "On a complex level, syadvada is an illustration of relativity, and the story of the blind men beautifully illus",
                "trate the ways that frame of reference affects perceptions.",
                "These are concerns of fundamental importance.",
            ],
            &words,
        );

        assert!(joined.contains("illustrate the ways"), "the word rejoins: {joined}");
        assert!(joined.contains("perceptions. These are concerns"), "the next line keeps its own space: {joined}");
    }

    /// **A break does not land inside a sentence** (task `00315`, residue 1). Measured on *Science of
    /// Everyday Things*, every wedge that survived the seam and the carry joins is one of these —
    /// `…the scientific principle or` / `theory around which the entry…` — a fragment located where the
    /// sentence continues rather than where a paragraph opens.
    #[test]
    fn a_break_inside_a_sentence_is_refused() {
        let prose = "…around which the scientific principle or theory of relativity is stated.";
        let fragments = vec!["theory of relativity".to_string()];

        assert!(breaks_in(prose, &fragments).is_empty(), "the sentence stays whole: {:?}", breaks_in(prose, &fragments));
    }

    /// A paragraph that closes a sentence still breaks, and so does one that opens a capital.
    #[test]
    fn a_break_at_a_sentence_end_is_kept() {
        let prose = "…the judgment is made. These two terms, of course, have numerous definitions.";
        let fragments = vec!["These two terms".to_string()];

        let offsets = breaks_in(prose, &fragments);

        assert_eq!(offsets.len(), 1, "the paragraph breaks: {offsets:?}");
    }

    /// **A marker printed three times is one marker** (task `00315`, residue 3) — measured on *Science of
    /// Everyday Things*, `00124` prints `STATICS` three times before `AND EQUILIBRIUM PRESSURE ELASTICITY`.
    #[test]
    fn a_marker_printed_three_times_is_one_marker() {
        assert_eq!(collapse_repeats("STATICS STATICS STATICS AND EQUILIBRIUM PRESSURE ELASTICITY"), "STATICS AND EQUILIBRIUM PRESSURE ELASTICITY");
        assert_eq!(collapse_repeats("GENERAL CONCEPTS GENERAL CONCEPTS FRAME OF REFERENCE"), "GENERAL CONCEPTS FRAME OF REFERENCE");
        assert_eq!(collapse_repeats("had had the same words"), "had had the same words", "prose is not a marker");
    }

    /// **A section list is collapsed on the paragraph** (task `00315`, residue 3). Measured on *Science of
    /// Everyday Things*, `00033` prints `KINEMATICS AND PARTICLE DYNAMICS` twice and `00124` prints `STATICS`
    /// three times, and both straddle two lines, so `dedupe` — which runs before `join_lines` — never sees
    /// them as one.
    #[test]
    fn a_section_list_straddling_two_lines_is_collapsed() {
        let collapsed = collapse_section_list("KINEMATICS AND PARTICLE DYNAMICS KINEMATICS AND PARTICLE DYNAMICS THE FIRST LAW OF MOTION");

        assert_eq!(collapsed, "KINEMATICS AND PARTICLE DYNAMICS THE FIRST LAW OF MOTION");
    }

    /// **Prose is not a section list**, so the collapse does not reach it — *Rumi*'s line is the measured case.
    #[test]
    fn prose_is_not_collapsed_as_a_section_list() {
        assert_eq!(collapse_section_list("Come, come, whoever you are."), "Come, come, whoever you are.");
        assert!(!is_section_list("Mass is conserved at rest."));
        assert!(!is_section_list("Momentum"));
        assert!(is_section_list("GENERAL CONCEPTS FRAME OF REFERENCE KINEMATICS AND DYNAMICS"));
    }

    /// **A break falls at a word boundary**, so a fragment that completes a split word is not broken inside it.
    #[test]
    fn a_break_does_not_fall_inside_a_word() {
        let prose = "Quantum Mechanics: Principles of Modern Physics.";
        let fragments = vec!["ples of Modern Physics.".to_string()];

        assert!(breaks_in(prose, &fragments).is_empty(), "the fragment completes the word: {:?}", breaks_in(prose, &fragments));
    }

    /// A fragment that opens a word still breaks the paragraph — the boundary test refuses only the split.
    #[test]
    fn a_break_still_falls_where_a_word_opens() {
        let prose = "A landing in San Francisco. Hence, it is necessary to take a seemingly backward approach.";
        let fragments = vec!["Hence, it is necessary".to_string()];

        let offsets = breaks_in(prose, &fragments);

        assert_eq!(offsets.len(), 1, "one paragraph start, got {offsets:?}");
        assert!(prose[..offsets[0]].chars().next_back().is_some_and(char::is_whitespace));
    }

    /// **A repetition in prose is not a printing doubling** — measured on *A Selection of Poetry by Rumi*,
    /// where a rule reading only "the same word twice" ate the first `Come` of `Come, come, whoever you are`.
    #[test]
    fn a_repetition_in_prose_is_not_a_case_doubling() {
        assert_eq!(collapse_repeats("Come, come, whoever you are."), "Come, come, whoever you are.");
        assert!(!case_doubling("Come,", "come"));
        assert!(case_doubling("Momentum", "MOMENTUM"));
        assert!(!case_doubling("GENERAL", "CONCEPTS"));
    }

    /// **Two words or more**, because `had had` and `that that` are English and not a printing accident.
    #[test]
    fn a_single_word_repetition_is_prose_and_stays() {
        assert_eq!(collapse_repeats("he had had enough"), "he had had enough");
        assert_eq!(collapse_repeats("that that"), "that that");
        assert_eq!(collapse_repeats("KINEMATICS AND PARTICLE DYNAMICS KINEMATICS AND PARTICLE DYNAMICS"), "KINEMATICS AND PARTICLE DYNAMICS");
    }

    /// **A chapter's name printed twice in two cases carries the capitals once** (task `00339`, round 12).
    /// Measured over the carried entry: **10** of the **31** canonical chapters open `= FRICTION Friction`,
    /// `= TORQUE Torque`, `= PRESSURE Pressure` — the running head in capitals fused with the chapter's own
    /// name. `collapse_repeats` does not reach it because it reads a whole line, and `MARKER_MIN_WORDS` bars a
    /// run of one word, which is what a two-word chapter head is.
    #[test]
    fn a_doubled_chapter_head_carries_the_capitals_once() {
        assert_eq!(collapse_title("FRICTION Friction"), "FRICTION");
        assert_eq!(collapse_title("Friction FRICTION"), "FRICTION", "the page prints the head first and the book the name after");
        assert_eq!(collapse_title("Momentum MOMENTUM"), "MOMENTUM");
    }

    /// **A title with nothing doubled is the book's**, so the rule reads both orders and takes neither side.
    #[test]
    fn an_undoubled_title_is_left_as_the_book_printed_it() {
        assert_eq!(collapse_title("KEY TERMS"), "KEY TERMS", "both halves in capitals is one heading");
        assert_eq!(collapse_title("had had"), "had had", "English is not a printing accident");
        assert_eq!(collapse_title("REAL-LIFE APPLICATIONS"), "REAL-LIFE APPLICATIONS");
        assert_eq!(collapse_title("FRICTION"), "FRICTION", "a one-word title has no run to collapse");
    }

    /// **An address carries no whitespace** (task `00339`, the reader, 2026-12-18: *"one of the links was not
    /// detected properly as hyper link"*). Page 11 breaks the address across its own lines and the typesetter's
    /// space lands inside it, so the reader got a link that resolves to nothing.
    #[test]
    fn an_address_carries_no_whitespace() {
        assert_eq!(
            closed_reference(
                "<http://id.mind.net/~zona/mstm/physics/mechanics/framesOfReference /inertialFrame.html>"
            ),
            "<http://id.mind.net/~zona/mstm/physics/mechanics/framesOfReference/inertialFrame.html>",
            "the page's own break inside the address is not part of it",
        );
        assert_eq!(
            closed_reference("see <www.Gravity.org> and the body"),
            "see <www.Gravity.org> and the body",
            "the spacing outside the address is the page's own",
        );
        assert_eq!(
            closed_reference("an open <http://www.steelmill. carries the page's spacing"),
            "an open <http://www.steelmill. carries the page's spacing",
            "a bracket that never closes is a mark and not an address",
        );
    }
}
