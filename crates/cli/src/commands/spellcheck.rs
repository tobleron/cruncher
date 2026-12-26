//! `--spellcheck-entry NAME` (task `00381`): every chapter of an entry, spell-checked against the word list, with the
//! reader's language rule deciding which of the words may be corrected.
//!
//! **The rule this command applies.** The reader, 2026-12-21: *"mispelling can only be fixed if it is in the original
//! language of the document, if it's in a different language it is not fixed, and if a word is rather slang but not
//! mispelling that should be put in consideration such as (hodl instead of hold, a term used by crypto fans)."* So a
//! word is corrected only where **the book itself prints the suggested form five times over** — the reader's language
//! rule measured from the book and not from a dictionary — and a current dictionary holds that form. Every other word
//! carries a named verdict: a name, another language, a rare variant, the book's notation, a glued word, or nothing
//! within two edits.
//!
//! **The list is read, not rebuilt.** `--wordlist` wrote it, and this command loads the two files it wrote — the whole
//! list and the part a current dictionary holds. A machine with no list is told which command would have produced it,
//! for the reason the other runs give: nothing falls into a fallback quietly.
//!
//! **Nothing is rewritten here.** The run reports and stops, so it can be re-run over its own output; the correction is
//! step 5 of the task and is measured against these rows first.
//!
//! Exit code: `0` when every chapter ran, `1` when the word list is missing or an entry cannot be resolved.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};

use archive::{resolve, Edition, Members};
use editorial::{spellcheck, spelling};

/// `--spellcheck-entry NAME`: every chapter of an entry, checked against the word list.
pub fn run(archive_dir: &Path, project_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let list = load_list(project_dir)?;
    let chapters = canonical_chapters(&members)?;
    // **The book's own spelling**, counted once over every chapter — the evidence the language rule reads.
    let printed = spellcheck::frequency(&chapters.iter().map(|(_, text)| text.clone()).collect::<Vec<String>>());

    let mut rows: Vec<Row> = Vec::new();
    let mut checked = 0usize;

    for (path, chapter) in &chapters {
        let found = spellcheck::candidates(chapter, &list, &printed);

        for candidate in &found {
            rows.push(Row {
                chapter: path.clone(),
                word: candidate.word.clone(),
                count: candidate.count,
                class: class_name(candidate.class).to_string(),
                nearest: candidate.closest.clone().unwrap_or_else(|| "-".to_string()),
                verdict: verdict_name(candidate.verdict).to_string(),
                suggested: candidate.suggested.clone().unwrap_or_else(|| "-".to_string()),
            });
        }

        checked += 1;
        println!("{}  {} words the list does not know", path, found.len());
    }

    write_rows(&entry, &rows)?;
    // **The manifest is refreshed once, after every write** — `integrity.json` names the files an entry holds.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    let by_verdict: BTreeMap<&str, usize> = rows.iter().fold(BTreeMap::new(), |mut counts, row| {
        *counts.entry(row.verdict.as_str()).or_insert(0) += 1;
        counts
    });

    let tally: String = by_verdict
        .into_iter()
        .map(|(verdict, count)| format!("{verdict} {count}"))
        .collect::<Vec<String>>()
        .join(", ");

    println!("{checked} chapters checked over {} distinct words, {} rows: {tally}", printed.len(), rows.len());

    Ok(0)
}

/// **One row of the report.**
struct Row {
    chapter: String,
    word: String,
    count: usize,
    class: String,
    nearest: String,
    verdict: String,
    suggested: String,
}

fn class_name(class: spellcheck::Class) -> &'static str {
    match class {
        spellcheck::Class::Misspelling => "misspelling",
        spellcheck::Class::AnotherLanguage => "another language",
        spellcheck::Class::Name => "name",
    }
}

fn verdict_name(verdict: spellcheck::Verdict) -> &'static str {
    match verdict {
        spellcheck::Verdict::Correctable => "correctable",
        spellcheck::Verdict::Glued => "glued words",
        spellcheck::Verdict::Split => "two words run together",
        spellcheck::Verdict::Rare => "left as printed",
        spellcheck::Verdict::ShortForm => "the book's notation",
        spellcheck::Verdict::NoForm => "no form within two edits",
        spellcheck::Verdict::AnotherLanguage => "left as printed",
        spellcheck::Verdict::Name => "left as printed",
    }
}

/// **The word list**, read from the two files `--wordlist` writes, and the command named when they are not there.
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
        // **The current part is missing**, so nothing may be corrected against it: the rule holds every word, which is
        // the safe side and is reported rather than assumed.
        eprintln!("{} is not built yet — every word is left as printed", current.display());
        Default::default()
    };

    Ok(spelling::List { words, current: held })
}

/// **An entry's canonical chapters**, in the order `map.yaml` lists them — the same reading the other entry legs take.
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

/// **The rows, as a side-car beside the chapters** — `spelling.tsv`, and not inside a chapter, for the reason the other
/// legs give: the report is a measurement of the run and not the run's content.
fn write_rows(entry: &Path, rows: &[Row]) -> Result<()> {
    let mut out = String::from("chapter\tword\tcount\tclass\tnearest\tverdict\tsuggested\n");

    for row in rows {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.chapter, row.word, row.count, row.class, row.nearest, row.verdict, row.suggested
        ));
    }

    let path = entry.join("spelling.tsv");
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

    #[test]
    fn every_class_is_named_in_the_row() {
        assert_eq!(class_name(spellcheck::Class::Misspelling), "misspelling");
        assert_eq!(class_name(spellcheck::Class::AnotherLanguage), "another language");
        assert_eq!(class_name(spellcheck::Class::Name), "name");
    }

    #[test]
    fn every_verdict_is_named_in_the_row() {
        assert_eq!(verdict_name(spellcheck::Verdict::Correctable), "correctable");
        assert_eq!(verdict_name(spellcheck::Verdict::Glued), "glued words");
        assert_eq!(verdict_name(spellcheck::Verdict::Split), "two words run together");
        assert_eq!(verdict_name(spellcheck::Verdict::Rare), "left as printed");
        assert_eq!(verdict_name(spellcheck::Verdict::ShortForm), "the book's notation");
        assert_eq!(verdict_name(spellcheck::Verdict::NoForm), "no form within two edits");
    }
}