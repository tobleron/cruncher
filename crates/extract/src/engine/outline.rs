//! The outline leg: bookmarks turned into the contract's `[level, title, page]` entries
//! (task 00249, step 3).
//!
//! The rules are the reference's, not new ones — `_python_scripts/processing/crunch.py`'s
//! `extract_pdf_outline` (line 198) builds its entries as
//!
//! ```python
//! [(row[0], str(row[1]), int(row[2]) - 1)
//!  for row in toc if len(row) >= 3 and isinstance(row[2], (int, float))
//!  and 1 <= int(row[2]) <= page_count]
//! ```
//!
//! which is three facts this module reproduces:
//!
//! - **the level is 1-based.** PyMuPDF's `get_toc()` numbers the top level `1`; Pdfium's
//!   bookmark tree numbers a top-level bookmark `0` (its parent is `None`). So the level
//!   is the depth **plus one**. Measured against the oracle: Alice's probe levels
//!   0/1/1 are the oracle's 1/2/2, and *The Robots' Rebellion*'s all-`0` probe is the
//!   oracle's all-`1`.
//! - **the page is 0-based.** `row[2] - 1`, which is what `crates/chunk`'s structure pass
//!   reads (`structure.rs:from_outline` adds 1 back).
//! - **a bookmark outside the document is dropped.** `1 <= row[2] <= page_count` on the
//!   1-based value is the 0-based `0 <= page < page_count`. This is what removes the
//!   entries with no destination at all — Pdfium reports `-1` for those, and the library
//!   carries bookmarks that are links rather than chapters (`"davidicke.com"`,
//!   `"bridgeoflove.com"` in Alice).
//!
//! What is **not** here is the reference's second leg — `_validate_outline_destinations`
//! (line 254) rejects a bookmark whose title has no nearby text evidence, and
//! `_detect_major_pdf_sections` appends chapter starts the embedded outline misses. Those
//! are the *detection* leg, and step 2's table shows the counts they account for: Bloodlines
//! 0 embedded against 23 in the oracle, Alice 4 against 4 with one title differing. Porting
//! them needs the page text the validation reads, which is the next step's work, not this
//! module's.

use crate::OutlineEntry;

/// One bookmark as the engine reads it off a Pdfium document.
///
/// `depth` is the ancestor count, so a top-level bookmark is `0`; `page` is `None` when the
/// bookmark has no destination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkRecord {
    pub depth: i32,
    pub title: String,
    pub page: Option<u32>,
}

/// The contract's outline entries, in the order the bookmarks were walked.
pub fn from_bookmarks(records: &[BookmarkRecord], page_count: u32) -> Vec<OutlineEntry> {
    records
        .iter()
        .filter_map(|record| {
            let page = record.page?;
            // `1 <= row[2] <= page_count`, read on the 0-based value: the last page is
            // `page_count - 1`, so anything at or past it is outside the document.
            (page < page_count).then_some(OutlineEntry {
                level: record.depth + 1,
                title: record.title.clone(),
                page: page as i32,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(depth: i32, title: &str, page: Option<u32>) -> BookmarkRecord {
        BookmarkRecord { depth, title: title.to_string(), page }
    }

    #[test]
    fn a_top_level_bookmark_is_level_one_not_level_zero() {
        // The measured pair: probe 0 → oracle 1 for every entry of The Robots' Rebellion.
        let entries = from_bookmarks(&[record(0, "Chapter One", Some(3))], 100);
        assert_eq!(entries[0], OutlineEntry { level: 1, title: "Chapter One".into(), page: 3 });
    }

    #[test]
    fn a_nested_bookmark_carries_its_depth_plus_one() {
        // Alice: probe 0/1/1 → oracle 1/2/2.
        let entries = from_bookmarks(
            &[record(0, "Alice", Some(0)), record(1, "The pool", Some(4)), record(1, "Down", Some(9))],
            26,
        );
        assert_eq!(
            entries,
            vec![
                OutlineEntry { level: 1, title: "Alice".into(), page: 0 },
                OutlineEntry { level: 2, title: "The pool".into(), page: 4 },
                OutlineEntry { level: 2, title: "Down".into(), page: 9 },
            ]
        );
    }

    #[test]
    fn a_bookmark_with_no_destination_is_dropped() {
        // The library's own: `"davidicke.com"` and `"bridgeoflove.com"` are links, and
        // Pdfium reports `-1` for a bookmark with no page.
        let entries = from_bookmarks(&[record(0, "Chapter One", Some(2)), record(0, "davidicke.com", None)], 26);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "Chapter One");
    }

    #[test]
    fn a_bookmark_past_the_last_page_is_dropped() {
        let entries = from_bookmarks(&[record(0, "Cover", Some(0)), record(0, "Back", Some(26))], 26);
        assert_eq!(entries.len(), 1, "page 26 of a 26-page book is outside it");
        assert_eq!(entries[0].page, 0);
    }

    #[test]
    fn a_bookmark_on_the_last_page_is_kept() {
        let entries = from_bookmarks(&[record(0, "Appendix", Some(25))], 26);
        assert_eq!(entries.len(), 1);
    }

    #[test]
    fn an_empty_document_yields_no_entries() {
        assert!(from_bookmarks(&[record(0, "Only", Some(0))], 0).is_empty());
        assert!(from_bookmarks(&[], 100).is_empty());
    }

    #[test]
    fn the_order_the_bookmarks_were_walked_survives() {
        // No sorting here: the reference keeps `get_toc()`'s document order, and so does
        // this — `crates/chunk`'s structure pass sorts by page itself.
        let entries = from_bookmarks(&[record(0, "B", Some(9)), record(0, "A", Some(2))], 26);
        assert_eq!(entries.iter().map(|entry| &entry.title).collect::<Vec<_>>(), vec!["B", "A"]);
    }
}