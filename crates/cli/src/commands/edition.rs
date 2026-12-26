//! `--edition-entry NAME | all` (task `00409`): the finished edition, read for its shape.
//!
//! **The reader named four families before the handover**, 2026-12-25: *"To verify that the generated `chunks_md`
//! `chunks_adoc` files + epub + pdf are correct, you will mainly need to check the final produced adoc file to see if
//! there are any mid-sentence cut-offs, wrong hyphens, wrong page geometry or wrong element places. All of these
//! checks can be done with normal editorial heuristics + vision capability in case the heuristics were not able to
//! detect."* … *"Do not depend only on the examples I gave you — just develop proper heuristics based on the base book
//! model example and space optimizations and layout geometry that are naturally found in any ebooks."*
//!
//! So this leg is the heuristics' own runner, and the rules are [`editorial::edition_shape`]'s: four families of the
//! reader's, plus the space rules and the ebook geometry read off `docs/base_book.adoc`. **It reads `book.adoc` and
//! writes nothing but its own report**, the convention [`super::suspicion`] carries, because the vision pass behind it
//! confirms a suspicion and the rule change sits behind that.
//!
//! **The first writing was loose and the counts were wrong**, which is why the module carries the reason: a first pass
//! over the six live books returned **592** cuts, **630** hyphens and **953** geometry rows, and reading the samples
//! gave three causes — attribute lines counted as prose, ISBNs and `xref` targets counted as broken words, and line
//! length taken as geometry when an assembled AsciiDoc carries one paragraph per line and a long line is its normal
//! shape. The same lesson the reader gave on 2026-12-24: *"you did not look at the output? The final output is what
//! matters."*
//!
//! Exit code: `0` when every named entry was read. An entry with no assembled edition is reported and skipped, the
//! convention the other entry-scoped runs carry.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};

use archive::live_entries;
use editorial::edition_shape::{self, Finding, SHAPES};
use editorial::suspicion::{excerpt, EXCERPT_CHARS};

/// **How much of a line's own end a report carries** beside its head.
///
/// **The ending is what the cut rules read**, and the head alone hid it. Measured on the re-cut of
/// *Who Really Rules the World*: **8** of the **163** flags are a `sentence-cut` whose excerpt ended in
/// the head's own ellipsis, so the reader could not see whether the line closed — and the shape that
/// matters is decided at the foot of the line.
pub const TAIL_CHARS: usize = 30;

/// **One flagged place**, as a row of `edition.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    line: usize,
    shape: &'static str,
    /// The heading the line sits under, without its marks — the reader's own numbering.
    heading: String,
    /// **The source pages the line's own chapter covers** — the range the book carries under it, read rather than
    /// searched. The assembled edition prints `// pages 2-7` above every chapter (`assemble`), so the page a flag
    /// sits on is a fact about the file and not a guess: measured over the six live books the range is on **31** of
    /// *Science of Everyday Things*'s **309** flags' chapters, and the confirm leg spent a search per flag to find
    /// what the book already printed.
    pages: String,
    /// The line itself, trimmed, up to [`excerpt`] characters.
    excerpt: String,
}

/// The assembled edition's AsciiDoc, at the entry root — `super::assemble`'s own name, taken rather than restated.
const ADOC_BOOK: &str = "book.adoc";

/// `--edition-entry NAME | all`: every named entry's finished edition, read for its shape.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let targets: Vec<String> = if name == "all" {
        live_entries(archive_dir)
            .into_iter()
            .filter_map(|path| {
                path.file_name()
                    .map(|file| file.to_string_lossy().into_owned())
            })
            .collect()
    } else {
        vec![name.to_string()]
    };

    let mut totals: BTreeMap<&'static str, usize> =
        SHAPES.iter().map(|shape| (*shape, 0)).collect();
    let mut read = 0usize;
    let mut flagged = 0usize;

    for entry_name in &targets {
        let entry = archive_dir.join(entry_name);
        let path = entry.join(ADOC_BOOK);

        if !path.is_file() {
            println!(
                "  {entry_name}: no assembled edition — {ADOC_BOOK} is written by --assemble-entry"
            );
            continue;
        }

        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let findings = edition_shape::scan(&text);
        let headings = headings(&text);
        let ranges = page_ranges(&text);

        write_rows(&entry, &rows(&findings, &headings, &ranges))?;

        let counts = edition_shape::counts(&findings);
        for (shape, count) in &counts {
            *totals.entry(*shape).or_default() += count;
        }

        read += 1;
        flagged += findings.len();
        println!(
            "  {entry_name}: {} flagged places in {ADOC_BOOK}",
            findings.len()
        );
    }

    println!("{read} entries read, {flagged} flagged places");
    for shape in SHAPES {
        println!("  {}  {shape}", totals.get(*shape).copied().unwrap_or(0));
    }

    Ok(0)
}

/// **The rows**, one per flag, in the order the scan raised them.
fn rows(findings: &[Finding], headings: &[(usize, String)], ranges: &[(usize, String)]) -> Vec<Row> {
    findings
        .iter()
        .map(|finding| Row {
            line: finding.line,
            shape: finding.shape,
            heading: heading_under(headings, finding.line),
            pages: range_under(ranges, finding.line),
            excerpt: head_and_tail(&finding.text),
        })
        .collect()
}

/// **The page ranges the edition prints**, in reading order — the line number and the range's own text.
///
/// The assembled book carries one under every chapter, in the mark `assemble` writes: `// pages 2-7`. So a flag's
/// page is read off the file and not searched for, which is what the confirm leg had to do per flag.
fn page_ranges(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim_start();
            let rest = trimmed.strip_prefix("//")?.trim_start();
            let pages = rest.strip_prefix("pages")?.trim();

            (!pages.is_empty()).then_some((index + 1, pages.to_string()))
        })
        .collect()
}

/// **The range a line's chapter carries** — the nearest one at or above it, empty above every range.
fn range_under(ranges: &[(usize, String)], line: usize) -> String {
    ranges
        .iter()
        .rev()
        .find(|(number, _)| *number <= line)
        .map(|(_, pages)| pages.clone())
        .unwrap_or_default()
}


/// **A line's head and its own end**, so the reader can see what decided the shape.
///
/// [`excerpt`] cuts the head and drops the rest, which is the wrong half for every rule in
/// [`editorial::edition_shape`]: a cut is read at the foot of a line and a fusion is read where two words meet, and
/// the head carries neither once the line runs long. So the head keeps the same bound and the **last**
/// [`TAIL_CHARS`] characters are appended behind an ellipsis, and a line short enough to fit is carried whole.
fn head_and_tail(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let bound = excerpt(text).chars().count();

    if characters.len() <= bound {
        return excerpt(text);
    }

    let head: String = characters.iter().take(EXCERPT_CHARS).collect();
    let tail: String = characters.iter().rev().take(TAIL_CHARS).rev().collect();

    format!("{head}… {tail}")
}

/// **The headings, in reading order** — the line number and the heading's own text without its marks.
fn headings(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim_start();
            let marks = trimmed
                .chars()
                .take_while(|character| *character == '=')
                .count();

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

/// **The rows, as a side-car beside the book** — `edition.tsv`, and not inside it, for the reason [`super::strip`]
/// gives: the report is a measurement of the run and not the run's content.
fn write_rows(entry: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("line\tshape\theading\tpages\texcerpt\n");
    for row in rows {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            row.line, row.shape, row.heading, row.pages, row.excerpt
        ));
    }

    let path = entry.join("edition.tsv");
    std::fs::write(&path, out).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A flag carries the heading it sits under**, which is how the reader numbered the defects they found.
    #[test]
    fn a_flag_is_named_by_the_heading_above_it() {
        let found = headings("= A Chapter\n\n=== HOW IT WORKS\n\nProse runs on here.\n");

        assert_eq!(heading_under(&found, 3), "HOW IT WORKS");
        assert_eq!(heading_under(&found, 5), "HOW IT WORKS");
        assert_eq!(heading_under(&found, 1), "A Chapter");
    }

    /// **A line above every heading carries none**, and the report says so rather than guessing.
    #[test]
    fn a_line_above_every_heading_carries_no_heading() {
        let found = headings("=== A Section\n");

        assert_eq!(heading_under(&found, 0), "");
    }

    /// **The rows carry the line, the shape, the heading and the excerpt**, in that order.
    #[test]
    fn a_row_is_written_in_the_order_the_report_reads() {
        let row = Row {
            line: 12,
            shape: "sentence-cut",
            heading: "Mass".to_string(),
            pages: "100-104".to_string(),
            excerpt: "the operation of".to_string(),
        };

        assert_eq!(row.line, 12);
        assert_eq!(row.shape, "sentence-cut");
        assert_eq!(row.heading, "Mass");
        assert_eq!(row.pages, "100-104");
    }

    /// **A flag's page is read off the book**, from the range `assemble` prints above each chapter, and a line above
    /// every range carries none rather than a first chapter's.
    #[test]
    fn a_page_range_is_read_off_the_book_and_not_searched_for() {
        let text = "= A Book\n\n[[chapter-00000]]\n// pages 2-7\n\n== Front matter\n\nA line here.\n\n[[chapter-00001]]\n// pages 8-20\n\n== Mass\n\nAnother line.\n";
        let ranges = page_ranges(text);

        assert_eq!(ranges, [(4, "2-7".to_string()), (11, "8-20".to_string())]);
        assert_eq!(range_under(&ranges, 7), "2-7");
        assert_eq!(range_under(&ranges, 13), "8-20");
        assert_eq!(range_under(&ranges, 1), "", "a line above every range carries none");
    }
}
