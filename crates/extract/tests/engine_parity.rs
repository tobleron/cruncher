//! The engine parity job (task 00249, step 4): the Rust PDF engine against the reference.
//!
//! The reference is the frozen capture — `tests/fixtures/oracle/<entry>/extraction.json`, written
//! by `_python_scripts/processing/capture_oracle.py` under PyMuPDF — and the probe is
//! `crates/extract`'s own Pdfium engine, run over the same book. The two answer the same
//! contract, so the comparison is field by field, the way `crates/cli/tests/chunk_parity.rs`
//! ran the two chunkers: **counts, and the disagreements named rather than smoothed**.
//!
//! The books are read off the archive, because `data/input/` is empty in a working tree, and an
//! entry keeps its original loose unless it was compressed (`original.Pdf` or `original.pdf`,
//! neither assumed). A capture with no book beside it is skipped rather than counted.
//!
//! `#[ignore]`d for the same reason the client's parity test is: it needs the native library
//! (`DATA_CRUNCHER_PDFIUM`) and the books on disk. The comparison itself is a pure function
//! over two `Extraction`s, so its arithmetic is unit-tested below without either.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use extract::engine;
use extract::engine::text::normalise;
use extract::Extraction;

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One book, measured on both sides.
#[derive(Debug, Clone, PartialEq)]
struct Comparison {
    book: String,
    pages_probe: usize,
    pages_reference: usize,
    identical_pages: usize,
    chars_probe: usize,
    chars_reference: usize,
    /// The share of the probe's words the reference also carries.
    words_shared: usize,
    words_probe: usize,
    /// Outline entries, and the titles the two sides have in common.
    outline_probe: usize,
    outline_reference: usize,
    shared_titles: usize,
    /// The first page the two sides differ on, and where in it.
    first_difference: Option<(usize, usize)>,
}

impl Comparison {
    /// `99.4%` — the share a reader wants to see, not a ratio.
    fn word_share(&self) -> f64 {
        if self.words_probe == 0 {
            return 100.0;
        }
        100.0 * self.words_shared as f64 / self.words_probe as f64
    }

    fn char_share(&self) -> f64 {
        if self.chars_reference == 0 {
            return 100.0;
        }
        100.0 * self.chars_probe as f64 / self.chars_reference as f64
    }
}

/// Measure one book against its capture. Pure: two extractions in, the numbers out, so it
/// runs without the native library.
fn compare(book: &str, probe: &Extraction, reference: &Extraction) -> Comparison {
    // Both legs go through the same normalisation (`engine::text::normalise`) — the engine
    // has already run it on its own pages, and it is idempotent, so what is left after it is
    // the *content* difference rather than the encoding one. A frozen capture that carries
    // `\r\n` or a control byte is measured on the same footing as the engine's answer.
    let probe_pages: Vec<String> = probe.pages.iter().map(|page| normalise(&page.text)).collect();
    let reference_pages: Vec<String> = reference.pages.iter().map(|page| normalise(&page.text)).collect();

    let identical_pages = probe_pages
        .iter()
        .zip(reference_pages.iter())
        .filter(|(probe_text, reference_text)| probe_text == reference_text)
        .count();

    let probe_words = word_set(&probe_pages.join(" "));
    let reference_words = word_set(&reference_pages.join(" "));
    let words_shared = probe_words.intersection(&reference_words).count();

    let probe_titles: HashSet<String> = probe.outline.iter().map(|entry| entry.title.clone()).collect();
    let reference_titles: HashSet<String> = reference.outline.iter().map(|entry| entry.title.clone()).collect();

    Comparison {
        book: book.to_string(),
        pages_probe: probe_pages.len(),
        pages_reference: reference_pages.len(),
        identical_pages,
        chars_probe: probe_pages.iter().map(|text| text.chars().count()).sum(),
        chars_reference: reference_pages.iter().map(|text| text.chars().count()).sum(),
        words_shared,
        words_probe: probe_words.len(),
        outline_probe: probe.outline.len(),
        outline_reference: reference.outline.len(),
        shared_titles: probe_titles.intersection(&reference_titles).count(),
        first_difference: first_difference(&probe_pages, &reference_pages),
    }
}

/// Where the two sides first part company: the page, then the character. `None` when every
/// page they both have matches, which is the fact worth printing as loudly as a difference.
fn first_difference(probe: &[String], reference: &[String]) -> Option<(usize, usize)> {
    probe
        .iter()
        .zip(reference.iter())
        .enumerate()
        .find_map(|(index, (probe_text, reference_text))| {
            (probe_text != reference_text).then(|| (index + 1, first_offset(probe_text, reference_text)))
        })
}

fn first_offset(probe: &str, reference: &str) -> usize {
    probe
        .char_indices()
        .zip(reference.char_indices())
        .find(|(probe_char, reference_char)| probe_char.1 != reference_char.1)
        .map(|(probe_char, _)| probe_char.0)
        .unwrap_or(0)
}

/// Words, case-folded and stripped to alphanumerics — the same tokenisation the step-2
/// measurement used, so the numbers are comparable with the table already in the task file.
fn word_set(text: &str) -> HashSet<String> {
    text
        .split(|character: char| !character.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|word| !word.is_empty())
        .collect()
}

/// Every capture the library froze, with the book it was frozen from.
fn paired_captures(root: &Path) -> Vec<(String, PathBuf, PathBuf)> {
    let mut pairs = Vec::new();
    for capture in read_dir(root.join("tests/fixtures/oracle")) {
        let name = capture.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let json = capture.join("extraction.json");
        if !json.is_file() {
            continue;
        }
        // The archive entry carries the same directory name, and its loose original is the
        // book the capture was taken from. Only a **PDF** is paired: the engine reads PDFs,
        // and an EPUB or DOCX original would fail the bind rather than be measured
        // (measured 2026-12-14: `Encyclopedia_Britannica,_Volume_10` is `original.epub`).
        let source = read_dir(root.join("data").join("archive").join(&name))
            .into_iter()
            .find(|file| is_pdf_original(file));
        if let Some(source) = source {
            pairs.push((name, source, json));
        }
    }
    pairs.sort();
    pairs
}

/// A loose `original.*` file that is a PDF — the one source the engine reads.
fn is_pdf_original(file: &Path) -> bool {
    let name = file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    name.starts_with("original.")
        && file.extension().map(|extension| extension.eq_ignore_ascii_case("pdf")).unwrap_or(false)
}

fn read_dir(path: PathBuf) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
        .map(|listing| listing.filter_map(Result::ok).map(|entry| entry.path()).collect())
        .unwrap_or_default();
    entries.sort();
    entries
}

#[test]
#[ignore = "needs the Pdfium library and the books: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_engine_and_the_reference_are_compared_over_the_library() {
    let root = project_root();
    let pairs = paired_captures(&root);
    if pairs.is_empty() {
        eprintln!("skipped: no capture has a book beside it under {}", root.display());
        return;
    }

    let mut rows = Vec::new();
    for (name, source, json) in &pairs {
        let reference: Extraction = serde_json::from_str(
            &std::fs::read_to_string(json).expect("the capture reads"),
        )
        .unwrap_or_else(|error| panic!("{}: the capture is not the contract shape: {error}", name));
        let probe = engine::extract(source)
            .unwrap_or_else(|error| panic!("{}: the engine failed: {error}", name));
        rows.push(compare(name, &probe, &reference));
    }

    println!("\n| Book | Pages (engine/reference) | Identical pages | Char share | Words shared | Outline (engine/reference) | Shared titles | First difference |");
    println!("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for row in &rows {
        println!(
            "| {} | {} / {} | {} | {:.1}% | {} of {} | {} / {} | {} | {}",
            row.book,
            row.pages_probe,
            row.pages_reference,
            row.identical_pages,
            row.char_share(),
            row.words_shared,
            row.words_probe,
            row.outline_probe,
            row.outline_reference,
            row.shared_titles,
            match row.first_difference {
                Some((page, offset)) => format!("page {page} at char {offset}"),
                None => "none".to_string(),
            }
        );
    }

    // The structural facts hold on every book; the text fidelity is measured, not asserted,
    // because step 2 established that byte identity is unreachable through normalisation.
    let page_mismatches: Vec<&Comparison> = rows.iter().filter(|row| row.pages_probe != row.pages_reference).collect();
    assert!(page_mismatches.is_empty(), "page counts disagree: {:?}", page_mismatches.iter().map(|row| &row.book).collect::<Vec<_>>());
    assert!(rows.iter().all(|row| row.words_probe == 0 || row.word_share() > 90.0), "a book lost most of its vocabulary");
    assert!(rows.iter().all(|row| row.outline_probe == 0 || row.outline_reference == 0 || row.shared_titles > 0), "an outline shares no title at all");
}

#[test]
fn the_comparison_is_measurable_without_the_library() {
    // Two extractions of one page: identical text, and one that is not.
    let page = |text: &str| extract_with(vec![text], vec![]);
    let probe = page("Chapter One\r\nThe river runs north.\x02");
    let reference = page("Chapter One\nThe river runs north.");

    let measured = compare("book", &probe, &reference);
    assert_eq!(measured.pages_probe, 1);
    assert_eq!(measured.identical_pages, 1, "the two normalisations are the whole fix");
    assert_eq!(measured.first_difference, None);
    // Chapter, One, The, river, runs, north — six, not five.
    assert_eq!(measured.words_probe, 6);
    assert_eq!(measured.words_shared, 6);
    assert!((measured.word_share() - 100.0).abs() < f64::EPSILON);

    let diverged = compare("book", &page("Chapter One"), &page("Chapter Two"));
    assert_eq!(diverged.identical_pages, 0);
    assert_eq!(diverged.first_difference, Some((1, 8)), "the first character that parts");
    assert_eq!(diverged.words_shared, 1, "`Chapter` is the only word both carry");
    assert!(diverged.word_share() < 100.0);
}

#[test]
fn the_word_tokenisation_strips_punctuation_and_case() {
    // `is_alphanumeric` keeps an accented letter, so `naïve` is a word: the tokeniser folds
    // case and strips punctuation, not script. A set is compared, because a `HashSet` carries
    // no order and the step-2 table read the counts, not a sequence.
    let expected: HashSet<String> = ["well", "known", "7e80ef8e", "naïve"].into_iter().map(str::to_string).collect();
    assert_eq!(word_set("Well-known, 7e80ef8e — naïve!"), expected);
    assert!(word_set("   ").is_empty());
}

#[test]
fn a_capture_without_a_book_is_not_counted() {
    let root = project_root();
    let pairs = paired_captures(&root);
    // Every pair resolves to a real file on both sides, or the job is not runnable at all.
    assert!(pairs.iter().all(|(_, source, json)| source.is_file() && json.is_file()));
}

fn extract_with(pages: Vec<&str>, _outline: Vec<[i32; 3]>) -> Extraction {
    Extraction {
        format: ".pdf".to_string(),
        paged: true,
        page_count: pages.len() as u32,
        pages: pages
            .into_iter()
            .enumerate()
            .map(|(index, text)| extract::PageText { baseline_columns: false, n: index as u32 + 1, text: text.to_string(), ocr: false, images: 0, folio: None, indents: Vec::new(), columns: Vec::new(), regions: Vec::new(), edges: Vec::new(), spans: Vec::new() })
            .collect(),
        outline: Vec::new(),
        sections: Vec::new(),
    }
}