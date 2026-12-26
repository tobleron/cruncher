//! `--publish-entry NAME` (task `00368`): the assembled book as **artefacts a reader takes away** — the ebook and the
//! printed edition, both generated from the one assembly and with no external engine.
//!
//! ## Why the assembly is run here and not read off disk
//!
//! The two artefacts are generated from `--assemble-entry`'s own output, so the run **assembles rather than reads**
//! `book.adoc` and `book.md`. Reading them would make the publisher depend on a previous run having happened, and the
//! assembly is text work with no model in it — so a publish run is one run and not two, and the artefacts cannot come
//! from two assemblies that disagree.
//!
//! **The chapters come from the map's own pairing and not from a split of the finished book**, and the measurement is
//! why: splitting `book.md` on its level-two headings returns **33** against the **31** chapters the map carries, so a
//! split would publish two chapters the book does not have. [`super::assemble::chapters`] pairs the records
//! positionally, which is the pairing the two copies have in common.
//!
//! ## What the ebook carries, and the question that is the reader's
//!
//! The ebook is generated from the derived rendering, which carries **no images** — the reader's own decision
//! (`00336`, 2026-12-18: *"The markdown files intended for LLM consumption will not have images, so instead of the
//! image placeholders for it, put a placeholder for the image description"*). Measured on the carried book, **92** on
//! every side: **92** pictures cited in the canonical copy, **92** description lines in the derived copy, **92** in the
//! assembled book and **92** entries in `figures/descriptions.json`, against **96** picture files in the entry.
//!
//! **So the ebook carries 92 descriptions and no images**, and whether an ebook read by a person should carry the
//! pictures instead is the reader's choice and not the agent's — the rule was made for markdown read by a model.
//!
//! ## The printed edition, and the measurement behind it
//!
//! `book.adoc` declares `:imagesdir: figures` and cites its **92** figures by bare name, which is correct AsciiDoc. The
//! print reads that declaration (`crates/publish/src/pdf.rs`) or looks for every picture at the book's root and fails
//! on the first one: measured, the build returned `file not found (searched at …/p00002-01.png) @line 21` without it and
//! **40 087 208 bytes** carrying **976** image objects with it.
//!
//! Exit code: `0` when both artefacts were written, `1` when a named entry is missing, unreadable or carries no
//! chapters — a failure the run reports and not a partial book.

use std::io::Write as _;
use std::path::Path;

use anyhow::{anyhow, Context, Result};

use archive::{resolve, Members};

use super::{assemble, summarise::load_map_text};

/// **The folder the entry's pictures live in**, which is where the ebook's own media come from.
const FIGURES: &str = "figures";

/// **The two artefacts a published entry carries**, at its root.
pub const EPUB_BOOK: &str = "book.epub";
pub const PDF_BOOK: &str = "book.pdf";

const RULE: &str = "============================================================";

/// `--publish-entry NAME | all`: the entry's assembled book as an ebook and a printed edition.
///
/// **`all` runs this leg once per live entry**, the same reading `--assemble-entry` and `--check-entry` take.
/// Measured: `--publish-entry all` answered `✗ No archive entry: all`, so the printed edition stayed two days
/// behind the canonical book while the assembly ran over every entry by a shell loop.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let targets: Vec<String> = if name == "all" {
        archive::live_entries(archive_dir)
            .into_iter()
            .filter_map(|path| path.file_name().map(|file| file.to_string_lossy().into_owned()))
            .collect()
    } else {
        vec![name.to_string()]
    };

    let mut failed = 0;
    for entry_name in &targets {
        failed += run_entry(archive_dir, entry_name)?;
    }

    Ok(if failed > 0 { 1 } else { 0 })
}

/// **One entry, published.** The body of the leg, so `all` runs the same code per entry and not a copy of it.
fn run_entry(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);

    if !entry.is_dir() {
        println!("  ✗ No archive entry: {name}");
        return Ok(1);
    }

    let members = resolve(&entry).with_context(|| format!("resolving {name}"))?;

    let map = members
        .get("map.yaml")
        .map(|bytes| load_map_text(&String::from_utf8_lossy(bytes), "map.yaml"))
        .unwrap_or_else(|| serde_json::json!({}));

    let canonical = assemble::files(&members, archive::Edition::Canonical);
    let derived = assemble::files(&members, archive::Edition::Derived);

    if canonical.is_empty() {
        println!("  ✗ {name} carries no chapters to publish");
        return Ok(1);
    }

    let assembled = assemble::assemble(name, &map, &canonical, &derived);

    let title = assemble::book_title(name, &map);
    let ids: Vec<String> = assembled
        .chapters
        .iter()
        .enumerate()
        .map(|(position, _)| format!("chapter-{position:05}"))
        .collect();
    let chapters = chapters_for(&ids, &assembled.chapters);
    let media = pictures(&members);

    let epub = publish::build_epub(&publish::BookMeta::new(&title, &identifier(name)), &chapters, &media)
        .context("building the ebook")?;
    // **The two artefacts fail differently**, and the route follows that: the ebook's own error type implements
    // `std::error::Error`, so `context()` attaches to it; the printed edition's is Typst's error **text**, a `String`,
    // and there is nothing for `context()` to attach to.
    let pdf = publish::pdf::build_pdf(&assembled.adoc, &entry)
        .map_err(|cause| anyhow!("building the printed edition: {cause}"))?;

    write(&entry.join(EPUB_BOOK), &epub)?;
    write(&entry.join(PDF_BOOK), &pdf)?;

    // **The manifest is refreshed over what the entry now holds**, so `integrity.json` names both artefacts — the same
    // refresh `--assemble-entry`, `--restore-entry` and `--read-back-entry` make.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    println!("\n{RULE}");
    println!("  Published — {title}");
    println!("{RULE}");
    println!("  Chapters published:   {}", chapters.len());
    println!("  Pictures carried:     {}", media.len());
    println!("  {}  {} bytes", EPUB_BOOK, epub.len());
    println!("  {}  {} bytes", PDF_BOOK, pdf.len());

    Ok(0)
}

/// **The publisher's chapters, borrowed from the owned pairs the assembly carries.**
///
/// **The ids are the chapters' own positions and are held by the caller**, because a chapter carries no identifier of
/// its own and the manifest needs one per chapter — `publish::Chapter::id` is *"sanitised into the manifest item id and
/// made unique with its position"*. Building the id inside the loop would borrow from a temporary and the chapter would
/// not outlive it.
fn chapters_for<'a>(ids: &'a [String], pairs: &'a [(String, String)]) -> Vec<publish::Chapter<'a>> {
    ids.iter()
        .zip(pairs)
        .map(|(id, (title, text))| publish::Chapter { id, title, text })
        .collect()
}

/// **The entry's pictures, by the name the chapters cite them** — `figures/p00002-01.png`.
///
/// **A citation with no supplied bytes is an error and not a broken image** (`publish`, task `00295` step 4), so every
/// picture in the folder is handed over and the ones a chapter does not cite simply go unused.
/// **The entry's pictures, as the ebook's media** — and the extension is the one the citation names
/// (task `00404`, `chunk::figures::PICTURE_EXTENSION`), because `figures/` holds one picture per plate and the book
/// cites it. A filter left on a hard-coded `.png` supplied **no** media and the build stopped naming the citation.
fn pictures(members: &Members) -> Vec<publish::MediaFile<'_>> {
    let suffix = format!(".{}", chunk::figures::PICTURE_EXTENSION);

    members
        .0
        .iter()
        .filter(|(key, _)| key.starts_with(&format!("{FIGURES}/")) && key.ends_with(&suffix))
        .map(|(key, bytes)| publish::MediaFile { name: key.as_str(), bytes })
        .collect()
}

/// **The ebook's unique identifier** — the entry's own checksum, which is the name that survives a re-cut.
fn identifier(name: &str) -> String {
    match name.trim_end_matches('/').rsplit_once('_') {
        Some((stem, tail)) if !stem.is_empty() && tail.len() == 16 && tail.chars().all(|c| c.is_ascii_hexdigit()) => {
            format!("urn:cruncher:{tail}")
        }
        _ => "urn:cruncher:unknown".to_string(),
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = std::fs::File::create(path).with_context(|| format!("creating {}", path.display()))?;
    file.write_all(bytes).with_context(|| format!("writing {}", path.display()))?;

    Ok(())
}