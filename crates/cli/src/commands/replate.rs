//! `--replate-entry NAME` (task `00411`): an entry's own plates re-cut from its archived original, written back
//! into `figures/`.
//!
//! **Why the leg cannot reach a picture that is already on disk.** `00404` took the masters out — *"no more storing
//! of images other than the webp that will be used for the asciidoc, epub and pdf"* — and `write_pictures` reads its
//! plates out of the entry's own members, filtered to `figures/*.png`. So an entry whose `figures/` holds only
//! renditions has **nothing for the picture leg to run on**: measured on *A Selection of Poetry by Rumi*, `--assemble-entry`
//! ran in **0.99 s** and printed no picture line at all, because **0** of its members is a master.
//!
//! **The original is the source the master can be re-made from**, and that is `00404`'s own reason for letting the
//! master go. This is the leg that acts on it: [`crate::figures::artefacts`] is the same walk the ingest takes, over
//! the same catalogue, and the only difference is where the bytes land — an entry that already holds chapters rather
//! than a fresh output folder.
//!
//! **Nothing else is touched.** The chapters, the books and the reports stay as they are, because a re-cut of the
//! chapters would replace the book the reader is reviewing (`00360`'s own measurement: **31** chapters in the entry
//! against **1** from the outline route on today's tree). The manifest is refreshed in the same leg, because
//! `integrity.json` names every file an entry holds and `--verify-archive` failed on files a leg had added without
//! them (`00392`, the reason [`super::recut`] gives).
//!
//! **A source no Pdfium read has no plates to re-cut.** The ingest asks the extraction whether a source is paged
//! before it opens a catalogue; this leg takes the original's own extension instead, because the plates are Pdfium's
//! and a source read by another reader carries none — so the question is answered from the file the plates come from
//! and not from a second reading of it.
//!
//! Exit code: `0` when the plates were written or the entry carries none, `1` when a named entry is missing,
//! unreadable, packed, or carries no original.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use archive::{resolve, Members};

/// **The archived original, at the name `cksum` gives it.**
///
/// `<sha256>  original.<ext>` — the name of the **archived** copy and not the input file, so the path a legacy
/// manifest naming the input would give is not silently trusted. An entry is unpacked here, which is why the file is
/// read off disk and not out of a payload.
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

/// `--replate-entry NAME`: every traveling plate of an entry's original, back into `figures/`.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);

    if !entry.is_dir() {
        println!("  ✗ No archive entry: {name}");
        return Ok(1);
    }

    if archive::is_compressed(&entry) {
        println!("  – {name} is packed — its plates live inside the payload and are not written beside it");
        return Ok(1);
    }

    let members = resolve(&entry).with_context(|| format!("resolving {name}"))?;

    let Some(source) = archived_original(&entry, &members) else {
        println!("  ✗ {name} carries no original to re-cut the plates from");
        return Ok(1);
    };

    if source.extension().and_then(|kind| kind.to_str()) != Some("pdf") {
        println!("  – {name}'s original is not a PDF — the plates are Pdfium's and it carries none");
        return Ok(0);
    }

    let catalogue = crate::figures::catalogue(&source, true);
    let figures = crate::figures::artefacts(&catalogue);

    if figures.is_empty() {
        println!("  – {name}'s original carries no plate to re-cut");
        return Ok(0);
    }

    let figures_dir = entry.join("figures");
    std::fs::create_dir_all(&figures_dir).with_context(|| format!("creating {}", figures_dir.display()))?;

    let mut written = 0usize;

    for (path, bytes) in &figures {
        std::fs::write(figures_dir.join(path), bytes)
            .with_context(|| format!("writing {} into {name}", path))?;
        written += 1;
    }

    // **The manifest is refreshed here, in the same leg that wrote the files** (`00392`), so an entry that now holds
    // plates does not describe itself as it did before them.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    println!("  – {name}: {written} plate(s) re-cut into figures/");

    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The name comes off `cksum` and not off the input file**, and a manifest naming something else is answered
    /// with nothing rather than a path that does not exist.
    #[test]
    fn the_archived_original_is_taken_by_the_name_the_manifest_gives() {
        let dir = std::env::temp_dir().join(format!("crunch-replate-{}", std::process::id()));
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
}