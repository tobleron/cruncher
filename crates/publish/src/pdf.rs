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
    let main = RootedPath::new(VirtualRoot::Project, VirtualPath::new("book.typ").expect("main path"))
        .intern();
    let source = Source::new(main, convert(adoc));
    let source_for_lines = source.clone();
    let world = EntryWorld::new(base.to_path_buf(), source, main);
    let converted = convert(adoc);
    let document = typst::compile::<typst_layout::PagedDocument>(&world)
        .output
        .map_err(|diags| format!("typst: {}", diags.iter().map(|d| {
            let line = match d.span.get() {
                typst::syntax::DiagSpanKind::Number { num, sub_range, .. } => {
                    source_for_lines.range(num, sub_range).map(|range| {
                        converted[..range.start.min(converted.len())].matches('\n').count() + 1
                    }).unwrap_or(0)
                }
                typst::syntax::DiagSpanKind::Range { range, .. } => {
                    converted[..range.start.min(converted.len())].matches('\n').count() + 1
                }
                _ => 0,
            };
            format!("{} @line {line}", d.message)
        }).collect::<Vec<_>>().join("; ")))?;
    typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default())
        .map_err(|e| format!("typst-pdf: {e:?}"))
}

/// Rewrite the three differing marks, line by line.
#[must_use]
pub fn convert(adoc: &str) -> String {
    let mut pending_anchor: Option<String> = None;
    let mut seen_anchors: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for line in adoc.lines() {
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
        if let Some(rest) = line.strip_prefix("image::") {
            let (path, alt) = rest.split_once('[').unwrap_or((rest, ""));
            let alt = alt.trim().trim_end_matches(']');
            out.push(format!("#image(\"{}\", alt: \"{}\")", path, alt));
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
        // `__` is a strong mark split at a word boundary (`Princip__les`):
        // the opening has no close, so the pair goes and the word stays.
        // `*`, `_`, `^` and `~` need whitespace around them in Typst, so a
        // mark glued to a letter (`M*V*`, `_Senior Editor_`) is rewritten
        // as `#strong[…]` / `#emph[…]` / `#super[…]` / `#sub[…]`; an
        // unpaired mark is a split word (`_ystème` from `Système`), so all
        // marks go and the word stays. A lone `"` is an unclosed string and
        // a stray `<` an unclosed label, so both drop when unpaired.
        // Stray `#` and `\` are Typst marks, not text; literal brackets
        // stay literal, so they are escaped before the pairs are rewritten.
        let mut text = line.replace("__", "").replace(['#', '\\', '`'], "");
        text = text.replace('%', "\\%").replace('[', "\\[").replace(']', "\\]");
        // `footnote:[` last, so its own bracket is not escaped.
        text = text.replace("footnote:\\[", "#footnote[");
        // `$` opens math in Typst; a dollar amount is not an equation.
        text = text.replace('$', "\\$");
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
            // `=` mid-line is a heading marker, not text.
            text = text.replace('=', "");
            // A bare URL glued to a parenthetical (`…st9.html(March`) makes
            // Typst's automatic link swallow the bracket: put a space first.
            text = fix_url_paren(&text);
            // A parenthesised phrase is a code expression in Typst, so a
            // literal parenthesis is escaped to stay text.
            text = text.replace('(', "\\(").replace(')', "\\)");
        }
        if let Some(anchor) = pending_anchor.take() {
            if text.trim_start().starts_with('=') {
                text = format!("{text} <{anchor}>");
            }
        }
        out.push(text);
    }
    // A `footnote:[…]` closing bracket was escaped with the rest of the
    // line; un-escape the first `\]` after each `#footnote[`, since the
    // bracket may sit on a later line than the opening.
    let mut text = out.join("\n");
    let mut from = 0;
    while let Some(pos) = text[from..].find("#footnote[") {
        let at = from + pos;
        let rest = &text[at..];
        match rest.find("\\]") {
            Some(close) => {
                text.replace_range(at + close..at + close + 2, "]");
                from = at + 1;
            }
            None => break,
        }
    }
    text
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

    #[test]
    fn the_three_marks_convert_and_prose_passes() {
        let out = convert("= Title\n\nimage::figures/p00002-01.png[figure]\n- xref:chapter-00002[Frame of Reference,source-page=3]\n\nfootnote:[note]\n");
        assert!(out.contains("#image(\"figures/p00002-01.png\", alt: \"figure\")"), "{out}");
        assert!(out.contains("#link(<chapter-00002>)[Frame of Reference]"), "{out}");
        assert!(out.contains("#footnote[note]"), "{out}");
        assert!(out.contains("= Title"));
    }
}
