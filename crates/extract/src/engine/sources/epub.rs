//! The EPUB source (task 00249): a zip of XHTML files into sections.
//!
//! The reference is the `.epub` branch of `extract_text_sections`
//! (`_python_scripts/processing/crunch.py`, line 1074), which resolves the package the way an
//! EPUB is meant to be read and then makes one decision about its structure:
//!
//! 1. `META-INF/container.xml` → the root file's `full-path` → the OPF package;
//! 2. the OPF's `manifest` (XHTML/HTML items, by `id`) and `spine` (an ordered list of
//!    `idref`s) → the spine's files, resolved against the OPF's own directory;
//! 3. if at least ten of the spine's files are named `page_<n>.html` and they are at least
//!    three quarters of the spine, the book is a **scan**: one file per source page, with no
//!    article-level structure. Those pages are then grouped into sections of about
//!    `DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS` characters, each carrying `source_range` and the
//!    file names of the pages it covers;
//! 4. otherwise every spine file's markup goes through the HTML leg and the shared tail
//!    groups the records by heading.
//!
//! **What `self._epub_page_groups` is for.** It is not extraction state — it is the flag
//! [`crate::engine::sources::SourceExtraction::epub_page_groups`] carries, and the map leg is
//! its only reader: `create_map_yaml` (line 737) turns a true flag into a
//! `structure_detection` block (`method: epub_source_page_groups`, the target character count)
//! and a warning that the chunks are source-page groups and must not be treated as chapters.
//! So the flag travels with the extraction rather than being recomputed by the map leg, and
//! [`group_target`] is the same value the map leg reports as `target_characters`.
//!
//! Four readings of the reference are reproduced exactly because a parity comparison would
//! find them:
//!
//! - the group test is `len(page_parts) >= 10 and len(page_parts) >= 0.75 * len(spine_parts)`
//!   — a floor of ten **and** a share, so a scan of nine pages falls back to the HTML leg;
//! - `source_locations` names **every** page in the group, including one whose text came out
//!   empty, while the body text carries only the non-empty ones;
//! - an unreadable spine item is **skipped with a warning**, not a failure;
//! - the group's `start_page`/`end_page` stay `null` — the numbers in `source_range` are the
//!   book's own page labels, not physical pages.

use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use regex::Regex;
use roxmltree::{Document, Node};
use zip::result::ZipError;
use zip::ZipArchive;

use crate::error::ExtractError;
use crate::Section;

use super::path;
use super::sections::{assemble, TextRecord};
use super::zipfile;
use super::{failed, html};

const CONTAINER: &str = "META-INF/container.xml";

/// The default the group target floors at — `max(1000, int(env))` in the reference.
const GROUP_FLOOR: usize = 1_000;

/// The environment name the group target comes from, and the default it falls back to.
const GROUP_CHARS_ENV: &str = "DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS";
const GROUP_CHARS_DEFAULT: usize = 8_000;

/// What one EPUB answered with: the sections, the flag the map leg reads, and the warnings
/// the reference prints for the spine items it could not read.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub sections: Vec<Section>,
    /// `self._epub_page_groups` — whether the sections are source-page groups.
    pub page_groups: bool,
    /// `Warning: skipping unreadable EPUB spine item {item}: {exc}` — collected rather than
    /// printed, because the reader has no console and the map leg can carry them.
    pub warnings: Vec<String>,
}

/// The group target, in characters: the environment value, floored at [`GROUP_FLOOR`].
pub fn group_target() -> usize {
    std::env::var(GROUP_CHARS_ENV)
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(GROUP_CHARS_DEFAULT)
        .max(GROUP_FLOOR)
}

/// Read one `.epub` source.
pub fn read(source: &Path) -> Result<Book, ExtractError> {
    let mut archive = zipfile::open(source)
        .map_err(|cause| failed(format!("malformed EPUB (not a zip): {cause}")))?;

    let opf_path = container_rootfile(&mut archive)?;
    let package = read_markup(&mut archive, &opf_path)
        .map_err(|cause| failed(format!("malformed EPUB: OPF package not found at {opf_path}: {cause}")))?;
    let document = Document::parse(&package)
        .map_err(|cause| failed(format!("malformed EPUB OPF: {cause}")))?;
    let (manifest, spine) = package_items(&document);

    let base = path::parent(&opf_path);
    let mut warnings = Vec::new();
    let spine_items = spine_markup(&mut archive, &base, &manifest, &spine, &mut warnings);

    let page_parts = page_parts_of(&spine_items);
    let is_scan = page_parts.len() >= 10 && page_parts.len() * 4 >= spine.len() * 3;

    if is_scan {
        let mut sorted = page_parts;
        sorted.sort_by_key(|part| part.number);
        return Ok(Book { sections: group_pages(&sorted, group_target()), page_groups: true, warnings });
    }

    let records: Vec<TextRecord> =
        spine_items.iter().flat_map(|(_, markup)| html::records(markup)).collect();
    Ok(Book { sections: assemble(&records), page_groups: false, warnings })
}

/// `META-INF/container.xml` → the first element whose tag ends in `rootfile`, and its
/// `full-path`, percent-decoded and cut at the fragment.
fn container_rootfile(archive: &mut ZipArchive<File>) -> Result<String, ExtractError> {
    let markup = read_markup(archive, CONTAINER)
        .map_err(|cause| match cause {
            ZipError::FileNotFound => failed(format!("malformed EPUB: missing {CONTAINER}")),
            other => failed(format!("malformed EPUB: missing {CONTAINER}: {other}")),
        })?;
    let document = Document::parse(&markup)
        .map_err(|cause| failed(format!("malformed EPUB container.xml: {cause}")))?;

    let rootfile = document
        .root_element()
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name().ends_with("rootfile"))
        .ok_or_else(|| failed("malformed EPUB: no rootfile full-path in container.xml"))?;

    rootfile
        .attribute("full-path")
        .filter(|path| !path.is_empty())
        .map(|path| path::unquote(path::without_fragment(path)))
        .ok_or_else(|| failed("malformed EPUB: no rootfile full-path in container.xml"))
}

/// The OPF's manifest (XHTML and HTML items by `id`) and spine (the ordered `idref`s).
///
/// The reference builds the manifest as a dict comprehension, so a repeated `id` keeps the
/// **last** definition; the insertion here does the same. An item with no `media-type` is not
/// in the manifest at all, because `""` contains neither `xhtml` nor ends in `html`.
fn package_items(document: &Document<'_>) -> (HashMap<String, String>, Vec<String>) {
    let mut manifest: HashMap<String, String> = HashMap::new();
    let mut spine: Vec<String> = Vec::new();

    for node in document.root_element().descendants().filter(|node| node.is_element()) {
        let name = node.tag_name().name();
        if name.ends_with("item") {
            let id = attribute(node, "id");
            let href = attribute(node, "href");
            let media_type = node.attribute("media-type").unwrap_or("").to_lowercase();
            if let (Some(id), Some(href)) = (id, href) {
                if media_type.contains("xhtml") || media_type.ends_with("html") {
                    manifest.insert(id, path::unquote(path::without_fragment(&href)));
                }
            }
        } else if name.ends_with("itemref") {
            if let Some(idref) = attribute(node, "idref") {
                spine.push(idref);
            }
        }
    }
    (manifest, spine)
}

/// A non-empty attribute value. The reference tests `x.attrib.get("id")` for truthiness, so an
/// empty string is no value.
fn attribute(node: Node<'_, '_>, name: &str) -> Option<String> {
    node.attribute(name).filter(|value| !value.is_empty()).map(str::to_string)
}

/// One spine file: its resolved member name and its markup. A file the archive does not hold
/// is retried under the manifest's own href — the reference's fallback — and a file neither
/// name reaches is skipped with a warning.
fn spine_markup(
    archive: &mut ZipArchive<File>,
    base: &[String],
    manifest: &HashMap<String, String>,
    spine: &[String],
    warnings: &mut Vec<String>,
) -> Vec<(String, String)> {
    spine
        .iter()
        .filter_map(|idref| manifest.get(idref))
        .filter_map(|href| {
            let item = path::join(base, href);
            read_markup(archive, &item)
                .or_else(|cause| match cause {
                    ZipError::FileNotFound => read_markup(archive, href),
                    other => Err(other),
                })
                .map_err(|cause| {
                    warnings.push(format!("Warning: skipping unreadable EPUB spine item {item}: {cause}"))
                })
                .ok()
                .map(|markup| (item, markup))
        })
        .collect()
}

fn read_markup(archive: &mut ZipArchive<File>, name: &str) -> Result<String, ZipError> {
    zipfile::read_bytes(archive, name).map(|bytes| zipfile::decode(&bytes))
}

/// One source page: its label, the member it came from, and its blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PagePart {
    number: usize,
    item: String,
    blocks: Vec<TextRecord>,
}

/// The scan pattern: `(?:^|/)page_(\d+)\.(?:x?html?)$`, case-insensitive, matched against the
/// resolved member name — so `EPUB/page_3.html` is a page and `page_3.xhtml` is one too.
const PAGE_PATTERN: &str = r"(?i)(?:^|/)page_(\d+)\.(?:x?html?)$";

fn page_parts_of(items: &[(String, String)]) -> Vec<PagePart> {
    let pattern = Regex::new(PAGE_PATTERN).expect("the page pattern is a literal");
    items
        .iter()
        .filter_map(|(item, markup)| {
            pattern.captures(item).and_then(|found| {
                found.get(1)?.as_str().parse::<usize>().ok().map(|number| PagePart {
                    number,
                    item: item.clone(),
                    blocks: html::records(markup),
                })
            })
        })
        .collect()
}

/// Group consecutive source pages into sections of about `target` characters.
///
/// The reference flushes a group when the next page would take it past the target, so the
/// group it flushes keeps the pages it already holds and the overflowing page starts the next
/// one. A group is emitted even when every page in it came out empty — its `content` is then
/// empty and its `source_locations` still names the pages.
fn group_pages(parts: &[PagePart], target: usize) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut group: Vec<&PagePart> = Vec::new();
    let mut characters = 0usize;

    for part in parts {
        let text = page_text(part);
        if !group.is_empty() && characters + text.chars().count() > target {
            sections.push(group_section(&group));
            group.clear();
            characters = 0;
        }
        group.push(part);
        characters += text.chars().count();
    }

    if !group.is_empty() {
        sections.push(group_section(&group));
    }
    sections
}

/// A page's text: its blocks joined the way the grouping code joins them — every record,
/// heading or not, because a page has no headings to keep apart.
fn page_text(part: &PagePart) -> String {
    part.blocks.iter().map(|record| record.value.as_str()).collect::<Vec<_>>().join("\n\n")
}

/// One group as a section, carrying the source range and the page files it covers.
fn group_section(group: &[&PagePart]) -> Section {
    let first = part_number(group.first());
    let last = part_number(group.last());
    let range = format!("{first}-{last}");

    Section {
        title: format!("EPUB source pages {range}"),
        content: group
            .iter()
            .filter(|part| !page_text(part).is_empty())
            .map(|part| format!("[EPUB source page {}; {}]\n{}", part.number, path::file_name(&part.item), page_text(part)))
            .collect::<Vec<_>>()
            .join("\n\n"),
        start_page: None,
        end_page: None,
        level: 0,
        source_range: Some(range),
        // Every page of the group is named here, including one whose text came out empty.
        source_locations: group.iter().map(|part| path::file_name(&part.item)).collect(),
    }
}

fn part_number(part: Option<&&PagePart>) -> i32 {
    part.map(|part| part.number as i32).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// One file in a fixture archive: its member name and its markup.
    type Member = (String, String);

    fn write(name: &str, entries: &[Member]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("cruncher-00249-{name}.epub"));
        let bytes = zipfile::fixture(&entries.iter().map(|(n, body)| (n.as_str(), body.as_bytes())).collect::<Vec<_>>());
        fs::write(&path, bytes).expect("the fixture writes");
        path
    }

    fn container(opf_path: &str) -> String {
        format!(
            r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
               <rootfiles><rootfile full-path="{opf_path}" media-type="application/oebps-package+xml"/></rootfiles>
               </container>"#
        )
    }

    fn package(items: &str, refs: &str) -> String {
        format!(
            r#"<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
               <manifest>{items}</manifest><spine>{refs}</spine></package>"#
        )
    }

    fn item(id: &str, href: &str) -> String {
        format!(r#"<item id="{id}" href="{href}" media-type="application/xhtml+xml"/>"#)
    }

    fn page(number: usize, body: &str) -> Member {
        (format!("EPUB/page_{number}.html"), format!("<html><body><p>{body}</p></body></html>"))
    }

    fn chapter(number: usize) -> Member {
        (
            format!("EPUB/chapter_{number}.html"),
            format!("<html><body><h2>Chapter {number}</h2><p>body {number}</p></body></html>"),
        )
    }

    /// A book built from named members: the container, the OPF over them, and the files.
    /// This is how the four *Encyclopedia Britannica* volumes in the live archive are built —
    /// one XHTML file per source page — so a scan fixture is the same shape.
    fn book(name: &str, pages: usize, chapters: usize) -> PathBuf {
        let mut members: Vec<Member> = vec![
            ("mimetype".to_string(), "application/epub+zip".to_string()),
            (CONTAINER.to_string(), container("EPUB/content.opf")),
            ("EPUB/nav.xhtml".to_string(), chapter(0).1),
        ];
        let mut items = item("nav", "nav.xhtml");
        let mut refs = r#"<itemref idref="nav"/>"#.to_string();

        for number in 0..pages {
            let member = page(number, &format!("page {number} body text"));
            items.push_str(&item(&format!("p{number}"), member.0.trim_start_matches("EPUB/")));
            refs.push_str(&format!(r#"<itemref idref="p{number}"/>"#));
            members.push(member);
        }
        for number in 0..chapters {
            let member = chapter(number);
            items.push_str(&item(&format!("c{number}"), member.0.trim_start_matches("EPUB/")));
            refs.push_str(&format!(r#"<itemref idref="c{number}"/>"#));
            members.push(member);
        }
        members.push(("EPUB/content.opf".to_string(), package(&items, &refs)));
        write(name, &members)
    }

    #[test]
    fn ten_source_pages_are_grouped_and_named_by_their_own_labels() {
        let book = read(&book("scan", 10, 1)).expect("the scan reads");
        assert!(book.page_groups);
        let first = &book.sections[0];
        assert!(first.title.starts_with("EPUB source pages "), "got {}", first.title);
        // The page labels are the book's own, so neither page field is filled.
        assert_eq!(first.start_page, None);
        assert_eq!(first.end_page, None);
        assert!(first.source_range.is_some(), "the group carries a source range");
        assert!(first.content.starts_with("[EPUB source page 0; page_0.html]"), "got {:?}", first.content);
        assert!(first.source_locations.iter().all(|location| location.starts_with("page_")), "got {:#?}", first.source_locations);
    }

    #[test]
    fn nine_source_pages_fall_back_to_the_html_leg() {
        // The floor is ten, so a nine-page scan is read as ordinary XHTML instead.
        let book = read(&book("short", 9, 1)).expect("the scan reads");
        assert!(!book.page_groups);
        assert!(book.sections.iter().all(|section| section.source_range.is_none()));
        assert!(book.sections.iter().any(|section| section.content.contains("page 8 body text")));
    }

    #[test]
    fn a_scan_of_fewer_than_three_quarters_of_the_spine_falls_back() {
        // Ten pages out of a sixteen-item spine is under 0.75, so the pages do not count —
        // and the chapters go through the shared tail as headings.
        let books = read(&book("mixed", 10, 6)).expect("the mixed book reads");
        assert!(!books.page_groups, "10 of 16 is under three quarters");
        assert!(books.sections.iter().any(|section| section.title == "Chapter 0"));
        assert!(books.sections.iter().any(|section| section.content.contains("page 9 body text")));
    }

    #[test]
    fn an_unreadable_spine_item_is_skipped_with_a_warning() {
        let path = std::env::temp_dir().join("cruncher-00249-unreadable.epub");
        let members: Vec<Member> = vec![
            (CONTAINER.to_string(), container("EPUB/content.opf")),
            (
                "EPUB/content.opf".to_string(),
                package(
                    &format!("{}{}", item("a", "gone.html"), item("b", "here.html")),
                    r#"<itemref idref="a"/><itemref idref="b"/>"#,
                ),
            ),
            ("EPUB/here.html".to_string(), "<html><body><p>the readable one</p></body></html>".to_string()),
        ];
        fs::write(&path, zipfile::fixture(&members.iter().map(|(n, b)| (n.as_str(), b.as_bytes())).collect::<Vec<_>>()))
            .expect("the fixture writes");

        let book = read(&path).expect("the book reads around the missing file");
        assert_eq!(book.warnings.len(), 1, "got {:#?}", book.warnings);
        assert!(book.warnings[0].contains("gone.html"), "got {}", book.warnings[0]);
        assert!(book.sections.iter().any(|section| section.content.contains("the readable one")));
    }

    #[test]
    fn a_missing_container_is_a_named_failure() {
        let path = write("no-container", &[("EPUB/content.opf".to_string(), "<package/>".to_string())]);
        let error = read(&path).expect_err("no container is a failure");
        assert!(error.to_string().contains(CONTAINER), "got {error}");
    }

    #[test]
    fn a_container_without_a_rootfile_is_a_named_failure() {
        let path = write("no-rootfile", &[("mimetype".to_string(), "application/epub+zip".to_string()),
                                          (CONTAINER.to_string(), "<container/>".to_string())]);
        let error = read(&path).expect_err("no rootfile is a failure");
        assert!(error.to_string().contains("rootfile"), "got {error}");
    }

    #[test]
    fn a_group_target_is_floored_at_a_thousand_characters() {
        // The same number the map leg reports as `target_characters`.
        assert!(group_target() >= GROUP_FLOOR);
    }

    #[test]
    fn a_page_pattern_takes_the_label_out_of_the_member_name() {
        let parts = page_parts_of(&[
            ("EPUB/page_12.html".to_string(), "<p>a</p>".to_string()),
            ("EPUB/page_13.xhtml".to_string(), "<p>b</p>".to_string()),
            ("EPUB/notice.html".to_string(), "<p>c</p>".to_string()),
        ]);
        assert_eq!(parts.iter().map(|part| part.number).collect::<Vec<_>>(), vec![12, 13]);
    }
}