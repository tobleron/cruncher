//! Assembling the book: one edition per rendering, over the entry's chapters (tasks `00293`, `00341`).
//!
//! The reader, 2026-12-19: *"I want to revise the generated asciidoc files aggregated into one adoc file for
//! the Science of Everyday.. ebook, and also an aggregated since markdown file for the llm."* So the book is
//! assembled **twice**, once per rendering, and the two artefacts are the same chapters in the two marks.
//!
//! The chunks are pipeline units — one file per `map.yaml` entry, each opening with its own top heading (the
//! contract `crates/chunk`'s `shape` checks). The edition is the reader's artefact: the book as one document,
//! in the document's order, front matter included because front matter is entries in the map like any other.
//! Assembly is therefore a pure rearrangement over chapter texts the caller already resolved (map order in, map
//! order out) — reading the entry, and the CLI command that drives it, are the caller's; this module owns only
//! the ladder and the marks.
//!
//! **The ladder** (the reader, 2026-12-16, choosing the edition route from three): the book's main title
//! **once**, the chapter at the second level, the book's own sub-headings at the third, and the cruncher's
//! generated topic titles **smallest**. Measured reason: *Science of Everyday Things* carries **357** generated
//! paragraph titles against **841** of the author's own, so aggregating chunks as they stand would print
//! **357** largest-size headings over the author's **841**. The mapping applied here:
//!
//! - an entry whose title the pipeline generated heads at the **fourth** level — below the sub-heading tier,
//!   because it names a topic the chunker found, not a chapter the author titled;
//! - every other entry heads at the **second** level;
//! - the chapter's own leading title line is dropped (the assembly heading replaces it, never duplicates it)
//!   and its remaining headings shift one level down, capped at six — so an author chapter's sub-headings land
//!   at the third level under either tier;
//! - each chapter carries its page range in the edition's own comment syntax, and — the reader's own addition,
//!   2026-12-19 — **the source artefact it was read from**, so a remark can name where it happened:
//!   *"when I review and have remarks I can tell you exactly where the problems occured."*
//!
//! Block delimiters are not shifted: a `#` inside a markdown sample, or a `----` listing in AsciiDoc, is text
//! and not a heading, and re-levelling it would corrupt the sample the reader asked to see.

/// **Which rendering of the book is being assembled** (task `00341`).
///
/// **A local pair of marks, and the reason is a dependency edge.** `crates/chunk` owns `syntax::Form` — the same
/// `=` / `#` pair, and `heading(form, level)` writes either — but `crates/summarize` does not depend on
/// `crates/chunk`, and adding that edge for one enum would invert a layer that runs chunking before summarising.
/// So the marks are named here, in the one module that needs them, and the reason is written beside them rather
/// than left for the next reader to discover as a cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edition {
    /// `chunks_adoc/*.adoc` — the canonical edition: `=` headings, `//` comments, `----` listings.
    AsciiDoc,
    /// `chunks_md/*.md` — the derived edition: `#` headings, `<!-- -->` comments, fenced samples.
    #[default]
    Markdown,
}

impl Edition {
    /// The extension an assembled book of this rendering is written under.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Edition::AsciiDoc => "adoc",
            Edition::Markdown => "md",
        }
    }

    /// The character a heading of this rendering opens with.
    #[must_use]
    pub const fn mark(self) -> char {
        match self {
            Edition::AsciiDoc => '=',
            Edition::Markdown => '#',
        }
    }

    /// A heading of `level`, in this rendering's own mark, capped at six.
    #[must_use]
    pub fn heading(self, level: usize) -> String {
        self.mark().to_string().repeat(level.clamp(1, 6))
    }

    /// **A comment in this rendering's own syntax** — the page range travels this way, machine-readable for the
    /// readers that follow and no second visible line beside the chapter's own. The source artefact used to travel
    /// it too and no longer does (`render_chapter`, task `00386`, step 3): the file name is the pipeline's and not
    /// the book's, so it stays in `map.yaml` and in the entry.
    #[must_use]
    pub fn comment(self, body: &str) -> String {
        match self {
            Edition::AsciiDoc => format!("// {body}"),
            Edition::Markdown => format!("<!-- {body} -->"),
        }
    }

    /// The delimiters a literal or listing block opens and closes with, in this rendering.
    fn delimiters(self) -> &'static [&'static str] {
        match self {
            Edition::AsciiDoc => &["----", "****"],
            Edition::Markdown => &["```", "~~~"],
        }
    }

    /// **Whether a line is a heading of this rendering**, and at what level. The rule is the one
    /// `relevel_body` has always applied: one to six marks, and either nothing after them or a space — so
    /// `#hashtag` and `=equal` are prose in both editions.
    fn heading_level(self, line: &str) -> Option<(usize, &str)> {
        let marks = line.chars().take_while(|c| *c == self.mark()).count();
        let rest = &line[marks..];

        if (1..=6).contains(&marks) && (rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t')) {
            Some((marks, rest))
        } else {
            None
        }
    }

    /// Whether a line is this rendering's own comment, which is what lets `relevel_body` look past the marker a
    /// caller put in front of a chapter for the chapter's title line.
    fn is_comment(self, line: &str) -> bool {
        match self {
            Edition::AsciiDoc => line.starts_with("//"),
            Edition::Markdown => line.starts_with("<!--"),
        }
    }

    /// Whether a line opens or closes a block of this rendering.
    fn is_delimiter(self, line: &str) -> bool {
        self.delimiters().iter().any(|delimiter| line.starts_with(delimiter))
    }

    /// **A block identifier, in the rendering's own syntax** (task `00352`) — `[[chapter-00002]]` above the
    /// heading in AsciiDoc so an internal reference can arrive at it, and the same identifier as a comment in
    /// markdown, where nothing resolves a reference and the derived copy carries no links at all.
    fn id(self, anchor: &str) -> String {
        match self {
            Edition::AsciiDoc => format!("[[{anchor}]]"),
            Edition::Markdown => format!("<!-- {anchor} -->"),
        }
    }
}

/// One chapter of the edition, as the caller resolved it from the entry: the map title and its provenance, the
/// physical page range when the source has pages, **the artefact the chapter's text was read from**, and the
/// chapter's own text in the rendering's marks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chapter<'a> {
    pub title: &'a str,
    /// Whether the pipeline generated this title (`map.yaml`'s `title_generated`).
    pub title_generated: bool,
    /// Physical source pages, 1-based; both `None` on a sectioned source.
    pub start_page: Option<u32>,
    pub end_page: Option<u32>,
    /// The chapter's text, leading title line included.
    pub markdown: &'a str,
    /// **The source artefact, named** — `00013_Statics and Equilibrium.adoc` on the canonical side, and the
    /// chunk's own number on the derived one — written before the chapter's heading so a reader's remark can
    /// point at one place rather than at "somewhere in the book" (task `00341`, the reader, 2026-12-19).
    pub source: Option<&'a str>,
}


/// Re-level one chapter body for aggregation: drop its leading title line and shift every remaining heading one
/// level down, capped at six, leaving blocks untouched.
///
/// **The leading line is dropped only where a heading is printed to replace it** — `printed_heading` below. Where
/// none is printed the chapter carries no name of its own at the assembly's level, so its leading line is the only
/// name the book has and it stays, shifted down under the book's title. Dropping it unconditionally took the name
/// off *A Selection of Poetry by Rumi*'s four chapters, which carry `= Masnavi VI 233`, `= said, 'Thou art harsh…'`
/// and `= Nicholson` twice in `chunks_adoc/` and **none** at all in `book.adoc`.
///
/// **The search for the title line looks past the blanks and the comments a caller put in front of it**
/// (task `00341`), because the marker is not the title and a marker in front of it would otherwise keep the
/// title — printed twice, once at the assembly's level and once shifted.
fn relevel_body(edition: Edition, markdown: &str, printed_heading: bool) -> String {
    let mut lines: Vec<&str> = markdown.lines().collect();
    if printed_heading {
        if let Some(first) = lines.iter().position(|line| {
            let trimmed = line.trim_start();
            !trimmed.is_empty() && !edition.is_comment(trimmed)
        }).and_then(|position| edition.heading_level(lines[position].trim_start()).map(|_| position)) {
            lines.remove(first);
        }
    }

    let mut in_block = false;
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    for line in lines {
        let trimmed = line.trim_start();
        if edition.is_delimiter(trimmed) {
            in_block = !in_block;
            out.push(line.to_string());
            continue;
        }
        if in_block {
            out.push(line.to_string());
            continue;
        }
        match edition.heading_level(trimmed) {
            Some((level, rest)) => out.push(format!("{}{}", edition.heading(level + 1), rest)),
            None => out.push(line.to_string()),
        }
    }
    out.join("\n").trim().to_string()
}


/// **The anchor a chapter's heading carries in the assembled book** (task `00352`, the reader: *"the hyperlink
/// should actually go directly to the title where the chapter / title begins, like in a normal book"*).
///
/// The chunk's own number is the anchor, because it is what the file name is built from and it is unique in an
/// entry, so two chapters of one name stay two anchors.
fn anchor_of(source: Option<&str>) -> Option<String> {
    let digits: String = source?.trim().chars().take_while(|character| character.is_ascii_digit()).collect();

    (!digits.is_empty()).then(|| format!("chapter-{digits}"))
}

/// **A contents link that named a file now names the chapter inside the book.** The book is one document, so a
/// link written against `chunks_adoc/`' file names sends the reader out of the book they are reading; the same target
/// resolved to the chapter's own heading keeps them in it.
fn internal_links(body: &str, anchors: &[(String, String)]) -> String {
    let lines: Vec<String> = body
        .lines()
        .map(|line| {
            let Some((before, rest)) = line.split_once("xref:") else {
                return line.to_string();
            };

            let (target, after) = match rest.split_once('[') {
                Some((target, after)) => (target, after),
                None => return line.to_string(),
            };

            match anchors.iter().find(|(file, _)| file == target) {
                Some((_, anchor)) => format!("{before}xref:{anchor}[{after}"),
                None => line.to_string(),
            }
        })
        .collect();

    if body.ends_with('\n') {
        format!("{}\n", lines.join("\n"))
    } else {
        lines.join("\n")
    }
}

/// One chapter in the edition: **its ladder heading**, its page range in the edition's own comment syntax, then
/// its re-levelled body.
///
/// **The heading carries the chapter's anchor** so an internal link can arrive at it, and the body's own links
/// are resolved against the whole book's anchors — the contents pages are written in the front matter and point
/// at chapters further on, so the mapping is the book's and not this chapter's.
///
/// **The source artefact is not printed, and the page range is** (task `00386`, step 3). The two travelled the same
/// way — `Edition::comment` carried both — and the measurement is that they are not the same kind of thing: over the
/// six assembled books the comments split **exactly in half**, **90** pipeline file names (`00000_Front
/// matter.adoc`) against **90** page ranges (`pages 2-7`). The file name is the pipeline's own naming, which the
/// reader's ruling below already puts *"where the pipeline's own naming belongs: the file name and `map.yaml`"*;
/// the page range is the book's own traceability, which the reader retrieves a citation by. The name stays in
/// `map.yaml` and in the entry, and the anchor is still taken from it — `anchor_of` reads the digits, not the line.
fn render_chapter(edition: Edition, chapter: &Chapter<'_>, anchors: &[(String, String)]) -> String {
    let title = chapter.title.trim();
    let title = if title.is_empty() { "Untitled" } else { title };
    let mut out = String::new();

    if let Some(anchor) = anchor_of(chapter.source) {
        out.push_str(&edition.id(anchor.as_str()));
        out.push('\n');
    }

    // **Whether the book prints a heading for this chapter** — the reader's rule below, and the same fact the body
    // needs before it decides whether the chapter's own leading line has a replacement.
    let printed = !chapter.title_generated;

    // **Figure paths are relative to the chunk's own folder**, so a book
    // written at the entry root must drop the `../` — otherwise every
    // reference loads from the parent directory and nothing resolves.
    let body = internal_links(&relevel_body(edition, chapter.markdown, printed), anchors)
        .replace("../figures/", "figures/");

    // **A name the pipeline generated is not printed** (the reader, 2026-12-20: *"The word front matter should not
    // be included inside the file. No normal book makes that."*, and on the first attempt at fixing it: *"I still
    // see 'Front matter' you did not fix that one?"*).
    //
    // **Unconditional, and a conditional answer hands the label back on the next book.** The gate first tried kept
    // the name where the chapter's own pages head nothing, which retired it on the carried entry — **1** of the
    // **31** chapters carries a generated name and its body carries the book's printed heading — but a book whose
    // front matter prints no heading at all would take the other arm and print the word the reader says no book
    // prints. So the name stays where the pipeline's own naming belongs: the file name and `map.yaml`.
    //
    // **The flag says the pipeline invented a name, not that the page printed none.** `--layout-entry` takes the
    // chapter's own title from the opening line the page set apart (`00379`), which is the book's own name and not
    // an invention, so a generated entry can carry a heading of its own in `chunks_adoc/` — and then this branch prints
    // nothing while the body's line was dropped, and the chapter reached the book with no name at all.
    if printed {
        out.push_str(&format!("{} {}\n", edition.heading(2), title));
    }

    if let (Some(start), Some(end)) = (chapter.start_page, chapter.end_page) {
        out.push_str(&edition.comment(&format!("pages {start}-{end}")));
        out.push('\n');
    }

    out.push('\n');
    out.push_str(&body);
    out.push('\n');
    out
}

/// **The document header, and only in AsciiDoc.** CommonMark has no attribute lines, so a `:toc: left` in the
/// derived copy would print as text beside the chapter it belongs to (`00386`).
///
/// **The ten are the base model's own** (`docs/base_book.adoc`, task `00379`): what the book is, how its
/// contents and its sections are presented, where its pictures live, and what a caption is called.
///
/// **The four the pipeline has no fact for are left out rather than invented** — the author, the language, the
/// description and the keywords. `analysis.json` carries `document`, `outline`, `page_headings` and
/// `total_pages` and nothing else, so there is no author to print and no language measured; the tie-break in
/// `AGENTS.md` is accuracy for the reader, and a header that names a real author is worth more than one that
/// names a guess. Recovering them is its own step and is named in `00386`.
const HEADER: &[&str] = &[
    ":doctype: book",
    ":toc: left",
    ":toclevels: 3",
    ":sectnums:",
    ":sectanchors:",
    ":sectlinks:",
    ":imagesdir: figures",
    ":figure-caption: Figure",
    ":table-caption: Table",
    ":example-caption: Example",
];

/// **The most words a name can carry before it is a sentence and not a name** (`00386`, step 4).
const MAX_AUTHOR_WORDS: usize = 4;

/// **The author is the book's own, and printed only where the book states it** (`00386`, step 4).
///
/// **The cataloguing slash is the test.** A book names its author many ways in prose, and choosing among
/// those ways is a guess: *Science of Everyday Things* carries `=== edited by NEIL SCHLAGER written by
/// JUDSON KNIGHT` as a heading, `A Schlager Information Group Book Neil Schlager, Editor Written by Judson
/// Knight` in running text, and `Science of everyday things / written by Judson Knight, Neil Schlager,
/// editor.` as its own cataloguing line. Only the last is a form where the book has already chosen — the slash
/// is the separator the cataloguer uses, and what follows is the statement of responsibility, so the name is
/// the book's and not the pipeline's.
///
/// **Four of the six live entries carry no such line and get no author.** *A Selection of Poetry by Rumi*
/// carries `*Various translators, sources*`, which is not a name; the three Britannica entries and *Who Really
/// Rules the World* carry none at all. The tie-break in `AGENTS.md` is accuracy for the reader, so an author on
/// one book and none on five is worth more than an author guessed on six.
///
/// **Read off the front matter alone**, because that is where a printed book puts its statement of
/// responsibility — and `map.yaml` puts front matter first, so the first chapter is that page.
#[must_use]
pub fn author_of(chapters: &[Chapter<'_>]) -> Option<String> {
    let front = chapters.first()?.markdown;
    let line = front.lines().find(|line| line.contains(" / ") && line.contains("written by "))?;
    let statement = line.split("written by ").nth(1)?;
    let name = statement.split([',', '.', ';', '*', ':']).next()?.trim();
    let words = name.split_whitespace().count();
    (1..=MAX_AUTHOR_WORDS).contains(&words).then(|| name.to_string())
}

/// Assemble one book: the book title once, then every chapter in the order given — which is `map.yaml`'s
/// order, the document's own — front matter entries included as the chapters they are in the map.
///
/// The chapters' figures travel as their chunks cite them: chunk text references `figures/…` relative to the
/// entry root, and a book written at the entry root keeps those paths valid with no rewriting. **The AsciiDoc
/// copy is the exception**, because its header names `figures/` as the images directory: there the macro carries
/// the bare file name and the attribute does the work, and the derived copy keeps the path it was given.
#[must_use]
pub fn assemble_book(edition: Edition, book_title: &str, chapters: &[Chapter<'_>]) -> String {
    // **The mapping is the book's** — the contents pages are written in the front matter and point at chapters
    // further on, so every chapter's source file is resolved against every other chapter's anchor.
    let anchors: Vec<(String, String)> = chapters
        .iter()
        .filter_map(|chapter| {
            let source = chapter.source.map(str::trim).filter(|source| !source.is_empty())?;
            anchor_of(Some(source)).map(|anchor| (source.to_string(), anchor))
        })
        .collect();

    let mut out = format!("{} {}\n", edition.heading(1), book_title.trim());

    if edition == Edition::AsciiDoc {
        // **The author is the book's own line under the title** (`docs/base_book.adoc:20-22`, `00386` step 4):
        // the model prints `Jane A. Author` as a plain line, not as an attribute, and it sits before the ten.
        // The derived copy carries no author, because CommonMark has no title-page block and the line would
        // print as a paragraph beside the first chapter.
        if let Some(author) = author_of(chapters) {
            out.push_str(&author);
            out.push('\n');
        }
        for line in HEADER {
            out.push_str(line);
            out.push('\n');
        }
    }

    out.push('\n');

    for chapter in chapters {
        out.push_str(&render_chapter(edition, chapter, &anchors));
        out.push('\n');
    }

    if edition == Edition::AsciiDoc {
        return out.replace("image::figures/", "image::");
    }

    out
}

/// Assemble the summary edition: the same ladder over the per-chapter summary texts, one section per chapter,
/// each grounded in its chapter by carrying that chapter's own rendered summary under its heading (prose the
/// summarising run wrote, arranged — never generated here).
#[must_use]
pub fn assemble_summaries(edition: Edition, book_title: &str, chapters: &[Chapter<'_>]) -> String {
    // The summary edition is the book's ladder over summary texts; the chapter bodies fed in are the rendered
    // per-chapter summaries, whose own headings (if any) re-level by the same rule as the book's.
    assemble_book(edition, book_title, chapters)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter<'a>(
        title: &'a str,
        generated: bool,
        pages: (Option<u32>, Option<u32>),
        markdown: &'a str,
    ) -> Chapter<'a> {
        chapter_named(title, generated, pages, markdown, None)
    }

    fn chapter_named<'a>(
        title: &'a str,
        generated: bool,
        pages: (Option<u32>, Option<u32>),
        markdown: &'a str,
        source: Option<&'a str>,
    ) -> Chapter<'a> {
        Chapter { title, title_generated: generated, start_page: pages.0, end_page: pages.1, markdown, source }
    }

    /// **The words of a text with its marks and its markers taken out** — which is what the two renderings are
    /// compared by, and why the comparison is over the words and not the bytes. A heading mark is not a word and
    /// neither is a comment: the page range and the source artefact travel as comments in each edition's own
    /// syntax, so they are taken out here rather than compared as text. **A block identifier is the same kind of
    /// thing** (task `00352`): `[[chapter-00002]]` is metadata a reader's link resolves against, and the derived
    /// copy carries the same identifier as a comment, so both are taken out and the two sides stay comparable.
    fn words(text: &str) -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter(|line| {
                // **A document attribute is furniture and not prose**, the same class as a comment: the AsciiDoc
                // copy carries the header and the derived copy has no such line, so the two sides are compared
                // over what the book says and not over what it is configured with (`00386`).
                !line.starts_with("//") && !line.starts_with("<!--") && !line.starts_with("[[")
                    && !line.starts_with(':')
            })
            .map(|line| line.trim_start_matches(['=', '#']))
            .flat_map(|line| line.split(|c: char| !c.is_alphanumeric()))
            .map(|word| word.to_lowercase())
            .filter(|word| !word.is_empty())
            .collect()
    }

    #[test]
    fn the_book_title_appears_once_and_chapters_follow_the_given_order() {
        let book = assemble_book(
            Edition::Markdown,
            "Science of Everyday Things",
            &[
                chapter("Front matter", true, (Some(1), Some(4)), "# Front matter\n\nCover words.\n"),
                chapter("Kinematics", false, (Some(5), Some(9)), "# Kinematics\n\n## Motion\n\nBody.\n"),
            ],
        );
        assert_eq!(book.matches("\n# ").count() + usize::from(book.starts_with("# ")), 1, "one book title: {book}");
        // **The order is read off the chapter's own words, and not off the pipeline's label** — the label is not
        // printed, so the front matter carries the cover text it was cut from.
        assert!(book.find("Cover words.").unwrap() < book.find("## Kinematics").unwrap(), "map order kept: {book}");
        assert!(book.contains("<!-- pages 1-4 -->") && book.contains("<!-- pages 5-9 -->"), "ranges: {book}");
    }

    #[test]
    fn the_book_carries_the_document_header_and_only_in_asciidoc() {
        let chapters = [chapter("Kinematics", false, (Some(1), Some(2)), "# Kinematics\n\nBody.\n")];

        let adoc = assemble_book(Edition::AsciiDoc, "Book", &chapters);
        let derived = assemble_book(Edition::Markdown, "Book", &chapters);

        assert!(adoc.starts_with("= Book\n"), "the title still opens the book: {adoc}");

        for line in HEADER {
            assert!(adoc.contains(&format!("\n{line}\n")), "{line} is in the header: {adoc}");
        }

        assert!(!derived.contains(":doctype:"), "CommonMark has no attribute lines: {derived}");
        assert!(derived.starts_with("# Book\n\n"), "the derived copy is unchanged: {derived}");
    }

    /// **The author is the book's own line, and printed only where the book states one** (`00386`, step 4).
    #[test]
    fn the_author_is_the_books_own_line_and_only_where_the_book_states_one() {
        // **The cataloguing line is the form the book has already chosen** — *Science of Everyday Things*
        // carries it verbatim, and the pipeline reads the name off it rather than out of its own prose.
        let stated = [chapter(
            "Front matter",
            false,
            (Some(2), Some(7)),
            "= Front matter\n\nScience of everyday things / written by Judson Knight, Neil Schlager, editor.\n",
        )];
        let book = assemble_book(Edition::AsciiDoc, "Book", &stated);
        assert!(
            book.starts_with("= Book\nJudson Knight\n:doctype: book\n"),
            "the book's own name under the title: {book}"
        );

        // **A book that names no author gets no author.** *A Selection of Poetry by Rumi* prints
        // `*Various translators, sources*`, which is not a name, and the tie-break is accuracy for the reader.
        let silent = [chapter(
            "Front matter",
            false,
            (Some(2), Some(7)),
            "= Front matter\n\n*Various translators, sources*\n",
        )];
        let plain = assemble_book(Edition::AsciiDoc, "Book", &silent);
        assert!(
            plain.starts_with("= Book\n:doctype: book\n"),
            "no name is invented: {plain}"
        );
        // **The name still stands where the book printed it** — the front matter carries its own cataloguing
        // line in both renderings — but **nothing is put under the title in CommonMark**, which has no
        // title-page block, so the line would print as a paragraph beside the first chapter.
        let plain_markdown = assemble_book(Edition::Markdown, "Book", &stated);
        assert!(
            plain_markdown.starts_with("# Book\n\n"),
            "no author line under the title in CommonMark: {plain_markdown}"
        );
        assert!(
            plain_markdown.contains("Judson Knight"),
            "the book's own line travels in both renderings: {plain_markdown}"
        );
    }

    #[test]
    fn the_pictures_resolve_against_the_images_directory() {
        let chapters = [chapter("Cover", false, (Some(1), Some(1)), "# Cover\n\nimage::figures/p00001-00.png[cover]\n")];

        let adoc = assemble_book(Edition::AsciiDoc, "Book", &chapters);

        assert!(adoc.contains(":imagesdir: figures"), "the attribute is present: {adoc}");
        assert!(adoc.contains("image::p00001-00.png[cover]"), "the macro carries the bare name: {adoc}");
        assert!(!adoc.contains("image::figures/"), "no path is doubled: {adoc}");

        let derived = assemble_book(
            Edition::Markdown,
            "Book",
            &[chapter("Cover", false, (Some(1), Some(1)), "# Cover\n\nPicture (figures/p00001-00.png) — cover\n")],
        );

        assert!(derived.contains("figures/p00001-00.png"), "the derived copy keeps its own path: {derived}");
    }

    #[test]
    fn a_generated_name_is_not_printed_and_the_author_chapter_heads_at_two() {
        // **The three shapes a generated entry can take**, and the flag is about the *name* and not about the page.
        // A fallback group the scan could not name carries `title: ""` and no heading in its body (chunk.rs, task
        // `00311`), so nothing is printed for it. `--layout-entry` then takes the chapter's own title from the
        // opening line the page set apart (`00379`) — the book's own name, still on a generated entry — and that
        // line is the only name the book has, so it stays.
        let book = assemble_book(
            Edition::Markdown,
            "Book",
            &[
                chapter("Real Chapter", false, (Some(1), Some(2)), "# Real Chapter\n\n## Section\n\nText.\n"),
                chapter("", true, (Some(3), Some(4)), "Cover words.\n"),
                chapter("", true, (Some(5), Some(6)), "# Masnavi VI 233\n\n## Detail\n\nText.\n"),
            ],
        );
        assert!(book.contains("\n## Real Chapter\n"), "author chapter at ##: {book}");
        assert!(book.contains("\n### Section\n"), "its sub-heading at ###: {book}");
        assert!(!book.contains("Untitled"), "the pipeline's own label is not printed: {book}");
        assert!(book.contains("Cover words."), "the unnamed chapter's body travels: {book}");
        assert!(book.contains("\n## Masnavi VI 233\n"), "the page's own heading stays, under the book: {book}");
        assert!(book.contains("\n### Detail\n"), "the unnamed chapter's own body still shifts by one: {book}");
        assert!(!book.contains("# Real Chapter\n\n##"), "the chapter's own title line is replaced, not kept: {book}");
    }

    #[test]
    fn relevel_caps_at_six_and_leaves_fenced_code_alone() {
        let body = "# T\n\n###### Deep\n\n```\n# not a heading\n## also not\n```\n\n## Real\n";
        let out = relevel_body(Edition::Markdown, body, true);
        assert!(out.contains("###### Deep"), "capped: {out}");
        assert!(out.contains("# not a heading") && out.contains("## also not"), "fenced untouched: {out}");
        assert!(out.contains("### Real"), "shifted: {out}");
        assert!(!out.starts_with("# T"), "title dropped: {out}");
    }

    #[test]
    fn a_sectioned_source_gets_no_page_comment() {
        let book = assemble_book(Edition::Markdown, "Book", &[chapter("Chapter", false, (None, None), "# Chapter\n\nText.\n")]);
        assert!(!book.contains("<!-- pages"), "no physical pages, no range: {book}");
        assert!(book.contains("\n## Chapter\n"), "the chapter still heads: {book}");
    }

    #[test]
    fn the_summary_edition_has_one_grounded_section_per_chapter() {
        let summaries = assemble_summaries(
            Edition::Markdown,
            "Book",
            &[
                chapter("Alpha", false, (Some(1), Some(2)), "Alpha is summarised here."),
                chapter("Beta", true, (Some(3), Some(6)), "Beta is summarised there."),
            ],
        );
        assert_eq!(summaries.matches("<!-- pages").count(), 2, "one section per chapter: {summaries}");
        let alpha = summaries.find("Alpha is summarised here.").expect("alpha grounded");
        let beta = summaries.find("Beta is summarised there.").expect("beta grounded");
        assert!(summaries.find("## Alpha").unwrap() < alpha && alpha < beta, "sections in order, text under its heading: {summaries}");
        assert!(!summaries.contains("Beta\n"), "the pipeline's name is not printed here either: {summaries}");
    }

    #[test]
    fn an_empty_book_is_its_title_alone() {
        assert_eq!(assemble_book(Edition::Markdown, "Empty", &[]), "# Empty\n\n");
    }

    #[test]
    fn the_canonical_edition_heads_with_equals_and_comments_with_slashes() {
        let book = assemble_book(
            Edition::AsciiDoc,
            "Book",
            &[chapter_named(
                "Real Chapter",
                false,
                (Some(5), Some(9)),
                "= Real Chapter\n\n== Section\n\nText.\n",
                Some("00013_Statics and Equilibrium.adoc"),
            )],
        );
        assert!(book.starts_with("= Book\n"), "the book title heads once, in the canonical mark: {book}");
        assert!(book.contains("\n== Real Chapter\n"), "the author's chapter at the second level: {book}");
        assert!(book.contains("\n=== Section\n"), "its sub-heading at the third: {book}");
        assert!(book.contains("// pages 5-9\n"), "the range in the canonical comment syntax: {book}");
        // **The pipeline's own file name is not printed** (task `00386`, step 3). It stays in `map.yaml` and in the
        // entry, and the reader receives the book: the six assembled books carried **90** such lines against **90**
        // page ranges, so the two were travelling together and were not the same kind of thing.
        assert!(!book.contains("00013_Statics and Equilibrium.adoc"), "the source artefact is not printed: {book}");
        assert!(!book.contains("<!--"), "no markdown comment survives in the canonical edition: {book}");
    }

    #[test]
    fn a_marker_in_front_of_a_chapter_does_not_keep_its_title_line() {
        // The derived side puts a chunk number in front of every chunk, so the first line the ladder meets is
        // the marker and not the chapter's title. Measured reason: without the look-past, the title survives
        // and is printed twice — once at the assembly's level and once shifted by one.
        let body = "<!-- chunk 00374 -->\n# Statics and Equilibrium\n\n## Concept\n\nText.\n";
        let out = relevel_body(Edition::Markdown, body, true);
        assert!(out.contains("<!-- chunk 00374 -->"), "the marker travels: {out}");
        assert!(out.contains("### Concept"), "the sub-heading shifts: {out}");
        assert!(!out.contains("## Statics and Equilibrium"), "the chapter's own title is dropped, not shifted: {out}");
    }

    #[test]
    fn the_look_past_still_runs_when_no_heading_is_printed() {
        // Where the book prints no heading for the chapter, the body's leading line is kept — so the look-past has
        // to find the marker and not stop on it. Measured on *A Selection of Poetry by Rumi*: the four chapters
        // carrying a heading in `chunks_adoc/` reached `book.adoc` with **none**, because the line was dropped and no
        // replacement was printed.
        let body = "<!-- chunk 00374 -->\n# Nicholson\n\nProse.\n";
        let out = relevel_body(Edition::Markdown, body, false);
        assert!(out.contains("<!-- chunk 00374 -->"), "the marker travels: {out}");
        assert!(out.contains("## Nicholson"), "the page's own heading stays, shifted: {out}");
    }

    #[test]
    fn the_two_renderings_carry_the_same_words_once_the_marks_are_taken_out() {
        // The claim `00336` measured over the carried pairs, now over the two assembled books — the same
        // chapters, the same order, the same words, written in the two marks.
        //
        // **Each side carries its own marks**, which is the reason the comparison is over the words: one
        // chapter text fed to both editions is not one text, because `= Front matter` is a heading in one
        // rendering and prose in the other. Measured on the first run of this test, before the marks were
        // separated: the canonical book dropped its chapter's title line and the derived book kept it.
        let canonical = [
            chapter_named("Front matter", false, (Some(2), Some(7)), "= Front matter\n\n== INTRODUCTION\n\nBody.\n", Some("00000_Front matter.adoc")),
            chapter_named("Light", false, (Some(300), Some(365)), "= Light\n\n== WAVELENGTH\n\nBody.\n", Some("00030_Light.adoc")),
        ];
        let derived = [
            chapter_named("Front matter", false, (Some(2), Some(7)), "# Front matter\n\n## INTRODUCTION\n\nBody.\n", Some("00000_Front matter.md")),
            chapter_named("Light", false, (Some(300), Some(365)), "# Light\n\n## WAVELENGTH\n\nBody.\n", Some("00030_Light.md")),
        ];

        let adoc = assemble_book(Edition::AsciiDoc, "Science of Everyday Things", &canonical);
        let markdown = assemble_book(Edition::Markdown, "Science of Everyday Things", &derived);

        assert_eq!(words(&adoc), words(&markdown), "the two renderings carry the same words");
        assert!(adoc.contains("== Front matter") && markdown.contains("## Front matter"), "each in its own mark");
    }

    /// **A contents link arrives at the chapter's own heading and not at a file** (task `00352`, the reader:
    /// *"the hyperlink should actually go directly to the title where the chapter / title begins, like in a
    /// normal book"*). The book is one document, so a target written against `chunks_adoc/`' file names sends the
    /// reader out of the book they are reading.
    #[test]
    fn a_contents_link_resolves_to_the_chapter_inside_the_book() {
        let chapters = [
            chapter_named("Front matter", false, (Some(2), Some(7)), "= Front matter\n\n- xref:00002_Frame of Reference.adoc[Frame of Reference,source-page=3]\n", Some("00000_Front matter.adoc")),
            chapter_named("Frame of Reference", false, (Some(9), Some(18)), "= Frame of Reference\n\nBody.\n", Some("00002_Frame of Reference.adoc")),
        ];

        let book = assemble_book(Edition::AsciiDoc, "Book", &chapters);

        assert!(
            book.contains("- xref:chapter-00002[Frame of Reference,source-page=3]"),
            "the link names the chapter's own anchor: {book}"
        );
        assert!(book.contains("[[chapter-00002]]"), "the chapter carries the anchor it is linked to: {book}");
        assert!(!book.contains("xref:00002_Frame of Reference.adoc"), "no link points out of the book: {book}");
    }

    /// **A link whose target no chapter carries is left as the page printed it** — the same rule the contents leg
    /// is written under, applied at the assembly.
    #[test]
    fn a_link_to_something_outside_the_book_stays_as_it_was() {
        let chapters = [chapter_named("Front matter", false, (Some(2), Some(7)), "= Front matter\n\n- xref:00099_Gas Laws.adoc[Gas Laws,source-page=183]\n", Some("00000_Front matter.adoc"))];

        let book = assemble_book(Edition::AsciiDoc, "Book", &chapters);

        assert!(book.contains("- xref:00099_Gas Laws.adoc[Gas Laws,source-page=183]"), "{book}");
    }

    /// **A chapter the pipeline named carries no heading of its own, in either rendering** (the reader, 2026-12-20:
    /// *"The word front matter should not be included inside the file"*). The body's marks are untouched and the
    /// chapter's page range and anchor still stand, so nothing is lost from the edition — only the label.
    #[test]
    fn a_generated_name_prints_in_neither_rendering_and_the_body_keeps_its_marks() {
        let chapters = [chapter("Invented Topic", true, (Some(3), Some(4)), "Topic text.\n")];
        let canonical = assemble_book(Edition::AsciiDoc, "Book", &chapters);
        let derived = assemble_book(Edition::Markdown, "Book", &chapters);

        assert!(!canonical.contains("Invented Topic"), "no label in the canonical edition: {canonical}");
        assert!(!derived.contains("Invented Topic"), "no label in the derived edition: {derived}");
        assert!(canonical.contains("Topic text.") && derived.contains("Topic text."), "the text stands: {canonical}");
        assert!(canonical.contains("// pages 3-4") && derived.contains("<!-- pages 3-4 -->"), "the range stands: {canonical}");
    }
}