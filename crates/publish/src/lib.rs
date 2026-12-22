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
//! figures under `EPUB/media/`. Markdown is read with pulldown-cmark (math on);
//! its math spans are then converted to **MathML Core** with the TeX source kept
//! as the `application/x-tex` annotation — the measured `--mathml` shape
//! (6 MathML elements on the study chapter) that WebKit renders natively.
//! A span whose TeX does not parse keeps its raw source instead of an error
//! rendering: the sentence stays readable and the defect stays visible.
//! Figures land where the markdown places them (`00295` step 4): the chunk's
//! own `figures/…` citation is rewritten to the package's `media/…`, and a
//! citation with no supplied bytes is an error, not a broken image.
//!
//! ## Remaining (recorded in the task file)
//!
//! Step 3, the printed edition through Typst (`typst`/`typst-pdf` 0.15.1 —
//! Rust, no TeX tree; Pandoc's own `-t typst` measured losing citations, so the
//! markdown→Typst conversion is rebuilt here rather than converted), and
//! step 6, `book.adoc` through `asciidocr` (`00305`'s measured route).

use std::io::Write as _;

use pulldown_cmark::{html, Options, Parser};
use pulldown_latex::config::{DisplayMode, RenderConfig};
use pulldown_latex::{push_mathml, Parser as LatexParser, Storage};

/// What every artefact is generated from: one markdown document's chapters.
#[derive(Debug, Clone, PartialEq)]
pub struct Chapter<'a> {
    /// The chapter's stable id (the assembly's chapter identity); sanitised
    /// into the manifest item id and made unique with its position.
    pub id: &'a str,
    pub title: &'a str,
    pub markdown: &'a str,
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
fn base_name(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

/// Escape text for an XML text node or attribute value.
fn escape_xml(text: &str) -> String {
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

/// The figures a markdown text cites as `figures/<name>`, in first-citation
/// order, duplicates removed.
fn cited_figures(markdown: &str) -> Vec<String> {
    let mut cited: Vec<String> = Vec::new();
    for token in markdown.split(|c: char| !(c.is_alphanumeric() || matches!(c, '/' | '.' | '_' | '-'))) {
        if let Some(name) = token.strip_prefix("figures/") {
            if !name.is_empty() && !cited.iter().any(|seen| seen == name) {
                cited.push(name.to_string());
            }
        }
    }
    cited
}

/// Render one chapter's markdown to its XHTML fragment: MathML for the
/// mathematics, `media/…` for the figures it cites (each of which the caller
/// must supply), and the two void elements pulldown-cmark emits unclosed
/// (`<br>`, `<hr>`) closed so the fragment is XML.
fn chapter_fragment(markdown: &str, media_names: &[&str]) -> Result<String, PublishError> {
    for cited in cited_figures(markdown) {
        if !media_names.contains(&cited.as_str()) {
            return Err(PublishError::MissingMedia(cited));
        }
    }
    let mut options = Options::empty();
    options.insert(Options::ENABLE_MATH);
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    let mut html = String::new();
    html::push_html(&mut html, Parser::new_ext(markdown, options));
    let mut html = mathml_spans(&html);
    for name in media_names {
        html = html.replace(&format!("figures/{name}"), &format!("media/{name}"));
    }
    Ok(html.replace("<br>", "<br />").replace("<hr>", "<hr />"))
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
/// figures under `media/` — beside their passages, where the markdown
/// placed them.
pub fn build_epub(meta: &BookMeta<'_>, chapters: &[Chapter<'_>], media: &[MediaFile<'_>]) -> Result<Vec<u8>, PublishError> {
    if chapters.is_empty() {
        return Err(PublishError::EmptyBook);
    }
    let media_names: Vec<&str> = media.iter().map(|file| base_name(file.name)).collect();
    let mut fragments: Vec<String> = Vec::with_capacity(chapters.len());
    for chapter in chapters {
        fragments.push(chapter_fragment(chapter.markdown, &media_names)?);
    }
    let file_names: Vec<String> = (0..chapters.len()).map(|i| format!("ch{:02}.xhtml", i + 1)).collect();
    let ids: Vec<String> = chapters.iter().enumerate().map(|(i, c)| item_id(c.id, i)).collect();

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
        let chapters = vec![
            Chapter {
                id: "kinematics",
                title: "Kinematics",
                markdown: "# Kinematics\n\nSolve $ax^2 + bx + c = 0$ now.\n\n$$x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}$$\n\nline one  \nline two\n\n![plate](figures/p00001-00.png)\n",
            },
            Chapter { id: "broken", title: "Broken", markdown: "# Broken\n\nMath: $\\frac{1$ end.\n" },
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
        assert!(ch1.contains("<br />"), "the hard break is XML-closed: {ch1}");
        assert!(!ch1.contains("class=\"math math-"), "no raw span left for parseable math: {ch1}");

        let (ch2, _) = read_entry(&mut archive, "EPUB/ch02.xhtml");
        assert!(ch2.contains("$\\frac{1$") && !ch2.contains("<math"), "unparsable TeX stays as its readable source: {ch2}");

        let mut media_entry = archive.by_name("EPUB/media/p00001-00.png").expect("media packed");
        let mut media_bytes = Vec::new();
        media_entry.read_to_end(&mut media_bytes).expect("media reads");
        assert_eq!(media_bytes, b"\x89PNG fake");
    }

    #[test]
    fn a_cited_figure_with_no_bytes_is_an_error_not_a_broken_image() {
        let meta = BookMeta::new("T", "id");
        let chapters = vec![Chapter { id: "c", title: "C", markdown: "![x](figures/nope.png)\n" }];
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
pub mod pdf;
pub mod webp;
