//! The shape of a chunk's markdown, checked before it is published (task `00283`).
//!
//! `docs/Objectives.md` → *The finished book*: *"a very NEAT, polished, markdown version of every chunk"*
//! and *"each chunk is accurately and perfectly better and neatly crafted markdown document … and
//! EASY summarization in later pipeline stage."* The reader's stated fear is why the check exists:
//! *"LLM glitches because of BADLY FORMATTED content."*
//!
//! `crates/archive` already validates that an entry **carries** one chunk per map entry and that none
//! is empty (`crates/archive/src/validity.rs`). What it does not look at is what is **inside** one.
//! This module is that look, and it is one concern: a chunk in, findings out.
//!
//! ## Every finding is measured before it is written, and two of the five are absent
//!
//! `00283` names three PDF artefacts — page-number running heads, hyphenation breaks, ligature splits
//! — and the count over the whole published capture set (`/tmp/cruncher-00283/artefacts.py`, 4 166
//! chunks, 13 books) is:
//!
//! | Artefact | Chunks carrying it |
//! |---|---|
//! | running heads | **1 629** — 825 on one book, 378, 213, 206; none on the four Britannica volumes |
//! | hyphenation breaks | **241** — 98, 64, 54 on three David Icke books; none on any Britannica volume |
//! | replacement characters | **0** |
//! | ligature splits | **0** |
//!
//! So two of the named artefacts **appear nowhere**, and a check for them passes on every chunk of
//! this set. They are kept anyway, because the check runs per book and a future book may carry them —
//! and because a check that reports zero is a measurement, not a silence.
//!
//! ## A hyphenation break is reported, not repaired, and the sample says why
//!
//! The 241 breaks are not one kind. Sampled (`/tmp/cruncher-00283/sample.py`):
//!
//! ```text
//! co-\nordination          a line-break hyphenation — joining is right
//! ritually-\nsignificant   the same
//! Problem-\nreaction-solution   a compound the author wrote with hyphens, wrapped across a line
//! ```
//!
//! Joining the first two is correct English; joining the third would be too, but the general rule —
//! join every hyphen at a line break — turns a real hyphen into a misspelling. So the break is
//! **counted and named**, and the repair is left to whoever can tell the two apart, which needs the
//! page's own line geometry and not the chunk's text.
//!
//! ## A finding does not change the bytes
//!
//! `00278` measured the capture at **4 166 of 4 166** chunks byte-identical to the reference after the
//! generated-title marker went in. A repair here would move that number, and the parity jobs compare
//! byte for byte. So the findings travel beside the chunk — into `map.yaml`, whose entries already
//! carry derived flags — and the markdown stays what `crates/chunk/src/chunk.rs` wrote.
//!
//! ## Figure references are counted, and none of them resolve yet
//!
//! A chunk carries no image files today, so every `Figure 3` / `Plate II` reference in it points at
//! nothing. That is `00287` (*figures travel with the text*), not a defect of this check, and the
//! finding says so rather than reporting every reference as broken.

use regex::Regex;
use std::sync::OnceLock;

use crate::Chunk;
use crate::syntax;

/// The printed page number a PDF leaves on a page — a line holding nothing but digits. Measured:
/// **1 629** of 4 166 chunks, and the line under `--- PAGE BREAK ---` in every case sampled.
fn running_head() -> &'static Regex {
    static HEAD: OnceLock<Regex> = OnceLock::new();
    HEAD.get_or_init(|| Regex::new(r"(?m)^\s*\d{1,4}\s*$").expect("the pattern is valid"))
}

/// A word broken across a line by a hyphen. `00278` measured the same shape in the reference's own
/// text — `non-\njudicial` closed to `nonjudicial` on a fresh Pdfium run.
fn hyphenation() -> &'static Regex {
    static BREAK: OnceLock<Regex> = OnceLock::new();
    BREAK.get_or_init(|| Regex::new(r"(?i)[a-z]{2}-\n[a-z]{2}").expect("the pattern is valid"))
}

/// A figure, plate, table or chart the text refers to. The same markers `crates/extract`'s figure leg
/// selects pages on (`engine::figures`, task `00279`).
fn figure_reference() -> &'static Regex {
    static REFERENCE: OnceLock<Regex> = OnceLock::new();
    REFERENCE.get_or_init(|| {
        Regex::new(r"(?im)^\s*(?:figure|fig\.?|plate|table|chart|diagram|photo|exhibit)\s+[0-9IVX]+\b")
            .expect("the pattern is valid")
    })
}

/// How much text either side of a finding is shown, in characters.
const EXAMPLE_WINDOW: usize = 20;

/// The text around one match, with its line break shown as `\n` rather than rendered — so a report
/// prints `co-\nordination` and not a word split across two lines of the terminal.
fn around(text: &str, start: usize, end: usize, window: usize) -> String {
    // `take_while` over a *reversed* `char_indices` stops at the first element, because the last
    // index in the string is already past `start` — measured, and it returned nothing at all. Taking
    // the tail of the prefix is the same window without the trap.
    let before: String = text[..start].chars().rev().take(window).collect::<Vec<_>>().into_iter().rev().collect();
    let windowed: String = before + &text[start..end] + &text[end..].chars().take(window).collect::<String>();

    // Every line break in the window is escaped, not only the one matched — a report prints on one
    // line, and a window that reaches back over the source line would otherwise break the row.
    windowed.replace('\n', "\\n")
}

/// The ligatures a PDF's own encoding leaves behind. **Measured: none, on any of 4 166 chunks.**
const LIGATURES: [char; 10] = ['ﬀ', 'ﬁ', 'ﬂ', 'ﬃ', 'ﬄ', '﬒', 'ﬓ', 'ﬖ', 'ﬗ', 'כּ'];

/// What one chunk is wrong about, and how much of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Which check found it.
    pub kind: Kind,
    /// How many of them — a count, because a chunk can carry 825 running heads.
    pub count: usize,
    /// The first instance, in the chunk's own words, so the reader can see the shape.
    pub example: String,
}

/// The checks, and what each one means when it fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The first line is not a `# heading`, so the chunk is a text dump and not a document. On a book the
    /// scan could not name, this is the check that says **a name is owed** (task `00311`, remark 1).
    NoHeading,
    /// A line holding nothing but a page number — the PDF's own running head.
    RunningHead,
    /// A word broken across a line by a hyphen. Reported, not repaired: see the module docs.
    HyphenationBreak,
    /// The PDF's replacement characters, where the text layer's encoding failed.
    ReplacementChar,
    /// Ligature glyphs the PDF's encoding left in the text.
    Ligature,
    /// Nothing but the heading.
    EmptyBody,
    /// A figure reference with no image beside it. `00287` is what makes them resolve.
    UnresolvedFigure,
}

impl Kind {
    /// The name a report prints.
    pub fn name(&self) -> &'static str {
        match self {
            Kind::NoHeading => "no_heading",
            Kind::RunningHead => "running_head",
            Kind::HyphenationBreak => "hyphenation_break",
            Kind::ReplacementChar => "replacement_char",
            Kind::Ligature => "ligature",
            Kind::EmptyBody => "empty_body",
            Kind::UnresolvedFigure => "unresolved_figure",
        }
    }
}

/// Every way this chunk's markdown is out of shape, empty when it is not.
///
/// The whole check is this one function over one argument, which is what makes it a gate: a caller
/// with a [`Chunk`] in hand can ask the question and get every answer, with no configuration and no
/// ordering to learn.
pub fn findings(chunk: &Chunk) -> Vec<Finding> {
    let lines: Vec<&str> = chunk.content.lines().collect();
    let mut found: Vec<Finding> = Vec::new();

    if lines.first().is_none_or(|line| !syntax::is_level(line, 1)) {
        found.push(Finding {
            kind: Kind::NoHeading,
            count: 1,
            example: lines.first().map(|line| (*line).to_string()).unwrap_or_default(),
        });
    }

    // **No source line is checked for, and there is none to check against** (task `00311`, remark 4). The
    // chunk carries `start_page`/`end_page` and `map.yaml` carries the same two numbers once per entry, so
    // there is no second copy that can disagree with the first — which is what `PageRangeMismatch` was for,
    // and what `NoSourceLine` reported missing.
    if let Some(head) = lines.iter().find(|line| running_head().is_match(line)) {
        found.push(Finding {
            kind: Kind::RunningHead,
            count: lines.iter().filter(|line| running_head().is_match(line)).count(),
            example: (*head).trim().to_string(),
        });
    }

    // The detection pattern matches two characters either side of the break, which is what was
    // counted over the capture set. The **example** is widened, because `co-\nor` shows a fragment and
    // not the shape — `co-ordination` is what a reader needs to see to tell the two cases apart.
    let breaks = hyphenation().find_iter(&chunk.content).count();
    if breaks > 0 {
        found.push(Finding {
            kind: Kind::HyphenationBreak,
            count: breaks,
            example: hyphenation().find(&chunk.content)
                .map(|matched| around(&chunk.content, matched.start(), matched.end(), EXAMPLE_WINDOW))
                .unwrap_or_default(),
        });
    }

    let replaced = chunk.content.matches('\u{fffd}').count();
    if replaced > 0 {
        found.push(Finding { kind: Kind::ReplacementChar, count: replaced, example: "\u{fffd}".to_string() });
    }

    let ligatures = LIGATURES.iter().map(|glyph| chunk.content.matches(*glyph).count()).sum::<usize>();
    if ligatures > 0 {
        found.push(Finding { kind: Kind::Ligature, count: ligatures, example: "ﬁ".to_string() });
    }

    // The body is what is left once the header is set aside — the heading and the part line, which are the
    // two lines a chunk opens with (`# title`, then `*General Concepts · Conservation Laws*`).
    let body: String = lines
        .iter()
        .skip_while(|line| syntax::is_heading(line) || syntax::is_emphasis(line))
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    if body.trim().is_empty() {
        found.push(Finding { kind: Kind::EmptyBody, count: 1, example: String::new() });
    }

    let references = figure_reference().find_iter(&chunk.content).count();
    if references > 0 {
        found.push(Finding {
            kind: Kind::UnresolvedFigure,
            count: references,
            example: figure_reference()
                .find(&chunk.content)
                .map(|matched| matched.as_str().trim().to_string())
                .unwrap_or_default(),
        });
    }

    found
}

/// Whether a chunk is in shape — the gate's own question, and the one a caller asks when it only
/// needs a yes or a no.
pub fn clean(chunk: &Chunk) -> bool {
    findings(chunk).is_empty()
}

/// The kinds that decide whether a chunk is **a document**, as against the kinds that say how much of
/// the PDF is still inside it.
///
/// The split is measured, not argued (`/tmp/cruncher-00283/artefacts.py`, 4 166 chunks, 13 books): the
/// structural kinds fired **zero times**, while the artefact kinds fired 1 629 and 241 times. So a gate on
/// the structural half rejects nothing on a book the pipeline named and would reject a text dump; a gate on
/// the artefact half would reject most books, because running heads are on the pages the PDF printed them on.
///
/// **Two of the four are gone** (task `00311`, remark 4): `NoSourceLine` and `PageRangeMismatch` read the
/// `*Source: …*` line, and that line is now metadata rather than a chunk line — so what is left is whether a
/// chunk **is** a document: it has a heading, and it has text under it.
pub const STRUCTURAL: &[Kind] = &[Kind::NoHeading, Kind::EmptyBody];

/// The gate: a chunk that is not a document does not publish, and the failure says which check fired.
///
/// `00283` step 3 asked what a failure does — repaired, marked, or reported — and the measurement answers
/// it by kind. **Structural: stop.** The bytes are never rewritten, because `00278` measured the capture
/// at **4 166 of 4 166** chunks byte-identical to the reference and a repair would move that figure; and
/// **artefacts: reported**, because a hyphen at a line break is sometimes the author's own hyphen and
/// the two cannot be told apart from the chunk's text alone.
pub fn gate(chunk: &Chunk) -> Result<(), Vec<Finding>> {
    let failures: Vec<Finding> = findings(chunk)
        .into_iter()
        .filter(|finding| STRUCTURAL.contains(&finding.kind))
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

/// The findings of a whole book, as `(chunk name, findings)` — what `00283` step 2 reports per book.
pub fn book(chunks: &[Chunk]) -> Vec<(String, Vec<Finding>)> {
    chunks
        .iter()
        .map(|chunk| (chunk.name.clone(), findings(chunk)))
        .collect()
}

/// The chunks a gate would stop on, as `(chunk name, the checks that fired by name)`.
///
/// One call for a caller that has a book of chunks and wants to know whether any of them publish, with
/// no ordering to learn and no `Result` per chunk to fold.
pub fn stopped(chunks: &[Chunk]) -> Vec<(String, Vec<String>)> {
    chunks
        .iter()
        .filter_map(|chunk| {
            gate(chunk)
                .err()
                .map(|failures| (
                    chunk.name.clone(),
                    failures.iter().map(|finding| finding.kind.name().to_string()).collect(),
                ))
        })
        .collect()
}

/// The counts per kind over a whole book, as `(kind, chunks carrying it, instances)`.
///
/// Two numbers rather than one because they answer different questions: **chunks carrying it** is how
/// wide the problem is, and **instances** is how much text is affected. 825 running heads in 33
/// chunks is a per-page artefact; 825 in one chunk is a bad page.
pub fn counts(chunks: &[Chunk]) -> Vec<(Kind, usize, usize)> {
    let mut per_kind: Vec<(Kind, usize, usize)> = Vec::new();
    for chunk in chunks {
        for finding in findings(chunk) {
            match per_kind.iter_mut().find(|(kind, _, _)| *kind == finding.kind) {
                Some(entry) => {
                    entry.1 += 1;
                    entry.2 += finding.count;
                }
                None => per_kind.push((finding.kind, 1, finding.count)),
            }
        }
    }
    per_kind
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(content: &str, start: Option<u32>, end: Option<u32>) -> Chunk {
        Chunk {
            name: "chunk_001_A.md".to_string(),
            title: "A".to_string(),
            content: content.to_string(),
            start_page: start,
            end_page: end,
            level: 1,
                printed_start: None,
        }
    }

    /// The shape `crates/chunk/src/chunk.rs` writes: heading, source line, body.
    const GOOD: &str = "# A Chapter\n\nThe body of the chapter.\n";

    #[test]
    fn a_chunk_the_pipeline_wrote_passes_every_check() {
        assert!(clean(&chunk(GOOD, Some(1), Some(2))), "{:?}", findings(&chunk(GOOD, Some(1), Some(2))));
    }

    #[test]
    fn a_text_dump_is_caught_by_the_heading_check() {
        // The reader's fear, stated as a shape: no heading, so nothing tells a model what it is reading.
        let dump = chunk("Just some text, with nothing to name it.\n", Some(1), Some(2));
        assert!(findings(&dump).iter().any(|finding| finding.kind == Kind::NoHeading));
    }

    /// The measured shape of a running head: the printed page number under a page break.
    #[test]
    fn a_printed_page_number_is_counted_and_shown() {
        let headed = chunk(
            "# A Chapter\n\n*Source: book.pdf, pages 1-3*\n\n--- PAGE BREAK ---\n2\nThe body.\n",
            Some(1), Some(3),
        );
        let finding = findings(&headed)
            .into_iter()
            .find(|found| found.kind == Kind::RunningHead)
            .expect("the running head is found");
        assert_eq!(finding.count, 1);
        assert_eq!(finding.example, "2");
    }

    #[test]
    fn a_hyphenation_break_is_reported_with_its_shape() {
        // `co-\nordination`, measured. Reported rather than repaired — the module docs say why.
        let broken = chunk(
            "# A Chapter\n\n*Source: book.pdf, pages 1-1*\n\nin co-\nordination with the others.\n",
            Some(1), Some(1),
        );
        let finding = findings(&broken)
            .into_iter()
            .find(|found| found.kind == Kind::HyphenationBreak)
            .expect("the break is found");
        assert_eq!(finding.count, 1);
        // The window runs back over the source line as well, because the window is a fixed number of
        // characters and the line break is what is being shown — asserted in full rather than trimmed
        // to look tidy, so the window's reach is visible in the test.
        assert_eq!(
            finding.example,
            "pdf, pages 1-1*\\n\\nin co-\\nordination with the ot",
            "the line break is shown, not hidden"
        );
    }

    #[test]
    fn a_real_hyphen_inside_a_line_is_not_a_break() {
        // `Problem-reaction-solution` is a compound the author wrote with hyphens. Counting it would
        // report an intact word as damage.
        let compound = chunk(
            "# A Chapter\n\n*Source: book.pdf, pages 1-1*\n\nProblem-reaction-solution - and it is the same.\n",
            Some(1), Some(1),
        );
        assert!(!findings(&compound).iter().any(|found| found.kind == Kind::HyphenationBreak));
    }

    #[test]
    fn a_ligature_is_caught_even_though_none_appears_in_the_capture() {
        // Measured at **zero** over 4 166 chunks, so the check would pass on this set either way —
        // and the test is here to keep it working when a book does carry one.
        let ligatured = chunk(
            "# A Chapter\n\n*Source: book.pdf, pages 1-1*\n\nThe ﬀect of the oﬀence.\n",
            Some(1), Some(1),
        );
        let finding = findings(&ligatured)
            .into_iter()
            .find(|found| found.kind == Kind::Ligature)
            .expect("the ligature is found");
        assert_eq!(finding.count, 2);
    }

    #[test]
    fn a_chunk_of_only_its_own_heading_is_empty() {
        let empty = chunk("# A Chapter\n\n", Some(1), Some(1));
        assert!(findings(&empty).iter().any(|found| found.kind == Kind::EmptyBody));
    }

    #[test]
    fn a_figure_reference_is_counted_and_named_as_unresolved() {
        // No chunk carries an image today, so every reference points at nothing. `00287` resolves them.
        let referenced = chunk(
            "# A Chapter\n\nFigure 3 shows the ventricles.\n",
            Some(1), Some(1),
        );
        let finding = findings(&referenced)
            .into_iter()
            .find(|found| found.kind == Kind::UnresolvedFigure)
            .expect("the reference is counted");
        assert_eq!(finding.count, 1);
        assert_eq!(finding.example, "Figure 3");
    }

    #[test]
    fn the_counts_separate_how_wide_a_problem_is_from_how_much_it_touches() {
        // 825 running heads across 33 chunks is a per-page artefact; the same 825 in one chunk is a
        // bad page. The two numbers say which, and one of them cannot.
        let chapters: Vec<Chunk> = (1..=3)
            .map(|index| chunk(
                &format!("# Chapter {index}\n\n{index}\nThe body.\n"),
                Some(index), Some(index),
            ))
            .collect();

        let counted = counts(&chapters);
        let heads = counted.iter().find(|(kind, _, _)| *kind == Kind::RunningHead).expect("counted");
        assert_eq!(heads.1, 3, "three chunks carry it");
        assert_eq!(heads.2, 3, "one instance each");
    }

    /// The gate and the report are different halves, and the measurement says which is which.
    #[test]
    fn the_gate_stops_on_a_text_dump_and_passes_on_an_artefact() {
        let dump = chunk("Just some text, with no heading and no source line.\n", None, None);
        let stopped = gate(&dump);
        assert!(stopped.is_err(), "a text dump does not publish");
        assert_eq!(stopped.expect_err("a text dump does not publish").len(), 1, "no heading");

        // A chunk carrying a running head is still a document, so the gate passes and the report counts.
        let headed = chunk("# A Chapter\n\n2\nThe body.\n", Some(1), Some(1));
        assert!(gate(&headed).is_ok(), "an artefact is not a reason to stop");
        assert!(findings(&headed).iter().any(|found| found.kind == Kind::RunningHead), "and it is counted");
    }

    #[test]
    fn a_book_reports_only_the_chunks_that_would_not_publish() {
        let book = vec![
            chunk("# A Chapter\n\nThe body.\n", Some(1), Some(1)),
            chunk("A text dump, with nothing to name it.\n", None, None),
        ];

        let stopped = stopped(&book);
        assert_eq!(stopped.len(), 1, "the well-formed chunk is not reported");
        assert_eq!(stopped[0].0, "chunk_001_A.md");
        assert_eq!(stopped[0].1, vec!["no_heading"], "the checks are named");
    }

    #[test]
    fn every_structural_kind_is_one_the_gate_reads() {
        for kind in STRUCTURAL {
            assert!(matches!(kind, Kind::NoHeading | Kind::EmptyBody), "{kind:?}");
        }
        // The artefact kinds are deliberately outside it — a gate that read them would reject most books.
        for kind in [Kind::RunningHead, Kind::HyphenationBreak, Kind::UnresolvedFigure, Kind::Ligature] {
            assert!(!STRUCTURAL.contains(&kind), "{kind:?} is not structural");
        }
    }

    #[test]
    fn every_kind_names_itself_for_a_report() {
        for kind in [
            Kind::NoHeading, Kind::RunningHead,
            Kind::HyphenationBreak, Kind::ReplacementChar, Kind::Ligature, Kind::EmptyBody,
            Kind::UnresolvedFigure,
        ] {
            assert!(!kind.name().is_empty(), "{kind:?}");
            assert!(kind.name().chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{}", kind.name());
        }
    }
}