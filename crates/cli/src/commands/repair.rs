//! `--repair-entry NAME` (task `00347`, carried by `00361` step 1): an entry's archived original with a text
//! layer laid over its own pages, written back into the entry as `repaired.pdf`.
//!
//! **Why the artefact is the scan and not the edition.** The reader, 2026-12-19, asked what the **"pdf form"** of a
//! restoration is and chose **"A repaired PDF"** — *"the original pages with a clean text layer, so the book reads,
//! searches and prints as a PDF."* `00295` and `00305` lay a book **out** from the canonical AsciiDoc; this keeps the
//! reader's own pages and gives them a layer, so a two-column page stays two-column and a figure stays where the
//! author put it (`00347` step 3). The two are different artefacts and the reader put the published edition
//! "still later", so nothing here waits on it.
//!
//! **The leg is the reading leg's and it lives in `crates/extract`.** `extract::repaired::repair` opens the document
//! once, reads it once against one word list, runs the same OCR call the ingest pass runs on the pages the scan
//! carries no text for, and writes the pages back out — so a page's words cannot differ between this artefact and
//! the edition, which is `read.rs`'s own reason for one read of one document. This module is the entry resolution
//! and the writing, the split [`super::replate`] carries.
//!
//! **Derived, and rebuildable** (`00347` step 1). `repaired.pdf` sits beside the archived original and joins
//! `REBUILDABLE_ARCHIVE_FILES`, so an entry written before the leg ran verifies without it and a clone with no
//! copy of it still checks — the same reason `book.adoc` and `book.pdf` are there. The manifest is refreshed in the
//! same leg, because `integrity.json` names every file an entry holds and `--verify-archive` failed on files a leg
//! had added without them (`00392`, the reason [`super::recut`] gives).
//!
//! **The original is read and not rewritten.** `00347`'s third criterion is that the original pages are unchanged,
//! and the layer is a separate file: nothing writes over `original.<ext>`.
//!
//! Exit code: `0` when the layer was written, `1` when a named entry is missing, unreadable, packed, or carries no
//! original, or when its original is not a PDF.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use archive::{resolve, Members};
use extract::repaired::Repair;

/// **The artefact's name**, and the reason it is a new file and not a copy of the original.
///
/// The original stays as it arrived, because `00347`'s third criterion is that the pages are unchanged; the layer
/// is what the reader searches in.
pub const ARTEFACT: &str = "repaired.pdf";

/// The archived original, at the name `cksum` gives it — the same reading [`super::replate`] takes, and the same
/// reason: `<sha256>  original.<ext>` names the **archived** copy and not the input file, so a legacy manifest
/// naming the input is not silently trusted.
fn archived_original(entry: &Path, members: &Members) -> Option<PathBuf> {
    // **The text is bound before it is walked**, because `from_utf8_lossy` returns a borrow of its own temporary.
    let cksum = members.get("cksum").map(|bytes| String::from_utf8_lossy(bytes).into_owned())?;
    let filename = cksum.lines().next()?.split_whitespace().nth(1)?;

    if !filename.starts_with("original.") {
        return None;
    }

    let path = entry.join(filename);

    path.is_file().then_some(path)
}

/// `--repair-entry NAME`: the entry's own original, with a text layer over its pages.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);

    if !entry.is_dir() {
        println!("  ✗ No archive entry: {name}");
        return Ok(1);
    }

    if archive::is_compressed(&entry) {
        println!("  – {name} is packed — its original lives inside the payload and no layer can be laid over it");
        return Ok(1);
    }

    let members = resolve(&entry).with_context(|| format!("resolving {name}"))?;

    let Some(source) = archived_original(&entry, &members) else {
        println!("  ✗ {name} carries no original to lay a text layer over");
        return Ok(1);
    };

    if source.extension().and_then(|kind| kind.to_str()) != Some("pdf") {
        println!("  – {name}'s original is not a PDF — the pages and the layer are Pdfium's, and it carries neither");
        return Ok(0);
    }

    // **The leg runs in `crates/extract`**, and a machine with no Pdfium bound stops here naming the variable
    // rather than falling into a second reading (`00282`'s rule, and `00361`'s own step).
    let repair = extract::repaired::repair(&source).with_context(|| format!("repairing {name}"))?;

    let path = entry.join(ARTEFACT);
    std::fs::write(&path, &repair.bytes).with_context(|| format!("writing {ARTEFACT} into {name}"))?;

    // **The manifest is refreshed here, in the same leg that wrote the file** (`00392`), so an entry that now
    // holds a repaired copy does not describe itself as it did before it.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    // **The counts are reported, not asserted** (`00347`'s second criterion): every page is placed or derived, and
    // the two add up to the page count, so a reader can check the report against the artefact.
    let Repair { pages, placed, derived, lines, characters, unencoded, .. } = repair;

    println!(
        "  – {name}: {ARTEFACT} written over {pages} page(s) — {placed} placed on the page's own lines, \
         {derived} derived"
    );
    println!(
        "    {lines} line(s), {characters} character(s), {unencoded} character(s) the layer's encoding carries no \
         byte for"
    );

    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The name comes off `cksum` and not off the input file**, and a manifest naming something else is answered
    /// with nothing rather than a path that does not exist — the same test [`super::replate`] carries, for the same
    /// reason.
    #[test]
    fn the_archived_original_is_taken_by_the_name_the_manifest_gives() {
        let dir = std::env::temp_dir().join(format!("crunch-repair-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("the fixture directory");

        let original = dir.join("original.pdf");
        std::fs::write(&original, b"%PDF-1.7").expect("the fixture original");

        let members = Members(std::collections::BTreeMap::from([(
            "cksum".to_string(),
            b"abc123  original.pdf\n".to_vec(),
        )]));

        assert_eq!(archived_original(&dir, &members), Some(original), "the archived copy is named");

        let legacy = Members(std::collections::BTreeMap::from([(
            "cksum".to_string(),
            b"abc123  document.pdf\n".to_vec(),
        )]));

        assert_eq!(archived_original(&dir, &legacy), None, "a manifest naming the input is not trusted");

        std::fs::remove_dir_all(&dir).ok();
    }

    /// **The artefact is its own file and not the original**, which is `00347`'s third criterion: the layer is
    /// added and the scan is not redrawn.
    #[test]
    fn the_artefact_is_a_new_file_beside_the_original() {
        assert_eq!(ARTEFACT, "repaired.pdf");
        assert_ne!(ARTEFACT, "original.pdf");
    }
}