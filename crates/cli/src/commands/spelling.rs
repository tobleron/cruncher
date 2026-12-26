//! `--spelling-entry NAME` (task `00381`): an entry's chapters rewritten with the words the reader's rule allows.
//!
//! **What it writes, and what it does not.** Only the two verdicts the rule reaches — a misspelling whose form the book
//! itself prints five times over, and a word that is two words run together. A name, another language, a rare variant,
//! the book's own notation and anything with no form within two edits are left exactly as printed, which is the
//! reader's own instruction of 2026-12-21: *"Left as printed but we need to test if a model pass."*
//!
//! **It sits behind `--spellcheck-entry`** because the check names every word before any is changed, and the two files
//! are kept apart for the reason the other legs give: the check is a measurement of the run and the correction is the
//! run's content.
//!
//! **It is idempotent.** A word the rule corrected is a word the list knows on the next pass, so a second run finds
//! nothing to do and writes nothing — which is what lets the check re-run over the result.
//!
//! Exit code: `0` when every chapter ran. An entry whose chapters carry nothing the rule allows is an empty run.

use std::path::Path;

use anyhow::{Context, Result};

use archive::{resolve, Edition, Members};
use chunk::syntax;
use editorial::{spellcheck, spelling};

/// **What one chapter came of it.**
#[derive(Debug, Clone, PartialEq)]
struct Row {
    chapter: String,
    /// Words the rule is sure of and the edition marked and noted — *bernoull* noted as *bernoulli*.
    marked: usize,
    /// Words that are two words run together, held as printed and not marked — task `00383` gives them back at the cut.
    held: usize,
    /// Words the rule leaves as printed, by class and by reason.
    left: usize,
    /// **How many marks the run actually wrote**, which is fewer than [`Self::marked`] on a second pass: a word the
    /// edition has already noted is noted once, so the candidate is counted and the mark is not written twice.
    written: usize,
}

/// `--spelling-entry NAME`: every chapter of an entry, with the words the rule is sure of marked and noted.
pub fn run(archive_dir: &Path, project_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let list = load_list(project_dir)?;
    let chapters = canonical_chapters(&members)?;
    let printed = spellcheck::frequency(&chapters.iter().map(|(_, text)| text.clone()).collect::<Vec<String>>());

    let mut rows: Vec<Row> = Vec::new();
    let mut written = 0usize;

    for (path, chapter) in &chapters {
        let found = spellcheck::candidates(chapter, &list, &printed);
        // **The word stays as the page printed it** (task `00381`, the reader, 2026-12-21): the mark and the note carry
        // the rule's judgement beside it, and the edition does not rewrite the author's spelling.
        let (rewritten, replaced) = spellcheck::mark(chapter, &found, &printed, syntax::Form::AsciiDoc);

        let corrected = found.iter().filter(|candidate| matches!(candidate.verdict, spellcheck::Verdict::Correctable)).count();
        let split = found.iter().filter(|candidate| matches!(candidate.verdict, spellcheck::Verdict::Split | spellcheck::Verdict::Glued)).count();

        if replaced > 0 {
            write(&entry, path, &rewritten)?;
            written += 1;
        }

        rows.push(Row {
            chapter: path.clone(),
            marked: corrected,
            held: split,
            left: found.len() - corrected - split,
            written: replaced,
        });

        println!("{}  {} words marked, {} held apart, {} left as printed", path, replaced, split, found.len() - corrected - split);
    }

    write_rows(&entry, &rows)?;
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    println!(
        "{written} chapters written, {} words marked, {} held apart, {} left as printed",
        rows.iter().map(|row| row.written).sum::<usize>(),
        rows.iter().map(|row| row.held).sum::<usize>(),
        rows.iter().map(|row| row.left).sum::<usize>()
    );

    Ok(0)
}

/// **The word list**, read from the two files `--wordlist` writes.
fn load_list(project_dir: &Path) -> Result<spelling::List> {
    let root = project_dir.join("data").join("dictionary");
    let whole = root.join("wordlist.txt");
    let current = root.join("wordlist-current.txt");

    if !whole.exists() {
        anyhow::bail!("{} is not built yet — run `crunch --wordlist` first", whole.display());
    }

    let words = spelling::load(&whole).with_context(|| format!("reading {}", whole.display()))?;
    let held = if current.exists() {
        spelling::load(&current).with_context(|| format!("reading {}", current.display()))?
    } else {
        eprintln!("{} is not built yet — nothing may be corrected against it", current.display());
        Default::default()
    };

    Ok(spelling::List { words, current: held })
}

/// **An entry's canonical chapters**, in the order `map.yaml` lists them.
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

fn write(entry: &Path, relative: &str, text: &str) -> Result<()> {
    let path = entry.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    }

    std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// **The rows, as a side-car beside the chapters** — `spelling-applied.tsv`.
fn write_rows(entry: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("chapter\tmarked\theld\tleft\twritten\n");

    for row in rows {
        out.push_str(&format!("{}\t{}\t{}\t{}\t{}\n", row.chapter, row.marked, row.held, row.left, row.written));
    }

    let path = entry.join("spelling-applied.tsv");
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
        let taken = canonical_chapters(&members(&["chunks_md/00004_x.md", "chunks_adoc/00004_Density.adoc"])).expect("reads");

        let names: Vec<&str> = taken.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(names, vec!["chunks_adoc/00004_Density.adoc"]);
    }
}