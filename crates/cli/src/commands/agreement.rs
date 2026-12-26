//! `--agreement-entry NAME` (task `00296`): how much of the original reached the edition, per page, over the whole
//! book.
//!
//! The reader's claim, quoted in `docs/Objectives.md`: *"once an equivalent polished markdown ebook is generated matching
//! 100 % accuracy with the original then chatting with it will give ACCURATE results."* This route turns that into a
//! number. The arithmetic is [`editorial::measure`] — the four figures the reader's own definition names — and what
//! is here is the reading: which side of each page each figure comes from, and what the run reports.
//!
//! **Both sides come out of the entry and the book, and neither is recomputed.** The original side is the archived
//! original's own bytes, read out of the entry's members by [`super::read_back::archived_original_bytes`] — the route
//! a compressed entry is measured through, since `pack` keeps the original inside `payload.lzma` — and run through
//! [`extract::engine::extract_with`], which is the same engine and the same OCR policy the chunks were written from,
//! so a page is measured against the text the pipeline actually had. The edition side is the chapter file the page belongs to, matched by
//! [`super::read_back::page_owners`] — the same `map.yaml` rule `00290` and `00294` read, taken from one place rather
//! than written again.
//!
//! **The edition side is the whole chapter, not a page's worth of it.** `--read-back-entry` trims the chapter to
//! [`chat::budget::DEFAULT_TRIM_CHARS`] because a *reading* is aimed at a page; this measures whether the page's own
//! words are anywhere in what was written, and trimming the chapter would put every word past the bound in the
//! *missing* column. The two figures are different questions and both are recorded.
//!
//! ## The four figures, and which one the bar reads
//!
//! The reader, 2026-12-19: the measure is *"word accuracy resemblance and equation or number resemblance"* — not look
//! and layout — and, mid-turn, *"the ORDER of information matters."* So one run writes four shares: **coverage** (every
//! token of the page, furniture included), **prose** (the author's words, the book's repeated heads set aside),
//! **numbers** (the digits and equations alone) and **order** (how much of the page's sequence reached the chapter).
//!
//! [`BAR`] reads **coverage**, unchanged, so the measurement the bar was set on stays comparable with the one already
//! taken over the library — **48 of 2 305** pages under 0.95. The other three are reported beside it rather than behind
//! it, because replacing the figure would make the two runs incomparable. Which figure the bar reads is printed with
//! the result rather than left to this doc comment.
//!
//! **`order` is new and it is linear.** A caption lifted above its picture is the reader's own mis-representation, and
//! the bag measure cannot see it. `00290`'s read-back still carries the leg that reads a page back against the text
//! written from it; this reports sequence per page and does not claim to settle that question alone.
//!
//! ## The entry's own per-page score, read beside it
//!
//! `00302`, step 5's second consumer: *"point `00298` and `00296` at it — the review queue sorts on the per-page score
//! and the agreement report names pages, instead of both working off a chapter figure."* The entry carries
//! `confidence.tsv`, the per-page score `00280` writes at ingest, and this route reads it so the two figures land in
//! **one** artefact instead of in two runs the reader keeps apart.
//!
//! **Two bars, one table, and neither folded into the other.** [`BAR`] here reads *coverage* of the page's words;
//! [`REVIEW_THRESHOLD`] is `0.90` over the page's own score. The column carries the second beside the first, and `-`
//! where the entry has no line for that page — a book predating `00302` and a book scored clean are not the same
//! finding, which is why `--review-queue` names the two apart too.
//!
//! **Nothing in the entry is edited.** One artefact, `agreement.tsv`, and the manifest refreshed over it — the
//! discipline `--redraw-entry` and `--read-back-entry` carry.
//!
//! Exit code: `0` when every page carrying text clears [`BAR`], `1` when one falls under it. An entry with no pages
//! to measure returns `0`, the empty-run convention `--assess-entry`, `--redraw-entry` and `--read-back-entry` carry.

use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};

/// **The bar `--review-queue` reads**, taken from the module that owns it rather than written again here
/// (`00302`, step 5 — the two routes must not drift about which pages qualify).
use extract::engine::confidence::REVIEW_THRESHOLD;

/// **The bar the edition has to clear before it is published as polished** (`00296`, step 4).
///
/// Set from the measured distribution over the stress library, and the measurement behind it is written in the task
/// file rather than left to this constant — a bar is a decision and a decision is kept where it can be read.
pub const BAR: f64 = 0.95;

/// **One page's agreement** — one row of `agreement.tsv`.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    /// The page number, physical.
    page: u32,
    /// The chapter file that carries it, or `-` when no entry claims the page.
    chunk: String,
    /// The four figures the reader's definition names, all taken over one tokenisation of the two sides.
    fidelity: editorial::Fidelity,
    /// The coverage share, or `None` for a page carrying no text at all.
    coverage: Option<f64>,
    /// **The entry's own per-page score** (`00302`, step 5), or `None` where the entry carries no line for the page —
    /// a sectioned book and one predating `00302`, and not a page scored perfect.
    confidence: Option<f64>,
    /// Why the page falls short, or nothing when it clears [`BAR`].
    note: String,
}

impl Row {
    /// **Whether the page carries text to be agreed about** — a page with none is not a page the edition failed.
    fn scored(&self) -> bool {
        self.fidelity.whole.original > 0
    }

    /// **Whether the page clears the bar** — only a scored page is judged, and one no chunk carries scores at `0.0`.
    fn clears(&self) -> bool {
        !self.scored() || self.coverage.is_some_and(|coverage| coverage >= BAR)
    }
}

/// `--agreement-entry NAME`: measure every page of the entry against the text written from it, and report the book's
/// figure and the pages that fall short.
pub fn run(archive_dir: &Path, name: &str) -> Result<i32> {
    let entry = archive_dir.join(name);
    let members = archive::resolve(&entry).with_context(|| format!("resolving {}", entry.display()))?;

    let edition = archive::Edition::from_environment();

    // **The original side is the book the entry came from**, read out of the entry's resolved members rather than off
    // the filesystem — the same route `archive::verify_checksum` carries, and the one a packed entry has to go through.
    let (original, bytes) = super::read_back::archived_original_bytes(&entry, &members).with_context(|| {
        format!("reading the archived original of {} — no `cksum` names it", entry.display())
    })?;

    // **Pdfium binds a file and not a buffer**, so the original is put on a path for the length of the run.
    let source = super::read_back::original_on_disk("agreement", &original, &bytes)?;

    let started = Instant::now();
    let extraction =
        extract::engine::extract_with(&source, None).with_context(|| format!("reading {}", source.display()))?;
    let read_seconds = started.elapsed().as_secs_f64();

    std::fs::remove_file(&source).ok();

    let owners = super::read_back::page_owners(&members, edition);

    if extraction.pages.is_empty() {
        println!("  {} carries no page to measure", edition.directory());
        return Ok(0);
    }

    // **`00302`, step 5's second consumer**: the entry's own per-page line, read strictly, so a malformed line is
    // named by the line that carries it rather than dropped and the page reported as unscored. `--review-queue` takes
    // the same reading over the same artefact — one line, two consumers, one answer to a corrupt entry.
    let confidence = members
        .confidence()
        .with_context(|| format!("reading the per-page confidence line of {}", entry.display()))?;

    let rows = score(&extraction.pages, &owners, &members, confidence.as_deref().unwrap_or(&[]));

    let target = entry.join("agreement.tsv");
    std::fs::write(&target, table(&rows)).with_context(|| format!("writing {}", target.display()))?;

    let manifest = archive::writer::write_integrity_manifest(&entry).context("refreshing integrity.json")?;

    report(&rows, read_seconds, &target, &manifest);

    Ok(if rows.iter().any(|row| !row.clears()) { 1 } else { 0 })
}

/// **Every page of the book, measured against the chapter written from it.**
///
/// A page no entry claims is still a row — its text reached nothing, which is the largest disagreement there is, and
/// dropping it would let a book look better by losing pages.
fn score(
    pages: &[extract::PageText],
    owners: &super::read_back::PageOwners,
    members: &archive::Members,
    confidence: &[(u32, f64)],
) -> Vec<Row> {
    let started = Instant::now();

    // **Furniture is a property of the book and not of a page**, so every page's text is read once before any of them
    // is measured: a running head is only recognisable as one when it is seen repeating. One book is ~1.3 MB of text
    // against a ~20 s reading, so the pass over it does not move the run.
    let texts: Vec<String> = pages.iter().map(|page| page.text.clone()).collect();
    let furniture = editorial::Furniture::of(&texts);

    println!(
        "  {} word(s) set aside as the book's furniture{}",
        furniture.len(),
        if furniture.is_empty() { " — no repeated run reaches the bar" } else { "" }
    );

    let rows: Vec<Row> = pages
        .iter()
        .map(|page| {
            let file = owners.owner(page.n);
            let written = file
                .and_then(|name| members.get(name))
                .map(String::from_utf8_lossy)
                .map(|text| text.into_owned());

            let fidelity = editorial::measure(&page.text, written.as_deref().unwrap_or(""), &furniture);
            let coverage = (fidelity.whole.original > 0).then(|| fidelity.whole.coverage());

            Row {
                page: page.n,
                chunk: file.map_or_else(|| "-".to_string(), |name| (*name).to_string()),
                fidelity,
                coverage,
                confidence: score_of(confidence, page.n),
                note: String::new(),
            }
        })
        .map(|row| note(&row))
        .collect();

    let seconds = started.elapsed().as_secs_f64();
    println!(
        "  scored {} page(s) in {:.1} s, {:.1} ms a page",
        rows.len(),
        seconds,
        seconds * 1000.0 / f64::max(rows.len() as f64, 1.0)
    );

    rows
}

/// **The score the entry carries for one page**, or `None` where it carries no line for it.
///
/// `archive::parse_confidence` returns the line **sorted by page**, so this is a search and not a sweep over 365
/// pages, and a page the entry never scored is `None` and not `0.0` — the same choice [`super::review`] makes, because
/// a book predating `00302` and a book scored clean are not the same finding.
fn score_of(confidence: &[(u32, f64)], page: u32) -> Option<f64> {
    confidence
        .binary_search_by_key(&page, |(number, _)| *number)
        .ok()
        .map(|index| confidence[index].1)
}

/// **Why a page falls short**, in the word the table carries — `no-chunk` when no entry claims it, `under <bar>` when
/// one does and the page comes in below it, and nothing when the page clears.
fn note(row: &Row) -> Row {
    let note = if row.chunk == "-" {
        "no-chunk".to_string()
    } else if row.clears() {
        String::new()
    } else {
        format!("under {:.2}", BAR)
    };

    Row { note, ..row.clone() }
}

/// **The decision the page carries** (`00361`, step 3, `00359`'s criterion: *resolved, unresolved, and unresolved
/// because the page could not be read*).
///
/// Three states and nothing else, and the reason each is one of them:
///
/// - **`resolved`** — the page carries text and clears [`BAR`], so the source and the edition agree and there is no
///   word for the page to settle.
/// - **`unreadable`** — the page carries no text at all, so nothing can be decided from it; this is `00359`'s third
///   state and it is a fact about the page and not a failure of the edition.
/// - **`unresolved`** — the page carries text and comes in below the bar, so the page's own reading has to settle the
///   disagreement. **Until a vision pass answers it, this is the honest state** — the reader's rule is that the change
///   is taken *only when the context is in its favour*, and a page nobody has looked at has no context yet.
///
/// A page no entry claims is `unresolved` and not `resolved`: its text reached nothing, which [`note`] already names
/// as `no-chunk`, and the two columns say the same thing from two sides.
#[must_use]
fn decision(row: &Row) -> &'static str {
    if !row.scored() {
        "unreadable"
    } else if row.clears() {
        "resolved"
    } else {
        "unresolved"
    }
}

/// `agreement.tsv`: one row per page, tab separated, header first.
///
/// The three later columns are the reader's own clauses — the author's words with the book's furniture out, the digits
/// and equations, and the sequence — each with its denominator beside it so a low figure can be read as *"of how many"*.
/// A page carrying no text keeps `-` in every share, by [`share`]'s reason.
///
/// **The last two columns are the entry's own score and the note** (`00302`, step 5) — the per-page figure the ingest
/// pass wrote, `-` where the entry carries no line, and then the human-readable reason. The note stays last so the
/// field a reader scans by hand ends the row.
fn table(rows: &[Row]) -> String {
    let mut out = String::from(
        "page\tchunk\toriginal\tpresent\tmissing\tadded\tcoverage\tfaithfulness\tprose\twords\tnumbers\tdigits\torder\tkept\tdisplaced\tconfidence\tdecision\tnote\n",
    );

    for row in rows.iter() {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.page,
            row.chunk,
            row.fidelity.whole.original,
            row.fidelity.whole.present,
            row.fidelity.whole.missing(),
            row.fidelity.whole.added(),
            share(row.coverage),
            share(Some(row.fidelity.whole.faithfulness())),
            share(row.scored().then(|| row.fidelity.prose.coverage())),
            row.fidelity.prose.original,
            share(row.scored().then(|| row.fidelity.numbers.coverage())),
            row.fidelity.numbers.original,
            share(row.scored().then(|| row.fidelity.order.share())),
            row.fidelity.order.kept,
            row.fidelity.order.displaced,
            share(row.confidence),
            decision(row),
            row.note,
        ));
    }

    out
}

/// **A share, or `-` where there is none** — a page carrying no text has nothing to be agreed about, and writing
/// `1.0` there would read as a perfect page rather than an empty one.
fn share(coverage: Option<f64>) -> String {
    coverage.map_or_else(|| "-".to_string(), |value| format!("{value:.4}"))
}

/// **What the pass measured**, printed as it lands: the book figure, the pages that fall short, and the cost.
fn report(rows: &[Row], read_seconds: f64, target: &Path, manifest: &Path) {
    let scored: Vec<&Row> = rows.iter().filter(|row| row.scored()).collect();

    let original: usize = scored.iter().map(|row| row.fidelity.whole.original).sum();
    let present: usize = scored.iter().map(|row| row.fidelity.whole.present).sum();
    let missing: usize = scored.iter().map(|row| row.fidelity.whole.missing()).sum();
    let added: usize = scored.iter().map(|row| row.fidelity.whole.added()).sum();

    // **The book figure of each of the three later shares**, over the tokens rather than over the pages' shares, so a
    // short page cannot lift the book by clearing alone.
    let prose_original: usize = scored.iter().map(|row| row.fidelity.prose.original).sum();
    let prose_present: usize = scored.iter().map(|row| row.fidelity.prose.present).sum();
    let digits: usize = scored.iter().map(|row| row.fidelity.numbers.original).sum();
    let digits_present: usize = scored.iter().map(|row| row.fidelity.numbers.present).sum();
    let kept: usize = scored.iter().map(|row| row.fidelity.order.kept).sum();
    let displaced: usize = scored.iter().map(|row| row.fidelity.order.displaced).sum();

    let short: Vec<&Row> = rows.iter().filter(|row| !row.clears()).collect();

    let coverage = if original == 0 { 1.0 } else { present as f64 / original as f64 };
    let prose = if prose_original == 0 { 1.0 } else { prose_present as f64 / prose_original as f64 };
    let numbers = if digits == 0 { 1.0 } else { digits_present as f64 / digits as f64 };
    let order = if kept + displaced == 0 { 1.0 } else { kept as f64 / (kept + displaced) as f64 };

    println!("  {} page(s) measured, {} carrying text", rows.len(), scored.len());

    // **The decision the pages carry** (`00361`, step 3) — the count the reader's criterion asks for, and the
    // three states named in `decision`. `unresolved` is the pages a vision pass has yet to answer.
    let resolved = rows.iter().filter(|row| decision(row) == "resolved").count();
    let unresolved = rows.iter().filter(|row| decision(row) == "unresolved").count();
    let unreadable = rows.iter().filter(|row| decision(row) == "unreadable").count();
    println!(
        "  decisions: {} resolved, {} unresolved, {} unreadable",
        resolved,
        unresolved,
        unreadable
    );
    println!(
        "  the book agrees {:.4} — {} of {} tokens present, {} absent, {} invented",
        coverage,
        present,
        original,
        missing,
        added
    );
    println!(
        "  the author's words agree {:.4} — {} of {} present, the book's repeated heads set aside",
        prose,
        prose_present,
        prose_original
    );
    println!(
        "  the numbers agree {:.4} — {} of {} digit tokens present",
        numbers,
        digits_present,
        digits
    );
    println!(
        "  the order holds {:.4} — {} of {} paired words kept, {} displaced",
        order,
        kept,
        kept + displaced,
        displaced
    );
    println!("  the bar of {:.2} reads the whole-page figure", BAR);

    // **`00302`, step 5's second consumer**: the entry's own per-page line read beside this run's bar, so the two
    // figures sit in one entry and one artefact instead of in two runs the reader keeps apart. The two bars are printed
    // as two figures and not reconciled — a page can clear one and fall under the other, and both are true.
    let carried = rows.iter().filter(|row| row.confidence.is_some()).count();

    if carried == 0 {
        println!("  the entry carries no per-page score — a sectioned book, or one predating 00302");
    } else {
        let under_review = short
            .iter()
            .filter(|row| row.confidence.is_some_and(|score| score < REVIEW_THRESHOLD))
            .count();

        println!(
            "  {} of {} page(s) carry the entry's own score; {} of the short pages are also under {:.2} — a second figure, not this bar",
            carried,
            rows.len(),
            under_review,
            REVIEW_THRESHOLD
        );
    }

    // **The pages that fall short, by name**, and the reason each one carries — the reader's step 3.
    for row in short.iter().take(20) {
        println!(
            "  p{:04} {} — {} of {} present, order {:.2}, {}",
            row.page,
            row.chunk,
            row.fidelity.whole.present,
            row.fidelity.whole.original,
            row.fidelity.order.share(),
            row.note
        );
    }
    if short.len() > 20 {
        println!("  … and {} more page(s) under {:.2}", short.len() - 20, BAR);
    }

    println!("  {:.1} s reading the book back off disk", read_seconds);
    println!("  Wrote {}", target.display());
    println!("  Refreshed {}", manifest.display());
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::commands::read_back::PageOwners;

    /// **An entry holding the named chapters**, nothing else — the members the route reads.
    fn members(chunks: &[&str]) -> archive::Members {
        let members = chunks
            .iter()
            .enumerate()
            .map(|(index, chunk)| ((*chunk).to_string(), format!("the river charter of chapter {index}").into_bytes()))
            .collect();

        archive::Members(members)
    }

    /// **One page of the original**, the two fields the measure reads and the rest empty — the shape the engine
    /// answers with.
    fn page(n: u32, text: &str) -> extract::PageText {
        extract::PageText { baseline_columns: false,
            n,
            text: text.to_string(),
            ocr: false,
            images: 0,
            folio: None,
            indents: Vec::new(),
            columns: Vec::new(),
            regions: Vec::new(),
            edges: Vec::new(),
            spans: Vec::new(),
        }
    }

    /// **A page whose words all reach its chapter is complete** — the same fact the arithmetic states, taken through
    /// the route's own reading of an entry.
    #[test]
    fn a_page_inside_its_chapter_clears_the_bar() {
        let owned = PageOwners {
            owner: BTreeMap::from([(7u32, "chunks_adoc/one.adoc".to_string())]),
        };
        let members = members(&["chunks_adoc/one.adoc"]);

        let rows = score(&[page(7, "the river charter")], &owned, &members, &[]);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].chunk, "chunks_adoc/one.adoc");
        assert_eq!(rows[0].coverage, Some(1.0));
        assert!(rows[0].clears());
        assert_eq!(rows[0].note, "");
    }

    /// **A page no entry claims is a row, at zero** — the largest disagreement there is, and not a page that drops
    /// out of the table.
    #[test]
    fn a_page_with_no_chunk_is_reported_and_short() {
        let owned = PageOwners::default();
        let members = members(&[]);

        let rows = score(&[page(3, "the river charter")], &owned, &members, &[]);

        assert_eq!(rows[0].chunk, "-");
        assert_eq!(rows[0].coverage, Some(0.0));
        assert_eq!(rows[0].note, "no-chunk");
        assert!(!rows[0].clears());
    }

    /// **A page carrying no text is not judged** — `-` in the table and clearing the bar, because an empty plate has
    /// nothing to lose.
    #[test]
    fn a_blank_page_is_reported_without_a_share() {
        let owned = PageOwners::default();
        let members = members(&[]);

        let rows = score(&[page(1, "— \n\n")], &owned, &members, &[]);

        assert!(!rows[0].scored());
        assert_eq!(rows[0].coverage, None);
        assert!(rows[0].clears());
        assert_eq!(share(rows[0].coverage), "-");
    }

    /// **The page carries the score the entry stored** (`00302`, step 5's second consumer) — the entry's own line read
    /// into the same artefact as the agreement figures, so the two sit together instead of in two runs.
    #[test]
    fn a_page_carries_the_score_the_entry_stored() {
        let owned = PageOwners {
            owner: BTreeMap::from([(7u32, "chunks_adoc/one.adoc".to_string())]),
        };
        let members = members(&["chunks_adoc/one.adoc"]);

        let rows = score(
            &[page(7, "the river charter"), page(8, "the charter")],
            &owned,
            &members,
            &[(7, 0.85), (8, 0.95)],
        );

        assert_eq!(rows[0].confidence, Some(0.85));
        assert_eq!(rows[1].confidence, Some(0.95));
    }

    /// **A page the entry never scored carries no score, and is not scored at zero** — the choice `--review-queue`
    /// makes for the same reason: a book predating `00302` and a book scored clean are not the same finding.
    #[test]
    fn an_unscored_page_is_dashed_and_not_zero() {
        let owned = PageOwners {
            owner: BTreeMap::from([(7u32, "chunks_adoc/one.adoc".to_string())]),
        };
        let members = members(&["chunks_adoc/one.adoc"]);

        let rows = score(&[page(7, "the river charter")], &owned, &members, &[]);

        assert_eq!(rows[0].confidence, None);
        assert_eq!(share(rows[0].confidence), "-");
    }

    /// **The table carries the decision beside the note** — eighteen columns, and the note still last, because
    /// the field a reader scans by hand ends the row.
    #[test]
    fn the_table_carries_the_score_before_the_note() {
        let header = table(&[]);
        let columns: Vec<&str> = header.lines().next().unwrap_or_default().split('\t').collect();

        assert_eq!(columns.len(), 18, "got {:?}", columns);
        assert_eq!(columns[15], "confidence");
        assert_eq!(columns[16], "decision");
        assert_eq!(columns[17], "note");
    }

    /// **Every page carries one of the three decisions** (`00361`, step 3) — and a page with no text is
    /// `unreadable` and not `unresolved`, because the reader's third state is a fact about the page.
    #[test]
    fn the_decision_is_read_off_the_page_and_the_bar() {
        let owned = PageOwners {
            owner: BTreeMap::from([(1u32, "chunks_adoc/one.adoc".to_string())]),
        };
        let members = members(&["chunks_adoc/one.adoc"]);

        // A page whose words all reach its chapter.
        let clean = score(&[page(1, "the river charter")], &owned, &members, &[]);
        // A page no chapter carries, whose text reached nothing.
        let orphan = score(&[page(2, "the river charter")], &PageOwners::default(), &members, &[]);
        // A page carrying no text at all.
        let blank = score(&[page(3, "")], &owned, &members, &[]);

        assert_eq!(decision(&clean[0]), "resolved");
        assert_eq!(decision(&orphan[0]), "unresolved");
        assert_eq!(decision(&blank[0]), "unreadable");
    }

    /// **The original is put where the engine can read it**, and the bytes survive the trip — a packed entry is
    /// measured through this, since there is no file on disk for the engine to bind.
    #[test]
    fn the_original_is_written_where_the_engine_can_read_it() {
        let bytes = b"%PDF-1.7 the archived original";

        let path = crate::commands::read_back::original_on_disk("agreement", "original.pdf", bytes)
            .expect("the scratch file is written");

        assert_eq!(std::fs::read(&path).expect("the original reads back"), bytes);

        std::fs::remove_file(&path).ok();
    }

    /// **The table carries a share to four places and a dash where there is none.**
    #[test]
    fn a_share_is_written_or_dashed() {
        assert_eq!(share(Some(0.954321)), "0.9543");
        assert_eq!(share(None), "-");
    }
}