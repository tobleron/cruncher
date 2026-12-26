//! Outline entries turned into physical page ranges (task 00249, step 6).
//!
//! Ported from `_python_scripts/processing/crunch.py`:
//!
//! - `extract_pdf_pages_from_outline` (line 516) — the outline leg. The contract's
//!   [`OutlineEntry::page`] is **0-based** (`crates/extract/src/engine/outline.rs`), and the
//!   reference works 1-based, so every page here is `entry.page + 1`.
//! - `_fallback_pdf_page_groups` (line 294) — the unstructured leg, grouping physical pages
//!   toward `DATA_CRUNCHER_PDF_FALLBACK_CHARS` (2000 default, floor 1000).
//!
//! Three rules the reference carries and a re-implementation would lose:
//!
//! - **Several outline destinations can land on one physical page.** Page-level extraction
//!   cannot separate their text, so they are grouped into one entry whose `outline_headings`
//!   lists them, and the level becomes the smallest — the entry is then one chunk, and the
//!   map says so in its warnings.
//! - **A front-matter entry is inserted** when the first heading starts past page 1, so every
//!   physical page belongs to some entry.
//! - **Ranges run to the next start**, and the last entry runs to the document's last page.
//!   Nothing is inferred beyond the physical pages the document has.

use crate::OutlineEntry;

/// One map entry: a chunk's title and the physical pages it covers, 1-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapEntry {
    pub title: String,
    pub level: i32,
    pub start_page: u32,
    pub end_page: u32,
    /// Every outline heading that starts on this page. More than one means the text is
    /// grouped, which the map reports as a warning.
    pub outline_headings: Vec<String>,
}

impl MapEntry {
    /// The `"13-24"` range the archive's `map.yaml` carries.
    pub fn page_range(&self) -> String {
        format!("{}-{}", self.start_page, self.end_page)
    }
}

/// The outline leg: one entry per distinct physical start page, in page order.
pub fn from_outline(outline: &[OutlineEntry], total_pages: u32) -> Vec<MapEntry> {
    let mut positioned: Vec<(u32, i32, String)> = outline
        .iter()
        .map(|entry| (entry.page.max(0) as u32 + 1, entry.level, entry.title.clone()))
        .collect();
    // The reference sorts by page before grouping, so an outline that is not in page order
    // still produces one entry per start page rather than one per bookmark.
    positioned.sort_by_key(|positioned| positioned.0);

    let mut grouped: Vec<MapEntry> = Vec::new();
    for (page, level, title) in positioned {
        match grouped.last_mut() {
            Some(last) if last.start_page == page => {
                last.outline_headings.push(title);
                last.level = last.level.min(level);
            }
            _ => grouped.push(MapEntry {
                title: title.clone(),
                level,
                start_page: page,
                end_page: page,
                outline_headings: vec![title],
            }),
        }
    }

    if grouped.first().is_some_and(|entry| entry.start_page > 1) {
        grouped.insert(
            0,
            MapEntry {
                title: "Front matter".to_string(),
                level: 0,
                start_page: 1,
                end_page: grouped[0].start_page - 1,
                outline_headings: Vec::new(),
            },
        );
    }

    // Ranges run to the next distinct start page; the last runs to the document's last page.
    // The starts are read out first so the mutation below does not borrow the vector twice.
    let starts: Vec<u32> = grouped.iter().map(|entry| entry.start_page).collect();
    for (index, entry) in grouped.iter_mut().enumerate() {
        entry.end_page = match starts.get(index + 1) {
            Some(next) => next.saturating_sub(1),
            None => total_pages.max(entry.start_page),
        };
    }

    grouped
}

/// The unstructured leg: physical pages grouped toward a character target.
///
/// `pages` is `(physical page, text)` in order. A group is flushed when the next page would
/// carry it past the target, so **a page is never split** and a group can exceed the target —
/// the same bound `AGENTS.md` → *Chunking Strategy* records for the chunker.
///
/// **This is the second of the two fallback legs**, and it has to break on the same pages as
/// `crates/chunk`'s `page_groups`: this one decides `page_groups` and supplies the entries the
/// printed-contents cross-check reads (`engine/mod.rs` → `structure_of`), the other produces the
/// ranges `map.yaml` records. Two signals close a group, strongest first — **a blank page**, which
/// ends the group before it is added, and **the character target**. The size counted is the
/// trimmed one on both legs, for the same reason (`00278`).
pub fn fallback_groups(pages: &[(u32, String)], target_chars: usize) -> Vec<MapEntry> {
    let target = target_chars.max(1000);
    let mut entries: Vec<MapEntry> = Vec::new();
    let mut group: Vec<(u32, usize)> = Vec::new();
    let mut carried = 0usize;

    let flush = |group: &Vec<(u32, usize)>, into: &mut Vec<MapEntry>| {
        let (Some(&first), Some(&last)) = (group.first(), group.last()) else { return };
        into.push(MapEntry {
            title: format!("Unstructured pages {}-{}", first.0, last.0),
            level: 0,
            start_page: first.0,
            end_page: last.0,
            outline_headings: Vec::new(),
        });
    };

    for (page, text) in pages {
        let size = text.trim().chars().count();

        // The blank page opens the next group rather than joining this one, so it is never
        // absorbed into a group that then has to be named after pages it barely holds.
        if !group.is_empty() && size < crate::BLANK_PAGE_CHARS {
            flush(&group, &mut entries);
            group.clear();
            carried = 0;
        }
        if !group.is_empty() && carried + size > target {
            flush(&group, &mut entries);
            group.clear();
            carried = 0;
        }
        group.push((*page, size));
        carried += size;
    }
    flush(&group, &mut entries);

    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(level: i32, title: &str, page: i32) -> OutlineEntry {
        OutlineEntry { level, title: title.to_string(), page }
    }

    #[test]
    fn the_contract_page_is_read_as_one_based() {
        let entries = from_outline(&[entry(1, "Chapter One", 0)], 10);
        assert_eq!(entries[0].start_page, 1);
        assert_eq!(entries[0].end_page, 10, "the last entry runs to the document's last page");
        assert_eq!(entries[0].page_range(), "1-10");
    }

    #[test]
    fn two_headings_on_one_page_are_grouped_into_one_entry() {
        let entries = from_outline(
            &[entry(1, "Chapter One", 4), entry(2, "The River", 4), entry(1, "Chapter Two", 9)],
            20,
        );
        assert_eq!(entries.len(), 3, "front matter, the grouped page, and the last entry");
        assert_eq!(entries[0].title, "Front matter", "the first heading is past page 1");
        assert_eq!(entries[0].end_page, 4);
        assert_eq!(entries[1].outline_headings, vec!["Chapter One".to_string(), "The River".to_string()]);
        assert_eq!(entries[1].level, 1, "the smallest level is kept");
        assert_eq!(entries[1].page_range(), "5-9");
        assert_eq!(entries[0].page_range(), "1-4");
    }

    #[test]
    fn an_outline_that_is_not_in_page_order_is_sorted_before_grouping() {
        let entries = from_outline(&[entry(1, "Later", 8), entry(1, "First", 2)], 20);
        // Front matter, then the first heading's page, then the later one — 0-based pages 2 and 8
        // are physical pages 3 and 9.
        assert_eq!(entries.iter().map(|entry| entry.start_page).collect::<Vec<_>>(), vec![1, 3, 9]);
        assert_eq!(entries[0].title, "Front matter");
        assert_eq!(entries[1].title, "First");
    }

    #[test]
    fn an_empty_outline_has_no_entries() {
        assert!(from_outline(&[], 12).is_empty());
    }

    #[test]
    fn a_group_is_flushed_when_the_next_page_would_carry_it_past_the_target() {
        let pages: Vec<(u32, String)> = (1..=5).map(|page| (page, "x".repeat(900))).collect();
        let entries = fallback_groups(&pages, 2000);
        // 900 + 900 = 1800 fits; the third page would carry it to 2700, so it starts a new group,
        // which then holds two more pages before the fifth would carry it past the target.
        assert_eq!(entries.len(), 3);
        assert_eq!((entries[0].start_page, entries[0].end_page), (1, 2));
        assert_eq!((entries[1].start_page, entries[1].end_page), (3, 4));
        assert_eq!((entries[2].start_page, entries[2].end_page), (5, 5));
    }

    #[test]
    fn a_single_page_bigger_than_the_target_is_never_split() {
        let pages = vec![(1u32, "x".repeat(5000))];
        let entries = fallback_groups(&pages, 2000);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].page_range(), "1-1");
    }

    #[test]
    fn the_target_never_falls_below_the_floor() {
        let pages = vec![(1u32, "x".repeat(50)), (2u32, "x".repeat(50))];
        assert_eq!(fallback_groups(&pages, 1).len(), 1, "a target below 1000 is raised to it");
    }
}