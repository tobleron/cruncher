//! The pages before the book's first content, labelled (task `00288`).
//!
//! One concern: what the front of a book **is**, so the chunk sequence opens the way the edition does.
//!
//! The reader, mid-turn: *"the very first 00000 numbered one should actually be the book cover, author,
//! publisher, year, etc. and every information that usually exists in the beginning, same for 00001 which
//! should probably be the preface, autobiography, forward, all the things that usually are before the
//! TOC, the 00002 should probably be the TOC if there is any.. 00003 will probably be the first chapter…
//! for the aggregations to work neatly and produce the final form, the organization should mimic the
//! original book form."*
//!
//! **The reader is right about the defect.** Today the front matter is destroyed: *Science of Everyday
//! Things* has **0** outline entries, so the fallback leg runs and the cover, the imprint, the copyright
//! page and the contents all become unnamed page groups — `chunk_001_Unstructured pages 1-1`.
//!
//! **The order is positional, and the book decides it.** The reader put the preface before the TOC; on
//! this book the contents is `iii` on **p4** and the introduction is `v` on **p5**, so **the TOC comes
//! first**, and the book's own contents page confirms it — p4 lists `Introduction....v` and p5 prints `v`.
//! A fixed `00002 = TOC` would be wrong here, so the kinds are **labelled** and the order is taken from
//! the pages.
//!
//! Measured over the front of *Science of Everyday Things*:
//!
//! | pdf | folio | what the page is |
//! |---|---|---|
//! | 1 | — | the cover — `SCIENCE / EVERYDAY / THINGS / OF` |
//! | 2 | — | the title page and imprint — `volume 2: REAL-LIFE PHYSICS`, `A SCHLAGER INFORMATION GROUP BOOK` |
//! | 3 | — | the copyright page — `Copyright © 2002`, the ISBNs, the LoC data |
//! | 4 | **iii** | **the contents** — `GENERAL CONCEPTS`, `Frame of Reference..... 3`, … |
//! | 5 | **v** | **INTRODUCTION** — `Overview of the Series` |
//! | 6 | **vi** | the LoC verso |
//! | 7 | **vii** | **ADVISORY BOARD** |
//! | 8 | **1** | the part opener |
//! | 9 | **3** | the first entry — `FRAME OF REFERENCE` |
//!
//! **The numbering is the edition's pagination, not file naming.** `00293`, `00303` and `00305` build the
//! published form from these chunks, so the sequence has to survive into the edition — which is why the
//! rule belongs in `crates/chunk` now rather than in the publisher later. Two consequences: **`00000` will
//! usually be a generated title**, because a cover carries no title of its own, which is the case the
//! disclosure rule exists for; and **the contents chunk is the routing source**, because p4 is the book's
//! own outline — 9 parts and roughly 35 entries with folios, three of five verifying exactly.
//!
//! Nothing is hidden: the book has a cover, and mimicking it means keeping it.

use regex::Regex;
use std::sync::OnceLock;

/// What a page at the front of a book is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The cover — the title set large, with no imprint and no copyright.
    Cover,
    /// The title page and the imprint: the publisher, the editor, the volume.
    Imprint,
    /// The copyright page — the rights, the ISBNs, the Library of Congress data.
    Copyright,
    /// The book's own table of contents. The **routing source**: it is the outline the scan recovered.
    TableOfContents,
    /// Everything else before the first content — a preface, a foreword, an introduction, an advisory
    /// board, a part opener.
    FrontMatter,
}

/// One page of the front matter, labelled and in the order the book prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// The physical page, 1-based.
    pub page: u32,
    /// What the page is.
    pub kind: Kind,
    /// The printed folio, where the page prints one. `None` on the cover, the imprint and the
    /// copyright page, which is why the sequence opens at `00000` on a cover rather than on a numbered
    /// page.
    pub folio: Option<String>,
}

/// How many dot runs a page needs before the **count** is evidence of a contents page.
///
/// **Measured over the real front of *Science of Everyday Things*, and the count alone does not separate
/// the kinds** — which is the finding:
///
/// | pdf | what the page is | dot runs |
/// |---|---|---|
/// | 1 | the cover | **1** |
/// | 3 | the imprint and title page | **35** |
/// | 4 | **the contents** — `Introduction………v` | **44** |
/// | 5 | the introduction, `Overview of the Series` | **23** |
/// | 6 | the LoC verso | **15** |
/// | 7 | the advisory board | **6** |
/// | 8 | the part opener | **1** |
///
/// The contents page is the **highest** of the front matter and the only one above **40**, so the bar is
/// **40** — and a book whose contents page falls below it is labelled [`Kind::FrontMatter`], never
/// mislabelled as something else. *A Selection of Poetry by Rumi* measures **8 to 14** on its prose pages and
/// **1** on its cover, so a bar of one labelled every page a contents page, which is the wrong answer on
/// both books; the earlier figure of twenty is above the introduction's **23** and would have taken it.
pub const MIN_ENTRIES: usize = 40;

/// A page whose text marks it as one kind or another.
///
/// **The markers are the book's own words and not the pipeline's**, so each is supplied by the caller —
/// [`reference_markers`] returns the ones a book's apparatus prints and **the list is not baked in here**. The
/// reader, 2026-12-24: *"we are building deterministic program to detect generally in any PDF, so if you used some
/// words here just to match this ebook, how is the cruncher app going to generalize?"* — and this list is the one
/// place the answer had been wrong, measured and removed in [`reference_markers`].
#[derive(Debug, Clone, Default)]
pub struct Markers {
    /// Words that mark the copyright page.
    pub copyright: Vec<String>,
    /// Words that mark the title page and the imprint — the publisher, the editor, the volume.
    pub imprint: Vec<String>,
    /// How many dot runs a page needs to be a contents page. A contents entry prints three or more dots
    /// between a title and its page, which is what separates it from a page that merely names a chapter.
    pub entry_dot_run: usize,
}

/// Label the front of a book, **in the order the pages are printed**.
///
/// `pages` is `(physical page, text, folio)` for every page. `first_content` is the first page the book's
/// own structure calls content — supplied by the caller, because *where the book's content begins* is the
/// structure pass's fact and not this module's — and `None` labels every page supplied.
///
/// A page that matches no marker is [`Kind::FrontMatter`], never dropped: the book has a cover, and
/// mimicking it means keeping it.
pub fn label(pages: &[(u32, &str, Option<String>)], markers: &Markers, first_content: Option<u32>) -> Vec<Placed> {
    pages
        .iter()
        .take_while(|(page, _, _)| first_content.is_none_or(|first| *page < first))
        .map(|(page, text, folio)| Placed { page: *page, kind: kind_of(*page, text, markers), folio: folio.clone() })
        .collect()
}

/// How long the opening run may be and still be **the front matter**, in pages.
///
/// The reference book's is **7** — p1 to p7, the cover, the imprint, the copyright page, the contents, the
/// introduction, the LoC verso and the advisory board — and it ends at p8, the part opener, which is the
/// first page the book numbers in arabic. *Encyclopedia Britannica, Volume 7* prints **two** folios in its
/// first sixty pages (`VI` at p6, `X` at p10) and no arabic one, so the run there reaches past any front
/// matter and is left unmerged rather than swallowed: a twenty-page chunk of half-titles and advertisements
/// is not the shape the reader asked for, and `None` says so instead of guessing.
pub const MAX_FRONT_MATTER_PAGES: u32 = 20;

/// The last physical page of the book's **front matter**, and `None` where the book prints none.
///
/// **The book's own numbering decides it**, and the measurement is why the reader's request could be met
/// deterministically at all: the front of a book is numbered in **romans or not at all**, and the body starts
/// at the first **arabic** folio. Measured on *Science of Everyday Things*: p1-p3 print none, p4 `iii`, p5
/// `v`, p6 `vi`, p7 `vii`, and p8 — the part opener — `1`. So the front matter is p1 to p7 and it is **one
/// chunk**, which is what the reader asked for: *"Now do it so that front matter is all in one chunk."*
///
/// **`None` is the safe answer, and the books that get it are measured.** *A Selection of Poetry by Rumi*
/// prints no folio on any of its first twelve pages and none at all, so there is no arabic folio to end the
/// run on and every page would be front matter; *Encyclopedia Britannica, Volume 7* prints `VI` and `X` and
/// no arabic folio within sixty pages. Both return `None` and the route runs as it did before, because a
/// merged front matter that is the whole book is not a front matter.
///
/// **The run is not bounded by length** (task `00336`, the reader, 2026-12-18). A bound of twenty pages used to
/// leave a long run unmerged, and the measurement says it never fired on a book that numbers its content: this
/// book's front is **7** pages and the two books that would trip it print **no arabic folio at all**, so they
/// reach `None` first. What a bound refused was the book's own claim about where its content starts.
pub fn ending(pages: &[extract::PageText]) -> Option<u32> {
    for (index, page) in pages.iter().enumerate() {
        let arabic = page.folio.as_deref().is_some_and(|folio| !folio.chars().all(|character| character.is_ascii_alphabetic()));

        if arabic {
            // **The run before the first arabic folio is the front**, and `index > 0` so that a book whose very
            // first page is numbered arabic has no front matter at all rather than one page of it. **The run is
            // not bounded** (task `00336`, the reader, 2026-12-18) — the book's own numbering is the claim, and
            // a bound would refuse it.
            return (index > 0).then(|| pages[index - 1].n);
        }
    }

    None
}

/// **Where the front stops when the book's own outline has already named a chapter** (task `00367`, the reader,
/// 2026-12-21: *"1 if it solves the problem permanently"*).
///
/// **The failure it answers.** [`ending`] gives the page before the first arabic folio, and on a file carrying more
/// than one book that page can be thousands deep: the atlas file's first book prints **no folio at all**, so the
/// first arabic folio Pdfium finds is **2,771 pages later**, inside the second book, and the merge took **216**
/// destinations the outline already names into one entry spanning pages **2-2,772** — the book's own chapters
/// swallowed by its front matter.
///
/// **The outline is the book's claim about its own parts, and a numbered one is a chapter.** So the run ends at the
/// page before the first destination whose title opens with a number, and the answer is `None` where the outline
/// names none — which is what keeps [`ending`]'s unbounded run standing on a book that does not number its parts.
/// *Encyclopedia Britannica, Volume 7* names two destinations, `Front matter` and `References.—`, neither of them
/// numbered; *Who Really Rules the World* names **24**, none of them numbered; both are measured below.
///
/// Measured on the atlas file: **12** of its **242** destinations are numbered, the first is `1. Introduction` at
/// page **45**, and the **ten** named before it are the book's own front — the online-access note, the title page,
/// the table of contents, the copyright, the consulting editors, three prefaces, the editors and the
/// acknowledgments. So the front ends at page **44** and the atlas keeps its chapters.
///
/// **The bound is the book's own and not the pipeline's**, which is the same reason [`ending`] is unbounded: the
/// pipeline does not decide how long a front may be, the book does — it simply stops claiming when it starts
/// numbering its parts.
pub fn numbered_part(outline: &[extract::OutlineEntry]) -> Option<u32> {
    let first: u32 = outline
        .iter()
        .filter(|entry| opens_with_a_number(&entry.title))
        .map(|entry| entry.page.max(0) as u32 + 1)
        .min()?;

    // **A numbered first destination is page one**, so the front runs before the book rather than inside it.
    (first > 1).then(|| first - 1)
}

/// Whether a destination's title opens with a number, which is the book numbering its own part.
fn opens_with_a_number(title: &str) -> bool {
    title.trim_start().chars().next().is_some_and(|character| character.is_ascii_digit())
}

/// The **name** a positively marked front page carries, and `None` for everything else (task `00311`,
/// remark 5).
///
/// Positive marks only, and the reason is the risk: [`kind_of`] falls through to [`Kind::FrontMatter`] for a
/// page matching no marker, so naming on that answer would rename every page of the book — the introduction,
/// the advisory board, the part opener and every body page after them. A cover, an imprint, a copyright page
/// and a contents page are each **marked by the book's own words or by its position**, so those four names
/// are evidence and the rest is silence, which leaves the group on the name `cli` generated for it.
///
/// The name is the pipeline's own, so a caller marks the entry `generated` when it takes one.
pub fn name_for(page: u32, text: &str, markers: &Markers) -> Option<&'static str> {
    match kind_of(page, text, markers) {
        Kind::Cover => Some("Cover"),
        Kind::Imprint => Some("Imprint"),
        Kind::Copyright => Some("Copyright"),
        Kind::TableOfContents => Some("Table Of Contents"),
        Kind::FrontMatter => None,
    }
}

/// What one page is, from the words the book itself prints on it.
///
/// The **cover is the first page** and is positional rather than marked: a cover carries no title of its
/// own, so no word on it says what it is, and the shape test alone would take an advisory board for one.
/// Everything the book does mark — the imprint, the copyright, the contents — is marked by its own words.
fn kind_of(page: u32, text: &str, markers: &Markers) -> Kind {
    let upper = text.to_ascii_uppercase();

    if markers.copyright.iter().any(|word| upper.contains(&word.to_ascii_uppercase())) {
        return Kind::Copyright;
    }
    if markers.imprint.iter().any(|word| upper.contains(&word.to_ascii_uppercase())) {
        return Kind::Imprint;
    }
    if dot_runs(text) >= markers.entry_dot_run {
        return Kind::TableOfContents;
    }
    if page == 1 && text.lines().count() <= 8 && text.chars().count() < 600 {
        return Kind::Cover;
    }

    Kind::FrontMatter
}

/// Runs of three or more dots, which is what a contents entry prints between a title and its page.
///
/// **The dots may be spaced, and the measurement is why** (task `00311`). *Science of Everyday Things*
/// prints two leader shapes on the same contents page — `Frame of Reference....................... 3`
/// contiguous and `Conservation Laws . . . . . . . . . . . . . . . . . . . . . 27` spaced — so a
/// contiguous-only counter read that page at **24** and put it under the bar of **40**, leaving the
/// contents unnamed. Counting spaced leaders as one run puts it at **42**, and over the whole book the next
/// highest page is **2** with a median of **0**, so the bar separates them by a factor of twenty rather than
/// by one.
///
/// A prose page does not match: `Chapter one. Chapter two.` has a letter between its dots, and the pattern
/// requires a dot after the optional space.
pub(crate) fn dot_runs(text: &str) -> usize {
    static LEADER: OnceLock<Regex> = OnceLock::new();
    let leader = LEADER.get_or_init(|| Regex::new(r"(?:\.[ \t]?){3,}").expect("the pattern is valid"));

    leader.find_iter(text).count()
}

/// **The markers the book's own apparatus prints, and none of them are one book's.**
///
/// **The reader, 2026-12-24, twice:** *"I am seeing a lot of the ebook terms inside the code. Are you customizing
/// this module to detect the specific words in the science of everyday ebook? … we are building deterministic
/// program to detect generally in any PDF, so if you used some words here just to match this ebook, how is the
/// cruncher app going to generalize to process any PDF later on?"*
///
/// **The imprint list was the one book-specific literal in the production code**, and the measurement that
/// removed it is over **three** books, not one. `A SCHLAGER INFORMATION GROUP BOOK` fires on **one** page of
/// *Science of Everyday Things* — p2 — and `EDITED BY`, already in the same list, fires on the **same** page, so
/// the publisher's name was dead weight on the very book it was measured for. Running both lists over the first
/// eight pages of three books changes **0** pages on all three:
///
/// | book | old | new | changed |
/// |---|---|---|---|
/// | *Science of Everyday Things*, Vol. 2 | Cover, Imprint, Copyright, TOC, … | the same | **0** |
/// | *Encyclopedia Britannica*, Vol. 7 | FrontMatter, Copyright, … | the same | **0** |
/// | *A Selection of Poetry by Rumi* | Cover, FrontMatter, … | the same | **0** |
///
/// ## What a positional rule would have cost, and why it is not taken
///
/// The obvious derivation — the imprint is the page after the cover — is **wrong on a second book**, and the
/// measurement caught it: *Encyclopedia Britannica* prints its **copyright page on p2** and its **title page on
/// p3**, the reverse order. So the imprint is marked by the book's own words and not by its position, which is the
/// reading [`Markers`] already states.
///
/// ## The bound, stated rather than hidden
///
/// **The attribution lines fire on one page of one book.** `EDITED BY` and `WRITTEN BY` fire on *Science of Everyday
/// Things* p2; `VOLUME` fires on *Encyclopedia Britannica* p1, its cover, and `PRESS` on four of its pages, so both
/// are too loose to take. On the other two books **no** attribution line fires on any front page, and the imprint
/// label therefore never fires there — the page is still kept, as [`label`] promises, and it is labelled
/// [`Kind::FrontMatter`] rather than mislabelled.
///
/// **`MIN_ENTRIES` and not one run**, and the measurement is why. `dot_runs` counts runs, and a contents
/// entry prints three or more dots between a title and its page — p4's `Frame of Reference..... 3` is five.
/// But **every** page carries dot runs of its own: *A Selection of Poetry by Rumi* measures **8 to 14** on
/// its prose pages and **1** on its cover, because poetry breaks lines with hyphens and ellipses. A bar of
/// one therefore labelled every page a contents page, which is the wrong answer on both books. A contents
/// page carries **many** entries — p4's is roughly 35 — so the count of runs is the marker and the bar is
/// above what a prose page prints.
pub fn reference_markers() -> Markers {
    Markers {
        copyright: vec!["Copyright".to_string(), "ISBN".to_string(), "Library of Congress".to_string()],
        // **The book's own attribution lines, and not its publisher's name** — the publisher is a fact of one
        // book and cannot be known in advance, so naming it was the one place the pipeline named a book.
        imprint: vec![
            "edited by".to_string(),
            "written by".to_string(),
            "translated by".to_string(),
            "illustrated by".to_string(),
            "published by".to_string(),
        ],
        entry_dot_run: MIN_ENTRIES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked() -> Markers {
        reference_markers()
    }

    /// The cover: a title set large, no imprint, no copyright, and no folio — which is why the sequence
    /// opens at `00000` on a cover rather than on a numbered page.
    #[test]
    fn a_cover_is_labelled_and_carries_no_folio() {
        let pages = [(1, "SCIENCE\nEVERYDAY\nTHINGS\nOF", None)];

        let placed = label(&pages, &marked(), None);

        assert_eq!(placed[0].kind, Kind::Cover);
        assert_eq!(placed[0].folio, None);
    }

    /// The copyright page is marked by the book's own words, and so is the imprint — by the attribution lines a
    /// book's apparatus prints, and **not by one book's publisher** (the reader, 2026-12-24).
    #[test]
    fn a_copyright_page_is_labelled_by_its_own_words() {
        let pages = [(3, "SCIENCE OF EVERYDAY THINGS VOLUME 2\nCopyright © 2002\nISBN 0-7382-0812-3", None)];

        let placed = label(&pages, &marked(), None);

        assert_eq!(placed[0].kind, Kind::Copyright);
    }

    /// A contents page carries dot runs between a title and its page, which is what separates it from a
    /// page that merely names a chapter — **and the fixture is the real page's shape**, measured at **44**
    /// dot runs on p4. Two synthetic entries are **2**, under the bar, and the first version of this test
    /// asserted a contents page on them and passed only because the bar was **1**.
    #[test]
    fn a_contents_page_is_labelled_by_its_dot_runs() {
        let page = contents_page(44);
        let pages = [(4, page.as_str(), Some("iii".to_string()))];

        let placed = label(&pages, &marked(), None);

        assert_eq!(placed[0].kind, Kind::TableOfContents);
        assert_eq!(placed[0].folio.as_deref(), Some("iii"));
    }

    /// **The imprint is marked by the book's apparatus** (the reader, 2026-12-24: *"how is the cruncher app going
    /// to generalize to process any PDF later on?"*). The fixture is the reference book's own p2, and the marker
    /// that fires on it is `EDITED BY` — the same page the publisher's name fired on, which is why removing the
    /// name changed **0** pages.
    #[test]
    fn the_imprint_is_marked_by_the_books_own_apparatus() {
        let pages = [(2, "SCIENCE OF EVERYDAY THINGS  volume 2: REAL-LIFE PHYSICS\nedited by NEIL SCHLAGER\nwritten by JUDSON KNIGHT", None)];

        let placed = label(&pages, &marked(), None);

        assert_eq!(placed[0].kind, Kind::Imprint);
    }

    /// **The bound is measured and not hidden**: a book whose front prints no attribution line has its title page
    /// labelled `FrontMatter` and never `Imprint`. *Encyclopedia Britannica*, Volume 7 prints **no** attribution
    /// line on any of its first eight pages, and its copyright page sits on **p2** with its title page on **p3** —
    /// the reverse order this book prints, which is what retired the positional rule.
    #[test]
    fn a_book_with_no_attribution_line_is_not_labelled_an_imprint() {
        let pages = [(3, "THE\nENCYCLOPEDIA BRITANNICA\nA\nDICTIONARY\nOF\nARTS, SCIENCES, LITERATURE AND GENERAL\nINFORMATION", None)];

        let placed = label(&pages, &marked(), None);

        assert_eq!(placed[0].kind, Kind::FrontMatter, "the title page is kept and not mislabelled");
    }

    /// **The order is positional and the book decides it**: on this book the contents is `iii` on p4 and
    /// the introduction is `v` on p5, so the TOC comes first and a fixed `00002 = TOC` would be wrong. The
    /// introduction's own page measures **23** dot runs against the contents' **44**, so the two are
    /// separated by the count and not by their position in a fixed kind list.
    #[test]
    fn the_contents_precedes_the_introduction_on_this_book() {
        let contents = contents_page(44);
        let introduction = introduction_page(23);
        let pages = [
            (4, contents.as_str(), Some("iii".to_string())),
            (5, introduction.as_str(), Some("v".to_string())),
        ];

        let placed = label(&pages, &marked(), None);

        assert_eq!(placed[0].kind, Kind::TableOfContents, "p4 is the contents");
        assert_eq!(placed[1].kind, Kind::FrontMatter, "p5 is the introduction, and it follows the contents");
    }

    /// **The bar sits above the introduction and below the contents**, which is the measurement the whole
    /// rule rests on: p3 the imprint is **35**, p5 the introduction **23**, p6 the LoC verso **15**, p7 the
    /// advisory board **6**, and only p4 the contents reaches **44**. A bar of twenty would take p5, and a
    /// bar of one would take every page of the poetry book.
    #[test]
    fn the_count_separates_the_contents_from_the_pages_that_are_not_it() {
        for (page, runs, expected) in [
            (3, 35, Kind::FrontMatter),
            (4, 44, Kind::TableOfContents),
            (5, 23, Kind::FrontMatter),
            (6, 15, Kind::FrontMatter),
            (7, 6, Kind::FrontMatter),
        ] {
            let page_text = prose_page(runs);
            let placed = label(&[(page, page_text.as_str(), None)], &marked(), None);

            assert_eq!(
                placed[0].kind,
                expected,
                "p{} at {} requested runs, {} counted: {:?}",
                page,
                runs,
                dot_runs(&page_text),
                placed[0].kind
            );
        }
    }

    /// A contents page: `Introduction………v` entries, one per line, at the measured count.
    fn contents_page(runs: usize) -> String {
        (0..runs)
            .map(|entry| format!("Frame of Reference{}{}", ".".repeat(12 + entry % 30), entry + 3))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The introduction's own page, which prints far fewer dot runs than a contents page does.
    fn introduction_page(runs: usize) -> String {
        let body = "INTRODUCTION\nOverview of the Series\nWelcome to Science of Everyday Things.";
        let leaders: Vec<String> = (0..runs).map(|entry| format!("chapter {}{}", ".".repeat(4 + entry % 8), entry)).collect();

        format!("{}\n{}", body, leaders.join("\n"))
    }

    /// An ordinary page carrying a stated number of dot runs and nothing else — **the runs are printed**,
    /// because the count is what the rule reads and a fixture with none counts as zero.
    fn prose_page(runs: usize) -> String {
        (0..runs)
            .map(|entry| format!("a line of prose here {} {}", ".".repeat(4 + entry % 8), entry))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A page that matches no marker is front matter and is **never dropped** — the book has a cover, and
    /// mimicking it means keeping it.
    #[test]
    fn an_unmarked_page_is_front_matter_and_is_not_dropped() {
        let pages = [(7, "ADVISORY BOARD\nNeil Schlager, editor", Some("vii".to_string()))];

        let placed = label(&pages, &marked(), None);

        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].kind, Kind::FrontMatter);
    }

    /// The front matter ends where the book's own structure says its content begins — p9 on this book,
    /// the first entry, `FRAME OF REFERENCE` — and the content route takes over from there.
    #[test]
    fn the_front_matter_ends_where_the_structure_says_content_begins() {
        let pages = [
            (1, "SCIENCE\nEVERYDAY\nTHINGS\nOF", None),
            (7, "ADVISORY BOARD\nNeil Schlager", Some("vii".to_string())),
            (9, "FRAME OF REFERENCE\nA frame of reference is a set of objects", Some("3".to_string())),
            (10, "MOTION\nMore body text on the same subject", Some("4".to_string())),
        ];

        let placed = label(&pages, &marked(), Some(9));

        assert_eq!(placed.iter().map(|entry| entry.page).collect::<Vec<_>>(), vec![1, 7], "p1 to p8, got {placed:?}");
        assert_eq!(placed[0].kind, Kind::Cover);
        assert_eq!(placed[1].kind, Kind::FrontMatter);
    }

    /// **The front matter ends where the book numbers in arabic** (task `00312`), and the reference book's
    /// numbering is the measurement: p1-p3 print none, p4 `iii`, p5 `v`, p6 `vi`, p7 `vii`, and p8 — the part
    /// opener — `1`. So the front is p1 to p7 and it is **one** chunk.
    #[test]
    fn the_front_matter_ends_where_the_book_numbers_in_arabic() {
        let pages = vec![
            page(1, None),
            page(2, None),
            page(3, None),
            page(4, Some("iii")),
            page(5, Some("v")),
            page(6, Some("vi")),
            page(7, Some("vii")),
            page(8, Some("1")),
        ];

        assert_eq!(ending(&pages), Some(7), "the part opener on p8 is the first arabic folio");
    }

    /// **A book with no arabic folio has no front matter**, and the two books that measure it are named:
    /// *A Selection of Poetry by Rumi* prints no folio at all, so every page would be front matter.
    #[test]
    fn a_book_with_no_arabic_folio_has_no_front_matter() {
        let pages = vec![page(1, None), page(2, None), page(3, None)];

        assert_eq!(ending(&pages), None, "no arabic folio to end the run on");
    }

    /// **A long run is the front matter and is not bounded** (task `00336`, the reader, 2026-12-18:
    /// *"Unbounded, and how likely it is to have a frontmatter more than 20 pages? Do not worry about size
    /// since they will be summarized in all cases."*). The bound used to leave such a run unmerged, and the
    /// measurement says it never fired on a book that numbers its content: *Science of Everyday Things*'s front
    /// is **7** pages, and the two books that would trip a bound of twenty — *A Selection of Poetry by Rumi*
    /// and *Encyclopedia Britannica, Volume 7* — print **no arabic folio at all**, so they reach `None` before
    /// the bound is ever asked about. What the bound did was refuse the book's own claim.
    #[test]
    fn a_long_run_is_the_front_matter_and_no_bound_refuses_it() {
        let mut pages: Vec<extract::PageText> = (1..=25).map(|n| page(n, None)).collect();
        pages.push(page(26, Some("1")));

        assert_eq!(ending(&pages), Some(25), "the book's own numbering says the front is p1 to p25");
    }

    /// **The front stops where the book's own outline names a numbered chapter** (task `00367`, the reader,
    /// 2026-12-21). The atlas file's outline is the fixture's shape: the contents at stored page 3, and
    /// `1. Introduction` at stored page 44 — physical page **45** — so the front ends at **44** and the chapter
    /// survives.
    #[test]
    fn a_numbered_destination_ends_the_front_before_the_chapter() {
        let outline = [
            extract::OutlineEntry { level: 1, title: "Table of Contents".to_string(), page: 3 },
            extract::OutlineEntry { level: 1, title: "1. Introduction".to_string(), page: 44 },
        ];

        assert_eq!(numbered_part(&outline), Some(44), "the chapter is on physical page 45, so the front ends at 44");
    }

    /// **The earliest numbered destination is the bound**, and a sub-entry inside a chapter does not move it.
    #[test]
    fn a_sub_entry_inside_a_chapter_does_not_move_the_bound() {
        let outline = [
            extract::OutlineEntry { level: 1, title: "1. Introduction".to_string(), page: 44 },
            extract::OutlineEntry { level: 2, title: "1.1 The Nervous System".to_string(), page: 50 },
        ];

        assert_eq!(numbered_part(&outline), Some(44));
    }

    /// **An outline that numbers nothing leaves the run unbounded** — which is `00336`'s rule kept, and the two
    /// books measured are named: *Encyclopedia Britannica, Volume 7* (`Front matter`, `References.—`) and
    /// *Who Really Rules the World*, **24** destinations, none numbered.
    #[test]
    fn an_outline_that_numbers_nothing_leaves_the_run_unbounded() {
        let britannica = [
            extract::OutlineEntry { level: 1, title: "Front matter".to_string(), page: 0 },
            extract::OutlineEntry { level: 1, title: "References.—".to_string(), page: 612 },
        ];

        assert_eq!(numbered_part(&britannica), None, "neither destination names a numbered part");
        assert_eq!(numbered_part(&[]), None, "a book with no outline has nothing to bound the run with");
    }

    /// **A numbered first destination is page one**, so there is no front to bound and the answer is `None`
    /// rather than page zero.
    #[test]
    fn a_numbered_first_destination_leaves_no_front_to_bound() {
        let outline = [extract::OutlineEntry { level: 1, title: "1. Introduction".to_string(), page: 0 }];

        assert_eq!(numbered_part(&outline), None);
    }

    /// A book numbered from its first page has **no** front matter, and the range is `1..=` so that case
    /// yields none rather than one page of it.
    #[test]
    fn a_book_numbered_from_the_first_page_has_no_front_matter() {
        let pages = vec![page(1, Some("1")), page(2, Some("2"))];

        assert_eq!(ending(&pages), None);
    }

    /// A page of the front matter, with nothing on it but its number.
    fn page(number: u32, folio: Option<&'static str>) -> extract::PageText {
        extract::PageText { baseline_columns: false,
            n: number,
            text: String::new(),
            ocr: false,
            images: 0,
            folio: folio.map(str::to_string),
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(),
            edges: Vec::new(),
            spans: Vec::new(),
        }
    }

    /// A single dot is not a contents entry: the run has to be three or more.
    #[test]
    fn one_dot_is_not_a_contents_entry() {
        assert_eq!(dot_runs("Chapter one. Chapter two."), 0);
        assert!(dot_runs("Frame of Reference..... 3") >= 1);
    }

    /// **The two leader shapes the book prints on one page** (task `00311`). p4 carries both — contiguous
    /// and spaced — and the spaced one is the majority of them, so counting only the contiguous runs read
    /// the page at **24** and left the contents unnamed. Measured over all 361 chunks of the run: the
    /// contents page is **42** and the next highest page in the book is **2**, median **0**.
    #[test]
    fn a_spaced_leader_counts_as_one_run_and_a_prose_sentence_counts_as_none() {
        assert_eq!(dot_runs("Conservation Laws . . . . . . . . . . . . . . . . . . . . . 27"), 1);
        assert_eq!(dot_runs("Frame of Reference....................... 3"), 1);
        assert_eq!(dot_runs("Momentum is conserved in an isolated system."), 0, "a sentence is not a leader");
        assert_eq!(dot_runs("a. b. c. d."), 0, "a letter between the dots closes the run");

        let both = "Frame of Reference..... 3\nConservation Laws . . . . . . 27\na. b. c.";
        assert_eq!(dot_runs(both), 2, "both shapes on one page, and the sentence is not counted");
    }
}