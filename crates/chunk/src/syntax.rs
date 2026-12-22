//! The marks, in both forms (task `00336`, leg B).
//!
//! One concern: **how a mark is written**, so that no writer and no reader carries a literal prefix of its
//! own. The canonical edition is [AsciiDoc][`Form::AsciiDoc`] and the markdown the chat and the index read is
//! [derived][`Form::Markdown`] from the same blocks, so every mark is written here and every reader asks here —
//! `format!("## {}")` and `starts_with("## ")` stop appearing anywhere else in the tree.
//!
//! **The two forms share more than the plan assumed, and the measurement is why it is written down.** A list
//! item is `- ` in both, emphasis is `*…*` in both, and a heading is a run of `#` or `=` followed by a space, so
//! [`is_item`], [`emphasis`] and [`level_of`] are close to form-free. What genuinely differs is the figure
//! (`![alt](path)` against `image::path[alt]`), the footnote (CommonMark has none, which is `00305`'s whole
//! reason) and the layout blocks, which AsciiDoc has natively and CommonMark does not.
//!
//! **[`FORM`] is the one place the choice is made.** The pipeline writes [`Form::Markdown`] today; leg C moves
//! the canonical edition to [`Form::AsciiDoc`] and derives the markdown, so the swap is this constant and the
//! derived writer's own argument and nothing else.

/// Which syntax a mark is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// The canonical edition: `=`, `==`, `footnote:[…]`, `image::…`, and the layout blocks.
    AsciiDoc,
    /// The derived copy the chat, the index and the app read: CommonMark.
    Markdown,
}

/// **The form the canonical edition is written in** (task `00336`, leg C, the reader's decision 1):
/// `chunks/*.adoc` is the reader's own view and the markdown the chat, the index and the app read is the
/// derived copy. The pipeline's entry points write this; the derived copy asks for [`Form::Markdown`] itself.
pub const FORM: Form = Form::AsciiDoc;

/// The extension a form's chunk files carry: `.adoc` for the canonical edition, `.md` for the derived copy.
///
/// **The five-digit index and the title convention are unchanged** — the reader confirmed the shape on
/// 2026-12-15 and `ui/src/library.rs` reads the `00078_Title` convention out of the file name — so only the
/// extension moves, and `summarise.rs:170` pairs `chunks/` against `map.yaml` positionally by the same index.
pub fn extension_of(form: Form) -> &'static str {
    match form {
        Form::AsciiDoc => "adoc",
        Form::Markdown => "md",
    }
}

/// The heading mark of one form — `=` for the canonical edition, `#` for the derived copy. A reader that takes
/// marks off a line by hand (`display` trims a heading's marks before writing it as a list item) needs the
/// character and not a literal.
pub fn mark_of(form: Form) -> &'static str {
    match form {
        Form::AsciiDoc => "=",
        Form::Markdown => "#",
    }
}

/// A heading at `level`, one mark per level, and the title after a space.
///
/// AsciiDoc counts `=` and CommonMark counts `#`, and both stop at the space, so [`level_of`] reads either.
///
/// **A title that is not a name is written as the text it is** (the reader's review, 2026-12-20: *"only
/// deterministic rules"*), and the test is [`crate::headings::is_a_name`] — the same three tests, read here and not
/// at one route. The reason is measured: putting the test at the block writer alone left **4** of the **14** fake
/// headings standing, because four more routes write a heading and only one of them passes through that writer.
/// The words are kept either way, because the tie-break is accuracy for the reader.
pub fn heading(form: Form, level: usize, title: &str) -> String {
    if !crate::headings::is_a_name(title) {
        return title.to_string();
    }

    let marks = match form {
        Form::AsciiDoc => "=".repeat(level.max(1)),
        Form::Markdown => "#".repeat(level.max(1)),
    };
    format!("{marks} {title}")
}

/// One list item. **`- ` in both forms** — Asciidoctor's unordered list is the same dash, measured against the
/// format's own reference rather than assumed.
pub fn item(form: Form, text: &str) -> String {
    let _ = form;
    format!("- {text}")
}

/// Emphasised text — `*…*` in both forms, Asciidoctor's strong.
pub fn emphasis(form: Form, text: &str) -> String {
    let _ = form;
    format!("*{text}*")
}

/// Emphasised weight — `*…*` in both forms, Asciidoctor's strong. [`emphasis`] is the same mark, and the two
/// names are kept apart because they answer different questions: [`emphasis`] is what the outline's part line
/// is written in, and this is what the page's own characters are set in (task `00336`, leg E).
pub fn bold(form: Form, text: &str) -> String {
    emphasis(form, text)
}

/// A slanted run — `_…_` in both forms, Asciidoctor's emphasis. **The mark differs from [`bold`]'s** and both
/// are Asciidoctor's own, so the pair is not a matter of taste.
pub fn italic(form: Form, text: &str) -> String {
    let _ = form;
    format!("_{text}_")
}

/// A run set above the body baseline — `^…^`, Asciidoctor's superscript. This is what the **211** powers of ten,
/// the **48** unit exponents and the **14** subscripts arrive as, measured on the source before the leg.
pub fn superscript(form: Form, text: &str) -> String {
    let _ = form;
    format!("^{text}^")
}

/// A run set below the body baseline — `~…~`, Asciidoctor's subscript.
pub fn subscript(form: Form, text: &str) -> String {
    let _ = form;
    format!("~{text}~")
}

/// A figure, with the page's own caption **under** the picture.
///
/// **The caption is the author's, and it comes after** (task `00336`, the reader, 2026-12-18): *"The original
/// caption must be included as a caption just like in the original for the asciidoc and the markdown
/// representation."* — and on chunk `00050`: *"the caption of the photograph appears BEFORE the photograph, is
/// that correct? Or it should be after?"* It was before, and the reason is the assembly: the caption is the
/// page's own text and the citation is appended as a block after the page's text, so the page's order put the
/// caption first. A printed page puts the caption under the picture, so it moves with it.
///
/// **The alt text is the plate's own class and not the caption**, because the reader's two parts are the
/// author's caption and the description a vision pass adds later (`00335`), and the alt text is neither of
/// them. It stays populated rather than empty, so a figure the book does not label still names itself.
///
/// **The derived copy carries no picture, and the reason is the reader** (task `00336`, 2026-12-18): *"The
/// markdown files intended for LLM consumption will not have images, so instead of the image placeholders for
/// it, put a placeholder for the image description that will be generated from the LLM to describe what is in
/// the photo in addition to the original caption by the original book author."*
///
/// So the markdown keeps **the author's caption** — the reader's own earlier decision, that the caption is
/// carried in both forms — and adds a **named slot** for the description `00335` will fill. The slot says what
/// is missing rather than standing empty, which is `00278`'s rule that an addition is said to be one, and it
/// gives the vision pass one line to write into instead of a block to find.
///
/// The **trailing newline is the caller's**, because `figures::cite` pushes a citation as a block and the block
/// separator belongs to the assembly and not to the mark.
pub fn figure(form: Form, alt: &str, path: &str, caption: Option<&str>, description: Option<&str>) -> String {
    let caption = caption.map(str::trim).filter(|caption| !caption.is_empty());
    let description = description.map(str::trim).filter(|description| !description.is_empty());

    match form {
        // **The printed page puts the caption under the picture**, so the caption comes after it, and the reading of
        // the plate comes after that (task `00376`): the caption is the author's and the description is a third
        // member of the block, not a substitution for either of the first two.
        Form::AsciiDoc => {
            let mut block = match caption {
                Some(caption) => format!("image::{}[{alt}]\n\n{caption}", from_chapter(path)),
                None => format!("image::{}[{alt}]", from_chapter(path)),
            };

            if let Some(description) = description {
                block.push_str("\n\n");
                block.push_str(description);
            }

            block
        }
        // **The path is the fact the placeholder carries**, so it stays and the picture it named does not.
        // **And it is the same relative path on both sides** (task `00339`, measured): the derived copy wrote
        // `figures/p00002-00.png` from inside `llm/`, which resolves to `llm/figures/p00002-00.png` — **0 of
        // 146** resolving. Both directories sit one level under the entry root and the pictures sit beside them,
        // so one path serves both and the two copies cannot disagree about where a picture lives.
        //
        // **And a reading replaces the placeholder** (task `00376`, the reader: *"the picture figure number + the
        // description generated for that picture in ultra concise output … as if it is like metadata"*). Where a
        // description exists the two lines become one and the file name becomes a number, because a path is not a
        // number and a model does not open it; the author's caption still travels under it. Where none exists the
        // slot stays exactly as it was, so a figure the vision pass has not reached reads as it did before.
        Form::Markdown => match (caption, description) {
            (Some(caption), Some(description)) => format!("{description}\n{caption}"),
            (None, Some(description)) => description.to_string(),
            (Some(caption), None) => format!("Picture ({}) — {alt}: {caption}\nDescription: [pending]", from_chapter(path)),
            (None, None) => format!("Picture ({}) — {alt}\nDescription: [pending]", from_chapter(path)),
        },
    }
}

/// **A figure redrawn as vector graphics, with the page it came from beside it** (task `00289`, step 3).
///
/// The reader, 2026-12-16: *"re-generate some stuff with vector web graphics and embed it inside the markdown to
/// re-generate the PDF content perfectly."* So the mark **is a picture reference** and a renderer picks it up: the
/// same `![]()` / `image::` pair [`figure`] writes, against the `.svg` the redraw wrote beside the `.png`.
///
/// **The page is printed beside it**, which is step 3's *"beside the page range it came from"* — the citation the
/// book printed carries no page, and `00325`'s finding is that the chunk carries no `*Source:*` line either, so
/// the page a reader can trace the figure to has to be written where the figure is.
///
/// **It is an addition and it says so** (`00278`'s rule, the one `figure`'s `Description: [pending]` slot already
/// follows): the book printed a photograph of the figure, and what sits under it is the pipeline's own drawing.
/// The picture's citation stays above it in both copies, so the two editions still agree about what the book says
/// — the vector is a second rendering of the same block and not a replacement of it.
pub fn vector(form: Form, alt: &str, path: &str, page: u32) -> String {
    match form {
        // **The caption comes after the picture** — the same rule `figure` carries, measured on `00050`.
        Form::AsciiDoc => format!("image::{path}[{alt}]\n\n*Vector redraw of the figure on page {page}*"),
        Form::Markdown => format!("![{alt}]({path}) — *vector redraw of the figure on page {page}*"),
    }
}

/// **The path a chapter file uses to name a picture** (task `00339`, the reader, 2026-12-18: *"Referenced images
/// are not showing, so this means they are referencing wrong."*).
///
/// They are, and the measurement is the whole entry: **147** picture references and **147** resolving to a file
/// that does not exist — every one written `figures/p00002-00.png` from **inside** `chunks/`, which resolves to
/// `chunks/figures/p00002-00.png`. The `figures/` directory holds exactly **147** pictures, so every picture
/// exists and only the path was wrong.
///
/// **The path is relative to the file that carries it, and not to the entry**, because a renderer resolves an
/// `image::` target against the document it is reading and the document is the chapter.
///
/// **Both editions carry the same relative path** (task `00339`, measured). The derived copy was written
/// entry-relative on the reading that its picture line is a placeholder and nothing resolves against it — and the
/// measurement is that **0 of 146** of them resolved, every one landing in `llm/figures/`. `chunks/` and `llm/`
/// sit one level under the entry root with `figures/` beside both, so one path serves both copies and the two
/// cannot disagree about where a picture lives.
///
/// A path already relative is left alone, so the rule does not double a caller that passes one.
#[must_use]
pub fn from_chapter(path: &str) -> String {
    if path.starts_with("../") {
        return path.to_string();
    }

    format!("../{path}")
}

/// One contents entry: **the page's own title and its page, with the leader dropped** (task `00336`, the
/// reader, 2026-12-18 — *"Write the contents natively and drop the leaders."*).
///
/// **The dots are the page's typography and not its content.** A run of dots is a column the renderer draws and
/// the page prints by hand, so the entry is written as one item of the list the format already has and the
/// leader is left out. **The page number is the fact the entry carries and stays** — dropping it would cost the
/// reader the only thing the entry is for.
///
/// **`:toc:` is the book's and not the chunk's**, and the reason is where the attribute reads: it generates a
/// table of contents out of the document's own headings, and a contents page carries none of them. The
/// publisher (`00305`) declares it at the book, and the chunk carries the entries.
///
/// **The two forms are the same string**, because both have an unordered list and neither has a description
/// list in the profile the derived copy is written in — so the page is carried after an em dash rather than in
/// an AsciiDoc-only mark, and the two copies cannot disagree about what the page lists.
pub fn contents_entry(form: Form, title: &str, page: &str) -> String {
    let _ = form;
    format!("- {} — {}", title.trim(), page.trim())
}

/// A footnote, marked where the note is cited.
///
/// **CommonMark has none**, which is `00305`'s whole reason for the migration, so the markdown form keeps the
/// plain line the pipeline writes today — `Footnote (p. 12): …` — and the AsciiDoc form is native. Leg E lands
/// the inline marker's placement; this is the shape, and it stops being a literal at the writer.
pub fn footnote(form: Form, page: u32, note: &str) -> String {
    match form {
        Form::AsciiDoc => format!("footnote:[{note}]"),
        Form::Markdown => format!("Footnote (p. {page}): {note}"),
    }
}

/// A table, rows of cells. AsciiDoc's `|===` is native; CommonMark has no table syntax in the strict profile,
/// so the derived copy writes the rows as pipe-delimited lines, which is what `00335`'s readings arrive as.
pub fn table(form: Form, rows: &[Vec<String>]) -> String {
    match form {
        Form::AsciiDoc => {
            let mut body = String::from("|===\n");
            for row in rows {
                body.push_str(&row.join(" | "));
                body.push('\n');
            }
            body.push_str("|===\n");
            body
        }
        Form::Markdown => {
            let mut body = String::new();
            for (index, row) in rows.iter().enumerate() {
                body.push_str(&row.join(" | "));
                body.push('\n');
                if index == 0 {
                    let width = row.len();
                    body.push_str(&vec!["---"; width].join("-|-"));
                    body.push('\n');
                }
            }
            body
        }
    }
}

/// A quote — an attributed passage set apart. AsciiDoc's `____`; the derived copy is the same lines.
pub fn quote(form: Form, text: &str) -> String {
    block(form, "____", text)
}

/// A sidebar — material beside the prose rather than inside it.
pub fn sidebar(form: Form, text: &str) -> String {
    block(form, "****", text)
}

/// A literal block — text whose spacing is part of it.
pub fn literal(form: Form, text: &str) -> String {
    block(form, "----", text)
}

/// A thematic break. AsciiDoc's horizontal rule is `'''`; CommonMark's is `---`.
pub fn thematic_break(form: Form) -> String {
    match form {
        Form::AsciiDoc => "'''".to_string(),
        Form::Markdown => "---".to_string(),
    }
}

/// One delimited block, in either form. The delimiters are the same in both, so the form decides only whether
/// the block is *named* — and a name is what a reader of the derived copy would have to invent.
fn block(form: Form, delimiter: &str, text: &str) -> String {
    let _ = form;
    format!("{delimiter}\n{text}\n{delimiter}\n")
}

// ---------------------------------------------------------------- the readers

/// How many heading marks a line opens with, **strictly**: the marks, then a space. `None` for a line that is
/// not a heading.
///
/// The strictness is what the readers already do by hand — `starts_with("## ") && !starts_with("### ")` — and it
/// is what keeps a level-2 test from reading a level-3 line.
pub fn level_of(line: &str) -> Option<usize> {
    let marks: Vec<char> = line.chars().take_while(|c| *c == '#' || *c == '=').collect();
    if marks.is_empty() {
        return None;
    }
    match line.chars().nth(marks.len()) {
        Some(' ') => Some(marks.len()),
        // A line of nothing but marks is a heading with no title, and it still reads as one.
        None => Some(marks.len()),
        _ => None,
    }
}

/// Whether a line opens with a heading mark at all, **loosely** — the reading `seam` and the paragraph finder
/// take, where a `#` anywhere at the front means the line is not prose.
pub fn is_heading(line: &str) -> bool {
    line.starts_with('#') || line.starts_with('=')
}

/// Whether a line is a heading at exactly `level`.
pub fn is_level(line: &str, level: usize) -> bool {
    level_of(line.trim()) == Some(level)
}

/// A heading's title, the marks taken off. Form-free, because both forms put a space between.
pub fn heading_title(line: &str) -> Option<&str> {
    level_of(line.trim()).map(|_| line.trim().split_once(' ').map_or("", |(_, rest)| rest).trim())
}

/// Whether a line carries **this form's** heading mark, and nothing else does.
///
/// **The distinction the leg-C measurement forced.** [`is_heading`] takes either mark and is what a reader with
/// no form of its own asks; these passes run over content they wrote, so they ask for the mark they wrote. The
/// cost is measured, not assumed: over the **363** chunks exactly **one** line opens with `=` and it is an
/// equation — `= (100 lb/1.36) = 73.53 lb…` — which AsciiDoc reads as a level-1 heading and CommonMark does not,
/// and **zero** canonical lines open with `#`. One line in **2 605**, recorded rather than worked around.
pub fn carries_a_mark(line: &str, form: Form) -> bool {
    line.starts_with(mark_of(form))
}

/// A marked line with the marks taken off. [`is_heading`] is the test and this is the read that follows it, so
/// the two are written from one constant and cannot disagree about what a mark is.
pub fn strip_marks(line: &str, form: Form) -> &str {
    line.trim_start_matches(mark_of(form))
}

/// Whether a paragraph opens as a list item.
pub fn is_item(paragraph: &str) -> bool {
    paragraph.trim_start().starts_with("- ")
}

/// Whether a line is a figure citation.
/// **All three shapes, and the third is the derived copy's.** The markdown carries no picture macro — the
/// reader, 2026-12-18 — so a citation there is `Picture (path) — class`, and a reader that knows only the two
/// marks would read it as prose. The caption under a picture is its own block and is not a figure line in
/// either form, which is what keeps `merge`'s last-prose reading off it.
pub fn is_figure(line: &str) -> bool {
    line.starts_with("![") || line.starts_with("image::") || line.starts_with("Picture (")
}

/// Whether a line is emphasis — the `*…*` the outline's part line is written in.
pub fn is_emphasis(line: &str) -> bool {
    line.starts_with('*')
}

/// The first line of `content` carrying exactly `level` heading marks, with the marks taken off.
///
/// **Looser than [`level_of`], and the looseness is the existing behaviour.** `title_shape` reads a leading
/// `#` before checking for a space, so a chunk whose first line is `#Chapter` still has a title; tightening this
/// would change which chunks the pass touches, and the pass is measured on **3 265** captured chunks that come
/// back byte for byte. A line carrying *more* marks is not the level asked for.
pub fn first_heading(form: Form, content: &str, level: usize) -> Option<&str> {
    let mark: char = match form {
        Form::AsciiDoc => '=',
        Form::Markdown => '#',
    };

    content
        .lines()
        .map(str::trim)
        .find(|line| {
            line.starts_with(mark) && line.chars().take_while(|c| *c == mark).count() == level
        })
        .map(|line| line[level..].trim())
}

/// **A file ends on a newline**, and the measurement is that none of them did (task `00339`, round 11).
///
/// Measured over the carried entry: **1 184 of 1 249** derived files and **31 of 31** canonical ones ended without
/// one. The cause is [`crate::sentences::cut`], which trims the text it cuts — so the newline the assembly adds
/// between blocks is stripped on every chunk that passes through it, and the last line runs into the next prompt
/// in a terminal and into an editor's complaint in a file.
///
/// **It belongs here and not at the write site**, for the reason this module's header gives: every writer has to
/// append the same terminator and none of them should carry it literally. Four sites write a chunk file — two in
/// `crates/cli/src/commands/chunk.rs` and two in `crates/cli/src/commands/run.rs` — and a rule held in four places
/// is a rule that drifts on the first one extended.
#[must_use]
pub fn terminated(content: &str) -> String {
    if content.is_empty() || content.ends_with('\n') {
        return content.to_string();
    }

    format!("{content}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_markdown_form_is_the_syntax_the_tree_writes_today() {
        // The byte-identity is the reason leg C's gate can be a count and not a diff.
        assert_eq!(heading(Form::Markdown, 1, "Frame of Reference"), "# Frame of Reference");
        assert_eq!(heading(Form::Markdown, 2, "MOMENTUM"), "## MOMENTUM");
        assert_eq!(heading(Form::Markdown, 3, "deep"), "### deep");
        assert_eq!(item(Form::Markdown, "PRESSURE"), "- PRESSURE");
        assert_eq!(emphasis(Form::Markdown, "General Concepts"), "*General Concepts*");
        assert_eq!(
            figure(Form::Markdown, "a plate", "figures/p00009-00.png", None, None),
            "Picture (../figures/p00009-00.png) — a plate\nDescription: [pending]",
            "the derived copy carries no picture, and the slot says what is missing"
        );
        assert_eq!(footnote(Form::Markdown, 12, "the note"), "Footnote (p. 12): the note");
        assert_eq!(thematic_break(Form::Markdown), "---");
    }

    /// **The picture is named from the file that carries it** (task `00339`, the reader's *"Referenced images
    /// are not showing"*). Measured over the carried entry: **147** references and **147** resolving to a file
    /// that does not exist, every one written from inside `chunks/` against the entry's own `figures/`.
    #[test]
    fn a_picture_is_named_from_the_file_that_carries_it() {
        assert_eq!(from_chapter("figures/p00002-00.png"), "../figures/p00002-00.png");
        assert_eq!(from_chapter("../figures/p00002-00.png"), "../figures/p00002-00.png", "already relative");
    }

    #[test]
    fn the_asciidoc_form_is_the_canonical_edition() {
        assert_eq!(heading(Form::AsciiDoc, 1, "Frame of Reference"), "= Frame of Reference");
        assert_eq!(heading(Form::AsciiDoc, 2, "MOMENTUM"), "== MOMENTUM");
        assert_eq!(
            figure(Form::AsciiDoc, "a plate", "figures/p00009-00.png", None, None),
            "image::../figures/p00009-00.png[a plate]"
        );
        assert_eq!(footnote(Form::AsciiDoc, 12, "the note"), "footnote:[the note]");
        assert_eq!(thematic_break(Form::AsciiDoc), "'''");
    }

    /// **The vector form is a picture reference in both copies and carries the page** (task `00289`, step 3) — the
    /// same pair [`figure`] writes, against the `.svg` the redraw wrote beside the `.png`.
    #[test]
    fn a_redrawn_figure_is_a_picture_reference_that_names_its_page() {
        assert_eq!(
            vector(Form::Markdown, "figure", "../figures/p00011-00.svg", 11),
            "![figure](../figures/p00011-00.svg) — *vector redraw of the figure on page 11*"
        );
        assert_eq!(
            vector(Form::AsciiDoc, "figure", "../figures/p00011-00.svg", 11),
            "image::../figures/p00011-00.svg[figure]\n\n*Vector redraw of the figure on page 11*"
        );

        // **It counts as a figure to the leg that reads one** (`is_figure` at :332), so a later round does not
        // miss the redrawn line.
        assert!(is_figure(&vector(Form::Markdown, "figure", "../figures/p00011-00.svg", 11)));
        assert!(is_figure(&vector(Form::AsciiDoc, "figure", "../figures/p00011-00.svg", 11)));
    }

    #[test]
    fn a_level_is_read_off_either_form_and_not_off_its_neighbour() {
        // The pair every reader carries by hand today: `## ` and not `### `.
        assert_eq!(level_of("## MOMENTUM"), Some(2));
        assert_eq!(level_of("### MOMENTUM"), Some(3));
        assert!(is_level("## MOMENTUM", 2));
        assert!(!is_level("### MOMENTUM", 2), "a level-2 test does not read a level-3 line");
        assert!(is_level("== MOMENTUM", 2), "the canonical form reads the same way");
        assert_eq!(level_of("MOMENTUM"), None);
        assert_eq!(level_of("#MOMENTUM"), None, "a mark with no space after it is not a heading");
    }

    #[test]
    fn a_heading_title_is_read_off_either_form() {
        assert_eq!(heading_title("# Frame of Reference"), Some("Frame of Reference"));
        assert_eq!(heading_title("== Frame of Reference"), Some("Frame of Reference"));
        assert_eq!(heading_title("  ## MOMENTUM  "), Some("MOMENTUM"));
        assert_eq!(heading_title("prose"), None);
    }

    /// **The caption travels in both forms and the picture travels in one** (task `00336`, the reader's chunk
    /// `00050`, then the reader's note the same day that the markdown carries no images). The author's caption
    /// is kept in the derived copy beside the description's slot; what drops out is the picture macro.
    #[test]
    fn the_caption_is_kept_in_both_forms_and_the_picture_in_one() {
        assert_eq!(
            figure(Form::AsciiDoc, "figure", "figures/p00051-00.png", Some("A CLOTHOID LOOP IN HAINES CITY, FLORIDA."), None),
            "image::../figures/p00051-00.png[figure]\n\nA CLOTHOID LOOP IN HAINES CITY, FLORIDA."
        );
        assert_eq!(
            figure(Form::Markdown, "figure", "figures/p00051-00.png", Some("A CLOTHOID LOOP IN HAINES CITY, FLORIDA."), None),
            "Picture (../figures/p00051-00.png) — figure: A CLOTHOID LOOP IN HAINES CITY, FLORIDA.\nDescription: [pending]"
        );
        assert_eq!(
            figure(Form::AsciiDoc, "figure", "figures/p00051-00.png", Some("   "), None),
            "image::../figures/p00051-00.png[figure]",
            "a blank caption is no caption"
        );
        assert_eq!(
            figure(Form::Markdown, "figure", "figures/p00051-00.png", Some("   "), None),
            "Picture (../figures/p00051-00.png) — figure\nDescription: [pending]",
            "and the slot stays in the derived copy either way"
        );
    }

    #[test]
    fn the_readers_agree_with_the_writers() {
        assert!(is_item("- PRESSURE"));
        assert!(is_figure("![a plate](figures/p00009-00.png)"));
        assert!(is_figure("image::figures/p00009-00.png[a plate]"));
        assert!(
            is_figure("Picture (../figures/p00051-00.png) — figure: A CLOTHOID LOOP."),
            "the derived copy's own citation is a figure and not prose"
        );
        assert!(is_emphasis("*General Concepts*"));
        assert!(is_heading("# Frame of Reference"));
        assert!(!is_heading("Frame of Reference"));
    }

    #[test]
    fn a_first_heading_keeps_the_looseness_the_pass_is_measured_on() {
        let content = "# Frame of Reference\n\n## CONCEPT\n\nbody";
        assert_eq!(first_heading(Form::Markdown, content, 1), Some("Frame of Reference"));
        assert_eq!(first_heading(Form::Markdown, content, 2), Some("CONCEPT"));
        assert_eq!(
            first_heading(Form::Markdown, "## CONCEPT\n\nbody", 1),
            None,
            "a level-2 line is not the chunk's title"
        );
        assert_eq!(first_heading(Form::Markdown, "prose only", 1), None);
        assert_eq!(first_heading(Form::AsciiDoc, "= Frame of Reference", 1), Some("Frame of Reference"));
    }

    #[test]
    fn a_mark_is_read_off_the_form_it_was_written_in() {
        assert!(carries_a_mark("== MOMENTUM", Form::AsciiDoc));
        assert!(!carries_a_mark("== MOMENTUM", Form::Markdown), "the same line is not the other form's mark");
        assert!(!carries_a_mark("# MOMENTUM", Form::AsciiDoc));
        assert!(carries_a_mark("# MOMENTUM", Form::Markdown));
        assert_eq!(strip_marks("== MOMENTUM", Form::AsciiDoc), " MOMENTUM");
        assert_eq!(strip_marks("## MOMENTUM", Form::Markdown).trim(), "MOMENTUM");
        assert_eq!(strip_marks("prose", Form::AsciiDoc), "prose");
    }

    /// **The page's own typography, written in both forms** (task `00336`, leg E). The source carries **0**
    /// super/subscript glyphs and nothing but a size and a baseline, so these four are the only way the
    /// **298** raised runs, the **1 806** italic and the **62** bold measured over the 365 pages reach a chunk.
    #[test]
    fn the_page_typography_is_written_in_both_forms() {
        assert_eq!(bold(Form::AsciiDoc, "MOMENTUM"), "*MOMENTUM*");
        assert_eq!(italic(Form::AsciiDoc, "syadvada"), "_syadvada_");
        assert_eq!(superscript(Form::AsciiDoc, "-11"), "^-11^");
        assert_eq!(subscript(Form::AsciiDoc, "1"), "~1~");
        // The two forms agree on all four, which is measured against the format's own reference and not assumed.
        assert_eq!(bold(Form::Markdown, "MOMENTUM"), "*MOMENTUM*");
        assert_eq!(italic(Form::Markdown, "syadvada"), "_syadvada_");
        assert_eq!(superscript(Form::Markdown, "-11"), "^-11^");
        assert_eq!(subscript(Form::Markdown, "1"), "~1~");
    }

    /// **A contents entry carries its page and not its leader** (task `00336`, the reader, 2026-12-18).
    #[test]
    fn a_contents_entry_is_the_page_and_not_the_dots() {
        assert_eq!(contents_entry(Form::AsciiDoc, "Frame of Reference", "3"), "- Frame of Reference — 3");
        assert_eq!(contents_entry(Form::Markdown, "Advisory Board", "vii"), "- Advisory Board — vii");
        assert_eq!(
            contents_entry(Form::AsciiDoc, "  Frame of Reference  ", " 3 "),
            "- Frame of Reference — 3",
            "the page's own spacing is not carried into the entry"
        );
    }

    #[test]
    fn a_table_is_written_in_both_forms() {
        let rows = vec![vec!["Mass".to_string(), "kg".to_string()], vec!["1".to_string(), "2".to_string()]];
        assert_eq!(table(Form::AsciiDoc, &rows), "|===\nMass | kg\n1 | 2\n|===\n");
        assert!(table(Form::Markdown, &rows).contains("---"), "the derived copy carries a header rule");
    }

    /// **A file ends on a newline** (task `00339`, round 11) — measured over the carried entry: **1 184 of 1 249**
    /// derived files and **31 of 31** canonical ones ended without one, because `sentences::cut` trims the text it
    /// cuts.
    #[test]
    fn a_file_is_terminated_and_an_empty_one_is_left_alone() {
        assert_eq!(terminated("Body text."), "Body text.\n");
        assert_eq!(terminated("Body text.\n"), "Body text.\n", "a terminated file is not doubled");
        assert_eq!(terminated(""), "", "an empty chunk carries no line");
    }

    #[test]
    fn a_layout_block_is_delimited_in_both_forms() {
        assert_eq!(quote(Form::Markdown, "the passage"), "____\nthe passage\n____\n");
        assert_eq!(sidebar(Form::AsciiDoc, "aside"), "****\naside\n****\n");
        assert_eq!(literal(Form::AsciiDoc, "a = b"), "----\na = b\n----\n");
    }
}