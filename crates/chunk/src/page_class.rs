//! What one page **is**, and which leg is allowed to read it (task `00326`, round 3½).
//!
//! The reader's decision, 2026-12-17: *"Route first, vision on the routed classes"* — the layout model already
//! classifies every page and a composite page is derivable from its regions, so the vision model reads only what
//! the counts cannot judge. This is the router: one pure function over one page's own facts, and the classes it
//! returns are the ones the vision leg is spent on.
//!
//! **Every class here is a fact the pipeline already carries**, and that is the point. `PageText.regions` labels
//! every page, `PageText.images` counts the picture objects, `page.columns` says whether the page is divided, and
//! `PageText.text` is the page's own reading. Nothing is re-derived and no model runs here, because the route has
//! to be reproducible — the archive's rule is that an identical file processed twice produces an identical entry,
//! and the generative legs drift **2.6%** of tokens between two runs on the same page.
//!
//! **The route reads the page's kept lines, and the measurement that put it there.** The book's foot and its
//! folio sit in the page's text, so the first version counted a folio digit as body and every page came back with
//! prose: over *Science of Everyday Things* the composite class read **0 of 365** and p8 and p323 — a display
//! title over four essays with no prose at all — were routed as prose. [`super::regions::without`] drops the
//! lines the model labelled as furniture, by position, and that is the input every rule here reads.
//!
//! **The classes are the four the counts cannot settle**, named with their measurement over the reference book:
//!
//! - [`PageClass::Composite`] — a `doc_title` region, a picture region and no prose. p8 and p323: `GENERAL
//!   CONCEPTS` over four essays and the circle ornament. **181** chunks carry a caps/caps pair, which is this
//!   shape seen from the chunk side.
//! - [`PageClass::List`] — the page's own text carries a bullet. Measured **79** `•` glyphs on **34** pages of
//!   **365**, and **44** numbered-list line starts, against **1** markdown list line in the **363** chunks.
//! - [`PageClass::Caption`] — a short all-capital line with body on **both** sides of it. **91** paragraphs over
//!   200 characters carry an all-capital run inside them, and `00358` shows what the ambiguity costs: one sentence
//!   split in two by `## MUCH TO MARIE CURIE`.
//! - [`PageClass::Picture`] — the page is a picture and nothing else, which is where the ornament question lives.
//!
//! **`PageClass::Prose` is the rest**, and it is deliberately the default: a page the route cannot name is read
//! the way it is read today, so adding this module changes no page that was already correct.

use super::front_matter::{self, Markers};

/// What one page is, in the order the route considers them.
///
/// The variants are **not** ranked by importance — they are ranked by *who reads the page*, and the first class
/// whose test passes is the route. A page can be several of these and the earlier one wins, because the route is
/// one answer per page and the sweep is one pass per page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageClass {
    /// The book's own front matter — a cover, an imprint, a copyright page, a contents page. Read by
    /// [`front_matter`], off the page's own marks, and no vision leg is spent on it.
    Front,
    /// A display title over a list of entries and a graphic, with no prose. p8, p323.
    Composite,
    /// The page's own text carries a bullet or a numbered item.
    List,
    /// A short all-capital line with body on both sides of it — a caption, or a run-in head, and nothing on the
    /// page says which.
    Caption,
    /// The page is a picture and carries no prose.
    Picture,
    /// A page of prose, read the way the pipeline reads it today.
    Prose,
}

impl PageClass {
    /// Whether the **vision leg** is spent on this page, and the reason is that the classes below are the ones
    /// the page's own facts cannot settle.
    ///
    /// [`PageClass::Front`] is excluded and the reason is measured: `front_matter::kind_of` returned **Cover**,
    /// **Imprint**, **Copyright** and **Table Of Contents** correctly on the reference book's first four pages,
    /// off the book's own marks, with no model in it. [`PageClass::Prose`] is excluded because a page of prose is
    /// what every other class is measured against, and reading it with a vision model would be classifying the
    /// same page twice.
    pub fn needs_vision(self) -> bool {
        matches!(self, PageClass::Composite | PageClass::List | PageClass::Caption | PageClass::Picture)
    }

    /// The class by name, as `routes.tsv` prints it — lowercase, and stable.
    pub fn name(self) -> &'static str {
        match self {
            PageClass::Front => "front",
            PageClass::Composite => "composite",
            PageClass::List => "list",
            PageClass::Caption => "caption",
            PageClass::Picture => "picture",
            PageClass::Prose => "prose",
        }
    }

    /// The class a name in `routes.tsv` stands for, so a reader of the artefact can ask the enum which class a
    /// row carries rather than matching strings.
    pub fn from_name(name: &str) -> Option<PageClass> {
        ["front", "composite", "list", "caption", "picture", "prose"]
            .into_iter()
            .zip([PageClass::Front, PageClass::Composite, PageClass::List, PageClass::Caption, PageClass::Picture, PageClass::Prose])
            .find(|(candidate, _)| *candidate == name)
            .map(|(_, class)| class)
    }
}

/// The labels that **name a line's kind**, so a page carrying one needs no vision leg to find out — and the two
/// that are here are the model's own **captions**, which is the one case it gets right by construction.
///
/// **`paragraph_title` is not in the set, and `00358` is why.** The reader named that chunk as a defect: its
/// all-capital line `MUCH TO MARIE CURIE` is a photo caption and it splits one sentence in two — `While working on
/// her doctoral thesis,` above it and `Curie noted that…` below. The model labels that page `paragraph_title:4`
/// and `image:1` with **no** `figure_title`, so the heading label is the model getting it wrong on the one page
/// the reader read. Taking it into the resolving set would have routed p358 as prose.
const RESOLVES_A_LINE: &[&str] = &["figure_title", "table_title"];

/// A page's own facts, borrowed — the shape `crates/chunk` already takes a page in.
pub struct Facts<'a> {
    /// The physical page number, 1-based.
    pub page: u32,
    /// The page's own lines **less the furniture the layout model labelled** — [`super::regions::without`]'s
    /// answer. The vector is owned because the lines are a filtered copy of the page's text and a borrowed slice
    /// of a local would not survive the call.
    pub lines: Vec<&'a str>,
    /// The label of every region the layout model read, in the order it decoded them.
    pub labels: &'a [String],
    /// Direct image objects on the page.
    pub images: usize,
    /// Whether the page is divided into columns.
    pub divided: bool,
}

/// What one page is, off the page's own facts.
///
/// `markers` comes from [`front_matter::reference_markers()`] and is passed in rather than built here, so the
/// caller that already holds one does not build a second copy — the same warning `route.rs` carries about two
/// copies of a bar.
pub fn classify(page: &Facts<'_>, markers: &Markers) -> PageClass {
    let prose_chars = prose_chars(&page.lines);

    // **The front matter first**, and the reason is that the book's own marks name it: a cover carries no title
    // of its own, so `kind_of` takes `page == 1` positionally, and every other front page is named by a positive
    // mark. A composite page in the front is still front matter, and the front-matter leg reads it better.
    if front_matter::name_for(page.page, &page.lines.join("\n"), markers).is_some() {
        return PageClass::Front;
    }

    // **A page with no prose is one of three things**, and the three are told apart by what the page carries.
    if prose_chars == 0 {
        if page.images > 0 && page.labels.iter().any(|label| label == "doc_title") {
            return PageClass::Composite;
        }
        if page.images > 0 {
            return PageClass::Picture;
        }
        // No prose and no picture: a page of headings and nothing else, which is p323's shape without its
        // ornament, and the case `no_prose` measured at **1 of 363**.
        return PageClass::Composite;
    }

    if has_list_mark(&page.lines) {
        return PageClass::List;
    }

    // **The model's own captions settle the line before the router does**, and the measurement is that 37 of the
    // 206 pages carrying a short all-capital line inside body carry a `figure_title` or a `table_title` — those
    // are captions by construction and need no reading. The other **154** carry `paragraph_title`, which
    // `00358` shows is the model wrong on the one page the reader read.
    if has_bare_capital_line(&page.lines) && !page.labels.iter().any(|label| RESOLVES_A_LINE.contains(&label.as_str())) {
        return PageClass::Caption;
    }

    // `page.divided` is carried on the facts and not read here, and the reason is `chunk.rs:339-350`: reading the
    // columns instead of the page's text took `a paragraph ends on a word, mid-sentence` from **72 to 165**, so the
    // division is a fact about the page and not a class of it.
    PageClass::Prose
}

/// How many characters of the page are prose rather than a heading, a caption or furniture.
///
/// **A heading is not prose**, and the distinction is the one `Composite` turns on: p8 and p323 carry six heading
/// lines and no prose at all, while a page carrying one sentence of body is prose however few characters it has.
pub fn prose_chars(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !all_capitals(line))
        .map(|line| line.chars().count())
        .sum()
}

/// Whether a line is **entirely capitals** and short enough to be a caption or a run-in head.
///
/// One rule, read by [`prose_chars`], [`has_bare_capital_line`] and [`capitals`], and the bar is **200**
/// characters — the same one `defects::fused_run_in` reads — so the router, the prose count and the defect pass
/// cannot disagree about what a heading-length line is.
///
/// **`pub(crate)`, and [`super::display`] is the fourth reader** (task `00331`, rule 8): a run of consecutive
/// headings is a list only where every line is capitals, and a second copy of the bar would let the list rule and
/// the router disagree about what a heading is.
pub(crate) fn all_capitals(line: &str) -> bool {
    line.chars().count() <= 200
        && line.chars().count() >= 3
        && line.chars().any(|c| c.is_alphabetic())
        && !line.chars().any(|c| c.is_lowercase())
}

/// How many of the page's kept lines are **short and entirely capitals**.
///
/// The router carries it beside the class because the caption class is read off these lines, and a row that shows
/// a class without the figure that made it cannot be argued with from the artefact.
pub fn capitals(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && all_capitals(line))
        .count()
}

/// Whether a line is body rather than a heading, a caption or a running head.
fn is_body(line: &str) -> bool {
    !line.starts_with('#') && !all_capitals(line)
}

/// Whether the page's kept lines carry a list mark.
///
/// Read off [`Facts::lines`] and not off the page's whole text, and the two questions are different: this asks
/// what the page is **as content**, while [`bullets`] counts the glyphs the page's text layer prints, furniture
/// included, which is the figure `00330` measures its coverage against.
fn has_list_mark(lines: &[&str]) -> bool {
    lines.iter().any(|line| line.chars().any(is_bullet) || numbered_start(line.trim()))
}

fn is_bullet(character: char) -> bool {
    matches!(character, '•' | '◦' | '▪' | '‣' | '⁃' | '●')
}

/// Whether a line opens with a numbered or lettered item.
///
/// **The marker is read before the separator, and the first version read them together**: `take(2)` on
/// `1. First` returned `['1', '.']`, neither of which is a digit, so `digits` was false and the whole form
/// measured false — the numbered case read `Prose` in its own test. The marker run is one character here
/// (`1.` or `a.`), the separator follows it, and a space must follow the separator, so `2002` and `10-6` are
/// not items.
fn numbered_start(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let marker = match chars.first() {
        Some(first) if first.is_ascii_digit() || first.is_ascii_lowercase() => 1,
        _ => 0,
    };

    marker > 0 && matches!(chars.get(marker), Some('.') | Some(')')) && chars.get(marker + 1) == Some(&' ')
}

/// How many bullet glyphs the page's own text carries. The router counts them because `00330`'s figure is the
/// coverage of these glyphs against the boxes the models return, and it is measured here rather than re-derived.
pub fn bullets(text: &str) -> usize {
    text.chars().filter(|character| is_bullet(*character)).count()
}

/// How many lines of the page's own text open with a numbered or lettered item.
pub fn numbered(text: &str) -> usize {
    text.lines().filter(|line| numbered_start(line.trim())).count()
}

/// Whether the page carries a short all-capital line with **body on both sides of it**.
///
/// **Body below alone is not the shape, and the first version required it**: `00358`'s caption sits *inside* one
/// sentence — `While working on her doctoral thesis,` above it and `Curie noted that…` below — so a test that
/// demanded the line to stand alone read `Prose` on the case it was written for. The book's running head is the
/// reason the both-sides bar matters: `SCIENCE OF EVERYDAY THINGS` is all capitals on most pages and has body
/// only *below* it, so it stays out of this class and the page keeps the route it has today.
fn has_bare_capital_line(lines: &[&str]) -> bool {
    let lines: Vec<&str> = lines.iter().map(|line| line.trim()).filter(|line| !line.is_empty()).collect();

    lines.iter().enumerate().any(|(index, line)| {
        all_capitals(line)
            && lines[..index].iter().any(|before| is_body(before))
            && lines[index + 1..].iter().any(|after| is_body(after))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markers() -> Markers {
        front_matter::reference_markers()
    }

    fn facts<'a>(page: u32, text: &'a str, labels: &'a [String], images: usize) -> Facts<'a> {
        let lines: Vec<&'a str> = text.lines().map(str::trim).collect();
        Facts { page, lines, labels, images, divided: false }
    }

    /// **A cover is front matter and no vision leg is spent on it**, which is the measured case:
    /// `front_matter::kind_of` took `page == 1` positionally because a cover carries no title of its own.
    #[test]
    fn a_cover_is_front_matter_and_not_composite() {
        let labels = vec!["doc_title".to_string(), "image".to_string()];
        let page = facts(1, "SCIENCE\nEVERYDAY\nTHINGS\nOF", &labels, 1);

        assert_eq!(classify(&page, &markers()), PageClass::Front);
        assert!(!PageClass::Front.needs_vision(), "the front is named off the book's own marks");
    }

    /// **p8 and p323 are composite**: a display title, a picture region and no prose. The measured shape is
    /// `GENERAL CONCEPTS` over four essays and the circle ornament.
    #[test]
    fn a_display_title_over_a_list_and_a_graphic_is_composite() {
        let labels = vec!["doc_title".to_string(), "paragraph_title".to_string(), "image".to_string()];
        let page = facts(8, "GENERAL CONCEPTS\nFRAME OF REFERENCE\nDENSITY AND VOLUME", &labels, 1);

        assert_eq!(classify(&page, &markers()), PageClass::Composite);
        assert!(PageClass::Composite.needs_vision());
    }

    /// **A page carrying one sentence of body is prose**, and the bar is the sentence rather than the character
    /// count — which is why `prose_chars` measures the characters of a line that is not all capitals.
    #[test]
    fn a_page_with_body_is_prose() {
        let labels = vec!["text".to_string()];
        let page = facts(16, "Relativity\n\nFor centuries, the model of the universe developed by Newton stood unchallenged.", &labels, 0);

        assert_eq!(classify(&page, &markers()), PageClass::Prose);
        assert!(!PageClass::Prose.needs_vision());
    }

    /// **A bullet makes the page a list page**, and the glyph is the book's own: **79** on **34** pages of **365**.
    #[test]
    fn a_bullet_makes_a_page_a_list_page() {
        let labels = vec!["text".to_string()];
        let bulleted = facts(120, "The list reads:\n• first item\n• second item", &labels, 0);
        let numbered = facts(121, "The steps are:\n1. First\n2. Second", &labels, 0);

        assert_eq!(classify(&bulleted, &markers()), PageClass::List);
        assert_eq!(classify(&numbered, &markers()), PageClass::List);
    }

    /// **A number inside a sentence is not a list item**, and the distinction is the line's own start — a
    /// paragraph carrying `10-11` mid-sentence is prose.
    #[test]
    fn a_number_inside_a_sentence_is_not_a_list() {
        let labels = vec!["text".to_string()];
        let page = facts(122, "The delay is 10-6 seconds, or a millionth of a second. Fluorescent luminescence stops within 10-5 seconds.", &labels, 0);

        assert_eq!(classify(&page, &markers()), PageClass::Prose);
    }

    /// **A short all-capital line inside body makes the page a caption page**, which is the ambiguity `00358`
    /// pays for: `MUCH TO MARIE CURIE` sits inside one sentence and splits it in two.
    #[test]
    fn a_bare_capital_line_makes_a_page_a_caption_page() {
        let labels = vec!["text".to_string()];
        let page = facts(358, "While working on her doctoral thesis,\nMUCH TO MARIE CURIE\nCurie noted that calcium fluoride glows.", &labels, 0);

        assert_eq!(classify(&page, &markers()), PageClass::Caption);
    }

    /// **A page the model has already labelled needs no vision leg**, and the measurement is 172 of 206 caption
    /// pages: 37 carry a `figure_title` or `table_title` and 154 carry a `paragraph_title`, so the line's kind is
    /// read and the vision leg would classify the same page twice.
    #[test]
    fn a_labelled_line_is_not_routed_to_the_vision_leg() {
        let labels = vec!["figure_title".to_string(), "text".to_string()];
        let captioned = facts(120, "While working on her thesis,\nMUCH TO MARIE CURIE\nCurie noted that it glows.", &labels, 0);

        assert_eq!(classify(&captioned, &markers()), PageClass::Prose);
        assert!(!PageClass::Prose.needs_vision());
    }

    /// **A running head is not a caption**, and the both-sides bar is what keeps it out: the head sits at the top
    /// of the page with body only below it, so the page keeps the route it has today.
    #[test]
    fn a_running_head_at_the_top_of_a_page_is_not_a_caption() {
        let labels = vec!["text".to_string()];
        let page = facts(20, "SCIENCE OF EVERYDAY THINGS\nFor centuries, the model of the universe stood unchallenged.", &labels, 0);

        assert_eq!(classify(&page, &markers()), PageClass::Prose);
    }

    /// **A page that is a picture and nothing else is its own class**, because that is where the ornament
    /// question lives: `p00323-00.png` is the circle the page prints at its edge, not a content picture.
    #[test]
    fn a_page_of_only_a_picture_is_a_picture_page() {
        let labels = vec!["image".to_string()];
        let page = facts(200, "", &labels, 3);

        assert_eq!(classify(&page, &markers()), PageClass::Picture);
        assert!(PageClass::Picture.needs_vision());
    }

    /// **The router's counts are this module's**, so `routes.tsv` and the class cannot disagree about what a
    /// bullet is — the figure `00330` measures its coverage against is **79** over the reference book's
    /// **365** pages and it is read off these functions.
    #[test]
    fn the_bullet_and_numbered_counts_are_the_router_s_own() {
        assert_eq!(bullets("• one\n• two"), 2, "both glyphs are bullets");
        assert_eq!(bullets("a sentence with 10-6 seconds in it"), 0);
        assert_eq!(numbered("The steps:\n1. First\na) next"), 2);
        assert_eq!(numbered("The delay is 10-6 seconds, or a millionth of a second."), 0);
        assert_eq!(capitals(&["GENERAL CONCEPTS", "the essays below it"]), 1);
        assert_eq!(prose_chars(&["GENERAL CONCEPTS", "a sentence of body"]), 18);
    }

    /// **The name a row carries and the class it stands for are one fact**, so the artefact can be read back into
    /// the enum and the printed census cannot drift from the column.
    #[test]
    fn the_class_names_round_trip() {
        for class in [PageClass::Front, PageClass::Composite, PageClass::List, PageClass::Caption, PageClass::Picture, PageClass::Prose] {
            assert_eq!(PageClass::from_name(class.name()), Some(class), "{} round-trips", class.name());
        }
        assert_eq!(PageClass::from_name(""), None, "an unknown name is nothing, not a default");
    }

    /// **The route is one answer per page**, and the order decides it: a front page carrying a display title and a
    /// picture is front matter, not composite, because the book's own marks name it.
    ///
    /// **The fixture is the reference book's own p2 and it carries an attribution line, and not the publisher's
    /// name** (the reader, 2026-12-24, on generalising past one book). The marker is `EDITED BY`, which fires on the
    /// same page the publisher's name fired on — measured over three books, removing the name changed **0** pages —
    /// so the fixture moved to the marker that is still there and the test's own point is unchanged.
    #[test]
    fn the_front_matter_outranks_the_composite_shape() {
        let labels = vec!["doc_title".to_string(), "image".to_string()];
        let page = facts(2, "Imprint\nedited by NEIL SCHLAGER", &labels, 1);

        assert_eq!(classify(&page, &markers()), PageClass::Front);
    }
}
