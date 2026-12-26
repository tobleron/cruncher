//! `--suspicion-entry NAME | all` (task `00400`): the finished edition, scanned for what looks wrong.
//!
//! **The scan reads the assembled book and not the chapters.** The reader read `book.adoc` under the Science of
//! Everyday archive and found four defects there, numbering the sections by their heading path — *"the final output is
//! what matters, if it's bad then the assembled book will be bad"* (`00378`). So the file scanned is the file they
//! read, and the report carries the heading each flag sits under, which is how they found it.
//!
//! **It writes nothing but its own report.** The reader's step 2 is a vision pass that **confirms** a suspicion and
//! step 4 is a deterministic rule change, and both sit behind this leg: *"the role of the model vision pass is to
//! verify if the suspicion is correct that there is a problem, NOT to verify that the exact look and layout of the
//! original PDF page must match the suspicious output."* A flag is not a fix, and this leg changes no chapter.
//!
//! **The page is available at chapter grain, and not narrower.** The map carries **35** entries against **31**
//! canonical chapters on the reader's book, measured rather than recalled. What is **not** available is a tighter
//! place: `00398` measured that *"the place is the chapter's page range and cannot be narrower, because no line
//! carries a page number"*, and its **18** passes over **16** hard pages took the crop off the two readings the page
//! does carry, through `editorial::gate::place`. So a flag carries the chapter and the heading, and the crop for a
//! confirmation comes off the chapter's page range.
//!
//! Exit code: `0` when every named entry was read. An entry with no assembled edition is reported and skipped, the
//! convention the other entry-scoped runs carry.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};

use archive::live_entries;
use editorial::suspicion::{self, Suspicion, SHAPES};

/// **One flagged place**, as a row of `suspicion.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    line: usize,
    shape: &'static str,
    /// The heading the line sits under, without its marks — the reader's own numbering.
    heading: String,
    /// The line itself, trimmed, up to [`EXCERPT_CHARS`] characters.
    excerpt: String,
}

/// The assembled edition's AsciiDoc, at the entry root — `super::assemble`'s own name, taken rather than restated.
const ADOC_BOOK: &str = "book.adoc";

/// `--suspicion-entry NAME | all`: every named entry's finished edition, scanned.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let targets: Vec<String> = if name == "all" {
        live_entries(archive_dir)
            .into_iter()
            .filter_map(|path| path.file_name().map(|file| file.to_string_lossy().into_owned()))
            .collect()
    } else {
        vec![name.to_string()]
    };

    let mut totals: BTreeMap<&'static str, usize> = SHAPES.iter().map(|shape| (*shape, 0)).collect();
    let mut read = 0usize;
    let mut flagged = 0usize;

    for entry_name in &targets {
        let entry = archive_dir.join(entry_name);
        let path = entry.join(ADOC_BOOK);

        if !path.is_file() {
            println!("  {entry_name}: no assembled edition — {ADOC_BOOK} is written by --assemble-entry");
            continue;
        }

        let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let suspicions = suspicion::scan(&text);
        let headings = headings(&text);

        write_rows(&entry, &rows(&text, &suspicions, &headings))?;

        let counts = suspicion::counts(&suspicions);
        for (shape, count) in &counts {
            *totals.entry(*shape).or_default() += count;
        }

        read += 1;
        flagged += suspicions.len();
        println!("  {entry_name}: {} suspicious places in {ADOC_BOOK}", suspicions.len());
    }

    println!("{read} entries scanned, {flagged} suspicious places");
    for shape in SHAPES {
        println!("  {}  {}", totals.get(*shape).copied().unwrap_or(0), shape);
    }

    Ok(0)
}

/// **The rows**, one per flag, in the order the scan raised them.
fn rows(text: &str, suspicions: &[Suspicion], headings: &[(usize, String)]) -> Vec<Row> {
    let lines: Vec<&str> = text.lines().collect();

    suspicions
        .iter()
        .map(|suspicion| Row {
            line: suspicion.line,
            shape: suspicion.shape,
            heading: heading_under(headings, suspicion.line),
            excerpt: suspicion::excerpt(lines.get(suspicion.line.wrapping_sub(1)).copied().unwrap_or(&suspicion.text)),
        })
        .collect()
}

/// **The headings, in reading order** — the line number and the heading's own text without its marks.
fn headings(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim_start();
            let marks = trimmed.chars().take_while(|character| *character == '=').count();

            if marks == 0 {
                return None;
            }

            let title = trimmed[marks..].trim();
            (!title.is_empty()).then_some((index + 1, title.to_string()))
        })
        .collect()
}

/// **The heading a line sits under** — the nearest one at or above it.
fn heading_under(headings: &[(usize, String)], line: usize) -> String {
    headings
        .iter()
        .rev()
        .find(|(number, _)| *number <= line)
        .map(|(_, title)| title.clone())
        .unwrap_or_default()
}

/// **The rows, as a side-car beside the book** — `suspicion.tsv`, and not inside it, for the reason [`super::strip`]
/// gives: the report is a measurement of the run and not the run's content.
fn write_rows(entry: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("line\tshape\theading\texcerpt\n");
    for row in rows {
        out.push_str(&format!("{}\t{}\t{}\t{}\n", row.line, row.shape, row.heading, row.excerpt));
    }

    let path = entry.join("suspicion.tsv");
    std::fs::write(&path, out).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader's own line, `book.adoc:698` — cut at *"the operation of"* with a glossary inside it.
    const CUT: &str = "Not only is \u{201c}pushing\u{201d} irrelevant to the operation of CONSERVATION LAWS:: A set of principles.";

    #[test]
    fn the_heading_a_line_sits_under_is_the_nearest_one_above_it() {
        let headings = vec![(1, "A Chapter".to_string()), (5, "HOW IT WORKS".to_string()), (9, "Mass".to_string())];

        assert_eq!(heading_under(&headings, 5), "HOW IT WORKS");
        assert_eq!(heading_under(&headings, 8), "HOW IT WORKS");
        assert_eq!(heading_under(&headings, 20), "Mass");
        assert_eq!(heading_under(&headings, 0), "", "a line above every heading carries none");
    }

    /// **A heading is read at its own level**, so a level-four sub-section is still the heading a flag sits under.
    #[test]
    fn a_deeper_heading_is_still_a_heading() {
        let found = headings("== A Chapter\n\n=== HOW IT WORKS\n\n==== Mass\n\nSo what is mass?\n");

        assert_eq!(found.len(), 3);
        assert_eq!(found[2], (5, "Mass".to_string()));
        assert_eq!(heading_under(&found, 7), "Mass");
    }

    /// **The cut is the one home's and not this file's** — the two legs report the same line at the same length, and
    /// the bound is [`suspicion::EXCERPT_CHARS`]. The measured case is a Greek title.
    #[test]
    fn the_excerpt_is_cut_at_a_character() {
        let long = "x".repeat(suspicion::EXCERPT_CHARS + 20);

        assert_eq!(
            suspicion::excerpt(&long).chars().count(),
            suspicion::EXCERPT_CHARS + 1,
            "the cut adds one marker and nothing else"
        );
        assert_eq!(suspicion::excerpt("short"), "short", "a short line is carried whole");
        assert_eq!(
            suspicion::excerpt(CUT).chars().count(),
            suspicion::EXCERPT_CHARS + 1,
            "the reader's own line runs past the cut and is cut at a character"
        );
    }

    /// **Every shape is reported at zero**, so a clean book reads as measured and not as silent.
    #[test]
    fn every_shape_is_named_in_the_report() {
        let totals: BTreeMap<&'static str, usize> = SHAPES.iter().map(|shape| (*shape, 0)).collect();

        assert_eq!(totals.len(), SHAPES.len());
        assert_eq!(SHAPES.len(), 2, "the two shapes that separate the books, and not the wider ones");
    }
}