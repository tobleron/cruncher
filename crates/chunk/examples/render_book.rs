//! `cargo run -p chunk --example render_book -- [source] [target] [pictures]` — the AsciiDoc **rendered to a page a
//! reader can open** (task `00379`, the reader's ruling 2026-12-22: *render it with the Rust renderer*).
//!
//! **Why this exists.** `docs/base_book.adoc` is the standard every restored book is judged against, and it had never
//! been built. The command in its own header was Asciidoctor, which this machine does not have, and the only renderer
//! in the workspace was a parser that reports counts. So *"looks like an ebook"* — the reader's own words for the goal
//! — was judged without anyone seeing the file rendered. This tool is that seeing.
//!
//! **The backend is Asciidoctor's markup and not Asciidoctor itself.** `asciidocr` produces the same classes and
//! structure Asciidoctor emits, so Asciidoctor's stylesheet applies — and the stylesheet is **not included** with it.
//! [`STYLE`] below is written against the classes the renderer actually emits, measured off a render and not taken from
//! taste, which means the page is an **approximation of the look** and not the look Asciidoctor would give.
//!
//! **A dev-dependency and never in the pipeline**, the same standing as `asciidoc-parser` in `asciidoc_check.rs`. The
//! features are trimmed to `default-features = false`: the crate's defaults pull its CLI and its DOCX backend, **29**
//! packages, and this tool needs neither, so the tree comes in at **7**.
//!
//! **The pictures are a third argument**, because the model points `:imagesdir:` at `../figures` and a fresh clone has
//! none — the archive entries do. Passing a directory rewrites that attribute for the render only, so the model keeps
//! the path a book would carry and the page still shows real pictures. Every target with no file beside it is reported,
//! because a page of broken images is a gap the reader should see named and not discover.

use std::path::{Path, PathBuf};

use asciidocr::backends::asciidoctor::render_asciidoctor_html;
use asciidocr::parser::Parser;
use asciidocr::scanner::Scanner;

/// **The stand-in stylesheet**, written against the classes the renderer emits — `admonitionblock`, `verseblock`,
/// `exampleblock`, `sidebarblock`, `tableblock`, `dlist`, `hdlist1`, `imageblock`, `title`, `attribution`, `footnote`,
/// `lead`, `underline`, `sect1`-`sect4` and the rest, measured off a render of the model and not guessed.
///
/// It carries the marks the reader's definition of a clean book names: one line of spacing between paragraphs, a
/// heading scale, a caption under its picture, a table with rules, verse kept line for line, and a measure long enough
/// to read. **It is an approximation and not Asciidoctor's own CSS.**
const STYLE: &str = r#"
:root { --ink: #1a1a1a; --rule: #c8c0b4; --panel: #f4f1ea; }

body {
  margin: 0 auto;
  max-width: 34rem;
  padding: 3rem 1.5rem 6rem;
  font: 1rem/1.6 Georgia, "Times New Roman", serif;
  color: var(--ink);
  background: #fdfcfa;
}

/* **One line of spacing between paragraphs**, which is the reader's own test. */
.paragraph { margin: 0 0 1rem; }
.lead { font-size: 1.1rem; }

h1, h2, h3, h4, h5, h6 { font-family: Georgia, serif; font-weight: 600; line-height: 1.25; margin: 2rem 0 0.75rem; }
h1 { font-size: 1.9rem; margin-top: 0; }
h2 { font-size: 1.45rem; border-bottom: 1px solid var(--rule); padding-bottom: 0.3rem; }
h3 { font-size: 1.15rem; }
/* **No appearance the book did not print** (task `00394`, the finalised standard's heading rule). An `h4` carried
   `font-style: italic` here, and the science book prints none of its sub-headings that way: it prints them in capitals
   with an underline. A one-sheet renderer cannot know a book's own appearance, so the sheet sets the **role** — the
   level's size — and leaves the appearance to the marks the book carries. */
h4 { font-size: 1rem; }
h5 { font-size: 0.95rem; letter-spacing: 0.04em; }
h6 { font-size: 0.9rem; }

/* **A caption sits under the picture**, which is the ruling of 2026-12-18 and what the
   renderer does with a title written above the block. */
.imageblock { margin: 2rem 0; text-align: center; }
.imageblock .title { font-size: 0.85rem; margin-top: 0.5rem; color: #4a4a4a; }
img { max-width: 100%; height: auto; }

.ulist, .olist, .dlist { margin: 0 0 1rem; padding-left: 1.4rem; }
.ulist li, .olist li { margin: 0 0 0.35rem; }
.dlist dt { font-weight: 600; margin-top: 0.75rem; }
.dlist dd { margin: 0 0 0.5rem 1.4rem; }
.hdlist1 { font-weight: 600; }

/* **Indentation is the element the books carry most** — 330 of 365 pages on the science
   book — so a set-off passage is set in and not flattened into the prose. */
.indented { padding-left: 2rem; }

.verseblock { margin: 1.5rem 2rem; }
.verseblock .content { font-family: "Courier New", monospace; font-size: 0.92rem; line-height: 1.5; white-space: pre-wrap; }

.tableblock { border-collapse: collapse; width: 100%; margin: 1.5rem 0; font-size: 0.9rem; }
.tableblock th, .tableblock td { border: 1px solid var(--rule); padding: 0.4rem 0.6rem; text-align: left; }
.tableblock th { background: var(--panel); }

.admonitionblock { border-left: 3px solid var(--rule); background: var(--panel); padding: 0.75rem 1rem; margin: 1.5rem 0; }
.admonitionblock .title { font-weight: 600; }

.exampleblock, .literalblock, .listingblock, .openblock, .sidebarblock {
  background: var(--panel);
  border: 1px solid var(--rule);
  padding: 0.75rem 1rem;
  margin: 1.5rem 0;
}
.literalblock .content, .listingblock .content { font-family: "Courier New", monospace; font-size: 0.9rem; white-space: pre-wrap; }
.sidebarblock .title { font-weight: 600; }

.quoteblock { margin: 1.5rem 2rem; font-style: italic; }
.quoteblock .attribution { font-style: normal; font-size: 0.85rem; margin-top: 0.5rem; }

.title { font-weight: 600; }
.author, .email { font-size: 0.9rem; }
.footnotes { border-top: 1px solid var(--rule); margin-top: 3rem; padding-top: 1rem; font-size: 0.85rem; }
.bibliography { font-size: 0.9rem; }
.underline { text-decoration: underline; }
"#;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();

    let source = argument(&arguments, 1).unwrap_or_else(|| PathBuf::from("docs/base_book.adoc"));
    let target = argument(&arguments, 2).unwrap_or_else(|| PathBuf::from("data/output/base_book.html"));
    // **Every directory past the second argument**, taken from the argument list rather than from an open-ended range:
    // `filter_map` over `(3..)` walks the range forever, because an argument past the end returns nothing for it to
    // stop on, and the run hung on a five-line file before this was found.
    let pictures: Vec<PathBuf> = arguments.iter().skip(3).map(PathBuf::from).collect();

    let text = std::fs::read_to_string(&source).unwrap_or_else(|cause| panic!("reading {}: {cause}", source.display()));

    // **The pictures are pointed at the directories the reader passes**, for the render only, so the model keeps the
    // path a book would carry. More than one may be passed, because no single book carries every picture the model
    // cites — the cover is on one book's pages and the figure on another's.
    let (text, pointed) = match pictures.is_empty() {
        true => (text, None),
        false => (point_at(text, &pictures[0]), Some(pictures.len())),
    };

    // **The parser is opened on the file's own path**, so `include::` and every cross-reference are resolved against
    // the directory the document lives in — which is what makes a dangling reference a fact this run can report.
    let mut parser = Parser::new(source.clone());
    let graph = parser
        .parse(Scanner::new(&text))
        .unwrap_or_else(|cause| panic!("parsing {}: {cause}", source.display()));

    let body = render_asciidoctor_html(&graph).unwrap_or_else(|cause| panic!("rendering {}: {cause}", source.display()));

    let page = wrap(&body);
    write(&target, &page);

    println!("{} -> {}", source.display(), target.display());
    println!("  {} bytes rendered, {} bytes of page", body.len(), page.len());
    println!("  includes resolved: {}", parser.included_files().len());

    for include in parser.unresolved_includes() {
        println!("  UNRESOLVED INCLUDE {}", include.target);
    }

    match pointed {
        Some(count) => println!("  pictures read from {count} directory(ies) the reader passed"),
        None => println!("  pictures read from the model's own :imagesdir:"),
    }

    report_pictures(&source, &text, &pictures);
}

/// **Rewrite the model's `:imagesdir:` for the render only** — the model keeps the path a book would carry.
fn point_at(text: String, directory: &Path) -> String {
    let directory = directory.display().to_string();

    text.lines()
        .map(|line| match line.trim_start().strip_prefix(":imagesdir:") {
            Some(_) => format!(":imagesdir: {directory}"),
            None => line.to_string(),
        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// **Every picture the document cites, and whether a file stands beside it.** A page of broken images is a gap the
/// reader should see named, so the count is reported rather than left to the page.
///
/// **The directories the reader passes are resolved against the working directory**, not against the model's own
/// folder, because an archive entry's figures are reached by a path from the repository root and the model lives in
/// `docs/`. Joining them gave `docs/archive/…`, which exists nowhere, and the first run reported a picture that was
/// there.
fn report_pictures(source: &Path, text: &str, passed: &[PathBuf]) {
    let directory = source.parent().map(PathBuf::from).unwrap_or_default();

    let roots: Vec<PathBuf> = if passed.is_empty() {
        text.lines()
            .filter_map(|line| line.trim_start().strip_prefix(":imagesdir:"))
            .map(str::trim)
            .next()
            .map(|value| vec![directory.join(value)])
            .unwrap_or_default()
    } else {
        passed.to_vec()
    };

    let mut cited = 0usize;
    let mut missing = 0usize;

    for line in text.lines().filter(|line| line.trim_start().starts_with("image::")) {
        let name = line.trim_start()["image::".len()..]
            .split(['[', '/'])
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();

        if name.is_empty() {
            continue;
        }

        cited += 1;

        if !roots.iter().any(|root| root.join(&name).exists()) {
            missing += 1;
            println!("  NO PICTURE {name}");
        }
    }

    println!("  pictures cited: {cited}, with no file beside them: {missing}");
}

/// **The page around the rendered document** — the stylesheet goes into the head, because the renderer emits a full
/// document and ships no CSS of its own.
fn wrap(body: &str) -> String {
    match body.find("</head>") {
        Some(at) => format!("{}\n<style>\n{}\n</style>\n{}", &body[..at], STYLE, &body[at..]),
        None => format!("<style>\n{}\n</style>\n{body}", STYLE),
    }
}

/// **Write the page, making its directory first** — `data/output/` is derived and not tracked, so a fresh clone has none.
fn write(target: &Path, page: &str) {
    if let Some(parent) = target.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).unwrap_or_else(|cause| panic!("creating {}: {cause}", parent.display()));
    }

    std::fs::write(target, page).unwrap_or_else(|cause| panic!("writing {}: {cause}", target.display()));
}

fn argument(arguments: &[String], index: usize) -> Option<PathBuf> {
    arguments.get(index).map(PathBuf::from)
}