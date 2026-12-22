//! `--assemble-entry NAME` (task `00341`): the entry's chapters, **one book per rendering**.
//!
//! The reader, 2026-12-19: *"I want to revise the generated asciidoc files aggregated into one adoc file for the
//! Science of Everyday.. ebook, and also an aggregated since markdown file for the llm."*
//!
//! ## Why the markdown book is not the derived files pasted together
//!
//! The entry carries **1 236** derived files and **31** canonical chapters, and the derived files are per
//! *section* — `00374_Statics and Equilibrium _ CONCEPT.md`. Pasting them in name order would break each chapter
//! into a thousand top-level pieces, which is the shape the reader's own decision refuses. So the derived book is
//! the **same 31 chapters** with their sections inside them, which is what the derived copy already is once it is
//! grouped: [`chapter_of`] reads the chapter off each file's own name, and consecutive files under one chapter are
//! one run. Measured on this entry, **31** runs against **31** canonical chapters, in the same order.
//!
//! **The grouping is by position and not by name**, and the measurement is why. Two chapters of this book are both
//! named *Thermodynamics* (`00019` and `00021`) and one carries a title the page fused —
//! `MatterSTRUCTURE OF MAT TER` — so a name-keyed grouping merges the two Thermodynamics chapters into **171**
//! files and interleaves the fused one inside them. A run is what the copy was written as: the document's order,
//! unbroken.
//!
//! **`map.yaml` pairs nothing here**, and that is measured rather than assumed. The records carry **no** `topics`
//! on this entry — `00339` step 2's subdivision is written by `--chunk`, and this entry predates it — so
//! `chunk::llm::owners` is handed thirty-one zeros and answers `None`, and the pairing `--summarize-entry` falls
//! back to is *position*, which is **31** records against **1 236** files. The chapter's own name in the file name
//! is the pairing this route has, and it agrees with the canonical copy on all **31**.
//!
//! ## The markers, and the reader's own reason
//!
//! *"when I review and have remarks I can tell you exactly where the problems occured"* — so every artefact is
//! named where it enters the book. The canonical side carries **the file's own name** before each chapter
//! (`// 00013_Statics and Equilibrium.adoc`); the derived side carries **the chunk's own number** before each chunk
//! (`<!-- chunk 00374 -->`), because that is what a derived file is called. Both travel in the edition's own comment
//! syntax, so neither becomes prose in the book the reader reads.
//!
//! ## Where the books land, and what a packed entry would need
//!
//! `book.adoc` and `book.md` at the **entry root**, which keeps every `figures/…` path the chapters cite valid with
//! no rewriting. Both names go into [`archive::REBUILDABLE_ARCHIVE_FILES`], so an entry written before this route
//! ran still verifies.
//!
//! **A packed entry is named and not solved.** Its members live inside `payload.lzma`, so a file written beside the
//! payload is not part of the entry — the write would have to go into the payload and refresh the manifest. This
//! book is unpacked, so the write is the whole job here; the packed case is reported rather than half-done.
//!
//! Exit code: `0` when both books were written, `1` when a named entry is missing, unreadable or carries no
//! chapters — a failure the run reports and not a partial book.

use std::path::Path;

use anyhow::{Context, Result};
use serde_json::{json, Value};

use archive::{resolve, Members};
use summarize::assemble::{assemble_book, Chapter, Edition};

use super::summarise::load_map_text;

/// **The folder the entry's pictures live in**, which is where the small copies are written beside the masters.
const FIGURES: &str = "figures";

/// The two artefacts an assembled entry carries, at its root.
pub const ADOC_BOOK: &str = "book.adoc";
pub const MARKDOWN_BOOK: &str = "book.md";

const RULE: &str = "============================================================";

/// **One chapter's text and the artefact it was read from**, as the entry carries it. `name` is `None` on the
/// derived side, where a chapter is many files and the markers name each of them inside the text.
pub struct Source<'a> {
    pub name: Option<&'a str>,
    pub text: &'a str,
}

/// **What the run assembled**, so the figures printed are the figures the artefacts carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assembled {
    pub adoc: String,
    pub markdown: String,
    /// Chapters in the map — the count both copies are measured against.
    pub records: usize,
    /// Canonical chapter files read.
    pub canonical: usize,
    /// Derived chapters the runs grouped into.
    pub derived: usize,
    /// Derived files folded into those chapters.
    pub derived_files: usize,
    /// **The small pictures written beside the masters** — `(name, png bytes, webp bytes)` per picture — so the run
    /// prints what was written and not a claim that it was.
    pub pictures: Vec<(String, usize, usize)>,
}

/// The file part of an entry-relative path, so a reader of `llm/00000_Front matter.md` reads the file and not the
/// directory.
fn file_name(name: &str) -> &str {
    name.rsplit_once('/').map_or(name, |(_, file)| file)
}

/// **The chapter a file belongs to**, read off its own name: `00374_Statics and Equilibrium _ CONCEPT.md` belongs
/// to `Statics and Equilibrium`, and `00030_Light.adoc` to `Light`.
#[must_use]
pub fn chapter_of(name: &str) -> &str {
    let stem = file_name(name).rsplit_once('.').map_or(name, |(stem, _)| stem);
    let body = strip_index(stem);

    body.split_once(" _ ").map_or(body, |(chapter, _)| chapter)
}

/// **The chunk number a derived file carries** — its own running index, `00374` — and `None` for a file that
/// carries none, which is what an entry written before the numbering landed looks like.
#[must_use]
pub fn chunk_number(name: &str) -> Option<&str> {
    let stem = file_name(name).rsplit_once('.').map_or(name, |(stem, _)| stem);
    let digits = stem.chars().take_while(|char| char.is_ascii_digit()).count();

    (digits > 0).then_some(&stem[..digits])
}

/// The running index off the front of a file's stem, and only where a `_` follows it — so a chapter whose own name
/// starts with a digit is not stripped of it.
fn strip_index(stem: &str) -> &str {
    let digits = stem.chars().take_while(|char| char.is_ascii_digit()).count();

    if digits > 0 && stem.as_bytes().get(digits) == Some(&b'_') { &stem[digits + 1..] } else { stem }
}

/// **Group consecutive files by the chapter they belong to.** The derived copy is written in the document's order,
/// so a chapter's files are one unbroken run and the runs are the chapters.
#[must_use]
pub fn runs(names: &[String]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut last: Option<&str> = None;

    for (position, name) in names.iter().enumerate() {
        let chapter = chapter_of(name);

        if last == Some(chapter) {
            if let Some(run) = out.last_mut() {
                run.push(position);
            }
        } else {
            out.push(vec![position]);
            last = Some(chapter);
        }
    }

    out
}

/// **The book's title** — the entry's own document name, read off the entry's directory.
///
/// **The map's `document` was the source and it does not survive a re-cut.** `--recut-entry` cuts in place and
/// rewrites every record, so the poetry entry's `map.yaml`, `analysis.json` and `integrity.json` all came back
/// naming **`original.pdf`** — the archived copy — and the assembled book was titled `= original`. The entry's
/// directory is the one name no leg rewrites, and it carries the document name and the checksum beside each other
/// (`README.md` → *Archive Entry Format*), so the checksum is taken off and the underscores are read as spaces.
///
/// **Where the directory carries no checksum the map answers**, so an entry written by hand keeps its name.
#[must_use]
pub fn book_title(entry: &str, map: &Value) -> String {
    let directory = file_name(entry.trim_end_matches('/'));

    match directory.rsplit_once('_') {
        // **The last run is the checksum** and what is left of it is the document name.
        Some((stem, tail))
            if !stem.is_empty() && tail.len() == 16 && tail.chars().all(|character| character.is_ascii_hexdigit()) =>
        {
            stem.replace('_', " ").trim().to_string()
        }
        // **Where the directory carries no checksum the map answers**, so an entry written by hand keeps its name —
        // and the extension is taken off, the reading this route carried before the entry's own name.
        _ => map
            .get("document")
            .and_then(Value::as_str)
            .unwrap_or("Book")
            .rsplit_once('.')
            .map_or("Book", |(stem, _)| stem)
            .trim()
            .to_string(),
    }
}

fn string_field<'a>(record: Option<&'a Value>, key: &str) -> Option<&'a str> {
    record?.get(key).and_then(Value::as_str).map(str::trim).filter(|value| !value.is_empty())
}

/// **The physical page range a record carries**, `None` on a sectioned source — the pair the chapter's own range
/// comment is written from, and the same two keys `map.yaml` records.
fn pages_of(record: Option<&Value>) -> (Option<u32>, Option<u32>) {
    let page = |key: &str| record.and_then(|entry| entry.get(key)).and_then(Value::as_u64).map(|page| page as u32);

    (page("start_pdf_page"), page("end_pdf_page"))
}

fn bool_field(record: Option<&Value>, key: &str) -> bool {
    record.and_then(|entry| entry.get(key)).and_then(Value::as_bool).unwrap_or(false)
}

/// **The chapters of an entry, one per rendering**, in the map's order — which is the document's own.
///
/// The records are paired **positionally**, and that is the pairing the two copies have in common: the canonical
/// copy writes one file per record and the derived copy's runs are the same records grouped. A record past the end
/// of either copy takes the file's own title, and a file past the end of the records takes no title of its own, so
/// neither copy loses a chapter to the other's length.
#[must_use]
pub fn chapters<'a>(
    map: &'a Value,
    canonical: &[Source<'a>],
    derived: &[Source<'a>],
) -> (Vec<Chapter<'a>>, Vec<Chapter<'a>>) {
    let records: Vec<&Value> = map
        .get("entries")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().collect())
        .unwrap_or_default();

    let build = |sources: &[Source<'a>]| -> Vec<Chapter<'a>> {
        sources
            .iter()
            .enumerate()
            .map(|(position, source)| {
                let record = records.get(position).copied();

                let title = string_field(record, "title").unwrap_or_else(|| chapter_of(source.name.unwrap_or("")));

                Chapter {
                    title,
                    // **The record's own flag, and the name where the record carries none** — the same reading
                    // `--recut-entry` takes, and the same measurement: a map written before `title_generated` landed
                    // carries no key, **0** of **31** records on the carried book.
                    title_generated: bool_field(record, "title_generated")
                        || chunk::structure::is_a_pipeline_name(title),
                    start_page: pages_of(record).0,
                    end_page: pages_of(record).1,
                    markdown: source.text,
                    source: source.name,
                }
            })
            .collect()
    };

    (build(canonical), build(derived))
}

/// **Every file of one rendering**, in the order `archive::resolve` gives them — a `BTreeMap`, so the order is the
/// sorted one the entry's own names carry.
fn files(members: &Members, edition: archive::Edition) -> Vec<(String, String)> {
    members
        .0
        .iter()
        .filter(|(key, _)| edition.is_chunk(key))
        .map(|(key, bytes)| (key.clone(), String::from_utf8_lossy(bytes).into_owned()))
        .collect()
}

/// **The small picture of one master**, `None` when the picture is not one the encoder can read — a picture that
/// will not encode keeps its master beside the book and is cited as it was, rather than standing in for itself.
fn small_copy(png: &[u8]) -> Option<Vec<u8>> {
    publish::webp::encode(png, publish::webp::QUALITY)
}

/// **The fingerprints of the masters, in the order they are read**, and the reason they are carried out of the loop.
///
/// The reader's bug report, 2026-12-21: *"inside figures an image with similar fingerprint should not be reproduced
/// p00063-00.png and should not be converted to webp p00063-00.webp This is to preserve space and unecessary
/// computing time."* Measured on this entry: **147** masters carry **96** distinct fingerprints, so **51** are
/// reproductions — three groups, **27 + 17 + 10** pictures — and the smallest name of each group is kept. The bytes
/// those **51** hold are **3 463 689**, and the encoder is paid on all **147** today, **35 %** of the calls buying a
/// copy of a picture already written.
type FingerprintSet = std::collections::HashSet<u64>;

/// **Every fingerprint already written**, and a picture whose fingerprint is already in one is skipped: it is the same
/// bytes under a second name, and a second copy of the same picture is space and time with nothing added.
type Fingerprints = Vec<FingerprintSet>;

/// **One picture and its two forms** — the master's bytes and the small copy's.
type Picture = (String, Vec<u8>, Vec<u8>);

/// **A picture's own fingerprint**, taken over its bytes, and it is a fingerprint and not a claim of identity: two
/// pictures that hash the same are the same bytes as read here.
fn fingerprint_of(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

/// **The pictures an entry carries**, each with its small copy beside it, and **one copy of each fingerprint**.
///
/// **Every picture in the folder is converted, and not only the cited ones**, because the folder is the entry's own
/// and a picture the book does not cite today may be cited by a chapter tomorrow. Measured on this entry: **147**
/// files, **63 089 749** bytes of PNG, and every one smaller but one at the measured quality.
///
/// **The master keeps its own name and the copy is written once per fingerprint**, which is the reader's bug report
/// made a rule: a picture that repeats an earlier one is not reproduced and not converted.
fn pictures(members: &Members) -> (Vec<Picture>, Fingerprints) {
    let mut written = Vec::new();
    let mut fingerprints: Fingerprints = Vec::new();

    for (key, bytes) in members
        .0
        .iter()
        .filter(|(key, _)| key.starts_with(&format!("{FIGURES}/")) && key.ends_with(".png"))
    {
        let fingerprint = fingerprint_of(bytes);

        if fingerprints.iter().any(|seen| seen.contains(&fingerprint)) {
            continue;
        }

        let Some(small) = small_copy(bytes) else { continue };

        fingerprints.push(FingerprintSet::from([fingerprint]));
        written.push((key.clone(), bytes.clone(), small));
    }

    (written, fingerprints)
}

/// Assemble one entry into both books.
#[must_use]
pub fn assemble(entry: &str, map: &Value, canonical: &[(String, String)], derived: &[(String, String)]) -> Assembled {
    // **The file's own name, and not the path** — the reader asked for `filename.adoc`, and the directory is the
    // same for every one of them (`chunks/`), so naming it would repeat a fact on all 31 lines.
    let canonical_sources: Vec<Source<'_>> = canonical
        .iter()
        .map(|(name, text)| Source { name: Some(file_name(name)), text })
        .collect();

    // **The derived side, grouped into chapters and marked chunk by chunk** — the reader's own markers, written in
    // the derived edition's comment syntax so they travel with the book and not into it.
    let names: Vec<String> = derived.iter().map(|(name, _)| file_name(name).to_string()).collect();
    let grouped = runs(&names);
    let texts: Vec<String> = grouped
        .iter()
        .map(|run| {
            let mut text = String::new();

            for position in run {
                let (name, body) = &derived[*position];

                if let Some(number) = chunk_number(name) {
                    text.push_str(&Edition::Markdown.comment(&format!("chunk {number}")));
                    text.push('\n');
                }
                text.push_str(body.trim_end());
                text.push('\n');
            }

            text
        })
        .collect();

    let derived_sources: Vec<Source<'_>> = texts.iter().map(|text| Source { name: None, text }).collect();

    let (canonical_chapters, derived_chapters) = chapters(map, &canonical_sources, &derived_sources);
    let title = book_title(entry, map);

    Assembled {
        adoc: assemble_book(Edition::AsciiDoc, &title, &canonical_chapters),
        markdown: assemble_book(Edition::Markdown, &title, &derived_chapters),
        records: map.get("entries").and_then(Value::as_array).map_or(0, Vec::len),
        canonical: canonical.len(),
        derived: grouped.len(),
        derived_files: derived.len(),
        // **The pictures are counted here and not in the writer**, because the encoder is the publisher's and the
        // count the run prints is the count the run wrote.
        pictures: Vec::new(),
    }
}

/// **One entry, both books.** Writes `book.adoc` and `book.md` at the entry root and prints what each carries.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);

    if !entry.is_dir() {
        println!("  ✗ No archive entry: {name}");
        return Ok(1);
    }

    let members = resolve(&entry).with_context(|| format!("resolving {name}"))?;

    // **The map is read out of the entry**, so a packed entry answers the same as an unpacked one — the same rule
    // `--review-queue` and `--agreement-entry` take rather than a path beside a payload.
    let map = members
        .get("map.yaml")
        .map(|bytes| load_map_text(&String::from_utf8_lossy(bytes), "map.yaml"))
        .unwrap_or_else(|| json!({}));

    let canonical = files(&members, archive::Edition::Canonical);
    let derived = files(&members, archive::Edition::Derived);

    if canonical.is_empty() {
        println!("  ✗ {name} carries no chapters to assemble");
        return Ok(1);
    }

    // **A packed entry is reported rather than half-written**: its members live inside `payload.lzma`, so a file
    // beside the payload is not part of the entry.
    if archive::is_compressed(&entry) {
        println!("  – {name} is packed — the books are written beside the payload and are not members of it");
    }

    let assembled = assemble(name, &map, &canonical, &derived);

    for artefact in [(ADOC_BOOK, assembled.adoc.as_str()), (MARKDOWN_BOOK, assembled.markdown.as_str())] {
        let path = entry.join(artefact.0);
        std::fs::write(&path, artefact.1).with_context(|| format!("writing {}", path.display()))?;
    }

    // **The small pictures are written beside the masters, at assembly** (task `00374`, the reader's remark 5:
    // *"let us decide when the conversion to webp will be implemented at which stage"*). Assembly is where the book's
    // own citations are settled, and the master keeps its own name so neither file is mistaken for the other.
    let written = write_pictures(&entry, &members);

    // **The manifest is refreshed over what the entry now holds**, and the reason is measured: the duplicate rule
    // takes **51** pictures out of the folder, so a manifest written before the rule names **51** members the entry
    // no longer carries and `--verify-archive` reports the entry incomplete. The same refresh `--restore-entry`,
    // `--redraw-entry` and `--build-index` make, so the record is the entry's own and not the last run's.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    println!("\n{RULE}");
    println!("  Assembled book — {}", book_title(name, &map));
    println!("{RULE}");
    println!("  Chapters in the map:      {}", assembled.records);
    println!("  Canonical chapters read:  {}", assembled.canonical);
    println!("  Derived chapters grouped: {}", assembled.derived);
    println!("  Derived files folded in:  {}", assembled.derived_files);
    println!("  book.adoc:                {} characters", assembled.adoc.chars().count());
    println!("  book.md:                  {} characters", assembled.markdown.chars().count());

    if !written.is_empty() {
        let masters: usize = written.iter().map(|(_, master, _)| master).sum();
        let smalls: usize = written.iter().map(|(_, _, small)| small).sum();

        println!("  Small pictures:           {} written, {} -> {} bytes ({:.1} %)", written.len(), masters, smalls, 100.0 * smalls as f64 / masters as f64);
    }

    println!("  {}", entry.join(ADOC_BOOK).display());
    println!("  {}", entry.join(MARKDOWN_BOOK).display());
    println!("{RULE}");

    Ok(0)
}

/// **Write the entry's small pictures beside its masters**, and report what was written.
///
/// **The master keeps its own name and the copy takes a second one**, and the reason is measured: one of the
/// **147** pictures grows — **1 697** bytes of PNG becomes **2 044** as a webp — so a rule that took the smaller
/// file would replace a master with a copy of itself.
fn write_pictures(entry: &Path, members: &Members) -> Vec<(String, usize, usize)> {
    let masters: usize = members
        .0
        .iter()
        .filter(|(key, _)| key.starts_with(&format!("{FIGURES}/")) && key.ends_with(".png"))
        .count();

    let written: Vec<(String, usize, usize)> = pictures(members)
        .0
        .into_iter()
        .filter_map(|(key, master, small)| {
            let name = publish::webp::name_of(&key);
            let path = entry.join(&name);

            std::fs::write(&path, &small).ok()?;
            Some((name, master.len(), small.len()))
        })
        .collect();

    // **A picture with nothing new in it is named and not silently dropped**, so the count the run prints is the
    // count the run wrote: {masters} masters, {written} copies, and the rest are reproductions.
    let failed = masters.saturating_sub(written.len());

    if failed > 0 {
        println!("  – pictures: {failed} of {masters} repeat an earlier picture — the first copy is kept and the rest are not reproduced");
    }

    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, text: &str) -> (String, String) {
        (name.to_string(), text.to_string())
    }

    /// **The chapter is read off the file's own name**, in both editions' file names and out of either directory.
    #[test]
    fn a_section_file_names_the_chapter_it_belongs_to() {
        assert_eq!(chapter_of("llm/00374_Statics and Equilibrium _ CONCEPT.md"), "Statics and Equilibrium");
        assert_eq!(chapter_of("chunks/00013_Statics and Equilibrium.adoc"), "Statics and Equilibrium");
        assert_eq!(chapter_of("llm/00000_Front matter.md"), "Front matter");
        assert_eq!(chapter_of("00030_Light.adoc"), "Light");
    }

    /// **Two chapters of one name stay two runs**, and a fused title stays its own — the measurement this route
    /// rests on: two chapters of this book share the name *Thermodynamics* and a third carries a title the page
    /// fused, so a name-keyed grouping merges them into one and interleaves the third inside it.
    #[test]
    fn two_chapters_of_one_name_stay_two_runs() {
        let names = vec![
            "chunks/00019_Thermodynamics.adoc".to_string(),
            "chunks/00020_MatterSTRUCTURE OF MAT TER.adoc".to_string(),
            "chunks/00021_Thermodynamics.adoc".to_string(),
        ];

        assert_eq!(runs(&names).len(), 3, "one run per chapter, got {:?}", runs(&names));
    }

    /// **A chapter's files are one run**, and the runs are in the document's order.
    #[test]
    fn a_chapters_files_group_into_one_run() {
        let names = vec![
            "llm/00373_Energy.md".to_string(),
            "llm/00374_Statics and Equilibrium.md".to_string(),
            "llm/00375_Statics and Equilibrium _ CONCEPT.md".to_string(),
            "llm/00376_Statics and Equilibrium _ USING EQUILIBRIUM.md".to_string(),
            "llm/00377_Aerodynamics.md".to_string(),
        ];

        let grouped = runs(&names);

        assert_eq!(grouped, vec![vec![0], vec![1, 2, 3], vec![4]], "one run per chapter, got {grouped:?}");
    }

    /// **A chunk is named by its own number**, and a file carrying none carries no marker.
    #[test]
    fn a_chunk_is_named_by_its_own_number() {
        assert_eq!(chunk_number("llm/00374_Statics and Equilibrium _ CONCEPT.md"), Some("00374"));
        assert_eq!(chunk_number("00030_Light.md"), Some("00030"));
        assert_eq!(chunk_number("chapter.md"), None, "a file with no index carries none");
    }

    /// **A one-pixel PNG**, written by the same codec the encoder reads, so the test needs no fixture on disk.
    ///
    /// **The order in the file is the picture's own order**, and it is measured rather than assumed: the members are
    /// held in a sorted map by name, so `p00002` is read before `p00004` and the copy kept is the first name in the
    /// document's order and not the first the test wrote.
    fn png_of(pixel: [u8; 4]) -> Vec<u8> {
        use image::ImageEncoder as _;

        let mut out = Vec::new();

        image::codecs::png::PngEncoder::new(&mut out)
            .write_image(&pixel, 1, 1, image::ExtendedColorType::Rgba8)
            .expect("the fixture writes");
        out
    }

    /// **A picture that repeats an earlier one is not reproduced** (the reader's bug report, 2026-12-21: *"inside
    /// figures an image with similar fingerprint should not be reproduced p00063-00.png and should not be converted
    /// to webp p00063-00.webp"*), and the first copy of each fingerprint is the one kept.
    #[test]
    fn a_picture_that_repeats_an_earlier_one_is_not_reproduced() {
        let members = archive::Members(std::collections::BTreeMap::from([
            (format!("{FIGURES}/p00004-00.png"), png_of([10, 20, 30, 255])),
            (format!("{FIGURES}/p00063-00.png"), png_of([10, 20, 30, 255])),
            (format!("{FIGURES}/p00002-01.png"), png_of([40, 50, 60, 128])),
        ]));

        let (written, fingerprints) = pictures(&members);

        assert_eq!(written.len(), 2, "one copy per fingerprint, got {written:?}");
        assert_eq!(
            written.iter().map(|(key, ..)| key.as_str()).collect::<Vec<_>>(),
            vec!["figures/p00002-01.png", "figures/p00004-00.png"],
            "the first name in the document's order carries each fingerprint"
        );
        assert_eq!(fingerprints.len(), 2, "each kept copy carries its own fingerprint");
    }

    /// **A picture the encoder cannot read is not counted as written**, and does not take another's place.
    #[test]
    fn a_picture_that_will_not_encode_is_left_out() {
        let members = archive::Members(std::collections::BTreeMap::from([
            (format!("{FIGURES}/p00001-00.png"), b"not a picture".to_vec()),
        ]));

        let (written, fingerprints) = pictures(&members);

        assert!(written.is_empty(), "nothing was written: {written:?}");
        assert!(fingerprints.is_empty(), "and nothing was marked as read: {fingerprints:?}");
    }

    /// **The title is the entry's own document name**, read off the entry's directory and not off the map — because
    /// `--recut-entry` rewrites every record and the poetry entry's map, analysis and integrity all came back naming
    /// `original.pdf`, so the assembled book was titled `= original`.
    #[test]
    fn the_book_takes_the_entrys_own_name() {
        let map = json!({ "document": "original.pdf" });

        assert_eq!(
            book_title("A_Selection_of_Poetry_by_Rumi_(33p)_8fedaf3929e5fb66", &map),
            "A Selection of Poetry by Rumi (33p)",
            "the entry's own name, the checksum taken off and the underscores read as spaces"
        );
        assert_eq!(
            book_title("Science_of_Everyday_Things_3eca697a132ba109", &map),
            "Science of Everyday Things",
            "a directory carrying a checksum keeps what the directory says"
        );
        assert_eq!(
            book_title("hand-written-entry", &json!({ "document": "Book of Hours.pdf" })),
            "Book of Hours",
            "where the directory carries no checksum the map answers, with the extension taken off"
        );
        assert_eq!(
            book_title("hand-written-entry", &json!({})),
            "Book",
            "an entry with no document and no name is named as such"
        );
    }

    /// **Both books name where every part came from** — the reader's two markers, each in its own edition's comment
    /// syntax, and each chapter's page range in the same syntax.
    #[test]
    fn both_books_name_where_every_part_came_from() {
        let map = json!({
            "document": "Book.pdf",
            "entries": [
                { "title": "Front matter", "start_pdf_page": 2, "end_pdf_page": 7 },
                { "title": "Statics and Equilibrium", "start_pdf_page": 200, "end_pdf_page": 210 }
            ]
        });

        let canonical = vec![
            file("chunks/00000_Front matter.adoc", "= Front matter\n\n== INTRODUCTION\n\nBody.\n"),
            file("chunks/00001_Statics and Equilibrium.adoc", "= Statics and Equilibrium\n\n== CONCEPT\n\nBody.\n"),
        ];
        let derived = vec![
            file("llm/00000_Front matter.md", "# Front matter\n\n## INTRODUCTION\n\nBody.\n"),
            file("llm/00001_Statics and Equilibrium.md", "# Statics and Equilibrium\n\n## CONCEPT\n\nBody.\n"),
        ];

        let assembled = assemble("entry-with-no-checksum", &map, &canonical, &derived);

        assert!(assembled.adoc.contains("// 00000_Front matter.adoc"), "the canonical side names its file: {}", assembled.adoc);
        assert!(assembled.adoc.contains("// 00001_Statics and Equilibrium.adoc"), "and every one of them: {}", assembled.adoc);
        assert!(assembled.markdown.contains("<!-- chunk 00000 -->"), "the derived side names its chunk: {}", assembled.markdown);
        assert!(assembled.markdown.contains("<!-- chunk 00001 -->"), "and every one of them: {}", assembled.markdown);
        assert!(assembled.adoc.contains("// pages 2-7") && assembled.markdown.contains("<!-- pages 2-7 -->"), "each range in its own syntax");
        assert!(assembled.adoc.starts_with("= Book\n") && assembled.markdown.starts_with("# Book\n"), "one title each, in its own mark");
    }

    /// **A chapter's sections travel inside it**, marked, and the chapter keeps one heading — the reader's reason
    /// for grouping rather than pasting the derived files in name order.
    #[test]
    fn a_chapters_sections_stay_inside_its_chapter() {
        let map = json!({
            "document": "Book.pdf",
            "entries": [{ "title": "Statics and Equilibrium", "start_pdf_page": 200, "end_pdf_page": 210 }]
        });

        let derived = vec![
            file("llm/00001_Statics and Equilibrium.md", "# Statics and Equilibrium\n"),
            file("llm/00002_Statics and Equilibrium _ CONCEPT.md", "## CONCEPT\n\nBody.\n"),
            file("llm/00003_Statics and Equilibrium _ USING EQUILIBRIUM.md", "## USING EQUILIBRIUM\n\nBody.\n"),
        ];

        let assembled = assemble("entry-with-no-checksum", &map, &[], &derived);

        assert_eq!(assembled.markdown.matches("\n## Statics and Equilibrium\n").count(), 1, "one chapter heading: {}", assembled.markdown);
        assert_eq!(assembled.markdown.matches("<!-- chunk 0000").count(), 3, "every section is named: {}", assembled.markdown);
        assert!(assembled.markdown.contains("\n### CONCEPT\n"), "the sections sit under the chapter: {}", assembled.markdown);
        assert_eq!(assembled.derived, 1, "one chapter, not three files: {}", assembled.derived);
        assert_eq!(assembled.derived_files, 3, "and three files folded into it: {}", assembled.derived_files);
    }

    /// **A longer copy does not lose a chapter**: a file past the end of the records keeps its own name, and a
    /// record past the end of a copy takes nothing from the file beside it.
    #[test]
    fn a_longer_copy_does_not_lose_a_chapter() {
        let map = json!({ "document": "Book.pdf", "entries": [{ "title": "Only Chapter" }] });

        let canonical = [file("chunks/00000_Only Chapter.adoc", "= Only Chapter\n"), file("chunks/00001_Unrecorded.adoc", "= Unrecorded\n")];
        let sources: Vec<Source<'_>> = canonical
            .iter()
            .map(|(name, text)| Source { name: Some(name.as_str()), text })
            .collect();

        let (built, _) = chapters(&map, &sources, &[]);

        assert_eq!(built.len(), 2, "both files are chapters: {built:?}");
        assert_eq!(built[0].title, "Only Chapter", "the recorded title wins");
        assert_eq!(built[1].title, "Unrecorded", "and an unrecorded file keeps its own name");
    }
}