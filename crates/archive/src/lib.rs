//! Reading and verifying archive entries (task 00244, Phase 2).
//!
//! The Python side writes them (`_python_scripts/archive/archive_store.py` for the loose
//! layout and `integrity.json`, `compressed_store.py` for `payload.lzma` +
//! `manifest.json`); this crate reads both layouts and proves the same entry
//! verifies. The layout itself is recorded in `docs/adr/lzma-compressed-archive-design.md`
//! and `AGENTS.md` → *Archive Structure*, and nothing here changes it.
//!
//! Two facts the reader needs before using this:
//!
//! - a **legacy entry has no `integrity.json`**, and an absent one is not an
//!   error — `verify_integrity` reports it as `Legacy`, not as a failure;
//! - a compressed entry keeps `cksum` plain and carries its per-artefact digests
//!   in `manifest.json`, so `sha256sum -c cksum` cannot work inside it: the file
//!   `cksum` names is inside the payload.

pub mod error;
pub mod writer;
pub mod validity;

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use error::ArchiveError;
use sha2::{Digest, Sha256};

/// Directories under `data/archive/` that are not document entries.
///
/// `_chunk_samples` was the fourth until 2026-12-16: it held nine of the superseded chunk set's 361
/// chunks for the comparison `00288` is made against, and the reader asked for them gone once the entry
/// carries the re-cut set. The reason it gives — *"the whole set is tracked in git, so any of it comes back
/// by `git show`"* — stopped holding on 2026-12-18 (task `00336`, leg 0): the generated text left git and the
/// history was trimmed, so a sample now comes back by re-running the leg, not by `git show`.
pub const NON_LIVE_ARCHIVE_DIRS: [&str; 3] = ["_templates", "_superseded", "_ui_legacy"];

/// Artefacts derived from other files, so their absence is not corruption.
///
/// Two entries are exact names and one is a directory prefix. `figures/` is `00287` step 2's figures, derived
/// from the archived original exactly as `search_index.json` is derived from the chunks — `00251`'s Fix 3
/// rule puts both in this category — so an entry whose figures were pruned still verifies.
/// `confidence.tsv` joins them by the same rule (task `00302`, `docs/adr/per-page-confidence.md`): one line
/// per page of `00280`'s score, arithmetic over the page facts the entry already carries, so an entry
/// written before the line existed verifies without it.
///
/// **The book's own text joins them** (task `00336`, leg 0). The reader, 2026-12-18: *"these chunks are ebook
/// generated and any such thing should not be uploaded to git"* — so a clone holds no book text and still has to
/// verify. Every generated member of an entry is therefore **rebuildable rather than missing**, which is the same
/// judgement `search_index.json` and `figures/` already carry: derived from files the entry keeps, and
/// reproduced by re-running the leg that wrote it. Measured before the change: **4 590** tracked files under
/// `data/archive/`, **56 MB**, `.git` **268 MB**; after, **32** tracked files and `.git` **38 MB**.
/// **`figures.tsv` joins them by the same rule** (task `00289`): one row per cited picture — its kind, the vector
/// drawn for it, the cost and the reason — arithmetic and readings over the pictures the entry already carries, so
/// an entry written before the redraw ran verifies without it. **`00290` reads it back** to find the pages the
/// vector leg worked on, which is why its absence is tolerated rather than an error. **`readback.tsv` joins them by
/// the same rule** (task `00290`): one row per hard page — the reason it was read back, the page's answer against
/// the text written from it, the cost — a reading over the pages the entry already names, so an entry written
/// before the read-back ran verifies without it. **`keypoints.json` joins them by the same rule** (task `00294`):
/// the 50–100 keypoint topics the book turns on, each with the page range it belongs to and the measurement of the
/// set — generated from the book's own text and not from anything the entry carries, so an entry written before the
/// leg ran verifies without it.
pub const REBUILDABLE_ARCHIVE_FILES: [&str; 27] = [
    "search_index.json",
    "book.adoc",
    "book.md",
    // **The summary edition joins them by the same rule** (task `00293`, step 4): one section per chapter over the
    // per-chapter summaries the entry already carries, so it is arranged rather than generated and an entry written
    // before the assembly ran verifies without it. One name per rendering, the same pair `book.adoc` and `book.md`
    // carry.
    "book-summaries.adoc",
    "book-summaries.md",
    // **The two artefacts a reader takes away** (`00368`). Both are generated from the assembled book and neither is
    // source, so an entry written before the publisher ran still verifies — the same reason `book.adoc` is here.
    "book.epub",
    "book.pdf",
    "figures/",
    "confidence.tsv",
    "figures.tsv",
    "readback.tsv",
    "keypoints.json",
    "chunks_adoc/",
    "chunks_md/",
    "summaries/",
    "map.yaml",
    "_Summary.md",
    "_Polished.md",
    // **The picture leg's own record joins them by the reader's ruling of 2026-12-24**: *"mark the entry so the leg
    // runs once."* The restoration is one pass, so the entry carries that it has been through it and a second assembly
    // leaves the pictures alone. It is derived rather than source for the same reason `_Polished.md` is — an entry
    // written before the leg ran verifies without it, and the leg runs again on one.
    "_Picture_leg.md",
    "assessment.tsv",
    // **The per-element confidence joins them by the same rule** (task `00397`, step 4): derived from the entry's own
    // chapters and its own pages, so an entry written before the run verifies without it. `check.tsv` is not here and
    // that is the difference — the check's rows are the reader's guarantee's own record, and this file is a measurement
    // of it that any run reproduces.
    "element-confidence.tsv",
    // **The pass joins them by the same rule** (task `00398`, step 4): the crop, the gates and the answers are a
    // measurement of the entry's own pages and chapters, so an entry written before the run verifies without it — and
    // the endpoint's drift is **2.6 %** of tokens between two runs on one page, which is exactly why the artefact is
    // derived and not source.
    "element-pass.tsv",
    "defects.tsv",
    "analysis.json",
    "routes.tsv",
    "yolo26-list-measurement.json",
    // **The repaired scan joins them by the same rule** (`00347`, carried by `00361` step 1): the pages are the
    // entry's own and the layer is generated from them, so an entry written before the leg ran verifies without it —
    // and the original stays beside it untouched, which is the leg's own third criterion.
    "repaired.pdf",
];

/// The two directories an entry's chunks live in (task `00336`, leg C). One pair of names, because the
/// reader's decision 1 makes them two renderings of one assembly and every reader has to pick between them.
///
/// **Each name says what the folder holds and not who reads it** (task `00406`, the reader, 2026-12-24: *"we need to
/// do some folder renames to be more accurate"*, narrowed the same day: *"sorry make it chunks_adoc chunks_md more
/// compact this way"*). **The two names this replaced hid the same fact from the reader**: `chunks/` did not say
/// AsciiDoc and `llm/` did not say markdown — it said who reads the file, which is a second fact about it and not what
/// it is — so a reader meeting either in a directory listing had to open a document to learn what it held. **The pair
/// names the mark and nothing else**, so the two folders read alike in a listing and differ only in what they carry.
pub const CANONICAL_CHUNKS_DIR: &str = "chunks_adoc";
pub const DERIVED_CHUNKS_DIR: &str = "chunks_md";

/// **The keypoint set an entry carries** (task `00294`) — one name, so the route that writes it, the manifest that
/// records it and the app that reads it meet one spelling rather than three literals.
pub const KEYPOINTS_FILE: &str = "keypoints.json";

/// The entry's **derived** chunks: `chunks_md/*.md` (task `00336`, leg C).
///
/// **One predicate, because eight readers were carrying the same literal pair.** The canonical edition is
/// `chunks_adoc/*.adoc` and the reader's decision 4 puts the chat, the index and the app on the derived copy, so a
/// reader that filters `starts_with("chunks_adoc/") && ends_with(".md")` finds **nothing** the moment the canonical
/// directory moves — measured: `--build-index` reported *"no chunks"* and `--assess-entry` assessed **0** over
/// the carried entry. Each of those is a directory or an extension constant and not a rule, which is why the
/// question is asked here once and answered from one place.
#[must_use]
pub fn is_derived_chunk(path: &str) -> bool {
    path.starts_with(&format!("{DERIVED_CHUNKS_DIR}/")) && path.ends_with(".md")
}

/// **The directory an entry's chunks are read from** (task `00336`, leg G) — the directory half of
/// [`is_derived_chunk`], for a reader that holds a path rather than a manifest key.
///
/// The derived copy wins wherever the entry carries it, because the reader's decision 4 puts everything that
/// reads the book on it. The canonical directory is read when an entry carries **no** derived copy: the live
/// entries carried before the migration hold `chunks_adoc/*.md` alone, and asking for `chunks_md/` alone reported *"no
/// chunks"* over an entry with **363** on disk. The fallback retires when those entries are re-carried with
/// both copies.
#[must_use]
pub fn chunk_dir(entry: &std::path::Path) -> &'static str {
    Edition::Derived.chunk_dir(entry)
}

/// **Which rendering of the book a reader reads** (task `00336`, leg 3).
///
/// The reader's decision 1 makes the two copies two renderings of one assembly, and decision 4 puts the chat, the
/// index and the app on the derived one — so `Derived` is the default and every reader keeps it by taking the
/// default. **The canonical copy is the reader's own view**, and the reader's sweep is named on it: *"we need to
/// do a sweep on the adoc output"*. The two differ past the marks in four measured classes over the carried
/// **356** pairs — figure placement **146** hunks, footnote shape **16**, contents leaders **8**, other **12** —
/// and **215** pairs are identical, so a sweep on the derived copy would count the picture's slot lines as
/// defects and miss where the picture sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edition {
    /// `chunks_md/*.md` — the derived copy, what the chat, the index and the app read.
    #[default]
    Derived,
    /// `chunks_adoc/*.adoc` — the canonical edition, the reader's own view.
    Canonical,
}

impl Edition {
    /// The directory this rendering lives in.
    #[must_use]
    pub const fn directory(self) -> &'static str {
        match self {
            Edition::Derived => DERIVED_CHUNKS_DIR,
            Edition::Canonical => CANONICAL_CHUNKS_DIR,
        }
    }

    /// **Whether a manifest key is one of this rendering's chunks.**
    ///
    /// The derived copy is **one extension**, because `chunks_md/` was written after the migration and nothing else
    /// lands there. The canonical copy is **the directory and not the extension**, because the entries carried
    /// before the migration hold `chunks_adoc/*.md` and the ones after it hold `chunks_adoc/*.adoc` — the question a reader
    /// asks is which copy, and a legacy entry still reads.
    #[must_use]
    pub fn is_chunk(self, path: &str) -> bool {
        match self {
            Edition::Derived => path.starts_with(&format!("{DERIVED_CHUNKS_DIR}/")) && path.ends_with(".md"),
            Edition::Canonical => path.starts_with(&format!("{CANONICAL_CHUNKS_DIR}/")),
        }
    }

    /// **The directory an entry's chunks are read from**, falling back to the other copy where the entry carries
    /// only one. Symmetric: each rendering prefers its own directory and takes the other when it is absent.
    #[must_use]
    pub fn chunk_dir(self, entry: &std::path::Path) -> &'static str {
        let preferred = self.directory();
        let other = match self {
            Edition::Derived => CANONICAL_CHUNKS_DIR,
            Edition::Canonical => DERIVED_CHUNKS_DIR,
        };

        if entry.join(preferred).is_dir() { preferred } else { other }
    }

    /// **From the environment**, so a reader's choice is one variable and not a second constant beside it.
    ///
    /// `DATA_CRUNCHER_CHUNK_EDITION=adoc` or `=canonical` reads the canonical edition; anything else — unset,
    /// misspelt, `md` — is the derived copy, which is the default every reader already takes.
    #[must_use]
    pub fn from_environment() -> Self {
        match std::env::var("DATA_CRUNCHER_CHUNK_EDITION").ok().as_deref() {
            Some(value) if matches!(value.trim(), "adoc" | "canonical" | "asciidoc") => Edition::Canonical,
            _ => Edition::Derived,
        }
    }
}

/// The per-page confidence artefact: one `<page>\t<score>` line per source page, the score
/// `extract::engine::confidence::of` computed for that page when the entry was processed.
/// Derived and rebuildable (see [`REBUILDABLE_ARCHIVE_FILES`]); hashed into `integrity.json`
/// when present, packed into a compressed entry's payload with the rest of its members.
pub const PER_PAGE_CONFIDENCE_FILE: &str = "confidence.tsv";

/// Whether an artefact the manifest names may be absent without the entry being corrupt.
///
/// A name ending in `/` is a **directory prefix** and matches every member below it; anything else is an
/// **exact file name**. The split matters now that the list carries both kinds: `chunks_adoc/` has to take every
/// chunk and `map.yaml` has to take only the map.
pub fn rebuildable(relative: &str) -> bool {
    REBUILDABLE_ARCHIVE_FILES.iter().any(|artefact| match artefact.strip_suffix('/') {
        Some(prefix) => relative.starts_with(prefix),
        None => relative == *artefact,
    })
}

/// The identity manifest line: a SHA-256 digest and the archived file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cksum {
    pub digest: String,
    pub filename: String,
}

/// What `verify_integrity` found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Integrity {
    /// `integrity.json` checked out, file by file.
    Verified { checked: usize },
    /// A compressed entry: `manifest.json` is its per-artefact record.
    Compressed { checked: usize },
    /// No manifest on disk — a legacy entry, not a failed one.
    Legacy,
}

/// The artefacts of an entry, resolved: loose files read off disk, a compressed
/// entry unpacked from its payload. Keyed by the relative path inside the entry.
#[derive(Debug, Clone, Default)]
pub struct Members(pub BTreeMap<String, Vec<u8>>);

impl Members {
    pub fn get(&self, relative: &str) -> Option<&[u8]> {
        self.0.get(relative).map(Vec::as_slice)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The per-page confidence lines this entry carries, in page order — `None` when the
    /// entry predates the artefact (`00302`), which is a fact about its age, not a failure.
    pub fn confidence(&self) -> Result<Option<Vec<(u32, f64)>>, ArchiveError> {
        match self.get(PER_PAGE_CONFIDENCE_FILE) {
            Some(bytes) => parse_confidence(bytes).map(Some),
            None => Ok(None),
        }
    }
}

/// Parse a `confidence.tsv`: one `<page>\t<score>` line per page (any whitespace between
/// the two fields reads), blank lines and `#` comments skipped, the result in page order.
///
/// Strict where the consumers need it (`00298`'s review queue, `00296`'s agreement
/// report): a malformed line, an unparseable page or score, or a page appearing twice
/// is an error naming its line, never a silently dropped or guessed value.
pub fn parse_confidence(bytes: &[u8]) -> Result<Vec<(u32, f64)>, ArchiveError> {
    let path = || PathBuf::from(PER_PAGE_CONFIDENCE_FILE);
    let text = std::str::from_utf8(bytes).map_err(|source| ArchiveError::Confidence {
        path: path(),
        message: format!("not UTF-8: {source}"),
    })?;
    let mut scores: Vec<(u32, f64)> = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let numbered = index + 1;
        let bad = |message: String| ArchiveError::Confidence {
            path: path(),
            message: format!("line {numbered}: {message}"),
        };
        let mut parts = line.split_whitespace();
        let (Some(page), Some(score), None) = (parts.next(), parts.next(), parts.next()) else {
            return Err(bad(format!("expected `<page> <score>`, found `{line}`")));
        };
        let page: u32 = page
            .parse()
            .map_err(|_| bad(format!("page `{page}` is not a page number")))?;
        let score: f64 = score
            .parse()
            .map_err(|_| bad(format!("score `{score}` is not a number")))?;
        if !score.is_finite() {
            return Err(bad(format!("score `{score}` is not finite")));
        }
        if scores.iter().any(|(seen, _)| *seen == page) {
            return Err(bad(format!("page {page} appears twice")));
        }
        scores.push((page, score));
    }
    scores.sort_by_key(|(page, _)| *page);
    Ok(scores)
}

pub fn sha256_of(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn read(path: impl AsRef<Path>) -> Result<Vec<u8>, ArchiveError> {
    let path = path.as_ref();
    fs::read(path).map_err(|source| ArchiveError::io(path, source))
}

/// True only for directory entries that belong to the live library.
///
/// **The rule is the folder's own name and not a list of names** (task `00410`, measured
/// 2026-12-26). A leading `_` is this tree's mark for *not a document entry* — `sessions/`
/// excludes `_Sessions.md` on it and `tasks/02_Done/` excludes `_index.md` — so the listing
/// reads the mark rather than naming folders, and a folder that appears later is skipped
/// without anyone extending a list. Measured: `--assemble-entry all` walked into
/// `data/archive/_chunk_samples` and returned exit **1** on *"carries no chapters to
/// assemble"* after all six real entries had assembled, because the constant below named
/// three folders and the fourth was not in it.
pub fn is_live_archive_dir(entry: &Path) -> bool {
    let named = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
    entry.is_dir() && !named.starts_with('_')
}

/// Every live entry under `data/archive/`, sorted by name.
pub fn live_entries(archive_dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let dir = archive_dir.as_ref();
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map(|listing| {
            listing.filter_map(Result::ok).map(|entry| entry.path())
                .filter(|path| is_live_archive_dir(path))
                .collect()
        })
        .unwrap_or_default();
    entries.sort();
    entries
}

/// The `cksum` line of an entry: `<sha256>  original.<ext>`. Never panics — an
/// unusable manifest is a `None`, the way the Python side treats it.
pub fn parse_cksum(path: impl AsRef<Path>) -> Option<Cksum> {
    parse_cksum_bytes(&read(path.as_ref()).ok()?)
}

/// The same reading, **over bytes and not over a path** (recurring `00002`, seam 3, run of 2026-12-27).
///
/// **The path form is not enough for a packed entry**, and the gap is what the seam leaked. `ui/src/originals.rs`
/// serves an entry's original, and in a compressed entry `cksum` lives *inside* `payload.lzma` — so the reader has
/// the manifest's bytes in hand and no path to give it. It re-derived the fact instead:
/// `cksum.lines().next()?.split_whitespace().nth(1)?`, which reads the second field and **accepts any manifest**,
/// while this reader checks the digest is 64 hex characters and rejects an empty name. Two readers of one file, and
/// the weaker one is the one in front of the reader. The bytes are the shared input, so the reading lives here once.
pub fn parse_cksum_bytes(bytes: &[u8]) -> Option<Cksum> {
    let text = std::str::from_utf8(bytes).ok()?.trim_end();
    let (digest, rest) = text.split_once(|c: char| c.is_whitespace())?;
    if digest.len() != 64 || !digest.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let filename = rest.trim_start().to_string();
    if filename.is_empty() {
        return None;
    }
    Some(Cksum { digest: digest.to_ascii_lowercase(), filename })
}

/// Locate the live entry whose `cksum` carries this digest.
pub fn find_entry(archive_dir: impl AsRef<Path>, checksum: &str) -> Option<PathBuf> {
    let wanted = checksum.to_ascii_lowercase();
    live_entries(archive_dir.as_ref())
        .into_iter()
        .find(|entry| parse_cksum(entry.join("cksum")).is_some_and(|cksum| cksum.digest == wanted))
}

/// True when the entry is packed into `payload.lzma` + `manifest.json`.
pub fn is_compressed(entry: impl AsRef<Path>) -> bool {
    let dir = entry.as_ref();
    dir.join("payload.lzma").is_file() && dir.join("manifest.json").is_file()
}

/// Every artefact of an entry, resolved off disk or out of the payload.
pub fn resolve(entry: impl AsRef<Path>) -> Result<Members, ArchiveError> {
    let dir = entry.as_ref();
    if !dir.is_dir() {
        return Err(ArchiveError::Entry { path: dir.to_path_buf() });
    }
    if !is_compressed(dir) {
        return Ok(loose_members(dir));
    }
    let manifest = read_manifest(dir)?;
    let payload_path = dir.join("payload.lzma");
    let compressed = read(&payload_path)?;
    // The payload is an xz container written by Python's `lzma.compress`
    // (`compressed_store.pack`), so it is decompressed here rather than read raw.
    let mut tar_bytes = Vec::new();
    xz2::read::XzDecoder::new(compressed.as_slice())
        .read_to_end(&mut tar_bytes)
        .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?;
    let tar = std::io::Cursor::new(tar_bytes);
    let mut members = BTreeMap::new();
    for decoded in tar::Archive::new(tar).entries()
        .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?
    {
        let mut entry = decoded
            .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?;
        let path = entry.path()
            .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?
            .to_string_lossy()
            .into_owned();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)
            .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?;
        members.insert(path, bytes);
    }
    // Every recorded member has to be in the payload, at the recorded size. The
    // archived original is one of them: `pack` stores it inside the payload and
    // records it in `members` as well as in `original`.
    for recorded in manifest.members.iter() {
        match members.get(&recorded.path) {
            None => return Err(ArchiveError::Payload {
                path: dir.to_path_buf(),
                message: format!("member {} is missing from the payload", recorded.path),
            }),
            Some(bytes) if bytes.len() != recorded.size => return Err(ArchiveError::Payload {
                path: dir.to_path_buf(),
                message: format!("member {} is {} bytes, the manifest records {}", recorded.path, bytes.len(), recorded.size),
            }),
            Some(_) => {}
        }
    }
    Ok(Members(members))
}

fn loose_members(dir: &Path) -> Members {
    let mut members = BTreeMap::new();
    collect_into(dir, "", &mut members);
    Members(members)
}

/// Read every file under `dir`, keyed by its path **relative to `dir`** — so the
/// recursion carries the prefix down and a chunk stays at `chunks_adoc/<file>`, the
/// path `integrity.json` and `manifest.json` record it under.
fn collect_into(dir: &Path, prefix: &str, members: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let key = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        if path.is_dir() {
            collect_into(&path, &key, members);
        } else if let Ok(bytes) = read(&path) {
            members.insert(key, bytes);
        }
    }
}

/// A compressed entry's `manifest.json`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub algorithm: String,
    pub members: Vec<ManifestMember>,
    /// The archived original, recorded under `name` rather than `path`.
    #[serde(default)]
    pub original: Option<ManifestOriginal>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ManifestMember {
    pub path: String,
    pub sha256: String,
    pub size: usize,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ManifestOriginal {
    pub name: String,
    pub sha256: String,
    pub size: usize,
}

impl Manifest {
    /// Every recorded artefact — the member list and the archived original —
    /// as `(name, sha256, size)`, which is what verification walks.
    pub fn records(&self) -> Vec<(&str, &str, usize)> {
        self.members
            .iter()
            .map(|member| (member.path.as_str(), member.sha256.as_str(), member.size))
            .chain(self.original.iter().map(|original| {
                (original.name.as_str(), original.sha256.as_str(), original.size)
            }))
            .collect()
    }
}

fn read_manifest(dir: &Path) -> Result<Manifest, ArchiveError> {
    let path = dir.join("manifest.json");
    if !path.is_file() {
        return Err(ArchiveError::Manifest { path, message: "missing".to_string() });
    }
    let bytes = read(&path)?;
    serde_json::from_slice(&bytes)
        .map_err(|source| ArchiveError::Manifest { path, message: source.to_string() })
}

/// Verify the archived original against the digest `cksum` records.
pub fn verify_checksum(entry: impl AsRef<Path>) -> Result<Cksum, ArchiveError> {
    let dir = entry.as_ref();
    let cksum_path = dir.join("cksum");
    let cksum = parse_cksum(&cksum_path).ok_or_else(|| ArchiveError::Cksum {
        path: cksum_path,
        message: "missing or unreadable".to_string(),
    })?;
    let members = resolve(dir)?;
    let bytes = members.get(&cksum.filename).ok_or_else(|| ArchiveError::Checksum {
        member: cksum.filename.clone(),
        recorded: cksum.digest.clone(),
        found: "absent".to_string(),
    })?;
    let found = sha256_of(bytes);
    if found != cksum.digest {
        return Err(ArchiveError::Checksum {
            member: cksum.filename.clone(),
            recorded: cksum.digest.clone(),
            found,
        });
    }
    Ok(cksum)
}

/// Verify an entry against the record it carries: `integrity.json` on a loose
/// entry, `manifest.json` on a compressed one.
pub fn verify_integrity(entry: impl AsRef<Path>) -> Result<Integrity, ArchiveError> {
    let dir = entry.as_ref();
    if is_compressed(dir) {
        let manifest = read_manifest(dir)?;
        if manifest.algorithm != "sha256" {
            return Err(ArchiveError::Manifest {
                path: dir.join("manifest.json"),
                message: format!("algorithm {}", manifest.algorithm),
            });
        }
        let members = resolve(dir)?;
        let mut checked = 0;
        for (name, digest, _size) in manifest.records() {
            let bytes = members.get(name).ok_or_else(|| ArchiveError::Integrity {
                path: dir.to_path_buf(),
                message: format!("{name} is missing from the payload"),
            })?;
            if sha256_of(bytes) != digest {
                return Err(ArchiveError::Integrity {
                    path: dir.to_path_buf(),
                    message: format!("checksum mismatch: {name}"),
                });
            }
            checked += 1;
        }
        return Ok(Integrity::Compressed { checked });
    }

    let manifest_path = dir.join("integrity.json");
    if !manifest_path.is_file() {
        return Ok(Integrity::Legacy);
    }
    let value: serde_json::Value = serde_json::from_slice(&read(&manifest_path)?)
        .map_err(|source| ArchiveError::Integrity { path: manifest_path.clone(), message: source.to_string() })?;
    let files = value.get("files").and_then(|files| files.as_object()).ok_or_else(|| ArchiveError::Integrity {
        path: manifest_path.clone(),
        message: "invalid integrity manifest format".to_string(),
    })?;
    if value.get("algorithm").and_then(|v| v.as_str()) != Some("sha256") {
        return Err(ArchiveError::Integrity {
            path: manifest_path,
            message: "algorithm is not sha256".to_string(),
        });
    }
    let members = resolve(dir)?;
    let mut checked = 0;
    for (relative, digest) in files {
        let digest = digest.as_str().ok_or_else(|| ArchiveError::Integrity {
            path: dir.to_path_buf(),
            message: format!("{} records a non-string digest", relative),
        })?;
        match members.get(relative) {
            None if rebuildable(relative) => continue,
            None => return Err(ArchiveError::Integrity {
                path: dir.to_path_buf(),
                message: format!("Integrity manifest file is missing: {relative}"),
            }),
            Some(bytes) if sha256_of(bytes) != digest => return Err(ArchiveError::Integrity {
                path: dir.to_path_buf(),
                message: format!("Checksum mismatch: {relative}"),
            }),
            Some(_) => checked += 1,
        }
    }
    Ok(Integrity::Verified { checked })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// **The derived copy wins, and the canonical one is the fallback** (task `00336`, leg G). Both halves are
    /// measured: an entry carrying `chunks_md/` is read from `chunks_md/`, and an entry carried before the migration — which
    /// holds `chunks_adoc/*.md` alone — still reads, because asking for `chunks_md/` alone reported *"no chunks"* over an
    /// entry with **363** on disk.
    #[test]
    fn the_derived_directory_is_read_wherever_an_entry_carries_it() {
        let scratch = std::env::temp_dir().join("cruncher-archive-chunk-dir");
        let both = scratch.join("both");
        let legacy = scratch.join("legacy");
        fs::create_dir_all(both.join(DERIVED_CHUNKS_DIR)).expect("temp dir");
        fs::create_dir_all(both.join(CANONICAL_CHUNKS_DIR)).expect("temp dir");
        fs::create_dir_all(legacy.join(CANONICAL_CHUNKS_DIR)).expect("temp dir");

        assert_eq!(chunk_dir(&both), DERIVED_CHUNKS_DIR, "the derived copy is what the readers read");
        assert_eq!(chunk_dir(&legacy), CANONICAL_CHUNKS_DIR, "an entry carried before the migration still reads");
    }

    /// **The reader's sweep reads the canonical copy** (task `00336`, leg 3) — *"we need to do a sweep on the adoc
    /// output"* — and the choice is symmetric, so an entry carrying only the derived copy still reads.
    #[test]
    fn the_canonical_copy_is_read_wherever_an_entry_carries_it() {
        let scratch = std::env::temp_dir().join("cruncher-archive-edition");
        let both = scratch.join("both");
        let derived_only = scratch.join("derived-only");
        fs::create_dir_all(both.join(DERIVED_CHUNKS_DIR)).expect("temp dir");
        fs::create_dir_all(both.join(CANONICAL_CHUNKS_DIR)).expect("temp dir");
        fs::create_dir_all(derived_only.join(DERIVED_CHUNKS_DIR)).expect("temp dir");

        assert_eq!(Edition::Canonical.chunk_dir(&both), CANONICAL_CHUNKS_DIR, "the reader's own view is read");
        assert_eq!(Edition::Canonical.chunk_dir(&derived_only), DERIVED_CHUNKS_DIR, "the fallback is symmetric");
        assert_eq!(Edition::Derived.chunk_dir(&derived_only), DERIVED_CHUNKS_DIR);
    }

    /// **The two renderings pick different files, and neither takes the other's** — the derived copy by extension
    /// because `chunks_md/` was written after the migration, and the canonical copy by directory because the entries
    /// carried before it hold `chunks_adoc/*.md` and the ones after it hold `chunks_adoc/*.adoc`.
    #[test]
    fn each_rendering_reads_its_own_files_and_not_the_others() {
        assert!(Edition::Derived.is_chunk("chunks_md/00000_Cover.md"));
        assert!(!Edition::Derived.is_chunk("chunks_adoc/00000_Cover.adoc"), "the canonical copy is not derived");

        assert!(Edition::Canonical.is_chunk("chunks_adoc/00000_Cover.adoc"), "the reader's own view");
        assert!(Edition::Canonical.is_chunk("chunks_adoc/00000_Cover.md"), "an entry carried before the migration");
        assert!(!Edition::Canonical.is_chunk("chunks_md/00000_Cover.md"), "the derived copy is not canonical");

        assert_eq!(chunk_dir(Path::new("x")), Edition::Derived.chunk_dir(Path::new("x")));
        assert!(is_derived_chunk("chunks_md/00000_Cover.md"), "the eight existing readers keep their predicate");
    }

    #[test]
    fn non_live_directories_are_not_entries() {
        let scratch = std::env::temp_dir().join("cruncher-archive-liveness");
        fs::create_dir_all(&scratch).expect("temp dir");
        assert!(is_live_archive_dir(&scratch), "a directory that is there is a candidate entry");
        for name in NON_LIVE_ARCHIVE_DIRS {
            fs::create_dir_all(scratch.join(name)).expect("temp dir");
            assert!(
                !is_live_archive_dir(&scratch.join(name)),
                "{name} is not an entry"
            );
        }
        // **The mark is the rule and not the list** (task `00410`): `_chunk_samples` was the fourth
        // non-entry folder and was in no list, so `--assemble-entry all` walked into it and returned
        // exit 1 after all six real entries had assembled.
        for name in ["_chunk_samples", "_anything_written_later"] {
            fs::create_dir_all(scratch.join(name)).expect("temp dir");
            assert!(
                !is_live_archive_dir(&scratch.join(name)),
                "{name} is not an entry either"
            );
        }
        assert!(!is_live_archive_dir(&scratch.join("missing")), "a path that is not there is not an entry");
        fs::remove_dir_all(&scratch).ok();
    }

    #[test]
    fn a_live_library_is_listed_and_the_snapshot_dirs_are_skipped() {
        let entries = live_entries(project_root().join("data").join("archive"));
        assert!(!entries.is_empty(), "the working tree carries a live library");
        assert!(entries.iter().all(|entry| is_live_archive_dir(entry)));
        assert!(entries.windows(2).all(|pair| pair[0] < pair[1]), "listed in order");
    }

    #[test]
    fn a_cksum_line_is_read_and_an_unusable_one_is_none() {
        let dir = std::env::temp_dir().join("cruncher-archive-cksum");
        fs::create_dir_all(&dir).expect("temp dir");
        let good = dir.join("cksum");
        fs::write(&good, format!("{}  original.pdf\n", "a".repeat(64))).expect("writes");
        assert_eq!(parse_cksum(&good), Some(Cksum {
            digest: "a".repeat(64),
            filename: "original.pdf".to_string(),
        }));
        let short = dir.join("short");
        fs::write(&short, "abc  original.pdf\n").expect("writes");
        assert_eq!(parse_cksum(&short), None);
        fs::remove_dir_all(&dir).ok();
    }

    /// **The bytes form and the path form are one reading** (recurring `00002`, seam 3, run of 2026-12-27). The path
    /// form delegates to it, so a packed entry — whose `cksum` sits inside `payload.lzma` and has no path — reads the
    /// manifest the same way a loose one does. Two readers of one file was the leak, and the weaker one was in front
    /// of the reader.
    #[test]
    fn the_bytes_form_agrees_with_the_path_form_on_the_same_manifest() {
        let dir = std::env::temp_dir().join("cruncher-archive-cksum-bytes");
        fs::create_dir_all(&dir).expect("temp dir");
        let manifest = format!("{}  original.pdf\n", "b".repeat(64));
        let path = dir.join("cksum");
        fs::write(&path, &manifest).expect("writes");

        assert_eq!(parse_cksum(&path), parse_cksum_bytes(manifest.as_bytes()));
        assert_eq!(
            parse_cksum_bytes(manifest.as_bytes()),
            Some(Cksum { digest: "b".repeat(64), filename: "original.pdf".to_string() })
        );

        // The same manifest truncated is `None` on both sides, which is the strictness the hand-rolled reader lacked.
        let short = "8fedaf3929e5fb66  original.pdf\n";
        assert_eq!(parse_cksum_bytes(short.as_bytes()), None);
        fs::remove_dir_all(&dir).ok();
    }

    /// The live library, or `None` when the checkout carries no entry with an archived
    /// original. The originals are gitignored (`*.pdf`, `*.docx`, … — `.gitignore`), so a
    /// clean checkout lists the entries and has nothing to verify against; the tests that
    /// need the bytes say so instead of asserting, which is what the mirror's CI measured
    /// on 2026-12-14 (run `49266369751`: 3 failures out of 9, every one a missing
    /// `original.*`). The same constraint the parity jobs are gated on in
    /// `.github/workflows/ci.yml`, reached from the test side.
    fn a_live_entry_with_its_original() -> Option<std::path::PathBuf> {
        live_entries(project_root().join("data").join("archive"))
            .into_iter()
            .find(|entry| entry.join("cksum").is_file() && has_archived_original(entry))
    }

    fn has_archived_original(entry: &std::path::Path) -> bool {
        std::fs::read_dir(entry)
            .map(|listing| {
                listing
                    .filter_map(Result::ok)
                    .map(|dir_entry| dir_entry.file_name())
                    .any(|name| name.to_string_lossy().starts_with("original."))
            })
            .unwrap_or(false)
    }

    #[test]
    fn find_entry_locates_the_entry_by_its_recorded_digest() {
        let archive = project_root().join("data").join("archive");
        let Some(first) = a_live_entry_with_its_original() else {
            println!("no entry carries an archived original — the checkout has no library");
            return;
        };
        let cksum = parse_cksum(first.join("cksum")).expect("every live entry carries a cksum");
        assert_eq!(find_entry(&archive, &cksum.digest), Some(first));
        assert_eq!(find_entry(&archive, &"f".repeat(64)), None);
    }

    #[test]
    fn confidence_lines_parse_in_page_order_and_bad_lines_are_named() {
        // Task `00302`: one line per page, comments and blanks skipped, sorted by page.
        let parsed = parse_confidence(b"# page\tconfidence\n2 0.4\n\n1\t0.95\n").expect("parses");
        assert_eq!(parsed, vec![(1, 0.95), (2, 0.4)]);
        assert_eq!(parse_confidence(b"").expect("empty parses"), Vec::new());

        for bad in [&b"1\t0.95\textra\n"[..], b"page\t0.9\n", b"1\tnot-a-score\n", b"1\t0.9\n1\t0.8\n", b"1\tNaN\n"] {
            assert!(parse_confidence(bad).is_err(), "rejected: {:?}", String::from_utf8_lossy(bad));
        }
        assert!(rebuildable(PER_PAGE_CONFIDENCE_FILE), "absence is tolerated, like search_index.json");
    }

    #[test]
    fn the_books_own_text_is_rebuildable_so_a_clone_without_it_still_verifies() {
        // Task `00336`, leg 0. The reader, 2026-12-18: *"these chunks are ebook generated and any such thing
        // should not be uploaded to git"* — so a clone holds no book text and still has to verify.
        assert!(rebuildable("chunks_adoc/00000_Title.md"), "the chunk directory is derived");
        assert!(rebuildable("chunks_md/00000_Title.md"), "the derived markdown is derived");
        assert!(rebuildable("summaries/summary.json"), "the summaries are derived");
        assert!(rebuildable("map.yaml"), "the page map is derived");
        assert!(rebuildable("_Polished.md"), "the polished edition is derived");
        assert!(rebuildable("_Picture_leg.md"), "the picture leg's record is derived, so an entry written before the leg ran verifies");

        // The prefix rule is a **directory** rule and the exact rule is an **exact** rule, and the two are not
        // interchangeable: `map.yaml` takes the map and nothing whose name merely opens with it.
        assert!(!rebuildable("map.yaml.bak"), "an exact name is an exact name");
        assert!(!rebuildable("cksum"), "the entry's own record is not derived");
        assert!(!rebuildable("integrity.json"), "the entry's own record is not derived");
    }

    #[test]
    fn a_real_entry_verifies_against_both_of_its_records() {
        let Some(entry) = a_live_entry_with_its_original() else {
            println!("no entry carries an archived original — the checkout has no library");
            return;
        };
        let cksum = verify_checksum(&entry).expect("the archived original matches cksum");
        assert!(cksum.filename.starts_with("original."), "cksum names the archived copy");
        match verify_integrity(&entry).expect("integrity holds") {
            Integrity::Verified { checked } => assert!(checked >= 3),
            other => panic!("expected a loose entry, got {other:?}"),
        }
    }
}