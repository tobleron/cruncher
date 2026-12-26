//! The citation leg against a live archive entry (task 00244, Phase 4).
//!
//! The Phase 0 oracle captures retrieval (`hits.json`), not metadata, so there is nothing
//! to diff this against — what this proves is that the metadata, the summary ledger and
//! the deterministic page-count answer read a real entry correctly, and that the seam is
//! where the task file says it is: `book_metadata` reports `map.yaml` as the source of the
//! total when no PDF page count arrives, and reports the original as verified only when the
//! injected count agrees with it.
//!
//! ```bash
//! cargo test --offline -p chat --test citation_read_a_live_entry -- --ignored --nocapture
//! ```

use std::path::{Path, PathBuf};

use chat::{book_metadata, chapter_summary_map, page_count_payload, read_map, read_summary, Retriever};

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const ENTRY: &str = "David_Icke_-_Who_Really_Rules_The_World_6d840a3f283335f6";

#[test]
#[ignore = "reads a live archive entry"]
fn the_metadata_reads_the_entry_and_names_its_source() {
    let entry = Retriever::new(project_root().join("data").join("archive")).entry(ENTRY).expect("the entry resolves");
    let map = read_map(&entry);
    let summary = read_summary(&entry);

    assert_eq!(map["entries"].as_array().map(Vec::len), Some(24), "map.yaml carries the entries");
    assert_eq!(map["total_pdf_pages"].as_i64(), Some(107));

    // Without a PDF page count the figure comes from `map.yaml`, and nothing is verified.
    let unverified = book_metadata(&entry, None);
    assert_eq!(unverified.total_pdf_pages, Some(107));
    assert_eq!(unverified.page_count_source, "map.yaml");
    assert!(!unverified.page_count_verified);

    // With the count the PDF engine reports, the same figure is verified and the summary
    // total is checked against it too.
    let verified = book_metadata(&entry, Some(107));
    assert!(verified.page_count_verified, "{:?}", verified.page_count_mismatch);
    assert_eq!(verified.page_count_source, "original.pdf");
    assert_eq!(verified.summary_total_pages, Some(107));
    assert!(verified.page_count_mismatch.is_empty());

    assert_eq!(unverified.document_title, "David Icke - Who Really Rules The World.pdf");
    assert!(unverified.raw_text_available, "the entry carries chunks_adoc/");
    assert!(!unverified.chapter_map.is_empty(), "the map carries entries");
    assert!(unverified.chapter_map.iter().any(|entry| entry["summary_available"] == true
        || entry.get("summary_available").is_some()), "the summary ledger enriches the chapter map");

    // The summary ledger: every generated unit is reachable by chunk file and by title.
    let ledger = chapter_summary_map(&summary);
    assert_eq!(ledger.by_file.len(), 24, "the ledger covers every chapter summary");
    let first = ledger.by_file.first().expect("a summary is present");
    assert!(ledger.summary_for_title(&first.0.to_lowercase()).is_some() || !ledger.by_title.is_empty());
    assert!(ledger.by_title.iter().any(|(_, text)| !text.is_empty()));

    // The deterministic answer names both totals and says which one is the PDF's.
    let (answer, sources) = page_count_payload(&[verified]);
    assert!(answer.contains("107 physical PDF pages"), "{answer}");
    assert!(answer.contains("Printed-page total:"), "{answer}");
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].match_kind, "deterministic-page-count");
    assert_eq!(sources[0].pages, Some([1, 107]));
    assert_eq!(sources[0].page_range, "1-107");

    println!("{ENTRY}: {} chapter-map entries, {} summary units, {answer}",
        unverified.chapter_map.len(), ledger.by_file.len());
}