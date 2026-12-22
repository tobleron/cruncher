//! `--check-entry NAME` (task `00380`): every chapter of an entry, counted against the base model.
//!
//! **The standard, and where it came from.** The reader, 2026-12-21, asked how the pre-defined accuracy is
//! *guaranteed* through the restoration work and answered that a measured check runs after every write — *"Yes, 1. But,
//! make sure to include design beautification measures and making the formatting look pretty without losing original
//! meaning (such as proper spacing etc.)"* — with the shortfall arriving as *"a named defect"*. The counting is
//! [`editorial::check`] and this module is the entry resolution, the reference reading and the writing.
//!
//! **The reference is read from the file, not written down beside it.** `docs/base_book.adoc` is the base model, so the
//! element table is the same inventory taken over it and the two cannot drift. An entry whose chapters carry nothing
//! the base model lacks is reported at zero rows, the convention the other entry-scoped runs carry.
//!
//! **Nothing is repaired here.** The check reports and stops, because a leg that repairs and reports in one pass cannot
//! be re-run over its own output — the reader's cycle is format, strip, repair, then check what landed.
//!
//! Exit code: `0` when every chapter ran, `1` when the base model is missing or an entry cannot be resolved.

use std::path::Path;

use anyhow::{Context, Result};

use archive::{resolve, Edition, Members};
use editorial::check;

/// `--check-entry NAME`: every chapter of an entry, judged against the base model.
pub fn run(archive_dir: &Path, project_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let base = project_dir.join("docs").join("base_book.adoc");
    let model = std::fs::read_to_string(&base).with_context(|| format!("reading the base model {}", base.display()))?;
    let reference = check::reference(&model);

    // **The page side, and why the check reads the book and not only the chapters** (task `00380`). The base model is
    // a showcase, so it carries every element and a book with no mathematics reports an absence of mathematics —
    // measured, **862 of 871** rows were absences. Whether an absence is a defect depends on whether the original page
    // carried the element, and only a rendered page can say so.
    let side = page_side(&members, &entry)?;
    let ranges = chapter_page_ranges(&members);

    let mut rows: Vec<(String, String, usize, String, &'static str)> = Vec::new();
    let mut checked = 0usize;

    for (path, chapter) in canonical_chapters(&members)? {
        let judged = check::check(&reference, &path, &chapter);
        let (from, to) = ranges.get(path.as_str()).copied().unwrap_or((0, 0));
        let (defects, unproven) = check::split(&judged.defects, &side, from, to);

        for defect in &defects {
            rows.push((defect.chapter.clone(), defect.name.clone(), defect.count, defect.sample.clone(), "defect"));
        }
        for defect in &unproven {
            rows.push((defect.chapter.clone(), defect.name.clone(), defect.count, defect.sample.clone(), "no_page_evidence"));
        }

        checked += 1;
        println!(
            "{}  {} of {} elements carried, {} named defects, {} held open",
            path,
            judged.elements.iter().filter(|element| element.lines > 0).count(),
            reference.iter().filter(|element| element.lines > 0).count(),
            defects.len(),
            unproven.len()
        );
    }

    write_rows(&entry, &rows)?;
    // **The manifest is refreshed once, after every write** — `integrity.json` names the files an entry holds, so a
    // refresh inside the loop would describe an entry that is still being written.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    let held = rows.iter().filter(|row| row.4 == "no_page_evidence").count();
    println!(
        "{checked} chapters checked against the base model, {} named defects, {held} held open for want of a page mark",
        rows.len() - held
    );

    Ok(0)
}

/// **What the entry's own pages carry**, read once over the whole book and consulted per chapter (`00380`).
///
/// **An entry whose original cannot be read is checked without the page side rather than stopped**, for the reason the
/// other legs give: the check reports what a chapter carries and a page reading is a second reading of it, so a book
/// with no readable original still gets its chapter count and simply keeps every absence as a row.
fn page_side(members: &archive::Members, entry: &Path) -> Result<editorial::page_side::PageSide> {
    let Some((original, bytes)) = super::read_back::archived_original_bytes(entry, members) else {
        println!("  {} carries no readable original — every absence stands as a row", entry.display());
        return Ok(editorial::page_side::PageSide::default());
    };

    let source = super::read_back::original_on_disk("check", &original, &bytes)?;
    let extraction = extract::engine::extract_with(&source, None).with_context(|| format!("reading {}", source.display()))?;
    std::fs::remove_file(&source).ok();

    Ok(editorial::page_side::read(&extraction.pages))
}

/// **The page range each chapter claims**, read off the entry's own `map.yaml` through the same rule the read-back and
/// agreement legs carry (`00296`), so the check and the legs it judges cannot disagree about which pages a chapter is.
///
/// **Keyed by the chunk file**, which `page_owners` matches to the map entry **by position** — one entry per chunk in
/// writing order, and `archive::validity` already counts the two against each other.
fn chapter_page_ranges(members: &archive::Members) -> std::collections::BTreeMap<String, (u32, u32)> {
    let owners = super::read_back::page_owners(members, archive::Edition::Canonical);

    let mut ranges: std::collections::BTreeMap<String, (u32, u32)> = std::collections::BTreeMap::new();

    for (page, owner) in &owners.owner {
        let held = ranges.entry(owner.clone()).or_insert((*page, *page));
        held.0 = held.0.min(*page);
        held.1 = held.1.max(*page);
    }

    ranges
}

/// **An entry's canonical chapters**, in the order `map.yaml` lists them — the same reading the other entry legs take,
/// so the check and the legs it judges cannot disagree about which chapters exist.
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

/// **The named rows, as a side-car beside the chapters** — `check.tsv`, and not inside a chapter, for the reason the
/// other legs give: the report is a measurement of the run and not the run's content.
fn write_rows(entry: &Path, rows: &[(String, String, usize, String, &'static str)]) -> Result<()> {
    let mut out = String::from("chapter\tdefect\tcount\tsample\tkind\n");
    for (chapter, defect, count, sample, kind) in rows {
        out.push_str(&format!("{chapter}\t{defect}\t{count}\t{sample}\t{kind}\n"));
    }

    let path = entry.join("check.tsv");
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
        let taken = canonical_chapters(&members(&["llm/00004_x.md", "chunks/00004_Density.adoc", "chunks/00002_Frame.adoc"])).expect("reads");

        let names: Vec<&str> = taken.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(names, vec!["chunks/00002_Frame.adoc", "chunks/00004_Density.adoc"], "the canonical copy, in order");
    }

    #[test]
    fn a_chapter_carrying_everything_writes_no_row() {
        let text = "= Title\n\n*Bold* and _italic_.\n\n* a point\n";
        let judged = check::check(&check::reference(text), "chunks/00001_x.adoc", text);

        assert!(judged.defects.is_empty(), "nothing is missing: {:?}", judged.defects);
    }
}