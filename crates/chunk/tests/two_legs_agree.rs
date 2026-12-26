//! The two fallback legs break on the same pages (task `00278`).
//!
//! There are two implementations of the unstructured leg and both are live:
//!
//! - `crates/extract` → `engine::map::fallback_groups`, reached from `engine/mod.rs` →
//!   `structure_of` when a document has no outline. It decides `page_groups` and supplies the
//!   entries the printed-contents cross-check reads.
//! - `crates/chunk` → `structure::page_groups`. It produces the ranges `map.yaml` records.
//!
//! Nothing in the product compares them, so a change to one and not the other is invisible until a
//! reader asks why the map and the warning disagree. `chunk_parity` would compare them against the
//! Python reference, and it is `#[ignore]`d; `ingest_parity` skips because its book is not in
//! `data/input/`. This is the check that runs.
//!
//! Run it with: `cargo test -p chunk --test two_legs_agree`

use chunk::structure;

/// The same pages, through both legs, as `"<start>-<end>"` ranges.
fn ranges(pages: &[(u32, String)], target: usize) -> (Vec<String>, Vec<String>) {
    let owned: Vec<(u32, String)> = pages.to_vec();
    let extract: Vec<String> = extract::engine::map::fallback_groups(&owned, target)
        .iter()
        .map(extract::engine::map::MapEntry::page_range)
        .collect();

    let borrowed: Vec<(u32, &str)> = pages.iter().map(|(page, text)| (*page, text.as_str())).collect();
    let chunk: Vec<String> = structure::page_groups(&borrowed, target)
        .iter()
        .map(|entry| entry.page_range.clone())
        .collect();

    (extract, chunk)
}

fn pages(spec: &[(u32, usize)]) -> Vec<(u32, String)> {
    spec.iter()
        .map(|&(page, chars)| (page, "x".repeat(chars)))
        .collect()
}

#[test]
fn a_book_under_the_target_is_one_group_on_both_legs() {
    let library = pages(&[(1, 900), (2, 900), (3, 100)]);
    let (extract, chunk) = ranges(&library, 2000);
    assert_eq!(extract, vec!["1-3".to_string()]);
    assert_eq!(chunk, extract, "the two legs disagree on a book that fits");
}

#[test]
fn the_target_breaks_the_book_at_the_same_page_on_both_legs() {
    let library = pages(&[(1, 900), (2, 900), (3, 900), (4, 900)]);
    let (extract, chunk) = ranges(&library, 2000);
    assert_eq!(extract, vec!["1-2".to_string(), "3-4".to_string()]);
    assert_eq!(chunk, extract, "the same boundary, counted the same way");
}

#[test]
fn a_blank_page_closes_the_group_before_it_on_both_legs() {
    // The signal `00278` added. The blank page is page 2, so the group before it closes at page 1
    // and the blank page opens the group that page 3 then joins.
    let library = pages(&[(1, 900), (2, 10), (3, 900)]);
    let (extract, chunk) = ranges(&library, 2000);
    assert_eq!(extract, vec!["1-1".to_string(), "2-3".to_string()]);
    assert_eq!(chunk, extract, "the blank-page rule is on both legs or neither is");
}

#[test]
fn a_page_bigger_than_the_target_stays_whole_on_both_legs() {
    let library = pages(&[(1, 5000), (2, 10)]);
    let (extract, chunk) = ranges(&library, 2000);
    // The oversized page is never split, and the blank page after it **closes the group before it**
    // rather than joining it — so the oversized page stands alone and the blank page opens a group of
    // its own. That is the rule working as written, not a divergence between the legs.
    assert_eq!(extract, vec!["1-1".to_string(), "2-2".to_string()]);
    assert_eq!(chunk, extract);
}

#[test]
fn the_trimmed_size_is_counted_on_both_legs() {
    // Leading and trailing whitespace is the difference the two legs had before `00278`: one counted
    // it and one did not, so the same book could break at different pages.
    let library = vec![
        (1u32, "  ".repeat(500)),
        (2, "x".repeat(900)),
        (3, "x".repeat(900)),
        (4, "x".repeat(900)),
    ];
    let (extract, chunk) = ranges(&library, 2000);
    assert_eq!(chunk, extract, "whitespace is not content on either leg");
    assert_eq!(extract.len(), 2, "a page of spaces carries no text, so it does not fill the target");
}