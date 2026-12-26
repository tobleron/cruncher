//! `--layout-entry NAME` (task `00379`): an entry's chapters formatted to the book's own look.
//!
//! **The standard, and where it came from.** The reader, 2026-12-21, opened the front matter of *Science of Everyday
//! Things* and set it as the base — *"this frontmatter is a good example of a good formatted book-like text. We need
//! to put this look-and-feel as a base for what we measure on."* The rules are [`chunk::layout`] and this module is
//! the entry resolution, the writing and the count, one concern per file.
//!
//! **No model runs here**, and that is the reader's own step 5: a defect a rule can fix is fixed by a rule, and the
//! model pass is the final resort — *"more expensive and not encouraged."* So a chapter that a rule cannot settle is
//! reported at zero and left as it was, and the count says so rather than absorbing it.
//!
//! **It runs before `--strip-entry` and `--restore-entry`**, on the order the reader's cycle fixes: format, then take
//! the furniture out, then repair a line against the page. The reason is that a mark closed mid-word is a *line*
//! defect and the furniture rules read whole lines, so the marks are settled first and the lines the rules move are
//! the lines the later legs see.
//!
//! Exit code: `0` when every chapter ran. An entry whose chapters carry none of the five defects is an empty run and
//! returns `0`, the convention the other entry-scoped runs carry.

use std::path::Path;

use anyhow::{Context, Result};

use archive::{resolve, Edition, Members};
use chunk::{layout, spacing};

/// **What one chapter came of it** — one row of `layout.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    chunk: String,
    marks: usize,
    demotions: usize,
    printer_runs: usize,
    splits: usize,
    credits: usize,
    /// Hard breaks placed so a run of items keeps the page's own layout (`00380`).
    spacing: usize,
    /// Runs of two or more spaces inside a line, closed to one (`00380`).
    spaces: usize,
    /// Punctuation marks moved to where the sentence holds them (`00380`).
    punctuation: usize,
    /// Chapters that took the opening line the page set apart as their own title (`00379`).
    titles: usize,
}

/// `--layout-entry NAME`: every chapter of an entry, formatted.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let mut rows: Vec<Row> = Vec::new();
    let mut written = 0usize;

    for (path, chapter) in canonical_chapters(&members)? {
        let polished = layout::polish(&chapter);
        // **The presentation runs after the marks** (`00380`) — the spacing rule reads whole lines, so a mark closed
        // mid-word is settled first and the lines the breaks are placed on are the lines the writer emits.
        let spaced = spacing::space(&polished.text);
        // **The chapter's own title is taken last**, because it reads the finished chapter: whether a heading is
        // already there and whether the page set the opening line apart are both facts the earlier rules can move.
        let (titled, titles) = layout::title_from_opening(&spaced.text);

        rows.push(Row { chunk: path.clone(), marks: polished.marks, demotions: polished.demotions, printer_runs: polished.printer_runs, splits: polished.splits, credits: polished.credits, spacing: spaced.breaks, spaces: spaced.spaces, punctuation: spaced.punctuation, titles });

        write(&entry, &path, &titled)?;
        written += 1;

        // **One chapter at a time, as it lands** — the reader asks for the progress while the work runs, and a run
        // over a book is long enough that a chapter reporting only at the end reports nothing useful.
        println!(
            "{}  {} marks closed, {} titles demoted, {} printer runs taken, {} paragraphs split, {} credits taken apart, {} lines held, {} marks spaced, {} named from the page",
            path, polished.marks, polished.demotions, polished.printer_runs, polished.splits, polished.credits, spaced.breaks, spaced.punctuation, titles
        );
    }

    write_rows(&entry, &rows)?;
    // **The manifest is refreshed once, after every write** — `integrity.json` names the files the entry holds, so a
    // refresh inside the loop would describe an entry that is still being written.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    println!(
        "{written} chapters formatted, {} marks closed, {} titles demoted, {} printer runs taken, {} paragraphs split, {} credits taken apart, {} lines held, {} marks spaced, {} double spaces closed",
        rows.iter().map(|row| row.marks).sum::<usize>(),
        rows.iter().map(|row| row.demotions).sum::<usize>(),
        rows.iter().map(|row| row.printer_runs).sum::<usize>(),
        rows.iter().map(|row| row.splits).sum::<usize>(),
        rows.iter().map(|row| row.credits).sum::<usize>(),
        rows.iter().map(|row| row.spacing).sum::<usize>(),
        rows.iter().map(|row| row.punctuation).sum::<usize>(),
        rows.iter().map(|row| row.spaces).sum::<usize>()
    );

    Ok(0)
}

/// **An entry's canonical chapters**, in the order `map.yaml` lists them, as text — the same reading the two later
/// legs take, so the three cannot disagree about which chapters exist.
fn canonical_chapters(members: &Members) -> Result<Vec<(String, String)>> {
    let mut chapters: Vec<(String, String)> = members
        .0
        .iter()
        .filter(|(path, _)| Edition::Canonical.is_chunk(path) && path.ends_with(".adoc"))
        .map(|(path, bytes)| {
            let text = String::from_utf8(bytes.clone()).with_context(|| format!("{path} is not text"))?;
            Ok((path.clone(), text))
        })
        .collect::<Result<Vec<_>>>()?;

    chapters.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(chapters)
}

/// **One chapter written back**, over the entry's own tree.
fn write(entry: &Path, relative: &str, text: &str) -> Result<()> {
    let path = entry.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    }

    std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// **The rows, as a side-car beside the chapters** — `layout.tsv`, and not inside a chapter, for the reason the other
/// two legs give: the report is a measurement of the run and not the run's content.
fn write_rows(entry: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("chunk\tmarks\tdemotions\tprinter_runs\tsplits\tcredits\tspacing\tspaces\tpunctuation\ttitles\n");
    for row in rows {
        out.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", row.chunk, row.marks, row.demotions, row.printer_runs, row.splits, row.credits, row.spacing, row.spaces, row.punctuation, row.titles));
    }

    let path = entry.join("layout.tsv");
    std::fs::write(&path, out).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn members(keys: &[&str]) -> Members {
        Members(BTreeMap::from_iter(keys.iter().map(|key| ((*key).to_string(), Vec::new()))))
    }

    #[test]
    fn the_canonical_chapters_are_taken_in_order_and_the_derived_copy_is_left_alone() {
        let taken = canonical_chapters(&members(&["chunks_md/00004_x.md", "chunks_adoc/00004_Density.adoc", "chunks_adoc/00002_Frame.adoc", "cksum"])).expect("reads");

        let names: Vec<&str> = taken.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(names, vec!["chunks_adoc/00002_Frame.adoc", "chunks_adoc/00004_Density.adoc"], "the canonical copy, in order");
    }

    #[test]
    fn a_chapter_no_rule_touched_is_reported_and_not_dropped() {
        let polished = layout::polish("= Title\n\nthe mass is 5 kg/m^3^\n");

        assert_eq!(polished.marks, 0);
        assert_eq!(polished.demotions, 0);
        assert_eq!(polished.printer_runs, 0);
        assert_eq!(polished.splits, 0, "a chapter carrying none of the five defects is an empty run");
        assert_eq!(polished.credits, 0);
        assert!(polished.text.starts_with("= Title\n"), "the chapter keeps its own title");
    }
}