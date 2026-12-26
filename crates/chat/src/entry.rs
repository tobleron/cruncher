//! The archive entry a document's chat reads from (task 00244, Phase 4).
//!
//! This is the Python `_archive_path` / `resolve_archive` boundary. A loose entry is
//! read straight off disk — its `chunks_adoc/` may hold a thousand files and an
//! `original.pdf` of hundreds of megabytes, and retrieving one chapter should not load
//! the whole entry. A compressed entry is unpacked into memory through
//! `archive::resolve` and read out of the payload, which is the only way the members
//! exist outside the `payload.lzma` tar.
//!
//! Both paths answer the same three questions: which chunk files does this entry hold,
//! what is in one of them, and does a named file exist at all.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::ChatError;

/// One entry of the live library, resolved for reading.
#[derive(Debug)]
pub struct ArchiveEntry {
    document: String,
    directory: PathBuf,
    /// `Some` only for a compressed entry, where the members exist only in memory.
    payload: Option<archive::Members>,
}

impl ArchiveEntry {
    /// Resolve `archive_dir/<document>`. Compressed entries are unpacked here.
    pub fn resolve(archive_dir: impl AsRef<Path>, document: &str) -> Result<Self, ChatError> {
        let directory = archive_dir.as_ref().join(document);
        if !directory.is_dir() {
            return Err(ChatError::Entry { path: directory });
        }
        let payload = if archive::is_compressed(&directory) {
            Some(archive::resolve(&directory)?)
        } else {
            None
        };
        Ok(ArchiveEntry { document: document.to_string(), directory, payload })
    }

    pub fn document(&self) -> &str {
        &self.document
    }

    /// The directory a loose entry reads from; `None` on a packed one.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// True when the entry's source is an EPUB, which is what changes how a chunk's
    /// page range and source range are read.
    pub fn is_epub(&self) -> bool {
        self.has_file("original.epub")
    }

    pub fn has_chunks(&self) -> bool {
        match &self.payload {
            Some(members) => members
                .0
                .keys()
                .any(|key| key.starts_with("chunks_adoc/") || key.starts_with("chunks_md/")),
            None => self.directory.join("chunks_adoc").is_dir() || self.directory.join("chunks_md").is_dir(),
        }
    }

    /// **The directory this entry's chunks are read from** (task `00336`, leg C).
    ///
    /// The derived copy wins wherever the entry carries it — the reader's decision 4: *"the chat reads the
    /// derived markdown"* — and the canonical directory is read when there is no derived copy, because the
    /// **14** live entries on this machine were carried before the migration and hold `chunks_adoc/*.md` alone.
    /// Measured, and it is why the fallback is here rather than in a caller: with `chunks_md/` asked for alone, both
    /// chat parity jobs — which run on every test — came back *"No relevant chunks found"* over an entry whose
    /// chunks are on disk. The fallback retires when the entries are re-carried with both copies.
    fn chunk_dir(&self) -> &'static str {
        let derived = match &self.payload {
            Some(members) => members.0.keys().any(|key| archive::is_derived_chunk(key)),
            None => self.directory.join("chunks_md").is_dir(),
        };
        if derived { "chunks_md" } else { "chunks_adoc" }
    }

    /// Every chunk file name, sorted. Sorting is what makes a run reproducible: the
    /// Python side iterates an unsorted glob, and the tie-break in the ranking is the
    /// order it happens to get.
    pub fn chunk_names(&self) -> Vec<String> {
        match &self.payload {
            Some(members) => members
                .0
                .keys()
                .filter(|key| key.starts_with(&format!("{}/", self.chunk_dir())) && key.ends_with(".md"))
                .map(|key| key[self.chunk_dir().len() + 1..].to_string())
                .collect(),
            None => {
                let listing = std::fs::read_dir(self.directory.join(self.chunk_dir()));
                let Ok(listing) = listing else { return Vec::new() };
                let mut names: Vec<String> = listing
                    .filter_map(Result::ok)
                    .map(|child| child.file_name().to_string_lossy().into_owned())
                    .filter(|name| name.ends_with(".md"))
                    .collect();
                names.sort();
                names
            }
        }
    }

    /// One chunk file's text, `None` when it is absent or is not valid UTF-8.
    pub fn chunk(&self, name: &str) -> Option<String> {
        self.read_text(&format!("{}/{name}", self.chunk_dir()))
    }

    pub fn has_file(&self, relative: &str) -> bool {
        match &self.payload {
            Some(members) => members.get(relative).is_some(),
            None => self.directory.join(relative).is_file(),
        }
    }

    /// Read any member of the entry by its path relative to the entry directory. A loose
    /// member is read from the file system, a packed one out of the payload.
    pub fn read_bytes(&self, relative: &str) -> Option<Vec<u8>> {
        match &self.payload {
            Some(members) => members.get(relative).map(<[u8]>::to_vec),
            None => std::fs::read(self.directory.join(relative)).ok(),
        }
    }

    /// Read a text member, with Python's universal newlines applied: a text-mode read
    /// turns `\r\n` and a lone `\r` into `\n`, so the chunk text this stage scores is
    /// the text the pipeline indexed.
    pub fn read_text(&self, relative: &str) -> Option<String> {
        self.read_bytes(relative)
            .map(|bytes| universal_newlines(&String::from_utf8_lossy(&bytes)))
    }

    /// The chunk files with their text, for an index build over the whole entry.
    pub fn all_chunks(&self) -> Vec<(String, String)> {
        self.chunk_names()
            .into_iter()
            .filter_map(|name| self.chunk(&name).map(|content| (name, content)))
            .collect()
    }

    /// A one-line summary of the entry's state, used as the cache key.
    ///
    /// The Python side keys its caches on a chunk file's `(mtime_ns, size)`; this keys
    /// on the same two facts for the whole directory in one pass, so reprocessing a
    /// document invalidates the cache the same way and one stat pass replaces one per
    /// chunk.
    pub fn fingerprint(&self) -> EntryFingerprint {
        let mut members = BTreeMap::new();
        if let Some(payload) = &self.payload {
            for key in payload.0.keys() {
                members.insert(key.clone(), payload.get(key).map(|bytes| bytes.len()).unwrap_or(0));
            }
        } else {
            collect_sizes(&self.directory, "", &mut members);
        }
        EntryFingerprint { sizes: members }
    }
}

/// `\r\n` and a lone `\r` become `\n`, the way Python's text-mode read does it.
pub fn universal_newlines(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_string();
    }
    let mut normalised = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        if character != '\r' {
            normalised.push(character);
            continue;
        }
        if characters.peek() == Some(&'\n') {
            let _ = characters.next();
        }
        normalised.push('\n');
    }
    normalised
}

/// What the entry holds, by name and size. Enough to tell a stale cache from a fresh one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryFingerprint {
    sizes: BTreeMap<String, usize>,
}

impl EntryFingerprint {
    /// A stable description of the entry's contents.
    pub fn describe(&self) -> String {
        self.sizes
            .iter()
            .map(|(name, size)| format!("{name}:{size}"))
            .collect::<Vec<String>>()
            .join("|")
    }
}

fn collect_sizes(directory: &Path, prefix: &str, sizes: &mut BTreeMap<String, usize>) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let key = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        if path.is_dir() {
            collect_sizes(&path, &key, sizes);
        } else if let Ok(metadata) = path.metadata() {
            sizes.insert(key, metadata.len() as usize);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_mode_reads_normalise_carriage_returns() {
        // Python's text-mode read turns `\r\n` and a lone `\r` into `\n`; a chunk file
        // with CRLF line endings is why one book's evidence hashes disagreed before this.
        assert_eq!(universal_newlines("a\r\nb\rc\n"), "a\nb\nc\n");
        assert_eq!(universal_newlines("plain text"), "plain text");
        assert_eq!(universal_newlines(""), "");
    }
}
