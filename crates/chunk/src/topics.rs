//! One chapter cut into **topic chunks** at the book's own sub-headings (task `00339`).
//!
//! **The reader, 2026-12-18:** *"For every chapter the asciidoc file will have a single adoc file. As for the
//! markdown variations it will stick with a form of chunking method similar to what it was before but more
//! intelligent chunking where every single chapter is subdivided into different topic chunks."* And the reason:
//! *"Some chapters may be too long for an LLM, and therefore the chunking method in markdown is still needed."*
//!
//! So the AsciiDoc edition stays **one file per chapter** — **34** on the reference book, cut by the layout model
//! (`36cc72976`) — and the markdown edition divides each chapter at the headings the book prints.
//!
//! **The cut is at evidence and not at a character count**, which is the reader's own standard: *"more
//! intelligent chunking"* than the old arithmetic, and the same test `00278` set when it made the character count
//! a floor and not a definition. The sub-headings are the model's: `regions::subtitles` reads **437**
//! `paragraph_title` regions over **257** of **365** pages, and the page a heading opens on is the page the model
//! put the box on — so a topic's range is a fact about the source and not a share of a target.
//!
//! **A chapter with no sub-heading stays one file**, and that is the point of the leg: the count is what the book
//! carries rather than what a target asks for, so a chapter the model read as one block is one chunk.
//!
//! **The chapter's own head is not a topic of itself**, and the reader's rule for the hierarchy is why. The
//! pipeline writes a chapter at **level 1** and its sub-headings at **level 2** and below
//! (`crates/chunk/src/chunk.rs`), so a cut at level 1 would put the chapter under its own name — and the model
//! labels a column's head `doc_title` as well as a sub-title's (`regions::SUBTITLE_LABELS`), so the opener page
//! returns the chapter's name beside its own sub-headings anyway.

use std::collections::HashMap;

use extract::PageText;

use crate::regions;
use crate::syntax::{self, Form};
use crate::Chunk;

/// **One block of a chapter's body**: the heading it opens under, if any, and the lines beneath it.
///
/// `level` is `None` for the prose **above** the first heading, which is the chapter's own opening and not a
/// topic — `split_at_headings` opens the first block before it reads any line, so that prose survives rather than
/// being attached to a heading it does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Block {
    level: Option<usize>,
    title: Option<String>,
    body: Vec<String>,
}

impl Block {
    /// **Whether this block opens a topic**, which is a heading below the chapter's own level.
    fn is_topic(&self) -> bool {
        self.level.is_some_and(|level| level >= 2)
    }

    /// The block's lines, as the chunk's content.
    fn content(&self) -> String {
        self.body.join("\n").trim().to_string()
    }

    /// **Whether the block carries any of the book's own text**, and both readers ask it alike.
    ///
    /// **An anchor is furniture and not text**, and the measurement is why the test has to say so. The assembly
    /// writes `[[chapter-00005-firingarifle]]` under every heading but the chapter's own
    /// (`crates/chunk/src/chunk.rs` → `anchored_headings`), on the AsciiDoc form only, and the derived copy carries
    /// **0** of them. So a heading the book prints with the prose under the *next* one carries a line in one copy
    /// and nothing in the other, and the count in `map.yaml` would answer differently about the same book — which
    /// is the two-copy rule. **Read as furniture**, the two sides agree exactly: measured over *Science of Everyday
    /// Things*, Volume 2, **66** of the **687** headings carry no text of their own, against **66** heading-only
    /// files in the derived copy.
    fn carries_prose(&self) -> bool {
        self.body.iter().any(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with("[[")
        })
    }

    /// **The block written in the form being rendered**, heading first and then the lines under it.
    ///
    /// The heading is written back with [`syntax::heading`] rather than kept as the source line, so a topic in the
    /// AsciiDoc copy carries `==` and one in the markdown copy carries `##`. **The cut is the same on either side**
    /// — `level_of` and `heading_title` count both marks alike — so the two renderings cannot disagree about where
    /// the chapter divides, only about the character that says it.
    fn render(&self, form: Form) -> String {
        let heading = match (self.level, self.title.as_deref()) {
            (Some(level), Some(title)) => Some(syntax::heading(form, level, title)),
            _ => None,
        };

        std::iter::once(heading).flatten().chain([self.content()]).collect::<Vec<_>>().join("\n\n")
    }
}

/// **The blocks that open a file**, in the book's own order — a heading below the chapter's level **and with text
/// under it**.
///
/// **A heading the book prints with nothing under it opens nothing**, and the reader, 2026-12-24: *"one of the
/// markdown file chunks has one line, investigate the reason for this. An llm chunk of one line is not useful
/// probably!"* The file was `00069_Conservation of Linear Momentum_ Rifles and Rockets.md`, **57 bytes** over
/// **two** lines: the heading and a blank one. **The cause is the book's own structure and not a defect** — the book
/// prints a part title whose prose sits under the *next* heading, so `Conservation of Linear Momentum: Rifles and
/// Rockets` is followed immediately by `FIRING A RIFLE`, whose body is the prose. **The heading is not dropped**, it
/// travels into the next file that has text, because it is an outline entry the book prints and the canonical copy
/// keeps it; the merge is the shape [`subdivide`] already takes of a chapter's head at `(0, false)`.
///
/// **Both readers run this one function**, and that is what keeps the record honest: `map.yaml` asks how many
/// markdown files a chapter carries (`crates/cli/src/commands/chunk.rs`), so a heading that takes no file must not
/// be counted as one either. Measured over the same book, **66** of **687** headings carry no text of their own.
fn opened_topics(blocks: &[Block]) -> Vec<usize> {
    blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| block.is_topic() && block.carries_prose())
        .map(|(index, _)| index)
        .collect()
}

/// **One topic of a chapter**: the heading the book prints, the title the chunk carries, and the pages it covers.
///
/// **The reader, 2026-12-18:** *"do we have the information in the yaml file on how many chunk files in markdown
/// (topics) belong to a single chapter? This information will be useful for when the user asks cruncher about a
/// certain topic, the LLM needs to be aware of the chapter boundary to decide if they will process all the chunks
/// in that boundary or some of the chunks but at least they will know the boundaries of the chapter."*
///
/// So the record is **the chapter's boundary made checkable**: every topic one chapter carries sits in a list under
/// that chapter's own record, and its pages run from the page its heading opens on to the page the next one opens
/// on. `map.yaml` and the derived copy read this one list, so the count the record carries cannot disagree with the
/// count of files.
///
/// **The chapter's name is in the record and not in the title** — the reader, 2026-12-24: *"Drop the prefix."* The
/// boundary is carried by the nesting, so the title carries the heading alone and nothing is duplicated.
///
/// **Measured on the reference book** (`00339`, 2026-12-18): **34** records all carry a count, the counts sum to
/// **1287** against **1286** markdown files — the one file of difference is `llm.rs::compact` folding the front
/// matter's own files into one, and it closes when the front matter becomes one record (round 7) — **348** topics
/// carry a page and **939** carry none, and **no run lists a page twice**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    /// **The heading the book prints**, the same title the chunk's own file carries. The chapter is **not** in it —
    /// the reader, 2026-12-24: *"Drop the prefix"* — because the record below already sits inside the chapter's own.
    pub title: String,
    /// **The page the heading opens on, and only when the model put a box there.**
    ///
    /// `None` is the honest answer and the measurement is why. The book prints **1 266** level-2 headings and the
    /// model labels **437** `paragraph_title` regions over **257** of **365** pages, so about a third of the
    /// headings have a page and the rest have none. Falling those back to the chapter's first page — which the
    /// first version did — made every unplaced topic claim the whole span to the next one, and `map.yaml` went
    /// **19 456 → 302 784 bytes** with **16 026** page lines over a **365**-page book. A topic with no page says
    /// so, and the chapter's own record keeps the span.
    pub start_page: Option<u32>,
    /// The page the next topic opens on, less one — or the chapter's own end on the last placed topic. `None`
    /// wherever `start_page` is `None`.
    pub end_page: Option<u32>,
}

/// **Every topic one chapter carries**, in the order the book prints them, **and the pages are enumerated**.
///
/// The chapter's own opening is **the first topic**, so a chapter with no sub-heading carries **one** and the
/// count is evidence and not a target. The enumeration is the reader's standing rule — *"I prefer yaml to hold the
/// actual pages and not use - to represent a range"* — applied at the topic grain, and the topics **tile** the
/// chapter, so a page is listed once and never twice.
///
/// **The cost is measured and not assumed**: **2 142** page lines over a **365**-page book, because **348** of the
/// **1 287** topics carry a page and the other **939** carry none — the earlier version fell those back to the
/// chapter's first page and the enumeration ran **16 026** lines.
#[must_use]
pub fn topics_of(chapter: &Chunk, pages: &[PageText]) -> Vec<Topic> {
    let blocks = split_at_headings(&chapter.content, &chapter.title);
    let opened_on = pages_by_subtitle(pages, chapter);

    let opened = opened_topics(&blocks);

    let from = chapter.start_page.unwrap_or(1);

    // **A chapter with no sub-heading is one topic covering the whole chapter**, and that is the case the reader's
    // question turns on: the count in the record is then **1**, which is the truth about a chapter the book prints
    // as one block. Its pages are the chapter's own, so it carries a range.
    if opened.is_empty() {
        return vec![Topic { title: chapter.title.clone(), start_page: Some(from), end_page: Some(chapter.end_page.unwrap_or(from).max(from)) }];
    }

    let topics: Vec<&Block> = opened.iter().map(|index| &blocks[*index]).collect();
    let first = first_opening(&topics, &opened_on);

    let mut found: Vec<Topic> = Vec::with_capacity(topics.len() + usize::from(keeps_an_opening(first, from)));

    // **The chapter's own opening is the first topic** — and only when there is one to keep. It runs to the page
    // the first sub-heading opens on, and its pages are the chapter's own, so this one always carries a range.
    //
    // **The condition is the measured defect**, not a preference. `00003_INTRODUCTION` opens on page 5 and its
    // first sub-heading also opens on page 5, so keeping the opening unconditionally recorded pages **5, 6, 7**
    // twice — once under the chapter's own topic and once under the first placed one — and the whole book
    // enumerated **2 163** page lines over **365** pages. Where the first sub-heading opens on the chapter's own
    // first page there is no opening to keep, the topics tile from that page, and [`subdivide`] merges the opening
    // into the first topic so no line is lost.
    if keeps_an_opening(first, from) {
        found.push(Topic {
            title: chapter.title.clone(),
            start_page: Some(from),
            end_page: Some(first.map(|page| page.saturating_sub(1)).unwrap_or(chapter.end_page.unwrap_or(from)).max(from)),
        });
    }

    // **The next topic's opening closes this one**, so the ranges tile the chapter and no page is claimed twice —
    // but only where the model put a box on the page, and the two ends are independent facts.
    for (position, block) in topics.iter().enumerate() {
        let key = block.title.clone().unwrap_or_default().to_lowercase();
        let start = opened_on.get(&key).copied();

        let next = topics.get(position + 1).and_then(|following| opened_on.get(&following.title.clone().unwrap_or_default().to_lowercase()).copied());

        let end = match (start, next) {
            // **A placed topic closes on the page before the next one opens**, which is what tiles the chapter.
            (Some(open), Some(closes)) => Some(closes.saturating_sub(1).max(open)),
            // **The last placed topic runs to the chapter's own end**, and the chapter's end is a fact.
            (Some(open), None) => chapter.end_page.map(|end| end.max(open)),
            // **An unplaced topic carries no range at all**, and the chapter's record keeps the span.
            (None, _) => None,
        };

        found.push(Topic { title: topic_title(&chapter.title, block.title.as_deref()), start_page: start, end_page: end });
    }

    found
}

/// **Whether the chapter keeps a topic of its own opening**, and both readers ask it.
///
/// [`topics_of`] records the opening as topic zero and [`subdivide`] writes it as a file, so the two have to
/// answer the same question or the count in `map.yaml` and the count of files drift apart by one on every chapter
/// whose first sub-heading shares the chapter's first page. Measured: with the opening kept unconditionally the
/// whole book enumerated **2 163** page lines over **365** pages and the recorded topics ran two past the files.
fn keeps_an_opening(first: Option<u32>, from: u32) -> bool {
    first.is_none_or(|page| page > from)
}

/// **The topic chunks one chapter divides into**, in the order the book prints them (task `00339`).
///
/// The first chunk is **the chapter's own opening** — every line above the first sub-heading, the chapter's head
/// included — and each following chunk is one sub-heading's section. So a chapter divides into *one more* chunk
/// than it has sub-headings, and a chapter with none stays whole.
///
/// **The opening is left out when the first sub-heading shares the chapter's first page**, and the lines are
/// merged into the first topic instead. That is the case [`topics_of`] measures: the two would otherwise claim the
/// same page twice and the count in `map.yaml` would run past the count of files.
///
/// Each topic carries **the chapter's own level**, because a topic is a part of a chapter and not a chapter of its
/// own. **The pages come from [`topics_of`]** and not from a second reading, which is what keeps the count in
/// `map.yaml` equal to the count of files this writes.
#[must_use]
pub fn subdivide(chapter: &Chunk, pages: &[PageText], form: Form) -> Vec<Chunk> {
    let blocks = split_at_headings(&chapter.content, &chapter.title);

    let opened = opened_topics(&blocks);
    if opened.is_empty() {
        return vec![chapter.clone()];
    }

    // **The cut takes positions from the chapter's own**, so a topic a reader opens before the copy is
    // renumbered still has a file name and two files never share one. `00339`'s numbering lands in
    // `crates/chunk/src/llm.rs`, which renumbers the whole copy positionally at the close.
    let from = name_position(&chapter.name);

    let ranges = topics_of(chapter, pages);
    let topics: Vec<&Block> = opened.iter().map(|index| &blocks[*index]).collect();
    let keeps = keeps_an_opening(first_opening(&topics, &pages_by_subtitle(pages, chapter)), chapter.start_page.unwrap_or(1));

    // **The lines above the first sub-heading**, which are either a file of their own or the first topic's opening.
    // `keeps` decides which, and the text is read once either way — `std::mem::take` empties it in the branch that
    // consumes it so the loop below cannot borrow a moved value.
    let mut opening = blocks
        .iter()
        .take(opened[0])
        .map(|block| block.render(form))
        .collect::<Vec<_>>()
        .join("\n\n");

    // **The headings that carry no text, and the file each one travels into** — the next one that has text, and
    // the last when there is no next, which is a title the book prints after the chapter's own prose ends. **The
    // headings before the first topic are already carried** by `opening` below, so they are not counted twice.
    let mut carried: HashMap<usize, Vec<String>> = HashMap::new();
    let mut pending: Vec<String> = Vec::new();
    let mut standing = 0usize;

    for block in blocks.iter() {
        if !block.is_topic() {
            continue;
        }
        if block.carries_prose() {
            if !pending.is_empty() {
                carried.entry(standing).or_default().append(&mut pending);
            }
            standing += 1;
        } else {
            pending.push(block.render(form).trim().to_string());
        }
    }

    if !pending.is_empty() {
        // **`opened` is not empty**, so at least one topic carried text and `standing` is at least one.
        carried.entry(standing - 1).or_default().append(&mut pending);
    }

    let mut cut: Vec<Chunk> = Vec::with_capacity(topics.len() + usize::from(keeps));

    if keeps {
        cut.push(Chunk {
            name: chapter.name.clone(),
            title: chapter.title.clone(),
            content: std::mem::take(&mut opening),
            start_page: ranges.first().and_then(|topic| topic.start_page),
            end_page: ranges.first().and_then(|topic| topic.end_page),
            level: chapter.level,
                printed_start: chapter.printed_start.clone(),
        });
    }

    for (position, block) in topics.iter().enumerate() {
        let title = topic_title(&chapter.title, block.title.as_deref());
        let range = ranges.get(position + usize::from(keeps));

        // **The opening merges into the first topic when there is no opening of its own.** Those lines are the
        // chapter's head and the page's own title, and dropping them would leave the first file carrying no
        // chapter name at all — the reader's question is that the LLM know the chapter boundary, so the name has
        // to be in the file and not only in the record. **The first topic is the first one with text under it**,
        // which is `position == 0` now that [`opened_topics`] has taken the bare headings out.
        //
        // **The headings that travel in are written ahead of the topic's own heading**, in the order the book
        // prints them, so a reader meets the part title and then the section under it rather than the reverse.
        let content = joined([
            if position == 0 && !keeps { opening.clone() } else { String::new() },
            carried.get(&position).map(|headings| headings.join("\n\n")).unwrap_or_default(),
            block.render(form),
        ]);

        cut.push(Chunk {
            name: crate::chunk::paged_name(from + position + usize::from(keeps), &title, form),
            title,
            content,
            start_page: range.and_then(|topic| topic.start_page),
            end_page: range.and_then(|topic| topic.end_page),
            level: chapter.level,
                printed_start: chapter.printed_start.clone(),
        });
    }

    cut
}

/// **The parts of one file, in the order the page prints them.**
///
/// **An empty part is skipped rather than written**, and the reader's one-line file is why: a heading with nothing
/// under it renders as the heading and a trailing blank line, so the file came out **two** lines for one line of
/// text. Skipping the empty part is what makes the mark and the blank agree.
fn joined(parts: [String; 3]) -> String {
    parts.into_iter().filter(|part| !part.trim().is_empty()).collect::<Vec<_>>().join("\n\n")
}

/// **The position a chunk's own file name carries**, which is the position its topics count from.
///
/// [`crate::chunk::paged_name`] writes `{:05}_…`, so the leading run is the position and the rest of the name is
/// the title; anything else — an un-numbered name a caller built by hand — reads as position **0**, which is the
/// copy's own first place and not a guess at the chapter's.
fn name_position(name: &str) -> usize {
    name.split_once('_').and_then(|(position, _)| position.parse::<usize>().ok()).unwrap_or(0)
}

/// **The page the first topic opens on**, which is where the chapter's own opening ends.
fn first_opening(topics: &[&Block], opened_on: &HashMap<String, u32>) -> Option<u32> {
    topics.first().and_then(|block| opened_on.get(&block.title.clone().unwrap_or_default().to_lowercase()).copied())
}

/// **The page each of the chapter's sub-headings opens on**, by case-folded title.
///
/// **The chapter's own head is not a sub-heading**, and the reason is that it is the chapter. **The first page
/// carrying a title wins**, so a heading the book prints twice opens one topic and not two.
fn pages_by_subtitle(pages: &[PageText], chapter: &Chunk) -> HashMap<String, u32> {
    let own = chapter.title.trim().to_lowercase();
    let from = chapter.start_page.unwrap_or(1);
    let to = chapter.end_page.unwrap_or(from);

    let mut opened: HashMap<String, u32> = HashMap::new();

    for page in pages.iter().filter(|page| page.n >= from && page.n <= to) {
        for title in regions::subtitles(page) {
            let key = title.to_lowercase();
            if key == own || key.is_empty() {
                continue;
            }
            opened.entry(key).or_insert(page.n);
        }
    }

    opened
}

/// **The chapter's body split at its own heading lines** (task `00339`).
///
/// `syntax::level_of` and `syntax::heading_title` are **form-free** — AsciiDoc counts `=` and CommonMark counts
/// `#`, and both stop at the space — so the same split runs on either rendering and the two cannot disagree about
/// where the cuts are. That is the property the reader's two-copy rule turns on: the copies are renderings of one
/// reading, and a cut that depended on the mark would make them disagree.
///
/// `chapter` is the chapter's own name, and it is read here because the one heading the split does **not** open is
/// decided by it (task `00399`).
fn split_at_headings(content: &str, chapter: &str) -> Vec<Block> {
    // **The first block is open before any line is read**, so the prose above the chapter's first heading is a
    // block of its own and is not lost against a heading it does not have.
    let mut blocks: Vec<Block> = vec![Block { level: None, title: None, body: Vec::new() }];

    for line in content.lines() {
        let trimmed = line.trim();

        // **A heading carrying a leader is a contents entry, and not a topic** (task `00339`). Measured on the
        // reference book's `00003_INTRODUCTION.adoc`, which prints 13 level-2 headings and one of them is
        // `== Introduction.............................................v Advisory Board .........` — a contents
        // line the writer promoted, dot leader intact. Cutting there gave the topic the title
        // `INTRODUCTION — Introduction....v Advisory Board....vii`, which is an entry and not a heading, so the
        // line stays in the body and `front_matter`'s own rule 11 keeps reading it as an entry.
        match syntax::level_of(trimmed).filter(|_| !is_a_contents_entry(trimmed)) {
            // **The chapter's own name in the page's display setting is not a second heading** (task `00399`), and
            // the canonical edition takes the line off in `chunk::anchored_headings` — which runs on the AsciiDoc
            // form only. Read here as well, on the same test, so the two copies carry the same headings: measured
            // over *Science of Everyday Things*, Volume 2, one of the **1 349** derived headings was
            // `MatterSTRUCTURE OF MATTER` under *Structure of Matter* and the reader's copy carried **1 292**.
            // **The line goes and the words go with it**, because the page printed the fragment under the chapter
            // that already carries the name.
            Some(_) if crate::chunk::repeats_the_chapter(syntax::heading_title(trimmed).unwrap_or(""), chapter) => {}
            Some(level) => blocks.push(Block {
                level: Some(level),
                title: syntax::heading_title(trimmed).map(str::to_string),
                body: Vec::new(),
            }),
            None => {
                if let Some(open) = blocks.last_mut() {
                    open.body.push(line.to_string());
                }
            },
        }
    }

    blocks
}

/// **Whether a heading line is a contents entry rather than a heading**, read off the leader it carries.
///
/// `front_matter::dot_runs` counts runs of three or more dots, and a contents entry prints them between a title
/// and its page — p4's `Frame of Reference..... 3` carries **five**. **One run is the bar here and not the page's
/// `MIN_ENTRIES`**, because that bar counts entries over a whole page and this reads one line: a single leader on
/// a heading line is the page saying *entry*, and nothing else prints one.
fn is_a_contents_entry(line: &str) -> bool {
    syntax::heading_title(line).is_some_and(|title| crate::front_matter::dot_runs(title) >= 1)
}

/// **A topic's title is the heading the book prints, and the chapter is not prefixed onto it** — the reader,
/// 2026-12-24: *"Drop the prefix."*
///
/// **The chapter's name was carried because the model should know which chapter a passage sits in**, and the
/// boundary is still carried: the topic is written **inside** the chapter's own record in `map.yaml`
/// (`crates/chunk/src/map.rs` → `topics:` under `entries:`), so the chapter is the parent and the name does not
/// have to travel in the title to be recoverable. What the prefix bought was a second copy of a fact the record
/// already holds, and **1 208 of 1 213** topic titles carried it.
///
/// **The chapter's name stands where the book prints no heading**, which is the chapter's own opening: there is no
/// heading to use, so the chapter's name is the only title the topic has.
fn topic_title(chapter: &str, heading: Option<&str>) -> String {
    match heading.filter(|heading| !heading.trim().is_empty()) {
        Some(heading) => heading.to_string(),
        None => chapter.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(number: u32, sub_titles: &[&str]) -> PageText {
        let regions = sub_titles
            .iter()
            .map(|title| extract::engine::layout::Region {
                label: "paragraph_title".to_string(),
                score: 0.9,
                x: 0.0,
                y: 0.0,
                right: 100.0,
                bottom: 0.0,
                text: (*title).to_string(),
            })
            .collect();

        PageText { baseline_columns: false, n: number, text: String::new(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions, edges: Vec::new(), spans: Vec::new() }
    }

    fn chapter(title: &str, content: &str, start: u32, end: u32) -> Chunk {
        Chunk { name: String::new(), title: title.to_string(), content: content.to_string(), start_page: Some(start), end_page: Some(end), level: 0, printed_start: None }
    }

    /// **A chapter with no sub-heading stays one file**, and the count is what the book carries rather than what
    /// a target asks for.
    #[test]
    fn a_chapter_with_no_sub_heading_stays_whole() {
        let chapter = chapter("Frame of Reference", "= Frame of Reference\n\nA complex level.", 9, 18);

        let topics = subdivide(&chapter, &[page(9, &[]), page(10, &[])], Form::AsciiDoc);

        assert_eq!(topics.len(), 1, "nothing to cut at: {topics:?}");
        assert_eq!(topics[0].title, "Frame of Reference");
        assert_eq!(topics[0].content, "= Frame of Reference\n\nA complex level.", "the chapter survives whole");
    }

    /// **A chapter divides at the sub-headings and the ranges tile it**, with the chapter's own opening first.
    #[test]
    fn a_chapter_divides_at_the_sub_headings_and_the_ranges_tile_it() {
        let chapter = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n== Conservation of Mass\n\nMass itself is relative.\n\n== Energy\n\nEnergy is conserved.",
            33,
            48,
        );
        let pages = vec![page(36, &["Conservation of Mass"]), page(40, &["Energy"])];

        let topics = subdivide(&chapter, &pages, Form::AsciiDoc);

        assert_eq!(topics.len(), 3, "the chapter's own opening, then each sub-heading: {topics:?}");
        assert_eq!(topics[0].title, "Conservation Laws", "the opening keeps the chapter's name");
        assert_eq!(topics[0].end_page, Some(35), "the first sub-heading opens on 36");
        assert_eq!(topics[1].title, "Conservation of Mass", "the heading alone: the chapter is the record above it");
        assert_eq!(topics[1].start_page, Some(36), "the page the model put the box on");
        assert_eq!(topics[1].end_page, Some(39), "the next topic opens on 40");
        assert_eq!(topics[2].start_page, Some(40));
        assert_eq!(topics[2].end_page, Some(48), "bounded by the chapter's own end");
    }

    /// **The chapter's own head is not a topic of itself**, and the reason is that the model labels a column's
    /// head `doc_title` as well as a sub-title's, so the opener page returns the chapter's name beside its own.
    #[test]
    fn the_chapters_own_head_is_not_a_topic_of_itself() {
        let chapter = chapter("Density and Volume", "= Density and Volume\n\n== Mass\n\nA measure.", 27, 32);
        let pages = vec![page(27, &["Density and Volume"]), page(28, &["Mass"])];

        let topics = subdivide(&chapter, &pages, Form::AsciiDoc);

        // **The chapter's name is carried once, by the opening**, and the heading topic carries the heading. The
        // earlier form of this test asserted the composed title did not repeat the chapter — *"Density and Volume —
        // Density and Volume"* — and once the prefix is dropped that assertion holds by construction and tests
        // nothing, so it is pointed at what still has to hold.
        assert_eq!(topics[0].title, "Density and Volume", "the opening keeps the chapter's name");
        assert_eq!(topics[1].title, "Mass", "the heading topic carries the heading and not the chapter");
        assert_eq!(topics.iter().filter(|topic| topic.title == "Density and Volume").count(), 1, "the chapter's name is carried once: {topics:?}");
        assert_eq!(topics.iter().filter(|topic| topic.start_page == Some(27)).count(), 1, "one opening on the chapter's first page");
        assert_eq!(topics[1].start_page, Some(28));
    }

    /// **A sub-heading the book prints twice opens one topic**, so the first page carrying it wins and a repeated
    /// sub-title does not claim a second range.
    #[test]
    fn a_sub_heading_printed_twice_opens_one_topic() {
        let chapter = chapter(
            "Laws of Motion",
            "= Laws of Motion\n\n== Inertia\n\nFirst.\n\n== Momentum\n\nSecond.",
            63,
            81,
        );
        let pages = vec![page(64, &["Inertia"]), page(70, &["Inertia"]), page(75, &["Momentum"])];

        let topics = subdivide(&chapter, &pages, Form::AsciiDoc);

        assert_eq!(topics.len(), 3);
        assert_eq!(topics[1].start_page, Some(64), "the first page carrying it");
    }

    /// **The prose above the first sub-heading is kept**, and it is the chapter's own opening rather than a topic.
    #[test]
    fn the_prose_above_the_first_sub_heading_is_kept() {
        let chapter = chapter("Kinematics", "= Kinematics\n\nAn opening paragraph.\n\n== Particle Dynamics\n\nThe part.", 19, 26);
        let pages = vec![page(21, &["Particle Dynamics"])];

        let topics = subdivide(&chapter, &pages, Form::AsciiDoc);

        assert_eq!(topics.len(), 2, "{topics:?}");
        assert_eq!(topics[0].title, "Kinematics");
        assert_eq!(topics[0].start_page, Some(19));
        assert!(topics[0].content.contains("An opening paragraph."), "the prose survives: {}", topics[0].content);
        assert!(topics[0].content.contains("= Kinematics"), "the chapter's own head survives: {}", topics[0].content);
    }

    /// **A topic never reaches past the chapter it belongs to**, which is what keeps the ranges tiling the book.
    #[test]
    fn a_topic_is_bounded_by_its_own_chapter() {
        let chapter = chapter("Friction", "= Friction\n\n== Rolling\n\nRolling resistance.", 56, 62);
        let pages = vec![page(60, &["Rolling"]), page(90, &["Later"])];

        let topics = subdivide(&chapter, &pages, Form::AsciiDoc);

        assert!(topics.iter().all(|topic| topic.end_page.unwrap_or(0) <= 62), "bounded by the chapter: {topics:?}");
        assert_eq!(topics.len(), 2);
    }

    /// **A body with no heading line is one chunk**, so a chapter the writer left unheaded is not divided by an
    /// empty cut.
    #[test]
    fn a_body_with_no_heading_line_is_one_chunk() {
        let chapter = chapter("Imprint", "A colophon with no headings at all.", 2, 2);

        assert_eq!(subdivide(&chapter, &[page(2, &[])], Form::AsciiDoc).len(), 1);
    }

    /// **The two copies cut at the same place and carry their own marks**, which is what the reader's two-copy rule
    /// turns on: one reading rendered twice, so the division is a fact and the mark is the rendering.
    #[test]
    fn the_two_forms_cut_at_the_same_place_and_carry_their_own_marks() {
        let pages = vec![page(40, &["Energy"])];

        let canonical = subdivide(
            &chapter("Conservation Laws", "= Conservation Laws\n\n== Energy\n\nEnergy is conserved.", 33, 48),
            &pages,
            Form::AsciiDoc,
        );
        let derived = subdivide(
            &chapter("Conservation Laws", "# Conservation Laws\n\n## Energy\n\nEnergy is conserved.", 33, 48),
            &pages,
            Form::Markdown,
        );

        assert_eq!(canonical.len(), derived.len(), "the same number of topics: {derived:?}");
        assert_eq!(
            canonical.iter().map(|chunk| chunk.title.as_str()).collect::<Vec<_>>(),
            derived.iter().map(|chunk| chunk.title.as_str()).collect::<Vec<_>>(),
            "the same topics in the same order",
        );

        assert!(canonical[1].content.starts_with("== Energy"), "the canonical copy carries AsciiDoc: {}", canonical[1].content);
        assert!(derived[1].content.starts_with("## Energy"), "the derived copy carries markdown: {}", derived[1].content);
        assert!(canonical[0].content.contains("= Conservation Laws"), "the chapter's own head keeps its form: {}", canonical[0].content);
    }

    /// **The count in the record is the count of files** (the reader, 2026-12-18: *"how many chunk files in
    /// markdown (topics) belong to a single chapter?"*), and the two come from one list — `subdivide` writes the
    /// files and `topics_of` records them, so neither can carry a number the other did not produce.
    #[test]
    fn the_recorded_count_is_the_count_of_files() {
        let chapter = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n== Conservation of Mass\n\nMass itself is relative.\n\n== Energy\n\nEnergy is conserved.",
            33,
            48,
        );
        let pages = vec![page(36, &["Conservation of Mass"]), page(40, &["Energy"])];

        let topics = topics_of(&chapter, &pages);
        let files = subdivide(&chapter, &pages, Form::Markdown);

        assert_eq!(topics.len(), files.len(), "the record and the copy carry one count: {topics:?}");
        assert_eq!(topics.len(), 3, "the chapter's own opening, then each sub-heading");
    }

    /// **A chapter the book prints as one block records one topic**, which is what the reader's question needs:
    /// the count in the record is evidence about the book and not a target the pipeline reaches for.
    #[test]
    fn a_chapter_with_no_sub_heading_records_one_topic() {
        let chapter = chapter("Frame of Reference", "= Frame of Reference\n\nA complex level.", 9, 18);

        let topics = topics_of(&chapter, &[page(9, &[]), page(10, &[])]);

        assert_eq!(topics.len(), 1, "{topics:?}");
        assert_eq!(topics[0].title, "Frame of Reference", "the chapter's own name, not a topic under it");
        assert_eq!(topics[0].start_page, Some(9));
        assert_eq!(topics[0].end_page, Some(18), "the chapter's whole span");
    }

    /// **The topics tile the chapter and every page is listed once**, which is what makes the reader's
    /// enumeration affordable at the topic grain: the whole book costs **365** lines and not one per page per
    /// topic.
    #[test]
    fn the_topics_tile_the_chapter_and_list_every_page_once() {
        let chapter = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n== Conservation of Mass\n\nMass itself is relative.\n\n== Energy\n\nEnergy is conserved.",
            33,
            48,
        );
        let pages = vec![page(36, &["Conservation of Mass"]), page(40, &["Energy"])];

        let topics = topics_of(&chapter, &pages);
        let listed: Vec<u32> = topics.iter().filter_map(|topic| topic.start_page.zip(topic.end_page)).flat_map(|(start, end)| start..=end).collect();

        let counted: usize = topics.iter().filter_map(|topic| topic.start_page.zip(topic.end_page)).map(|(start, end)| u64::from(end - start + 1)).sum::<u64>() as usize;
        assert_eq!(listed.len(), counted, "no page is listed twice");
        assert!(
            listed.windows(2).all(|pair| pair[0] + 1 == pair[1]),
            "the pages run on without a gap or a repeat: {listed:?}"
        );
        assert_eq!(listed.first(), Some(&33), "the chapter opens on its own first page");
        assert_eq!(listed.last(), Some(&48), "and closes on its own last page");
    }

    /// **A topic carries the heading, and the chapter carries the boundary** — the reader, 2026-12-24: *"Drop the
    /// prefix."* The reader's question was that the model see which chapter's pages a topic sits inside, and the
    /// nesting answers it: the list is under the chapter's own record, so the chapter is the parent and the title
    /// need not repeat it.
    #[test]
    fn a_topic_carries_the_heading_and_the_chapter_carries_the_boundary() {
        let chapter = chapter("Conservation Laws", "= Conservation Laws\n\n== Energy\n\nEnergy is conserved.", 33, 48);
        let pages = vec![page(40, &["Energy"])];

        let topics = topics_of(&chapter, &pages);

        assert_eq!(topics[1].title, "Energy", "the heading alone: the chapter is the record this list sits under");
        assert_eq!(topics[1].start_page, Some(40), "the page the model put the heading on");
        assert_eq!(topics[1].end_page, Some(48), "bounded by the chapter");
    }

    /// **A heading carrying a leader is a contents entry and not a topic** (task `00339`). Measured on the
    /// reference book's `00003_INTRODUCTION.adoc`, which prints **13** level-2 headings and one of them is
    /// `== Introduction.............................................v Advisory Board .........` — a contents line
    /// the writer promoted with its leader intact, which cut a topic titled `INTRODUCTION — Introduction....v`.
    #[test]
    fn a_contents_entry_is_not_a_topic() {
        let chapter = chapter(
            "INTRODUCTION",
            "= INTRODUCTION\n\n== Overview of the Series\n\nThe series.\n\n== Introduction.............................................v Advisory Board .........\n\nThe list.",
            5,
            7,
        );

        let topics = topics_of(&chapter, &[page(5, &["Overview of the Series"])]);

        // **One topic, at index 0** — the contents line does not cut, and the chapter keeps no opening of its own
        // because its first sub-heading opens on the chapter's first page (`keeps_an_opening`).
        assert_eq!(topics.len(), 1, "the real heading cuts and the contents line does not: {topics:?}");
        assert_eq!(topics[0].title, "Overview of the Series");
        assert_eq!(topics[0].start_page, Some(5), "the chapter's own first page, not a second claim on it");
        assert!(
            topics.iter().all(|topic| !topic.title.contains("...")),
            "no topic carries a leader: {topics:?}",
        );
    }

    /// **No page is claimed twice** (task `00339`, the measured defect). The reader's standing rule is that the
    /// record holds the actual pages, so a page listed under two topics is two facts for one page: measured on the
    /// reference book the enumeration ran **2 163** lines over **365** pages while `00003_INTRODUCTION` listed
    /// **5, 6, 7** under both the chapter's own topic and the first placed one.
    #[test]
    fn a_chapter_whose_first_sub_heading_shares_its_first_page_tiles_from_that_page() {
        let chapter = chapter("INTRODUCTION", "= INTRODUCTION\n\n== Overview of the Series\n\nThe series.", 5, 7);

        let topics = topics_of(&chapter, &[page(5, &["Overview of the Series"])]);

        assert_eq!(topics.len(), 1, "there is no opening to keep: {topics:?}");
        assert_eq!(topics[0].start_page, Some(5));
        assert_eq!(topics[0].end_page, Some(7), "the chapter's own end");

        let files = subdivide(&chapter, &[page(5, &["Overview of the Series"])], syntax::FORM);

        assert_eq!(files.len(), 1, "one file, and it carries the chapter's head: {files:?}");
        assert!(files[0].content.contains("= INTRODUCTION") || files[0].content.contains("# INTRODUCTION"), "the chapter's own name survives the cut: {}", files[0].content);
        assert!(files[0].content.contains("Overview of the Series"), "and the topic's own heading: {}", files[0].content);
        assert_eq!(files[0].start_page, Some(5));
    }

    /// **A heading the model put no box on carries no page**, and the chapter's record keeps the span. The
    /// measurement is why: **1 266** level-2 headings against **437** `paragraph_title` regions over **257** pages,
    /// so about a third have a page and falling the rest back to the chapter's first page made every unplaced
    /// topic claim the whole span — `map.yaml` went **19 456 → 302 784 bytes** over a **365**-page book.
    #[test]
    fn an_unplaced_heading_carries_no_page_and_the_chapter_keeps_the_span() {
        let chapter = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n== Placed\n\nOne.\n\n== Unplaced\n\nTwo.",
            33,
            48,
        );
        let pages = vec![page(36, &["Placed"])];

        let topics = topics_of(&chapter, &pages);

        assert_eq!(topics[1].start_page, Some(36), "the page the model put the box on");
        assert_eq!(topics[2].start_page, None, "the heading the model did not label");
        assert_eq!(topics[2].end_page, None, "and no range to claim");
        assert_eq!(chapter.end_page, Some(48), "the chapter's own span is untouched");
    }

    /// **The lines of a file that are the book's own text** — not a mark, not an anchor, not blank. The reader's
    /// one-line file is a heading and a blank line, so this is the test that says whether a file carries anything.
    fn prose_lines(content: &str) -> Vec<&str> {
        content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with('=') && !line.starts_with("[["))
            .collect()
    }

    /// **A heading the book prints with no text under it takes no file of its own** — the reader, 2026-12-24:
    /// *"one of the markdown file chunks has one line, investigate the reason for this. An llm chunk of one line is
    /// not useful probably!"* The file was `00069_Conservation of Linear Momentum_ Rifles and Rockets.md`, and the
    /// cause is the book's own structure: a part title whose prose sits under the **next** heading.
    #[test]
    fn a_heading_with_no_text_under_it_takes_no_file() {
        let chapter = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\nAn opening paragraph.\n\n== Conservation of Mass\n\nMass itself is relative.\n\n== Conservation of Linear Momentum: Rifles and Rockets\n\n== Firing a Rifle\n\nA rifle recoils.",
            33,
            48,
        );
        let pages = vec![page(36, &["Conservation of Mass"]), page(40, &["Firing a Rifle"])];

        let files = subdivide(&chapter, &pages, Form::Markdown);

        assert_eq!(files.len(), 3, "the chapter's opening and the two headings that carry text: {files:?}");
        assert!(
            files.iter().all(|file| !prose_lines(&file.content).is_empty()),
            "every file carries the book's text: {files:?}"
        );
        assert!(
            files[2].content.contains("Conservation of Linear Momentum"),
            "the bare heading travels into the file under it: {}",
            files[2].content
        );
        assert!(files[2].content.contains("A rifle recoils."), "and the prose is the topic's own");
        assert!(
            files[2].content.ends_with("A rifle recoils."),
            "the heading is written ahead of the topic and leaves no trailing blank line: {}",
            files[2].content
        );
    }

    /// **An anchor is furniture, and both copies read it the same way** — the assembly writes
    /// `[[chapter-00005-firingarifle]]` under every heading on the AsciiDoc form only, so the same page carries a
    /// line on one side and nothing on the other. The count in `map.yaml` has to answer alike about the book.
    #[test]
    fn an_anchor_under_a_heading_is_not_text() {
        let canonical = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n== Conservation of Mass\n\nMass itself is relative.\n\n== Conservation of Linear Momentum\n\n[[chapter-00005-firingarifle]]\n\n== Firing a Rifle\n\nA rifle recoils.",
            33,
            48,
        );
        let derived = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n## Conservation of Mass\n\nMass itself is relative.\n\n## Conservation of Linear Momentum\n\n## Firing a Rifle\n\nA rifle recoils.",
            33,
            48,
        );
        let pages = vec![page(36, &["Conservation of Mass"]), page(40, &["Firing a Rifle"])];

        let written = subdivide(&canonical, &pages, Form::AsciiDoc);
        let read = subdivide(&derived, &pages, Form::Markdown);

        assert_eq!(written.len(), read.len(), "the anchor does not make a topic of a bare heading: {written:?} vs {read:?}");
        assert_eq!(topics_of(&canonical, &pages).len(), topics_of(&derived, &pages).len(), "and the record agrees");
    }

    /// **The record and the copy move together**, which is the invariant the reader's question turns on: `map.yaml`
    /// asks how many markdown files a chapter carries, so a heading that takes no file is not counted as one.
    #[test]
    fn the_record_and_the_copy_agree_when_a_heading_carries_no_text() {
        let chapter = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n== Conservation of Mass\n\nMass itself is relative.\n\n== Conservation of Linear Momentum\n\n== Firing a Rifle\n\nA rifle recoils.",
            33,
            48,
        );
        let pages = vec![page(36, &["Conservation of Mass"]), page(40, &["Firing a Rifle"])];

        let topics = topics_of(&chapter, &pages);
        let files = subdivide(&chapter, &pages, Form::Markdown);

        assert_eq!(topics.len(), files.len(), "one count on both sides: {topics:?} vs {files:?}");
        assert_eq!(files.len(), 3, "the opening and the two headings with text");
        assert!(topics.iter().all(|topic| !topic.title.contains("Linear Momentum")), "the bare heading is not a recorded topic: {topics:?}");
    }

    /// **A title the book prints after the chapter's own prose** travels into the last file rather than being
    /// dropped, because it is an outline entry the book prints and the canonical copy keeps it.
    #[test]
    fn a_heading_printed_after_the_prose_travels_into_the_last_file() {
        let chapter = chapter(
            "Conservation Laws",
            "= Conservation Laws\n\n== Conservation of Mass\n\nMass itself is relative.\n\n== A Closing Title",
            33,
            48,
        );

        let files = subdivide(&chapter, &[], Form::AsciiDoc);

        assert_eq!(files.len(), 2, "the opening and the one heading with text: {files:?}");
        assert!(files[1].content.contains("A Closing Title"), "the trailing title is carried: {}", files[1].content);
        assert!(files[1].content.contains("Mass itself is relative."), "and the chapter's own prose stays");
    }

    /// **`level_of` is strictly the marks and a space**, so a level-2 test does not read a level-3 line and a
    /// topic's depth is the book's own.
    #[test]
    fn the_level_is_read_strictly() {
        assert_eq!(syntax::level_of("== Energy"), Some(2));
        assert_eq!(syntax::level_of("=== Energy"), Some(3));
        assert_eq!(syntax::level_of("Energy is conserved."), None);
        assert_eq!(syntax::heading_title("== Energy"), Some("Energy"));
    }
}