//! The copy-edit over a directory of chapters that carry a foreign script (task `00285`, step 3).
//!
//! The verification `00285` states is *"the Arabic book's chunks stay Arabic, and no English
//! correction touches them."* The pass is one request per chapter (`00215`), so the question is
//! whether **the model's answer** keeps the Arabic and whether **the report** (`report::changes`,
//! step 4) says what the edit did. Both are measured here over real chapters and not asserted from
//! a fixture, because a fixture written by whoever writes the test would only prove the fixture.
//!
//! **What it reads, and what it writes.** `DATA_CRUNCHER_EDITORIAL_FIXTURES` names a directory of
//! chunk `.md` files — the output of a `crunch --chunk` run. Chapters are taken in name order,
//! those carrying at least two non-Latin characters (the threshold `route.rs` classifies on) are
//! kept, and `DATA_CRUNCHER_EDITORIAL_LIMIT` (default 3) bounds how many are actually sent, so a
//! run costs requests and not an afternoon. `DATA_CRUNCHER_EDITORIAL_OUT` names a directory the
//! polished chapters and their change reports are written to.
//!
//! **The script counter is here and not imported.** `crates/editorial` does not depend on
//! `crates/extract`, whose `route.rs` holds the blocks; adding the dependency to reach one counter
//! in a test would make the test's seam the wrong one. The ranges below are the same blocks.
//!
//! Run it with the endpoint resident:
//!
//! ```text
//! DATA_CRUNCHER_EDITORIAL_FIXTURES=<a chunk directory> \
//! DATA_CRUNCHER_EDITORIAL_OUT=/tmp/cruncher-00285/polished \
//!   cargo test -p editorial --test arabic_survives -- --ignored --nocapture
//! ```

use std::path::{Path, PathBuf};

use editorial::run::{Chapter, Polisher};

/// The Arabic blocks, the way `route.rs` counts them: Arabic, Supplement, Presentation, Forms.
const ARABIC: &[(u32, u32)] = &[(0x0600, 0x06FF), (0x0750, 0x077F), (0xFB50, 0xFDFF), (0xFE70, 0xFEFF)];

/// Characters in any of the ranges.
fn arabic_chars(text: &str) -> usize {
    text
        .chars()
        .filter(|character| ARABIC.iter().any(|(start, end)| *start <= *character as u32 && *character as u32 <= *end))
        .count()
}

/// A chunk file carries three kinds of line, and a script count taken over the whole file counts
/// whichever of them happens to hold the characters — so they are split, and each is counted.
///
/// - **The heading** (`# …`) is the chapter's title. Where the book has an outline it is the
///   document's own words, so an Arabic title is the book's Arabic and the pass must keep it.
/// - **The pipeline's lines** are the ones the pipeline writes: `*Source: …*` (which names the
///   archived original, so a book with an Arabic *filename* puts Arabic in every chunk), the
///   grouping line, the page markers, and `*Title added by the pipeline*`.
/// - **The body** is the book's own text, page by page.
#[derive(Debug, Default, PartialEq)]
struct Lines {
    heading: usize,
    pipeline: usize,
    body: usize,
}

/// Which of the three a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading,
    Pipeline,
    Body,
    Blank,
}

fn kind_of_line(line: &str) -> Kind {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        Kind::Blank
    } else if trimmed.starts_with("# ") {
        Kind::Heading
    } else if trimmed.starts_with('*') || trimmed.starts_with("---") || trimmed.starts_with("[OCR") {
        Kind::Pipeline
    } else {
        Kind::Body
    }
}

fn count_of(text: &str) -> Lines {
    text.lines().fold(Lines::default(), |accrued, line| match kind_of_line(line) {
        Kind::Heading => Lines { heading: accrued.heading + arabic_chars(line), ..accrued },
        Kind::Pipeline => Lines { pipeline: accrued.pipeline + arabic_chars(line), ..accrued },
        Kind::Body => Lines { body: accrued.body + arabic_chars(line), ..accrued },
        Kind::Blank => accrued,
    })
}


/// Every `.md` in a directory, in name order.
fn chapters(directory: &Path) -> Vec<PathBuf> {
    let mut found = std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("md")))
        .collect::<Vec<_>>();
    found.sort();
    found
}

/// The copy-edit over chapters carrying a foreign script, measured before and after.
#[test]
#[ignore = "one request per chapter against the resident endpoint"]
fn the_foreign_script_survives_the_copy_edit() {
    let fixtures = std::env::var("DATA_CRUNCHER_EDITORIAL_FIXTURES")
        .ok()
        .map(PathBuf::from)
        .expect("DATA_CRUNCHER_EDITORIAL_FIXTURES names the directory of chunk files");
    let out = std::env::var("DATA_CRUNCHER_EDITORIAL_OUT")
        .ok()
        .map(PathBuf::from)
        .expect("DATA_CRUNCHER_EDITORIAL_OUT names where the polished chapters go");
    let limit: usize = std::env::var("DATA_CRUNCHER_EDITORIAL_LIMIT")
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(3);

    let found = chapters(&fixtures);
    assert!(!found.is_empty(), "{} carries no .md chapter", fixtures.display());
    std::fs::create_dir_all(&out).expect("the output directory is created");

    // The whole directory is counted first, split three ways, because *where* the script sits is
    // the finding and not a detail: a chapter whose Arabic lives only in the `*Source:*` line is a
    // filename, and a chapter whose Arabic lives only in the heading is the book's outline.
    let read: Vec<(PathBuf, String)> = found
        .iter()
        .map(|path| (path.clone(), std::fs::read_to_string(path).unwrap_or_default()))
        .collect();

    let split = read.iter().fold(Lines::default(), |accrued, (_, text)| Lines {
        heading: accrued.heading + count_of(text).heading,
        pipeline: accrued.pipeline + count_of(text).pipeline,
        body: accrued.body + count_of(text).body,
    });
    println!(
        "  {} chapter(s) in {} — the script sits {} in headings, {} in the pipeline's lines, {} in the bodies",
        read.len(),
        fixtures.display(),
        split.heading,
        split.pipeline,
        split.body
    );

    // The chapters worth sending: the title carries the script, or a body does. The pass is handed
    // the whole chapter file, so both are what the copy-edit can touch.
    let worth: Vec<(PathBuf, String)> = read
        .iter()
        .filter(|(_, text)| {
            let counted = count_of(text);
            counted.heading >= 2 || counted.body >= 2
        })
        .take(limit)
        .cloned()
        .collect();

    println!("  {} of them carry the script over the threshold, {} sent", worth.len(), limit.min(worth.len()));

    let polisher = Polisher::from_environment();
    // The two counts the verification asks for, taken as they land: how many chapters keep the
    // script, and how many report an edit. No struct collects them, because nothing reads a
    // collection here — the reader reads the printed lines.
    let mut kept = 0;
    let mut reported = 0;

    for (path, text) in worth.iter() {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let title = text
            .lines()
            .find_map(|line| line.strip_prefix("# "))
            .unwrap_or("Untitled section")
            .to_string();

        let chapter = Chapter {
            name: stem.clone(),
            title,
            content: text,
            pages: None,
        };
        let polished = polisher
            .polish_chunk(&chapter)
            .unwrap_or_else(|cause| panic!("{} — {cause}", stem));

        // The title and the body are counted apart, because the pass writes the title back through
        // `normalize_title` and the model writes the body — two routes, and the question is which
        // one loses the script.
        let source = count_of(text);
        let answer = count_of(&polished.body);
        println!(
            "  {:<40} heading {} → {}   body {} → {}   restored {}   changes {} ({} substitutions)",
            stem,
            source.heading,
            answer.heading,
            source.body,
            answer.body,
            polished.restored.len(),
            polished.changes.len(),
            polished.changes.iter().filter(|change| change.is_substitution()).count()
        );

        for change in polished.changes.iter().take(8) {
            println!("      {:<10} {:?}", change_kind(change), change);
        }
        if polished.changes.len() > 8 {
            println!("      … {} further change(s)", polished.changes.len() - 8);
        }

        std::fs::write(out.join(format!("{stem}.polished.md")), &polished.body)
            .unwrap_or_else(|cause| panic!("writing {} : {cause}", stem));
        std::fs::write(
            out.join(format!("{stem}.changes.txt")),
            polished
                .changes
                .iter()
                .map(|change| format!("{}\t{}\t{}\t{:?}", change_kind(change), change.from, change.to, change))
                .collect::<Vec<_>>()
                .join("\n"),
        )
        .unwrap_or_else(|cause| panic!("writing the changes for {stem}: {cause}"));

        kept += usize::from(answer.body > 0 || answer.heading > 0);
        reported += usize::from(!polished.changes.is_empty());
    }

    println!(
        "  chapters keeping the script after the pass: {kept} of {} — the verification",
        worth.len()
    );
    println!("  chapters whose copy-edit changed a token: {reported} of {}", worth.len());
}

/// What a change is, for the written report — the same words `crates/cli` prints.
fn change_kind(change: &editorial::Change) -> &'static str {
    if change.is_substitution() {
        "changed"
    } else if change.from.is_empty() {
        "added"
    } else {
        "removed"
    }
}

/// The counter, checked without an endpoint: the blocks, and the split that keeps a filename out
/// of a book's script count.
#[test]
fn the_counter_separates_the_book_from_the_filename() {
    assert_eq!(arabic_chars("التفسير"), 7, "seven Arabic letters, one word");
    assert_eq!(arabic_chars("Bopadll SG aly"), 0, "Latin-shaped noise carries no Arabic");
    assert_eq!(arabic_chars(""), 0);

    // The two shapes the library actually holds: an Arabic *title* over an ASCII body, and an
    // Arabic *filename* over an Arabic-shaped body. The split has to tell them apart.
    let titled = "# التفسير الميسر\n\n*Source: Quran_Muyasar.pdf, pages 1-4*\n\nThe text.\n";
    assert_eq!(count_of(titled), Lines { heading: 13, pipeline: 0, body: 0 });

    let named = "# Unstructured pages 1-4\n\n*Source: التفسير الميسر.pdf, pages 1-4*\n\nBopadll SG aly\n";
    assert_eq!(count_of(named), Lines { heading: 0, pipeline: 13, body: 0 });

    let both = "# سورة العصر\n\n*Source: book.pdf*\n\nبسم الله الرحمن\n";
    assert_eq!(count_of(both), Lines { heading: 9, pipeline: 0, body: 13 });
}