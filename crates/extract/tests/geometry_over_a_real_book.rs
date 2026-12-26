//! The two derivations of task `00288` over *Science of Everyday Things*, the book they were measured
//! on: the printed folio and the paragraph fragments.
//!
//! `engine/folios.rs` and `engine/indents.rs` hold the rules as arithmetic and their unit tests hold
//! them as fixtures. This holds them against the **365 pages** the numbers came from, because a rule
//! that reproduces a count on paper and mislabels a real page is the failure the first pass made — and
//! three of the four readings in these modules were measured wrong on this book before the right one.
//!
//! | What | Measured | Where |
//! |---|---|---|
//! | Pages with a folio | **330 of 365**, **4 roman** | `engine/folios.rs` |
//! | The same, with the bare opening line | **339 of 365** | `folios::opening` |
//! | The front matter | p4 `iii`, p5 `v`, p7 `vii`, p8 `1` | both rules |
//! | The arabic drift | **−6 to +7** (p31 → 25, p346 → 353) | read per page, never computed |
//! | Page 36's paragraph starts | **6** marked, against 57 (median) and 114 (minimum) | `engine/indents.rs` |
//!
//! Pdfium is bound by `DATA_CRUNCHER_PDFIUM`, so the tests are ignored by default and the run names the
//! variable when the library is not there — `00282`'s rule, applied to a check rather than to a leg.

use std::path::{Path, PathBuf};

use extract::engine::{folios, indents, native, read};

const BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The book's pages, with both derivations run over them.
fn geometry() -> read::Evidence {
    let pdfium = native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let document = pdfium
        .load_pdf_from_file(&project_root().join("data").join("input").join(BOOK), None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", BOOK));

    let mut evidence = read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));
    folios::apply(&mut evidence.pages);
    indents::apply(&mut evidence.pages, &evidence.lines);

    evidence
}

fn folio(evidence: &read::Evidence, number: u32) -> Option<String> {
    evidence.pages.iter().find(|page| page.n == number)?.folio.clone()
}

/// The whole-book figure the module's doc comment states: **330 by the furniture rule, 339 with the
/// opening-line fallback**.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn most_pages_carry_a_printed_folio_and_a_few_are_roman() {
    let evidence = geometry();
    let pages = evidence.pages.len();
    assert_eq!(pages, 365, "the measurement was taken over 365 pages");

    let with_folio: Vec<&str> = evidence.pages.iter().filter_map(|page| page.folio.as_deref()).collect();
    assert_eq!(with_folio.len(), 339, "measured 339 of 365, got {}", with_folio.len());

    let romans = with_folio.iter().filter(|folio| !folio.chars().all(|c| c.is_ascii_digit())).count();
    assert_eq!(romans, 4, "measured 4 in romans, got {romans}");
}

/// The front matter is numbered in romans on **the same footer** as the arabic body, which is why the
/// rule removes folio tokens from both ends of a line rather than stripping digits anywhere.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_front_matter_is_numbered_in_romans_on_the_books_own_footer() {
    let evidence = geometry();

    assert_eq!(folio(&evidence, 4).as_deref(), Some("iii"), "p4 is the contents");
    assert_eq!(folio(&evidence, 5).as_deref(), Some("v"), "p5 is the introduction");
    assert_eq!(folio(&evidence, 7).as_deref(), Some("vii"), "p7 is the advisory board");
}

/// The book's own contents page cross-checks the reading: p4 lists `Introduction....v` and p5 prints
/// `v`. The two agree, which is what makes the folio worth carrying.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_books_contents_page_agrees_with_the_folio_it_lists() {
    let evidence = geometry();

    let contents = evidence.pages.iter().find(|page| page.n == 4).expect("p4 exists");
    assert!(contents.text.contains("Introduction"), "p4 is the contents page");
    assert!(
        contents.text.contains(".v") || contents.text.contains("…v") || contents.text.contains("...v"),
        "p4 lists the introduction at folio v: {:?}",
        contents.text.lines().take(12).collect::<Vec<_>>()
    );
    assert_eq!(folio(&evidence, 5).as_deref(), Some("v"), "and p5 prints it");
}

/// The nine part openers the furniture rule misses, where the folio sits **alone on a line**.
/// [`apply`] runs the opening line as the fallback, so the wire carries them; the measurement is that
/// exactly nine pages needed it, all at the top and none at the bottom.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_opening_line_recovers_the_pages_the_footer_rule_misses() {
    let evidence = geometry();

    // The pages that needed the fallback: the opening line is a bare number and no repeated line
    // carries one. Measured at nine across the book — p8, p40, p96, p132, p155, p180, p251, p305, p323.
    let openers: Vec<u32> = evidence
        .pages
        .iter()
        .filter(|page| page.text.lines().find(|line| !line.trim().is_empty()).is_some_and(|line| is_a_number(line.trim())))
        .map(|page| page.n)
        .collect();

    assert_eq!(openers.len(), 9, "measured 9 part openers, got {openers:?}");
    assert!(openers.contains(&8) && openers.contains(&40), "p8 and p40 are both of them: {openers:?}");
    assert_eq!(folio(&evidence, 8).as_deref(), Some("1"), "p8's folio travels on the wire");
    assert_eq!(folio(&evidence, 40).as_deref(), Some("35"), "and p40's");
}

/// A bare folio token: digits, or the romans.
fn is_a_number(token: &str) -> bool {
    !token.is_empty() && token.chars().all(|c| c.is_ascii_digit() || matches!(c, 'i' | 'v' | 'x' | 'I' | 'V' | 'X'))
}

/// The cover, the title page and the copyright page carry **no** folio, and stay without one — which
/// is why the sequence starts at `00000` on a cover rather than on a numbered page.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_cover_and_the_imprint_carry_no_folio() {
    let evidence = geometry();

    for number in 1..=3 {
        let page = evidence.pages.iter().find(|page| page.n == number).expect("the page exists");
        assert!(page.folio.is_none(), "p{number} prints no folio, got {:?}", page.folio);
        assert!(folios::opening(&page.text).is_none(), "p{number} does not open on a number either");
    }
}

/// The drift is **−6 to +7**, which is why the folio is read per page and never computed from a
/// constant: p31 prints 25 and p346 prints 353.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_drift_between_the_two_numbers_is_not_a_constant() {
    let evidence = geometry();

    let arabic: Vec<(u32, i64)> = evidence
        .pages
        .iter()
        .filter_map(|page| {
            let printed: i64 = page.folio.as_deref()?.parse().ok()?;
            Some((page.n, printed - i64::from(page.n)))
        })
        .collect();

    assert!(!arabic.is_empty());
    let (lowest, highest) = arabic.iter().fold((i64::MAX, i64::MIN), |(low, high), (_, drift)| (low.min(*drift), high.max(*drift)));

    assert!(lowest < 0 && highest > 0, "the drift runs both ways: {lowest}..{highest}");
    assert!(
        highest - lowest > 4,
        "measured −6 to +7, a span of 13; got {lowest}..{highest}, which is wider than any constant could serve"
    );
    assert_eq!(
        folio(&evidence, 31).and_then(|folio| folio.parse::<i64>().ok()),
        Some(25),
        "p31 prints 25"
    );
}

/// Page 36's paragraph starts: the **modal** margin marks 6, the median would mark 57 and the page's
/// minimum 114. The measurement `crates/extract/examples/digest.rs` made before it became a module.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_modal_margin_marks_the_paragraph_starts_and_nothing_else() {
    let evidence = geometry();

    let page = evidence.pages.iter().find(|page| page.n == 36).expect("p36 exists");
    assert_eq!(page.indents.len(), 6, "measured 6 paragraph starts on page 36, got {}", page.indents.len());

    let lines = evidence.lines.iter().find(|lines| lines.page == 35).expect("p36 has geometry");
    let edges: Vec<f64> = lines.lines.iter().map(|line| line.x).collect();

    let median = {
        let mut sorted = edges.clone();
        sorted.sort_by(f64::total_cmp);
        sorted[sorted.len() / 2]
    };
    let minimum = edges.iter().copied().fold(f64::INFINITY, f64::min);

    // The two wrong readings, counted rather than asserted away: both mark far more than six.
    let by_median = edges.iter().filter(|edge| *edge - median > 1.0).count();
    let by_minimum = edges.iter().filter(|edge| *edge - minimum > 1.0).count();

    assert!(by_median > page.indents.len(), "the median marks {by_median}, measured 57");
    assert!(by_minimum > page.indents.len(), "the minimum marks {by_minimum}, measured 114");
    assert!(minimum < edges.iter().copied().fold(f64::NEG_INFINITY, f64::max) - 1.0, "the running head sits left of the body");
}

/// A page's text carries **no** indentation, which is the reason the geometry has to travel at all:
/// measured at **0** blank lines across 91 lines of page 36.
#[test]
#[ignore = "needs the Pdfium library and the book: DATA_CRUNCHER_PDFIUM, cargo test -- --ignored"]
fn the_page_text_keeps_no_indentation_for_the_fragments_to_restore() {
    let evidence = geometry();

    let page = evidence.pages.iter().find(|page| page.n == 36).expect("p36 exists");
    assert_eq!(page.text.lines().count(), 91, "measured 91 lines on page 36");
    assert!(
        !page.text.lines().any(|line| line.trim().is_empty()),
        "measured 0 blank lines, so a paragraph boundary is not in the text"
    );
    assert!(
        page.text.lines().all(|line| !line.starts_with(' ') && !line.starts_with('\t')),
        "no leading whitespace survives the read"
    );
}