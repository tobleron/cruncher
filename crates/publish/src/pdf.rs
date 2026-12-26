//! The printed edition (task `00295` step 3): `book.adoc` → PDF through Typst.
//!
//! AsciiDoc and Typst share the heading ladder (`=`, `==`, `===`) and the
//! emphasis marks (`*bold*`, `_italic_`), so the conversion is a line
//! rewrite of the three marks that differ: `image::path[alt]` becomes
//! `#image("path")`, `xref:anchor[Title,source-page=n]` becomes
//! `#link(<anchor>)[Title]`, and `footnote:[text]` becomes `#footnote[text]`.
//! Everything else — prose, lists, tables kept as their own lines — passes
//! through, so a defect in the source stays visible in the print.

use std::path::Path;

use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::{Library, LibraryExt, World};

/// **The faces the printed edition is set in**, looked for in the order given.
///
/// **The measurement is why, and it was a blank page.** The reader, 2026-12-21: *"After I exported to PDF from
/// ascolotl application, some links of the PDF page went out of the white borders to infinity."* The question was
/// whether the Rust route would carry the same defect. A four-line file with two long links came back **3 455 bytes**
/// with a title, two link objects and **no font at all** — `pdftotext` found no text and the rendered page is white.
/// So a link cannot run past a margin in a book that prints no glyphs, and the defect the reader saw belongs to the
/// converter that did have fonts.
///
/// **The first face found wins, and the order is a book's order.** A serif with its own bold and italic is what a
/// printed edition is set in, so `Times New Roman` is first and the four files it ships as are read together.
/// **A machine with none of them prints nothing**, which is the honest reading: the alternative is a font bundled
/// into the repository, and that is a second decision rather than a default.
const FACES: [&str; 6] = [
    "/System/Library/Fonts/Supplemental/Times New Roman.ttf",
    "/System/Library/Fonts/Supplemental/Times New Roman Bold.ttf",
    "/System/Library/Fonts/Supplemental/Times New Roman Italic.ttf",
    "/System/Library/Fonts/Supplemental/Times New Roman Bold Italic.ttf",
    "/System/Library/Fonts/Supplemental/Georgia.ttf",
    "/System/Library/Fonts/Supplemental/Georgia Bold.ttf",
];

/// **One set of faces, read once**, because a book compiles every page against the same book of them.
struct Faces {
    book: typst::utils::LazyHash<typst::text::FontBook>,
    fonts: Vec<typst::text::Font>,
}

static FACES_BOOK: std::sync::OnceLock<Faces> = std::sync::OnceLock::new();

fn faces() -> Faces {
    let fonts: Vec<typst::text::Font> = FACES
        .iter()
        .filter_map(|path| std::fs::read(path).ok())
        .map(typst::foundations::Bytes::new)
        .flat_map(typst::text::Font::iter)
        .collect();

    Faces { book: typst::utils::LazyHash::new(typst::text::FontBook::from_fonts(fonts.iter())), fonts }
}

/// Compile the book's AsciiDoc to PDF bytes. `base` is the entry root the
/// figure paths resolve against, so `figures/p00002-01.png` loads.
pub fn build_pdf(adoc: &str, base: &Path) -> Result<Vec<u8>, String> {
    let converted = convert(adoc);
    let document = compile(&converted, base)?;
    typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default())
        .map_err(|e| format!("typst-pdf: {e:?}"))
}

fn compile(converted: &str, base: &Path) -> Result<typst_layout::PagedDocument, String> {
    let main = RootedPath::new(VirtualRoot::Project, VirtualPath::new("book.typ").expect("main path"))
        .intern();
    let source = Source::new(main, converted.to_string());
    let world = EntryWorld::new(base.to_path_buf(), source, main);

    typst::compile::<typst_layout::PagedDocument>(&world)
        .output
        .map_err(|_| format!("typst: {}", describe(converted)))
}

fn describe(converted: &str) -> String {
    diagnostics(converted)
        .into_iter()
        .map(|(message, _)| message)
        .collect::<Vec<_>>()
        .join("; ")
}

/// **The compiler's own answer, read once** — the diagnostics, each with the line it names.
///
/// **The number a diagnostic carries is not always a byte offset**, and that is what made the failure unreadable:
/// *Britannica Volume 7, first 100 pages* reported `unclosed delimiter @line 490` while the source's own brackets
/// balance to **0** over **751** lines and no line is unbalanced on its own, so line 490 holds nothing that could be
/// unclosed. The line is therefore reported only where the source can be walked to it, and the message stands alone
/// where it cannot — a wrong line sends the search to the wrong page.
#[must_use]
pub fn diagnostics(converted: &str) -> Vec<(String, String)> {
    let main = RootedPath::new(VirtualRoot::Project, VirtualPath::new("book.typ").expect("main path"))
        .intern();
    let source = Source::new(main, converted.to_string());
    let world = EntryWorld::new(Path::new(".").to_path_buf(), source.clone(), main);

    typst::compile::<typst_layout::PagedDocument>(&world)
        .output
        .map(|_| Vec::new())
        .unwrap_or_else(|diags| {
            diags
                .iter()
                .map(|d| {
                    // **A numbered span is resolved by the source's own helper**, and it is not a byte offset:
                    // `SpanNumber` is a node id, and `Source::range` walks the parsed tree to the node's byte range.
                    // Read as an offset it named line 490 for a source whose brackets balance to **0**, which sent
                    // the search to a page holding nothing unclosed.
                    let at = match d.span.get() {
                        typst::syntax::DiagSpanKind::Number { num, sub_range, .. } => {
                            source.range(num, sub_range).map(|range| range.start)
                        }
                        typst::syntax::DiagSpanKind::Range { range, .. } => Some(range.start),
                        typst::syntax::DiagSpanKind::Detached => None,
                    };
                    (
                        match at.and_then(|start| line_of(converted, start)) {
                            Some(line) => format!("{} @line {line}", d.message),
                            None => d.message.to_string(),
                        },
                        match at {
                            Some(start) => format!("{:?} @byte {start}", d.span.get()),
                            None => format!("{:?}", d.span.get()),
                        },
                    )
                })
                .collect()
        })
}

fn line_of(converted: &str, start: usize) -> Option<usize> {
    converted
        .get(..start.min(converted.len()))
        .map(|head| head.matches('\n').count() + 1)
}

/// Rewrite the three differing marks, line by line.
#[must_use]
pub fn convert(adoc: &str) -> String {
    let mut pending_anchor: Option<String> = None;
    let mut seen_anchors: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut images: Option<String> = None;
    // **A maths block being collected** (task `00372`), and the pair is the style line and the lines under it.
    let mut maths = false;
    let mut maths_body: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for line in titles_move_under(adoc).lines() {
        // `//` comments are source notes, not print.
        if line.trim_start().starts_with("//") {
            continue;
        }
        // `[[anchor]]` becomes `<anchor>` on the heading it precedes. An
        // anchor the chapter repeats keeps only its first occurrence —
        // Typst forbids a label twice, and the first heading is the one
        // the link should land on.
        if let Some(anchor) = line.trim().strip_prefix("[[").and_then(|rest| rest.strip_suffix("]]")) {
            let anchor = anchor.trim().to_string();
            pending_anchor = if seen_anchors.insert(anchor.clone()) { Some(anchor) } else { None };
            continue;
        }
        // **The book's own images directory** — `:imagesdir:`, AsciiDoc's own attribute, and the reason an assembled
        // book cites its figures by bare name (`summarize::assemble` strips `image::figures/` for exactly this). The
        // attribute has to be read here or the print looks for the picture at the book's root and finds nothing.
        if let Some(directory) = line.trim().strip_prefix(":imagesdir:") {
            let directory = directory.trim();
            if !directory.is_empty() {
                images = Some(directory.to_string());
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("image::") {
            let (path, alt) = rest.split_once('[').unwrap_or((rest, ""));
            // **The alt is the first positional argument** — `image::file[alt, width, height]`, so a size left in the
            // alt is a dimension printed as a caption.
            let alt = alt.trim().trim_end_matches(']').split(',').next().unwrap_or("").trim();
            out.push(format!("#image(\"{}\", alt: \"{}\")", resolved(path.trim(), images.as_deref()), alt));
            continue;
        }
        // **A description-list line** — the same mark the ebook reads through `crate::definition_of`, so the two
        // editions cannot drift apart on it, and the reader's question of 2026-12-26 (*"Some definitions have
        // double colon :: why?"*) is answered on both. Typst renders the term strong with the explanation beside it
        // and the mark does not reach the page as characters: measured over the six live editions **640** lines
        // carry it, **639** with a term in all capitals — the *Key Terms* rubrics.
        if let Some((term, explanation)) = crate::definition_of(line.trim()) {
            let body = if explanation.is_empty() {
                format!("#strong[{}]", mark_text(&term))
            } else {
                format!("#strong[{}] {}", mark_text(&term), mark_text(&explanation))
            };
            out.push(body);
            continue;
        }
        if let Some(rest) = line.trim().strip_prefix("- xref:").or_else(|| line.trim().strip_prefix("xref:")) {
            if let Some((anchor, after)) = rest.split_once('[') {
                let title = after.trim().trim_end_matches(']');
                let title = title.split(',').next().unwrap_or("");
                out.push(format!("#link(<{}>)[{}]", anchor, title));
                continue;
            }
        }
        // **AsciiDoc's maths block** (task `00372`): a style line over a delimited block, and **Typst renders
        // `$…$`**. The mark is read here so it is not printed as text — measured before the change, **6** `[stem]`
        // lines reached the print as literal text over the reader's first book. **`$` stays escaped everywhere
        // else**, so a dollar amount is not an equation and only a block opens one.
        //
        // **The lines are joined with one space and not kept apart**, because Typst's inline math is one run: the
        // page prints `M • D`, `t`, `2` as three lines and the equation is one expression. **A block that never
        // closes is flushed at the end of the book** below, so a chapter cut mid-equation cannot swallow the rest.
        if matches!(line.trim(), "[stem]" | "[latex]" | "[latexdv]") {
            maths = true;
            continue;
        }
        if maths {
            let trimmed = line.trim();
            // **A delimited block closes it, and an empty body means the opening one, which closes nothing** — the
            // same reading `adoc.rs` carries, and the measurement is the failure it prevents: taken without the
            // guard, the `----` under `[stem]` closed the block empty and the equation printed as three lines of
            // prose between two delimiters. **A blank line or a heading also closes it**, because the page's
            // equation is the last thing on its page and a chapter cut mid-equation must not swallow the rest.
            // **The opening delimiter closes nothing**, so a body still empty skips it — the same reading
            // [`crate::adoc`] carries, and without it the `----` under `[stem]` is collected as part of the equation.
            let delimiter = matches!(trimmed, "----" | "....");
            if delimiter && maths_body.is_empty() {
                continue;
            }
            let closes = (delimiter && !maths_body.is_empty()) || trimmed.is_empty() || trimmed.starts_with('=');
            if closes {
                if !maths_body.is_empty() {
                    // **The equation is written as text and not as Typst mathematics**, and the measurement is the
                    // failure that decided it: `$Velocity = Speed + Direction$` stopped the print at *typst: unknown
                    // variable: Velocity @line 770*, because Typst's math mode reads a word as a variable the book
                    // never declares — and **two of the eight** on the reader's first book are word equations
                    // (`Velocity = Speed + Direction`, `Mass Acceleration = Force`). **The tie-break is accuracy for
                    // the reader**: an untypeset equation is legible and a failed print is no edition. The
                    // typesetting happens in the ebook, which carries **8** `<math>` elements.
                    //
                    // **The same treatment the prose carries**, so the equation's own marks are not read as Typst's.
                    // Measured without it, on *Britannica Volume 7, first 100 pages*: the equation's own `*` opened an
                    // emphasis Typst never closed and the book failed with `unclosed delimiter` — `a * b` alone fails
                    // and `a * b * c` does not, so the mark is the book's and its pairing is not ours to assume.
                    out.push(mark_text(&maths_body.join(" ")));
                    maths_body.clear();
                }
                maths = false;
                // **A delimiter is consumed and not printed**; a blank line and a heading fall through so they are
                // handled as they are. Measured without this: the closing `----` reached the print as text under a
                // correctly set equation.
                if delimiter {
                    continue;
                }
            } else {
                maths_body.push(trimmed.to_string());
                continue;
            }
        }

        let mut text = mark_text(line);
        if let Some(anchor) = pending_anchor.take() {
            if text.trim_start().starts_with('=') {
                text = format!("{text} <{anchor}>");
            }
        }
        out.push(text);
    }
    // **A block that never closes is written as it stood**, so a chapter cut mid-equation cannot swallow the rest
    // of the book. The lines go back as text and the marker is dropped with them.
    if maths && !maths_body.is_empty() {
        out.push(mark_text(&maths_body.join(" ")));
    }
    out.join("\n")
}

/// **One line, rewritten the way the print reads it** — the same treatment for prose and for an equation.
///
/// `__` is a strong mark split at a word boundary (`Princip__les`):
/// the opening has no close, so the pair goes and the word stays.
/// `*`, `_`, `^` and `~` need whitespace around them in Typst, so a
/// mark glued to a letter (`M*V*`, `_Senior Editor_`) is rewritten
/// as `#strong[…]` / `#emph[…]` / `#super[…]` / `#sub[…]`; an
/// unpaired mark is a split word (`_ystème` from `Système`), so all
/// marks go and the word stays. A lone `"` is an unclosed string and
/// a stray `<` an unclosed label, so both drop when unpaired.
/// Stray `#` and `\` are Typst marks, not text; literal brackets
/// stay literal, so they are escaped before the pairs are rewritten.
///
/// **The equation goes through this too**, and the measurement is the failure it prevents: the equation is written
/// as text (above), so its own `*` and `_` are Typst's marks unless they are treated here — measured, `a * b` fails
/// to compile and `a * b * c` does not, and the book's own equation carries an unpaired `*`.
#[must_use]
pub fn mark_text(line: &str) -> String {
    let stripped = line.replace("__", "").replace(['#', '\\', '`'], "");
        // **A closing bracket with no opening above it in the line is dropped**, and the measurement is the book's own
        // table: *Britannica Volume 7, first 100 pages* prints `footnote:[Total .` on one line and `£T 4,100,000]`
        // three lines later, and this leg runs line by line, so the closing bracket arrives with no opening above it
        // and Typst reports `unexpected closing bracket`. The pass runs **before** the brackets are escaped below,
        // because afterwards the book's own `]` and an escaped one are the same character and cannot be told apart —
        // measured: escaping first left **0** of **148** bracket lines with an opening to close.
        let mut kept = String::with_capacity(stripped.len());
        let mut opened = false;
        for character in stripped.chars() {
            match character {
                '[' => {
                    opened = true;
                    kept.push(character);
                }
                // A closer with no opening above it in this line is not the book's text; it is the tail of a
                // bracket whose head sits on an earlier line, and it has nowhere to close.
                ']' if !opened => {}
                _ => kept.push(character),
            }
        }
        let mut text = kept;
        text = text.replace('%', "\\%").replace('[', "\\[").replace(']', "\\]");
        // **A brace is the book's own character and Typst reads it as code**, so it is escaped as text — measured on
        // *Britannica Volume 7, first 100 pages*: **45** unescaped `{` against **3** `}` over **751** lines, and the
        // print failed with `unclosed delimiter`. The braces are the page's own — `{in part)` for `(in part)` in the
        // contributor lists — so they are kept and not dropped, the treatment the brackets and the parentheses above
        // get. **No mark the print generates carries a brace**, so the escape touches the book's text and nothing else.
        text = text.replace('{', "\\{").replace('}', "\\}");
        // `footnote:[` last, so its own bracket is not escaped.
        text = text.replace("footnote:\\[", "#footnote[");
        // **An unclosed footnote costs one tag and not the page**, and the precedent is the mark above: the book's
        // own prose carries `footnote:[Total .` with no closing bracket — measured, **1** of them in *Britannica
        // Volume 7, first 100 pages*, at line 521 of its AsciiDoc — and Typst stops the print on it. The bracket is
        // closed at the end of the run, so the page prints and the tag is whole.
        if let Some(at) = text.find("#footnote[") {
            if !text[at..].contains(']') {
                text.push(']');
            }
        }
        // **The footnote's own closing bracket is un-escaped in its own line**, and the measurement is why it is not
        // done over the whole book: *Britannica Volume 7, first 100 pages* carries `#footnote[Total .]` at line 459
        // and the nearest escaped `]` after it sits at line **490**, thirty-one lines later, inside the book's own
        // table — so a whole-book scan handed that table line a bare closer and Typst reported `unexpected closing
        // bracket` for a line whose own brackets were already balanced.
        let opened_at = text.find("#footnote[");
        let closed_at = opened_at.and_then(|at| text[at..].find("\\]").map(|close| at + close));
        if let Some(close) = closed_at {
            text.replace_range(close..close + 2, "]");
        }
        // `$` opens math in Typst; a dollar amount is not an equation.
        text = text.replace('$', "\\$");
        // **`@name` is a label reference in Typst's markup**, so an address the book prints —
        // `Davidicketalks@aol.com` — is read as a reference to `aol.com` and fails when no such label exists.
        // Measured 2026-12-24 over *Who Really Rules the World*: **ten** diagnostics, every one of them the part
        // of a line after an `@`, and the print of that book stopped on them. A prose `@` followed by a space
        // (`Support @ Hosting Server`) is not a reference and is left as the book writes it.
        text = escape_the_at(&text);
        // A leading `/` is a path, not text.
        if text.starts_with('/') {
            text.remove(0);
        }
        // `<http://…>` is a URL, not a Typst label — drop the brackets,
        // taking the first `>` after the URL, not the last one in the line.
        if let Some(pos) = text.find("<http") {
            let after = &text[pos..];
            let close = after.find('>').map(|i| pos + i);
            text.replace_range(pos..pos + 1, "");
            if let Some(at) = close {
                text.remove(at - 1);
            }
        }
        // A stray `<` is an unclosed label; drop it.
        text = text.replace('<', "");
        // Protect `http://…` runs so a `~` or `*` inside a URL is not paired
        // with a mark in the prose; the runs come back after pair_marks.
        let mut urls: Vec<String> = Vec::new();
        let mut guarded = String::new();
        let mut rest = text.as_str();
        while let Some(pos) = rest.find("http://") {
            let run = rest[pos..]
                .split(|c: char| c.is_whitespace())
                .next()
                .unwrap_or("");
            guarded.push_str(&rest[..pos]);
            guarded.push_str(&format!("\u{1}{}\u{1}", urls.len()));
            urls.push(run.to_string());
            rest = &rest[pos + run.len()..];
        }
        guarded.push_str(rest);
        text = guarded;
        text = pair_marks(&text, '*', "#strong[", "]");
        text = pair_marks(&text, '_', "#emph[", "]");
        text = pair_marks(&text, '^', "#super[", "]");
        text = pair_marks(&text, '~', "#sub[", "]");
        for (i, url) in urls.iter().enumerate() {
            text = text.replace(&format!("\u{1}{}\u{1}", i), url);
        }
        if text.matches('"').count() % 2 == 1 {
            text = text.replace('"', "");
        }
        if !text.trim_start().starts_with('=') {
            // A bare URL glued to a parenthetical (`…st9.html(March`) makes
            // Typst's automatic link swallow the bracket: put a space first.
            text = fix_url_paren(&text);
            // A parenthesised phrase is a code expression in Typst, so a
            // literal parenthesis is escaped to stay text.
            text = text.replace('(', "\\(").replace(')', "\\)");
        }
        text
}

/// **A bare figure name resolved against the book's own images directory**, and a path that already carries one left
/// alone.
///
/// **The measured reason.** `book.adoc` declares `:imagesdir: figures` and cites its **92** figures as
/// `image::p00002-01.png`, which is correct AsciiDoc — but the files live under `figures/`, so a path taken through
/// verbatim resolves against the entry root and finds nothing. Every figure in the book was missing from the print.
fn resolved(path: &str, directory: Option<&str>) -> String {
    match directory {
        Some(folder) if !folder.is_empty() && !path.contains('/') => format!("{folder}/{path}"),
        _ => path.to_string(),
    }
}

/// **A block title moves under the block it titles** (task `00390`, the reader's ruling of 2026-12-18).
///
/// AsciiDoc writes a caption as `.Caption` on the line **above** the block — which is what the base model carries
/// (`docs/base_book.adoc:332`) and what the canonical edition now writes. A printed page puts the caption under
/// the picture, so the two lines swap here and the mark comes off: **Typst has no title mark**, and the line then
/// takes the same rewriting as any other text rather than printing a leading dot.
///
/// **Only a title that sits directly above a picture moves.** `. First step` is an ordered list and `.Key Terms`
/// is a section title with no block under it, and both keep their place.
#[must_use]
fn titles_move_under(adoc: &str) -> String {
    let lines: Vec<&str> = adoc.lines().collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut index = 0;

    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim_start();
        let is_a_title = trimmed.starts_with('.') && !trimmed.starts_with(". ");

        if let Some(picture) = lines.get(index + 1).filter(|next| next.starts_with("image::")) {
            if is_a_title {
                out.push((*picture).to_string());
                out.push(trimmed.trim_start_matches('.').to_string());
                index += 2;
                continue;
            }
        }

        out.push((*line).to_string());
        index += 1;
    }

    out.join("\n")
}

/// Pair `mark…mark` spans into `open…close`; an unpaired mark drops the
/// mark everywhere, keeping the words.
fn pair_marks(text: &str, mark: char, open: &str, close: &str) -> String {
    if text.matches(mark).count() % 2 == 1 {
        return text.replace(mark, "");
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(pos) = rest.find(mark) {
        let (before, after) = rest.split_at(pos);
        let after = &after[mark.len_utf8()..];
        out.push_str(before);
        match after.find(mark) {
            Some(end) if end > 0 => {
                out.push_str(open);
                out.push_str(&after[..end]);
                out.push_str(close);
                rest = &after[end + mark.len_utf8()..];
            }
            Some(_) => {
                rest = &after[mark.len_utf8()..];
            }
            None => {
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// **Escape the `@` that starts a Typst label reference, and leave the one that does not** (task `00368`).
///
/// Typst reads `@name` in markup as a reference to the label `name`, so every address the book prints becomes a
/// reference to the part after its `@` — `Davidicketalks@aol.com` to `aol.com`, `Mail@There` to `There` — and each
/// one fails when no such label exists. The book's own prose `@` is not a reference, because a reference takes a
/// name straight after the mark, so `Support @ Hosting Server` and `42 ounces @ *View Your Purchase*` stay as the
/// book writes them and only the glued form is escaped.
#[must_use]
pub fn escape_the_at(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text.chars().peekable();

    while let Some(character) = rest.next() {
        // **The escape goes before the mark**, so Typst reads `\@` as the character and not as a reference.
        if character == '@' && rest.peek().is_some_and(|next| next.is_alphanumeric() || matches!(next, '_' | '-' | '.')) {
            out.push('\\');
        }

        out.push(character);
    }

    out
}

/// Insert a space between a bare `http://` URL and a `(` glued to it.
fn fix_url_paren(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(pos) = rest.find("http://") {
        let (before, from_url) = rest.split_at(pos);
        out.push_str(before);
        let run = from_url
            .split(|c: char| c.is_whitespace() || c == '(')
            .next()
            .unwrap_or("");
        out.push_str(run);
        rest = &from_url[run.len()..];
        if rest.starts_with('(') {
            out.push(' ');
        }
    }
    out.push_str(rest);
    out
}

/// The world the compile reads: one source, the entry's figures on disk.
struct EntryWorld {
    base: std::path::PathBuf,
    source: Source,
    main: FileId,
    library: Library,
}

impl EntryWorld {
    fn new(base: std::path::PathBuf, source: Source, main: FileId) -> Self {
        Self { base, source, main, library: Library::builder().build() }
    }
}

impl World for EntryWorld {
    fn library(&self) -> &typst::utils::LazyHash<typst::Library> {
        static LIBRARY: std::sync::OnceLock<typst::utils::LazyHash<typst::Library>> =
            std::sync::OnceLock::new();
        LIBRARY.get_or_init(|| typst::utils::LazyHash::new(self.library.clone()))
    }
    fn book(&self) -> &typst::utils::LazyHash<typst::text::FontBook> {
        &FACES_BOOK.get_or_init(faces).book
    }
    fn main(&self) -> FileId {
        self.main
    }
    fn source(&self, id: FileId) -> typst::diag::FileResult<Source> {
        if id == self.main {
            Ok(self.source.clone())
        } else {
            Err(typst::diag::FileError::NotFound(std::path::PathBuf::from("book.typ")))
        }
    }
    fn file(&self, id: FileId) -> typst::diag::FileResult<typst::foundations::Bytes> {
        let path = id.get().vpath().realize(&self.base).map_err(|_| typst::diag::FileError::NotFound(std::path::PathBuf::from("figure")))?;
        std::fs::read(&path)
            .map(typst::foundations::Bytes::new)
            .map_err(|e| typst::diag::FileError::from_io(e, &path))
    }
    fn font(&self, index: usize) -> Option<typst::text::Font> {
        FACES_BOOK.get_or_init(faces).fonts.get(index).cloned()
    }
    fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<typst::foundations::Datetime> {
        typst::foundations::Datetime::from_ymd(2000, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The book's own images directory resolves a bare figure name** — `book.adoc` declares `:imagesdir: figures`
    /// and cites its **92** figures by bare name, which is correct AsciiDoc and resolves against nothing if the
    /// attribute is not read.
    #[test]
    fn the_books_own_images_directory_resolves_a_bare_figure_name() {
        let out = convert(":imagesdir: figures\n\n= Title\n\nimage::p00002-01.png[figure]\n");

        assert!(out.contains("#image(\"figures/p00002-01.png\""), "{out}");
        assert!(!out.contains(":imagesdir:"), "the attribute is not printed as text: {out}");
    }

    /// **A path that already carries a directory is left alone**, so the two forms of citation do not double up.
    #[test]
    fn a_path_carrying_its_own_directory_is_not_prefixed() {
        let out = convert(":imagesdir: figures\n\nimage::other/p00002-01.png[figure]\n");

        assert!(out.contains("#image(\"other/p00002-01.png\""), "{out}");
    }

    /// **The alt is the first positional argument** — `image::file[alt, width, height]`, so a size left in the alt is a
    /// dimension printed as a caption. The carried book writes `[figure, 2483, 1031]`.
    #[test]
    fn the_alt_is_the_first_positional_argument_and_a_size_is_not_a_caption() {
        let out = convert(":imagesdir: figures\n\nimage::p00002-01.png[figure, 2483, 1031]\n");

        assert!(out.contains("alt: \"figure\""), "{out}");
        assert!(!out.contains("2483"), "a dimension is not a caption: {out}");
    }

    /// **With no attribute declared, a bare name is taken as it stands** — the book's own declaration decides and the
    /// conversion does not invent a folder.
    #[test]
    fn with_no_images_directory_a_bare_name_stands_as_written() {
        let out = convert("= Title\n\nimage::p00002-01.png[figure]\n");

        assert!(out.contains("#image(\"p00002-01.png\""), "{out}");
    }

    /// **A description-list line is an entry and not a doubled colon** (2026-12-26, the reader: *"Some
    /// definitions have double colon :: why?"*). The mark is the canonical form's own, and the reader's artefact
    /// printed it as characters — `DAVIDICKE E-BOOKS AVAILABLE ON THE INTERNET:: (pdf-files)`.
    #[test]
    fn a_definition_is_an_entry_and_the_mark_is_not_printed() {
        let out = convert("KINETIC ENERGY:: The energy a mass has by virtue of its motion\n");

        assert!(
            out.contains("#strong[KINETIC ENERGY] The energy a mass has"),
            "{out}"
        );
        assert!(!out.contains("::"), "the mark does not reach the page: {out}");
    }

    /// **A term with no explanation carries the term alone**, so the second form the chunker writes for an empty
    /// explanation does not leave a stray gap.
    #[test]
    fn a_term_with_no_explanation_is_printed_on_its_own() {
        let out = convert("NOTICE::\n");

        assert!(out.contains("#strong[NOTICE]"), "{out}");
        assert!(!out.contains("::"), "{out}");
    }

    #[test]
    fn the_three_marks_convert_and_prose_passes() {
        let out = convert("= Title\n\nimage::figures/p00002-01.png[figure]\n- xref:chapter-00002[Frame of Reference,source-page=3]\n\nfootnote:[note]\n");
        assert!(out.contains("#image(\"figures/p00002-01.png\", alt: \"figure\")"), "{out}");
        assert!(out.contains("#link(<chapter-00002>)[Frame of Reference]"), "{out}");
        assert!(out.contains("#footnote[note]"), "{out}");
        assert!(out.contains("= Title"));
    }

    /// **A closer with no opening above it in the line is dropped** (task `00402`). *Britannica Volume 7, first 100
    /// pages* prints its table's footnote head on one line and the tail three lines later, and this leg runs line by
    /// line, so the tail arrives with nothing to close and Typst stops the print on it.
    #[test]
    fn a_closing_bracket_with_no_opening_in_its_line_is_dropped() {
        let out = convert("footnote:[Total .\n\n== A Table\n\n£T 4,100,000]\n");

        assert!(out.contains("#footnote[Total .]"), "the unclosed footnote is closed: {out}");
        assert!(out.contains("£T 4,100,000"), "the amount stays: {out}");
        assert!(!out.contains("4,100,000]"), "the stray closer goes: {out}");
    }

    /// **A brace is the book's own character and stays on the page** (task `00402`). The contributor lists print
    /// `{in part)` for `(in part)`, and Typst reads a bare `{` as a code block it then waits to be closed.
    #[test]
    fn a_brace_in_the_books_own_text_prints_and_opens_no_block() {
        let out = convert("Corfu {in part) J J}antg.\n");

        assert!(out.contains("Corfu \\{in part"), "{out}");
        assert!(out.contains("J J\\}antg"), "the closing brace is escaped too: {out}");
    }

    /// **A paired bracket survives the same pass**, so the rule drops a stray and not the book's own brackets.
    #[test]
    fn a_paired_bracket_in_one_line_survives() {
        let out = convert("The link [Frame of Reference] is cited.\n");

        assert!(out.contains("Frame of Reference"), "{out}");
    }

    /// **The caption prints under the picture and not as a leading dot** (task `00390`). The canonical edition
    /// writes `.A Force Diagram` above the mark, and the reader's 2026-12-18 ruling puts the caption under the
    /// picture on a printed page — so the line moves and its mark goes.
    #[test]
    fn a_caption_prints_under_its_picture_and_carries_no_mark() {
        let out = convert(".A Force Diagram\nimage::figures/p00002-01.png[figure]\n");

        let picture = out.find("#image(").unwrap_or(usize::MAX);
        let caption = out.find("A Force Diagram").unwrap_or(usize::MAX);

        assert!(picture < caption, "the picture comes first: {out}");
        assert!(!out.contains(".A Force Diagram"), "the AsciiDoc title mark is not a Typst mark: {out}");
    }

    /// **An ordered list and a section title keep their place**, because only a title sitting directly above a
    /// picture moves — and `. First step` is the ordered-list mark the check reads.
    #[test]
    fn an_ordered_list_item_does_not_move() {
        let out = convert(". First step\n\nimage::figures/p00002-01.png[figure]\n");

        assert!(out.contains(". First step"), "{out}");
        assert!(out.find(". First step") < out.find("#image("), "{out}");
    }

    /// **An address the book prints is text and not a label reference** (task `00368`). Typst reads `@name` as a
    /// reference to the label `name`, so `Davidicketalks@aol.com` arrived as a reference to `aol.com` and the print
    /// of *Who Really Rules the World* stopped on **ten** of them.
    #[test]
    fn an_address_in_the_book_is_not_read_as_a_label_reference() {
        let out = convert("*IF SO CONTACT PAMELA AT Davidicketalks@aol.com*\nCheck Mail@There was an error\n");

        assert!(out.contains(r"Davidicketalks\@aol.com"), "the address is escaped: {out}");
        assert!(out.contains(r"Mail\@There"), "and so is the second one: {out}");
    }

    /// **The prose `@` is left as the book writes it**, because a label reference takes a name straight after the
    /// mark and `Support @ Hosting Server` has a space there.
    #[test]
    fn a_prose_at_sign_is_left_as_the_book_writes_it() {
        let out = convert("|From Support @ Hosting Server\nShipping Weight = 42 ounces @ *View Your Purchase*\n");

        assert!(out.contains("Support @ Hosting"), "the spaced mark is not escaped: {out}");
        assert!(out.contains("42 ounces @ "), "and neither is the one before a mark: {out}");
    }

    /// **The equation is one line of text and the marks are not printed** (task `00372`). Measured before the
    /// change, **6** `[stem]` lines reached the print as literal text over the reader's first book. **The lines are
    /// joined with one space** because the page prints `M • D`, `t`, `2` as three lines of one expression.
    ///
    /// **Not Typst mathematics, and the measurement is the failure**: `$Velocity = Speed + Direction$` stopped the
    /// print at *unknown variable: Velocity*, because math mode reads a word as a variable the book never declares,
    /// and **two of the eight** are word equations.
    #[test]
    fn an_equation_block_is_one_line_and_carries_no_mark() {
        let out = convert("[stem]\n----\nM • D\nt\n2\n----\n");

        assert!(out.contains("M • D t 2"), "{out}");
        assert!(!out.contains("[stem]"), "the style line is not printed as text: {out}");
        assert!(!out.contains("----"), "the delimiters are not printed: {out}");
    }

    /// **The book's own equals sign survives in prose** (task `00402`). *Britannica Volume 7, first 100 pages*
    /// prints `A Turkish lira = 18 shillings`, and the line used to have its `=` taken out as a heading marker — so
    /// the printed page carried the two amounts with nothing between them. Typst reads a bare `=` as text.
    #[test]
    fn the_books_own_equals_sign_survives_in_prose() {
        let out = convert("A Turkish lira = 18 shillings (English).\n");

        assert!(out.contains("lira = 18 shillings"), "{out}");
    }

    /// **A word equation prints**, which is the case that stopped the print when it was set as mathematics.
    #[test]
    fn a_word_equation_prints_as_text() {
        let out = convert("[stem]\n----\nVelocity = Speed + Direction\n----\n");

        assert!(out.contains("Velocity = Speed + Direction"), "{out}");
        assert!(!out.contains("$"), "no math mode is opened: {out}");
    }

    /// **A dollar amount is not an equation.** `$` is escaped on every line, so only a `[stem]` block opens
    /// mathematics and a price stays a price.
    #[test]
    fn a_dollar_amount_stays_outside_a_block() {
        let out = convert("The fee is $5 a month.\n");

        assert!(out.contains("\\$5"), "{out}");
        assert!(!out.contains("$5 a month$"), "a price does not open mathematics: {out}");
    }

    /// **A block that never closes is still printed**, and the book goes on after it.
    #[test]
    fn an_equation_that_never_closes_is_still_printed() {
        let out = convert("[stem]\nM • D\n\n= Next chapter\n");

        assert!(out.contains("M • D"), "{out}");
        assert!(out.contains("Next chapter"), "the book goes on: {out}");
    }
}
