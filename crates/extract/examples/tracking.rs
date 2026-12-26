//! The letter-spacing measurement behind rule 1 (task `00331`) — **is a word gap wider than a letter gap in
//! points, and not only in spaces?**
//!
//! [`crate::engine::structure::runin`] recorded that the text layer flattens both gaps into single spaces on some
//! runs (`E L E C T R I C C H A R G E .` carries **no wide gap at all**), which is why that leg returns the runs
//! verbatim and de-spaces none of them. The text layer is not the only reading: Pdfium gives every character its
//! own `origin()`, so the advance between two glyphs is measurable in points even where the string shows one
//! space. This diagnostic is that measurement, and it decides whether rule 1 is deterministic (`D`) or needs the
//! vision leg (`V`).
//!
//! **The signature is geometric, not textual.** A first reading took the population from the text — four or more
//! consecutive short tokens — and it caught **8 413** lines, because `the`, `and`, `of`, `one`, `each`, `its` and
//! `own` are all short and prose scatters them. Tracking is not a property of the words; it is a property of the
//! advances, so the population comes from the advances and the text is read off the lines it finds.
//!
//! ```bash
//! cargo run -p extract --example tracking -- --signature --pages 14-14
//! cargo run -p extract --example tracking -- --summary
//! ```

use std::path::{Path, PathBuf};

use pdfium_render::prelude::PdfPageText;

/// A gap is **wide** when it sits this far over the run's own median gap. `runin` measured the word gaps of
/// `C O N S E R V AT I O N   OF   MASS.` at **9** and **6** spaces against single ones between the letters, so the
/// margin is real where the printer leaves one; 1.4 is under it with room beside it.
const WIDE_RATIO: f64 = 1.4;

/// One glyph on a line, with the horizontal origin Pdfium reports for it.
struct Glyph {
    character: char,
    x: f64,
}

/// One baseline's worth of glyphs, as the page prints it.
struct Line {
    glyphs: Vec<Glyph>,
}

impl Line {
    fn text(&self) -> String {
        self.glyphs.iter().map(|glyph| glyph.character).collect()
    }

    /// The widest advance a **letter** takes to the glyph after it — the line's own letter advance, at its worst.
    /// The pair is keyed on the glyph *before* the gap, because that glyph's advance is the one being measured.
    fn widest_letter_gap(&self) -> Option<f64> {
        self.pairs()
            .filter(|(from, _)| !from.character.is_whitespace())
            .map(|(from, to)| to.x - from.x)
            .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// The narrowest advance a **space** takes to the glyph after it — the page's tightest word gap, and the one
    /// figure the signature rests on. Keyed on the space itself: a punctuation mark's own advance is a fraction of
    /// a letter's, so measuring from the mark rather than the space reads the mark, and a first version of this
    /// did exactly that and found **3** tracked lines in **29 441**.
    fn narrowest_word_gap(&self) -> Option<f64> {
        self.pairs()
            .filter(|(from, _)| from.character.is_whitespace())
            .map(|(from, to)| to.x - from.x)
            .min_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
    }

    fn pairs(&self) -> impl Iterator<Item = (&Glyph, &Glyph)> {
        self.glyphs.windows(2).map(|pair| (&pair[0], &pair[1]))
    }

    /// **A tracked line is one where every word gap is wider than every letter gap.** Letter-spacing widens the
    /// whole line, so the spaces go with it and stay wider; in running text the space sits *inside* the range of
    /// letter advances, because `m` and `w` are wider than a space and a space is narrower than both.
    fn tracked(&self) -> bool {
        match (self.narrowest_word_gap(), self.widest_letter_gap()) {
            (Some(word), Some(letter)) => word > letter,
            _ => false,
        }
    }

    /// Every space's own advance on the line — the gap a word takes, in points.
    fn space_advances(&self) -> Vec<f64> {
        self.pairs()
            .filter(|(from, _)| from.character.is_whitespace())
            .map(|(from, to)| to.x - from.x)
            .collect()
    }

    /// **A line carrying a tracked stretch**, found locally rather than over the whole line: a run-in heading sits
    /// inside a body line whose own spaces are ordinary, so the line fails [`Line::tracked`] while the run inside
    /// it is tracked. A gap is wide when it sits over the line's own median space advance.
    fn wide_stretch(&self) -> bool {
        let advances = self.space_advances();
        let Some(median) = median(&advances) else { return false };

        advances.iter().any(|advance| *advance > median * WIDE_RATIO)
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let range = range_of(&arguments);
    let summary = arguments.iter().any(|argument| argument == "--summary");
    let signature = arguments.iter().any(|argument| argument == "--signature");
    let lines_mode = arguments.iter().any(|argument| argument == "--lines");

    let pdfium = extract::engine::native::pdfium()
        .unwrap_or_else(|cause| panic!("the Pdfium library is not bound: {cause}"));
    let path = project_root().join("data").join("input").join(book_of(&arguments));
    let document = pdfium
        .load_pdf_from_file(&path, None)
        .unwrap_or_else(|cause| panic!("{} would not load: {cause}", path.display()));

    let pages = document.pages();
    let mut lines = 0usize;
    let mut tracked = 0usize;
    let mut pages_with_a_tracked_line = 0usize;
    let mut wide_runs = 0usize;
    let mut flat_runs = 0usize;

    for index in pages.as_range() {
        let number = index.max(0) as u32 + 1;
        if !range.contains(&number) {
            continue;
        }

        let page = pages
            .get(index)
            .unwrap_or_else(|cause| panic!("page {} would not load: {cause}", number));
        let Ok(text_layer) = page.text() else { continue };
        let height = page.height().value as f64;

        let mut found = 0usize;

        for line in lines_of(&text_layer, height) {
            lines += 1;

            if line.tracked() {
                tracked += 1;
                found += 1;

                if lines_mode && !summary {
                    println!("p{number}  {}", line.text().trim());
                }
            }

            // The run search runs on the lines that carry a tracked stretch, found locally: a run-in heading sits
            // inside a body line whose own spaces are ordinary, so the line fails `tracked()` while the run inside
            // it is tracked. Gating on `tracked()` found **3** runs in **365** pages.
            if !line.wide_stretch() {
                continue;
            }

            for run in runs_in(&line) {
                let gaps: Vec<f64> = run
                    .windows(2)
                    .map(|pair| pair[1].1 - pair[0].1)
                    .collect();

                let Some(median) = median(&gaps) else { continue };
                if gaps.iter().any(|gap| *gap > median * WIDE_RATIO) {
                    wide_runs += 1;
                } else {
                    flat_runs += 1;
                }

                if signature && !summary {
                    println!(
                        "p{number}  {:?}  median {:.1}, wide {}",
                        run.iter().map(|(token, _)| token).collect::<Vec<_>>(),
                        median,
                        gaps.iter().filter(|gap| **gap > median * WIDE_RATIO).count()
                    );
                }
            }
        }

        if found > 0 {
            pages_with_a_tracked_line += 1;
        }
    }

    if (signature || lines_mode) && !summary {
        return;
    }

    let share = if lines == 0 { 0.0 } else { 100.0 * tracked as f64 / lines as f64 };

    println!(
        "\nlines read {lines}\npages carrying a tracked line {pages_with_a_tracked_line}\ntracked lines {tracked} — {share:.1}% of the lines read"
    );
    println!(
        "runs read {}\n  with a gap wider than the run's own median (the printer left one): {}\n  flat, every gap within {}x: {}",
        wide_runs + flat_runs,
        wide_runs,
        WIDE_RATIO,
        flat_runs
    );
}

/// **The runs on one line, as `(token, right edge)`** — four or more consecutive alphabetic tokens of six letters
/// or fewer, which is the shape the text layer prints tracking as (`C O N S E R V AT I O N`, `ULTR ASON ICS`,
/// `PHYS ICAL REAL ITY`).
fn runs_in(line: &Line) -> Vec<Vec<(String, f64)>> {
    const MAX_TOKEN_LETTERS: usize = 6;
    const MIN_RUN_TOKENS: usize = 4;

    // The line's own tokens, each with the right edge of its last glyph.
    let tokens: Vec<(String, f64)> = {
        let mut groups: Vec<Vec<&Glyph>> = Vec::new();

        for glyph in &line.glyphs {
            if glyph.character.is_whitespace() {
                groups.push(Vec::new());
            } else if let Some(open) = groups.last_mut() {
                open.push(glyph);
            } else {
                groups.push(vec![glyph]);
            }
        }

        groups
            .into_iter()
            .filter(|group| !group.is_empty())
            .map(|group| {
                let token: String = group.iter().map(|glyph| glyph.character).collect();
                let edge = group.last().map_or(0.0, |glyph| glyph.x);
                (token, edge)
            })
            .collect()
    };

    let qualifying = |token: &(String, f64)| {
        token.0.chars().all(|c| c.is_alphabetic()) && token.0.len() <= MAX_TOKEN_LETTERS
    };

    let mut runs: Vec<Vec<(String, f64)>> = Vec::new();
    let mut open: Vec<(String, f64)> = Vec::new();

    for token in tokens.into_iter() {
        if qualifying(&token) {
            open.push(token);
            continue;
        }

        if open.len() >= MIN_RUN_TOKENS {
            runs.push(std::mem::take(&mut open));
        } else {
            open.clear();
        }
    }

    if open.len() >= MIN_RUN_TOKENS {
        runs.push(open);
    }

    runs
}

fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));

    let middle = sorted.len() / 2;
    Some(if sorted.len() % 2 == 1 { sorted[middle] } else { (sorted[middle - 1] + sorted[middle]) / 2.0 })
}


/// Group the page's characters into baselines, the way [`crate::engine::read::span_lines`] does, keeping each
/// glyph's own origin.
fn lines_of(text: &PdfPageText<'_>, page_height: f64) -> Vec<Line> {
    const BASELINE_TOLERANCE: f64 = 1.0;

    let mut lines: Vec<Line> = Vec::new();
    let mut open: Option<(f64, Vec<Glyph>)> = None;

    for character in text.chars().iter() {
        let Some(glyph) = character.unicode_string() else { continue };
        let (x, baseline) = character
            .origin()
            .map(|(left, baseline)| (left.value as f64, baseline.value as f64))
            .unwrap_or((0.0, 0.0));
        let y = page_height - baseline;

        let continues = open.as_ref().is_some_and(|(open_y, _)| (open_y - y).abs() <= BASELINE_TOLERANCE);

        if continues {
            if let Some((_, glyphs)) = open.as_mut() {
                glyphs.extend(glyph.chars().map(|taken| Glyph { character: taken, x }));
            }
            continue;
        }

        if let Some((_, glyphs)) = open.take() {
            if !glyphs.is_empty() {
                lines.push(Line { glyphs });
            }
        }

        open = Some((y, glyph.chars().map(|taken| Glyph { character: taken, x }).collect()));
    }

    if let Some((_, glyphs)) = open {
        if !glyphs.is_empty() {
            lines.push(Line { glyphs });
        }
    }

    lines
}

fn range_of(arguments: &[String]) -> std::ops::RangeInclusive<u32> {
    let position = arguments.iter().position(|argument| argument == "--pages");
    let Some(value) = position.and_then(|index| arguments.get(index + 1)) else {
        return 1..=u32::MAX;
    };

    let mut parts = value.split('-');
    let from: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(1);
    let to: u32 = parts.next().and_then(|part| part.trim().parse().ok()).unwrap_or(from);

    from..=to
}

const REFERENCE_BOOK: &str = "Science of Everyday Things - Volume 2 - Real-Life Physics.pdf";

fn book_of(arguments: &[String]) -> String {
    let position = arguments.iter().position(|argument| argument == "--book");

    position
        .and_then(|index| arguments.get(index + 1))
        .map(String::as_str)
        .unwrap_or(REFERENCE_BOOK)
        .to_string()
}

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}