//! `--element-confidence NAME` (task `00397`, step 4): **one figure per element, over the entry**.
//!
//! **What Gate B reads.** `docs/base_book_rules.md` → *When a model pass runs* names two gates, and the second is
//! *"the element's confidence is under 0.90 … read per element"* — so it needs a number per element and not a claim.
//! The figure is [`editorial::element_report`]'s and this module is the entry resolution, the page reading and the
//! writing, which is the split [`super::check`] carries.
//!
//! **The two readings are published beside each other**, because the reader asked for the pair and not the verdict:
//! the element's own evidence against the book's pages, and the layout model's own score for the regions labelled for
//! it. The figure is the **lower** of the two, and the rows where the two point a gate in opposite directions are
//! marked, since that is the case where choosing a number changes the outcome.
//!
//! **The place is the chapter's page range, and it cannot be narrower.** A chapter is the whole outline entry and no
//! line of it carries a page number, so the finest place an element's tokens can be read against is the pages the
//! chapter's own map entry claims. That bounds the figure and the module says so; the route publishes both sides so a
//! reader can see which of them moved a figure.
//!
//! **The page side is read once over the whole book**, as `--check-entry` does, and an entry whose original cannot be
//! read is reported rather than stopped — every figure then comes off the chapters alone, which is the same fall the
//! check takes.
//!
//! Exit code: `0` when every chapter ran, `1` when an entry cannot be resolved.

use std::path::Path;

use anyhow::{Context, Result};

use archive::resolve;
use editorial::element_report::{self, Kind};

/// `--element-confidence NAME`: one figure per element over the entry, over **25** scopes.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let pages = page_texts(&members, &entry)?;
    let scopes = figures(&members, &pages)?;

    write_rows(&entry, &scopes)?;
    // **The manifest is refreshed once, after every write**, for the reason `--check-entry` gives: the manifest names
    // the files an entry holds, so a refresh inside the loop would describe an entry still being written.
    archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    report(&scopes);

    Ok(0)
}

/// **The per-element figures over the entry** — the **25** scopes, one figure each.
///
/// **Read by two legs** (`00398`, [`super::element_pass`], reads Gate B off it per element), so the figure is one and
/// not two: a gate that opens here opens on the same number the published report carries, because there is one
/// arithmetic and it lives in [`editorial::element_report`].
pub(crate) fn figures(
    members: &archive::Members,
    pages: &[extract::PageText],
) -> Result<Vec<element_report::Scope>> {
    let ranges = super::check::chapter_page_ranges(members);
    let chapters = super::check::canonical_chapters(members)?;

    let readings: Vec<Vec<element_report::Scope>> = chapters
        .iter()
        .map(|(path, chapter)| {
            let (from, to) = ranges.get(path.as_str()).copied().unwrap_or((0, 0));
            element_report::over(chapter, pages, from, to)
        })
        .collect();

    Ok(element_report::weighted(&readings))
}

/// **What the entry's own pages carry**, read once over the whole book and consulted per chapter.
///
/// **An entry whose original cannot be read is measured off its chapters alone**, for the reason the other entry legs
/// give — a page reading is a second reading of the same book, so a book with no readable original still gets its
/// figures and simply carries no classifier score.
fn page_texts(members: &archive::Members, entry: &Path) -> Result<Vec<extract::PageText>> {
    let Some((original, bytes)) = super::read_back::archived_original_bytes(entry, members) else {
        println!("  {} carries no readable original — every figure comes off the chapters alone", entry.display());
        return Ok(Vec::new());
    };

    let source = super::read_back::original_on_disk("element-confidence", &original, &bytes)?;
    let extraction = extract::engine::extract_with(&source, None).with_context(|| format!("reading {}", source.display()))?;

    std::fs::remove_file(&source).ok();

    Ok(extraction.pages)
}

/// **The figures, as a side-car beside the chapters** — `element-confidence.tsv`, and not inside a chapter, for the
/// reason the other entry legs give: the report is a measurement of the run and not the run's content.
fn write_rows(entry: &Path, scopes: &[element_report::Scope]) -> Result<()> {
    let mut out = String::from("scope\tkind\tlines\ttokens\tregions\tevidence\tclassifier\tfigure\tgate_a\tgate_b\tpair\n");

    for scope in scopes {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            scope.name,
            kind_of(scope),
            scope.instances,
            scope.tokens,
            scope.regions,
            figure(scope.evidence),
            figure(scope.classifier.map(f64::from)),
            figure(scope.figure()),
            scope.gate_a(),
            scope.gate_b(),
            scope.crosses_the_bar()
        ));
    }

    let path = entry.join("element-confidence.tsv");
    std::fs::write(&path, out).with_context(|| format!("writing {}", path.display()))
}

fn kind_of(scope: &element_report::Scope) -> &'static str {
    match scope.kind {
        Kind::Element => "element",
        Kind::Presentation => "presentation",
    }
}

/// **An absent figure as an empty cell**, so a blank reads as no reading and not as a zero — the same distinction the
/// agreement report carries.
fn figure(value: Option<f64>) -> String {
    value.map_or(String::new(), |taken| format!("{taken:.4}"))
}

/// **The one line per run**, and the figures beside it.
///
/// **The count of scopes the pass runs on is the figure the reader reads**, because when a gate opens the pass runs
/// rather than being offered — the reader, 2026-12-23 — so the number is the cost, not a verdict on the book.
fn report(scopes: &[element_report::Scope]) {
    let open = scopes.iter().filter(|scope| scope.runs_the_pass()).count();
    let straddling = scopes.iter().filter(|scope| scope.crosses_the_bar()).count();
    let measured = scopes.iter().filter(|scope| scope.figure().is_some()).count();

    println!(
        "{} scopes measured — {} figures, {} with the two readings straddling the bar, {} where a gate opens and the \
         model pass runs",
        scopes.len(),
        measured,
        straddling,
        open
    );

    for scope in scopes.iter().filter(|scope| scope.gate_a()) {
        println!("  {} — Gate A: the layout models returned no region for it", scope.name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use archive::Edition;
    use super::super::check;

    /// **Every scope is one row**, and the kinds are the two tables and not a third list.
    #[test]
    fn the_rows_carry_every_scope_in_the_tables_order() {
        let scopes = editorial::element_report::weighted(&[vec![]]);

        assert_eq!(scopes.len(), 25);
        assert_eq!(scopes.iter().filter(|scope| kind_of(scope) == "element").count(), 20);
        assert_eq!(scopes.iter().filter(|scope| kind_of(scope) == "presentation").count(), 5);
    }

    /// **An absent figure is an empty cell and not a zero** (`00397`), so a blank reads as no reading.
    #[test]
    fn an_absent_figure_is_blank_and_a_present_one_is_fixed() {
        assert_eq!(figure(None), "");
        assert_eq!(figure(Some(0.9)), "0.9000");
        assert_eq!(figure(Some(f64::from(0.42_f32))), "0.4200");
    }

    /// **The chapters are taken in order and the derived copy is left alone** — the same reading `--check-entry` takes,
    /// reached rather than copied (`00397`, step 4).
    #[test]
    fn the_chapters_come_off_the_same_reading_the_check_uses() {
        let members = archive::Members(std::collections::BTreeMap::from_iter(
            ["chunks_md/00004_x.md", "chunks_adoc/00004_Density.adoc", "chunks_adoc/00002_Frame.adoc"]
                .iter()
                .map(|key| ((*key).to_string(), Vec::new())),
        ));

        let taken = check::canonical_chapters(&members).expect("reads");
        let names: Vec<&str> = taken.iter().map(|(path, _)| path.as_str()).collect();

        assert_eq!(names, vec!["chunks_adoc/00002_Frame.adoc", "chunks_adoc/00004_Density.adoc"]);
        assert_eq!(Edition::Canonical.directory(), "chunks_adoc", "the canonical copy is the one the map pairs with");
    }
}