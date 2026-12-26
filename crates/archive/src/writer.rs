//! Writing an archive entry (task 00244, Phase 2).
//!
//! The Rust side writes the layout the Python side reads: `cksum` plain, the
//! archived original, `map.yaml`, `chunks_adoc/`, and `integrity.json` over the
//! immutable artefacts — and, on request, the compressed form (`payload.lzma` +
//! `manifest.json`, `cksum` still plain). The acceptance test is the Python side
//! reading what this writes: `--verify-checksum`, `--verify-archive` and
//! `resolve_archive` all pass on a Rust-written entry.
//!
//! `entry_name` is the Python naming (`normalize_title(title).replace(" ", "_")`
//! plus the first sixteen hex digits), because `--verify-archive <doc_name>` and
//! the listings address entries by that name.

use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::ArchiveError;

/// The artefacts one entry carries.
#[derive(Debug, Clone)]
pub struct Entry<'a> {
    /// The document title the entry directory is named from.
    pub title: &'a str,
    /// The archived original's file name, as `cksum` will name it (`original.pdf`).
    pub original_name: &'a str,
    pub original: &'a [u8],
    pub map_yaml: &'a [u8],
    /// `(file name, bytes)` for `chunks_adoc/`, in the order they should be written — **the canonical edition**,
    /// `.adoc` (task `00336`, leg C, the reader's decision 1).
    pub chunks: Vec<(&'a str, &'a [u8])>,
    /// `(file name, bytes)` for `chunks_md/`, in the order they should be written — **the derived copy** the chat,
    /// the index and the app read (task `00336`, leg F). Empty on an entry built before the migration.
    pub derived: Vec<(&'a str, &'a [u8])>,
    /// `(file name, bytes)` for `figures/`, in the order they should be written (`00287` step 2).
    ///
    /// Empty on an entry with no travelling plate, which is most of them: `00286` step 1 measured 8 583 of
    /// 9 688 image objects over thirteen books as not traveling. The bytes arrive already encoded —
    /// `crates/extract`'s `Catalog::png` — because the encoder sits beside the pixels and not here, which
    /// stores artefacts as opaque bytes.
    pub figures: Vec<(&'a str, &'a [u8])>,
}

/// SHA-256 of bytes, hex encoded.
pub fn checksum_of(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// `<title with whitespace collapsed and spaces as underscores>_<sha256-16>`.
pub fn entry_name(title: &str, checksum: &str) -> String {
    let collapsed = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let digest: String = checksum.chars().take(16).collect();
    format!("{}_{}", collapsed.replace(' ', "_"), digest)
}

fn write_file(path: impl AsRef<Path>, bytes: &[u8]) -> Result<(), ArchiveError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|source| ArchiveError::io(parent.to_path_buf(), source))?;
    }
    let mut handle = BufWriter::new(fs::File::create(path)
        .map_err(|source| ArchiveError::io(path.to_path_buf(), source))?);
    handle.write_all(bytes)
        .map_err(|source| ArchiveError::io(path.to_path_buf(), source))?;
    handle.flush()
        .map_err(|source| ArchiveError::io(path.to_path_buf(), source))?;
    Ok(())
}

/// A JSON string, `json.dumps`'s default escaping.
fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The `integrity.json` over the immutable artefacts: `cksum`, the original, `map.yaml`,
/// `chunks_adoc/*.adoc`, `chunks_md/*.md` and `figures/*.png`, keyed by their relative path. Summaries stay
/// refreshable and are not recorded, exactly as on the Python side.
///
/// The keys go out in Python's insertion order — `algorithm`, `scope`, `files` — and not sorted:
/// `json.dumps` keeps a dict's order, a serde map sorts it, and the two produce different bytes
/// for the same manifest.
fn integrity_bytes<N: AsRef<str>>(files: &[(N, &[u8])]) -> Vec<u8> {
    let mut out = String::from("{\n  \"algorithm\": \"sha256\",\n  \"scope\": \"cksum, original source, map.yaml, chunks_adoc/*.adoc, chunks_md/*.md, and figures/*.png\",\n  \"files\": {\n");
    let entries: Vec<String> = files
        .iter()
        .map(|(relative, bytes)| format!("    {}: {}", json_string(relative.as_ref()), json_string(&checksum_of(bytes))))
        .collect();
    out.push_str(&entries.join(",\n"));
    out.push_str("\n  }\n}\n");
    out.into_bytes()
}

/// Every file under `subdir`, keyed by its path relative to the entry.
///
/// Two sub-folders are walked this way — `chunks_adoc/` and `figures/` — and they differ only in which files
/// they keep, so the walk is one function and the choice is its argument.
fn sub_files(dir: &Path, subdir: &str, keeps: impl Fn(&Path) -> bool) -> Result<Vec<String>, ArchiveError> {
    let folder = dir.join(subdir);
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut names: Vec<String> = Vec::new();
    for candidate in fs::read_dir(&folder).map_err(|source| ArchiveError::io(folder.clone(), source))? {
        let path = candidate.map_err(|source| ArchiveError::io(folder.clone(), source))?.path();
        if !path.is_file() || !keeps(&path) {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        names.push(format!("{subdir}/{name}"));
    }
    Ok(names)
}

/// The artefacts the integrity manifest covers, in the order
/// `archive_core_files` lists them: `cksum`, every top-level `original.*`, `map.yaml`,
/// `chunks_adoc/*.adoc`, `chunks_md/*.md`, `figures/*.png`, and `search_index.json` / `confidence.tsv` when the entry
/// has one (both rebuildable — recorded when present, tolerated when absent, `00302`).
/// Summaries stay refreshable and are not recorded, on either side.
///
/// `figures/` takes **every** file rather than only the `.png` ones, and that is deliberate: the Python
/// side has no figures leg to agree with, so there is no pattern to mirror, and an artefact the entry
/// carries under `figures/` is an artefact whose digest should be recorded whatever it is.
pub fn core_files(entry_dir: impl AsRef<Path>) -> Result<Vec<(String, Vec<u8>)>, ArchiveError> {
    let dir = entry_dir.as_ref();
    let mut names: Vec<String> = Vec::new();
    for candidate in fs::read_dir(dir).map_err(|source| ArchiveError::io(dir.to_path_buf(), source))? {
        let path = candidate.map_err(|source| ArchiveError::io(dir.to_path_buf(), source))?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if !path.is_file() {
            continue;
        }
        let is_original = name.starts_with("original.") && !name.contains('/');
        // **An artefact a route writes is recorded**, so the three flat artefacts the reading legs write are here
        // beside the two the index and the confidence line have always been (`00289`, `00290`, `00294`). Measured
        // before the change, the manifest named none of the three and every entry carrying one left it unchecked —
        // verification walks the manifest and not the disk, so an unchecked file cannot fail a run.
        if name == "cksum" || name == "map.yaml" || name == "search_index.json"
            || name == crate::PER_PAGE_CONFIDENCE_FILE || is_original || name == "figures.tsv" || name == "readback.tsv"
            || name == crate::KEYPOINTS_FILE {
            names.push(name);
        }
    }
    names.extend(sub_files(dir, "chunks_adoc", |path| path.extension().and_then(|ext| ext.to_str()) == Some("adoc"))?);
    names.extend(sub_files(dir, "chunks_md", |path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))?);
    names.extend(sub_files(dir, "figures", |_| true)?);
    names.sort();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for name in names {
        let path = dir.join(&name);
        let bytes = fs::read(&path).map_err(|source| ArchiveError::io(path.clone(), source))?;
        files.push((name, bytes));
    }
    Ok(files)
}

/// Re-write `integrity.json` over what the entry now holds, the way
/// `write_integrity_manifest` does: `indent=2` and a trailing newline.
///
/// A rebuildable artefact whose bytes change — `search_index.json` after `--build-index` — has to
/// have its recorded digest refreshed in the same pass, or every later verification reports a
/// mismatch against a file that is correct.
pub fn write_integrity_manifest(entry_dir: impl AsRef<Path>) -> Result<PathBuf, ArchiveError> {
    let dir = entry_dir.as_ref();
    let files = core_files(dir)?;
    let references: Vec<(&str, &[u8])> = files.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())).collect();
    write_file(dir.join("integrity.json"), &integrity_bytes(&references))?;
    Ok(dir.join("integrity.json"))
}

/// Write a loose entry and return its directory.
pub fn write_entry(archive_dir: impl AsRef<Path>, entry: &Entry<'_>) -> Result<PathBuf, ArchiveError> {
    let archive_dir = archive_dir.as_ref();
    let checksum = checksum_of(entry.original);
    let target = archive_dir.join(entry_name(entry.title, &checksum));
    fs::create_dir_all(&target)
        .map_err(|source| ArchiveError::io(target.clone(), source))?;

    let cksum_line = format!("{checksum}  {}\n", entry.original_name);
    let mut files: Vec<(String, &[u8])> = vec![("cksum".to_string(), cksum_line.as_bytes())];
    write_file(target.join("cksum"), files[0].1)?;
    files.push((entry.original_name.to_string(), entry.original));
    write_file(target.join(entry.original_name), entry.original)?;
    files.push(("map.yaml".to_string(), entry.map_yaml));
    write_file(target.join("map.yaml"), entry.map_yaml)?;
    for (name, bytes) in &entry.chunks {
        let relative = format!("chunks_adoc/{name}");
        files.push((relative, bytes));
        write_file(target.join("chunks_adoc").join(name), bytes)?;
    }
    for (name, bytes) in &entry.derived {
        let relative = format!("chunks_md/{name}");
        files.push((relative, bytes));
        write_file(target.join("chunks_md").join(name), bytes)?;
    }
    for (name, bytes) in &entry.figures {
        let relative = format!("figures/{name}");
        files.push((relative, bytes));
        write_file(target.join("figures").join(name), bytes)?;
    }

    files.sort_by(|left, right| left.0.cmp(&right.0));
    write_file(target.join("integrity.json"), &integrity_bytes(&files))?;
    Ok(target)
}

/// Pack a written entry into `payload.lzma` + `manifest.json`, keeping `cksum` plain and leaving
/// the loose artefacts in place.
///
/// Packing and removal are separate steps because the migration verifies between them: the loose
/// files are the only copy until the payload is known good, so `compress_entry` — pack **and**
/// remove — is the whole migration, while a caller that wants to check before committing calls
/// `pack_entry`, verifies, then `remove_loose_artefacts` itself.
pub fn pack_entry(entry_dir: impl AsRef<Path>, preset: u32) -> Result<PathBuf, ArchiveError> {
    let dir = entry_dir.as_ref();
    let members = crate::resolve(dir)?;
    let mut recorded: Vec<(&str, &[u8])> = members
        .0
        .iter()
        .filter(|(name, _)| *name != "cksum" && *name != "integrity.json")
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    recorded.sort_by(|left, right| left.0.cmp(right.0));

    let payload_path = dir.join("payload.lzma");
    let file = fs::File::create(&payload_path)
        .map_err(|source| ArchiveError::io(payload_path.clone(), source))?;
    let mut encoder = xz2::write::XzEncoder::new(file, preset);
    {
        let mut builder = tar::Builder::new(&mut encoder);
        for (name, bytes) in &recorded {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mtime(0);
            header.set_mode(0o600);
            header.set_cksum();
            builder.append_data(&mut header, name, *bytes)
                .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?;
        }
        builder.finish()
            .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?;
    }
    encoder.finish()
        .map_err(|source| ArchiveError::Payload { path: dir.to_path_buf(), message: source.to_string() })?;

    // The archived original is recorded under `original` as well as inside the
    // payload — that is the shape `compressed_store.pack` writes and the one
    // `verify_integrity` walks. `cksum` names it, so the entry's own record says
    // which member is the source copy.
    let original = crate::parse_cksum(dir.join("cksum"))
        .and_then(|cksum| recorded.iter().find(|(name, _)| *name == cksum.filename).map(|(_, bytes)| {
            serde_json::json!({
                "name": cksum.filename, "sha256": checksum_of(bytes), "size": bytes.len(),
            })
        }));
    let manifest = serde_json::json!({
        "version": 1,
        "algorithm": "sha256",
        "compression": { "format": "lzma", "preset": preset },
        "members": recorded.iter().map(|(name, bytes)| serde_json::json!({
            "path": name, "sha256": checksum_of(bytes), "size": bytes.len(),
        })).collect::<Vec<_>>(),
        "original": original,
    });
    let mut payload = serde_json::to_vec_pretty(&manifest)
        .map_err(|source| ArchiveError::Manifest { path: dir.to_path_buf(), message: source.to_string() })?;
    payload.push(b'\n');
    write_file(dir.join("manifest.json"), &payload)?;

    Ok(payload_path)
}

/// Remove the loose artefacts the payload now holds — the same set
/// `compressed_store.remove_loose_archive_files` removes. `cksum` stays plain and the two new
/// files take the payload's place.
pub fn remove_loose_artefacts(entry_dir: impl AsRef<Path>) -> Result<(), ArchiveError> {
    let dir = entry_dir.as_ref();
    let mut victims: Vec<PathBuf> = Vec::new();
    for candidate in fs::read_dir(dir).map_err(|source| ArchiveError::io(dir.to_path_buf(), source))? {
        let path = candidate.map_err(|source| ArchiveError::io(dir.to_path_buf(), source))?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let kept = name == "cksum" || name == "payload.lzma" || name == "manifest.json";
        if kept {
            continue;
        }
        if name == "map.yaml" || name == "_Summary.md" || name == "_Polished.md" || name == "_Picture_leg.md"
            || name == "integrity.json" || name == "search_index.json"
            || name == crate::PER_PAGE_CONFIDENCE_FILE
            || (stem == "original" && path.is_file())
            || path.is_dir()
        {
            victims.push(path);
        }
    }
    for path in &victims {
        if path.is_dir() {
            fs::remove_dir_all(path)
                .map_err(|source| ArchiveError::io(path.clone(), source))?;
        } else {
            fs::remove_file(path)
                .map_err(|source| ArchiveError::io(path.clone(), source))?;
        }
    }
    Ok(())
}

/// The whole migration: pack, then let the loose artefacts go.
pub fn compress_entry(entry_dir: impl AsRef<Path>, preset: u32) -> Result<PathBuf, ArchiveError> {
    let dir = entry_dir.as_ref();
    let payload = pack_entry(dir, preset)?;
    remove_loose_artefacts(dir)?;
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_name_follows_the_python_naming() {
        assert_eq!(entry_name("David Icke - Alice In Wonderland", "7e80ef8e884c030afb3d"),
                   "David_Icke_-_Alice_In_Wonderland_7e80ef8e884c030a");
        assert_eq!(entry_name("  spaced   out  ", "abcdef0123456789ffff"),
                   "spaced_out_abcdef0123456789");
    }

    #[test]
    fn a_written_entry_carries_the_artefacts_the_python_side_checks() {
        let scratch = std::env::temp_dir().join("cruncher-archive-write");
        fs::create_dir_all(&scratch).expect("temp dir");
        let original = b"Chapter One\nThe river charter mentions the abbey.\n";
        let entry = Entry {
            title: "River Charter",
            original_name: "original.txt",
            original,
            map_yaml: b"entries:\n  - title: Chapter One\n    start_page: 1\n",
            chunks: vec![("chunk_001_Chapter_One.adoc", b"= Chapter One\n\n*Source: pages 1-1*\n\nThe river charter.\n")],
            derived: vec![("chunk_001_Chapter_One.md", b"# Chapter One\n\n*Source: pages 1-1*\n\nThe river charter.\n")],
            figures: vec![("p00001-00.png", b"\x89PNG\r\n\x1a\nfake")],
        };
        let target = write_entry(&scratch, &entry).expect("the entry is written");
        assert!(target.join("cksum").is_file());
        assert!(target.join("original.txt").is_file());
        assert!(target.join("map.yaml").is_file());
        assert!(target.join("chunks_adoc/chunk_001_Chapter_One.adoc").is_file());
        assert!(target.join("chunks_md/chunk_001_Chapter_One.md").is_file(), "the derived copy ships beside it");
        assert!(target.join("figures/p00001-00.png").is_file());
        assert!(target.join("integrity.json").is_file());

        let cksum = crate::verify_checksum(&target).expect("cksum matches the archived original");
        assert_eq!(cksum.filename, "original.txt");
        // Six artefacts: `cksum`, the original, `map.yaml`, the canonical chunk, **the derived copy** and the
        // figure — the entry carries one chunk per map entry in each form (task `00336`, leg C).
        match crate::verify_integrity(&target).expect("integrity holds") {
            crate::Integrity::Verified { checked } => assert_eq!(checked, 6),
            other => panic!("expected a loose entry, got {other:?}"),
        }

        // The figure is recorded by the path the chunk cites it by, and a changed byte is a mismatch.
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(target.join("integrity.json")).expect("the manifest reads")).expect("it parses");
        assert!(manifest["files"]["figures/p00001-00.png"].is_string(), "{}", manifest);
        fs::write(target.join("figures/p00001-00.png"), b"changed").expect("the figure is overwritten");
        assert!(crate::verify_integrity(&target).is_err(), "a changed figure does not verify");

        fs::remove_dir_all(&scratch).ok();
    }

    #[test]
    fn confidence_travels_packed_and_its_absence_is_tolerated() {
        // `00302` steps 3–4 in miniature. The emitter (the chunk pass) writes
        // `confidence.tsv` into the entry beside `map.yaml`; from there the archive side
        // records its digest, tolerates its later absence as a rebuildable artefact,
        // packs it into the payload, and hands it back through `resolve`.
        let scratch = std::env::temp_dir().join("cruncher-archive-confidence");
        fs::create_dir_all(&scratch).expect("temp dir");
        let entry = Entry {
            title: "River Charter",
            original_name: "original.txt",
            original: b"Chapter One\nThe river charter mentions the abbey.\n",
            map_yaml: b"entries:\n  - title: Chapter One\n    start_page: 1\n",
            chunks: vec![("chunk_001_Chapter_One.adoc", b"= Chapter One\n\n*Source: pages 1-1*\n\nThe river charter.\n")],
            derived: vec![("chunk_001_Chapter_One.md", b"# Chapter One\n\n*Source: pages 1-1*\n\nThe river charter.\n")],
            figures: vec![("p00001-00.png", b"\x89PNG\r\n\x1a\nfake")],
        };
        let target = write_entry(&scratch, &entry).expect("the entry is written");
        let confidence = target.join(crate::PER_PAGE_CONFIDENCE_FILE);
        fs::write(&confidence, b"# page\tconfidence\n1\t0.95\n2\t0.4\n").expect("the line is written");
        write_integrity_manifest(&target).expect("re-recorded with the line");

        // Present: recorded and checked — seven artefacts now, the derived copy among them.
        match crate::verify_integrity(&target).expect("integrity holds") {
            crate::Integrity::Verified { checked } => assert_eq!(checked, 7),
            other => panic!("expected a loose entry, got {other:?}"),
        }

        // Absent again (pruned, or an entry from before the line existed): tolerated.
        fs::remove_file(&confidence).expect("the line is removed");
        match crate::verify_integrity(&target).expect("absence tolerated") {
            crate::Integrity::Verified { checked } => assert_eq!(checked, 6),
            other => panic!("expected a loose entry, got {other:?}"),
        }

        // Packed: the loose copy goes, the payload carries it, resolve hands it back.
        fs::write(&confidence, b"# page\tconfidence\n1\t0.95\n2\t0.4\n").expect("the line is rewritten");
        compress_entry(&target, 6).expect("packed");
        assert!(!confidence.is_file(), "the loose copy is let go");
        let members = crate::resolve(&target).expect("the payload resolves");
        assert_eq!(members.confidence().expect("the line parses"), Some(vec![(1, 0.95), (2, 0.4)]));
        match crate::verify_integrity(&target).expect("the packed entry verifies") {
            crate::Integrity::Compressed { .. } => {}
            other => panic!("expected a compressed entry, got {other:?}"),
        }

        fs::remove_dir_all(&scratch).ok();
    }
}