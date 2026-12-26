//! `--review-queue NAME | all` (task `00302`, step 5 — the consumer `00298` step 1 asks for).
//!
//! **The reader reviews the pages the pipeline was least sure of.** `00298`: *"sort the queue below `00280`'s
//! threshold worst first per book"* — and the threshold is `extract::engine::confidence::REVIEW_THRESHOLD`, **0.90**,
//! which [`chunk::verify::review_queue`] takes rather than a second number being written here. That is the whole of
//! step 5's first consumer: the per-page line `00302` stores in every entry (`confidence.tsv`), read through
//! [`archive::resolve`] so a **packed** entry answers the same as an unpacked one, ordered worst first so the loop
//! starts on the page that most needs looking at.
//!
//! ## Two consumers, one line, and this is the first
//!
//! [`super::read_back`] already reads the same artefact — it builds the set `00290` reads back in **page order**,
//! because a run over an entry is a run over a book. This route takes the same pages in the opposite order, for the
//! opposite reason: the reader reviews one page at a time. **One bar, two orders**, and the module that owns both is
//! `chunk::verify`, so the two routes cannot drift about which pages qualify.
//!
//! The second consumer is `00296`'s agreement report, which names the pages that fall under its own bar; both figures
//! now sit in one entry rather than in two runs the reader has to keep apart.
//!
//! ## It writes nothing, and that is the choice
//!
//! No artefact, no manifest refresh — the discipline `--list-archives` and `--quality-report` carry rather than the
//! one `--redraw-entry` and `--agreement-entry` do. The queue is **asked for**, not stored: `00298` is a review and
//! not a gate, and a stored queue would go stale the first time an entry was re-scored.
//!
//! ## An entry without the line is reported, not skipped
//!
//! `confidence.tsv` is written by the ingest pass on **paged** sources only, so a sectioned book carries none, and an
//! entry predating `00302` carries none either. Both are named as *no confidence line* rather than folded into a
//! zero, because a book with nothing wrong on it and a book the pipeline never scored are not the same finding.
//!
//! Exit code: `0` when the run read what it was asked for — the queue is a review, not a gate, so a book with
//! thirty pages under the bar is not a failure. `1` when a named entry is missing or corrupt, or when its line is
//! malformed, which `archive::parse_confidence` reports by line number.

use std::path::{Path, PathBuf};

use anyhow::Result;

use archive::{live_entries, resolve};
use chunk::verify;

/// **How many of a book's worst pages the run names.** The rest are counted, not printed — a book with ninety pages
/// under the bar is read by its worst twelve and its total, and the full order is reproducible by running again.
const NAMED: usize = 12;

const RULE: &str = "============================================================";

/// **One book's queue** — the pages under the bar, worst first, each named with the chapter written from it.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    /// The entry's directory name.
    pub entry: String,
    /// How many pages the entry's line carries — the denominator the count under the bar is read against.
    pub scored: usize,
    /// The pages under the bar, worst first ([`chunk::verify::review_queue`]).
    pub queued: Vec<(u32, f64)>,
    /// Page → chapter file, from the entry's own `map.yaml`, so the reader is shown the page **and** the copy it
    /// belongs to (`00298`: *"show the original page beside the markdown"*). Empty where the map names no pages.
    pub owners: Vec<(u32, String)>,
}

impl Book {
    /// **Whether the book has anything under the bar.**
    #[must_use]
    pub fn clean(&self) -> bool {
        self.queued.is_empty()
    }

    /// **The chapter a queued page was written into**, or `-` when no entry claims the page — a page the map does not
    /// carry is still queued, and the missing owner is reported rather than dropped.
    fn owner(&self, page: u32) -> &str {
        self.owners
            .iter()
            .find(|(owner_page, _)| *owner_page == page)
            .map_or("-", |(_, file)| file.as_str())
    }
}

/// **The library's figures**, added over the books that carry a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Totals {
    /// Books carrying a per-page line.
    pub books: usize,
    /// Pages scored across them.
    pub scored: usize,
    /// Pages under the bar.
    pub queued: usize,
}

impl Totals {
    /// **The share of scored pages under the bar**, `0.0` when nothing was scored.
    #[must_use]
    pub fn share(&self) -> f64 {
        if self.scored == 0 {
            return 0.0;
        }

        self.queued as f64 / self.scored as f64
    }
}

/// **The figures over every book**, so the library line is added rather than accumulated during the print.
#[must_use]
pub fn totals(books: &[Book]) -> Totals {
    books.iter().fold(Totals::default(), |totals, book| Totals {
        books: totals.books + 1,
        scored: totals.scored + book.scored,
        queued: totals.queued + book.queued.len(),
    })
}

/// **One book's lines** — the header, the count against the bar, and the worst pages with the chapter each belongs to.
///
/// Pure, so the shape the reader is handed is tested without an entry on disk.
#[must_use]
pub fn book_lines(book: &Book) -> Vec<String> {
    let mut lines = vec![format!("  {}", book.entry)];

    if book.clean() {
        lines.push(format!("    {} pages scored, none under 0.90", book.scored));
        return lines;
    }

    lines.push(format!(
        "    {} pages scored, {} under 0.90, worst first",
        book.scored,
        book.queued.len()
    ));

    for (page, score) in book.queued.iter().take(NAMED) {
        lines.push(format!("      p{:04}   {:.2}   {}", page, score, book.owner(*page)));
    }

    let rest = book.queued.len() - NAMED.min(book.queued.len());
    if rest > 0 {
        lines.push(format!("      … and {rest} more"));
    }

    lines
}

/// `--review-queue NAME | all`: the pages the pipeline was least sure of, worst first, per book.
pub fn run(archive_dir: &Path, target: &str) -> Result<i32> {
    let named = target != "all";
    let entries: Vec<PathBuf> = if named {
        vec![archive_dir.join(target)]
    } else {
        live_entries(archive_dir)
    };

    if entries.iter().all(|entry| !entry.exists()) {
        if named {
            println!("  ✗ {} — no such entry in {}", target, archive_dir.display());
            return Ok(1);
        }
        println!("  No archives found.");
        return Ok(0);
    }

    let edition = archive::Edition::from_environment();
    let mut books: Vec<Book> = Vec::new();
    let mut failures = 0usize;

    println!("\n{RULE}");
    println!("Review Queue — pages under 0.90, worst first");
    println!("{RULE}\n");

    for entry in entries {
        let members = match resolve(&entry) {
            Ok(members) => members,
            Err(error) => {
                println!("  ✗ {} — corrupt archive: {error}", entry.file_name().unwrap_or_default().to_string_lossy());
                failures += 1;
                continue;
            }
        };

        let name = entry.file_name().unwrap_or_default().to_string_lossy().into_owned();

        // **Strict, and the failure is named**: `archive::parse_confidence` reports a malformed line by number, and a
        // line that cannot be read is a defect in the entry rather than a book that came out clean.
        match members.confidence() {
            Ok(None) => {
                println!("  – {name} — no confidence line (a sectioned book, or one predating 00302)");
                failures += usize::from(named);
            }
            Ok(Some(line)) => {
                let owners: Vec<(u32, String)> = {
                    let owners = super::read_back::page_owners(&members, edition);
                    owners.owner.iter().map(|(page, file)| (*page, file.clone())).collect()
                };

                let book = Book {
                    entry: name,
                    scored: line.len(),
                    queued: verify::review_queue(&line),
                    owners,
                };

                for line in book_lines(&book) {
                    println!("{line}");
                }
                println!();

                books.push(book);
            }
            Err(error) => {
                println!("  ✗ {name} — unreadable confidence line: {error}");
                failures += 1;
            }
        }
    }

    let totals = totals(&books);

    if totals.books > 0 {
        println!("{RULE}");
        println!(
            "  {} of {} scored pages under 0.90 across {} book(s) — {:.1} %",
            totals.queued, totals.scored, totals.books, totals.share() * 100.0
        );
        println!("{RULE}");
    }

    Ok(crate::commands::exit_code(failures == 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Book {
        Book {
            entry: "A_Book_0000000000000000".into(),
            scored: 365,
            queued: vec![(154, 0.42), (9, 0.71), (41, 0.85)],
            owners: vec![(9, "chunks_md/chapter_03.md".into()), (154, "chunks_md/chapter_12.md".into())],
        }
    }

    /// **The worst page is named first, with the chapter it was written into** — the reader reviews one page at a
    /// time and is shown the copy beside it (`00298`: *"show the original page beside the markdown"*).
    #[test]
    fn the_worst_page_heads_the_book_and_names_its_chapter() {
        let lines = book_lines(&book());

        assert_eq!(lines[1], "    365 pages scored, 3 under 0.90, worst first");
        assert!(
            lines[2].starts_with("      p0154   0.42   chunks_md/chapter_12.md"),
            "the worst page leads, got {:?}",
            lines[2]
        );
    }

    /// **A page no chapter carries is still named**, with `-` in its place — dropping it would quietly lose a page
    /// the pipeline scored and could not place.
    #[test]
    fn a_page_no_chapter_carries_is_named_without_one() {
        let lines = book_lines(&book());

        assert!(
            lines[3].contains("p0009") && lines[3].contains("chunks_md/chapter_03.md"),
            "the placed page keeps its chapter, got {:?}",
            lines[3]
        );
        assert!(
            lines[4].contains("p0041") && lines[4].ends_with("-"),
            "the unplaced page is named with no chapter, got {:?}",
            lines[4]
        );
    }

    /// **A book over the naming cap is counted whole**, and the remainder is named as a remainder rather than dropped.
    #[test]
    fn the_pages_past_the_cap_are_counted_not_lost() {
        let queued: Vec<(u32, f64)> = (1..=30).map(|page| (page, 0.50)).collect();
        let wide = Book { queued, ..book() };

        let lines = book_lines(&wide);

        assert_eq!(lines[1].matches("30 under 0.90").count(), 1, "the count is the whole queue");
        assert_eq!(
            lines.iter().filter(|line| line.starts_with("      p")).count(),
            NAMED,
            "the worst twelve are named, got {}",
            NAMED
        );
        assert!(lines.last().unwrap().contains("… and 18 more"), "got {:?}", lines.last());
    }

    /// **A clean book is named as clean, with its count** — the same page figure, the opposite finding.
    #[test]
    fn a_clean_book_reports_its_own_count() {
        let clean = Book { queued: vec![], ..book() };

        let lines = book_lines(&clean);

        assert_eq!(lines.len(), 2, "a clean book prints a header and one line");
        assert_eq!(lines[1], "    365 pages scored, none under 0.90");
        assert!(clean.clean());
    }

    /// **The library figures are added over the books**, so the closing line is a total and not a running guess.
    #[test]
    fn the_totals_add_over_the_books() {
        let totals = totals(&[book(), Book { queued: vec![(3, 0.60)], ..book() }]);

        assert_eq!(totals.books, 2);
        assert_eq!(totals.scored, 730);
        assert_eq!(totals.queued, 4);
        assert!(totals.share() > 0.005, "4 of 730, got {:.4}", totals.share());
    }

    /// **Nothing scored gives nothing to divide**, so the share is `0.0` and not a panic — a library of entries all
    /// predating `00302` prints no closing line at all.
    #[test]
    fn nothing_scored_is_not_a_division() {
        assert_eq!(Totals::default().share(), 0.0);
        assert_eq!(totals(&[]).scored, 0);
    }
}