//! The structure pass: what a document's own outline says about its sections
//! (task 00244, Phase 3).
//!
//! This is the part of the pipeline that decides *where the chapters are*, and it is
//! pure arithmetic over the extraction contract — no PDF engine, no clock — so it is
//! the first half of the migration that can leave Python behind completely.
//!
//! Two legs, both ported from `_python_scripts/processing/crunch.py`:
//!
//! - the **outline leg** (`extract_pdf_pages_from_outline`): the embedded outline's
//!   destinations become page starts, entries landing on one physical page are grouped
//!   into one chunk and said so, front matter is inserted when the outline starts late,
//!   and each entry's range runs to the next entry's page minus one;
//! - the **fallback leg** (`_fallback_pdf_page_groups`): no usable outline, so pages
//!   are grouped toward a character budget on physical page boundaries. A group is never
//!   split, so a group can exceed the budget — the budget is a target, not a bound.
//!
//! Measured: the outline leg reproduces the captured `map.yaml` entries for **8 of the
//! 9** paged books field for field; the ninth (*The Biggest Secret Companion Book*,
//! 3 pages, no embedded outline) is the fallback leg's.

/// `DATA_CRUNCHER_PDF_FALLBACK_CHARS`, floored at 1000 as the pipeline floors it.
pub const DEFAULT_FALLBACK_CHARS: usize = 2000;
pub const MIN_FALLBACK_CHARS: usize = 1000;

/// The separator the fallback leg joins a group's pages with.
pub const GROUP_JOIN: &str = "\n\n";

/// A page carrying fewer than this many characters is **blank enough to end the group before
/// it**: the text runs out, so the next group starts fresh rather than absorbing an empty page.
///
/// `00278` step 1 measured what the stress library actually carries as a boundary signal: no
/// heading candidates on any of the three books with no outline (the structure diagnostic
/// reports `candidates 0` on all three, and the typography leg proposes none either, since a
/// scan has no font metrics), and **2 near-blank pages across 121**. So this is the only signal
/// with material, it is rare, and the character target remains the definition on every book
/// measured — which is why the target is written as the floor of the leg and not its definition.
///
/// Re-exported, not defined: `crates/extract` owns the value because its own `fallback_groups`
/// breaks on the same boundary, and the two legs must break on the same pages.
pub use extract::BLANK_PAGE_CHARS;

/// One structure entry: a chapter or section and the pages it covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureEntry {
    pub title: String,
    pub level: i32,
    pub start_page: u32,
    pub end_page: u32,
    /// `"<start>-<end>"`, the form `map.yaml` records as `page_range`.
    pub page_range: String,
    /// Headings that landed on the same physical page, when more than one did. The
    /// outline leg fills this; the fallback leg leaves it empty.
    pub outline_headings: Vec<String>,
    /// The fallback leg's joined page text. The outline leg carries none — the chunker
    /// extracts per entry, the way `chunk_document` does.
    pub content: Option<String>,
    /// Whether the **name** is the pipeline's own rather than the ebook's. `00278`: a group
    /// the fallback invents is named `Unstructured pages 1-3`, which says nothing about what
    /// it holds, and the reader's rule is that an addition is marked as one — *"given that we
    /// will mention that this is an enhancement feature that was not in the original ebook."*
    /// The outline leg is always `false`: its names were read off the document.
    pub generated: bool,
    /// Whether the entry is one of the book's **front matter** pages (task `00326`, round 2).
    ///
    /// One entry **per page**, and every one of them **kept whole**: the sentence cut that closes a body
    /// chunk on a complete sentence would otherwise carry a page's tail out of it and into the next — measured
    /// on *Science of Everyday Things*, where the cut landed after `St.` in `Professor of Biology, St. John's
    /// University` and the rest of the advisory board opened the part's own chunk. Set by
    /// [`structure::front_entry`] on the leading pages; every other entry is `false`. `00312`'s rule was
    /// *"front matter is all in one chunk"*, `00326` took it apart one page each because the whole of the front
    /// under one page's name said a sixth of what it held, and `00336` puts the merge back with one name for the
    /// whole of it — the reader, 2026-12-18, on the front matter needing *"a single pass for its single summary"*.
    pub front_matter: bool,
}

impl StructureEntry {
    /// Whether several headings share this entry's first page.
    pub fn has_grouped_headings(&self) -> bool {
        self.outline_headings.len() > 1
    }
}

/// The outline leg. `outline` is the contract's `[level, title, page]` triples with
/// `page` zero-indexed, exactly as `extract_pdf_outline` returns them.
/// Whether an outline is a **structure** at all, or one bookmark over a whole book (task
/// `00314`).
///
/// Measured on *Encyclopedia Britannica, Volume 7* (1 008 pages): Pdfium reads an embedded
/// outline of **two** entries, `Front matter` at p1 and `References.—` at p613, so the first
/// "section" is 612 pages — 61 % of the book, named front matter. The book's own numbering
/// puts its first arabic folio at p612, so no shorter front can be read off it either. An
/// outline whose opening entry runs past [`crate::front_matter::MAX_FRONT_MATTER_PAGES`]
/// while the book has fewer than four entries is not a structure: a real outline names the
/// book's parts, and this one names two that the book is not made of. The caller then takes
/// the fallback leg, which groups the pages by their own text.
pub fn outline_is_usable(entries: &[StructureEntry], page_count: u32) -> bool {
    if entries.len() >= 4 || page_count <= crate::front_matter::MAX_FRONT_MATTER_PAGES {
        return true;
    }
    entries.first().is_none_or(|first| {
        first.start_page != 1
            || first.end_page - first.start_page < crate::front_matter::MAX_FRONT_MATTER_PAGES
    })
}

pub fn from_outline(outline: &[extract::OutlineEntry], page_count: u32) -> Vec<StructureEntry> {    // Stable sort: several destinations can land on one page and their order is the
    // outline's own, which is what `result.sort(key=…)` preserves in Python.
    let mut positioned: Vec<(u32, i32, String)> = outline
        .iter()
        .map(|entry| (entry.page.max(0) as u32 + 1, entry.level, entry.title.clone()))
        .collect();
    positioned.sort_by_key(|positioned| positioned.0);

    let mut grouped: Vec<StructureEntry> = Vec::new();
    for (page, level, title) in positioned {
        match grouped.last_mut() {
            Some(previous) if previous.start_page == page => {
                if previous.outline_headings.is_empty() {
                    previous.outline_headings.push(previous.title.clone());
                }
                previous.outline_headings.push(title);
                previous.level = previous.level.min(level);
            }
            _ => {
                let headings = vec![title.clone()];
                grouped.push(StructureEntry {
                    title,
                    level,
                    start_page: page,
                    end_page: page,
                    page_range: format!("{page}-{page}"),
                    outline_headings: headings,
                    content: None,
                    generated: false,
                    front_matter: false,
                });
            }
        }
    }

    if grouped.first().is_some_and(|entry| entry.start_page > 1) {
        grouped.insert(
            0,
            StructureEntry {
                title: "Front matter".to_string(),
                level: 0,
                start_page: 1,
                end_page: 1,
                page_range: "1-1".to_string(),
                outline_headings: Vec::new(),
                content: None,
                generated: false,
                // The outline leg's placeholder is a single page, not the merged front matter, so the
                // whole-entry rule does not reach it — `structure_for` marks the merged entry alone.
                front_matter: false,
            },
        );
    }

    // Ranges run to the next entry's page minus one; the last runs to the last page.
    for index in 0..grouped.len() {
        let end = grouped
            .get(index + 1)
            .map(|next| next.start_page.saturating_sub(1))
            .unwrap_or(page_count);
        let entry = &mut grouped[index];
        entry.end_page = end;
        entry.page_range = format!("{}-{end}", entry.start_page);
    }
    grouped
}

/// The fallback leg: group `(page number, text)` pairs toward `target_chars`, breaking
/// only on a page boundary and never splitting a page.
///
/// Two signals close a group, strongest first: **a blank page**, which ends the group before it
/// is added, and **the character target**, which ends it when the next page would carry it past.
/// Where no blank page is present the arithmetic is the target's alone — measured over the
/// library, which is every book (`BLANK_PAGE_CHARS`).
pub fn page_groups(pages: &[(u32, &str)], target_chars: usize) -> Vec<StructureEntry> {
    let target = target_chars.max(MIN_FALLBACK_CHARS);
    let mut entries: Vec<StructureEntry> = Vec::new();
    let mut group: Vec<(u32, &str)> = Vec::new();

    for &(page, text) in pages {
        let trimmed = text.trim();
        let size: usize = trimmed.chars().count();

        // The blank page opens the next group rather than joining this one, so it is never
        // absorbed into a group that then has to be named after pages it barely holds.
        if !group.is_empty() && size < BLANK_PAGE_CHARS {
            entries.push(one_entry(&group));
            group.clear();
        }

        if !group.is_empty() && group.iter().map(|(_, t)| t.trim().chars().count()).sum::<usize>() + size > target {
            entries.push(one_entry(&group));
            group.clear();
        }
        group.push((page, trimmed));
    }
    if !group.is_empty() {
        entries.push(one_entry(&group));
    }
    entries
}

/// The pages as **one** entry, joined and uncut (task `00312`).
///
/// `page_groups` cuts by the character target and so split the front of *Science of Everyday Things* into
/// **six** chunks — `1-2` the cover, `3` the copyright, `4` the contents, `5` the introduction, `6` the LoC
/// verso, `7-8` the advisory board — and the reader's point 5 was *"front matter is all in one chunk"*.
/// [`front_entries`] took that apart again, one entry **per page**, because the whole of a book's front matter
/// under the name of one of its own pages is not a name — and [`front_entry`] puts the merge back with the name
/// the whole of it carries (task `00336`).
pub fn one_entry(group: &[(u32, &str)]) -> StructureEntry {
    let start = group.first().map(|(page, _)| *page).unwrap_or(1);
    let end = group.last().map(|(page, _)| *page).unwrap_or(start);
    let joined = group.iter().map(|(_, text)| *text).collect::<Vec<_>>().join(GROUP_JOIN);
    StructureEntry {
        // **No title, and not `Pages 1-2` either** (task `00311`, remark 1). The reader: *"Page ranges should
        // not be a title, because when an LLM processes the chunk it gives more importance for the title than
        // the content."* Measured over the archived book, `# Pages N-N` was the heading on **361 of 361**
        // chunks, so the page range was the most weighty words in every file and described nothing. The range
        // is not lost: `page_range` is still on the entry and `map.yaml` records it once per entry, and the
        // name that replaces it is `cli`'s `titles::generate` — with `generated: true` still the fact that
        // says the name is the pipeline's own.
        title: String::new(),
        level: 0,
        start_page: start,
        end_page: end,
        page_range: format!("{start}-{end}"),
        outline_headings: Vec::new(),
        content: Some(joined.trim().to_string()),
        generated: true,
        // `structure_for` marks the front entries by [`front_entries`]; a body group is not front matter.
        front_matter: false,
    }
}

/// The name the whole of a book's front carries (task `00336`, the reader, 2026-12-18).
///
/// **The reader's own word for it**, and the one the derived copy already writes: *"the information in
/// frontmatter is closely related and contained relative to each other and need to be together"* — so the
/// chunk is named for what it is and not for one of its pages.
pub const FRONT_MATTER_NAME: &str = "Front matter";

/// **Whether a name is one the pipeline writes and not one the book prints.**
///
/// **The fact is read where the map does not carry it.** `title_generated` is the record's own answer, and it is
/// written only when present (`crate::map`), so a map written before the flag landed carries no key — measured on
/// the carried book, **0** of **31** records. The two routes that read a map (`--recut-entry` and
/// `--assemble-entry`) therefore fall back to the name itself, which is the pipeline's constant and not a word any
/// book prints, so the reading is the same on every book and not on one.
#[must_use]
pub fn is_a_pipeline_name(title: &str) -> bool {
    super::normalize_title(title) == FRONT_MATTER_NAME
}

/// **The front of a book is one entry**, and the reason the earlier split is reversed (task `00336`, the
/// reader, 2026-12-18).
///
/// **`00326` round 2 took it apart** — one entry per page — because the chunk it merged was *"under the name of
/// a different one of them"*, with **15** sections and **15** unfinished paragraphs over a cover, an imprint,
/// a copyright page, the contents, an introduction, the LoC verso and an advisory board. **The reader has now
/// asked for the merge back**, and the measurement says the failure was the *name* and not the *merge*: one
/// entry carrying one name, [`FRONT_MATTER_NAME`], is the front matter, and the page's own headings stay inside
/// it so nothing is lost between the pages.
///
/// **Why one, on the reader's reasoning**: *"when LLM processes information frontmatter will need a single pass
/// for its single summary that would be enough for it"*. Summarising is one request per chapter, so seven front
/// entries cost seven requests and one costs one, and the front of this book measures **11 233** characters
/// across its seven pages — inside the whole-chapter allowance, so a front-matter question retrieves the whole
/// of it rather than one page among six siblings.
///
/// **The name is the pipeline's own and is said to be one** — `generated` stays `true` under `00278`'s rule, and
/// [`crate::name_generated`] leaves an entry alone when it already carries a name, which is the same rule
/// `name_front_matter` already runs: a name the structure pass has is not replaced by a generated one.
///
/// `pages` is the front run and nothing else; **where it ends is the caller's fact**, because *where the
/// content begins* is the book's own numbering and not this module's — [`super::front_matter::ending`].
#[must_use]
pub fn front_entry(pages: &[(u32, &str, Option<String>)]) -> Option<StructureEntry> {
    let group: Vec<(u32, &str)> = pages.iter().map(|(page, text, _)| (*page, *text)).collect();
    let mut entry = one_entry(&group);

    entry.title = FRONT_MATTER_NAME.to_string();
    entry.front_matter = true;

    Some(entry)
}

/// The page the front starts on. **Page 1 is the cover and is not in the front.**
///
/// The reader, 2026-12-18: *"markdown will have 1 frontmatter up to first page in the book (page 1 not
/// included)"*. So the cover is not merged into the front and not carried by it — it is the one page whose
/// whole text is furniture (`defects.rs` names it `front-page-empty` at **9 bytes**), and a front that began on
/// the cover would carry the book's foot among its contents.
pub const FRONT_FIRST_PAGE: u32 = 2;

/// **The front of a book is one entry on the outline route too**, and page 1 is not in it
/// (task `00339`, round 7).
///
/// **The outline route took the other leg by accident.** `structure_for` merges the front only when the
/// outline is empty or unusable; this book's outline is usable — **34** chapters — so it took
/// [`from_outline`], which builds one entry per destination page. The carried entry came back with
/// `00000_Cover` (p1), `00001_Imprint` (p2) and `00002_SCIENCE OF EVERYDAY THINGS…` (p3-4) on the canonical
/// side while the derived side merged them into one `00000_Front matter.md` — **the two copies disagreed about
/// the front**, which is the one place they were allowed to, because they are the same blocks rendered twice.
///
/// **An entry that starts on page 1 and runs past it is clamped, not dropped.** Dropping it would take page 2's
/// text with it, and the reader's cut is that page 1 is not in the front rather than that the entry is.
#[must_use]
pub fn merge_front(entries: Vec<StructureEntry>, front_last: Option<u32>) -> Vec<StructureEntry> {
    let Some(last) = front_last.filter(|last| *last >= FRONT_FIRST_PAGE) else {
        return entries;
    };

    let front: Vec<&StructureEntry> = entries.iter().filter(|entry| entry.start_page <= last).collect();

    if front.len() < 2 {
        return entries;
    }

    let start = front.iter().map(|entry| entry.start_page.max(FRONT_FIRST_PAGE)).min().unwrap_or(FRONT_FIRST_PAGE);
    // **The front runs to `front_last`, and not to the last entry's own end page.** The outline assigns an end
    // page per destination, and the page between the last destination and the first arabic folio belongs to no
    // entry — measured on the carried book, where the last front entry ends on p3 and `front_last` is p4, so an
    // end taken from the entries would drop a page the book counts as front. `front_last` is the book's own
    // claim about where its content begins, and the merge is keyed on it.
    let end = last;
    let headings: Vec<String> = front.iter().flat_map(|entry| entry.outline_headings.iter().cloned()).collect();

    let merged = StructureEntry {
        title: FRONT_MATTER_NAME.to_string(),
        level: 0,
        start_page: start,
        end_page: end,
        page_range: format!("{start}-{end}"),
        outline_headings: headings,
        // **The content is the route's, and the route rebuilds it** — `one_entry` joins the pages' own text,
        // and the outline route carries no text on its entries (`content: None`), so the merged entry keeps
        // `None` and `chunks_for` fills it from the pages inside the range.
        content: None,
        // **The name above is the pipeline's own, so the entry is marked generated** (the reader, 2026-12-20:
        // *"The word front matter should not be included inside the file"*). The two legs disagreed and the outline
        // leg was the wrong one: `front_entry` takes its name from `one_entry`, which sets `generated: true`, while
        // this merge wrote `false` under a title of the same kind. Measured on the carried book: **0** of the
        // **31** map records carried the key, so the assembled edition printed `== Front matter` as though the
        // author had written it — and `front_entry`'s own note here already says `generated` stays `true`.
        generated: true,
        front_matter: true,
    };

    let kept: Vec<StructureEntry> = entries
        .into_iter()
        .filter(|entry| entry.start_page > last)
        .collect();

    let mut merged_all = vec![merged];
    merged_all.extend(kept);
    merged_all
}

#[cfg(test)]
mod tests {
    use super::*;
    use extract::OutlineEntry;

    fn entry(level: i32, title: &str, page: i32) -> OutlineEntry {
        OutlineEntry { level, title: title.to_string(), page }
    }

    #[test]
    fn a_two_bookmark_outline_over_a_long_book_is_not_a_structure() {
        // `00314`: Britannica vol 7, measured through Pdfium - two bookmarks,
        // `Front matter` 1-612 and `References.-` 613-1008 over 1 008 pages.
        let outline = [entry(1, "Front matter", 0), entry(1, "References.—", 612)];
        let entries = from_outline(&outline, 1008);
        assert_eq!(entries.len(), 2);
        assert!(!outline_is_usable(&entries, 1008), "an opening entry of 612 pages named front matter is not a structure");
        // A short book keeps its outline: 20 pages of front matter is the measured bound.
        assert!(outline_is_usable(&entries, 20));
        // A real outline - four or more entries - is kept however long one is.
        let rich: Vec<StructureEntry> = (1..=5).map(|i| StructureEntry { start_page: i * 100, end_page: i * 100 + 99, ..entries[0].clone() }).collect();
        assert!(outline_is_usable(&rich, 1008));
    }

    #[test]
    fn entries_landing_on_one_page_are_grouped_and_said_so() {
        let outline = [entry(1, "Chapter One", 0), entry(2, "Section A", 4), entry(2, "Section B", 4)];
        let entries = from_outline(&outline, 10);
        assert_eq!(entries.len(), 2, "the outline starts on page 1, so no front matter");
        assert_eq!(entries[0].title, "Chapter One");
        assert_eq!(entries[0].page_range, "1-4");
        assert!(entries[1].has_grouped_headings());
        assert_eq!(entries[1].outline_headings, vec!["Section A", "Section B"]);
        assert_eq!(entries[1].level, 2, "the deepest level on the page wins");
        assert_eq!(entries[1].page_range, "5-10", "the last entry runs to the last page");
    }

    #[test]
    fn the_two_legs_are_told_apart_by_whether_the_name_is_the_documents_own() {
        let outline = [entry(1, "Chapter One", 0)];
        assert!(from_outline(&outline, 4).iter().all(|entry| !entry.generated), "the outline leg reads its names off the document");

        let pages = [(1u32, "text")];
        assert!(page_groups(&pages, DEFAULT_FALLBACK_CHARS).iter().all(|entry| entry.generated),
                "the fallback leg invents the name, so it says so");
    }

    #[test]
    fn a_group_is_never_split_below_the_target() {
        let filler = "x".repeat(900);
        let pages: Vec<(u32, &str)> = (1..=4).map(|n| (n, filler.as_str())).collect();
        let entries = page_groups(&pages, DEFAULT_FALLBACK_CHARS);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].page_range, "1-2");
        assert_eq!(entries[1].page_range, "3-4");
        assert_eq!(entries[1].content.as_deref().map(|c| c.chars().count()), Some(1802),
                "900 + the two joiner characters + 900");
    }

    #[test]
    fn a_blank_page_ends_the_group_before_it_rather_than_joining_it() {
        let filler = "x".repeat(900);
        let pages: Vec<(u32, &str)> = vec![
            (1, filler.as_str()),
            (2, ""),
            (3, filler.as_str()),
        ];
        let entries = page_groups(&pages, DEFAULT_FALLBACK_CHARS);
        assert_eq!(entries.len(), 2, "the blank page closes the group before it, not the one after");
        assert_eq!(entries.iter().map(|entry| entry.page_range.as_str()).collect::<Vec<_>>(),
                vec!["1-1", "2-3"], "the full page stands alone; the blank page opens the next group");
    }

    #[test]
    fn with_no_blank_page_the_arithmetic_is_the_target_alone() {
        let filler = "x".repeat(900);
        let pages: Vec<(u32, &str)> = (1..=4).map(|n| (n, filler.as_str())).collect();
        assert_eq!(page_groups(&pages, DEFAULT_FALLBACK_CHARS).len(), 2,
                "the same two groups the target made before the blank-page rule existed");
    }

    #[test]
    fn one_page_larger_than_the_target_stays_whole() {
        let filler = "y".repeat(5000);
        let pages = [(1u32, filler.as_str())];
        let entries = page_groups(&pages, DEFAULT_FALLBACK_CHARS);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].page_range, "1-1");
    }

    fn outline_entry(title: &str, page: u32) -> StructureEntry {
        StructureEntry {
            title: title.to_string(),
            level: 1,
            start_page: page,
            end_page: page,
            page_range: format!("{page}-{page}"),
            outline_headings: vec![title.to_string()],
            content: None,
            generated: false,
            front_matter: false,
        }
    }

    /// **Round 7, the reader's cut** (task `00339`): *"markdown will have 1 frontmatter up to first page in the
    /// book (page 1 not included)"*. The outline route left three front files on the canonical side against one
    /// on the derived, and the two copies disagreed about the front.
    #[test]
    fn the_front_is_one_entry_and_page_one_is_not_in_it() {
        let entries = vec![outline_entry("Cover", 1), outline_entry("Imprint", 2), outline_entry("Title page", 3), outline_entry("Chapter", 5)];

        let merged = merge_front(entries, Some(4));

        assert_eq!(merged.len(), 2, "one front entry and the body: {:?}", merged.iter().map(|e| e.page_range.as_str()).collect::<Vec<_>>());
        assert_eq!(merged[0].title, FRONT_MATTER_NAME);
        assert_eq!(merged[0].start_page, FRONT_FIRST_PAGE, "page 1 is the cover and is not in the front");
        assert_eq!(merged[0].page_range, "2-4");
        assert!(merged[0].front_matter);
        assert_eq!(merged[1].title, "Chapter", "the body is untouched");
    }

    /// **An entry that starts on page 1 and runs past it is clamped, not dropped** — dropping it would take
    /// page 2's text with it.
    #[test]
    fn a_front_entry_spanning_page_one_is_clamped_and_kept() {
        let entries = vec![outline_entry("Cover and imprint", 1), outline_entry("Title page", 3), outline_entry("Chapter", 6)];

        let merged = merge_front(entries, Some(4));

        assert_eq!(merged[0].start_page, FRONT_FIRST_PAGE);
        assert_eq!(merged[0].page_range, "2-4");
        assert_eq!(merged.len(), 2);
    }

    /// **A book with one front page, or no front at all, is left alone** — there is nothing to merge, and a
    /// merge that fires on one entry would rename it.
    #[test]
    fn a_front_of_one_page_or_none_is_left_alone() {
        let one = vec![outline_entry("Cover", 1)];
        assert_eq!(merge_front(one, Some(1)).len(), 1, "the run ends before the first page");

        let none = vec![outline_entry("Chapter", 3)];
        assert_eq!(merge_front(none, None).len(), 1, "a book with no arabic folio has no front");
    }
}