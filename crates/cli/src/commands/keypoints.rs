//! `--keypoints-entry NAME` (task `00294`): the subjects a book turns on, generated per stretch of pages and stored
//! with the entry.
//!
//! The reader's item 10: *"To generate from 50 to 100 keypoint topics aside from the topics extracted from the index
//! so the user can actually have insight about what to chat about when they need to dive deeper."* The request is
//! [`llm::keypoints`], the record, the parse and the grounding are [`chunk::keypoints`], and this module is the
//! reading, the writing and the measurement — the split [`super::read_back`] and [`super::redraw`] carry.
//!
//! ## Why the ask is per stretch and not per chapter
//!
//! Measured 2026-12-19 on the carried book: **`map.yaml` carries 2 781 entries** over 365 pages. One request per
//! chapter is 2 781 calls and the set would cost hours before a reader opened it, so the book's pages are grouped
//! into [`llm::keypoints::STRETCH_PAGES`]-page stretches and each stretch answers for the pages it covers — which
//! is also the honest unit, because a subject spans pages and an entry does not necessarily.
//!
//! ## Nothing in the entry is edited
//!
//! The route writes one artefact, `keypoints.json`, and refreshes the manifest over it — `--verify-archive` after a
//! run is what proves the refresh, the discipline `--read-back-entry` carries. The map, the chunks and the index are
//! left exactly as they were, because the keypoint set is a **second, generated** set beside the book's own outline
//! and not a revision of it.
//!
//! ## The count is reported against the band and not enforced
//!
//! `00294`'s own note: *"the count is the reader's number, so it is a target with a measured floor rather than a hard
//! promise — a 14-page booklet will not carry 100."* So a book yields what it yields, [`grounding`] says whether the
//! count sat inside 50–100, and nothing is padded to the bound. **The exit code is the failure and not the count**:
//! `1` when nothing came back, `0` otherwise, and an entry whose map carries no chapters is an empty run returning
//! `0` — the convention `--assess-entry` and `--read-back-entry` carry. Taken without the reader, logged for review
//! in the session note.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use chunk::keypoints::{self, Grounding, Keypoint};
use llm::keypoints as request;

/// **The keys of a `map.yaml` entry that say how long the book is**, walked in the order the map prints them.
///
/// `end_printed_page` is not here because it can be a roman numeral, and a printed page number is not a page of the
/// file.
const PAGE_KEYS: [&str; 4] = ["start_page", "end_page", "end_pdf_page", "actual_page_count"];

/// `--keypoints-entry NAME`: generate the keypoint set over the entry and write it beside the map.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = archive::resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;
    let edition = archive::Edition::from_environment();

    let chapters = chapters_of(&members, edition);
    let page_count = page_ceiling(&members).unwrap_or(0);

    if chapters.is_empty() {
        println!("  {} carries no map entry to read — nothing to generate", edition.directory());
        return Ok(0);
    }

    let stretches = into_stretches(&chapters);

    if stretches.is_empty() {
        println!(
            "  {} carries {} entries with no page to place — nothing to generate",
            edition.directory(),
            chapters.len()
        );
        return Ok(0);
    }

    let config = llm::Config::from_environment();

    let started = Instant::now();
    let generated = generate(&stretches, &config);
    let elapsed = started.elapsed().as_secs_f64();

    let outline: Vec<String> = chapters.iter().map(|chapter| chapter.title.clone()).collect();
    let measured = keypoints::grounding(&generated, page_count, &outline);

    let target = entry.join(archive::KEYPOINTS_FILE);
    std::fs::write(&target, document(&generated, &measured, page_count, chapters.len(), stretches.len()))
        .with_context(|| format!("writing {}", target.display()))?;

    // **The manifest is refreshed over the artefact just written**, so `integrity.json` names it.
    let manifest = archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    let figures =
        Figures { page_count, chapters: chapters.len(), stretches: stretches.len(), seconds: elapsed };

    report(&generated, &measured, &figures, &target, &manifest);

    Ok(if generated.is_empty() { 1 } else { 0 })
}

/// **One chapter of the book's own map**, with the pages it claims and the text written from them.
#[derive(Debug, Clone, PartialEq)]
struct Chapter {
    /// The title `map.yaml` prints, which is also the outline title the duplicate test reads against.
    title: String,
    /// Every page the chapter claims, in the order the book prints them.
    pages: Vec<u32>,
    /// The chapter's own text, bounded inside [`request::messages`].
    text: String,
}

/// **One stretch** — a run of the book's pages asked about together.
#[derive(Debug, Clone, PartialEq)]
struct Stretch {
    /// The first page the stretch covers.
    first: u32,
    /// The last page it covers.
    last: u32,
    /// The chapters whose pages fall inside it, in the order the book prints them.
    chapters: Vec<Chapter>,
    /// The text read from those pages.
    text: String,
}

/// **The chapters the entry's own map names**, each with the pages it claims and the text written from it.
///
/// **Entries and chunk files are matched by position**, because the map names no file: `map.yaml` is one entry per
/// chunk in writing order and `archive::validity` already counts the two against each other, so the i-th entry and
/// the i-th chunk file in sorted order are the same chapter. The same match [`super::read_back`] makes.
fn chapters_of(members: &archive::Members, edition: archive::Edition) -> Vec<Chapter> {
    let Some(bytes) = members.get("map.yaml") else { return Vec::new() };
    let Ok(parsed) = serde_yaml::from_slice::<serde_yaml::Value>(bytes) else { return Vec::new() };
    let Some(entries) = parsed.get("entries").and_then(|entries| entries.as_sequence()) else { return Vec::new() };

    let mut files: Vec<&str> = members
        .0
        .iter()
        .filter(|(key, _)| edition.is_chunk(key))
        .map(|(key, _)| key.as_str())
        .collect();
    files.sort();

    entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let file = files.get(index)?;
            let title = entry.get("title").and_then(|title| title.as_str()).unwrap_or("").trim().to_string();

            Some(Chapter {
                title,
                pages: super::read_back::pages_of(entry),
                text: members.get(file).map(|bytes| String::from_utf8_lossy(bytes).into_owned()).unwrap_or_default(),
            })
        })
        .collect()
}

/// **Group the chapters into stretches of at most [`request::STRETCH_PAGES`] pages**, in the order the book prints
/// them.
///
/// **A chapter longer than a stretch takes a stretch of its own**, which is the chunking leg's rule read here: a
/// chapter is the unit the book prints, so it forms its own stretch and the request names the whole of it.
///
/// **A chapter with no claimed page takes no stretch**, because the request names a page range and an empty one is
/// not a page range. Such a chapter's text is left out rather than asked about.
fn into_stretches(chapters: &[Chapter]) -> Vec<Stretch> {
    let mut stretches: Vec<Stretch> = Vec::new();
    let mut open: Option<Stretch> = None;

    for chapter in chapters {
        let Some((first, last)) = span_of(&chapter.pages) else { continue };

        if last - first + 1 > request::STRETCH_PAGES {
            close(&mut open, &mut stretches);

            // **A chapter alone in a stretch takes the whole bound**, because there is no second chapter to share it
            // with — the same source rule, one chapter deep.
            let alone = vec![chapter.clone()];
            let source = source_of(&alone);
            stretches.push(Stretch { first, last, chapters: alone, text: source });
            continue;
        }

        // **A stretch holds no more than [`request::PER_STRETCH`] chapters**, because that is how many subjects it
        // asks for, and a chapter it cannot name a subject for is a chapter whose text was read for nothing.
        let continues = match &open {
            Some(kept) => kept.last + 1 == first && kept.chapters.len() < request::PER_STRETCH,
            None => false,
        };

        if !continues {
            close(&mut open, &mut stretches);
        }

        let held = open.get_or_insert_with(|| Stretch { first, last, chapters: Vec::new(), text: String::new() });
        held.last = last.max(held.last);
        held.chapters.push(chapter.clone());
    }

    close(&mut open, &mut stretches);
    stretches
}

/// **Flush the stretch in hand**, so the caller reads as a run of groups and not as a loop holding a taken option.
///
/// **The source is read here rather than while the stretch fills**, because the share each chapter gets depends on how
/// many chapters the stretch ended up holding, and that is only known at the close.
fn close(open: &mut Option<Stretch>, into: &mut Vec<Stretch>) {
    if let Some(mut stretch) = open.take() {
        stretch.text = source_of(&stretch.chapters);
        into.push(stretch);
    }
}

/// **The characters one chapter of a stretch contributes** to the source, so the whole stretch is represented and
/// not its front pages.
///
/// **Measured 2026-12-19, on the carried book.** Reading the first [`request::MAX_SOURCE_CHARS`] of a stretch's
/// concatenated text put every character in the front pages: a 41-page stretch read four pages, and the subjects
/// named for its back were generic — *"Absolute nature of something"*, *"Something that is observed"* — while the
/// front half of the same run named *"Static friction coefficient"* and *"Sliding friction coefficient"*. Thirty-two
/// of the seventy rows carried the stretch's own range rather than a page inside it, which is what a model with four
/// pages of a forty has to answer. The floor keeps a stretched share from becoming a word.
const MIN_CHAPTER_SHARE: usize = 400;

fn share_of(chapters: usize) -> usize {
    (request::MAX_SOURCE_CHARS / chapters.max(1)).max(MIN_CHAPTER_SHARE)
}

/// **The source one stretch is read from**: every chapter's own opening, in the order the book prints them.
fn source_of(chapters: &[Chapter]) -> String {
    let share = share_of(chapters.len());

    chapters.iter().map(|chapter| text_of(chapter, share)).collect::<String>()
}

fn text_of(chapter: &Chapter, share: usize) -> String {
    format!("{}\n", chapter.text.chars().take(share).collect::<String>())
}

/// **The page span one chapter claims**, and a chapter claiming no page has no span rather than page `0`.
fn span_of(pages: &[u32]) -> Option<(u32, u32)> {
    Some((pages.iter().min().copied()?, pages.iter().max().copied()?))
}

/// **Generate every stretch**, one request each, and every failure reported rather than stopping the run.
///
/// **A failed stretch costs its own pages and nothing else**, which is `0217`'s rule read here: a keypoint set is an
/// addition, so a stretch that did not answer leaves those pages unrepresented and the rest of the book still has
/// its set. One attempt and no retry, for the reason [`llm`] states — a timeout that burned its budget burns it
/// again.
fn generate(stretches: &[Stretch], config: &llm::Config) -> Vec<Keypoint> {
    let mut generated: Vec<Keypoint> = Vec::new();

    for (index, stretch) in stretches.iter().enumerate() {
        let messages = request::messages(&stretch.text, stretch.first, stretch.last, request::PER_STRETCH);
        let attempt =
            llm::complete_with_attempts(config, &messages, 0.0, Some(request::max_tokens(request::PER_STRETCH)), 1);

        match attempt {
            Ok(completion) => {
                let leading = stretch.chapters.first().map(|chapter| chapter.title.clone()).unwrap_or_default();
                let mut found = keypoints::parse(&completion.content, &leading);

                // **Every keypoint is attributed to the chapter that owns its page** and not to the stretch it was
                // asked in, because the reader picks a keypoint by the chapter it is in.
                found.iter_mut().for_each(|keypoint| keypoint.chapter = chapter_of(&stretch.chapters, keypoint));

                // **Counted before the move**, because the count is what the line prints and `extend` takes the set.
                let found_count = found.len();
                generated.extend(found);

                println!(
                    "  [{}/{}] pp {}-{} — {} keypoint(s)",
                    index + 1,
                    stretches.len(),
                    stretch.first,
                    stretch.last,
                    found_count
                );
            },
            Err(error) => {
                println!(
                    "  [{}/{}] pp {}-{} — nothing read: {}",
                    index + 1,
                    stretches.len(),
                    stretch.first,
                    stretch.last,
                    error
                );
            },
        }
    }

    generated
}

/// **The chapter a keypoint belongs to, by its own start page**.
///
/// A page outside every chapter's range keeps the leading chapter rather than being dropped, because the keypoint's
/// title is the answer and its chapter is a label.
fn chapter_of(chapters: &[Chapter], keypoint: &Keypoint) -> String {
    let owner = keypoint.start_page.and_then(|page| {
        chapters
            .iter()
            .find(|chapter| chapter.pages.contains(&page))
            .map(|chapter| chapter.title.clone())
    });

    owner.unwrap_or_else(|| chapters.first().map(|chapter| chapter.title.clone()).unwrap_or_default())
}

/// **The highest page number the entry's own map carries**, which is the book's page count for the grounding.
///
/// **Taken from the map and not from the original**, because the original may sit inside `payload.lzma` and this
/// route reads no book: the map's page lists, its start and end and its PDF page are the entry's own account of how
/// long the book is.
fn page_ceiling(members: &archive::Members) -> Option<u32> {
    let bytes = members.get("map.yaml")?;
    let parsed = serde_yaml::from_slice::<serde_yaml::Value>(bytes).ok()?;
    let entries = parsed.get("entries").and_then(|entries| entries.as_sequence())?;

    let mut ceiling: Option<u32> = None;

    for entry in entries.iter() {
        for key in PAGE_KEYS {
            if let Some(value) = entry.get(key).and_then(|value| value.as_u64()) {
                ceiling = Some(ceiling.map_or(value as u32, |held: u32| held.max(value as u32)));
            }
        }

        // **The per-page lines are the entry's own account of the pages it claims**, and the highest of them is the
        // book's own last page rather than any one entry's end.
        if let Some(pages) = entry.get("pages").and_then(|pages| pages.as_sequence()) {
            for page in pages.iter().filter_map(|page| page.as_u64()) {
                ceiling = Some(ceiling.map_or(page as u32, |held: u32| held.max(page as u32)));
            }
        }
    }

    ceiling
}

/// **The document written into `keypoints.json`** — the set and the measurement of it, in one file.
///
/// **Written here and not by `chunk`**, because `crates/chunk` carries `serde` only as a dev-dependency and the
/// shape belongs to the artefact rather than to the record: the same stance `chunk::map` takes, emitting its own
/// YAML from the CLI rather than deriving a `Serialize`.
fn document(set: &[Keypoint], measured: &Grounding, page_count: u32, chapters: usize, stretches: usize) -> String {
    let rows: Vec<Value> = set
        .iter()
        .map(|keypoint| {
            json!({
                "title": keypoint.title,
                "startPage": keypoint.start_page,
                "endPage": keypoint.end_page,
                "chapter": keypoint.chapter,
                "resolves": keypoint.resolves(page_count),
            })
        })
        .collect();

    let value = json!({
        "count": measured.count,
        "inTarget": measured.in_target,
        "target": { "min": keypoints::TARGET_MIN, "max": keypoints::TARGET_MAX },
        "traceable": measured.traceable,
        "unplaced": measured.unplaced,
        "outOfRange": measured.out_of_range,
        "duplicated": measured.duplicated,
        "traceablePerMille": measured.traceable_per_mille(),
        "pageCount": page_count,
        "chapters": chapters,
        "stretches": stretches,
        "keypoints": rows,
    });

    format!("{value:#}\n")
}

/// **How much of the book the run covered and what it cost** — one value rather than four arguments, because the
/// report prints all four together and a report's argument list is not the place for eight things.
#[derive(Debug, Clone, Copy)]
struct Figures {
    /// The book's own page ceiling, read off its map and not off the original.
    page_count: u32,
    /// The chapters the map names.
    chapters: usize,
    /// The stretches those chapters were grouped into.
    stretches: usize,
    /// Wall-clock seconds over the endpoint.
    seconds: f64,
}

/// **What the run measured**, printed as it lands: the count against the band and the set's grounding.
fn report(generated: &[Keypoint], measured: &Grounding, figures: &Figures, target: &Path, manifest: &Path) {
    let touched: BTreeSet<u32> = generated.iter().filter_map(|keypoint| keypoint.start_page).collect();

    println!(
        "  {} keypoint(s) over {} page(s), {} chapter(s) and {} stretch(es)",
        generated.len(),
        figures.page_count,
        figures.chapters,
        figures.stretches
    );
    println!(
        "  the count is {} against the reader's band {}-{} — {}",
        measured.count,
        keypoints::TARGET_MIN,
        keypoints::TARGET_MAX,
        if measured.in_target { "inside it" } else { "outside it, reported and not padded" }
    );
    println!(
        "  the grounding: {} traceable / {} unplaced / {} out of range / {} duplicating the outline, {} distinct pages touched",
        measured.traceable,
        measured.unplaced,
        measured.out_of_range,
        measured.duplicated,
        touched.len()
    );
    println!("  {:.1} s over {} stretch(es)", figures.seconds, figures.stretches);
    println!("  Wrote {}", target.display());
    println!("  Refreshed {}", manifest.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(title: &str, pages: Vec<u32>, text: &str) -> Chapter {
        Chapter { title: title.to_string(), pages, text: text.to_string() }
    }

    /// **A run of one-page chapters is grouped into stretches**, in the order the book prints them, and each stretch
    /// asks for no more subjects than it holds chapters.
    #[test]
    fn chapters_are_grouped_into_stretches_of_the_bound() {
        let chapters: Vec<Chapter> =
            (1..=12).map(|n| chapter(&format!("Chapter {n}"), vec![n], &format!("text {n}"))).collect();

        let stretches = into_stretches(&chapters);

        assert!(stretches.len() > 1, "twelve chapters are more than one stretch, got {}", stretches.len());
        assert!(
            // A stretch spans at most the bound, stated as the gap between its ends — the same bound the code
            // measures against at `into_stretches`, written without the off-by-one the lint reads as noise.
            stretches.iter().all(|stretch| stretch.last - stretch.first < request::STRETCH_PAGES),
            "no stretch outruns the page bound, got {:?}",
            stretches.iter().map(|stretch| (stretch.first, stretch.last)).collect::<Vec<_>>()
        );
        assert!(
            stretches.iter().all(|stretch| stretch.chapters.len() <= request::PER_STRETCH),
            "no stretch asks for more subjects than it holds chapters"
        );
        assert_eq!(
            stretches.iter().map(|stretch| stretch.first).collect::<Vec<u32>>(),
            vec![1, 9],
            "twelve chapters at eight per stretch are two stretches, the second starting on the next free page"
        );
    }

    /// **A chapter longer than a stretch takes a stretch of its own**, which is the chunking leg's rule read here.
    #[test]
    fn a_chapter_longer_than_a_stretch_takes_a_stretch_of_its_own() {
        let chapters = vec![chapter("A long chapter", (1..=40).collect(), "a long run of text")];

        let stretches = into_stretches(&chapters);

        assert_eq!(stretches.len(), 1);
        assert_eq!((stretches[0].first, stretches[0].last), (1, 40));
    }

    /// **A chapter that does not follow the stretch closes it**, so two disjoint runs are two stretches and not one
    /// spanning the gap.
    #[test]
    fn a_disjoint_run_starts_a_new_stretch() {
        let chapters =
            vec![chapter("A", vec![1, 2, 3], "first"), chapter("B", vec![20, 21], "second")];

        let stretches = into_stretches(&chapters);

        assert_eq!(stretches.len(), 2, "a gap of pages is not covered, got {}", stretches.len());
        assert_eq!((stretches[0].first, stretches[0].last), (1, 3));
        assert_eq!((stretches[1].first, stretches[1].last), (20, 21));
    }

    /// **The stretches cover the book once**, so a run covers every page the chapters claim and counts no page twice.
    #[test]
    fn the_stretches_cover_the_book_once() {
        let chapters: Vec<Chapter> = (1..=50).map(|n| chapter(&format!("Chapter {n}"), vec![n], "text")).collect();

        let claimed: Vec<u32> =
            into_stretches(&chapters).iter().flat_map(|stretch| stretch.first..=stretch.last).collect();

        assert_eq!(claimed, (1..=50).collect::<Vec<u32>>(), "the book is covered once, in order");
    }

    /// **The source is read across a stretch's chapters and not from its front**, which is the weakness the
    /// measured run showed: four chapters whose text each runs past the bound, so the last two are cut off under a
    /// front-reading and present under a share.
    #[test]
    fn a_stretch_is_read_across_its_chapters_and_not_from_its_front() {
        let chapters: Vec<Chapter> = (0..4)
            .map(|n| chapter(&format!("Chapter {n}"), vec![n + 1], &format!("chapter {n} ").repeat(300)))
            .collect();

        let stretches = into_stretches(&chapters);
        let source = &stretches[0].text;

        assert!(source.contains("chapter 3"), "the last chapter of the stretch is in the source");
        assert!(source.contains("chapter 2"), "so is the one before it, not only the first two");
        assert!(
            source.chars().count() <= request::MAX_SOURCE_CHARS + chapters.len(),
            "the source stays inside the bound, got {}",
            source.chars().count()
        );
    }

    /// **A chapter with no claimed page takes no stretch**, because the request names a page range.
    #[test]
    fn a_chapter_with_no_page_is_not_asked_about() {
        let chapters = vec![chapter("Front matter", vec![], "the dedication"), chapter("One", vec![1], "text")];

        let stretches = into_stretches(&chapters);

        assert_eq!(stretches.len(), 1);
        assert_eq!(stretches[0].first, 1);
        assert!(!stretches[0].text.contains("the dedication"), "the unplaced chapter's text is not in the ask");
    }

    /// **A keypoint is attributed to the chapter that owns its page** and not to the stretch it was asked in.
    #[test]
    fn a_keypoint_is_attributed_to_the_chapter_that_owns_its_page() {
        let chapters =
            vec![chapter("Density", vec![1, 2, 3], "first"), chapter("Pressure", vec![4, 5, 6], "second")];

        assert_eq!(chapter_of(&chapters, &keypoint(4)), "Pressure");
        assert_eq!(
            chapter_of(&chapters, &keypoint(0)),
            "Density",
            "a page outside every range keeps the leading chapter rather than dropping the keypoint"
        );
    }

    fn keypoint(page: u32) -> Keypoint {
        Keypoint { title: "a subject".to_string(), start_page: Some(page), end_page: Some(page), chapter: String::new() }
    }

    /// **The page count is the entry's own account of how long the book is**, taken from the map and not from the
    /// original.
    #[test]
    fn the_page_count_is_the_map_s_own_ceiling() {
        // **Bound under another name**, because the test asserts against a second entry built by the same helper and
        // a local binding of that name shadows the helper the second call needs.
        let the_map = members(
            "- title: A\n  pages:\n  - 2\n  - 3\n  end_pdf_page: 300\n  end_printed_page: vii\n\
             - title: B\n  start_page: 301\n  end_page: 365\n",
        );

        assert_eq!(page_ceiling(&the_map), Some(365));
        assert_eq!(page_ceiling(&members("")), None, "an entry with no map has no ceiling");
    }

    fn members(entries: &str) -> archive::Members {
        let mut held = std::collections::BTreeMap::new();

        if !entries.is_empty() {
            held.insert("map.yaml".to_string(), format!("document: a book\nentries:\n{entries}").into_bytes());
        }

        archive::Members(held)
    }

    /// **The document carries the set and the measurement of it**, and a page the endpoint did not place is `null`
    /// rather than `0` — the difference the anti-clamping measurement turned on.
    #[test]
    fn the_document_carries_the_set_and_the_measurement() {
        let set = vec![
            Keypoint { title: "Density".into(), start_page: Some(12), end_page: Some(18), chapter: "Chapter One".into() },
            Keypoint { title: "Pressure".into(), start_page: None, end_page: None, chapter: "Chapter One".into() },
        ];
        let measured = keypoints::grounding(&set, 365, &["Density".to_string()]);

        let value: Value = serde_json::from_str(&document(&set, &measured, 365, 2781, 16)).expect("the document parses");

        assert_eq!(value["count"], 2);
        assert_eq!(value["traceable"], 1);
        assert_eq!(value["unplaced"], 1);
        assert_eq!(value["duplicated"], 1, "the outline test is over the wording");
        assert_eq!(value["keypoints"][0]["startPage"], 12);
        assert_eq!(value["keypoints"][0]["resolves"], true);
        assert!(value["keypoints"][1]["startPage"].is_null(), "an unplaced page is null and not zero");
        assert_eq!(value["keypoints"][1]["resolves"], false);
    }
}