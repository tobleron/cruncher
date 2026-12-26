//! Cross-document search (task 00244, Phase 7): `cross_document_search` from
//! `_python_scripts/web_docs.py`.
//!
//! Every live entry's chunks for one query, ranked by the same BM25 retrieval the chat
//! uses, then merged so a duplicated book cannot inflate the rankings or repeat the same
//! evidence. The web app's `/api/search` is this call, and the payload it answers with —
//! the snippet, the excerpt, the page range — is the caller's: **the ranking is not
//! re-implemented there**, which is what this module exists to keep true.
//!
//! Two pieces of the Python original are reproduced here because they decide what a
//! reader sees: the canonical name an entry is reported under (`canonical_archive_name`,
//! the same tie-break `--cleanup-superseded` uses) and the content fingerprint the
//! dedupe keys on (`compute_content_fingerprint`, a digest over the normalised chunk text
//! rather than over file sizes — two entries holding the same book carry the same one
//! whatever they were named).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::entry::ArchiveEntry;
use crate::error::ChatError;
use crate::retrieve::{Request, Retriever};
use crate::score::Hit;

/// One ranked hit, with the entry it was found in and that entry's content fingerprint.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranked {
    /// The canonical live entry the hit is reported under.
    pub name: String,
    /// The entry's content fingerprint, empty when it has no chunks.
    pub fingerprint: String,
    pub hit: Hit,
}

/// The live library ranked for one query: every valid entry's hits, ordered by score and
/// name and deduped by fingerprint and chunk file. **Not truncated** — the caller takes
/// the top `n` and reports how many there were before it did.
pub fn cross_document(retriever: &Retriever, query: &str, per_entry: usize) -> Result<Vec<Ranked>, ChatError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let archive_dir = retriever.archive_dir();
    let mut rows: Vec<Ranked> = Vec::new();
    for directory in archive::live_entries(archive_dir) {
        let name = directory.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
        // An entry `cksum` does not vouch for is skipped, not searched: a half-written entry
        // would otherwise rank its fragments against whole books.
        if !archive::validity::entry_valid(&directory, None) {
            continue;
        }
        let entry = retriever.entry(&name)?;
        let fingerprint = content_fingerprint(&entry).unwrap_or_default();
        let canonical = canonical_name(archive_dir, &name);
        for hit in retriever.retrieve(&Request::keyword(&name, query, per_entry))? {
            // `Ranked` owns the name and the fingerprint, and every hit of an entry
            // reports the same pair, so each row carries its own copy.
            rows.push(Ranked { name: canonical.clone(), fingerprint: fingerprint.clone(), hit });
        }
    }

    // `sorted(results, key=lambda r: (r["score"], r["name"]), reverse=True)`: highest score
    // first, and between equal scores the canonical name descending. The sort is stable, so
    // two rows that tie on both keep the order the library was walked in.
    rows.sort_by(|left, right| {
        right
            .hit
            .score
            .partial_cmp(&left.hit.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| right.name.cmp(&left.name))
    });

    // Merge duplicates by content fingerprint, so a duplicated book cannot appear twice.
    // An entry with no chunks has no fingerprint, and its name stands in (`name:<name>`).
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut unique: Vec<Ranked> = Vec::new();
    for row in rows {
        let key = (
            if row.fingerprint.is_empty() { format!("name:{}", row.name) } else { row.fingerprint.clone() },
            row.hit.file.clone(),
        );
        if seen.insert(key) {
            unique.push(row);
        }
    }
    Ok(unique)
}

/// `compute_content_fingerprint`: a SHA-256 over every chunk's normalised text, `None`
/// when the entry holds no chunks.
pub fn content_fingerprint(entry: &ArchiveEntry) -> Option<String> {
    let chunks = entry.all_chunks();
    if chunks.is_empty() {
        return None;
    }
    let mut hasher = Sha256::new();
    for (_, content) in &chunks {
        hasher.update(normalise(content).as_bytes());
    }
    Some(hex::encode(hasher.finalize()))
}

/// `_normalize_chunk_text`: heading markers and the `*Source: …*` line out (the second
/// embeds the source filename, so two copies of one book normalise alike), lowercased,
/// and every run of whitespace collapsed to one space.
fn normalise(text: &str) -> String {
    static HEADING: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    static SOURCE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    static WHITESPACE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let heading = HEADING.get_or_init(|| regex::Regex::new(r"^#+\s*").expect("the heading pattern compiles"));
    let source = SOURCE.get_or_init(|| regex::Regex::new(r"^\*source:.*\*$").expect("the source pattern compiles"));
    let whitespace = WHITESPACE.get_or_init(|| regex::Regex::new(r"\s+").expect("the whitespace pattern compiles"));

    // Python splits on `"\n"`, so a `\r` stays in the line and `str.strip()` takes it off.
    let lines: Vec<String> = text
        .to_lowercase()
        .lines()
        .map(|line| line.trim().to_string())
        .map(|line| heading.replace(&line, "").into_owned())
        .filter(|line| !source.is_match(line))
        .collect();
    whitespace.replace_all(&lines.join(" "), " ").trim().to_string()
}

/// `canonical_archive_name`: the live entry a name resolves to when several entries carry
/// the same checksum. The tie-break is the cleanup's — most chunks, then the one that
/// carries a summary, then the name — and an unresolvable name is returned unchanged so
/// a validation error still names what was asked for.
pub fn canonical_name(archive_dir: impl AsRef<Path>, name: &str) -> String {
    let archive_dir = archive_dir.as_ref();
    let requested = archive_dir.join(name);
    let parsed = match archive::parse_cksum(requested.join("cksum")) {
        Some(cksum) => cksum,
        None => return name.to_string(),
    };
    let candidates: Vec<PathBuf> = archive::live_entries(archive_dir)
        .into_iter()
        .filter(|entry| archive::parse_cksum(entry.join("cksum")).is_some_and(|cksum| cksum.digest == parsed.digest))
        .collect();
    if candidates.is_empty() {
        return name.to_string();
    }
    let mut ordered = candidates;
    // `min(candidates, key=(-chunks, not has_summary, name))`.
    ordered.sort_by(|left, right| {
        chunk_count(right)
            .cmp(&chunk_count(left))
            .then_with(|| has_summary(left).cmp(&has_summary(right)))
            .then_with(|| left.file_name().cmp(&right.file_name()))
    });
    ordered.first().map_or_else(|| name.to_string(), |entry| entry.file_name().map_or_else(|| name.to_string(), |file| file.to_string_lossy().into_owned()))
}

/// How many chunk files an entry holds. A packed entry has no `chunks_adoc/` on disk, and the
/// Python glob counts nothing there either.
fn chunk_count(entry: &Path) -> usize {
    std::fs::read_dir(entry.join("chunks_md"))
        .map(|listing| {
            listing
                .filter_map(Result::ok)
                .filter(|child| child.file_name().to_string_lossy().ends_with(".md"))
                .count()
        })
        .unwrap_or(0)
}

fn has_summary(entry: &Path) -> bool {
    entry.join("summaries").join("summary.json").is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_source_line_and_the_headings_leave_the_fingerprint_text() {
        // Two copies of one book, named differently, normalise to one text — which is what
        // the dedupe needs: the same evidence cannot rank twice under two names.
        let first = "# Chapter 1\n\n*Source: book_a.pdf, pages 1-4*\n\nThe  river runs north.\n";
        let second = "# Chapter 1\n\n*Source: book_b.pdf, pages 1-4*\n\nThe river runs north.\n";
        assert_eq!(normalise(first), normalise(second));
        assert_eq!(normalise(first), "chapter 1 the river runs north.");
    }

    #[test]
    fn a_page_break_survives_normalisation_as_a_word_seam() {
        // The marker is not stripped here — it is content the fingerprint hashes — but the
        // runs of whitespace around it collapse, so the digest does not move on reflow.
        assert_eq!(normalise("a\n\n\n--- PAGE BREAK ---\n\n\n\nb\n"), "a --- page break --- b");
    }

    #[test]
    fn an_unusable_name_is_reported_unchanged() {
        let dir = std::env::temp_dir().join("cruncher-cross-canonical");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("no_cksum")).expect("the entry");
        assert_eq!(canonical_name(&dir, "no_cksum"), "no_cksum", "no manifest, no resolution");
        assert_eq!(canonical_name(&dir, "not_there"), "not_there", "an entry that is not there");
        let _ = std::fs::remove_dir_all(&dir);
    }
}