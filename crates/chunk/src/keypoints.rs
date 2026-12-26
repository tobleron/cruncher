//! **The keypoint set a document carries beyond its own outline** (task `00294`).
//!
//! The reader's item 10: *"To generate from 50 to 100 keypoint topics aside from the topics extracted from the
//! index so the user can actually have insight about what to chat about when they need to dive deeper."*
//!
//! ## What "the topics extracted from the index" are
//!
//! The entry already carries generated topic sets, so the phrase is settled by measurement and not by guess. Four
//! exist and three are at a finer grain than a document:
//!
//! | set | grain | where |
//! |---|---|---|
//! | the outline | **document** | `map.yaml`'s entries, `crates/chunk/src/map.rs` |
//! | topics | chapter | `topics_of` — **1 287** over the reference book, **348** placed on a page |
//! | tags | document | the book's own repeated vocabulary, `tags.rs` |
//! | generated names | paragraph | `crates/cli/src/topics.rs`, capped at **12** per stretch |
//!
//! The keypoint set is the **fourth** and the only one whose unit is the document, so the duplicate test is
//! against the **outline's own titles** and nothing else. A keypoint restates a chapter's subject at a coarser
//! grain, and the chapter-level topics already name it — comparing against those **1 287** would mark almost
//! every keypoint a duplicate and the measure would say nothing.
//!
//! ## The count is a target with a measured floor
//!
//! **50–100 is the reader's number and the floor is what a book yields, not a promise.** The precedent for the honest
//! answer on placement is [`crate::topics`], which measured that falling an unplaced page back to the chapter's first
//! page made `map.yaml` run **19 456 → 302 784 bytes** with **16 026** page lines. So an unplaced keypoint keeps
//! [`Keypoint::start_page`] as `None` and [`grounding`] counts it apart rather than repairing it.

use crate::verify::past_marker;

/// **The reader's lower bound** — `00294`: *"from 50 to 100 keypoint topics"*. A book that yields fewer is reported
/// with the number it yielded rather than padded to the bound.
pub const TARGET_MIN: usize = 50;

/// **The reader's upper bound**, same source. A book that yields more is reported with the number it yielded; the
/// bar is a band and not a cap, because the count is a measure of the book and not a quota.
pub const TARGET_MAX: usize = 100;

/// **The field separator** one keypoint line carries. A pipe cannot appear in a title the endpoint was asked for,
/// and a comma can.
pub const SEPARATOR: char = '|';

/// **The placeholder for a page the endpoint did not place**, the same word [`crate::verify::NONE`] carries — one
/// placeholder for both legs so a reader meets one word rather than two.
pub const NONE: &str = "none";

/// **One keypoint** — a subject the book turns on, with the pages it belongs to and the chapter it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keypoint {
    /// The subject, in the words the endpoint returned, trimmed.
    pub title: String,
    /// **The page the keypoint opens on, and only when the endpoint put a page there.** `None` is the honest
    /// answer and [`grounding`] counts it apart, for the reason [`crate::topics`] measured.
    pub start_page: Option<u32>,
    /// The page it closes on, `None` wherever [`Self::start_page`] is `None`.
    pub end_page: Option<u32>,
    /// **The chapter it was generated from**, which is the grounding — a keypoint written free of a chapter's text
    /// has no page to be checked against.
    pub chapter: String,
}

impl Keypoint {
    /// **Does this keypoint's page range resolve in the original**, which is `00294`'s own verification: *"each with
    /// a page range that resolves in the original"*. An unplaced keypoint does not resolve, and an out-of-range one
    /// does not either — both are counted, not clamped.
    #[must_use]
    pub fn resolves(&self, page_count: u32) -> bool {
        match (self.start_page, self.end_page) {
            (Some(start), Some(end)) => start >= 1 && start <= page_count && end >= start && end <= page_count,
            (Some(start), None) => start >= 1 && start <= page_count,
            _ => false,
        }
    }
}

/// **One keypoint line out of the endpoint's answer** — `title|12-18`, `title|12` or `title|none|none`.
///
/// **The pages are one field and a range is a dash inside it**, not two fields: an endpoint asked for a page *range*
/// writes `12-18`, and a second page field would leave a model that wrote one field to guess which field it meant.
/// A single page carries no end, and [`Keypoint::resolves`] reads `Some(25)` with `None` as a range of one page.
///
/// **A label has to open the line**, the rule [`crate::verify::answer_of`] carries, so an answer that writes
/// `KEYPOINT: Density|12-18` keeps `KEYPOINT: Density` as its title rather than splitting on a word. A model that
/// numbers its lines (`3. Density|12-18`) still comes back with the content, because
/// [`crate::verify::past_marker`] strips a marker whose head parses as a number and leaves a dot inside a title
/// alone.
#[must_use]
pub fn parse(answer: &str, chapter: &str) -> Vec<Keypoint> {
    answer
        .lines()
        .map(past_marker)
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let mut fields = line.split(SEPARATOR).map(str::trim);
            let title = fields.next()?.to_string();
            if title.is_empty() {
                return None;
            }

            let (start, end) = range(fields.next());
            // **A keypoint with no title is not a keypoint**, and an end arriving with no start is the endpoint's
            // own error rather than something to repair silently. A range whose end precedes its start is left as
            // written, and [`Grounding::out_of_range`] counts it.
            if start.is_none() && end.is_some() {
                return None;
            }

            Some(Keypoint {
                title,
                start_page: start,
                end_page: end.filter(|_| start.is_some()),
                chapter: chapter.to_string(),
            })
        })
        .collect()
}

/// **A page field as a range or a single page** — `12-18` is two pages, `25` is one and carries no end, `none` is
/// unplaced. Anything unparseable reads as unplaced, which is the same honest answer `00294` gives a page the
/// endpoint did not place.
fn range(field: Option<&str>) -> (Option<u32>, Option<u32>) {
    let value = field.unwrap_or("").trim();

    if value.is_empty() || value.eq_ignore_ascii_case(NONE) {
        return (None, None);
    }

    match value.split_once('-') {
        Some((start, end)) => (number(start), number(end)),
        None => (number(value), None),
    }
}

fn number(field: &str) -> Option<u32> {
    field.trim().parse::<u32>().ok()
}

/// **How much of the generated set can be checked against the book** — `00294` step 4: *"how many traceable to a
/// page, how many duplicate the outline's own"*.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Grounding {
    /// How many the set carries.
    pub count: usize,
    /// **Traceable** — a page range that resolves in the original.
    pub traceable: usize,
    /// **Unplaced** — the endpoint gave no page, which is counted and not repaired.
    pub unplaced: usize,
    /// **Out of range** — a page the book does not have, or an end before the start.
    pub out_of_range: usize,
    /// **Duplicate of the outline's own** — the same title the book's index already prints.
    pub duplicated: usize,
    /// Does the count sit inside [`TARGET_MIN`]..=[`TARGET_MAX`].
    pub in_target: bool,
}

impl Grounding {
    /// **The share of the set that resolves**, per mille — the number the reader reads as "how much of this is
    /// checkable", and it is measured against the whole set and not against the placed part of it.
    #[must_use]
    pub fn traceable_per_mille(&self) -> u32 {
        if self.count == 0 {
            return 0;
        }

        (self.traceable * 1_000 / self.count) as u32
    }
}

/// **The set measured against the book and against the outline.**
///
/// `outline_titles` is `map.yaml`'s own titles, and the comparison is **case-insensitive on the trimmed title**
/// because the endpoint's copy of a heading differs from the printed one in case and not in wording.
#[must_use]
pub fn grounding(keypoints: &[Keypoint], page_count: u32, outline_titles: &[String]) -> Grounding {
    let outlines: Vec<String> = outline_titles.iter().map(|title| title.trim().to_lowercase()).collect();

    let mut result = Grounding {
        count: keypoints.len(),
        ..Default::default()
    };

    for keypoint in keypoints {
        match (keypoint.start_page, keypoint.end_page) {
            (None, _) => result.unplaced += 1,
            (Some(_), Some(_)) | (Some(_), None) if keypoint.resolves(page_count) => result.traceable += 1,
            (Some(_), _) => result.out_of_range += 1,
        }

        if outlines.iter().any(|title| title == &keypoint.title.trim().to_lowercase()) {
            result.duplicated += 1;
        }
    }

    result.in_target = (TARGET_MIN..=TARGET_MAX).contains(&result.count);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keypoint(title: &str, start: Option<u32>, end: Option<u32>) -> Keypoint {
        Keypoint {
            title: title.to_string(),
            start_page: start,
            end_page: end,
            chapter: "chapter".to_string(),
        }
    }

    #[test]
    fn one_line_is_one_keypoint_in_the_order_the_book_prints() {
        let answer = "Density and volume|12-18\nPressure at depth|19-24\nBuoyancy|25";
        let parsed = parse(answer, "chapter");

        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].title, "Density and volume");
        assert_eq!(parsed[0].start_page, Some(12));
        assert_eq!(parsed[0].end_page, Some(18));
        assert_eq!(parsed[2].end_page, None, "a single page keeps no end");
        assert!(parsed.iter().all(|keypoint| keypoint.chapter == "chapter"));
    }

    #[test]
    fn a_numbered_line_is_the_same_line() {
        let parsed = parse("3. Density and volume|12-18", "chapter");

        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "Density and volume", "the marker is not part of the title");
        assert_eq!(parsed[0].start_page, Some(12));
    }

    /// **The label stays in the title**, so a line that opens with one is read as a keypoint whose title carries the
    /// word rather than as a keypoint titled `KEYPOINT` — and the pipe still splits, because the label is not a
    /// separator.
    #[test]
    fn a_label_is_not_a_separator() {
        let parsed = parse("KEYPOINT: Density and volume|12-18", "chapter");

        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "KEYPOINT: Density and volume");
        assert_eq!(parsed[0].start_page, Some(12), "the page field is still read past the label");
    }

    #[test]
    fn none_is_an_unplaced_page_and_not_a_zero() {
        let parsed = parse("Density and volume|none|none", "chapter");

        assert_eq!(parsed[0].start_page, None);
        assert_eq!(parsed[0].end_page, None);
        assert!(!parsed[0].resolves(365), "an unplaced keypoint does not resolve");
    }

    #[test]
    fn a_range_off_the_book_is_measured_and_not_clamped() {
        let parsed = parse("Density and volume|400-410", "chapter");

        assert!(!parsed[0].resolves(365));
        let measured = grounding(&parsed, 365, &[]);
        assert_eq!(measured.out_of_range, 1);
        assert_eq!(measured.traceable, 0);
    }

    #[test]
    fn an_end_before_the_start_is_not_a_range() {
        let parsed = parse("Density and volume|20-12", "chapter");

        assert!(!parsed[0].resolves(365));
        assert_eq!(grounding(&parsed, 365, &[]).out_of_range, 1);
    }

    #[test]
    fn a_page_with_no_title_is_not_a_keypoint() {
        let parsed = parse("|12-18\nDensity and volume|12-18", "chapter");

        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "Density and volume");
    }

    #[test]
    fn a_keypoint_that_duplicates_the_outline_is_marked() {
        let outline = vec!["Density and Volume".to_string()];
        let parsed = parse("Density and volume|12-18", "chapter");

        assert_eq!(grounding(&parsed, 365, &outline).duplicated, 1, "the comparison is on the wording");
    }

    #[test]
    fn the_count_is_a_band_and_not_a_cap() {
        let below: Vec<Keypoint> = (0..49).map(|i| keypoint(&format!("t{i}"), Some(1), None)).collect();
        let at_min = grounding(&below, 365, &[]);
        assert_eq!(at_min.count, 49);
        assert!(!at_min.in_target);

        let at_target = grounding(&below.into_iter().chain([keypoint("t49", Some(1), None)]).collect::<Vec<_>>(), 365, &[]);
        assert!(at_target.in_target, "50 is the reader's lower bound and is inside the band");

        let over: Vec<Keypoint> = (0..101).map(|i| keypoint(&format!("t{i}"), Some(1), None)).collect();
        assert!(!grounding(&over, 365, &[]).in_target, "101 is over the band, not capped into it");
    }

    #[test]
    fn the_share_is_measured_over_the_whole_set() {
        let set = vec![
            keypoint("a", Some(1), Some(10)),
            keypoint("b", None, None),
            keypoint("c", Some(400), None),
        ];

        assert_eq!(grounding(&set, 365, &[]).traceable_per_mille(), 333);
    }
}