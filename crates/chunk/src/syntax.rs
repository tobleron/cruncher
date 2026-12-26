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
/// `chunks_adoc/*.adoc` is the reader's own view and the markdown the chat, the index and the app read is the
/// derived copy. The pipeline's entry points write this; the derived copy asks for [`Form::Markdown`] itself.
pub const FORM: Form = Form::AsciiDoc;

/// The extension a form's chunk files carry: `.adoc` for the canonical edition, `.md` for the derived copy.
///
/// **The five-digit index and the title convention are unchanged** — the reader confirmed the shape on
/// 2026-12-15 and `ui/src/library.rs` reads the `00078_Title` convention out of the file name — so only the
/// extension moves, and `summarise.rs:170` pairs `chunks_adoc/` against `map.yaml` positionally by the same index.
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

/// One **description-list entry** — `Term:: The definition of the term`, the shape
/// [`crate::headings`]`::is_a_definition` reads off the page (task `00399`).
///
/// **The mark is the book's own standard's and not an invention.** `docs/base_book.adoc` → *A Description List*
/// states `Term:: The definition of the term, on the same line.`, and the book's own apparatus prints the same
/// shape under `.KEY TERMS` — *Momentum:: The product of mass and velocity.*, *Inertia:: The resistance of a body
/// to a change in motion.* — over **61** of the **366** pages carrying a *Key Terms* rubric.
///
/// **No `form`, and that is the point.** Every other mark here differs between AsciiDoc and CommonMark, so it takes
/// a `form` and reads it; this one does not, because a description list is `term::` in both and the reader's ruling
/// is that the two renderings are not compared with each other. Writing one mark for both is what keeps the
/// definition out of the comparison rather than putting it in.
///
/// **The term's internal spaces are folded**, because a two-column key-terms page prints both columns' terms on one
/// line. **22** terms carry an internal run of spaces where the columns meet, the widest **22** of them on page 38 —
/// `CONSERVATION OF ELECTRICAL                      FRICTION` — and a mark carrying the gap would print the column
/// bleed as part of the term.
pub fn definition(term: &str, explanation: &str) -> String {
    let folded = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");

    let term = folded(term);

    match folded(explanation) {
        // **A term with nothing after it is the page's label**, and `term::` alone is the description list's own
        // way of saying the definition is missing rather than inventing one.
        explanation if explanation.is_empty() => format!("{term}::"),
        explanation => format!("{term}:: {explanation}"),
    }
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

/// **The marker a supplied word carries** (task `00403`, the reader, 2026-12-24) — *"an ultra concise word
/// abbreviated to hint to the user that this part might not have been in the original."*
pub const SUPPLIED: &str = "ai";

/// **A word the pipeline supplied rather than read** — the marker between brackets and the word highlighted around it
/// (the reader: *"an asciidoc marker highlight around the generated word and between brackets"*).
///
/// **The marker is the highlighted run's own role**, so one mark carries both halves the reader asked for and no second
/// mark is laid over the word. **CommonMark has no role syntax**, so the derived copy carries the marker as visible
/// text and the word after it: a mark that only a renderer can see is no hint to a reader the pipeline runs without.
///
/// **No leg writes one yet.** This task's own open pairs are the page's reading and not a supplied word, so the mark
/// is built where the marks live and the leg that will call it is named in `00403` rather than invented here.
pub fn supplied(form: Form, text: &str) -> String {
    match form {
        Form::AsciiDoc => format!("[{SUPPLIED} highlight]#{text}#"),
        Form::Markdown => format!("[{SUPPLIED}] {text}"),
    }
}

/// Whether a run carries the supplied-word marker, in the form it was written in.
pub fn is_supplied(form: Form, line: &str) -> bool {
    let trimmed = line.trim_start();

    match form {
        Form::AsciiDoc => trimmed.starts_with(&format!("[{SUPPLIED} ")),
        Form::Markdown => trimmed.starts_with(&format!("[{SUPPLIED}] ")),
    }
}

/// **The word inside a supplied run**, so a leg can count the marks and a reader can take the mark off. `None` where
/// the run is not one, which is the same reading [`is_supplied`] makes and not a second opinion about it.
pub fn supplied_word(form: Form, line: &str) -> Option<&str> {
    let trimmed = line.trim_start();

    match form {
        Form::AsciiDoc => {
            let open = format!("[{SUPPLIED} highlight]#");
            let rest = trimmed.strip_prefix(open.as_str())?;
            let close = rest.find('#')?;

            Some(&rest[..close])
        }
        Form::Markdown => trimmed.strip_prefix(&format!("[{SUPPLIED}] ")),
    }
}

/// A figure, carrying the page's own caption **in the mark AsciiDoc defines for it**.
///
/// **The caption is written in the mark, above the block** (task `00390`, the reader, 2026-12-22), which reverses
/// the position taken on 2026-12-18 (task `00336`): *"the caption of the photograph appears BEFORE the photograph,
/// is that correct? Or it should be after?"* — and it was answered *after*, because a printed page puts the caption
/// under the picture. **The base model is what settled it the other way.** `docs/base_book.adoc:332` — the reader's
/// own statement of what a clean ebook looks like — writes `.A Force Diagram` above
/// `image::p00002-01.png[…]`, and the reader's cycle is judged against that file. Measured: **0** lines matching
/// `^\.[A-Za-z]` exist anywhere under `data/archive/`, so every book reported the element absent, and the mark this
/// function writes is the one the reader's model uses and none of the books carried.
///
/// **No space after the dot**, for two measured reasons. `check::captions`
/// (`crates/editorial/src/check.rs:486-494`) tests `chars().nth(1).is_uppercase()`, so `. Caption` would not match
/// while `.Caption` does; and `check::numbered_points` (`:357-359`) reads `. ` as an ordered list, so the two marks
/// stay distinct rather than collapsing into one.
///
/// **The printed page still puts the caption under the picture**, which is the 2026-12-18 ruling and what
/// `crates/publish` renders, so the reader's page is unchanged and only the canonical edition's mark moved. The
/// cost is named rather than hidden: `crates/editorial/src/order.rs` carries the reader's own rule of 2026-12-19 —
/// *"if a caption of an image in the original ebook comes after the image, and in our asciidoc it comes before the
/// image, that is a mis-representation"* — so the share moves, and it is measured on a book and not assumed.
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
    figure_with_size(form, alt, path, None, caption, description)
}

/// A figure with optional pixel dimensions, written into the AsciiDoc image macro.
pub fn figure_with_size(
    form: Form,
    alt: &str,
    path: &str,
    size: Option<(i32, i32)>,
    caption: Option<&str>,
    description: Option<&str>,
) -> String {
    let caption = caption.map(str::trim).filter(|caption| !caption.is_empty());
    let description = description.map(str::trim).filter(|description| !description.is_empty());
    let size = size.map(|(width, height)| format!(", {width}, {height}")).unwrap_or_default();

    match form {
        // **The canonical copy carries the picture and the author's caption, and the reading does not travel with
        // it** (the reader, 2026-12-24: *"the markdown chunks hold the model's description of the image, and the
        // asciidoc hold just the image and the caption, and epub and PDF also like that"*), which takes the third
        // member out of this branch — `00376` and `00390` put the reading here and the reader has reversed that.
        //
        // **The measurement behind the reversal.** Over all **31** chapters of *Science of Everyday Things*, Volume 2,
        // the canonical copy carried **92** picture citations and **92** caption lines, and **all 92** of those
        // caption lines were the model's own description word for word — `descriptions::line` builds one line, the
        // figure number and the reading, and this branch wrote it into both copies. So the canonical copy had no
        // caption of the book's own wherever the vision pass had reached, and the two copies agreed on nothing but
        // the picture. The caption and the mark stay **adjacent lines**, because a block title in AsciiDoc belongs
        // to the block under it and a blank line would detach it.
        Form::AsciiDoc => match caption {
            Some(caption) => format!(".{caption}\nimage::{}[{alt}{size}]", from_chapter(path)),
            None => format!("image::{}[{alt}{size}]", from_chapter(path)),
        },
        // **The path is the fact the placeholder carries**, so it stays and the picture it named does not.
        // **And it is the same relative path on both sides** (task `00339`, measured): the derived copy wrote
        // `figures/p00002-00.png` from inside `chunks_md/`, which resolves to `chunks_md/figures/p00002-00.png` — **0 of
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
/// that does not exist — every one written `figures/p00002-00.png` from **inside** `chunks_adoc/`, which resolves to
/// `chunks_adoc/figures/p00002-00.png`. The `figures/` directory holds exactly **147** pictures, so every picture
/// exists and only the path was wrong.
///
/// **The path is relative to the file that carries it, and not to the entry**, because a renderer resolves an
/// `image::` target against the document it is reading and the document is the chapter.
///
/// **Both editions carry the same relative path** (task `00339`, measured). The derived copy was written
/// entry-relative on the reading that its picture line is a placeholder and nothing resolves against it — and the
/// measurement is that **0 of 146** of them resolved, every one landing in `chunks_md/figures/`. `chunks_adoc/` and `chunks_md/`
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

/// A displayed equation, as its own block — the page's mathematics set apart from the prose beside it
/// (`00372`, step 1).
///
/// **The mark is AsciiDoc's own, and the publisher already reads it end to end.** AsciiDoc's maths block is a style
/// line over a delimited block, `[stem]`; `crates/publish/src/adoc.rs` takes `[stem]` / `[latex]` / `[latexdv]` over
/// `----` or `....` and writes the content as a maths span, which `crates/publish/src/lib.rs` turns into MathML.
/// **Nothing in the pipeline wrote the mark**, so the assembled edition carries **0** equations: the route was
/// present and unused, and the book's **eight** `display_formula` regions arrived inside a prose paragraph.
///
/// **The derived copy carries the same block**, for the reason [`block`] gives — the delimiters are the same in both
/// forms, so the form decides only whether the block is named, and a reader of the reading copy meets the style line
/// and the equation's own text, which is what the page prints.
pub fn equation(form: Form, text: &str) -> String {
    let _ = form;
    format!("[stem]\n----\n{text}\n----\n")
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

/// Whether a line of the edition is a **description-list entry** — a capitalised term closed by the mark
/// [`definition`] writes, `Term:: The definition of the term` (task `00401`).
///
/// **This reads the written mark and [`headings::is_a_definition`] reads the page**, and the two answer different
/// questions, so both are kept and neither is folded into the other: one asks whether a line of the finished
/// edition is an entry, the other whether a line of the source is a term the page defines. The page prints
/// `CONSERVATION LAWS: A set of …` and the edition carries `CONSERVATION LAWS:: A set of …`, and the page's own
/// pattern does not match the written form — `::` is a colon followed by a colon, and the boundary it requires is
/// neither a space nor the end of the line.
///
/// **The term carries no lowercase word**, which is the same fact [`editorial::suspicion`]'s shape reads from the
/// other side: prose running on before the mark is the defect, and an entry standing at the head of its own line is
/// the standard's form. So a fused line is **not** an entry here — it is the defect, and the leg that refuses it
/// from a join works on the clean form the next page opens with.
pub fn is_a_definition(line: &str) -> bool {
    let trimmed = line.trim_start();

    trimmed.split_once("::").is_some_and(|(term, _)| {
        let term = term.trim_end();

        !term.is_empty()
            && term
                .chars()
                .all(|character| character.is_uppercase() || matches!(character, ' ' | '-' | '\'' | '\u{2019}'))
    })
}

/// Whether a line is a figure citation.
/// **All three shapes, and the third is the derived copy's.** The markdown carries no picture macro — the
/// reader, 2026-12-18 — so a citation there is `Picture (path) — class`, and a reader that knows only the two
/// marks would read it as prose.
pub fn is_figure(line: &str) -> bool {
    line.starts_with("![") || line.starts_with("image::") || line.starts_with("Picture (")
}

/// Whether a line opens with the **block title mark** AsciiDoc writes — `.Caption`, and **no space** after the dot.
///
/// **The space is the difference between two marks**, measured: `check::numbered_points`
/// (`crates/editorial/src/check.rs:357-359`) counts `. ` as an ordered list, and the base model writes
/// `.A Force Diagram` (`docs/base_book.adoc:332`) — so `. Caption` is a list item and `.Caption` is a title.
pub fn is_a_caption(line: &str) -> bool {
    let trimmed = line.trim_start();

    trimmed.starts_with('.') && trimmed.chars().nth(1).is_some_and(|character| !character.is_whitespace())
}

/// Whether a line or a block is **figure furniture** — the picture's own mark, or the caption written above it.
///
/// **The two are one question for every reader that asks it**, because a caption and the mark under it are one
/// AsciiDoc block and a block is what `merge`, `seam` and `captions` are handed. Read apart, a caption-led block
/// satisfies none of the marks and every one of those readers takes it for prose — which would put the page's own
/// sentence join on a caption, the defect `00315` measured on *Science of Everyday Things*.
pub fn is_figure_furniture(line: &str) -> bool {
    is_figure(line) || is_a_caption(line)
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
    /// that does not exist, every one written from inside `chunks_adoc/` against the entry's own `figures/`.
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
    ///
    /// **The canonical side writes the caption in the mark** (task `00390`), above the block and with no space
    /// after the dot, which is what `docs/base_book.adoc:332` carries. **The markdown side is asserted unchanged**,
    /// and that is the proof the derived copy's words did not move when the canonical mark did.
    #[test]
    fn the_caption_is_kept_in_both_forms_and_the_picture_in_one() {
        assert_eq!(
            figure(Form::AsciiDoc, "figure", "figures/p00051-00.png", Some("A CLOTHOID LOOP IN HAINES CITY, FLORIDA."), None),
            ".A CLOTHOID LOOP IN HAINES CITY, FLORIDA.\nimage::../figures/p00051-00.png[figure]"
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

    /// **The reading travels in the derived copy and not in the canonical one** (the reader, 2026-12-24). The same
    /// caption and the same reading, written in both forms: the canonical copy carries the author's caption and the
    /// picture and **drops the reading**, and the derived copy carries the reading and the caption and no picture.
    ///
    /// **The picture count is the one that decides which copy a reader holds**, so the two are asserted together:
    /// **1** `image::` on the canonical side and **0** on the derived side, over the same block.
    #[test]
    fn the_reading_travels_in_one_copy_and_the_picture_in_the_other() {
        let caption = Some("A CLOTHOID LOOP IN HAINES CITY, FLORIDA.");
        let reading = Some("Figure 51.0 — A long exposure of a light source on a rotating wheel.");

        assert_eq!(
            figure(Form::AsciiDoc, "figure", "figures/p00051-00.png", caption, reading),
            ".A CLOTHOID LOOP IN HAINES CITY, FLORIDA.\nimage::../figures/p00051-00.png[figure]",
            "the canonical copy carries the caption and the picture, and not the reading"
        );
        assert_eq!(
            figure(Form::Markdown, "figure", "figures/p00051-00.png", caption, reading),
            "Figure 51.0 — A long exposure of a light source on a rotating wheel.\nA CLOTHOID LOOP IN HAINES CITY, FLORIDA.",
            "the derived copy carries the reading over the author's caption"
        );
        assert_eq!(
            figure(Form::AsciiDoc, "figure", "figures/p00051-00.png", None, reading),
            "image::../figures/p00051-00.png[figure]",
            "a picture the book printed no caption for carries the picture alone"
        );
    }

    /// **The caption mark and the ordered-list mark are two marks** (task `00390`), and a caption-led block is
    /// figure furniture rather than prose — which is the question `merge`, `seam` and `captions` all ask, and the
    /// one a caption above its picture would otherwise answer wrongly.
    #[test]
    fn a_caption_is_figure_furniture_and_an_ordered_list_item_is_not() {
        assert!(is_a_caption(".A Force Diagram"), "the base model's own form");
        assert!(is_a_caption(".Table 2.12"));
        assert!(is_figure_furniture(".A Force Diagram\nimage::p00002-01.png[figure]"), "the caption and the mark are one block");
        assert!(!is_a_caption(". First step"), "a space after the dot is an ordered list, and `check` reads that one");
        assert!(!is_a_caption("the page's own prose"));
        assert!(!is_figure_furniture("the page's own prose"));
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

    /// **An entry written by [`definition`] is read back as an entry** (task `00401`), and the three shapes that are
    /// not are refused: prose running on before the mark, a term carrying no explanation, and ordinary prose.
    #[test]
    fn a_description_entry_is_read_off_the_mark_it_was_written_with() {
        assert!(is_a_definition(&definition("CONSERVATION LAWS", "A set of principles.")));
        assert!(is_a_definition("CHARGE::"), "a term with no definition is still the page's entry");
        assert!(is_a_definition("CONSERVATION OF ELECTRICAL FRICTION:: The friction of …"), "a folded two-column term");

        assert!(!is_a_definition("Not only is “pushing” irrelevant to the operation of CONSERVATION LAWS:: A set of…"), "the fused line is the defect and not an entry");
        assert!(!is_a_definition("Momentum is conserved."), "prose carries no mark");
        assert!(!is_a_definition(":: A set of principles"), "a term with nothing before the mark");
        assert!(!is_a_definition("1::2"), "a ratio is not a term");
    }

    #[test]
    fn an_equation_is_a_styled_block_the_publisher_reads() {
        // **The shape the ebook writer takes**, and it is the shape this writes: a style line, then a delimiter
        // whose line holds nothing else, then the content. `adoc.rs` reads `[stem]` over `----` and closes on the
        // second `----`, so the pair has to be exact or the block lands as a paragraph.
        assert_eq!(equation(Form::AsciiDoc, "_V_ = π_r_^2^_h"), "[stem]\n----\n_V_ = π_r_^2^_h\n----\n");
        assert_eq!(equation(Form::Markdown, "_V_ = π_r_^2^_h"), "[stem]\n----\n_V_ = π_r_^2^_h\n----\n");
    }

    /// **The reader's own shape** (task `00403`, 2026-12-24): the marker between brackets and the word highlighted
    /// around it, in one mark and not two.
    #[test]
    fn a_supplied_word_carries_the_marker_in_the_canonical_form() {
        assert_eq!(supplied(Form::AsciiDoc, "quicker"), "[ai highlight]#quicker#");
        assert_eq!(SUPPLIED, "ai");
    }

    /// **CommonMark has no role syntax**, so the derived copy carries the marker as visible text — a mark only a
    /// renderer can see is no hint to a reader.
    #[test]
    fn the_derived_copy_carries_the_marker_as_text() {
        assert_eq!(supplied(Form::Markdown, "quicker"), "[ai] quicker");
    }

    #[test]
    fn a_supplied_run_is_read_in_both_forms() {
        assert!(is_supplied(Form::AsciiDoc, "[ai highlight]#quicker#"));
        assert!(is_supplied(Form::Markdown, "[ai] quicker"));

        assert_eq!(supplied_word(Form::AsciiDoc, "[ai highlight]#quicker#"), Some("quicker"));
        assert_eq!(supplied_word(Form::Markdown, "[ai] quicker"), Some("quicker"));
    }

    /// **A line with more after the run still reads**, so the count a leg takes is not short by one.
    #[test]
    fn a_supplied_run_inside_a_line_still_reads() {
        assert!(is_supplied(Form::AsciiDoc, "[ai highlight]#quicker# temperature readings"));
        assert_eq!(supplied_word(Form::AsciiDoc, "[ai highlight]#quicker# temperature readings"), Some("quicker"));
    }

    /// **An ordinary run is not a supplied one**, and the reader asks for exactly one of them.
    #[test]
    fn an_ordinary_run_carries_no_marker() {
        assert!(!is_supplied(Form::AsciiDoc, "*quicker*"));
        assert!(!is_supplied(Form::AsciiDoc, "quicker"));
        assert_eq!(supplied_word(Form::AsciiDoc, "quicker"), None);
    }
}
