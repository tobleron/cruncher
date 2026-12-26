//! The derived copy — what the chat, the index and the app read (task `00336`, legs C and F).
//!
//! **One assembly, two renderings.** The canonical edition is `chunks_adoc/*.adoc` and this is `chunks_md/*.md`, the same
//! blocks read through [`Form::Markdown`] (`crates/chunk/src/syntax.rs`). The two copies cannot disagree about
//! what the book says because neither is a parse of the other: both are the pipeline's own blocks written once
//! each, and the derived copy's own rules — the compaction, leg F — sit on top of that rendering rather than
//! inside it.
//!
//! The reader's decision 4 is what this module serves: *"the chat reads the derived markdown"*, so retrieval,
//! the index, the summaries and the app keep reading markdown and nothing in the chat changes behaviour.
//!
//! **Measured over the 363** (task `00336`, leg F): **1 223 401 → 1 221 894** bytes, **1 507** smaller, and the
//! front matter alone goes **6 125 → 4 593** as four files become one. What makes it smaller is the compaction and
//! not a different reading — and the two copies carry **the same text character for character**, **1 197 323**
//! characters on both sides of the body.
//!
//! **Per chunk the two are equal**, **3 391** on each side, and the shared body is **25 bytes larger** on this one
//! because a markdown mark is a hair longer than the AsciiDoc one in **18** chunks. The body compactions the plan
//! lists have no fact left in this book: the running heads and folios are already dropped by the furniture route,
//! `00328` keeps the note at the foot of the chunk, `00335` owns the figure's description, and leg E step 3 measured
//! that the **7** `table` boxes are glossaries with no grid to lay out.

use extract::Extraction;
use extract::engine::plates::Plate;

use crate::Chunk;
use crate::syntax::Form;
use crate::topics;

/// The same document's chunks in [`Form::Markdown`], **cut into topics and compacted** (task `00339`, step 2).
///
/// The arguments are the canonical writer's, unchanged, so the two copies are built from one reading of the
/// document and one structure pass rather than two — and the cut and the compaction sit on top of that rendering
/// rather than inside it, which is what keeps the two from disagreeing about what the book says.
///
/// **The cut is the reader's, 2026-12-18:** *"Some chapters may be too long for an LLM, and therefore the chunking
/// method in markdown is still needed."* So the canonical copy stays **one file per chapter** and this one divides
/// each chapter at the book's own sub-headings, which is why the two counts are now **allowed to differ**
/// (`00339` step 1, `crates/archive/src/validity.rs`).
#[must_use]
pub fn derive(
    document: &Extraction,
    target_chars: usize,
    titles: &[String],
    plates: &[Plate],
    topics: &[Vec<String>],
) -> Vec<Chunk> {
    let chunks = crate::chunks_in(document, target_chars, titles, plates, topics, Form::Markdown);
    compact(divide(chunks, &document.pages))
}

/// **The derived copy over a structure the entry already carries** (task `00360`).
///
/// [`derive`] takes the document and derives its own structure; this takes the entries an archive entry's own
/// `map.yaml` already records, so re-cutting a book applies the writer's current rules to the chapters the reader
/// is reviewing instead of re-deriving where those chapters begin. The two disagree on *Science of Everyday
/// Things*: the entry holds **31** chapters and the outline route returns **1** today, so re-deriving would
/// replace the book under review with a different book.
///
/// **The division and the compaction are [`derive`]'s own two passes**, not a second reading of them, so the two
/// copies stay one assembly rendered twice and cannot drift about which chapter a file belongs to.
#[must_use]
pub fn derive_over(
    document: &Extraction,
    entries: &[crate::StructureEntry],
    plates: &[Plate],
    topics: &[Vec<String>],
    descriptions: &crate::descriptions::Descriptions,
) -> Vec<Chunk> {
    let chunks = crate::chunk::for_paged(document, entries, plates, topics, Form::Markdown, descriptions);

    compact(divide(chunks, &document.pages))
}

/// **The body's chapters are cut into topics and the front matter is left whole** (task `00339`, steps 2 and 3).
///
/// **The front matter is exempt, and the reader's own step says why** — *"markdown will have 1 frontmatter up to
/// first page in the book (page 1 not included)"* — so it is one file on both sides and `compact` merges it by
/// name below. Exempting it here is what keeps that merge reading a name that still exists.
fn divide(chunks: Vec<Chunk>, pages: &[extract::PageText]) -> Vec<Chunk> {
    chunks
        .into_iter()
        .flat_map(|chapter| {
            if is_front_matter(&chapter.name) {
                return vec![chapter];
            }
            topics::subdivide(&chapter, pages, Form::Markdown)
        })
        .collect()
}

/// **The front matter is one file**, and the contents are `title: page` lines (task `00336`, leg F).
///
/// The reader's decision 5 is what this answers: the front matter becomes one file and the contents come from the
/// map rather than from the page's own dot runs. `00331` round 2's one-entry-per-kind split is what the merge
/// takes back, so the derived copy carries the front matter once and the canonical copy keeps the page's own
/// reading of each page.
fn compact(chunks: Vec<Chunk>) -> Vec<Chunk> {
    // **The contents citation applies to the front matter too**, and the test is what caught it: the contents page
    // *is* front matter, so merging it verbatim carried the dot runs into the merged file and rewrote nothing.
    // **The address is carried by the domain it belongs to** (task `00374`, the reader, 2026-12-21: *"the markdown
    // version chunks should not have the complete link but only a compact mention of the domain"* — *"md is
    // optimized for llm processing so it needs to only include relevant info"*). The canonical copy keeps the whole
    // address, because a person reads it and a link resolves there; this copy is read by a model, which reads the
    // name of the site. Measured over the derived copy: **155** links, **8 060** characters down to **2 786** —
    // **65 %** — and every one still names the site it belongs to.
    let front: Vec<Chunk> = chunks
        .iter()
        .filter(|chunk| is_front_matter(&chunk.name))
        .map(|chunk| Chunk { content: crate::links::compacted(&contents_as_citations(&chunk.content)), ..chunk.clone() })
        .collect();
    let rest: Vec<Chunk> = chunks
        .into_iter()
        .filter(|chunk| !is_front_matter(&chunk.name))
        .map(|chunk| Chunk { content: crate::links::compacted(&contents_as_citations(&chunk.content)), ..chunk })
        .collect();

    // **Every file in the copy takes its own position** (task `00339`, step 2). The body is now cut into topics
    // before this runs, so the count the copy carries is no longer the count of the structure entries and a
    // position taken from a chapter's own name would repeat: a chapter with sub-headings yields several files and
    // the next chapter would land on the position the first one already took. The order is the book's; only the
    // numbering is this copy's own.
    let base = usize::from(!front.is_empty());
    let numbered: Vec<Chunk> = rest
        .into_iter()
        .enumerate()
        .map(|(position, chunk)| Chunk { name: crate::chunk::paged_name(base + position, &chunk.title, Form::Markdown), ..chunk })
        .collect();

    if front.is_empty() {
        return numbered;
    }

    let merged = Chunk {
        name: "00000_Front matter.md".to_string(),
        title: front.iter().map(|chunk| chunk.title.as_str()).collect::<Vec<_>>().join(" · "),
        content: front.iter().map(|chunk| chunk.content.as_str()).collect::<Vec<_>>().join("\n\n"),
        start_page: front.iter().filter_map(|chunk| chunk.start_page).min(),
        end_page: front.iter().filter_map(|chunk| chunk.end_page).max(),
        level: 0,
        // **The merged file opens on the first page the front matter prints**, which is the first of the files it
        // folds — the same reading the physical pages above take.
        printed_start: front.first().and_then(|chunk| chunk.printed_start.clone()),
    };

    // **The merged file takes the first position and the rest are numbered from it** (task `00336`, leg 4).
    //
    // The rest kept their **own** names, which carried the canonical side's positions, and the merged file took
    // position zero — so a book whose front matter is more than one file left a hole: measured on the reference
    // book the derived copy ran `00000_Front matter`, `00002_…` through `00033_`, **33** files against the
    // canonical **34**, with `00001` never written. A copy whose own names skip a position is a defect in that
    // copy, and `summarise.rs:176` pairs `chunks_adoc/` against `map.yaml` by position, so a gap is a row that lands
    // on the wrong file. `base` above is what closes it.
    std::iter::once(merged).chain(numbered).collect()
}

/// **The map record each derived file belongs to** (task `00339`, step 2, and the reader's
/// *"the LLM needs to be aware of the chapter boundary"*).
///
/// **One chapter writes many files now**, so a file's position is not a record's position: the pairing is
/// cumulative over the counts `map.yaml` records for each record. The old positional pairing gave **1 252** of
/// **1 286** files no record at all, and a file with no record has no page range — the chunks carry none of their
/// own, so every one of those sections read `"?"`.
///
/// **The front matter is the one exception and the reader's own step is why** — *"markdown will have 1 frontmatter
/// up to first page in the book"* — so every front record's files fold into the single merged file and only the
/// first of them takes a slot. That is the one file the recorded counts run past: **1 287** recorded against
/// **1 286** written.
///
/// **`None` when no record carries a count**, which is a map written before the records landed. The caller then
/// pairs positionally, one file per record, which is the pairing `00215` measured.
#[must_use]
pub fn owners(counts: &[usize], front: &[bool]) -> Option<Vec<Owner>> {
    if counts.is_empty() || counts.iter().all(|count| *count == 0) {
        return None;
    }

    let mut owners: Vec<Owner> = Vec::with_capacity(counts.iter().sum());
    let mut merged = false;

    for (position, count) in counts.iter().enumerate() {
        // **The front matter is one file**, so the first front record takes it and the rest take nothing — and the
        // file is the merge of them, so it reads the record and not a topic inside one of them.
        if front.get(position).copied().unwrap_or(false) {
            if merged {
                continue;
            }
            merged = true;
            owners.push(Owner { record: position, topic: None });
            continue;
        }

        // **A record with nothing recorded still writes one file** — a chapter the book prints as one block — and
        // a record that carries topics hands each file its own topic index.
        let takes = if *count > 0 { *count } else { 1 };

        for index in 0..takes {
            owners.push(Owner { record: position, topic: (*count > 0).then_some(index) });
        }
    }

    Some(owners)
}

/// **One derived file's owner**: the map record it belongs to, and the topic inside it.
///
/// `topic` is `None` for a file the record does not subdivide — the merged front matter, and a chapter the book
/// prints as one block — so the caller reads the record's own title and range and not a topic's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    /// The index into `map.yaml`'s `entries`.
    pub record: usize,
    /// The index into that record's `topics`.
    pub topic: Option<usize>,
}

/// **The front matter's own names**, read off the file name's title, so the merge and the naming read one list
/// and cannot drift apart.
///
/// **`Front matter` is the canonical copy's own name now** (task `00336`) — `structure::FRONT_MATTER_NAME` — and
/// the other four are what `front_matter::name_for` wrote when the front was still one entry per page. Both are
/// read, because an entry carried over from before the merge still has the page's name on it.
fn is_front_matter(name: &str) -> bool {
    // **The extension comes off first**, and the measurement is the test that caught it: `00000_Cover.md` split on
    // the underscore gives `Cover.md`, so the first version merged nothing and the suite passed on three files.
    let stem = name.rsplit_once('.').map_or(name, |(before, _)| before);
    is_front_matter_title(stem.rsplit_once('_').map_or("", |(_, title)| title))
}

/// **The same list read off a title instead of a file name**, so the pairing above and the merge below answer from
/// one list and cannot drift. `map.yaml` records a **title** and no file name, so this is the shape the
/// summariser reaches the test in.
#[must_use]
pub fn is_front_matter_title(title: &str) -> bool {
    matches!(title.trim(), "Front matter" | "Cover" | "Imprint" | "Copyright" | "Table Of Contents")
}

/// **A contents entry is `title: page`** in the derived copy (task `00336`, leg F) — the reader's own example.
///
/// **Both copies now carry the entry without its leader** (the reader, 2026-12-18: *"Write the contents
/// natively and drop the leaders."*), so this reads the item the writer produced — `- Title — Page` — and turns
/// it into the citation. The earlier version rewrote the page's dot runs, which no longer reach it.
///
/// **The page number may be roman**, and the front matter's own pages are — `Advisory Board … vii` — so the
/// capture takes digits and romans alike.
fn contents_as_citations(content: &str) -> String {
    let entry = regex::Regex::new(r"(?m)^\s*-\s*(.+?)\s*—\s*([0-9]{1,4}|[ivxIVX]+)\s*$").ok();
    match entry {
        Some(pattern) => pattern.replace_all(content, "$1: $2").into_owned(),
        None => content.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(number: u32, text: &str) -> extract::PageText {
        extract::PageText { baseline_columns: false,
            n: number,
            text: text.to_string(),
            ocr: false,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(),
            edges: Vec::new(),
            spans: Vec::new(),
        }
    }

    /// A book with an outline, so the structure pass hands the writer a titled entry and a heading is
    /// actually written — the marks are the thing under test and a bare prose page writes none.
    fn book() -> Extraction {
        Extraction {
            format: ".pdf".to_string(),
            paged: true,
            page_count: 1,
            outline: vec![extract::OutlineEntry { level: 1, title: "Momentum".to_string(), page: 1 }],
            pages: vec![page(1, "MOMENTUM\n\nThe faster an object is moving.")],
            sections: Vec::new(),
        }
    }

    #[test]
    fn the_derived_copy_is_the_markdown_of_the_same_book() {
        let canonical = crate::chunks_for(&book(), 2_000, &[], &[], &[]);
        let derived = derive(&book(), 2_000, &[], &[], &[]);

        assert_eq!(canonical.len(), derived.len(), "one chunk per entry on both sides");
        assert!(
            canonical.iter().zip(&derived).all(|(left, right)| left.title == right.title),
            "the same titles, because the same structure pass named them"
        );
        // The two copies differ in the marks and nothing else: the extension is the reader's own view.
        assert!(canonical[0].name.ends_with(".adoc"), "the canonical edition is AsciiDoc: {}", canonical[0].name);
        assert!(derived[0].name.ends_with(".md"), "the derived copy is markdown: {}", derived[0].name);
        assert!(derived[0].content.starts_with('#'), "the derived copy is written in CommonMark");
    }

    /// **The front matter is one file and the contents are citations** (task `00336`, leg F) — the reader's
    /// decision 5. Measured before the compaction: the two copies were **1 952 KB** each and the three largest
    /// files were the same size on both sides.
    #[test]
    fn the_front_matter_becomes_one_file_and_the_contents_are_citations() {
        let mut front = vec![
            Chunk { name: "00000_Cover.md".to_string(), title: "Cover".to_string(), content: "# Cover".to_string(), start_page: Some(1), end_page: Some(1), level: 0, printed_start: None },
            // **The entries carry no leader any more** (task `00336`, the reader, 2026-12-18), so the shape this
            // test feeds is the one the writer produces on both sides.
            Chunk { name: "00003_Table Of Contents.md".to_string(), title: "Table Of Contents".to_string(),
                    content: "- Frame of Reference — 3\n- Advisory Board — vii".to_string(),
                    start_page: Some(3), end_page: Some(3), level: 0, printed_start: None },
        ];
        // **A body chunk arrives at position 9** and comes out at the position after the merged file, which is
        // the hole the numbering closed: the derived copy used to run `00000`, then `00009`.
        front.push(Chunk {
            name: "00009_Frame of Reference.md".to_string(),
            title: "Frame of Reference".to_string(),
            content: "# Frame of Reference\n\nA complex level.".to_string(),
            start_page: Some(9),
            end_page: Some(9),
            level: 0,
                printed_start: None,
        });

        let compacted = compact(front);
        assert_eq!(compacted.len(), 2, "the front matter is one file and the body keeps its own: {compacted:?}");
        assert_eq!(compacted[0].name, "00000_Front matter.md");
        assert_eq!(compacted[0].start_page, Some(1), "the merged file spans the pages it merged");
        assert_eq!(compacted[0].end_page, Some(3));
        assert_eq!(compacted[1].name, "00001_Frame of Reference.md", "the body keeps its order and takes the next position");

        // **`title: page`, and a roman numeral is a page too** — the front matter prints `vii`.
        assert!(compacted[0].content.contains("Frame of Reference: 3"), "the entry carries its citation: {}", compacted[0].content);
        assert!(compacted[0].content.contains("Advisory Board: vii"), "a roman page is a page: {}", compacted[0].content);
        assert!(!compacted[0].content.contains("...."), "the leader is dropped on both sides");
        assert!(!compacted[0].content.contains(" — "), "the citation replaces the item's own dash");
    }

    /// **A chapter with no sub-heading gives one file on each side** (task `00336`, the reader's question,
    /// 2026-12-18: *"yaml file will hold information relates to the markdown only or also to the adoc?"*).
    /// `map.yaml` is one record per structure entry and both copies are built from the same entries, so agreeing is
    /// a fact to hold and not a guarantee. `--verify-archive` reads the two counts against each other.
    #[test]
    fn a_chapter_with_no_sub_heading_gives_one_file_on_each_side() {
        let canonical = crate::chunks_for(&book(), 2_000, &[], &[], &[]);
        let derived = derive(&book(), 2_000, &[], &[], &[]);

        assert_eq!(canonical.len(), derived.len(), "one file per chapter on both sides: {derived:?}");
    }

    /// **The counts are allowed to differ now** (task `00339`, steps 1 and 2), and the reader is the source:
    /// *"a single chapter in asciidoc may have several chunks represented in the markdown."* So the canonical copy
    /// stays at **one file per chapter** while this one divides that chapter at the sub-heading the book prints,
    /// and **the front matter is exempt** — *"markdown will have 1 frontmatter"* — which is what keeps the merge
    /// below reading a name that still exists.
    #[test]
    fn the_body_is_divided_and_the_front_matter_is_left_whole() {
        let pages = vec![page(9, "A complex level.")];
        let chapters = vec![
            Chunk {
                name: "00000_Front matter.md".to_string(),
                title: "Front matter".to_string(),
                content: "# Front matter\n\n## Table Of Contents\n\n- Frame of Reference — 9".to_string(),
                start_page: Some(2),
                end_page: Some(4),
                level: 0,
                    printed_start: None,
            },
            Chunk {
                name: "00001_Frame of Reference.md".to_string(),
                title: "Frame of Reference".to_string(),
                content: "# Frame of Reference\n\n## Energy\n\nEnergy is conserved.".to_string(),
                start_page: Some(9),
                end_page: Some(18),
                level: 0,
                    printed_start: None,
            },
        ];

        let untouched = chapters[0].content.clone();
        let divided = divide(chapters, &pages);

        assert_eq!(divided.len(), 3, "the front matter stays one file and the chapter divides: {divided:?}");
        assert_eq!(divided[0].name, "00000_Front matter.md", "the front matter is exempt by name");
        assert_eq!(divided[0].content, untouched, "it is not cut at all");

        assert_eq!(divided[1].title, "Frame of Reference", "the chapter's own opening keeps its name");
        assert_eq!(divided[2].title, "Energy", "the topic carries the heading and not the chapter (00399, the reader)");
        assert!(divided[2].content.starts_with("## Energy"), "the cut is written in this copy's own marks: {}", divided[2].content);

        assert!(
            divided.iter().all(|chunk| chunk.name.ends_with(".md")),
            "nothing in this copy is AsciiDoc: {divided:?}",
        );
    }

    /// **The renumbering is universal** (task `00339`, step 2), and the reason is that the body now yields more
    /// files than the chapters, so a position taken from a chapter's own name would repeat.
    #[test]
    fn every_file_in_the_copy_takes_its_own_position() {
        let divided = vec![
            Chunk { name: "00000_Front matter.md".to_string(), title: "Front matter".to_string(), content: "front".to_string(), start_page: Some(2), end_page: Some(4), level: 0, printed_start: None },
            Chunk { name: "00001_a.md".to_string(), title: "a".to_string(), content: "a".to_string(), start_page: Some(5), end_page: Some(6), level: 0, printed_start: None },
            Chunk { name: "00001_b.md".to_string(), title: "b".to_string(), content: "b".to_string(), start_page: Some(7), end_page: Some(8), level: 0, printed_start: None },
        ];

        let compacted = compact(divided);

        assert_eq!(
            compacted.iter().map(|chunk| chunk.name.as_str()).collect::<Vec<_>>(),
            vec!["00000_Front matter.md", "00001_a.md", "00002_b.md"],
            "the merged file takes position zero and the rest number from it",
        );
    }

    #[test]
    fn a_book_with_no_front_matter_is_untouched_by_the_merge() {
        let body = vec![Chunk {
            name: "00000_a.md".to_string(),
            title: "a".to_string(),
            content: "# a\n\nbody".to_string(),
            start_page: Some(1),
            end_page: Some(1),
            level: 0,
                printed_start: None,
        }];

        let compacted = compact(body.clone());
        assert_eq!(compacted.len(), 1);
        assert_eq!(compacted[0].content, body[0].content, "nothing is merged and nothing is rewritten");
    }

    /// **The pairing is cumulative over the recorded counts** (task `00339`, step 2), and the front matter is the
    /// one exception — the reader's *"markdown will have 1 frontmatter"* — so its records fold into one file.
    /// Measured on the reference book the positional pairing gave **1 252** of **1 286** files no record, and a
    /// file with no record has no page range because the chunks carry none of their own.
    #[test]
    fn each_file_takes_the_record_that_owns_it() {
        let owners = owners(&[1, 1, 3], &[true, true, false]).expect("the counts are recorded");

        assert_eq!(
            owners.iter().map(|owner| (owner.record, owner.topic)).collect::<Vec<_>>(),
            vec![(0, None), (2, Some(0)), (2, Some(1)), (2, Some(2))],
            "the front matter takes one file and reads its record, and every topic takes its own",
        );
    }

    /// **A chapter with no sub-heading is one file**, and it reads the record rather than a topic inside it — the
    /// same reading a record that carries no `topics` at all gets, which is a map written before the records
    /// landed.
    #[test]
    fn a_record_with_no_topics_takes_one_file_and_no_topic() {
        let owners = owners(&[2, 0], &[false, false]).expect("the counts are recorded");

        assert_eq!(
            owners.iter().map(|owner| (owner.record, owner.topic)).collect::<Vec<_>>(),
            vec![(0, Some(0)), (0, Some(1)), (1, None)],
            "the subdivided chapter hands each file its own topic and the whole one takes none",
        );
    }

    /// **A map written before the records landed pairs positionally**, which is the pairing `00215` measured — so
    /// a carried entry still summarises instead of reading nothing. An all-zero count list is that map, and the
    /// caller's positional branch gives it the same pairing this would have returned.
    #[test]
    fn a_map_with_no_counts_answers_no_pairing_at_all() {
        assert_eq!(owners(&[0, 0], &[false, false]), None, "every record silent — the map predates the records");
        assert_eq!(owners(&[], &[false]), None, "no records at all");
    }

    #[test]
    fn the_canonical_edition_is_written_in_asciidoc() {
        let canonical = crate::chunks_for(&book(), 2_000, &[], &[], &[]);
        assert!(
            canonical[0].content.contains('=') && !canonical[0].content.starts_with('#'),
            "the reader's own view is the canonical edition: {}",
            canonical[0].content
        );
    }
}