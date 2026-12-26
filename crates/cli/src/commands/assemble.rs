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
//! ## The summary edition, and why it is arranged and not generated
//!
//! `00293` step 4 is the last of the assembly: the per-chapter summaries in one edition, **one section per
//! chapter**, each grounded in the chapter it belongs to. The route takes the entry's own
//! `summaries/summary.json`, whose `chapter_summaries` list carries the chapter's name, the prose the summarising
//! run wrote for it, the artefact that prose came from and the chapter's page range — and pairs it against
//! `map.yaml` **positionally**, the same pairing [`chapters`] takes. Measured on the one entry that carries both
//! artefacts: **24** summaries against **24** records, in the same order, the same name on every record.
//!
//! **Nothing here asks the model anything.** The prose is the summarising run's and this route only arranges it, so
//! an entry whose summarising leg has not run gets both books and a named absence for the third, rather than a run
//! that costs **2 h 50 m** to answer a question the entry already answers.
//!
//! **The count is the map's and not the summaries'.** The verification is one section per chapter, so a chapter the
//! summarising run did not reach still stands — its heading, its page range, and no prose under it — and the run
//! reports how many there are instead of dropping it.
//!
//! Exit code: `0` when both books were written, `1` when a named entry is missing, unreadable or carries no
//! chapters — a failure the run reports and not a partial book. The summary edition does not hold the books back:
//! an entry with no summaries still gets both of them.

use std::path::Path;

use anyhow::{Context, Result};
use serde_json::{json, Value};

use archive::{resolve, Members};
use extract::engine::{pictures, upscale::{model_path, Upscaler}};
use summarize::assemble::{assemble_book, assemble_summaries, Chapter, Edition};

use super::summarise::load_map_text;

/// **The folder the entry's pictures live in**, which is where the small copies are written beside the masters.
const FIGURES: &str = "figures";

/// **The entry's own record that the picture leg has run**, in the place the entry's other records live — `_Summary.md`
/// and `_Polished.md` beside it — and derived by the same rule, so an entry written before the leg ran verifies without
/// it. The reader's ruling, 2026-12-24: *"mark the entry so the leg runs once."*
const PICTURE_LEG: &str = "_Picture_leg.md";

/// **The revision of the route the mark claims** (task `00404`, the reader, 2026-12-25: *"images are not enhanced as we
/// have pre-defined, tested and set … PDF output images in the ebook have green borders"*).
///
/// **A claim with no version in it holds the pictures still.** The leg ran over *Science of Everyday Things* at
/// **20:43** on 2026-12-24, the upscaler's plane fix landed at **22:30** and the approved route at **23:25** the same
/// night, so the mark written at **23:28** sealed pictures an earlier route produced and no later assembly could reach
/// them — measured this day on those very files: **6 986** green pixels on `p00002-01.webp`, **264** on
/// `p00003-01.webp`, **7 254** over six. **Revision 1** is the route before the plane fix; **revision 2** is the one
/// that feeds three planes and runs both sharpen passes.
///
/// **Revision 3 encodes losslessly** (task `00411`, the reader, 2026-12-26: *"Then make it lossless."*). Revision 2's
/// own mark sealed pictures the **lossy writer** produced, and that writer — `image-webp`'s pure-Rust VP8 one, not
/// libwebp — paints a green frame on the last rows and columns: **3 408** green pixels on `p00029-00` against **0** in
/// the same picture's own leg output, and **116 of 154** plates carrying it across the library. The leg cannot be
/// re-encoded without re-running, because `00404` took the masters out, so the revision has to move for the new
/// encoder to reach anything already on disk.
const PICTURE_ROUTE_REVISION: u32 = 3;

/// **What the mark says**, and it is a **record and not an explanation**: one fact about this entry, which is how many
/// of its pictures went through the leg.
///
/// **The algorithm is not written here** (task `00405`, the reader, 2026-12-24: *"why is there a document under the
/// archive talking about algorithm? The user who will use cruncher will need to know that you think?"*). **The mark is
/// read for its presence alone** — `is_file` in the run above — so nothing ever reads its content, and the prose that sat
/// in it had already drifted: the string in this file and the file on disk were not the same text, so a re-run would have
/// overwritten one with the other without either being wrong. **The route is written down once**, in `docs/GLOSSARY.md`
/// → *picture leg* and `docs/base_book_rules.md` → *Pictures*, which is where a reader looks it up — and the user of the
/// tool meets the pictures and the two documents, not the entry's flag.
fn picture_leg_record(taken: usize, revision: u32) -> String {
    format!(
        "<!-- _Picture_leg.md: revision {revision} — the picture leg ran over {taken} of this entry's pictures, by the route at revision {revision}. A second assembly by the same route leaves them alone; a different one runs the leg again. The route itself is written down in docs/GLOSSARY.md under picture leg. -->\n"
    )
}

/// **The revision a written mark claims**, and `None` where the mark names none or is not this record's shape.
///
/// **A mark with no revision in it is a mark from before the version**, and it must not hold the leg still: the two
/// pictures the reader reported on were produced by the route before the plane fix and sealed by a mark written at
/// **23:28** on 2026-12-24, so nothing after that could reach them. Reading the number is what lets the leg run again
/// on those entries, and the number is a fact in the record and not a second file (task `00404`).
fn claimed_revision(text: &str) -> Option<u32> {
    let head = text.trim_start().trim_start_matches("<!--").trim_start();
    if !head.starts_with("_Picture_leg.md:") {
        return None;
    }
    let mut words = head.split_whitespace().skip(1);
    while let (Some(label), Some(value)) = (words.next(), words.next()) {
        if label.trim_start_matches(':').eq_ignore_ascii_case("revision") {
            return value.trim_start_matches(':').parse::<u32>().ok();
        }
    }
    None
}

/// The two artefacts an assembled entry carries, at its root.
pub const ADOC_BOOK: &str = "book.adoc";
pub const MARKDOWN_BOOK: &str = "book.md";

/// **The summary edition**, beside the two books at the entry root (task `00293`, step 4) — one section per chapter,
/// each carrying that chapter's own summary. **One name per rendering**, the same pair `book.adoc` and `book.md`
/// carry, because the entry holds one book per rendering and the summary edition is a book of the same shape.
pub const CANONICAL_SUMMARIES: &str = "book-summaries.adoc";
pub const DERIVED_SUMMARIES: &str = "book-summaries.md";

/// **Where the entry's per-chapter summaries live** — the pair `--summarize-entry` publishes into `summaries/`.
const SUMMARY_JSON: &str = "summaries/summary.json";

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
    /// **The chapters the reader's editions are published from**, owned, `(title, text)` per chapter, on the
    /// **canonical** side.
    ///
    /// **The canonical copy and not the reading copy** (the reader, 2026-12-24: *"the asciidoc, epub, and PDF must
    /// resembled the original ebook as far as preserves meaning, so the picture and caption stay on them"*), and the
    /// measurement is why it matters: the reading copy carries **0** picture citations against the canonical copy's
    /// **92**, so an ebook built from it held **96** picture files and **0** image tags while the printed edition,
    /// already converted from the canonical copy, held **184** image objects over the same **96** pictures.
    ///
    /// **The chapters come from the map's own pairing and not from a split of the finished book**, and the measurement
    /// is why: splitting `book.md` on its level-two headings returns **33** against the **31** chapters the map
    /// carries, so a split would publish two chapters the book does not have. [`chapters`] pairs the records
    /// positionally, which is the pairing the two copies have in common.
    pub chapters: Vec<(String, String)>,
}

/// The file part of an entry-relative path, so a reader of `chunks_md/00000_Front matter.md` reads the file and not the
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

/// **One chapter's summary as the entry carries it** — the fields `summaries/summary.json` puts in its
/// `chapter_summaries` list, and the only ones the summary edition needs: the chapter's name, the prose the
/// summarising run wrote for it, the artefact that prose was written from, and the chapter's page range.
///
/// **Every field is optional**, because the list is the summariser's and not the map's: an entry written before a
/// field landed carries no key for it, and a chapter the run did not reach carries no prose at all. The edition
/// takes what is there and reports what is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Summary<'a> {
    pub title: Option<&'a str>,
    pub text: Option<&'a str>,
    pub source: Option<&'a str>,
    pub start_page: Option<u32>,
    pub end_page: Option<u32>,
}

/// **Read the entry's per-chapter summaries**, in the order the entry holds them.
#[must_use]
pub fn chapter_summaries(summaries: &Value) -> Vec<Summary<'_>> {
    summaries
        .get("chapter_summaries")
        .and_then(Value::as_array)
        .map(|records| {
            records
                .iter()
                .map(|record| {
                    let (start_page, end_page) = pages_of(Some(record));

                    Summary {
                        title: string_field(Some(record), "title"),
                        text: string_field(Some(record), "summary"),
                        source: string_field(Some(record), "chunk_file"),
                        start_page,
                        end_page,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// **The chapters of the summary edition** — one per chapter of the map, each carrying that chapter's own summary
/// under that chapter's own heading.
///
/// **The pairing is the same positional one [`chapters`] takes**, and it is measured rather than assumed: on the one
/// entry that carries both artefacts, the summary records and the map records are **24** against **24**, in the same
/// order, with the same name on every record. A name-keyed pairing would be the second one and would have to answer
/// two chapters of one name, which this book already has.
///
/// **The count is the map's and not the summaries'** — the verification is *one section per chapter*, so a chapter
/// the summarising run did not reach still stands, carrying its heading and its page range and no prose under it,
/// and the run reports how many there are rather than dropping it.
#[must_use]
pub fn summary_chapters<'a>(map: &'a Value, summaries: &[Summary<'a>]) -> Vec<Chapter<'a>> {
    let records: Vec<&Value> = map
        .get("entries")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().collect())
        .unwrap_or_default();

    records
        .iter()
        .copied()
        .enumerate()
        .map(|(position, record)| {
            let summary = summaries.get(position);
            let title = string_field(Some(record), "title")
                .or_else(|| summary.and_then(|summary| summary.title))
                .unwrap_or_default();

            Chapter {
                title,
                title_generated: bool_field(Some(record), "title_generated") || chunk::structure::is_a_pipeline_name(title),
                start_page: pages_of(Some(record)).0,
                end_page: pages_of(Some(record)).1,
                markdown: summary.and_then(|summary| summary.text).unwrap_or_default(),
                source: summary.and_then(|summary| summary.source),
            }
        })
        .collect()
}

/// **What the entry's summaries give the assembly**, and the three states an entry can be in are reported
/// distinctly rather than collapsed into one line — a missing artefact, an unreadable one and a written one are
/// three different things to the reader.
pub enum Summaries {
    /// The entry carries no `summaries/summary.json`, so there is nothing to arrange.
    Absent,
    /// It carries one that does not parse.
    Unreadable(String),
    /// One section per chapter, in both renderings, and the count of chapters the run did not reach.
    Edition { canonical: String, derived: String, sections: usize, unsummarised: usize },
}

/// **The summary edition**, or the reason there is none — the same assembly the two books take, over the per-chapter
/// summaries the entry already carries.
///
/// **Arranged, never generated** (`00293` step 4): the prose is the summarising run's, and this route puts it in the
/// document's order under the chapters it belongs to, with each chapter's page range and the artefact it came from.
/// Nothing here asks the model anything.
#[must_use]
pub fn summary_edition(entry: &str, map: &Value, members: &Members) -> Summaries {
    let Some(bytes) = members.get(SUMMARY_JSON) else { return Summaries::Absent };

    let Ok(document) = serde_json::from_slice::<Value>(bytes) else {
        return Summaries::Unreadable(SUMMARY_JSON.to_string());
    };

    let chapters = summary_chapters(map, &chapter_summaries(&document));

    if chapters.is_empty() {
        // **The map carries no chapters, so the edition would be a title and nothing else** — the same emptiness the
        // two books refuse, and the same report.
        return Summaries::Absent;
    }

    let title = book_title(entry, map);

    Summaries::Edition {
        canonical: assemble_summaries(Edition::AsciiDoc, &title, &chapters),
        derived: assemble_summaries(Edition::Markdown, &title, &chapters),
        sections: chapters.len(),
        unsummarised: chapters.iter().filter(|chapter| chapter.markdown.trim().is_empty()).count(),
    }
}

/// **Every file of one rendering**, in the order `archive::resolve` gives them — a `BTreeMap`, so the order is the
/// sorted one the entry's own names carry.
///
/// **Public because the publisher reads it** (`00368`): a second copy of the reading would be a second copy of the
/// order, and the two would drift the first time one was extended.
#[must_use]
pub fn files(members: &Members, edition: archive::Edition) -> Vec<(String, String)> {
    members
        .0
        .iter()
        .filter(|(key, _)| edition.is_chunk(key))
        .map(|(key, bytes)| (key.clone(), String::from_utf8_lossy(bytes).into_owned()))
        .collect()
}

/// **The small picture of one master**, `None` when the picture is not one the encoder can read — a picture that
/// will not encode keeps its master beside the book and is cited as it was, rather than standing in for itself.
///
/// **Losslessly** (task `00411`, the reader, 2026-12-26: *"Then make it lossless."*) — the lossy writer this replaces
/// painted a green frame on the last rows and columns of **116 of 154** plates, and the cost of the route that does
/// not is **3.4×** the bytes, measured over the **96** plates of the reference book.
fn small_copy(png: &[u8]) -> Option<Vec<u8>> {
    publish::webp::encode(png)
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
///
/// **A reproduction keeps no master either** (task `00411`). Its bytes are the same picture already written under the
/// group's smallest name, so leaving its master on disk stores the same image twice — measured on this entry after a
/// re-cut: **51** of **147** plates are reproductions and **55** masters were left standing across two entries,
/// against the reader's *"no more storing of images other than the webp"* (`00404`). The second value is the list of
/// those keys, and the caller removes them.
fn pictures(members: &Members) -> (Vec<Picture>, Vec<String>) {
    let mut written = Vec::new();
    let mut reproductions = Vec::new();
    let mut fingerprints: Fingerprints = Vec::new();

    for (key, bytes) in members
        .0
        .iter()
        .filter(|(key, _)| key.starts_with(&format!("{FIGURES}/")) && key.ends_with(".png"))
    {
        let fingerprint = fingerprint_of(bytes);

        if fingerprints.iter().any(|seen| seen.contains(&fingerprint)) {
            reproductions.push(key.clone());
            continue;
        }

        let Some(small) = small_copy(bytes) else { continue };

        fingerprints.push(FingerprintSet::from([fingerprint]));
        written.push((key.clone(), bytes.clone(), small));
    }

    (written, reproductions)
}

/// Assemble one entry into both books.
#[must_use]
pub fn assemble(entry: &str, map: &Value, canonical: &[(String, String)], derived: &[(String, String)]) -> Assembled {
    // **The file's own name, and not the path** — the reader asked for `filename.adoc`, and the directory is the
    // same for every one of them (`chunks_adoc/`), so naming it would repeat a fact on all 31 lines.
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
        // **The canonical side**, for the reason the field carries: the reader's editions take the picture and the
        // caption from it and the reading copy carries no picture citation at all.
        chapters: canonical_chapters
            .iter()
            .map(|chapter| (chapter.title.to_string(), chapter.markdown.to_string()))
            .collect(),
    }
}

/// **One entry, both books.** Writes `book.adoc` and `book.md` at the entry root and prints what each carries.
///
/// `--assemble-entry NAME | all` (`00341`) — **`all` runs this leg once per live entry**, the same reading
/// `--edition-entry` and `--check-entry` take. Measured: `--assemble-entry all` answered `✗ No archive entry: all`, so
/// the six books had to be assembled by naming each one in turn from a shell loop.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let targets: Vec<String> = if name == "all" {
        archive::live_entries(archive_dir)
            .into_iter()
            .filter_map(|path| path.file_name().map(|file| file.to_string_lossy().into_owned()))
            .collect()
    } else {
        vec![name.to_string()]
    };

    let mut failed = 0;
    for entry_name in &targets {
        failed += run_entry(archive_dir, entry_name)?;
    }

    Ok(if failed > 0 { 1 } else { 0 })
}

/// **One entry, assembled.** The body of the leg, so `all` runs the same code per entry rather than a copy of it.
fn run_entry(archive_dir: &Path, name: &str) -> Result<i32> {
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

    // **The summary edition is written beside the books and does not hold them back** (task `00293`, step 4): an
    // entry whose summarising leg has not run yet still gets both books, and the run says which of the three states
    // it found rather than failing on a missing artefact.
    let summaries = match summary_edition(name, &map, &members) {
        Summaries::Absent => {
            println!("  – no {SUMMARY_JSON} in this entry — the summary edition is not written");
            None
        }
        Summaries::Unreadable(what) => {
            println!("  – {what} does not parse — the summary edition is not written");
            None
        }
        Summaries::Edition { canonical, derived, sections, unsummarised } => {
            for artefact in [(CANONICAL_SUMMARIES, canonical.as_str()), (DERIVED_SUMMARIES, derived.as_str())] {
                let path = entry.join(artefact.0);
                std::fs::write(&path, artefact.1).with_context(|| format!("writing {}", path.display()))?;
            }

            Some((canonical, derived, sections, unsummarised))
        }
    };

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

    if let Some((canonical, derived, sections, unsummarised)) = &summaries {
        // **The column is padded, and not typed out** — the summary edition's own names are longer than the books'
        // and a hand-typed pad leaves the figures off the line the reader reads down.
        println!("  {:<26}{}", "Summary sections:", sections);
        println!("  {:<26}{} characters", format!("{CANONICAL_SUMMARIES}:"), canonical.chars().count());
        println!("  {:<26}{} characters", format!("{DERIVED_SUMMARIES}:"), derived.chars().count());

        if *unsummarised > 0 {
            println!("  {:<26}{}", "Chapters with no summary:", unsummarised);
        }
    }

    if !written.is_empty() {
        let masters: usize = written.iter().map(|(_, master, _)| master).sum();
        let smalls: usize = written.iter().map(|(_, _, small)| small).sum();

        println!("  Small pictures:           {} written, {} -> {} bytes ({:.1} %)", written.len(), masters, smalls, 100.0 * smalls as f64 / masters as f64);
    }

    println!("  {}", entry.join(ADOC_BOOK).display());
    println!("  {}", entry.join(MARKDOWN_BOOK).display());

    if summaries.is_some() {
        println!("  {}", entry.join(CANONICAL_SUMMARIES).display());
        println!("  {}", entry.join(DERIVED_SUMMARIES).display());
    }

    println!("{RULE}");

    Ok(0)
}

/// **Write the entry's pictures through the leg, and the small copies beside them**, and report what was written.
///
/// **The rendition is the only picture the entry keeps** (task `00404`, the reader, 2026-12-24: *"no more storing of
/// images other than the webp that will be used for the asciidoc, epub and pdf"*), so the master is removed once the
/// copy exists — and a reproduction's master goes with it (task `00411`), because the same picture a second time is
/// not a copy of itself.
///
/// **The leg runs before the copy is encoded**, because the book cites the rendition — `image::p00002-01.webp[figure,
/// 2483, 1031]` — so the picture the reader reads is the one the leg produced and not the page's own bitmap
/// (task `00326`, round 7). The reader's order, and every step of it is in `pictures::enhance`: scan for blur, sharpen
/// at the strength the scan asks for, realesrgan ×4, resize back to the picture's own pixel size, sharpen again, and
/// then the WebP **losslessly** (`publish::webp::encode`, task `00411`) — the lossy writer this route replaced painted
/// a green frame on the last rows and columns of **116 of 154** plates.
fn write_pictures(entry: &Path, members: &Members) -> Vec<(String, usize, usize)> {
    let masters: usize = members
        .0
        .iter()
        .filter(|(key, _)| key.starts_with(&format!("{FIGURES}/")) && key.ends_with(".png"))
        .count();

    // **The leg runs once per route** — the reader's ruling, 2026-12-24: *"mark the entry so the leg runs once."* The
    // restoration is one pass, and a second assembly would otherwise run the leg over pictures the leg has already been
    // through, sharpening a picture that has already been sharpened. The mark is the entry's own record and is derived,
    // so an entry written before the leg ran verifies without it and the leg runs again on one. **And the mark has to
    // name the route it claims** (task `00404`): a mark written by an earlier route holds pictures that earlier route
    // produced, which is exactly the pair the reader reported on — **6 986** and **264** green pixels on two files whose
    // mark was written after the plane fix had landed.
    let marked = std::fs::read_to_string(entry.join(PICTURE_LEG))
        .ok()
        .and_then(|record| claimed_revision(&record))
        .is_some_and(|revision| revision == PICTURE_ROUTE_REVISION);

    // **One session for the whole run**, because loading the model is the expensive part. A run with no weights on disk
    // carries the pictures as they came and **names the variable rather than stopping**: `00282` stops a PDF with no
    // Pdfium because that is the stage which *reads* the document, and the leg is an enhancement the book is complete
    // without.
    let mut upscaler = if marked {
        None
    } else {
        match Upscaler::load(&model_path()) {
            Ok(session) => Some(session),
            Err(cause) => {
                println!("  – pictures: {cause}");
                None
            }
        }
    };

    let mut taken = 0usize;

    let (plates, reproductions) = pictures(members);

    // **A reproduction takes no master with it** (task `00411`): the picture it repeats is already on disk under the
    // group's smallest name, so its own master is the same image stored twice.
    for key in &reproductions {
        std::fs::remove_file(entry.join(key)).ok();
    }

    let written: Vec<(String, usize, usize)> = plates
        .into_iter()
        .filter_map(|(key, master, _)| {
            let bytes = match upscaler.as_mut() {
                Some(session) => {
                    taken += 1;
                    pictures::enhance(&master, session).ok().map(|outcome| outcome.bytes)
                }
                None => Some(master.clone()),
            }?;

            // **The rendition is the picture** (task `00404`, the reader, 2026-12-24: *"no more storing of images
            // other than the webp that will be used for the asciidoc, epub and pdf"*). The master is **not** written
            // back beside it: the archived original is the source the master can always be re-made from, and the
            // citation names the rendition (`chunk::figures::PICTURE_EXTENSION`), so both ends agree on one file.
            //
            // **A picture the encoder cannot read keeps what is already on disk**, because `?` leaves before the
            // removal — the master is not taken out of an entry whose rendition failed, and the run reports the count.
            let small = small_copy(&bytes)?;
            let name = publish::webp::name_of(&key);

            std::fs::write(entry.join(&name), &small).ok()?;
            std::fs::remove_file(entry.join(&key)).ok();

            Some((name, bytes.len(), small.len()))
        })
        .collect();

    // **A picture with nothing new in it is named and not silently dropped**, so the count the run prints is the
    // count the run wrote: {masters} plates read, {written} renditions written, {reproductions} of them reproductions
    // whose master is taken out, and the rest ones the encoder could not read — a plate with no rendition keeps what
    // is on disk.
    let unreadable = masters.saturating_sub(written.len() + reproductions.len());

    if unreadable > 0 {
        println!("  – pictures: {unreadable} of {masters} carry no new rendition — the encoder could not read them, and the master stays");
    }

    if marked {
        println!("  – pictures: this entry has been through the picture leg — the leg runs once and the pictures are left alone");
    } else if taken > 0 {
        println!("  – pictures: {taken} through the picture leg — scanned, sharpened, upscaled 4×, resized back and sharpened again");

        // **The mark is written after the run**, so an entry whose leg failed leaves no claim that it ran.
        std::fs::write(entry.join(PICTURE_LEG), picture_leg_record(taken, PICTURE_ROUTE_REVISION)).ok();
    }

    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, text: &str) -> (String, String) {
        (name.to_string(), text.to_string())
    }

    /// **The mark carries the entry's own count and points at the route**, and the algorithm is not in it — the reader,
    /// 2026-12-24: *"why is there a document under the archive talking about algorithm?"* The mark is read for its
    /// presence alone, so its content is a record and nothing else.
    #[test]
    fn the_picture_leg_mark_carries_the_count_and_not_the_algorithm() {
        let record = picture_leg_record(96, PICTURE_ROUTE_REVISION);

        assert!(record.contains("96"), "the record names how many pictures the leg ran over: {record}");
        assert!(record.contains("docs/GLOSSARY.md"), "the record points at where the route is written down");
        assert!(
            !record.contains("residual") && !record.contains("95th"),
            "the algorithm is not restated in the mark: {record}"
        );
    }

    /// **A mark written by an earlier route does not hold the leg still** (task `00404`). The two pictures the reader
    /// reported on — **6 986** and **264** green pixels — sit under marks that name no route, so the read has to answer
    /// `None` on them and let the leg run again. The marks below are the three files on disk, copied as they read.
    #[test]
    fn a_mark_naming_no_route_lets_the_picture_leg_run_again() {
        assert_eq!(claimed_revision(&picture_leg_record(96, 2)), Some(2), "this route's own mark reads back");
        assert_eq!(
            claimed_revision("<!-- _Picture_leg.md: every picture in figures/ has been through the picture leg — scanned for blur, sharpened at the strength the scan asked for, upscaled 4×, resized back to its own pixel size and sharpened again. The leg runs once per entry, so a second assembly leaves the pictures alone. -->\n"),
            None,
            "a mark carrying no route reads back as none"
        );
        assert_eq!(
            claimed_revision("<!-- _Picture_leg.md: the picture leg ran over 96 of this entry's pictures — scanned for blur, sharpened, upscaled 4×, resized back to their own size, sharpened again. A second assembly leaves them alone. The route itself is written down in docs/GLOSSARY.md under picture leg. -->\n"),
            None,
            "the count is not a revision, and 96 in prose is not read as one"
        );
        assert_eq!(claimed_revision("not a mark"), None, "and any file that is not the record at all");
    }

    /// **The chapter is read off the file's own name**, in both editions' file names and out of either directory.
    #[test]
    fn a_section_file_names_the_chapter_it_belongs_to() {
        assert_eq!(chapter_of("chunks_md/00374_Statics and Equilibrium _ CONCEPT.md"), "Statics and Equilibrium");
        assert_eq!(chapter_of("chunks_adoc/00013_Statics and Equilibrium.adoc"), "Statics and Equilibrium");
        assert_eq!(chapter_of("chunks_md/00000_Front matter.md"), "Front matter");
        assert_eq!(chapter_of("00030_Light.adoc"), "Light");
    }

    /// **Two chapters of one name stay two runs**, and a fused title stays its own — the measurement this route
    /// rests on: two chapters of this book share the name *Thermodynamics* and a third carries a title the page
    /// fused, so a name-keyed grouping merges them into one and interleaves the third inside it.
    #[test]
    fn two_chapters_of_one_name_stay_two_runs() {
        let names = vec![
            "chunks_adoc/00019_Thermodynamics.adoc".to_string(),
            "chunks_adoc/00020_MatterSTRUCTURE OF MAT TER.adoc".to_string(),
            "chunks_adoc/00021_Thermodynamics.adoc".to_string(),
        ];

        assert_eq!(runs(&names).len(), 3, "one run per chapter, got {:?}", runs(&names));
    }

    /// **A chapter's files are one run**, and the runs are in the document's order.
    #[test]
    fn a_chapters_files_group_into_one_run() {
        let names = vec![
            "chunks_md/00373_Energy.md".to_string(),
            "chunks_md/00374_Statics and Equilibrium.md".to_string(),
            "chunks_md/00375_Statics and Equilibrium _ CONCEPT.md".to_string(),
            "chunks_md/00376_Statics and Equilibrium _ USING EQUILIBRIUM.md".to_string(),
            "chunks_md/00377_Aerodynamics.md".to_string(),
        ];

        let grouped = runs(&names);

        assert_eq!(grouped, vec![vec![0], vec![1, 2, 3], vec![4]], "one run per chapter, got {grouped:?}");
    }

    /// **A chunk is named by its own number**, and a file carrying none carries no marker.
    #[test]
    fn a_chunk_is_named_by_its_own_number() {
        assert_eq!(chunk_number("chunks_md/00374_Statics and Equilibrium _ CONCEPT.md"), Some("00374"));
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

        let (written, reproductions) = pictures(&members);

        assert_eq!(written.len(), 2, "one copy per fingerprint, got {written:?}");
        assert_eq!(
            written.iter().map(|(key, ..)| key.as_str()).collect::<Vec<_>>(),
            vec!["figures/p00002-01.png", "figures/p00004-00.png"],
            "the first name in the document's order carries each fingerprint"
        );
        assert_eq!(
            reproductions,
            vec!["figures/p00063-00.png".to_string()],
            "the repeat is named so its master can be taken with it (task 00411)"
        );
    }

    /// **A picture the encoder cannot read is not counted as written**, and does not take another's place.
    #[test]
    fn a_picture_that_will_not_encode_is_left_out() {
        let members = archive::Members(std::collections::BTreeMap::from([
            (format!("{FIGURES}/p00001-00.png"), b"not a picture".to_vec()),
        ]));

        let (written, reproductions) = pictures(&members);

        assert!(written.is_empty(), "nothing was written: {written:?}");
        assert!(
            reproductions.is_empty(),
            "and it is not named a reproduction either: {reproductions:?}"
        );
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
            file("chunks_adoc/00000_Front matter.adoc", "= Front matter\n\n== INTRODUCTION\n\nBody.\n"),
            file("chunks_adoc/00001_Statics and Equilibrium.adoc", "= Statics and Equilibrium\n\n== CONCEPT\n\nBody.\n"),
        ];
        let derived = vec![
            file("chunks_md/00000_Front matter.md", "# Front matter\n\n## INTRODUCTION\n\nBody.\n"),
            file("chunks_md/00001_Statics and Equilibrium.md", "# Statics and Equilibrium\n\n## CONCEPT\n\nBody.\n"),
        ];

        let assembled = assemble("entry-with-no-checksum", &map, &canonical, &derived);

        // **The canonical side names the page range and not the file** (task `00386`, step 3): the file name is the
        // pipeline's own naming, which the reader's ruling puts where that naming belongs — the file name and
        // `map.yaml` — and the range is the book's own traceability, so the range stays and the name goes.
        assert!(assembled.adoc.contains("// pages 2-7"), "the canonical side names its range: {}", assembled.adoc);
        assert!(assembled.adoc.contains("// pages 200-210"), "and every one of them: {}", assembled.adoc);
        assert!(!assembled.adoc.contains("00000_Front matter.adoc"), "the pipeline's own file name is not printed: {}", assembled.adoc);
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
            file("chunks_md/00001_Statics and Equilibrium.md", "# Statics and Equilibrium\n"),
            file("chunks_md/00002_Statics and Equilibrium _ CONCEPT.md", "## CONCEPT\n\nBody.\n"),
            file("chunks_md/00003_Statics and Equilibrium _ USING EQUILIBRIUM.md", "## USING EQUILIBRIUM\n\nBody.\n"),
        ];

        let assembled = assemble("entry-with-no-checksum", &map, &[], &derived);

        assert_eq!(assembled.markdown.matches("\n## Statics and Equilibrium\n").count(), 1, "one chapter heading: {}", assembled.markdown);
        assert_eq!(assembled.markdown.matches("<!-- chunk 0000").count(), 3, "every section is named: {}", assembled.markdown);
        assert!(assembled.markdown.contains("\n### CONCEPT\n"), "the sections sit under the chapter: {}", assembled.markdown);
        assert_eq!(assembled.derived, 1, "one chapter, not three files: {}", assembled.derived);
        assert_eq!(assembled.derived_files, 3, "and three files folded into it: {}", assembled.derived_files);
    }

    /// **The summary records are read out of the entry's own document**, in the order it holds them.
    #[test]
    fn the_summary_records_are_read_in_the_order_the_entry_holds() {
        let document = json!({
            "chapter_summaries": [
                { "title": "Kinematics", "summary": "Motion is summarised here.", "chunk_file": "chunk_001_Kinematics.md", "start_pdf_page": 5, "end_pdf_page": 9 },
                { "title": "Light" }
            ]
        });

        let summaries = chapter_summaries(&document);

        assert_eq!(summaries.len(), 2, "one per record: {summaries:?}");
        assert_eq!(summaries[0].text, Some("Motion is summarised here."), "the prose is the run's own");
        assert_eq!(summaries[0].source, Some("chunk_001_Kinematics.md"), "the artefact it came from");
        assert_eq!((summaries[0].start_page, summaries[0].end_page), (Some(5), Some(9)), "the chapter's range");
        // **Every field is optional**, so a record carrying none answers `None` and not a panic or an empty string.
        assert_eq!(summaries[1].title, Some("Light"), "the name it does carry");
        assert_eq!(summaries[1].text, None, "and nothing else");
        assert_eq!(summaries[1].source, None, "no artefact, no prose, no range");
        assert!(chapter_summaries(&json!({})).is_empty(), "an entry with no summaries carries none");
    }

    /// **One section per chapter, and the count is the map's** (task `00293`, the verification's second line).
    #[test]
    fn every_chapter_of_the_map_carries_a_section() {
        let map = json!({
            "entries": [
                { "title": "Kinematics", "start_pdf_page": 5, "end_pdf_page": 9 },
                { "title": "Light", "start_pdf_page": 10, "end_pdf_page": 14 },
                { "title": "Sound", "start_pdf_page": 15, "end_pdf_page": 20 }
            ]
        });

        let document = json!({
            "chapter_summaries": [
                { "title": "Kinematics", "summary": "Motion.", "chunk_file": "chunk_001.md", "start_pdf_page": 5, "end_pdf_page": 9 },
                { "title": "Light", "summary": "Wavelength.", "chunk_file": "chunk_002.md", "start_pdf_page": 10, "end_pdf_page": 14 }
            ]
        });

        let summaries = chapter_summaries(&document);

        let chapters = summary_chapters(&map, &summaries);

        assert_eq!(chapters.len(), 3, "three chapters in the map, three sections: {chapters:?}");
        assert_eq!(chapters[2].title, "Sound", "the chapter the run did not reach keeps its own name");
        assert_eq!((chapters[2].start_page, chapters[2].end_page), (Some(15), Some(20)), "and its own range");
        assert!(chapters[2].markdown.is_empty(), "and no prose the entry does not carry");
        assert_eq!(chapters[0].source, Some("chunk_001.md"), "the reached chapters carry the artefact they came from");
    }

    /// **The summary edition is written in both renderings, one section per chapter, and every section is grounded
    /// in its chapter** — the chapter's heading, its page range and the artefact its prose came from all stand, in
    /// the edition's own marks.
    #[test]
    fn the_summary_edition_lands_in_both_renderings_and_is_grounded() {
        let map = json!({
            "document": "Book.pdf",
            "entries": [{ "title": "Kinematics", "start_pdf_page": 5, "end_pdf_page": 9 }]
        });

        let members = archive::Members(std::collections::BTreeMap::from([(
            SUMMARY_JSON.to_string(),
            serde_json::to_vec(&json!({
                "chapter_summaries": [{ "title": "Kinematics", "summary": "Motion is summarised here.", "chunk_file": "chunk_001_Kinematics.md", "start_pdf_page": 5, "end_pdf_page": 9 }]
            }))
            .expect("the fixture writes"),
        )]));

        let Summaries::Edition { canonical, derived, sections, unsummarised } = summary_edition("entry-with-no-checksum", &map, &members) else {
            panic!("the entry carries a summary, so an edition is expected: {members:?}");
        };

        assert_eq!(sections, 1, "one section per chapter");
        assert_eq!(unsummarised, 0, "and none of them unsummarised");

        // **The book takes the name the map carries**, the entry's directory having no checksum to read — the same
        // fallback [`book_title`] takes for both books.
        assert!(canonical.starts_with("= Book\n"), "the title once, in the canonical mark: {canonical}");
        assert!(derived.starts_with("# Book\n"), "and in the derived one: {derived}");

        // **The chapter's prose stands under its own heading, and the chapter is not titled twice** — the summary
        // text carries no heading of its own, so nothing above the chapter's own name is a second copy of it.
        assert!(canonical.contains("Motion is summarised here."), "the chapter's own prose stands: {canonical}");
        assert!(derived.contains("Motion is summarised here."), "and in the derived one: {derived}");
        assert_eq!(canonical.matches("\n== Kinematics\n").count(), 1, "one chapter heading: {canonical}");
        assert_eq!(derived.matches("\n## Kinematics\n").count(), 1, "one chapter heading: {derived}");

        assert!(canonical.contains("// pages 5-9"), "the range in the canonical mark: {canonical}");
        // **The source artefact is not printed in either rendering** (task `00386`, step 3) — the file name is the
        // pipeline's own naming and the range is the book's own traceability.
        assert!(!canonical.contains("chunk_001_Kinematics.md"), "the source artefact is not printed: {canonical}");
        assert!(derived.contains("<!-- pages 5-9 -->"), "the range in the derived mark: {derived}");
        assert!(!derived.contains("chunk_001_Kinematics.md"), "and not in the derived one: {derived}");
        assert!(canonical.contains("== Kinematics") && derived.contains("## Kinematics"), "each chapter heads in its own mark");
    }

    /// **An entry with no summaries gets a named absence and not a failure**, and one that does not parse gets its
    /// own line — three states, reported distinctly.
    #[test]
    fn a_missing_summary_artefact_is_reported_and_not_a_failure() {
        let map = json!({ "entries": [{ "title": "Kinematics" }] });

        assert!(matches!(summary_edition("entry", &map, &archive::Members(std::collections::BTreeMap::new())), Summaries::Absent));

        let broken = archive::Members(std::collections::BTreeMap::from([(SUMMARY_JSON.to_string(), b"not json".to_vec())]));

        assert!(matches!(summary_edition("entry", &map, &broken), Summaries::Unreadable(_)));

        // **A map carrying no chapters gives the same absence as no summaries**, because the edition would be a title
        // and nothing else.
        let empty = archive::Members(std::collections::BTreeMap::from([(
            SUMMARY_JSON.to_string(),
            serde_json::to_vec(&json!({ "chapter_summaries": [{ "title": "Kinematics", "summary": "Motion." }] })).expect("writes"),
        )]));

        assert!(matches!(summary_edition("entry", &json!({ "entries": [] }), &empty), Summaries::Absent));
    }

    /// **A longer copy does not lose a chapter**: a file past the end of the records keeps its own name, and a
    /// record past the end of a copy takes nothing from the file beside it.
    #[test]
    fn a_longer_copy_does_not_lose_a_chapter() {
        let map = json!({ "document": "Book.pdf", "entries": [{ "title": "Only Chapter" }] });

        let canonical = [file("chunks_adoc/00000_Only Chapter.adoc", "= Only Chapter\n"), file("chunks_adoc/00001_Unrecorded.adoc", "= Unrecorded\n")];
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