//! The publisher (task `00295`): the assembled book as artefacts a reader can
//! take away — today the **EPUB 3** ebook; the printed PDF (Typst) and
//! `book.adoc` (`00305`) are the recorded remainder below.
//!
//! The publisher's input is the assembled edition (`00293`'s `book.md` shape:
//! one markdown document, chapters in the document's order, figures cited from
//! the entry root) — here taken as resolved chapters, the same seam
//! `summarize::assemble` produces. What the reader picks between artefacts must
//! not change what the book says, so every artefact is generated from that one
//! markdown by this crate alone: **no external engine** — no Pandoc (the
//! measuring stick `docs/markup-formats.md` measured, Haskell, never a runtime
//! dependency), no TeX tree, no Python, no Ruby.
//!
//! ## The ebook (steps 1–2, 4)
//!
//! `build_epub` writes the package `docs/markup-formats.md` measured Pandoc
//! producing: `mimetype` first and stored, `META-INF/container.xml`,
//! `EPUB/content.opf`, `EPUB/nav.xhtml`, one XHTML file per chapter and the
//! figures under `EPUB/media/`.
//!
//! ## The source is the canonical edition (`00295` step 4, the reader, 2026-12-24)
//!
//! *"the asciidoc, epub, and PDF must resembled the original ebook as far as
//! preserves meaning, so the picture and caption stay on them. On the markdown
//! chunks there is no picture because it will later be used to embed the text
//! into an embedding ai model for full comprehension of the material so only the
//! image description and the caption are included in the markdown."*
//!
//! **The two copies carry different things about a picture**, measured over all
//! **31** chapters: the canonical copy holds **92** picture citations, **50**
//! caption marks and **0** model readings; the reading copy holds **0** picture
//! citations and **92** figure lines. So an ebook built from the reading copy
//! held **96** picture files, **0** image tags and **92** description lines,
//! against the printed edition's **184** image objects over the same **96**
//! pictures — the two artefacts disagreed about one book. [`crate::adoc`] is the
//! route that closes it, and `00368`'s own criterion already said the source is
//! the canonical edition, so this is the code coming behind the task.
//!
//! Figures land where the canonical copy places them: the picture citation is
//! rewritten to the package's `media/…`, and a citation with no supplied bytes is
//! an error, not a broken image.
//!
//! A maths block becomes **MathML Core** with the TeX source kept as the
//! `application/x-tex` annotation — the measured `--mathml` shape that WebKit
//! renders natively. **The assembled edition carries 0 equations**, so the route
//! is empty on this book and kept because `00368`'s criterion names it; a block
//! whose TeX does not parse keeps its raw source instead of an error rendering, so
//! the sentence stays readable and the defect stays visible.
//!
//! ## Remaining (recorded in the task file)
//!
//! Step 3, the printed edition through Typst (`typst`/`typst-pdf` 0.15.1 —
//! Rust, no TeX tree; Pandoc's own `-t typst` measured losing citations, so the
//! markdown→Typst conversion is rebuilt here rather than converted), and
//! step 6, `book.adoc` through `asciidocr` (`00305`'s measured route).

use std::io::Write as _;

use pulldown_latex::config::{DisplayMode, RenderConfig};
use pulldown_latex::{push_mathml, Parser as LatexParser, Storage};

/// What every artefact is generated from: the **canonical** edition's chapters.
///
/// **The canonical copy and not the reading copy**, because the reader's rule of
/// 2026-12-24 puts the picture and the caption on the three reader's editions and
/// the description on the markdown alone — and the reading copy carries no picture
/// citation at all, so an ebook built from it holds the pictures as files no
/// chapter cites.
#[derive(Debug, Clone, PartialEq)]
pub struct Chapter<'a> {
    /// The chapter's stable id (the assembly's chapter identity); sanitised
    /// into the manifest item id and made unique with its position.
    pub id: &'a str,
    pub title: &'a str,
    /// The chapter's own text, in the canonical edition's marks.
    pub text: &'a str,
}

/// A figure the edition carries, under the name the chunks cite it by
/// (`figures/p00001-00.png`); stored flat under `EPUB/media/` by file name.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaFile<'a> {
    pub name: &'a str,
    pub bytes: &'a [u8],
}

/// The book's publication metadata. `identifier` is the EPUB unique
/// identifier — the caller's to choose (the entry checksum is the natural
/// candidate); `language` defaults to `en`, `creator` is omitted when empty.
#[derive(Debug, Clone, PartialEq)]
pub struct BookMeta<'a> {
    pub title: &'a str,
    pub identifier: &'a str,
    pub language: &'a str,
    pub creator: &'a str,
}

impl<'a> BookMeta<'a> {
    pub fn new(title: &'a str, identifier: &'a str) -> Self {
        BookMeta { title, identifier, language: "en", creator: "" }
    }
}

/// Publishing can fail only where continuing would print a wrong book:
/// no chapters, a cited figure with no bytes, or the package writer itself.
#[derive(Debug, thiserror::Error)]
pub enum PublishError {
    #[error("cannot publish a book with no chapters")]
    EmptyBook,
    #[error("chapter cites figures/{0} but no media bytes were supplied for it")]
    MissingMedia(String),
    #[error("writing the EPUB package: {0}")]
    Zip(String),
}

impl From<zip::result::ZipError> for PublishError {
    fn from(error: zip::result::ZipError) -> Self {
        PublishError::Zip(error.to_string())
    }
}

impl From<std::io::Error> for PublishError {
    fn from(error: std::io::Error) -> Self {
        PublishError::Zip(error.to_string())
    }
}

/// The media type an EPUB manifest names for a file name, by extension.
fn media_type(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

/// The file name a media citation resolves to: its last path component.
pub(crate) fn base_name(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

/// **A description-list line read off the canonical copy** — `term:: explanation`, the mark the
/// chunker's own writer produces and the reader asked about (2026-12-26: *"Some definitions have
/// double colon :: why?"*).
///
/// ## The mark is the canonical form's and not the reader's
///
/// AsciiDoc writes a description list as `term:: explanation`, so the two colons **are** the entry:
/// the source page prints `DAVID ICKE E-BOOKS AVAILABLE ON THE INTERNET: (pdf-files)` and the colon
/// becomes the separator rather than staying inside the term. Measured over the six assembled
/// editions: **640** lines carry the mark, **639** with a term in all capitals — the *Key Terms*
/// rubrics, `KINETIC ENERGY`, `HERTZ`, `FRICTION` — and **1** mixed case, a fused word from a
/// keyboard figure.
///
/// **Neither published edition read it**, which is why the reader met it. The ebook's own line loop
/// (`crate::adoc`) reads headings, captions, images, lists and maths, and the printed edition's
/// (`crate::pdf::convert`) reads anchors, the images directory, images, xrefs and maths — so the line
/// fell through to prose in both and printed the mark as characters. Measured on the reader's own
/// artefact: `book.pdf` page 3 prints `DAVIDICKE E-BOOKS AVAILABLE ON THE INTERNET:: (pdf-files)`.
///
/// ## The reading is one function and not two
///
/// Both routes call this, so the mark is read once and the two editions cannot drift apart on it —
/// the same reason `image::` is resolved through `base_name` in both.
///
/// `image::` is **not** taken here: the mark is the line's own and a picture citation starts with
/// `image`, so each route reads its own pictures before asking this. The term has to be non-empty
/// and carry no second mark, which is what keeps `term::` alone — a label the page printed with
/// nothing after it — from being read as an empty explanation.
#[must_use]
pub fn definition_of(line: &str) -> Option<(String, String)> {
    let (term, rest) = line.trim().split_once("::")?;
    let term = term.trim();

    if term.is_empty() || term.contains("::") {
        return None;
    }

    Some((term.to_string(), rest.trim().to_string()))
}

/// Escape text for an XML text node or attribute value.
pub(crate) fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

/// Unescape the entities an HTML renderer emits inside a math span, so the
/// TeX handed to the MathML converter is the TeX that was written.
/// One pass: `&amp;lt;` decodes to `&lt;`, never twice into `<`.
fn unescape_html(text: &str) -> String {
    const ENTITIES: [(&str, char); 6] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&apos;", '\''),
        ("&#39;", '\''),
    ];
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        match ENTITIES.iter().find_map(|(entity, ch)| tail.strip_prefix(entity).map(|_| (*ch, entity.len()))) {
            Some((ch, len)) => {
                out.push(ch);
                rest = &tail[len..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Render one TeX expression to MathML Core with its source as the
/// `application/x-tex` annotation. Err when the TeX does not parse — the
/// caller keeps the raw span rather than printing an error rendering.
fn render_mathml(tex: &str, display: bool) -> Result<String, PublishError> {
    let storage = Storage::new();
    let has_errors = LatexParser::new(tex, &storage).any(|event| event.is_err());
    if has_errors {
        return Err(PublishError::Zip(format!("unparsable TeX: {tex}")));
    }
    let storage = Storage::new();
    let mut out = String::new();
    let config = RenderConfig {
        display_mode: if display { DisplayMode::Block } else { DisplayMode::Inline },
        annotation: Some(tex),
        xml: true,
        ..RenderConfig::default()
    };
    push_mathml(&mut out, LatexParser::new(tex, &storage), config)
        .map_err(|e| PublishError::Zip(format!("MathML rendering failed: {e}")))?;
    Ok(out)
}

/// Replace pulldown-cmark's math spans with MathML. The span content is
/// HTML-escaped TeX; a span that does not parse stays exactly as written.
fn mathml_spans(html: &str) -> String {
    const INLINE: &str = "<span class=\"math math-inline\">";
    const DISPLAY: &str = "<span class=\"math math-display\">";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let next_inline = rest.find(INLINE).map(|at| (at, INLINE.len(), false));
        let next_display = rest.find(DISPLAY).map(|at| (at, DISPLAY.len(), true));
        let next = match (next_inline, next_display) {
            (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        let Some((at, open_len, display)) = next else {
            out.push_str(rest);
            break;
        };
        let Some(end_offset) = rest[at + open_len..].find("</span>") else {
            out.push_str(rest);
            break;
        };
        let tex_escaped = &rest[at + open_len..at + open_len + end_offset];
        out.push_str(&rest[..at]);
        match render_mathml(&unescape_html(tex_escaped), display) {
            Ok(mathml) => out.push_str(&mathml),
            Err(_) => out.push_str(&rest[at..at + open_len + end_offset + "</span>".len()]),
        }
        rest = &rest[at + open_len + end_offset + "</span>".len()..];
    }
    out
}

/// **The figures a chapter cites**, checked against the bytes supplied — the canonical copy's own citations.
fn cited(media_names: &[&str], cited: &[String]) -> Result<(), PublishError> {
    for name in cited {
        if !media_names.contains(&name.as_str()) {
            return Err(PublishError::MissingMedia(name.clone()));
        }
    }
    Ok(())
}

/// **One chapter's AsciiDoc as its XHTML fragment** — [`crate::adoc`]'s route, with the maths spans taken to MathML
/// afterwards so a block whose TeX parses renders and one that does not keeps its source.
///
/// **The link index is the whole book's**, because the assembled book's table of contents is **79** `- xref:` lines
/// pointing at anchors in other chapters, and an anchor resolved only inside its own chapter would print as plain
/// text in every one of them.
fn chapter_fragment(adoc: &str, media_names: &[&str], hrefs: &std::collections::HashMap<String, String>) -> Result<String, PublishError> {
    cited(media_names, &adoc::cited_figures(adoc))?;

    let fragment = adoc::fragment(adoc, media_names, &|anchor: &str| hrefs.get(anchor).cloned())?;

    Ok(mathml_spans(&fragment))
}

/// **Where every anchor in the book lives**, by the chapter file that carries it — the first chapter to declare it,
/// because an anchor a chapter repeats keeps only its first occurrence and the other chapters' references mean the
/// same place.
fn anchor_index(file_names: &[String], chapters: &[Chapter<'_>]) -> std::collections::HashMap<String, String> {
    let mut hrefs = std::collections::HashMap::new();

    for (file, chapter) in file_names.iter().zip(chapters) {
        for anchor in adoc::anchors_of(chapter.text) {
            // **The anchor is borrowed by the entry and named again in the href**, so it is bound once and moved into
            // the map only after the string that cites it is built.
            let href = format!("{file}#{anchor}");
            hrefs.entry(anchor).or_insert(href);
        }
    }

    hrefs
}

/// One chapter's complete XHTML document.
fn chapter_document(title: &str, fragment: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\n\
         <head><title>{}</title></head>\n\
         <body>\n{}\n</body>\n</html>\n",
        escape_xml(title),
        fragment.trim_end()
    )
}

/// A manifest-safe item id from a chapter's id and its position: sanitised
/// to `[A-Za-z0-9_-]` and suffixed with the position, so ids stay unique
/// whatever the caller hands over.
fn item_id(id: &str, index: usize) -> String {
    let cleaned: String = id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') { c } else { '-' })
        .collect();
    let base = cleaned.trim_matches('-');
    format!("{}-{}", if base.is_empty() { "chapter" } else { base }, index + 1)
}

/// Build the EPUB 3 package bytes for a book: `mimetype` first and stored
/// (the format's one hard rule), then the container, package document,
/// navigation, one XHTML file per chapter in the order given, and the
/// figures under `media/` — beside their passages, where the canonical edition
/// placed them (the reader, 2026-12-24).
pub fn build_epub(meta: &BookMeta<'_>, chapters: &[Chapter<'_>], media: &[MediaFile<'_>]) -> Result<Vec<u8>, PublishError> {
    if chapters.is_empty() {
        return Err(PublishError::EmptyBook);
    }
    let media_names: Vec<&str> = media.iter().map(|file| base_name(file.name)).collect();
    let file_names: Vec<String> = (0..chapters.len()).map(|i| format!("ch{:02}.xhtml", i + 1)).collect();
    let ids: Vec<String> = chapters.iter().enumerate().map(|(i, c)| item_id(c.id, i)).collect();

    // **The index is built before any fragment**, so every chapter's cross-references resolve against the whole book
    // and not against the chapter being written.
    let hrefs = anchor_index(&file_names, chapters);

    let mut fragments: Vec<String> = Vec::with_capacity(chapters.len());
    for chapter in chapters {
        fragments.push(chapter_fragment(chapter.text, &media_names, &hrefs)?);
    }

    let mut opf = String::new();
    opf.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    opf.push_str("<package xmlns=\"http://www.idpf.org/2007/opf\" unique-identifier=\"BookID\" version=\"3.0\">\n");
    opf.push_str("<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n");
    opf.push_str(&format!("<dc:identifier id=\"BookID\">{}</dc:identifier>\n", escape_xml(meta.identifier)));
    opf.push_str(&format!("<dc:title>{}</dc:title>\n", escape_xml(meta.title)));
    opf.push_str(&format!("<dc:language>{}</dc:language>\n", escape_xml(meta.language)));
    if !meta.creator.trim().is_empty() {
        opf.push_str(&format!("<dc:creator>{}</dc:creator>\n", escape_xml(meta.creator)));
    }
    opf.push_str("</metadata>\n<manifest>\n");
    opf.push_str("<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n");
    for (id, file) in ids.iter().zip(&file_names) {
        opf.push_str(&format!("<item id=\"{id}\" href=\"{file}\" media-type=\"application/xhtml+xml\"/>\n"));
    }
    for (i, file) in media.iter().enumerate() {
        let base = base_name(file.name);
        opf.push_str(&format!(
            "<item id=\"media-{}\" href=\"media/{}\" media-type=\"{}\"/>\n",
            i + 1,
            escape_xml(base),
            media_type(base)
        ));
    }
    opf.push_str("</manifest>\n<spine>");
    for id in &ids {
        opf.push_str(&format!("<itemref idref=\"{id}\"/>"));
    }
    opf.push_str("</spine>\n</package>\n");

    let mut nav = String::new();
    nav.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    nav.push_str("<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\n");
    nav.push_str(&format!("<head><title>{}</title></head>\n<body>\n", escape_xml(meta.title)));
    nav.push_str("<nav epub:type=\"toc\"><ol>\n");
    for (chapter, file) in chapters.iter().zip(&file_names) {
        nav.push_str(&format!("<li><a href=\"{file}\">{}</a></li>\n", escape_xml(chapter.title)));
    }
    nav.push_str("</ol></nav>\n</body>\n</html>\n");

    let container = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
        <container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n\
        <rootfiles><rootfile full-path=\"EPUB/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles>\n\
        </container>\n";

    let files = zip::write::SimpleFileOptions::default();
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    // First, stored, uncompressed: the EPUB format's one hard rule for `mimetype`.
    writer.start_file("mimetype", files.compression_method(zip::CompressionMethod::Stored))?;
    writer.write_all(b"application/epub+zip")?;
    writer.start_file("META-INF/container.xml", files)?;
    writer.write_all(container.as_bytes())?;
    writer.start_file("EPUB/content.opf", files)?;
    writer.write_all(opf.as_bytes())?;
    writer.start_file("EPUB/nav.xhtml", files)?;
    writer.write_all(nav.as_bytes())?;
    for ((chapter, file), fragment) in chapters.iter().zip(&file_names).zip(&fragments) {
        let document = chapter_document(chapter.title, fragment);
        writer.start_file(format!("EPUB/{file}"), files)?;
        writer.write_all(document.as_bytes())?;
    }
    for file in media {
        writer.start_file(format!("EPUB/media/{}", base_name(file.name)), files)?;
        writer.write_all(file.bytes)?;
    }
    let cursor = writer.finish()?;
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read as _;

    fn read_entry(archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, name: &str) -> (String, zip::CompressionMethod) {
        let mut entry = archive.by_name(name).expect("entry present");
        let method = entry.compression();
        let mut text = String::new();
        entry.read_to_string(&mut text).expect("entry reads");
        (text, method)
    }

    fn sample_book<'a>() -> (BookMeta<'a>, Vec<Chapter<'a>>, Vec<MediaFile<'a>>) {
        let meta = BookMeta { title: "Tom & Jerry <Book>", identifier: "urn:cruncher:test", language: "en", creator: "" };
        // **The canonical edition's own marks** — `=` headings, an anchor, a caption mark over the picture and a
        // `[stem]` block — because the reader's rule of 2026-12-24 puts the picture and the caption on the ebook and
        // the reading copy carries no picture citation at all.
        let chapters = vec![
            Chapter {
                id: "kinematics",
                title: "Kinematics",
                text: "= Kinematics\n\n[[kinematics]]\n== Solve it\n\n[stem]\n----\nx = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}\n----\n\nline one\nline two\n\n.Plate\nimage::p00001-00.png[figure, 2483, 1031]\n\n- one\n- two\n",
            },
            Chapter {
                id: "broken",
                title: "Broken",
                text: "= Broken\n\n[stem]\n----\n\\frac{1\n----\n",
            },
        ];
        let media = vec![MediaFile { name: "figures/p00001-00.png", bytes: b"\x89PNG fake" }];
        (meta, chapters, media)
    }

    #[test]
    fn the_epub_is_a_package_with_mathml_media_and_the_figures_place() {
        let (meta, chapters, media) = sample_book();
        let bytes = build_epub(&meta, &chapters, &media).expect("the book builds");
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.as_slice())).expect("a zip reads");

        // The hard rule: `mimetype` first, stored, exact content.
        {
            let first = archive.by_index(0).expect("first entry");
            assert_eq!(first.name().expect("utf8 name").into_owned(), "mimetype");
        }
        let (mimetype, method) = read_entry(&mut archive, "mimetype");
        assert_eq!(mimetype, "application/epub+zip");
        assert_eq!(method, zip::CompressionMethod::Stored);

        let (container, _) = read_entry(&mut archive, "META-INF/container.xml");
        assert!(container.contains("EPUB/content.opf"), "{container}");

        let (opf, _) = read_entry(&mut archive, "EPUB/content.opf");
        assert!(opf.contains("Tom &amp; Jerry &lt;Book&gt;"), "metadata is escaped: {opf}");
        assert!(opf.contains("properties=\"nav\"") && opf.contains("ch01.xhtml") && opf.contains("ch02.xhtml"), "{opf}");
        assert!(opf.contains("media/p00001-00.png") && opf.contains("image/png"), "{opf}");

        let (nav, _) = read_entry(&mut archive, "EPUB/nav.xhtml");
        assert!(nav.contains("href=\"ch01.xhtml\"") && nav.contains(">Kinematics</a>"), "{nav}");

        let (ch1, _) = read_entry(&mut archive, "EPUB/ch01.xhtml");
        assert!(ch1.contains("<math"), "inline math became MathML: {ch1}");
        assert!(ch1.contains("<mfrac>") && ch1.contains("<msqrt>"), "the quadratic rendered: {ch1}");
        assert!(ch1.contains("encoding=\"application/x-tex\""), "the TeX annotation travels: {ch1}");
        assert!(ch1.contains("src=\"media/p00001-00.png\""), "the figure rewritten to the package path: {ch1}");
        // **Two lines of prose are one paragraph**, which is AsciiDoc's own rule and the one that keeps the book's
        // hard-wrapped lines from arriving as separate paragraphs.
        assert!(ch1.contains("<p>line one line two</p>"), "the lines are one paragraph: {ch1}");
        assert!(ch1.contains("<p class=\"caption\">Plate</p>"), "the caption travels above the picture: {ch1}");
        assert!(ch1.contains("<h2 id=\"kinematics\">Solve it</h2>"), "the anchor is on the heading: {ch1}");
        assert!(!ch1.contains("class=\"math math-"), "no raw span left for parseable math: {ch1}");

        let (ch2, _) = read_entry(&mut archive, "EPUB/ch02.xhtml");
        assert!(ch2.contains("\\frac{1") && !ch2.contains("<math"), "unparsable TeX stays as its readable source: {ch2}");
        assert!(ch2.contains("class=\"math math-display\""), "and the span it failed to render stays marked: {ch2}");

        let mut media_entry = archive.by_name("EPUB/media/p00001-00.png").expect("media packed");
        let mut media_bytes = Vec::new();
        media_entry.read_to_end(&mut media_bytes).expect("media reads");
        assert_eq!(media_bytes, b"\x89PNG fake");
    }

    #[test]
    fn a_cited_figure_with_no_bytes_is_an_error_not_a_broken_image() {
        let meta = BookMeta::new("T", "id");
        let chapters = vec![Chapter { id: "c", title: "C", text: "image::nope.png[x]\n" }];
        let error = build_epub(&meta, &chapters, &[]).expect_err("missing media fails");
        assert!(error.to_string().contains("figures/nope.png"), "{error}");
    }

    #[test]
    fn an_empty_book_is_an_error() {
        assert!(matches!(build_epub(&BookMeta::new("T", "id"), &[], &[]), Err(PublishError::EmptyBook)));
    }

    #[test]
    fn unescape_decodes_once() {
        assert_eq!(unescape_html("&lt;a&gt; &amp;lt; &quot;x&quot;"), "<a> &lt; \"x\"");
    }
}
pub mod adoc;
pub mod pdf;
pub mod webp;
