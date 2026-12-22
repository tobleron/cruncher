//! `--wordlist [DIR]` (task `00381`): every dictionary source under a root, collapsed into one flat word list.
//!
//! **The reader's question, answered by a command.** The reader, 2026-12-21, chose the machine's dictionaries plus
//! Wiktionary and asked how the machine set would be used: *"Will you aggregate them all into a single json or what?"*
//! This is the aggregation — one file, one word per line, built from every source under a `refined_output_json`
//! folder, so the spelling check reads a list and never the **5.4 GB** of source JSON.
//!
//! **Two files, because the reader's language rule needs the second.** The whole list answers *is this word known*; the
//! reader's rule turns on *who knows it*, so a word held only by an 1828 dictionary or by Wiktionary — which carries
//! every language at once — is not a spelling to correct against. `wordlist-current.txt` is the part a current English
//! dictionary holds, and the spelling check may only correct a word whose nearest form is in it.
//!
//! **The default root is the project's own `dictionary/`**, which is gitignored, so the list is derived and not
//! carried: a clone rebuilds it from its own sources. A path may be given, relative to the project directory.
//!
//! Exit code: `0` when the list is written. An empty root writes an empty list and says so.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use editorial::spelling;

/// `--wordlist [DIR]`: the word list built from every source under a root.
pub fn run(project_dir: &Path, root: &str) -> Result<i32> {
    let root = resolve(project_dir, root);

    let sources = spelling::sources(&root).with_context(|| format!("finding the dictionary sources under {}", root.display()))?;
    let list = spelling::build_split(&sources).with_context(|| format!("collecting the words under {}", root.display()))?;

    let whole = root.join("wordlist.txt");
    let held = root.join("wordlist-current.txt");

    let count = spelling::write(&list.words, &whole).with_context(|| format!("writing {}", whole.display()))?;
    let current = spelling::write(&list.current, &held).with_context(|| format!("writing {}", held.display()))?;

    let bytes = std::fs::metadata(&whole).map(|metadata| metadata.len()).unwrap_or(0);

    println!(
        "{} sources under {}, {} words ({:.1} MB), {} of them held by a current dictionary",
        sources.len(),
        root.display(),
        count,
        bytes as f64 / 1_000_000.0,
        current
    );

    Ok(0)
}

/// **The root the reader named**, resolved against the project directory when it is not absolute.
fn resolve(project_dir: &Path, root: &str) -> PathBuf {
    let named = PathBuf::from(root);
    if named.is_absolute() {
        return named;
    }
    project_dir.join(named)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absolute_root_is_taken_as_it_stands() {
        let resolved = resolve(Path::new("/Users/r2/Desktop/Cruncher"), "/tmp/dictionaries");

        assert_eq!(resolved, PathBuf::from("/tmp/dictionaries"));
    }

    #[test]
    fn a_relative_root_is_taken_under_the_project() {
        let resolved = resolve(Path::new("/Users/r2/Desktop/Cruncher"), "dictionary");

        assert_eq!(resolved, PathBuf::from("/Users/r2/Desktop/Cruncher/dictionary"));
    }
}