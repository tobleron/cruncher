//! **The note numbers the page prints**, and how far the marker leg reaches the chunk (task `00367`).
//!
//! The footnote criterion measured **0** markers against the **76 + 3** note regions the layout model reads on the
//! same pages, and the question behind that **0** is whether it is a mark the pipeline dropped or a mark the book
//! never printed. The two answers are different work, so this reads the pages and says which one it is.
//!
//! ```bash
//! cargo run --release -p chunk --example marks
//! cargo run --release -p chunk --example marks -- --book "Britannica Volume 7 first 100 pages.pdf" --page 20
//! ```
//!
//! **The number that decides it is the note region's own leading digit.** A page prints a numbered footnote when the
//! note's text begins with its number, and that is the link the marker is placed against — the sentence cites the
//! number and the note at the foot carries it. A note region with no leading digit has no marker to place.
//!
//! Measured, one pass per book:
//!
//! | Book | Pages | Note regions | Numbered | Raised digit runs |
//! |---|---|---|---|---|
//! | *Science of Everyday Things*, Volume 2 | **365** | **79** | **0** | **276** |
//! | *Britannica*, Volume 7, first **100** pages | **100** | **16** | **3** | **46** |
//!
//! So the Science book's **0** is what its pages carry — its **79** note areas are **47** boxes at the top of a page
//! holding the running head or the chapter's name and **32** picture captions, credits and bibliography lines — and
//! the Britannica book's markers are written by the leg that is already in the writer: `…the British consular
//! service. ^1^` with `footnote:[1 For full information…]` at the foot of the same chapter.
//!
//! **The raised digit runs are mostly exponents**, and that is why the count of them is not the marker count: `10⁻¹¹`
//! is raised digits too. The note region's own number is what separates the two.

use std::path::PathBuf;

use extract::engine::style::Raised;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let page_of = argument(&arguments, "--page");

    let pdfium = extract::engine::native::pdfium().unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let mut evidence = extract::engine::read::read(&document).unwrap_or_else(|cause| panic!("the read failed: {cause}"));
    extract::engine::layout::apply(&document, &mut evidence.pages)
        .unwrap_or_else(|cause| panic!("the layout leg failed: {cause}"));

    let pages: Vec<extract::PageText> = extract::engine::page_texts(&evidence.pages);
    let mut raised_digit_runs = 0usize;
    let mut notes = 0usize;
    let mut numbered = 0usize;

    for page in pages.iter() {
        raised_digit_runs += page
            .spans
            .iter()
            .flatten()
            .filter(|run| run.raised == Raised::Above && is_digits(&run.text))
            .count();

        // **Every page carrying a note, in one pass**, because reading one page on its own costs a whole read of the
        // book and the link between a marker and its note is the question (task `00367`).
        let found: Vec<&extract::engine::layout::Region> = page
            .regions
            .iter()
            .filter(|region| chunk::regions::FOOTNOTE_LABELS.contains(&region.label.as_str()))
            .collect();

        notes += found.len();
        numbered += found.iter().filter(|region| numbered_by(region)).count();

        if !found.is_empty() || page_of.is_some_and(|wanted| wanted == page.n) {
            let raised: Vec<String> = page
                .spans
                .iter()
                .flatten()
                .filter(|run| run.raised == Raised::Above && is_digits(&run.text))
                .map(|run| run.text.trim().to_string())
                .collect();

            println!("p{} notes {} raised-digits {:?}", page.n, found.len(), raised);

            for region in found.iter() {
                println!("     note [{} {:.0},{:.0}→{:.0},{:.0}] {}", region.label, region.x, region.y, region.right, region.bottom, region.text);
            }
        }

        if page_of.is_some_and(|wanted| wanted == page.n) {
            println!("--- p{} text ---\n{}", page.n, page.text);
        }
    }

    println!("pages read: {}", pages.len());
    println!("raised digit runs: {raised_digit_runs}");
    println!("note regions the layout model reads: {notes}");
    println!("of those, numbered by the page itself: {numbered}");
}

/// Whether a run's characters are all digits, which is what an exponent's `-11` is not.
fn is_digits(text: &str) -> bool {
    let trimmed = text.trim();

    !trimmed.is_empty() && trimmed.chars().all(|character| character.is_ascii_digit())
}

/// **Whether the page numbers the note itself**, and the reading is the note's own leading digits — the number the
/// marker in the sentence carries, which is the only link between the two that the page states.
fn numbered_by(region: &extract::engine::layout::Region) -> bool {
    region
        .text
        .trim_start()
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .next()
        .is_some()
}

/// One argument's value, so a single page can be read rather than the whole book.
fn argument(arguments: &[String], name: &str) -> Option<u32> {
    let position = arguments.iter().position(|argument| argument == name);

    position.and_then(|index| arguments.get(index + 1)?.parse().ok())
}

/// The book's own name, so the read is over one document and not a guess at a path.
fn book_of(arguments: &[String]) -> String {
    let position = arguments.iter().position(|argument| argument == "--book");

    position
        .and_then(|index| arguments.get(index + 1).cloned())
        .unwrap_or_else(|| "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf".to_string())
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|cause| panic!("the project root could not be resolved: {cause}"))
}