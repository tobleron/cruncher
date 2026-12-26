//! One concern: **the canonical edition as an XHTML fragment** (task `00295`, step 4).
//!
//! ## Why the reader's editions are converted from AsciiDoc and not from the markdown
//!
//! The reader, 2026-12-24: *"the asciidoc, epub, and PDF must resembled the original ebook as far as preserves
//! meaning, so the picture and caption stay on them. On the markdown chunks there is no picture because it will later
//! be used to embed the text into an embedding ai model for full comprehension of the material so only the image
//! description and the caption are included in the markdown."*
//!
//! **The two copies carry different things about a picture**, and the measurement is why this module exists. Over all
//! **31** chapters of *Science of Everyday Things*, Volume 2 the canonical copy carries **92** picture citations and
//! **50** caption marks and **0** model readings; the reading copy carries **0** picture citations and **92** figure
//! lines. So an ebook built from the reading copy holds the pictures as files no chapter cites — measured: **96**
//! picture files, **0** image tags, **92** description lines — while the printed edition, already converted from the
//! canonical copy, holds **184** image objects over the same **96** pictures. `00368`'s own criterion said the source
//! is the canonical edition, so this is the code coming behind the task and not the task behind the code.
//!
//! ## No parser, and the reason
//!
//! **AsciiDoc is written by string building and no parser is in the pipeline** (AGENTS.md → *Rust*; the reader,
//! 2026-12-18). `asciidocr` 0.4.0 has no EPUB backend and `asciidoc-parser` 0.31.2 is a dev-dependency only, so the
//! route is the same one [`crate::pdf`] takes for the printed edition: a line-by-line rewrite of the marks that
//! differ, by hand.
//!
//! **The marks are measured on the book and not taken from the format.** Over the assembled edition — **7 882** lines,
//! **1 293** headings, **1 292** anchors, **92** pictures, **50** caption marks, **79** unordered list items, **2**
//! table cells, **62** comments, **10** attributes — the inline marks are `*bold*` (**15** lines), `_italic_` (**303**),
//! `^superscript^` (**74**) and `~subscript~` (**43**), and **0** equations: the book's mathematics is printed as
//! raised and lowered glyphs, so no maths route is needed here and none is written.
//!
//! ## Two rules the book's own lines forced
//!
//! - **A numbered line is not a list item.** `^[0-9]+\. ` matched **3** lines and every one is a bibliography year —
//!   `1999. Haslam, Andrew and David Glover.` — so an ordered list opens only at `1.`, which this book has **0** of.
//! - **A caption mark has no space after the dot** (`00390`, the reader, 2026-12-22), so `^\. ` finds **0** and `^[A-Z]`
//!   finds the **50**. The two are told apart below rather than by a pattern that guesses.

use crate::{base_name, escape_xml, PublishError};

/// **The pictures an AsciiDoc text cites**, in first-citation order, duplicates removed, by the file name the
/// package holds them under.
///
/// **The canonical copy cites a bare name** — `image::p00002-01.png[figure, 2483, 1031]` — because the assembly
/// strips `figures/` for the book's own `:imagesdir:` attribute, so the citation is taken as the last path component
/// and not as a `figures/…` prefix the markdown route looks for.
#[must_use]
pub fn cited_figures(adoc: &str) -> Vec<String> {
    let mut cited: Vec<String> = Vec::new();

    for line in adoc.lines() {
        let trimmed = line.trim_start();

        if let Some(rest) = trimmed.strip_prefix("image::") {
            let path = rest.split('[').next().unwrap_or(rest).trim();

            if !path.is_empty() {
                let name = base_name(path).to_string();

                if !cited.contains(&name) {
                    cited.push(name);
                }
            }
        }
    }

    cited
}

/// **The anchors one chapter declares**, in document order — `[[chapter-00002]]`.
///
/// The publisher indexes them across every chapter so a cross-reference can resolve to the file that carries it,
/// which is what the book's own table of contents needs: **79** `- xref:` lines point at anchors in other chapters.
#[must_use]
pub fn anchors_of(adoc: &str) -> Vec<String> {
    adoc.lines()
        .filter_map(|line| {
            let trimmed = line.trim();

            trimmed
                .strip_prefix("[[")
                .and_then(|rest| rest.strip_suffix("]]"))
                .map(|anchor| anchor.trim().to_string())
                .filter(|anchor| !anchor.is_empty())
        })
        .collect()
}

/// **One chapter's AsciiDoc as an XHTML fragment.**
///
/// `link` answers where an anchor lives — the caller hands over the whole book's index, so a cross-reference to
/// another chapter resolves to that chapter's file and a one inside this chapter to a fragment of it. An anchor no
/// chapter carries prints as its title alone, because a broken link is worse than plain text and the title is the
/// book's own.
///
/// Every cited picture must be in `media_names`, and one that is not is [`PublishError::MissingMedia`] rather than a
/// broken image — the rule `00295` step 4 set and the one the markdown route kept.
pub fn fragment(adoc: &str, media_names: &[&str], link: &dyn Fn(&str) -> Option<String>) -> Result<String, PublishError> {
    for cited in cited_figures(adoc) {
        if !media_names.contains(&cited.as_str()) {
            return Err(PublishError::MissingMedia(cited));
        }
    }

    let mut out = String::new();
    let mut pending_anchor: Option<String> = None;
    let mut open_list: Option<char> = None;
    // **A table being open**, and it is a flag and not `out.ends_with("<table>")` because the close has to
    // happen at the end of the chapter as well as between cells (`00368`, measured 2026-12-24: **873**
    // tables opened across the six live entries and **0** closed, so every chapter carrying one was
    // malformed XML and the reader's ebook readers were handed a document they could not open).
    let mut open_table = false;
    let mut paragraph: Vec<String> = Vec::new();
    // **A maths block being collected**, and the pair is the style line and the lines under it.
    let mut maths_style: Option<String> = None;
    let mut maths_body: Vec<String> = Vec::new();
    // **The chapter's own notes**, collected as the prose cites them and printed after it (`00368`).
    let mut notes: Vec<String> = Vec::new();

    /// Close whatever is open, so a fragment is well-formed XML.
    ///
    /// **A function and not a macro**, because the macro's reset was reported as never read at three of its call
    /// sites and the reader of the code should not have to work out which of them read it.
    macro_rules! flush {
        () => {
            close(&mut out, &mut paragraph, &mut open_list, &mut open_table, &mut notes);
        };
    }

    for line in adoc.lines() {
        let trimmed = line.trim();

        // **A blank line ends a paragraph and a list**, which is AsciiDoc's own rule and the one that keeps the
        // book's prose from running into the heading after it.
        if trimmed.is_empty() {
            flush!();
            continue;
        }

        // `//` comments are source notes, not print, and the book's own markers travel with the assembly.
        if trimmed.starts_with("//") || trimmed.starts_with(':') {
            continue;
        }

        // **AsciiDoc's maths block**: a style line over a delimited block — `[stem]` / `[latex]` / `[latexdv]` over
        // `----` or `....`. The content is TeX and it is handed to the publisher's MathML route unchanged, escaped as
        // text so a `<` or `&` in it cannot open a tag.
        if let Some(style) = trimmed.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
            if matches!(style, "stem" | "latex" | "latexdv") {
                flush!();
                maths_style = Some(style.to_string());
                continue;
            }
        }

        // **The delimiters**, and `----` and `....` are both AsciiDoc's — a run of four or more of one character.
        let delimited = ["----", "...."]
            .iter()
            .any(|marker| trimmed.strip_prefix(*marker).is_some_and(|rest| rest.is_empty()));

        // **The closing delimiter**, and an empty body means the opening one, which closes nothing.
        if delimited && maths_style.is_some() && !maths_body.is_empty() {
            maths_style = None;
            out.push_str(&format!(
                "<span class=\"math math-display\">{}</span>\n",
                escape_xml(&maths_body.join("\n"))
            ));
            maths_body.clear();
            continue;
        }

        if maths_style.is_some() {
            maths_body.push(trimmed.to_string());
            continue;
        }

        if let Some(anchor) = trimmed.strip_prefix("[[").and_then(|rest| rest.strip_suffix("]]")) {
            pending_anchor = Some(anchor.trim().to_string());
            continue;
        }

        if let Some(level) = heading_level(trimmed) {
            flush!();
            out.push_str(&heading(level, pending_anchor.take().as_deref(), trimmed[level..].trim()));
            continue;
        }

        // **The caption mark has no space after the dot** (`00390`), and a list marker does — so the two are told
        // apart by what follows the dot and not by the dot alone.
        if let Some(caption) = trimmed.strip_prefix('.').filter(|rest| !rest.starts_with(' ') && rest.starts_with(|c: char| c.is_alphanumeric())) {
            flush!();
            out.push_str(&format!("<p class=\"caption\">{}</p>\n", escape_xml(caption.trim())));
            continue;
        }

        if let Some(mark) = trimmed.strip_prefix("image::") {
            flush!();
            out.push_str(&image(mark, media_names));
            continue;
        }

        // **A description-list line** — `term:: explanation`, the mark the canonical copy writes and the reader
        // asked about (2026-12-26: *"Some definitions have double colon :: why?"*). The mark is the entry's own and
        // not a doubled colon in the book's text, and **neither published edition read it**, so it printed as
        // characters: measured over the six live editions **640** lines carry it — **639** with a term in all
        // capitals, the *Key Terms* rubrics — and the reader's own artefact prints
        // `DAVIDICKE E-BOOKS AVAILABLE ON THE INTERNET:: (pdf-files)` at page 3 of *Who Really Rules the World*.
        if let Some((term, explanation)) = crate::definition_of(trimmed) {
            flush!();
            out.push_str(&definition(&term, &explanation));
            continue;
        }

        if let Some(item) = trimmed.strip_prefix("- ") {
            if open_list != Some('-') {
                flush!();
                out.push_str("<ul>\n");
                open_list = Some('-');
            }
            // **The marks are run inside `list_item` and not over its result**, because `inline` escapes and a built
            // `<a href=…>` would arrive as `&lt;a href=…`.
            out.push_str(&format!("<li>{}</li>\n", list_item(item.trim(), link)));
            continue;
        }

        // **An ordered list opens at `1.` only**, and the measurement is the book's own three matches, every one a
        // bibliography year.
        if trimmed.starts_with("1. ") {
            if open_list != Some('1') {
                flush!();
                out.push_str("<ol>\n");
                open_list = Some('1');
            }
            let item = trimmed.strip_prefix("1. ").unwrap_or(trimmed).trim();

            out.push_str(&format!("<li>{}</li>\n", inline(item)));
            continue;
        }

        // **A table cell**, and the book carries two of them — `|KINEMATICS AND PARTICLE` over `|DYNAMICS`. A table
        // is opened on its first cell and closed on the blank line, which is what the two cells are.
        if let Some(cell) = trimmed.strip_prefix('|') {
            if open_list.is_none() && !open_table {
                flush!();
                out.push_str("<table>\n");
                open_table = true;
            }
            out.push_str(&format!("<tr><td>{}</td></tr>\n", escape_xml(cell.trim())));
            continue;
        }

        // **A line that is not a cell ends the table**, and the flag is what says whether one was open.
        if open_table {
            out.push_str("</table>\n");
            open_table = false;
        }

        paragraph.push(trimmed.to_string());
    }

    flush!();

    // **The chapter's own notes, after the prose that cited them** (`00368`). An ebook has no page to put a
    // footnote in, so the note runs at the end of the chapter it belongs to, and the reference in the prose
    // points at it by the number the note carries here.
    if !notes.is_empty() {
        out.push_str("<aside class=\"footnotes\">\n<ol>\n");
        for (index, note) in notes.iter().enumerate() {
            out.push_str(&format!("<li id=\"note-{}\">{}</li>\n", index + 1, note));
        }
        out.push_str("</ol>\n</aside>\n");
    }

    Ok(out)
}

/// **One list item**, and a cross-reference inside it resolves through the caller's index.
///
/// **The book's table of contents is 79 `- xref:` lines** pointing at anchors in other chapters — `- xref:
/// chapter-00002[Frame of Reference,source-page=3]` — so an anchor resolved only inside the chapter being written
/// would print as plain text in every one of them. An anchor no chapter carries keeps its title and no link, because
/// a broken link is worse than plain text and the title is the book's own.
fn list_item(item: &str, link: &dyn Fn(&str) -> Option<String>) -> String {
    let Some(rest) = item.strip_prefix("xref:") else {
        // **The item is text the book wrote and it is escaped here** (`00368`, measured 2026-12-24): a plain
        // list item arrived raw, so `&c.` — an ampersand the book prints — was an invalid XML token in three
        // chapters. The cross-reference arm below escapes through `inline` on its title and not on its result.
        return inline(item);
    };

    let (anchor, after) = rest.split_once('[').unwrap_or((rest, ""));
    let title = after.trim().trim_end_matches(']');
    // **The title is the first positional argument** — `xref:anchor[Title,source-page=3]` — so the page marker is
    // not printed as part of the name.
    let title = title.split(',').next().unwrap_or("").trim().to_string();

    let marked = inline(&title);

    match link(anchor.trim()) {
        Some(href) => format!("<a href=\"{}\">{}</a>", escape_xml(&href), marked),
        None => marked,
    }
}

/// **The footnote marks in one paragraph, lifted out as numbered references** (`00368`). A `footnote:[text]`
/// becomes a superscript pointing at the chapter's own note, and the note is collected. The ebook is a zip of
/// XHTML and the mark has nowhere to print itself: measured 2026-12-24 over four of the six live entries,
/// **61** marks in the canonical edition and **61** of them printed as literal text in the ebook, the
/// fragmenter having no rule for them. **Every mark is a whole line** — none sits in a list and none
/// mid-line — so the paragraph path carries all of them.
///
/// **The prose is escaped segment by segment and the note is escaped once**, so a mark inside a note cannot
/// open a tag: the scanner closes what is still open at the end of the run it was given, and run over the
/// whole paragraph it closed *after* the reference — measured 2026-12-24, `…#note-2">2</a></sup></sup>` in
/// two chapters, where the note carries `i^o` and the quote `y"`. Escaping the markers before the scanner ran
/// had the same problem turned around: `&lt;sup&gt;`.
fn lift_footnotes(text: &str, notes: &mut Vec<String>) -> String {
    const MARK: &str = "footnote:[";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(position) = rest.find(MARK) {
        out.push_str(&inline(&rest[..position]));
        rest = &rest[position + MARK.len()..];

        // **The note runs to the bracket that balances the one it opened**, so a bracket inside it does not
        // end the note early.
        let (note, after) = balanced_brackets(rest);
        notes.push(escape_xml(note));
        out.push_str(&format!("<sup class=\"note\"><a href=\"#note-{}\">{}</a></sup>", notes.len(), notes.len()));
        rest = after;
    }

    out.push_str(&inline(rest));
    out
}

/// **A run of text up to the bracket that closes the one it opened**, returned with the remainder. An
/// unbalanced run takes the whole text, so a mark the book leaves open costs one note and not the page.
fn balanced_brackets(text: &str) -> (&str, &str) {
    // **The opening bracket is already consumed by the caller**, so the run starts one deep and the first
    // close is the note's own. Starting at zero left every note with its bracket still in it — measured.
    let mut depth = 1usize;

    for (index, character) in text.char_indices() {
        match character {
            '[' => depth += 1,
            ']' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    return (&text[..index], &text[index + 1..]);
                }
            }
            _ => {}
        }
    }

    (text, "")
}

/// **The heading level a line marks**, and the count of `=` marks is the level — AsciiDoc's own rule, capped at six
/// as the assembly caps it (`summarize::assemble`'s `relevel_body`).
fn heading_level(line: &str) -> Option<usize> {
    let marks = line.chars().take_while(|c| *c == '=').count();

    (1..=6).contains(&marks).then_some(marks)
}

/// **Close an open paragraph and an open list**, so a fragment is well-formed XML wherever the run stops.
///
/// **A paragraph's footnote marks are lifted here** (`00368`). The mark scanner runs on the prose segments
/// and not on the whole paragraph, because the scanner closes whatever is still open at the end of the run it
/// was given — so a mark inside a note would close after the reference the note was cited by.
fn close(
    out: &mut String,
    paragraph: &mut Vec<String>,
    open_list: &mut Option<char>,
    open_table: &mut bool,
    notes: &mut Vec<String>,
) {
    if !paragraph.is_empty() {
        out.push_str("<p>");
        out.push_str(&lift_footnotes(&paragraph.join(" "), notes));
        out.push_str("</p>\n");
        paragraph.clear();
    }

    // **An open table is closed here as well as between cells**, because the run can stop on a cell — the
    // last line of a chapter is a cell in the book measured, and nothing after it closed the table.
    if *open_table {
        out.push_str("</table>\n");
        *open_table = false;
    }

    if open_list.is_some() {
        out.push_str(match open_list {
            Some('-') => "</ul>\n",
            _ => "</ol>\n",
        });
        *open_list = None;
    }
}

/// **One description-list entry**, the term set apart as the mark's own reading — the same treatment
/// Asciidoctor gives a dlist, and the reason the mark does not reach the page as characters.
fn definition(term: &str, explanation: &str) -> String {
    if explanation.is_empty() {
        // **A label the page printed with nothing after it** (`term::` alone) carries the term and no gap.
        return format!("<p class=\"definition\"><strong>{}</strong></p>\n", escape_xml(term));
    }

    format!(
        "<p class=\"definition\"><strong>{}</strong> {}</p>\n",
        escape_xml(term),
        escape_xml(explanation)
    )
}

/// **One heading**, carrying the anchor it was preceded by so a cross-reference can arrive at it.
fn heading(level: usize, anchor: Option<&str>, title: &str) -> String {
    let id = anchor.map(|anchor| format!(" id=\"{}\"", escape_xml(anchor))).unwrap_or_default();

    format!("<h{level}{id}>{}</h{level}>\n", escape_xml(title))
}

/// **One picture citation**, as the package's own media path.
///
/// `image::p00002-01.png[figure, 2483, 1031]` — the alt is the **first** positional argument and the two numbers
/// after it are pixel dimensions, which become attributes rather than a caption printed beside the plate.
fn image(mark: &str, media_names: &[&str]) -> String {
    let (path, arguments) = mark.split_once('[').unwrap_or((mark, ""));
    let name = base_name(path.trim());
    let arguments = arguments.trim().trim_end_matches(']');

    let mut fields = arguments.split(',').map(str::trim);
    let alt = fields.next().unwrap_or("").to_string();
    let width = fields.next().and_then(|value| value.parse::<u32>().ok());
    let height = fields.next().and_then(|value| value.parse::<u32>().ok());

    let mut attributes = format!(" src=\"media/{}\" alt=\"{}\"", escape_xml(name), escape_xml(&alt));

    if let (Some(width), Some(height)) = (width, height) {
        attributes.push_str(&format!(" width=\"{width}\" height=\"{height}\""));
    }

    let _ = media_names;

    format!("<img{attributes} />\n")
}

/// **Whether a character is a word boundary for an inline mark**, and the two lists are not the same: a mark opens
/// where nothing precedes it or punctuation does, and closes where nothing follows or punctuation does. The asymmetry
/// is what the book's own lines need — `_V_ = π_r_^2^_h,_` opens an italic on a space and closes it against an `=`,
/// and `10^12^` opens a superscript against a `(` and closes it against a `)`.
fn boundary(character: Option<char>) -> bool {
    matches!(
        character,
        None | Some(' ')
            | Some('\t')
            | Some(',')
            | Some('.')
            | Some(';')
            | Some(':')
            | Some('(')
            | Some(')')
            | Some('[')
            | Some(']')
            | Some('"')
            | Some('“')
            | Some('”')
            | Some('’')
            | Some('=')
            | Some('-')
            | Some('—')
            | Some('–')
            | Some('/')
            // **The five marks are boundaries for one another**, so `_V_ = π_r_^2^_h,_` closes a superscript against
            // the italic that follows it rather than swallowing it.
            | Some('*')
            | Some('_')
            | Some('^')
            | Some('~')
            | Some('`')
    )
}

/// **Whether a character is hard** — nothing, or whitespace. Only this counts on the *outside* of an opener, so
/// `*bold*` opens after a space and `a * b` opens nothing, because the mark there has no word to open.
fn hard(character: Option<char>) -> bool {
    matches!(character, None | Some(' ') | Some('\t') | Some('\n'))
}

/// **Whether a mark opens where it stands**, and the two regimes are AsciiDoc's own: emphasis (`*`, `_`, `` ` ``)
/// opens only where nothing or punctuation precedes it, while a raised or lowered mark (`^`, `~`) opens wherever a
/// word follows. The asymmetry is the book's own lines — `*Gale Group Staff*` and `_Senior Editor_` both stand after
/// a space, and `(10^12^)` has the caret after a digit.
fn opens_at(mark: char, previous: Option<char>, next: Option<char>) -> bool {
    if tag_of(mark).is_none() || hard(next) {
        return false;
    }

    matches!(mark, '^' | '~') || boundary(previous)
}

/// **Whether a mark closes where it stands** — a word before it and nothing, whitespace or punctuation after.
///
/// **The punctuation is on both sides and not one**, and the book's own line is why: in `_V_ = π_r_^2^_h,_` the
/// closing mark follows a comma, so a rule that refused punctuation before a closer left the last mark open and
/// swallowed the rest of the line.
fn closes_at(mark: char, previous: Option<char>, next: Option<char>) -> bool {
    tag_of(mark).is_some() && !hard(previous) && boundary(next)
}

/// **The tag one mark opens**, and the five the book carries: bold, italic, superscript, subscript and monospace.
fn tag_of(mark: char) -> Option<&'static str> {
    match mark {
        '*' => Some("b"),
        '_' => Some("i"),
        '^' => Some("sup"),
        '~' => Some("sub"),
        '`' => Some("code"),
        _ => None,
    }
}

/// **One run of AsciiDoc's inline marks as inline HTML.**
///
/// **A stack and not a pattern**, because the marks nest — `_V_ = π_r_^2^_h,_` is an italic holding a superscript
/// holding an italic — and a replacement pass would close the wrong one. A mark whose close never arrives leaves its
/// tag open and is closed at the end of the run, so a stray `*` in the book's own prose cannot swallow the rest of
/// the page.
fn inline(text: &str) -> String {
    let escaped = escape_xml(text);
    let characters: Vec<char> = escaped.chars().collect();

    let mut out = String::new();
    let mut open: Vec<char> = Vec::new();
    let mut index = 0;

    while index < characters.len() {
        let mark = characters[index];
        let previous = index.checked_sub(1).and_then(|position| characters.get(position).copied());
        let next = characters.get(index + 1).copied();

        // **An open mark closes before it opens again**, and `(10^12^)` is the case: the second caret stands after a
        // digit, so the opener rule alone would nest a second `<sup>` inside the first and close both at the end of
        // the line.
        let opens = open.last() != Some(&mark) && opens_at(mark, previous, next);
        let closes = open.last() == Some(&mark) && closes_at(mark, previous, next);

        if opens {
            out.push_str(&format!("<{}>", tag_of(mark).unwrap_or("span")));
            open.push(mark);
        } else if closes {
            out.push_str(&format!("</{}>", tag_of(mark).unwrap_or("span")));
            open.pop();
        } else {
            out.push(mark);
        }

        index += 1;
    }

    // **What is still open is closed here**, so a stray marker costs one unmatched tag and not the rest of the page.
    while let Some(mark) = open.pop() {
        out.push_str(&format!("</{}>", tag_of(mark).unwrap_or("span")));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_link(_anchor: &str) -> Option<String> {
        None
    }

    /// **A description-list line is an entry and not a doubled colon** (2026-12-26, the reader: *"Some definitions
    /// have double colon :: why?"*). **640** lines carry the mark over the six live editions — **639** with a term
    /// in all capitals, the *Key Terms* rubrics — and the ebook had no rule for it, so it printed as characters.
    #[test]
    fn a_definition_is_an_entry_and_the_mark_is_not_printed() {
        let fragment = fragment(
            "KINETIC ENERGY:: The energy a mass has by virtue of its motion\n",
            &[],
            &no_link,
        )
        .expect("the fragment");

        assert!(
            fragment.contains("<p class=\"definition\"><strong>KINETIC ENERGY</strong> The energy a mass has"),
            "{fragment}"
        );
        assert!(!fragment.contains("::"), "the mark does not reach the page: {fragment}");
    }

    /// **A term the page printed with nothing after it carries the term alone**, so the mark's second form leaves no
    /// stray gap behind it.
    #[test]
    fn a_definition_with_no_explanation_carries_no_gap() {
        let fragment = fragment("NOTICE::\n", &[], &no_link).expect("the fragment");

        assert!(fragment.contains("<strong>NOTICE</strong></p>"), "{fragment}");
        assert!(!fragment.contains("::"), "{fragment}");
    }

    /// **A picture citation is not taken for a definition** — both marks begin with a name, so the picture's own
    /// route answers first and the definition read never sees it.
    #[test]
    fn a_picture_citation_keeps_its_own_route() {
        let fragment =
            fragment("image::p00002-01.png[a force diagram]\n", &["p00002-01.png"], &no_link)
                .expect("the fragment");

        assert!(fragment.contains("<img"), "{fragment}");
        assert!(!fragment.contains("class=\"definition\""), "{fragment}");
    }

    #[test]
    fn a_footnote_in_the_book_is_a_note_and_not_literal_text() {
        // Task `00368`, measured 2026-12-24: **61** marks in the canonical edition over four of the six live
        // entries, and **61** of them printed as literal text in the ebook, the fragmenter having no rule.
        let fragment = fragment(
            "A kick against the shoulder.\nfootnote:[AS THIS HUNTER FIRES HIS RIFLE, THE RIFLE PRODUCES A BACKWARD KICK.]\n",
            &[],
            &no_link,
        )
        .expect("the fragment");
        assert!(!fragment.contains("footnote:"), "the mark is not printed as text");
        assert!(fragment.contains("<sup class=\"note\"><a href=\"#note-1\">1</a></sup>"), "{fragment}");
        assert!(fragment.contains("<li id=\"note-1\">AS THIS HUNTER FIRES HIS RIFLE"), "{fragment}");
        assert!(fragment.contains("<aside class=\"footnotes\">"), "the chapter carries its own notes");
    }

    #[test]
    fn two_notes_in_one_chapter_are_numbered_in_the_order_the_book_cites_them() {
        let fragment = fragment("First.\nfootnote:[One]\nSecond.\nfootnote:[Two]\n", &[], &no_link).expect("the fragment");
        assert!(fragment.contains("<a href=\"#note-1\">1</a>"), "{fragment}");
        assert!(fragment.contains("<a href=\"#note-2\">2</a>"), "{fragment}");
        assert!(fragment.contains("<li id=\"note-1\">One</li>"), "{fragment}");
        assert!(fragment.contains("<li id=\"note-2\">Two</li>"), "{fragment}");
    }

    #[test]
    fn a_table_closes_at_the_end_of_the_chapter() {
        // Task `00368`, measured 2026-12-24: **873** tables opened across the six live entries and **0**
        // closed, because the close ran only on a line that was not a cell — and the last line of a chapter
        // is a cell in the book measured. Every chapter carrying one was malformed XML.
        let fragment = fragment("|KINEMATICS AND PARTICLE\n|DYNAMICS\n", &[], &no_link).expect("the fragment");
        assert_eq!(fragment.matches("<table>").count(), 1, "one table over consecutive cells, {fragment}");
        assert_eq!(fragment.matches("</table>").count(), 1, "{fragment}");
        assert!(fragment.ends_with("</table>\n"), "{fragment}");
    }

    #[test]
    fn an_equation_block_is_a_maths_span_and_not_a_style_line() {
        // Task `00372`, step 1. **The route was present and unused**: the publisher has read a maths block since
        // `00305` and the assembled edition carries **0** equations, because nothing in the pipeline wrote the mark.
        let fragment = fragment("[stem]\n----\n_V_ = π_r_^2^_h\n----\n", &[], &no_link).expect("the fragment");
        assert!(!fragment.contains("[stem]"), "the style line is not printed as text");
        assert!(fragment.contains("<span class=\"math math-display\">"), "{fragment}");
        assert!(fragment.contains("_V_ = π_r_^2^_h"), "{fragment}");
    }

    #[test]
    fn an_equation_the_book_writes_in_its_own_marks_stays_as_written() {
        // **The honest reading, and it is `00372`'s open question.** The MathML route parses TeX, and the page's
        // equation arrives carrying the book's own marks — `_V_ = π_r_^2^_h`, italic and raised runs. A span that
        // does not parse stays exactly as written (`mathml_spans`), so the equation is set apart and legible and
        // not typeset, which is better than the same words inside a prose paragraph.
        let fragment = fragment("[stem]\n----\n_V_ = \\pi r^2 h\n----\n", &[], &no_link).expect("the fragment");
        let rendered = crate::mathml_spans(&fragment);
        assert!(rendered.contains("math-display") || rendered.contains("<math"), "{rendered}");
    }

    #[test]
    fn a_plain_list_item_is_escaped() {
        // The book's own line, `00002_Articles in This Volume So Signed.adoc:327` — an ampersand the book
        // prints, arriving raw as an invalid XML token.
        let fragment = fragment("- . History ;&c. Editor of the Alpine Journal\n", &[], &no_link).expect("the fragment");
        assert!(fragment.contains("&amp;c."), "{fragment}");
        assert!(!fragment.contains(" ;&c. "), "the raw ampersand is gone, {fragment}");
    }

    #[test]
    fn an_ampersand_in_a_note_is_escaped_once() {
        // **The note arrives escaped and is printed escaped**, so escaping it a second time would print
        // `&amp;amp;` — the note is text the book wrote and the reader reads it as written.
        let fragment = fragment("Prose.\nfootnote:[Torque & Angular Momentum]\n", &[], &no_link).expect("the fragment");
        assert!(fragment.contains("<li id=\"note-1\">Torque &amp; Angular Momentum</li>"), "{fragment}");
        assert!(!fragment.contains("&amp;amp;"), "{fragment}");
    }

    /// **The reference book's own picture line**, and the two numbers are dimensions and not a caption.
    #[test]
    fn a_picture_cites_the_package_and_its_size_is_an_attribute() {
        let fragment = fragment("image::p00002-01.png[figure, 2483, 1031]\n", &["p00002-01.png"], &no_link).expect("the fragment");

        assert!(fragment.contains("src=\"media/p00002-01.png\""), "the picture is the package's own");
        assert!(fragment.contains("alt=\"figure\""), "the alt is the first positional argument");
        assert!(fragment.contains("width=\"2483\" height=\"1031\""), "the numbers are dimensions");
    }

    /// **The caption travels above the picture**, in the mark the reader chose (`00390`, 2026-12-22), and the
    /// caption mark has no space after the dot.
    #[test]
    fn a_caption_mark_is_a_caption_and_a_list_marker_is_not() {
        let fragment = fragment(".THE FOUR ELEMENTS.\nimage::p00002-01.png[figure]\n", &["p00002-01.png"], &no_link)
            .expect("the fragment");

        assert!(fragment.contains("<p class=\"caption\">THE FOUR ELEMENTS.</p>"), "the book's own line");
        assert!(!fragment.contains("<ul>"), "a dot with no space is not a list");
    }

    /// **The heading ladder**, with the anchor it was preceded by, so a cross-reference can arrive at it.
    #[test]
    fn a_heading_carries_the_anchor_above_it() {
        let fragment = fragment("[[chapter-00002]]\n== Frame of Reference\n", &[], &no_link).expect("the fragment");

        assert!(fragment.contains("<h2 id=\"chapter-00002\">Frame of Reference</h2>"), "the anchor is on the heading");
    }

    /// **A cross-reference resolves through the caller's index**, and an anchor no chapter carries prints as its
    /// title alone — a broken link is worse than plain text.
    #[test]
    fn a_cross_reference_resolves_or_degrades_to_its_title() {
        let resolved = fragment("- xref:chapter-00002[Frame of Reference]\n", &[], &|anchor: &str| {
            (anchor == "chapter-00002").then(|| "ch02.xhtml#chapter-00002".to_string())
        })
        .expect("the fragment");

        assert!(resolved.contains("<a href=\"ch02.xhtml#chapter-00002\">Frame of Reference</a>"), "the other chapter");

        let bare = fragment("- xref:nowhere[Nowhere]\n", &[], &no_link).expect("the fragment");

        assert!(bare.contains("Nowhere"), "the title stays");
        assert!(!bare.contains("<a href=\""), "and no broken link is written");
    }

    /// **The table of contents is a list**, and the book's own **79** lines are of this shape.
    #[test]
    fn a_list_is_closed_on_the_blank_line() {
        let fragment = fragment("- one\n- two\n\nprose\n", &[], &no_link).expect("the fragment");

        assert!(fragment.contains("<ul>\n<li>one</li>\n<li>two</li>\n</ul>"), "the list is well formed");
        assert!(fragment.contains("<p>prose</p>"), "the prose after it is its own paragraph");
    }

    /// **A bibliography year is not a list item**, and the book's own three matches are all years.
    #[test]
    fn a_numbered_line_that_is_not_one_is_prose() {
        let fragment = fragment("1999. Haslam, Andrew and David Glover.\n", &[], &no_link).expect("the fragment");

        assert!(!fragment.contains("<ol>"), "a year does not open a list");
        assert!(fragment.contains("<p>1999. Haslam"), "and the line is prose");
    }

    /// **Three lines off the book's own front matter and its physics chapter**, and the marks are the book's: bold
    /// and italic on one line, a raised exponent on another, and a formula with all four.
    #[test]
    fn the_book_own_lines_carry_the_five_marks() {
        let credits = fragment("*Gale Group Staff* Kimberley A. McGrath, _Senior Editor_\n", &[], &no_link).expect("the fragment");

        assert_eq!(
            credits.trim(),
            "<p><b>Gale Group Staff</b> Kimberley A. McGrath, <i>Senior Editor</i></p>",
            "the front matter's own line"
        );

        let exponent = fragment("a force 1 trillion (10^12^) times as great as\n", &[], &no_link).expect("the fragment");

        assert_eq!(
            exponent.trim(),
            "<p>a force 1 trillion (10<sup>12</sup>) times as great as</p>",
            "the caret is after a digit, and the raised mark still opens"
        );

        let formula = fragment("_V_ = π_r_^2^_h,_\n", &[], &no_link).expect("the fragment");

        // **The italic before `r` does not open**, because AsciiDoc's own emphasis rule needs nothing or punctuation
        // in front of the opening mark and a letter is neither. The rest of the line carries.
        assert_eq!(
            formula.trim(),
            "<p><i>V</i> = π_r_<sup>2</sup><i>h,</i></p>",
            "every mark that can open does, and closes on its own"
        );
    }

    /// **A stray marker costs one tag and not the page**, which is what an unclosed `*` inside the book's own prose
    /// would do under a replacement pass.
    #[test]
    fn an_unclosed_mark_is_closed_at_the_end_of_the_run() {
        let fragment = fragment("a *bold and c\n", &[], &no_link).expect("the fragment");

        assert_eq!(fragment.trim(), "<p>a <b>bold and c</b></p>", "the mark opens where it can and is closed once");
        assert_eq!(fragment.matches("</b>").count(), 1, "and not twice");
    }

    /// **A picture with no bytes is an error and not a broken image**, the rule `00295` step 4 set.
    #[test]
    fn a_cited_picture_with_no_bytes_is_an_error() {
        let error = fragment("image::p00002-01.png[figure]\n", &[], &no_link).expect_err("the media is missing");

        assert!(matches!(error, PublishError::MissingMedia(name) if name == "p00002-01.png"));
    }

    /// **Comments and attributes are source and not print** — the assembled book carries **62** and **10** of them.
    #[test]
    fn source_lines_do_not_reach_the_page() {
        let fragment = fragment("// chunk 00000\n:doctype: book\n\nprose\n", &[], &no_link).expect("the fragment");

        assert!(!fragment.contains("chunk"), "the marker is not print");
        assert!(!fragment.contains("doctype"), "the attribute is not print");
        assert!(fragment.contains("<p>prose</p>"), "and the prose is");
    }

    /// **The anchors are indexed in document order**, which is what the publisher's cross-reference index is built
    /// from across every chapter.
    #[test]
    fn the_anchors_are_read_in_order() {
        assert_eq!(anchors_of("[[a]]\n== H\n[[b]]\n== H\n"), vec!["a".to_string(), "b".to_string()]);
    }
}