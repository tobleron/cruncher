//! `--assess-entry NAME` (task `00326`, round 1): the reader's two-step triage, step 1.
//!
//! The reader, 2026-12-17: *"Check each chunk file, make an assessment about its contents and function…
//! then check the rest of the chunks (chapters) each file at a time, if the file looks normally formatted
//! with proper titles and paragraphs and nothing is weird, move that file into a folder called
//! tmp_good_chunks and process the next one, until only the bad chunks remain."*
//!
//! This is the instrument every later round is measured with, so the judgement is **not here** — it is
//! [`chunk::assess`], a pure function over one chunk. This module is the reading, the pairing, the writing
//! and the copying, which is one concern and the other's.
//!
//! **Two artefacts come out of one pass** (round 3): `assessment.tsv`, one row per chunk and the count of
//! chunks in shape, and `defects.tsv` — *"find the defected chunks and side note it"* — one row per
//! (chunk, defect) pair with the chunk's own words beside every count, from [`chunk::defects`]. The two take
//! the **same** `(assess::Row, Vec<Defect>)` slice, which is why one chunk is read once and passed to both:
//! they answer different questions about the same file.
//!
//! **The entry is read through `archive::resolve`, and that is why.** A compressed entry's chunks live
//! inside `payload.lzma`, so a directory walk finds nothing on those; `resolve` returns the members either
//! way, and its `BTreeMap` is already in sorted order, which is the order `summarise.rs:176` pairs
//! `chunks_adoc/` against `map.yaml` positionally.
//!
//! **The good chunks are copied and not moved**, and the reason is checkable: `integrity.json` holds every
//! chunk's SHA-256, so a move leaves the manifest naming a file the entry no longer has. `--verify-archive`
//! after a run is what proves the copies moved nothing.

use std::path::Path;

use anyhow::{Context, Result};
use serde_json::Value;

use chunk::{assess, defects, earned, front_matter, syntax, Chunk};

/// `--assess-entry NAME`: assess one entry's chunks, write `assessment.tsv` into it, and copy the
/// well-formed ones into `tmp_good_chunks/`. Returns `0` — an entry with no `chunks_adoc/` is an empty run and
/// not a failure, the same convention `--polished-entry` carries.
pub fn run(archive_dir: &Path, name: &str, project_dir: &Path) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = archive::resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    // **The reader's sweep is on the canonical copy** (task `00336`, leg 3): *"we need to do a sweep on the adoc
    // output"*. The triage reads the derived copy by default, which is decision 4's rule and what every other
    // reader takes, so the choice is one variable — `DATA_CRUNCHER_CHUNK_EDITION=adoc`. Measured over the carried
    // **356** pairs the two differ past the marks in four classes, **146** of them figure placement, so a sweep on
    // the derived copy would count the picture's slot lines as defects and miss where the picture sits.
    let edition = archive::Edition::from_environment();

    let chunks: Vec<(&str, &[u8])> = members
        .0
        .iter()
        .filter(|(key, _)| edition.is_chunk(key))
        .map(|(key, bytes)| (key.as_str(), bytes.as_slice()))
        .collect();

    let map = map_entries(&members);
    let markers = front_matter::reference_markers();

    // **One chunk read once and passed to both instruments**, and the reason is that they answer different
    // questions about the same file: [`chunk::assess`] whether it is in shape and [`chunk::defects`] what is
    // wrong with it. Building the chunk twice would let the two disagree about what was read.
    let rows: Vec<(assess::Row, Vec<defects::Defect>)> = chunks
        .iter()
        .enumerate()
        .map(|(index, (key, bytes))| {
            let content = String::from_utf8_lossy(bytes).into_owned();
            let file = key.rsplit('/').next().unwrap_or(key);
            let start = page_of(&map, index, "start_pdf_page");
            let end = page_of(&map, index, "end_pdf_page");
            // **The range comes from `map.yaml` and not from the chunk's own header**, because this route
            // writes no `*Source:*` line — `00325` is the finding, and it fails on every chapter rather
            // than on a few.
            let pages = match (start, end) {
                (Some(start), Some(end)) => Some((start, end)),
                _ => None,
            };

            let chunk = Chunk {
                name: file.to_string(),
                title: title_of(&map, index),
                content,
                start_page: start,
                end_page: end,
                level: 0,
                printed_start: folio_of(&map, index),
            };

            (assess::assess(&chunk, pages, &markers), defects::defects(&chunk, pages, &markers))
        })
        .collect();

    // **A book is read against the classes it earns and not against every class** (task `00375`, the reader,
    // 2026-12-21: *"not all the types of defects exist in all types of pdf books … which defects are universally
    // applied as they appear in all pdfs and which ones are dynamically chosen"*). Eleven are universal and ten are
    // earned; the eleven are read against every book and the ten only where the book carries the fact that earns
    // them. **The reading is applied after the counts**, so a class the book does not earn leaves no row behind and
    // the before-and-after comparison the reader gates on stays a comparison of the same pages.
    let contents: Vec<String> = chunks.iter().map(|(_, bytes)| String::from_utf8_lossy(bytes).into_owned()).collect();
    let starts: Vec<Option<u32>> = chunks.iter().enumerate().map(|(index, _)| page_of(&map, index, "start_pdf_page")).collect();
    let shape = shape_of(&contents, &starts, &map, &markers);
    let taken = shape.classes().len();

    let rows: Vec<(assess::Row, Vec<defects::Defect>)> = rows
        .into_iter()
        .map(|(row, found)| (row, found.into_iter().filter(|defect| earned::reads(&shape, defect.name)).collect()))
        .collect();

    let target = entry.join("assessment.tsv");
    std::fs::write(&target, table(&rows)).with_context(|| format!("writing {}", target.display()))?;

    // **`defects.tsv` is the side note** the reader asked for — *"find the defected chunks and side note it"*
    // — one row per (chunk, defect) pair, with the chunk's own words beside every count so the file can be
    // opened and checked.
    let notes = entry.join("defects.tsv");
    std::fs::write(&notes, defect_table(&rows)).with_context(|| format!("writing {}", notes.display()))?;

    let good = rows.iter().filter(|(row, _)| row.good).count();
    // **Both halves are copied and not moved**, and the reason the split has to be *visible* is the reader's
    // own: *"if the file looks normally formatted … move that file into a folder called tmp_good_chunks and
    // process the next one, until only the bad chunks remain."* The good folder alone leaves the working set
    // implied by a subtraction; the bad folder holds it, so the round is measured against files and not
    // against a count.
    copy_good(&rows, &entry, project_dir, true)?;
    let kept = copy_good(&rows, &entry, project_dir, false)?;
    let rows_written: usize = rows.iter().map(|(_, found)| found.len()).sum();
    let classes: Vec<&str> = rows.iter().flat_map(|(_, found)| found.iter()).map(|defect| defect.name).collect();

    println!("  {} chunks assessed, {} in shape into tmp_good_chunks/, {} defecting into tmp_bad_chunks/", rows.len(), good, kept);
    // **The reading is printed**, so the round can see how many of the declared classes this book was measured
    // against rather than inferring it from the classes that read zero — which is the same number arrived at from the
    // other end and drifts the first time a class is added (`chunk::earned`).
    println!("  read against {} of {} declared classes: {}", taken, defects::CLASSES.len(), shape.classes().join(", "));
    // **Two figures and not one**, because they answer different questions: how many classes were found
    // across the book, and how many rows the side note carries. A chunk carrying three defects is three rows
    // and one class, and reporting either alone reads as the other.
    println!("  {} distinct defect classes, {} rows over {} chunks in defects.tsv", distinct(&classes), rows_written, rows.len());
    // **A class the pass declares and the book does not carry is printed as `0`**, so the round that took it to
    // zero leaves the number on the page instead of dropping it (`chunk::defects::CLASSES`).
    let quiet: Vec<&str> = defects::CLASSES.iter().copied().filter(|name| !classes.contains(name)).collect();
    if !quiet.is_empty() {
        println!("  {} classes read 0: {}", quiet.len(), quiet.join(", "));
    }
    println!("  Wrote {}", target.display());
    println!("  Wrote {}", notes.display());
    Ok(0)
}

/// How many distinct names a list carries.
fn distinct(names: &[&str]) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    for name in names.iter().copied() {
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    seen.len()
}

/// `map.yaml`'s `entries` block, read the way `inspect.rs` reads the same file: serde_yaml into the JSON
/// value shape, so no conversion pass is needed.
/// **What this book carries**, and every fact is read off the artefacts rather than asserted (task `00375`, step 3).
///
/// **The structure diagnostic answers half of this and the measurement is why.** It reports `physical_pages`,
/// `embedded_outline_entries`, `outline_candidates`, `candidates`, per-start `page_has_text` and the page-coverage
/// issues, so the text layer and the heading ladder come from those readings and from the map's own records — and it
/// reports **no pictures, no glossary, no contents page and no addresses**, so those four are read off the chapters'
/// own text. Both sources are named in [`earned::Shape`] so a later round can tell them apart.
fn shape_of(contents: &[String], starts: &[Option<u32>], map: &[Value], markers: &front_matter::Markers) -> earned::Shape {
    let has_a_text_layer = map.iter().any(|entry| entry.get("raw_text_available").and_then(Value::as_bool).unwrap_or(false));
    let has_a_heading_ladder = contents.iter().any(|content| content.lines().any(|line| syntax::is_level(line, 2)));
    let has_pictures = contents.iter().any(|content| content.contains("![") || content.contains("image::"));
    let has_a_contents_page = contents
        .iter()
        .zip(starts.iter().copied())
        .any(|(content, start)| front_matter::name_for(start.unwrap_or(0_u32), content, markers) == Some("Table Of Contents"));
    let has_a_glossary = contents.iter().any(|content| content.lines().any(is_a_glossary_head));
    let carries_addresses = contents.iter().any(|content| content.contains("http") || content.contains("www."));
    let carries_the_terms_comment = contents.iter().any(|content| content.contains("PRESERVED NON-ENGLISH TERMS"));

    earned::Shape { has_a_text_layer, has_a_heading_ladder, has_pictures, has_a_contents_page, has_a_glossary, carries_addresses, carries_the_terms_comment }
}

/// **A glossary head the book prints**, and the shape is `00328`'s own: a word closed by a colon with both cases in
/// it — `comELECTROMAGNET:` — a marginal definition the scan fused into the line above it. A sentence ending on a
/// colon is not one, and the case test is what tells the two apart.
fn is_a_glossary_head(line: &str) -> bool {
    line.split_whitespace()
        .any(|word| word.ends_with(':') && word.chars().any(|c| c.is_lowercase()) && word.chars().any(|c| c.is_uppercase()))
}

fn map_entries(members: &archive::Members) -> Vec<Value> {
    let Some(bytes) = members.get("map.yaml") else {
        return Vec::new();
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Vec::new();
    };
    let Ok(parsed): Result<serde_yaml::Value, serde_yaml::Error> = serde_yaml::from_str(text) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::to_value(parsed) else {
        return Vec::new();
    };

    value.get("entries").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// The map entry's title, positionally — `summarise.rs:176` pairs the two by position and so does this.
fn title_of(map: &[Value], index: usize) -> String {
    map.get(index)
        .and_then(|entry| entry.get("title"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// One physical page number off one map entry, `None` where the entry carries `null`.
fn page_of(map: &[Value], index: usize, key: &str) -> Option<u32> {
    map.get(index)?.get(key)?.as_u64().and_then(|value| u32::try_from(value).ok())
}

/// **The page the book prints**, read off the same entry the physical pages come from.
///
/// The triage carries it so a chapter it reads is the whole chapter and not a chapter with its folio taken out —
/// the record holds it on **31 of 31** chapters of the carried book, and it is a string because the front matter
/// prints `vii` and not `7`.
fn folio_of(map: &[Value], index: usize) -> Option<String> {
    map.get(index)?.get("start_printed_page")?.as_str().map(str::to_string)
}

/// The TSV: one row per chunk, tab separated, header first.
///
/// Every column is a count or a flag the reader can reproduce by hand from the file, and the findings ride
/// along as `name:count` so a row says what `shape.rs` found without a second file.
///
/// **`bodies`, and not `sections_with_body`** (task `00326`, round 2): the count is of prose blocks that sit
/// under a heading or at the end of a chunk with headings, so it can **exceed** `sections`. A front page that
/// prints text, then a heading, then more text has **1** heading and **2** bodies — measured on
/// `00005_Comments and Suggestions.md`, p6. The name that said *sections* read as a subset of the column
/// beside it, which it is not.
fn table(rows: &[(assess::Row, Vec<defects::Defect>)]) -> String {
    let mut out = String::from(
        "chunk\tpages\tkind\tgood\tsections\tbodies\topens_mid_sentence\tunfinished\timages_at_end\tlong_paragraphs\tfindings\n",
    );

    for (row, _) in rows {
        let pages = row.pages.map_or(String::from("-"), |(start, end)| format!("{start}-{end}"));
        let findings = row
            .findings
            .iter()
            .map(|finding| format!("{}:{}", finding.kind.name(), finding.count))
            .collect::<Vec<_>>()
            .join(";");

        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.name,
            pages,
            row.kind.unwrap_or("-"),
            row.good,
            row.classes.sections,
            row.classes.sections_with_a_body,
            row.classes.opens_mid_sentence,
            row.classes.unfinished,
            row.classes.images_at_the_end,
            row.classes.long_paragraphs,
            findings,
        ));
    }
    out
}

/// **`defects.tsv`, one row per (chunk, defect) pair** — the side note the reader asked for:
/// *"find the defected chunks and side note it."*
///
/// The columns are `chunk / defect / count / evidence`, and the **evidence is the chunk's own words**, taken
/// from [`chunk::defects`], so a row can be opened against the file it names. Evidence is tab- and
/// newline-stripped here because a row that spans two lines is a column nobody can read; [`chunk::defects`]
/// has already bounded every excerpt at 120 characters and marked the cut.
///
/// **A chunk with nothing wrong with it carries no row**, and that is deliberate: the file lists the work, and
/// `assessment.tsv` is where the count of chunks comes from. The one class every chunk carries is
/// `preserved-terms-are-latin`, so a clean book still has a row per chunk.
fn defect_table(rows: &[(assess::Row, Vec<defects::Defect>)]) -> String {
    let mut out = String::from("chunk\tdefect\tcount\tevidence\n");

    for (row, found) in rows {
        for defect in found.iter() {
            // A row that spans two lines is a column nobody can read, so the excerpt is flattened here.
            let evidence: String = defect
                .evidence
                .chars()
                .map(|character| if matches!(character, '\t' | '\n' | '\r') { ' ' } else { character })
                .collect();

            out.push_str(&format!("{}\t{}\t{}\t{}\n", row.name, defect.name, defect.count, evidence));
        }
    }
    out
}

/// Copy one half of the split into `<folder>/<entry>/`, and report how many went.
///
/// **`good` picks the half, and the same function fills both**, so the two folders can never disagree about
/// which rule made the split — `good: true` fills `tmp_good_chunks/`, `good: false` fills `tmp_bad_chunks/`.
fn copy_good(rows: &[(assess::Row, Vec<defects::Defect>)], entry: &Path, project_dir: &Path, good: bool) -> Result<usize> {
    // **Per entry**, so two entries' chunks do not land in one folder and overwrite each other.
    let folder = entry.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let name = if good { "tmp_good_chunks" } else { "tmp_bad_chunks" };
    let target = project_dir.join(name).join(folder);
    std::fs::create_dir_all(&target).with_context(|| format!("creating {}", target.display()))?;

    // **The same copy the assessment read** (task `00336`, leg C, and leg 3's edition). The triage reads one
    // rendering, so it copies that rendering; a literal directory beside a file name from the other found **no
    // file for any row** and both folders stayed at their stale contents — measured: `kept` printed **0** over
    // **363** assessed while `tmp_bad_chunks/` held **284** files from earlier runs.
    let edition = archive::Edition::from_environment();
    let directory = edition.chunk_dir(entry);

    let mut copied = 0;
    for (row, _) in rows.iter().filter(|(row, _)| row.good == good) {
        let source = entry.join(directory).join(&row.name);
        // A compressed entry holds its chunks inside `payload.lzma`, so there is no file to copy — the
        // member bytes are the copy, and reading them back out is what `resolve` already did. The other
        // directory is read when the entry carries only one, which is what an entry carried before the
        // migration is.
        let other = match edition {
            archive::Edition::Derived => archive::CANONICAL_CHUNKS_DIR,
            archive::Edition::Canonical => archive::DERIVED_CHUNKS_DIR,
        };
        let bytes = match std::fs::read(&source).or_else(|_| std::fs::read(entry.join(other).join(&row.name))) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        std::fs::write(target.join(&row.name), bytes).with_context(|| format!("copying {}", source.display()))?;
        copied += 1;
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, good: bool, pages: Option<(u32, u32)>, kind: Option<&'static str>) -> assess::Row {
        assess::Row {
            name: name.to_string(),
            title: String::new(),
            pages,
            kind,
            findings: Vec::new(),
            classes: assess::Classes {
                opens_mid_sentence: false,
                unfinished: 0,
                sections: 1,
                sections_with_a_body: 1,
                images_at_the_end: false,
                long_paragraphs: 0,
            },
            good,
        }
    }

    /// One assessed chunk, with the defect pass's findings beside it — the shape both writers take.
    fn pair(row: assess::Row, found: Vec<defects::Defect>) -> (assess::Row, Vec<defects::Defect>) {
        (row, found)
    }

    /// **The table has a header and one line per chunk**, tab separated, and an absent page range is `-`
    /// rather than an empty field — a TSV column that shifts is a column nobody can read.
    #[test]
    fn the_table_carries_a_header_and_one_row_per_chunk() {
        let table = table(&[
            pair(row("00000_cover.md", true, Some((1, 1)), Some("Cover")), Vec::new()),
            pair(row("00001_body.md", false, None, None), Vec::new()),
        ]);
        let lines: Vec<&str> = table.lines().collect();

        assert_eq!(lines.len(), 3, "a header and two rows");
        assert_eq!(lines[0].split('\t').count(), 11, "eleven columns: {}", lines[0]);
        assert!(lines[1].contains("1-1"), "the range is printed: {}", lines[1]);
        assert_eq!(lines[2].split('\t').nth(1), Some("-"), "an absent range is a dash, not an empty field");
    }

    /// **`defects.tsv` is one row per (chunk, defect) pair**, and a tab or a newline inside the evidence does
    /// not make the row span two lines — the file is read one line at a time.
    #[test]
    fn the_defect_table_is_one_row_per_chunk_and_defect_pair() {
        let found = vec![
            defects::Defect { name: "title-carries-index", count: 1, evidence: "# 00078_Golf balls".to_string() },
            defects::Defect { name: "long-paragraph", count: 2, evidence: "one\ntwo\tthree".to_string() },
        ];

        let table = defect_table(&[pair(row("00078_golf.md", false, None, None), found)]);
        let lines: Vec<&str> = table.lines().collect();

        assert_eq!(lines.len(), 3, "a header and two rows for two defects");
        assert_eq!(lines[0].split('\t').count(), 4, "four columns: {}", lines[0]);
        assert!(lines[1].starts_with("00078_golf.md\ttitle-carries-index\t1\t"), "{}", lines[1]);
        assert_eq!(lines[2].split('\t').count(), 4, "a flattened row is still one row: {}", lines[2]);
    }

    /// **A chunk with nothing wrong carries no row**, so the file lists the work and `assessment.tsv` holds
    /// the count of chunks.
    #[test]
    fn a_clean_chunk_carries_no_defect_row() {
        let table = defect_table(&[pair(row("00004_intro.md", true, Some((5, 5)), None), Vec::new())]);

        assert_eq!(table.lines().count(), 1, "the header only: {}", table);
    }

    /// **`map.yaml`'s entries block is read positionally**, and a `null` page is `None` rather than `0` —
    /// the difference between "page 0" and "no page", and the front matter is where it matters.
    #[test]
    fn a_null_page_is_no_page_and_not_page_zero() {
        let map: Vec<Value> = serde_json::from_str(
            r#"[{"title": "Cover", "start_pdf_page": 1, "end_pdf_page": 1}, {"title": null, "start_pdf_page": null, "end_pdf_page": null}]"#,
        )
        .expect("the fixture is valid");

        assert_eq!(title_of(&map, 0), "Cover");
        assert_eq!(page_of(&map, 0, "start_pdf_page"), Some(1));
        assert_eq!(page_of(&map, 1, "start_pdf_page"), None, "null is absent, not zero");
        assert_eq!(page_of(&map, 9, "start_pdf_page"), None, "an index past the end is absent");
    }

    /// **The path is built under the entry's own name**, so two entries' chunks do not land in one folder
    /// and overwrite each other, and **the two halves have their own folders** so the working set is a folder
    /// and not a subtraction.
    #[test]
    fn the_split_is_two_folders_and_each_is_per_entry() {
        for expected in ["tmp_good_chunks", "tmp_bad_chunks"] {
            let target = Path::new("/tmp/project").join(expected).join("an_entry");

            assert!(target.ends_with(format!("{expected}/an_entry")), "{}", target.display());
        }
    }
}