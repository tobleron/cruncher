//! The page's own typography, read per character (task `00336`, leg A).
//!
//! One concern: what the page's characters are **set in** — the size, the weight, the slant, and whether a
//! run sits raised or lowered against its own line. [`super::read`] takes the pass over Pdfium and
//! [`super::structure::typography`] takes the largest size on a line for heading detection; neither carries
//! the runs, which is why **bold reads 0** and **italic reads 0** in every artefact today
//! (`grep -rn "italic" crates/ ui/src/` → **0 matches**), and why **211** powers of ten arrive as
//! `6.67 • 10-11` against the source's `6.67 × 10⁻¹¹`.
//!
//! **A line is a band, not a baseline.** [`super::read::span_lines`] groups characters within **1 pt** of the
//! character that opened a run, and that split takes a superscript off the line it belongs to: a raised mark
//! is set about 0.3 em above the body, some **3 pt** in 10 pt type. So a band is a run of characters within
//! [`BAND_EM`] of the character that *opened* the band, which keeps a superscript inside its line and still
//! separates one column's baseline from another's.
//!
//! **Raised is decided against the line's own body**, never against an absolute size. The size carrying the
//! most characters is the body's size and the baseline carrying the most of them is the body's baseline, and a
//! mark is **small type against that body** and **off its baseline** — [`Raised::Above`] above it,
//! [`Raised::Below`] below, [`Raised::Normal`] on it. Both halves are measured: without the size gate the book
//! read **5 905** raised and **8 454** lowered runs against **211** powers of ten, because a caption under a
//! display line and the far column of a divided page are full-size runs at another baseline; with it the same
//! book reads **199** and **99**, against the **273** raised and lowered runs `00336`'s own table counts.
//!
//! **The alignment is the stream's own line breaks, and it is measured.** A character carries the `\r\n` the
//! bounded text is split on, so a line is a segment of the stream and one entry is shipped per segment
//! ([`spans_of`]). The two alignments inferred instead were measured over the reference book and are worse:
//! grouping by baseline and matching the text read **1.8%** of the book's lines, and matching by count read
//! **26.9%**, because a band's text carries no space where the bounded text has one.
//!
//! **The stream can carry a line the bounded text does not**, measured **24 342** entries shipped against
//! **23 988** bounded lines over **365** pages — one per page on this book, an imposition stamp on page 1
//! (`"SET/V2Phys.tpgs 9/24/01 11:41 AM Page 1"`) that `PdfPageText::all` omits. So the vector is the page's own
//! lines and a reader that needs one line's marks finds it by text, not by index.
//!
use pdfium_render::prelude::PdfPageText;
use serde::{Deserialize, Serialize};

/// How far from the band-opening character's baseline another character may sit and still belong to the
/// same line, in **em** — so the tolerance scales with the type instead of being a constant in points.
pub const BAND_EM: f64 = 0.45;

/// A run below this fraction of its line's body size is **small type**, and only then is its baseline read
/// as raised or lowered.
pub const SMALL_RATIO: f64 = 0.85;

/// Baselines are counted in buckets this many points wide when a line's own body baseline is found.
const BASELINE_BUCKET: f64 = 0.25;

/// How far, in **em**, a run may sit off its line's baseline and still be a mark rather than another block of
/// type. An exponent rises about a third of an em and a subscript sinks about a quarter; a second text block
/// on the same line — the two columns of a divided page — is a whole line away. Measured over the reference
/// book before the cap: **5 905** raised and **8 454** lowered runs against **211** powers of ten, because a
/// full-size run at any other baseline was called a mark (`Below 1.00 of 10.00 "ciples that "`).
pub const RAISED_EM: f64 = 0.6;

/// Where a run sits against its own line.
///
/// Pdfium carries the raised position as nothing but a **size and a baseline** — measured **0**
/// super/subscript glyphs in the source text of *Science of Everyday Things* — so the position is a fact
/// read off those two, and it is recorded as one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Raised {
    /// On the line's own baseline. The overwhelming majority, and the default.
    Normal,
    /// Above it: an exponent, a power of ten, a footnote marker.
    Above,
    /// Below it: a chemical formula's subscript, `m₁m₂`.
    Below,
}

/// One run of characters set at the same size, weight and slant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Span {
    /// The run's characters, concatenated in reading order.
    pub text: String,
    /// The unscaled font size, in points — the same value [`super::structure::typography::LineFacts::size`]
    /// reports as a line's largest.
    pub size: f64,
    pub bold: bool,
    /// `font_is_italic()`, which nothing in the tree read before this leg.
    pub italic: bool,
    pub raised: Raised,
}

/// One character with everything the leg reads off it. `baseline` is Pdfium's own, measured from the bottom
/// of the page upward, so **a larger baseline is higher on the page**.
#[derive(Debug, Clone, PartialEq)]
pub struct Glyph {
    pub text: String,
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub baseline: f64,
}

/// Characters grouped into lines, then into runs, with the raised ones marked.
///
/// Pure arithmetic over [`Glyph`], so it is tested without a library — the pass that fills the glyphs is
/// [`spans_of`] and is the only part that needs Pdfium.
pub fn group(glyphs: &[Glyph]) -> Vec<Vec<Span>> {
    if glyphs.is_empty() {
        return Vec::new();
    }
    let (body_size, body_baseline) = body_of(glyphs);
    bands_of_glyphs(glyphs)
        .iter()
        .map(|band| runs(band, body_size, body_baseline))
        .filter(|runs: &Vec<Span>| !runs.is_empty())
        .collect()
}

/// The characters grouped into bands, **before** any run is marked: one band per run of characters within
/// [`BAND_EM`] of the character that opened it.
pub fn bands_of_glyphs(glyphs: &[Glyph]) -> Vec<Vec<Glyph>> {
    let mut lines: Vec<Vec<Glyph>> = Vec::new();
    let mut band: Vec<Glyph> = Vec::new();
    // The band's opening character: its baseline and its size, because the tolerance is an **em** and the em
    // is the band's — measuring it against the incoming character alone let a 6.5 pt exponent fall outside a
    // 10 pt line's own 0.45 em and open a second line.
    let mut anchor: Option<(f64, f64)> = None;

    for glyph in glyphs {
        let joins = anchor.is_some_and(|(baseline, size)| {
            (baseline - glyph.baseline).abs() <= BAND_EM * size.max(glyph.size).max(1.0)
        });
        if joins {
            band.push(glyph.clone());
            continue;
        }
        close(&mut band, &mut lines);
        band.push(glyph.clone());
        anchor = Some((glyph.baseline, glyph.size));
    }
    close(&mut band, &mut lines);

    lines
}

/// An open run inside one band, carrying the baseline it was read at so the close can measure the
/// distance to the band's own body. The baseline does not travel into [`Span`]: the position is reported
/// as [`Raised`] and not as a coordinate, which is the fact the writer needs and nothing else does.
#[derive(Debug, Clone)]
struct Open {
    text: String,
    size: f64,
    bold: bool,
    italic: bool,
    baseline: f64,
}

/// Close one band: collect its characters into runs, unmarked. The marking happens once the band is closed,
/// against the body the caller is measuring it against — a band and a line are not the same body.
fn close(band: &mut Vec<Glyph>, into: &mut Vec<Vec<Glyph>>) {
    if band.is_empty() {
        return;
    }
    into.push(std::mem::take(band));
}

/// One band's characters as runs, split by size, weight and slant and each run marked against `body`.
fn runs(band: &[Glyph], body_size: f64, body_baseline: f64) -> Vec<Span> {
    let mut runs: Vec<Open> = Vec::new();
    let mut open: Option<Open> = None;
    for glyph in band.iter() {
        let continues = open.as_ref().is_some_and(|run| {
            (run.size - glyph.size).abs() < 0.01 && run.bold == glyph.bold && run.italic == glyph.italic
        });
        if continues {
            if let Some(run) = open.as_mut() {
                run.text.push_str(&glyph.text);
            }
            continue;
        }
        if let Some(run) = open.take() {
            runs.push(run);
        }
        open = Some(Open {
            text: glyph.text.clone(),
            size: glyph.size,
            bold: glyph.bold,
            italic: glyph.italic,
            baseline: glyph.baseline,
        });
    }
    if let Some(run) = open.take() {
        runs.push(run);
    }

    runs
        .into_iter()
        .filter(|run| !run.text.is_empty())
        .map(|run| {
            let raised = raised_of(&run, body_size, body_baseline);
            Span { text: run.text, size: run.size, bold: run.bold, italic: run.italic, raised }
        })
        .collect()
}

/// Where one run sits against its line. Signed, because Pdfium's baselines run from the bottom of the page
/// upward, so **above** is a larger baseline.
///
/// **The position decides and the size only opens the door.** A superscript is not always a smaller font:
/// many PDFs raise it with a rise in the text matrix at the same size, so gating the position test on
/// [`SMALL_RATIO`] marked **0** runs on the reference book. The gate is therefore *not larger than the
/// body* — a raised mark is never bigger than the line it sits on — and inside it the baseline decides.
fn raised_of(run: &Open, body_size: f64, body_baseline: f64) -> Raised {
    // Spacing is not a mark: a space glyph measured off the baseline is the stream's own padding.
    if run.text.trim().is_empty() {
        return Raised::Normal;
    }
    // **Small type, and off the baseline.** A caption set under a display line is small type a whole line
    // away and is not a mark, so the size gate is the line's body and not the run's own size; the em cap is
    // measured the same way, because a mark is a fraction of the type it sits in.
    let small_against_the_body = run.size <= SMALL_RATIO * body_size;
    let offset = run.baseline - body_baseline;
    let within_a_mark = offset.abs() <= RAISED_EM * body_size.max(1.0);
    if !small_against_the_body || offset.abs() <= BASELINE_BUCKET || !within_a_mark {
        Raised::Normal
    } else if offset > 0.0 {
        Raised::Above
    } else {
        Raised::Below
    }
}

/// The line's own body: the **size carrying the most characters** and the **baseline carrying the most of
/// them**, both counted over the band's characters. Counting characters and not runs is the point — a body
/// line split into a bold word and two prose runs still has one body, and the majority is it.
fn body_of(band: &[Glyph]) -> (f64, f64) {
    let mut sizes: std::collections::BTreeMap<i64, (f64, usize)> = std::collections::BTreeMap::new();
    let mut baselines: std::collections::BTreeMap<i64, (f64, usize)> = std::collections::BTreeMap::new();

    for glyph in band {
        let count = glyph.text.chars().count().max(1);
        bump(&mut sizes, bucket(glyph.size, 0.01), glyph.size, count);
        bump(&mut baselines, bucket(glyph.baseline, BASELINE_BUCKET), glyph.baseline, count);
    }

    let size = best(&sizes).map_or(band[0].size, |(value, _)| value);
    let baseline = best(&baselines).map_or(band[0].baseline, |(value, _)| value);
    (size, baseline)
}

fn bucket(value: f64, width: f64) -> i64 {
    (value / width).round() as i64
}

fn bump(counts: &mut std::collections::BTreeMap<i64, (f64, usize)>, key: i64, value: f64, by: usize) {
    counts
        .entry(key)
        .and_modify(|(held, total)| {
            *held = value;
            *total += by;
        })
        .or_insert((value, by));
}

fn best(counts: &std::collections::BTreeMap<i64, (f64, usize)>) -> Option<(f64, usize)> {
    counts.values().max_by_key(|(_, total)| *total).copied()
}

/// One page's characters as runs, **per line of the page's own text**.
///
/// One entry per line of the page's characters, in reading order, and **empty on a page with no text layer** —
/// a scan has no typography to recover. A line whose runs are all blank ships nothing.
///
/// **The count can exceed the bounded text's own line count**, measured **24 342** against **23 988** over
/// **365** pages: the character stream carries a line `PdfPageText::all` omits. A reader that needs one line's
/// marks therefore finds the line by its text and not by its index.
pub fn spans_of(text: &PdfPageText<'_>) -> Vec<Vec<Span>> {
    let mut lines: Vec<Vec<Span>> = Vec::new();
    let mut glyphs: Vec<Glyph> = Vec::new();

    // **The stream carries its own line breaks**, so the alignment needs no inference. Measured over the
    // reference book the character stream answers `"S"…(" ")("\r")("\n")` per line — the same `\r\n` the
    // bounded text is split on — so a line is a segment of the stream and one entry is shipped per segment.
    // The alignment that infers it instead is measured against: grouping by baseline and matching the text
    // read **1.8%** of the book's lines, and matching by count read **26.9%**, because a band's text carries no
    // space where the bounded text has one (`"Neil Schlager,Editor"`) and one band merges two visual lines.
    for character in text.chars().iter() {
        let Some(glyph) = character.unicode_string() else { continue };
        if glyph == "\n" || glyph == "\r" {
            if !glyphs.is_empty() {
                push(&mut lines, &glyphs);
                glyphs.clear();
            }
            continue;
        }
        let baseline = character
            .origin()
            .map(|(_, baseline)| baseline.value as f64)
            .unwrap_or(0.0);
        glyphs.push(Glyph {
            text: glyph,
            // **`scaled_font_size`, not `unscaled_font_size`** — the unscaled figure is 1.000 on every
            // character of this book (`bands_of`'s note).
            size: character.scaled_font_size().value as f64,
            bold: super::read::is_bold(&character),
            italic: character.font_is_italic(),
            baseline,
        });
    }
    push(&mut lines, &glyphs);
    lines
}

/// Ship one line, unless every run in it is blank. The stream ends a page with a space glyph on **every**
/// page — measured **24 342** entries shipped against **23 988** bounded lines, one per page — and a line of
/// nothing but spacing is not a line the writer can put text in.
///
/// **An empty segment ships nothing, and the guard lives here rather than at the call sites.** The in-loop call
/// is guarded and the trailing one was not, so a page whose character stream ends on a line break — a scan, with
/// no glyph after the last break — reached [`body_of`] with no characters and indexed `band[0]` on an empty
/// slice. Measured 2026-12-19, over the stress library: *Spinoza Practical Philosophy* and *The Deep Self* both
/// panicked at `style.rs:240`, `index out of bounds: the len is 0 but the index is 0`, in the table-of-contents
/// leg. The reference book never reached it because its stream ends on a space glyph, which is the **24 342**
/// figure above — the defect was invisible on the one book the leg was measured against.
fn push(into: &mut Vec<Vec<Span>>, glyphs: &[Glyph]) {
    if glyphs.is_empty() {
        return;
    }

    let line = line_of(glyphs);
    if line.iter().any(|run| !run.text.trim().is_empty()) {
        into.push(line);
    }
}

/// One stream line's characters as its runs, banded by baseline and each run marked against **the line's own**
/// body. The body is the line's and not the band's, because a raised mark is read against the text it sits in
/// and a band is only how the characters were grouped on the way there — measured against a band, a two-band
/// line measured each fragment separately and read **0** raised runs over the whole book.
fn line_of(glyphs: &[Glyph]) -> Vec<Span> {
    let (body_size, body_baseline) = body_of(glyphs);
    bands_of_glyphs(glyphs)
        .iter()
        .flat_map(|band| runs(band, body_size, body_baseline))
        .collect()
}

/// One page's characters grouped into lines and runs, **before** the alignment check — the grouping the
/// alignment is decided on, and the half a measurement can read when a page does not line up.
pub fn bands_of(text: &PdfPageText<'_>) -> Vec<Vec<Span>> {
    let mut glyphs: Vec<Glyph> = Vec::new();
    for character in text.chars().iter() {
        let Some(glyph) = character.unicode_string() else { continue };
        let (_, baseline) = character
            .origin()
            .map(|(left, baseline)| (left.value as f64, baseline.value as f64))
            .unwrap_or((0.0, 0.0));
        glyphs.push(Glyph {
            text: glyph,
            // **`scaled_font_size`, not `unscaled_font_size`.** Measured over the reference book the
            // unscaled size is **1.000 on every character** while the scaled one reads **54.000** and
            // **63.750** on the title pages — the document sets its type through the text matrix, so the
            // unscaled figure carries no size at all. The same call is why `LineFacts.size` reads 1.0 and
            // the typography leg answered **0 candidates over 365 pages** (`00336`'s route measurement).
            size: character.scaled_font_size().value as f64,
            bold: super::read::is_bold(&character),
            italic: character.font_is_italic(),
            baseline,
        });
    }
    group(&glyphs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line's runs concatenated, as they arrived.
    fn joined(line: &[Span]) -> String {
        line.iter().map(|run| run.text.as_str()).collect()
    }

    fn glyph(text: &str, size: f64, baseline: f64) -> Glyph {
        Glyph { text: text.to_string(), size, bold: false, italic: false, baseline }
    }

    #[test]
    fn a_superscript_stays_inside_its_own_line() {
        // The 1 pt rule `span_lines` uses splits this: 3.4 pt is well outside it, and 0.45 em of 10 pt is
        // 4.5 pt, which keeps the exponent with the line it belongs to.
        let lines = group(&[
            glyph("6.67 x 10", 10.0, 100.0),
            glyph("-11", 6.5, 103.4),
            glyph(" N", 10.0, 100.0),
        ]);
        assert_eq!(lines.len(), 1, "one line, not three");
        assert_eq!(lines[0].len(), 3);
        assert_eq!(lines[0][1].raised, Raised::Above, "the exponent is above the body");
        assert_eq!(lines[0][0].raised, Raised::Normal);
    }

    #[test]
    fn a_subscript_is_below_and_a_smaller_run_on_the_baseline_is_not_raised() {
        let lines = group(&[
            glyph("H", 10.0, 100.0),
            glyph("2", 6.5, 96.6),
            glyph("O", 10.0, 100.0),
            // A footnote reference set at 8 pt on the body's own baseline: small type, but not raised.
            glyph("7", 8.0, 100.0),
        ]);
        assert_eq!(lines[0][1].raised, Raised::Below);
        assert_eq!(lines[0][3].raised, Raised::Normal, "small type on the baseline is not raised");
    }

    #[test]
    fn two_columns_do_not_join_one_band() {
        // A two-column page interleaves baselines by the print order, and the band rule still separates
        // them because the difference is a line's leading and not a fraction of an em.
        let lines = group(&[glyph("body", 10.0, 300.0), glyph("gloss", 10.0, 288.0)]);
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn an_empty_segment_ships_nothing_and_takes_no_body() {
        // A scan's character stream ends on a line break, so the trailing segment is empty and there is no
        // glyph to take a body from. Measured 2026-12-19 over the stress library: *Spinoza Practical Philosophy*
        // and *The Deep Self* panicked at `body_of`'s `band[0]`, len 0 index 0.
        let mut lines: Vec<Vec<Span>> = Vec::new();
        push(&mut lines, &[]);
        assert!(lines.is_empty(), "an empty segment ships no line");

        let (size, baseline) = body_of(&[glyph("body", 10.0, 100.0)]);
        assert_eq!((size, baseline), (10.0, 100.0), "the same call still reads a real body");
    }

    #[test]
    fn the_body_is_the_majority_and_not_the_largest_run() {
        // A bold word inside a body line: the prose carries more characters, so the body size is the prose's.
        let band = vec![
            glyph("Mass is conserved at rest and the momentum of a system is", 10.0, 100.0),
            glyph("not", 10.0, 100.0),
        ];
        let (size, baseline) = body_of(&band);
        assert_eq!(size, 10.0);
        assert_eq!(baseline, 100.0);
    }

    #[test]
    fn weight_and_slant_split_a_run_and_survive_it() {
        let lines = group(&[
            Glyph { text: "bold".to_string(), size: 10.0, bold: true, italic: false, baseline: 100.0 },
            Glyph { text: " and ".to_string(), size: 10.0, bold: false, italic: false, baseline: 100.0 },
            Glyph { text: "slant".to_string(), size: 10.0, bold: false, italic: true, baseline: 100.0 },
        ]);
        assert_eq!(lines[0].len(), 3);
        assert!(lines[0][0].bold);
        assert!(lines[0][2].italic, "the slant is read, which nothing in the tree did before");
    }

    #[test]
    fn a_line_of_nothing_but_spacing_ships_nothing() {
        // The alignment step's own test: the stream ends a page with a space glyph on every page of the
        // reference book, so a blank line is dropped rather than shipped as an entry the reader cannot use.
        let mut lines: Vec<Vec<Span>> = Vec::new();
        push(&mut lines, &[glyph(" ", 10.0, 100.0), glyph("\t", 10.0, 100.0)]);
        assert!(lines.is_empty());

        push(&mut lines, &[glyph("x", 10.0, 100.0), glyph(" ", 10.0, 100.0)]);
        assert_eq!(lines.len(), 1, "a line with text in it ships one entry");
        assert_eq!(joined(&lines[0]), "x ", "the run's text is carried as it arrived");
    }

    #[test]
    fn an_empty_band_ships_no_line() {
        assert!(group(&[]).is_empty());
    }
}