//! The reading leg over a directory of fixture pages (task `00284`, step 1).
//!
//! `00255` measured four pages against a hand transcription and decided which reader runs on which
//! page class. The run behind that table invoked the Tesseract binary from a Python script, so the
//! figures had a script's provenance and not the pipeline's. **This is the same run through
//! `crates/ocr`** — `Policy::from_environment`, `pixmap`, `recognise` — the three calls
//! `crates/extract/src/engine/ocr.rs` makes, so the incumbent's numbers are the ones the product
//! would produce and the bar `00284` has to clear is measured on the pipeline's own leg.
//!
//! **What it writes, and where.** One `<stem>.ocr.txt` per page into `DATA_CRUNCHER_OCR_FIXTURE_OUT`,
//! beside a console line per page giving the visible-character count (`ocr::visible_chars`, the
//! number `substitute.rs`'s `Visible`/`Thin` rule compares against). The scoring is *not* here: the
//! recall against a hand transcription is `difflib`'s matching blocks over normalised token lists
//! (`00255`'s metric), and reproducing it in Rust would be a second implementation of the measure
//! rather than a measurement.
//!
//! **The pages are the ones already measured, not re-rendered.** `/tmp/ocr_fixtures` holds PNGs
//! rendered at 144 dpi — the pipeline's own scale, `Policy`'s `DEFAULT_SCALE` of 2.0 — so decoding
//! them keeps the pixels `00255` scored. Re-rendering from the book would change the picture and
//! make the two tables incomparable.
//!
//! Run it with the library bound and the binary on the PATH:
//!
//! ```text
//! DATA_CRUNCHER_OCR_FIXTURES=/tmp/ocr_fixtures \
//! DATA_CRUNCHER_OCR_FIXTURE_OUT=/tmp/cruncher-00284/answers \
//!   cargo test -p ocr --test fixture_run -- --ignored --nocapture
//! ```

use std::path::{Path, PathBuf};

use ocr::{pixmap, recognise, visible_chars, Policy};

/// Write the page's pixels out beside the fixture, so a script beside this run can hand the same
/// bytes to the binary in another format. `crates/ocr` is measured through its own interface, so
/// this is a measurement aid and not part of it.
fn dump_pixels(page: &Path, directory: &Path) {
    let image = image::open(page).unwrap_or_else(|cause| panic!("{} does not decode: {cause}", page.display()));
    let rgba = image.to_rgba8();
    let stem = page.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    std::fs::write(directory.join(format!("{stem}.dims")), format!("{} {}", rgba.width(), rgba.height()))
        .unwrap_or_else(|cause| panic!("writing the dimensions for {stem}: {cause}"));
    std::fs::write(directory.join(format!("{stem}.rgba")), rgba.as_raw())
        .unwrap_or_else(|cause| panic!("writing the pixels for {stem}: {cause}"));
}

/// Every `.png` in a directory, in name order.
fn pages(directory: &Path) -> Vec<PathBuf> {
    let mut found = std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("png"))
        })
        .collect::<Vec<_>>();
    found.sort();
    found
}

/// The words in an answer — a second count beside the characters, because a page of Latin-shaped
/// noise has plenty of characters and no words, and the two disagree on exactly the page `00255`
/// measured as *"0 Arabic characters, 762 Latin"*.
fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Run the installed leg over every fixture page and write one answer file per page.
#[test]
#[ignore = "runs the reading leg over a fixture directory; both paths are the operator's"]
fn the_installed_leg_reads_every_fixture_page() {
    let fixtures = std::env::var("DATA_CRUNCHER_OCR_FIXTURES")
        .ok()
        .map(PathBuf::from)
        .expect("DATA_CRUNCHER_OCR_FIXTURES names the directory of fixture pages");
    let output = std::env::var("DATA_CRUNCHER_OCR_FIXTURE_OUT")
        .ok()
        .map(PathBuf::from)
        .expect("DATA_CRUNCHER_OCR_FIXTURE_OUT names where the answers go");

    let found = pages(&fixtures);
    assert!(!found.is_empty(), "{} carries no .png page", fixtures.display());
    std::fs::create_dir_all(&output).expect("the answer directory is created");

    // The same pixels, written out for a script beside this run (task `00284`, step 1).
    for page in &found {
        dump_pixels(page, &output);
    }

    // `Some(true)` forces the leg: a fixture page is an image by construction, and auto would turn
    // OCR off for a document with no image-only page — which is a fact about a book, not a page.
    let policy = Policy::from_environment(Some(true));
    let executable = policy.executable.clone().expect("the Tesseract binary is on the PATH");

    for (index, page) in found.iter().enumerate() {
        let image = image::open(page).unwrap_or_else(|cause| panic!("{} does not decode: {cause}", page.display()));
        let rgba = image.to_rgba8();
        let picture = pixmap(rgba.width() as usize, rgba.height() as usize, rgba.as_raw());

        let answer = match recognise(&executable, &picture, &policy, (index + 1) as u32) {
            Ok(text) => text,
            Err(cause) => {
                println!("  {:<28} {}", page.file_name().unwrap_or_default().to_string_lossy(), cause);
                continue;
            }
        };

        let stem = page.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        std::fs::write(output.join(format!("{stem}.ocr.txt")), &answer)
            .unwrap_or_else(|cause| panic!("writing the answer for {stem}: {cause}"));

        println!(
            "  {:<28} {:>7} visible chars  {:>6} words  {}x{}",
            stem,
            visible_chars(&answer),
            words(&answer),
            rgba.width(),
            rgba.height()
        );
    }
}

/// The count is the pipeline's own, and the answer file is the page's text with nothing added.
#[test]
fn the_counts_are_the_numbers_the_rule_compares() {
    assert_eq!(visible_chars(" a\n b "), 2);
    assert_eq!(words(" a\n b "), 2);
    assert_eq!(words(""), 0);
    assert_eq!(words("   "), 0, "whitespace alone is not a word");
}