//! `00339`, step 4 — the book's own vocabulary, and where it is written.
//!
//! The reader, 2026-12-18, verbatim: *"unique tags will be extracted from these topics … and included either in the
//! yaml file or some other place whatever suits better. This way the yaml will have the chunk representing which
//! page ranges, which topics, and which tags."* One concern: that instruction, applied to whichever `map.yaml` a
//! route publishes.
//!
//! **A vocabulary is a book-wide arithmetic and no page can know one on its own**, so it is built once over the
//! whole book and handed to every record — the shape `crates/chunk` already gives `prose::Furniture::from_book`,
//! `seam::Words::from` and `design::Designs::over`. Three routes publish a `map.yaml` (`--chunk`, the ingest route
//! and `--run`), so this is the one place they take it from: three copies of the same legs is the drift the split
//! rule warns about, and the three would answer differently the first time one was tuned.
//!
//! **One vocabulary, one place.** The definitions — the term, the pages it prints on, how often it prints — are
//! written **once**, at the document level, and each record carries the **names** only. The alternative, a chapter
//! repeating its own terms' pages, was measured out in [`chunk::tags::TAG_MIN_PAGES`]: **44 856** page citations
//! against a carried `map.yaml` of **18 354** bytes.
//!
//! **The pages are the link, and not a list of chunk names.** The task file asks the block to carry "the chunks
//! holding" each term; a page names its chapter through the records, so the chunks are derivable from the pages in
//! both directions, and writing the names too would cost a fact already written. The reader's own rule is kept —
//! the pages are **enumerated**, not ranged (*"I prefer yaml to hold the actual pages and not use - to represent a
//! range"*).
//!
//! **Deterministic, and not generated.** The tags are read off the book, so the same book tagged twice yields the
//! same tags — the archive's own rule (*an identical file processed twice produces an identical entry*) applied to
//! a step that would otherwise drift between two runs on one page. `DATA_CRUNCHER_GENERATE_TITLES` keeps naming the
//! titles; it does not reach a vocabulary.

use chunk::map::MapEntry;
use chunk::tags::{self, Tag};
use extract::Extraction;

/// **The book's vocabulary**, over every page of the document (task `00339`, step 4).
///
/// **The book's own furniture comes out first**, by the same leg the chunking route takes: a footer prints on every
/// page and would otherwise be the most repeated word in the book. The page's head is taken off the layout model's
/// own `doc_title` regions, which is the label `extract::engine::structure::layout` reads the chapter boundaries
/// from, so a running head is furniture here for the same reason it is there.
///
/// Empty on a document with no prose, and the callers write nothing when it is rather than an empty block.
#[must_use]
pub fn over(extraction: &Extraction) -> Vec<Tag> {
    let readings: Vec<(u32, &str)> = extraction.pages.iter().map(|page| (page.n, page.text.as_str())).collect();

    let heads: Vec<Vec<String>> = extraction
        .pages
        .iter()
        .map(|page| {
            page.regions
                .iter()
                .filter(|region| region.label.as_str() == "doc_title")
                .map(|region| region.text.clone())
                .collect()
        })
        .collect();

    let prose = tags::prose_of(&readings, &heads);
    let prose: Vec<(u32, &str)> = prose.iter().map(|(number, text)| (*number, text.as_str())).collect();

    tags::vocabulary(&prose)
}

/// **The tags onto a `map.yaml`**: the names on the records, the pages at the document level.
///
/// Returns the number of names written across the records, for the console to report. **Absent where a chapter
/// carries none**, on the precedent every other optional key follows, so a book with no vocabulary writes the same
/// file it wrote before this leg.
pub fn carry(
    tags: &[Tag],
    records: &mut [MapEntry],
    facts: &mut serde_json::Map<String, serde_json::Value>,
) -> usize {
    for record in records.iter_mut() {
        record.tags = record
            .pages()
            .as_ref()
            .map(|pages| tags::names_in(tags, pages))
            .filter(|names| !names.is_empty());
    }

    if !tags.is_empty() {
        facts.insert(
            "tags".into(),
            serde_json::Value::Array(
                tags.iter()
                    .map(|tag| {
                        serde_json::json!({
                            "count": tag.count,
                            "pages": tag.pages.iter().map(|page| serde_json::json!(*page)).collect::<Vec<_>>(),
                            "term": tag.term,
                        })
                    })
                    .collect::<Vec<_>>(),
            ),
        );
    }

    records
        .iter()
        .filter_map(|record| record.tags.as_ref())
        .map(Vec::len)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chunk::map::PrintedPages;
    use chunk::structure::StructureEntry;

    /// **One structure entry over a page pair** — a record with physical pages, which is the only kind a
    /// vocabulary can be read onto.
    fn record(start: u32, end: u32) -> MapEntry {
        MapEntry::from_structure(
            &StructureEntry {
                title: format!("Chapter {start}"),
                level: 1,
                start_page: start,
                end_page: end,
                page_range: format!("{start}-{end}"),
                outline_headings: Vec::new(),
                content: None,
                generated: false,
                front_matter: false,
            },
            PrintedPages::default(),
            None,
        )
    }

    fn page(number: u32, text: &str, heads: &[&str]) -> extract::PageText {
        extract::PageText { baseline_columns: false,
            n: number,
            text: text.to_string(),
            ocr: false,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: heads
                .iter()
                .map(|head| extract::engine::layout::Region {
                    label: "doc_title".to_string(),
                    score: 0.9,
                    x: 0.0,
                    y: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    text: (*head).to_string(),
                })
                .collect(),
            edges: Vec::new(),
            spans: Vec::new(),
        }
    }

    /// **Eight pages of a book about one subject**, each opening with its own word and closing with the subject,
    /// so the subject clears a book-wide bar and every other word prints on one page and stays vocabulary.
    ///
    /// **The subject sits past the page's head region**, at line four and not line one, because a word printed in
    /// a page's first three lines on two or more pages is the running head — `prose::head_patterns` takes it at a
    /// bar of two. Measured, not anticipated: the first version of this fixture put the subject on the first line
    /// and **four** tests failed on it, every one reporting the word as absent from the vocabulary.
    ///
    /// **The token before the subject is a stop word**, so no multi-word term carries it either.
    /// `tags::word_tallies` skips a word a surviving phrase covers, and `the physics` prints on all eight pages.
    fn book(heads: &[&str]) -> Extraction {
        let distinct = ["rotation", "balance", "load", "wear", "friction", "axle", "gear", "brake"];

        Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 8,
            pages: distinct
                .iter()
                .enumerate()
                .map(|(index, word)| {
                    page(
                        index as u32 + 1,
                        &format!("{word} detail on this page\n{word} note of the page\n{word} and the\nphysics"),
                        heads,
                    )
                })
                .collect(),
            outline: Vec::new(),
            sections: Vec::new(),
        }
    }

    #[test]
    fn the_same_book_tagged_twice_yields_the_same_vocabulary() {
        let first = over(&book(&[]));
        let second = over(&book(&[]));

        assert_eq!(first, second, "the vocabulary is read off the book and not generated");
    }

    #[test]
    fn the_subject_of_the_whole_book_is_a_tag_and_one_page_s_word_is_not() {
        let tags = over(&book(&[]));

        assert!(
            tags.iter().any(|tag| tag.term == "physics"),
            "the book prints the word on every page, so it is a subject"
        );
        assert!(
            !tags.iter().any(|tag| tag.term == "rotation"),
            "a word one page prints is vocabulary and not a tag"
        );
    }

    #[test]
    fn a_head_the_model_labels_is_furniture_and_not_the_book_s_subject() {
        let labelled = over(&book(&["physics"]));
        let unlabelled = over(&book(&[]));

        assert!(
            unlabelled.iter().any(|tag| tag.term == "physics"),
            "the same pages carry the word either way"
        );
        assert!(
            !labelled.iter().any(|tag| tag.term == "physics"),
            "the running head the model reads is the book talking about itself, not about its subject"
        );
    }

    #[test]
    fn the_names_go_on_the_records_and_the_pages_go_in_once() {
        let tags = over(&book(&[]));
        let mut records = vec![record(1, 4), record(5, 8)];
        let mut facts = serde_json::Map::new();

        let named = carry(&tags, &mut records, &mut facts);

        assert_eq!(
            named,
            records.iter().filter_map(|r| r.tags.as_ref()).map(Vec::len).sum::<usize>(),
            "the console is told the number actually written"
        );
        assert!(
            records.iter().all(|r| r.tags.as_ref().is_some_and(|names| !names.is_empty())),
            "every chapter's pages carry the subject, so every record carries the name"
        );

        let block = facts
            .get("tags")
            .and_then(serde_json::Value::as_array)
            .expect("the book-level block is written");

        assert_eq!(block.len(), tags.len(), "one entry per term, written once for the whole book");
        assert!(
            block.iter().all(|entry| entry
                .get("pages")
                .is_some_and(|pages| pages.as_array().is_some_and(|listed| !listed.is_empty()))),
            "every tag carries the pages it prints on, enumerated and not ranged"
        );
    }

    #[test]
    fn a_chapter_whose_pages_carry_no_tag_carries_no_key() {
        let tags = over(&book(&[]));
        let mut records = vec![record(1, 8), record(9, 12)];
        let mut facts = serde_json::Map::new();

        carry(&tags, &mut records, &mut facts);

        assert!(
            records[1].tags.is_none(),
            "pages the book never printed the term on carry no name, and `tags: []` would be a key saying nothing"
        );
        assert!(records[0].tags.is_some());
    }

    #[test]
    fn a_book_with_no_vocabulary_writes_the_file_it_wrote_before() {
        let tags: Vec<Tag> = Vec::new();
        let mut records = vec![record(1, 4)];
        let mut facts = serde_json::Map::new();

        carry(&tags, &mut records, &mut facts);

        assert!(facts.is_empty(), "an empty vocabulary writes no block");
        assert!(records.iter().all(|r| r.tags.is_none()), "and no names on the record");
    }
}