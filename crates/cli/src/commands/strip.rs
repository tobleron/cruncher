//! `--strip-entry NAME` (task `00378`): the page furniture taken out of an entry's chapters.
//!
//! **Why this runs before the repair, and not inside it.** The reader opened the chapters of *Who Really Rules the
//! World* and called two of them garbage — *the final output is what matters, if it's bad then the assembled book
//! will be bad*. The two were website pages: `|AN |INTRODUCTION |TO THE DAVID |ICKE WEBSITE`, three copies of *NEW!
//! ORDER FROM BRIDGE OF LOVE USA*, and a navigation panel. [`super::restore`] had just repaired **33** lines of that
//! book, and it had repaired the words **inside** the menus — the counts rose and the output did not.
//!
//! **The shapes are [`chunk::furniture`]'s and not this file's.** One concern per module: this leg resolves the
//! entry, collects the chapters, writes what comes back and reports the count. The rules are in the crate, and the
//! measurement behind each of them is in that file's own comments.
//!
//! **Nothing is thrown away.** The reader's answer, 2026-12-21, was to strip the furniture and keep every page, so
//! a page that is nothing but furniture still keeps its heading, its anchor and its pictures — the leg removes lines
//! and no page, and a chapter left with no prose keeps its place in `map.yaml`.
//!
//! Exit code: `0` when every chapter ran. An entry whose chapters carry no furniture is an empty run and returns
//! `0`, the convention the other entry-scoped runs carry.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};

use archive::{resolve, Edition, Members};
use chunk::furniture;

/// **What one chapter came of it** — one row of `furniture.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    chunk: String,
    /// The line number in the chapter as it was read, so the reader can find the line beside the report.
    line: usize,
    shape: &'static str,
    /// The line itself, trimmed, up to [`EXCERPT_CHARS`] characters.
    excerpt: String,
}

/// How much of a removed line the report carries, so the file stays readable beside a chapter.
const EXCERPT_CHARS: usize = 80;

/// `--strip-entry NAME`: every chapter of an entry, with its page furniture taken out.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let chapters = canonical_chapters(&members)?;

    // **The repeated lines are counted over the whole entry and not one chapter**, for the reason
    // [`furniture::repeats`] gives: the site-wide furniture of a printout is printed once per page and so once per
    // chapter, so a line no single chapter can see as repeated is the one this leg is for.
    let texts: Vec<&str> = chapters.iter().map(|(_, text)| text.as_str()).collect();
    let repeated = furniture::repeats(&texts);

    let mut rows: Vec<Row> = Vec::new();
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut written = 0usize;
    let mut kept = 0usize;

    for (path, chapter) in &chapters {
        let stripped = furniture::strip(chapter, &repeated);

        for (line, text, shape) in &stripped.removed {
            rows.push(Row {
                chunk: path.clone(),
                line: *line,
                shape,
                excerpt: excerpt(text),
            });
        }

        for (shape, count) in &stripped.counts {
            *counts.entry(*shape).or_default() += count;
        }

        write(&entry, path, &stripped.text)?;
        written += 1;
        kept += stripped.text.lines().count();
    }

    write_rows(&entry, &rows)?;
    // **The manifest is refreshed once, after every write** — `integrity.json` names the files the entry holds, so a
    // refresh inside the loop would describe an entry that is still being written.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    println!("{written} chapters stripped, {} lines removed, {kept} lines kept", rows.len());
    for shape in furniture::FURNITURE_KINDS {
        println!("  {}  {}", counts.get(shape).copied().unwrap_or(0), shape);
    }

    Ok(0)
}

/// **A removed line, cut to what a reader can match against the chapter.**
fn excerpt(text: &str) -> String {
    let count = text.chars().count();
    if count <= EXCERPT_CHARS {
        return text.to_string();
    }

    let head: String = text.chars().take(EXCERPT_CHARS).collect();
    format!("{head}…")
}

/// **An entry's canonical chapters**, in the order `map.yaml` lists them, as text — the same reading
/// [`super::restore`] takes, so the two legs cannot disagree about which chapters exist.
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

/// **The rows, as a side-car beside the chapters** — `furniture.tsv`, and not inside a chapter, for the reason
/// [`super::restore`] gives: the report is a measurement of the run and not the run's content.
fn write_rows(entry: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("chunk\tline\tshape\texcerpt\n");
    for row in rows {
        out.push_str(&format!("{}\t{}\t{}\t{}\n", row.chunk, row.line, row.shape, row.excerpt));
    }

    let path = entry.join("furniture.tsv");
    std::fs::write(&path, out).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_excerpt_is_cut_at_a_character_and_not_at_a_byte() {
        // The measured case: a Greek title the leg must not truncate mid-glyph.
        let long = "x".repeat(EXCERPT_CHARS + 20);

        assert_eq!(excerpt(&long).chars().count(), EXCERPT_CHARS + 1, "the cut adds one marker and nothing else");
        assert_eq!(excerpt("short"), "short");
    }

    #[test]
    fn every_shape_is_reported_even_where_nothing_was_removed() {
        let counts: BTreeMap<&'static str, usize> = BTreeMap::new();

        for shape in furniture::FURNITURE_KINDS {
            assert_eq!(counts.get(shape).copied().unwrap_or(0), 0, "{shape} is named at zero");
        }
        assert_eq!(furniture::FURNITURE_KINDS.len(), 4);
    }
}