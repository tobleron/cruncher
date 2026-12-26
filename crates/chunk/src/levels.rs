//! How deep a heading sits, taken from the page's own type sizes (task `00367`).
//!
//! One concern: **the level, and not the title.** [`super::headings`] settles which lines are the author's section
//! titles; this module settles how far down the book they sit, which is a measurement and not a judgement.
//!
//! **The reader's correction, 2026-12-20:** the re-cut of two chapters was *the pipeline's work and not the
//! session's*, so the hierarchy those cuts were made against became a rule here. It was measured by hand on
//! *Science of Everyday Things — Volume 2* and the hand work is not a component — the rule is:
//!
//! | size | face | what the page prints | level |
//! |---|---|---|---|
//! | 24.0 | BankGothicBT-Light | the chapter title | `=` |
//! | 13.5 | BankGothicBT-Medium, spaced caps | CONCEPT, HOW IT WORKS, KEY TERMS | `==` |
//! | 12.0 | BankGothicBT-Light | Mass, Density, Measuring Volume | `===` |
//! | **10.0** | — | **the body** | — |
//! | 9.0 | BankGothicBT-Medium, caps | a lead-in inside a paragraph | **bold run-in, not a heading** |
//! | 8.5 | BankGothicBT-Medium | a glossary entry | `===` under `== KEY TERMS` |
//! | 6.0 | BankGothicBT-Light | a figure caption | not a heading |
//!
//! **Two chapters were cut against this rule by hand and one was cut correctly**, which is what fixed it: chapters 2
//! and 3 carry **25** and **29** headings at the top level because 9.0 run-ins were promoted to `==` and 12.0
//! sub-headings were flattened onto the same level, and chapter 4 carries **5** with its lead-ins in bold. The rule
//! is the difference between those three files, so it is written here and not left in an edit.
//!
//! **The body size is measured from the page and not assumed**, because a book's own body size is not a constant:
//! this one sets **10.0**, and a reader that carried 12 would call every heading on this page body text. The share
//! is weighted by the length of each line rather than counted per line, because a page of one long paragraph and a
//! page of twenty captions carry the same size on the same number of lines and not the same amount of text.
//!
//! **Below the body is not a heading at all.** A caption at 6.0 and a lead-in at 9.0 are both smaller than the text
//! they sit under, and a rule that ranked every distinct size would promote both. [`level`] answers `None` for them
//! and [`run_in`] names the one that is prose.

use std::collections::{BTreeMap, BTreeSet};

/// The sizes on a page, largest first — the ranks a heading level is read off.
pub type Ranks = Vec<f64>;

/// **One line's measurements** — the two facts the rule reads, and nothing else.
///
/// A page reports its lines through `extract::PageText::spans`, one entry per printed line, and this is the same
/// fact in the shape the rule takes: the largest span size on the line and the number of characters it carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub size: f64,
    pub chars: usize,
}

/// **The page's own lines, read off its spans** (task `00367`). One entry per printed line, sized at its largest
/// span and counted over its own characters — the same reading `LineFacts` reports and the shape the rule takes,
/// so the cut needs no second reader of the page.
#[must_use]
pub fn lines_of(page: &extract::PageText) -> Vec<Line> {
    page.spans
        .iter()
        .map(|line| Line {
            size: line.iter().map(|span| span.size).fold(0.0, f64::max),
            chars: line.iter().map(|span| span.text.chars().count()).sum(),
        })
        .collect()
}

/// **The body size of a page**, the size the most of its text is set at.
///
/// Weighted by the length of each line, for the reason the module head gives. `0.0` when the page carries no text,
/// which is a fact a caller branches on and not an empty answer.
#[must_use]
pub fn body_size<'p>(lines: impl Iterator<Item = &'p Line>) -> f64 {
    let mut weighted: BTreeMap<i64, usize> = BTreeMap::new();

    for line in lines {
        // The size is carried to a hundredth of a point, so it is keyed as an integer and the map stays ordered.
        let key = (line.size * 100.0).round() as i64;
        *weighted.entry(key).or_insert(0) += line.chars;
    }

    weighted
        .into_iter()
        .max_by(|left, right| left.1.cmp(&right.1).then(left.0.cmp(&right.0)))
        .map_or(0.0, |(key, _)| key as f64 / 100.0)
}

/// **How many distinct type sizes a page prints** (task `00410`).
///
/// The count is of the sizes a page actually sets type at, taken over lines that carry characters, and rounded to a
/// hundredth of a point — the same key [`body_size`] uses, so a page whose optical reading scatters over 3.01 and
/// 3.02 is one size and not two.
#[must_use]
pub fn sizes_on_page(lines: &[Line]) -> usize {
    let mut seen: BTreeSet<i64> = BTreeSet::new();
    for line in lines.iter().filter(|line| line.chars > 0) {
        seen.insert((line.size * 100.0).round() as i64);
    }
    seen.len()
}

/// **The number of type sizes a page may carry and still be a readable scale** (task `00410`).
///
/// Measured over the six live entries, per page (`.tmp/per_page_sizes.py`, median sizes on a page): *A Selection of
/// Poetry by Rumi* **1.0** with **33** of **33** pages inside the limit, *Who Really Rules the World* **3.0** with
/// **106** of **107**, *Science of Everyday Things* **6.0** with **245** of **365** — those three are books set in a
/// handful of sizes. The two scanned Britannica volumes come back at **36.0** and **37.0** with **none** of their
/// **120** pages inside the limit, which is an optical reading scattering rather than a design, and the scan with no
/// text layer prints **0** sizes at all. So the limit is **6** and it separates the two populations exactly.
pub const SCALE_LIMIT: usize = 6;

/// **Whether a chapter's pages carry a readable type scale** (task `00410`).
///
/// The reader's instruction, 2026-12-26: *"keep case only as a fallback for pages with no usable size"* — so the
/// question this answers is what makes a page's size usable, because two readings of the same line disagree
/// elsewhere: the case rule moves **402** lines and the page rule **253**, meeting on **20** of **675**
/// (`.tmp/route_guards.py`). A chapter counts as scaled when **at least half** of its pages carry no more than
/// [`SCALE_LIMIT`] distinct sizes and at least one page carries type. Measured: *Rumi* **100 %** of pages, *Icke*
/// **99 %**, *Science* **67 %** — all scaled; the two scanned volumes **0 %** and the bare scan no type at all — all
/// not.
#[must_use]
pub fn scaled(pages: &[&[Line]]) -> bool {
    let typed = pages.iter().any(|page| page.iter().any(|line| line.chars > 0));
    if !typed {
        return false;
    }
    let inside = pages.iter().filter(|page| sizes_on_page(page) <= SCALE_LIMIT).count();
    inside * 2 >= pages.len()
}

/// Every size above the body, largest first — the ranks [`level`] reads a heading off.
///
/// **The chapter's sizes and not one page's**, for the reason [`body_size`] gives.
#[must_use]
pub fn ranks<'p>(lines: impl Iterator<Item = &'p Line>, body: f64) -> Ranks {
    let mut above: Vec<f64> = lines.map(|line| line.size).filter(|size| *size > body).collect();
    above.sort_by(|left, right| right.total_cmp(left));

    // A page sets a size once and reuses it on every line, so the ranks are distinct sizes and not distinct lines.
    // The comparison carries a hundredth of a point because a size read off two fonts can differ in the last digit.
    let mut unique: Ranks = Vec::with_capacity(above.len());
    for size in above {
        match unique.last() {
            Some(&last) if (last - size).abs() <= 0.005 => {}
            _ => unique.push(size),
        }
    }

    unique
}

/// **The sizes that repeat across the chapter's pages** — a section head is printed on several pages of its chapter
/// and a chapter title on one, so the page itself carries the distinction and no rule has to name a size.
///
/// **This is what the first writing was missing.** Measured over four chapters of *Science of Everyday Things*, the
/// rule that ranked every distinct size above the body put a chapter whose opening page prints a larger size than
/// its own title **four levels deep** — pages 33–48 carry 28.0, 24.0, 20.3, 13.5 and 12.0 and every section head
/// landed below level 4. Counting the pages a size appears on separates them without naming any of them.
pub fn recurring(pages: &[&[Line]], body: f64) -> Ranks {
    let mut seen: BTreeMap<i64, usize> = BTreeMap::new();

    for lines in pages {
        // A size counts once per page, so a heading printed forty times on one page is one appearance and not forty.
        let mut on_page: Vec<i64> = lines
            .iter()
            .map(|line| line.size)
            .filter(|size| *size > body)
            .map(|size| (size * 100.0).round() as i64)
            .collect();
        on_page.sort_unstable();
        on_page.dedup();

        for size in on_page {
            *seen.entry(size).or_insert(0) += 1;
        }
    }

    let mut repeated: Vec<f64> = seen.into_iter().filter(|(_, pages)| *pages > 1).map(|(size, _)| size as f64 / 100.0).collect();
    repeated.sort_by(|left, right| right.total_cmp(left));
    repeated
}

/// **The size the chapter's own title is set at** — the largest size its **opening page** prints.
///
/// **This is what chapter 5 was missing, and the measurement is the reason.** Pages 33–48 carry 28.0 on page 40 four
/// times and 20.3 on page 43 once: display type for a list of essay titles and a display line, neither of them a
/// structural heading, and both above the body. A rule that ranked every distinct size took the top level for them
/// and put the chapter's own section heads below it. The opening page settles which size is the title — page 33
/// prints 24.0 — and every one-off size that is not it is display type and not a heading.
#[must_use]
pub fn title_size(pages: &[&[Line]]) -> Option<f64> {
    pages
        .first()
        .map(|opening| opening.iter().map(|line| line.size).fold(0.0, f64::max))
        .filter(|size| *size > 0.0)
}

/// **The ranks a chapter's headings sit in, with the chapter's own title taken out.**
///
/// **The title is not a rank, and the measurement is why.** Pages 33–48 print the title size on **two** pages, so it
/// repeats — and left in the ranks it pushed every section head one level down and every sub-heading two, measured
/// as **0** at level two and **19** at level four and deeper. Taking the title out leaves the section heads at two
/// and the sub-headings at three, and the one-off display sizes outside the ladder entirely.
#[must_use]
pub fn ladder(pages: &[&[Line]], body: f64) -> Ranks {
    let title = title_size(pages);
    recurring(pages, body)
        .into_iter()
        .filter(|rank| title.is_none_or(|printed| (printed - *rank).abs() > 0.005))
        .collect()
}

/// **How deep a size sits**, and `None` where it is not a heading at all.
///
/// The level is the size's rank among the sizes above the body: the largest is level one, which is `=`, and the next
/// is two. A size **at or below the body** is not a heading, because a caption and a lead-in are both smaller than
/// the text they sit under and ranking them would promote both.
#[must_use]
pub fn level(size: f64, body: f64, ranks: &Ranks, title: Option<f64>) -> Option<usize> {
    if size <= body {
        return None;
    }

    // **The chapter's own title is the top level, and it is the opening page's own largest size.**
    let same = |other: f64, size: f64| (other - size).abs() <= 0.005;

    if title.is_some_and(|printed| same(printed, size)) {
        return Some(1);
    }

    // **A size that repeats across the chapter's pages is a section head**, and its level is the count of the
    // repeating sizes above it, starting at two. The count reads the same whatever sizes the chapter carries, which
    // is what makes this a rule and not a table.
    let repeats = ranks.iter().any(|rank| same(*rank, size));
    let greater = ranks.iter().filter(|rank| (*rank - size) > 0.005).count();

    match repeats {
        true => Some(greater + 2),
        // **No title was read, so the caller has no opening page to go by** and the largest size takes the top
        // level — the reading a single page carries, which ranks its own heads one level too deep. **A title was
        // read and this is not it**, and the size is display type: a list of essay titles, a pull quote, or a page
        // the chapter's own map does not open on.
        false => title.map_or(Some(1), |_| None),
    }
}

/// **How deep a title the page wrapped over its lines sits** (task `00387`).
///
/// Two, and both halves are measured. [`level`] answers `None` for a display size outside the chapter's own ladder,
/// so a wrapped title arrives with **no depth of its own** — the run is read by [`super::lines::is_a_title`] and
/// written at the depth the chapter's **section heads** take, which [`ladder`] leaves them at once the chapter's own
/// title is out of the ranks.
///
/// **One would be dropped, and the test is the reason.** [`super::topics`]' `Block::is_topic` opens at **two** and
/// up, so a level-one heading inside a chapter body never reaches retrieval — the title would be written and then
/// cut away. Two is the shallowest level the topic cut reads.
pub const SECTION_HEAD_LEVEL: usize = 2;

/// **Whether a size is a lead-in inside a paragraph** rather than a heading or a caption.
///
/// A lead-in is set **just below** the body — 9.0 against 10.0 on this book — and carries the paragraph's own case
/// rules, so it reads as prose and is written as `*TEXT.*`. A caption is set well below it — 6.0 — and belongs to a
/// figure, so [`super::captions`] owns it and this answers `false` for one.
///
/// **The bar is measured on the page, and the first writing of it was wrong.** A lead-in is set **0.5 to 1.0** below
/// the body — 9.5 and 9.0 against 10.0 — and this book's captions are set **2.0** below it. A bar at 2.0 therefore
/// took the caption for a lead-in, which page 29's own lines show: its caption lines came out as lead-ins. The bar is
/// set at **1.5**, half a point clear of the deepest lead-in and half a point clear of the shallowest caption.
pub const LEAD_IN_DEPTH: f64 = 1.5;

#[must_use]
pub fn run_in(size: f64, body: f64) -> bool {
    body - size <= LEAD_IN_DEPTH && body - size > 0.0
}

/// **How deep a title sits on the page**, located by its own words.
///
/// The cut reads a page's text and the page reports its sizes by line, so the two are joined on the **title's
/// words** — the comparison `headings::promote` already uses, spaces taken out on both sides, because a spaced
/// capital run and its plain form reduce to the same characters. `None` where the page prints no such line, and
/// the caller keeps its own answer rather than guessing a depth.
#[must_use]
pub fn depth(page: &extract::PageText, title: &str, body: f64, ladder: &Ranks, printed: Option<f64>) -> Option<usize> {
    let wanted: String = title.chars().filter(|character| !character.is_whitespace()).collect();
    if wanted.is_empty() {
        return None;
    }

    page.spans.iter().find_map(|line| {
        let shown: String = line.iter().map(|span| span.text.as_str()).collect::<String>();
        let compared: String = shown.chars().filter(|character| !character.is_whitespace()).collect();
        let size = line.iter().map(|span| span.size).fold(0.0, f64::max);

        compared
            .to_lowercase()
            .contains(&wanted.to_lowercase())
            .then(|| level(size, body, ladder, printed))
            .flatten()
    })
}

/// **The AsciiDoc level a size takes**, for a writer that has no use for a rank.
///
/// `Some(1)` is the chapter title and `None` is anything the page sets at or below its own body text.
#[must_use]
pub fn heading_level(size: f64, body: f64, ranks: &Ranks, title: Option<f64>) -> Option<usize> {
    level(size, body, ranks, title)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line, as the page's own reading reports it. The count is the reader's own, and the rule reads nothing
    /// else off a line — so a test writes the length it means and not a string.
    const NO_TITLE: Option<f64> = None;

    /// The chapter's own title, which every fixture below sets at the size its opening page prints.
    const TITLE: Option<f64> = Some(24.0);

    fn line(size: f64, text: &str) -> Line {
        Line { size, chars: text.chars().count() }
    }

    /// The body the two measured depths were taken against.
    fn body_of() -> f64 {
        10.0
    }

    /// This book's own sizes, measured on the pages the hand cut was made against.
    fn page() -> Vec<Line> {
        vec![
            line(24.0, "Density and Volume"),
            line(13.5, "C O N C E P T"),
            line(12.0, "Measuring Volume"),
            line(10.0, "What about the volume of a solid that is irregular in shape?"),
            line(10.0, "Some irregularly shaped objects, such as a scooter, consist of one"),
            line(9.0, "HOW A STEEL SHIP FLOATS ON WATER."),
            line(8.5, "Density. The mass per unit volume of a substance."),
            line(6.0, "SINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME"),
        ]
    }

    #[test]
    fn the_body_size_is_the_one_the_most_text_is_set_at() {
        // Two lines of body text carry more characters than any heading, so 10.0 is the body and not 24.0.
        assert_eq!(body_size(page().iter()), 10.0);
        assert_eq!(body_size(std::iter::empty()), 0.0, "a page with no text answers nothing");
    }

    #[test]
    fn the_body_is_weighted_by_length_and_not_by_the_number_of_lines() {
        // Three headings and one long paragraph: the paragraph carries more text than all three headings between
        // them, so the body is the paragraph's size and not a heading's.
        let lines = [line(24.0, "Title"), line(13.5, "CONCEPT"), line(12.0, "Mass"), line(10.0, &"x".repeat(200))];

        assert_eq!(body_size(lines.iter()), 10.0);
    }

    /// A page as *A Selection of Poetry by Rumi* prints it — the book measured at **1.0** distinct sizes on a median
    /// page, with **33** of **33** pages inside the limit.
    fn printed_page() -> Vec<Line> {
        vec![
            line(14.0, "This World Which Is Made of Our Love for"),
            line(14.0, "Same Body — In the Arms of the Beloved"),
            line(12.0, "A Selection of Poetry by Rumi"),
        ]
    }

    /// A page as the scanned Britannica reads it: `count` sizes scattered over tenths of a point, the reading that
    /// comes back at a median **36.0** on those volumes.
    fn scanned_page(count: usize) -> Vec<Line> {
        (0..count)
            .map(|index| line(3.0 + index as f64 / 10.0, "of Russia, was born at Tsarskoye Selo"))
            .collect()
    }

    #[test]
    fn a_page_carries_only_the_sizes_it_sets_type_at() {
        assert_eq!(sizes_on_page(&printed_page()), 2, "the title and the body, Rumi's page");
        assert_eq!(sizes_on_page(&[line(10.0, ""), line(10.0, "")]), 0, "a blank line prints no type");
    }

    #[test]
    fn a_printed_chapter_carries_a_readable_scale_and_a_scanned_one_does_not() {
        let printed = printed_page();
        assert!(scaled(&[printed.as_slice()]), "Rumi, 33 of 33 pages inside the limit");

        let scattered = scanned_page(40);
        assert!(!scaled(&[scattered.as_slice()]), "the scanned volumes, none of 120 pages inside it");

        let blank = vec![line(0.0, "")];
        assert!(!scaled(&[blank.as_slice()]), "the scan with no text layer carries no type at all");
    }

    #[test]
    fn the_limit_is_where_a_page_stops_counting_as_a_scale() {
        let at_limit: Vec<Line> = (0..SCALE_LIMIT).map(|index| line(10.0 + index as f64, "x")).collect();
        let over: Vec<Line> = (0..=SCALE_LIMIT).map(|index| line(10.0 + index as f64, "x")).collect();

        assert!(scaled(&[at_limit.as_slice()]), "exactly the limit still counts");
        assert!(!scaled(&[over.as_slice()]), "one size over the limit does not");
    }

    #[test]
    fn the_ranks_are_the_sizes_above_the_body_and_nothing_else() {
        let body = body_size(page().iter());
        let ranks = ranks(page().iter(), body);

        assert_eq!(ranks, vec![24.0, 13.5, 12.0], "the three heading sizes, largest first");
    }

    /// Four pages of one chapter, as the book prints it: the title on the opening page, the section heads on the
    /// pages after it, and a sub-heading on two of them. Every head appears on more than one page but the title.
    fn chapter() -> Vec<Vec<Line>> {
        vec![
            vec![line(24.0, "Density and Volume"), line(10.0, &"x".repeat(200))],
            vec![line(13.5, "CONCEPT"), line(10.0, &"y".repeat(200))],
            vec![line(13.5, "HOW IT WORKS"), line(12.0, "Measuring Volume"), line(10.0, &"z".repeat(200))],
            vec![line(12.0, "Buoyancy"), line(10.0, &"w".repeat(200))],
        ]
    }

    #[test]
    fn a_chapter_puts_its_title_above_its_section_heads_and_its_sub_headings_under_them() {
        let pages = chapter();
        let body = body_size(pages.iter().flat_map(|lines| lines.iter()));
        let repeated = recurring(&pages.iter().map(Vec::as_slice).collect::<Vec<&[Line]>>(), body);

        assert_eq!(repeated, vec![13.5, 12.0], "the heads repeat across the chapter and the title does not");
        assert_eq!(level(24.0, body, &repeated, TITLE), Some(1), "the chapter title is the top level");
        assert_eq!(level(13.5, body, &repeated, TITLE), Some(2), "the spaced capitals sit under it");
        assert_eq!(level(12.0, body, &repeated, TITLE), Some(3), "the sub-headings sit under those");
    }

    #[test]
    fn a_heading_printed_on_two_pages_repeats_and_one_on_a_single_page_does_not() {
        let pages = [
            vec![line(13.5, "CONCEPT"), line(10.0, &"x".repeat(50))],
            vec![line(13.5, "HOW IT WORKS"), line(10.0, &"y".repeat(50))],
        ];

        let repeated = recurring(&pages.iter().map(Vec::as_slice).collect::<Vec<&[Line]>>(), 10.0);

        assert_eq!(repeated, vec![13.5], "the head is on two pages, so it repeats");
        assert_eq!(level(13.5, 10.0, &repeated, TITLE), Some(2), "and it ranks under the chapter's title");
    }

    #[test]
    fn the_title_is_taken_out_of_the_ranks_and_a_one_off_display_size_is_not_a_heading() {
        // Pages 33-48 as the book prints them: the title on two pages, four display lines at 28.0 on page 40 and one
        // at 20.3 on page 43, neither of them a structural heading.
        let pages = [
            vec![line(24.0, "Energy and Mass"), line(13.5, "CONCEPT"), line(10.0, &"x".repeat(200))].into_iter().collect::<Vec<Line>>(),
            vec![line(24.0, "Energy and Mass"), line(13.5, "HOW IT WORKS"), line(10.0, &"y".repeat(200))].into_iter().collect::<Vec<Line>>(),
            vec![line(28.0, "SIMPLE MACHINES"), line(28.0, "ENERGY"), line(10.0, &"z".repeat(200))].into_iter().collect::<Vec<Line>>(),
            vec![line(20.3, "a display line"), line(10.0, &"w".repeat(200))].into_iter().collect::<Vec<Line>>(),
        ];
        let slices: Vec<&[Line]> = pages.iter().map(Vec::as_slice).collect();

        let ranks = ladder(&slices, 10.0);
        let title = title_size(&slices);

        assert_eq!(title, Some(24.0), "the opening page's own largest size is the title");
        assert_eq!(ranks, vec![13.5], "the title is not a rank and the display sizes do not repeat");
        assert_eq!(level(24.0, 10.0, &ranks, title), Some(1), "the title is the top level");
        assert_eq!(level(13.5, 10.0, &ranks, title), Some(2), "the section head sits under it");
        assert_eq!(level(28.0, 10.0, &ranks, title), None, "display type for a list is not a heading");
        assert_eq!(level(20.3, 10.0, &ranks, title), None, "a display line is not a heading");
    }

    #[test]
    fn the_body_text_and_everything_below_it_are_not_headings() {
        let body = body_size(page().iter());
        let ranks = ranks(page().iter(), body);

        for size in [10.0, 9.0, 8.5, 6.0] {
            assert_eq!(level(size, body, &ranks, TITLE), None, "{size} is set at or below the body, so it is not a heading");
        }
    }

    /// **The wrapped title sits where the chapter's own section heads sit** (task `00387`). The constant is not
    /// asserted against itself: it is asserted against the level the measured ladder gives a section head, so the two
    /// move together or the test fails.
    #[test]
    fn a_section_head_sits_at_the_depth_a_wrapped_title_is_written_at() {
        let pages = chapter();
        let body = body_size(pages.iter().flat_map(|lines| lines.iter()));
        let slices: Vec<&[Line]> = pages.iter().map(Vec::as_slice).collect();

        assert_eq!(
            level(13.5, body, &ladder(&slices, body), title_size(&slices)),
            Some(SECTION_HEAD_LEVEL),
            "the section head is at the level a wrapped title takes, so the two cannot drift apart"
        );
    }

    #[test]
    fn a_lead_in_is_prose_and_a_caption_belongs_to_its_figure() {
        assert!(run_in(9.0, 10.0), "9.0 against a 10.0 body is a lead-in");
        assert!(!run_in(6.0, 10.0), "6.0 is a caption and not prose");
        assert!(!run_in(10.0, 10.0), "the body itself is neither");
        assert!(!run_in(24.0, 10.0), "a heading is not a lead-in");
    }

    #[test]
    fn the_bar_separates_the_two_measured_cases_with_room_on_each_side() {
        assert!(run_in(9.0, 10.0), "9.0 is 1.0 below the body and is a lead-in");
        assert!(run_in(9.5, 10.0), "9.5 is 0.5 below the body and is a lead-in");
        assert!(!run_in(8.0, 10.0), "8.0 is 2.0 below the body and is a caption, which page 29 measures");
        // The bar itself is stated at the two measured depths above, so no constant is asserted against itself.
        let body = body_of();
        assert!(run_in(body - 1.0, body), "the shallowest measured lead-in sits inside the bar");
        assert!(!run_in(body - 2.0, body), "the shallowest measured caption sits outside it");
    }

    /// Page 29 read alone: no chapter title on it, so its own largest head would rank at the top.
    fn page_twenty_nine() -> Vec<Line> {
        vec![line(13.5, "REAL-LIFE"), line(12.0, "Measuring Volume"), line(10.0, "What about the volume?"), line(8.0, "SINCE SCIENTISTS")]
    }

    /// The chapter's opening page, which carries the title at 24.0.
    fn opening_page() -> Vec<Line> {
        vec![line(24.0, "Density and Volume"), line(10.0, &"x".repeat(200))]
    }

    #[test]
    fn a_page_read_alone_has_nothing_to_rank_under_and_takes_its_largest_head_for_the_title() {
        let alone = page_twenty_nine();
        let body = body_size(alone.iter());
        let repeated = recurring(&[alone.as_slice()], body);

        // Read alone, no size appears on more than one page, so nothing repeats and the largest head is taken for the
        // chapter's own title. That is one level too deep for a head that is not the title, which is the measurement
        // the chapter reading fixes.
        assert_eq!(level(13.5, body, &repeated, NO_TITLE), Some(1), "read alone the page's largest head takes the top level");
    }

    #[test]
    fn the_same_page_read_with_its_chapter_puts_the_section_head_one_level_down() {
        let opening = opening_page();
        let page = page_twenty_nine();
        let _ = page;

        // The opening page carries the title and the second carries two heads, so both repeat across the chapter.
        let pooled: Vec<Vec<Line>> = vec![
            opening,
            vec![line(13.5, "REAL-LIFE"), line(12.0, "Measuring Volume"), line(10.0, &"q".repeat(200))],
            vec![line(13.5, "APPLICATIONS"), line(12.0, "Finding the Volume"), line(10.0, &"r".repeat(200))],
        ];
        let body = body_size(pooled.iter().flat_map(|lines| lines.iter()));
        let repeated = recurring(&pooled.iter().map(Vec::as_slice).collect::<Vec<&[Line]>>(), body);

        assert_eq!(body, 10.0, "the chapter's own body size, got {body}");
        assert_eq!(level(24.0, body, &repeated, TITLE), Some(1), "the chapter title is the top level");
        assert_eq!(level(13.5, body, &repeated, TITLE), Some(2), "the section head sits under it");
        assert_eq!(level(12.0, body, &repeated, TITLE), Some(3), "the sub-heading sits under it");
    }
}