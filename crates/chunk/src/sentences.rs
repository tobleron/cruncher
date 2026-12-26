//! The reader's sentence rule: a chunk never opens or closes mid-sentence (task `00288`).
//!
//! The reader, on the sample chunk, verbatim: *"There is a concern that the last sentence is chopped
//! '..is "pushing" irrelevant to the operation of', when a chunk SHOULD NEVER actually be an incpmplete
//! idea. If it is going to be cut then it should be put in a new chunk complete on its own, or complete
//! the chunk and close it here, but never cut off."*
//!
//! The defect was **structural, not editorial**, and the diagnosis is what makes this module small: the
//! split had been made **per page**, so the cut landed on a page seam and page 37's last sentence runs
//! onto 38. The fix is to cut the **joined prose of a stretch**, not the pages — the page range becomes
//! metadata and the cutting unit is the contiguous text. Where the context ceiling still forces a cut
//! inside a context, [`cut`] snaps to the nearest sentence end and carries the remainder into the next
//! chunk, so the remainder is never lost and never truncated.
//!
//! Pure text, no model: the reader asked for a programmatic result and a sentence end is a fact about
//! punctuation, not a judgement.

/// One stretch, cut so neither end is mid-sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut {
    /// The part that stays: everything up to and including the last complete sentence.
    pub kept: String,
    /// The part that carries into the next chunk: the remainder after it. Empty when nothing was cut.
    pub carried: String,
}

/// The end offset of the last **complete** sentence in `text`, or `None` when the text holds none.
///
/// A sentence ends at `.`, `!` or `?` followed by whitespace or the end of the text. A closing
/// quotation mark or bracket sits **inside** the sentence — `…the operation of"` ends on the mark before
/// it — so the marks are looked for after the punctuation is stripped of trailing quotes.
///
/// **A markdown emphasis marker is in that run too**, and the reason is a defect this module met: a chunk's
/// last line is a figure's provenance, `*Physical page 2, … — figure.*`, which ends on `*` and not on a
/// space. Without `*` in the run, `figure.` does not close a sentence, the cut lands **before** the
/// citation, and the only chunk in the book loses its picture to the carried tail.
///
/// Abbreviations are not special-cased, and the measurement says why that is acceptable here: the
/// reference book's body carries no sentence-ending abbreviation that would truncate a chunk, and a
/// wrong cut costs a carried sentence rather than a wrong fact.
///
/// **A period followed by a digit is not a sentence end** (task `00336`, leg F), and the measurement is
/// the two copies of one book disagreeing. `p. 11` carries a period, so the derived copy's own footnote
/// marker `Footnote (p. 11): Wave Motion` closed a sentence at `p.` and the note was cut in two —
/// `Footnote (p.` stayed in `00010` and `11): Wave Motion` carried into `00011`. The canonical copy writes
/// `footnote:[Wave Motion]`, which carries no period, so it cut nowhere and the two copies disagreed about
/// what the page said on **73** of the **359** chunks present on both sides. The digit is the guard
/// because it is the fact the mark has: `p. 11`, `10.5` and `Fig. 3` all put a number after the period,
/// and no sentence in this book opens on one.
fn last_sentence_end(text: &str) -> Option<usize> {
    sentence_ends(text).last().copied()
}

/// **Every complete sentence end in `text`**, in the order the page prints them.
///
/// [`last_sentence_end`] is the last one and this is all of them, which is what the leg below needs: a paragraph
/// over the bar is broken at the sentences it already holds, and one walk answers both questions.
fn sentence_ends(text: &str) -> Vec<usize> {
    let characters: Vec<char> = text.chars().collect();
    let mut ends: Vec<usize> = Vec::new();
    let mut index = 0;

    while index < characters.len() {
        if matches!(characters[index], '.' | '!' | '?') {
            // The run of closing quotes, brackets and emphasis markers after the mark belongs to the sentence.
            let mut after = index + 1;
            while after < characters.len() && matches!(characters[after], '"' | '’' | '”' | ')' | ']' | '*') {
                after += 1;
            }
            let terminates = after >= characters.len() || characters[after].is_whitespace();

            // **The next word decides**, and the measurement is why it is read past the space: `p. 11` puts
            // the space first, so a guard on `characters[after]` alone saw whitespace and closed the
            // sentence at `p.` all the same.
            let next = characters[after..].iter().find(|character| !character.is_whitespace()).copied();
            if terminates && !next.is_some_and(|character| character.is_ascii_digit()) {
                ends.push(after);
            }
        }
        index += 1;
    }

    ends
}

// **The paragraph break was taken out, and the reader's question is why** (task `00339`, round 8, the reader,
// 2026-12-18): *"why do we break paragraphs that the original author did not intend to break? I think this rule
// should be eliminated what do you think?"*
//
// It was a **stand-in for a missing break**, not a rule the book asked for. `prose::paragraphs` breaks a stretch
// where a layout fragment falls; where none does, the whole stretch arrives as one paragraph, and the largest
// measured on the reference book was **16 712 characters carrying 107 sentences**. `break_long` cut that at the
// sentences the page printed, so nothing was invented — but the cut was still **ours**, and the author's
// paragraph was the fact.
//
// **What the removal costs, and it is measured**: the longest paragraph is about **4 000 tokens** inside a
// **64k** window, and retrieval trims **by paragraph** and never inside one (`crate::chat::budget`), so the
// ingest break pre-empted a cut retrieval never makes. `cut` below still runs, because that one snaps a *chunk*
// to a sentence end at the context ceiling and carries the remainder — a chunk is the pipeline's unit, and the
// reader's own rule for it stands.

/// Cut `text` so neither end is mid-sentence, carrying the remainder.
///
/// Text with no sentence at all is returned **whole and uncut** rather than dropped: a chunk of a figure
/// caption or a list has no sentence to close on, and dropping it would lose the page.
pub fn cut(text: &str) -> Cut {
    let trimmed = text.trim();
    // **A trailing caption does not close a sentence** (task `00315`, [`crate::captions`]). The reader asked
    // whether the pipeline was removing whole sentences, and the answer was no — but `00022` opened
    // `measured cannot be water-soluble;` because the page printed a caption after the sentence's tail, the
    // caption's own full stop became the last sentence end, and the tail was never carried. The caption is
    // peeled off first, stays at the foot of the chunk it belongs to, and the prose before it is cut on its
    // own sentences.
    let (body, trailing) = crate::captions::split_trailing(trimmed);

    match last_sentence_end(&body) {
        None => Cut { kept: trimmed.to_string(), carried: String::new() },
        Some(end) => {
            let characters: Vec<char> = body.chars().collect();
            let kept: String = characters[..end].iter().collect();
            let carried: String = characters[end..].iter().collect();

            let kept = if trailing.is_empty() {
                kept.trim_end().to_string()
            } else {
                format!("{}\n\n{}", kept.trim_end(), trailing)
            };

            Cut { kept, carried: carried.trim().to_string() }
        }
    }
}

/// Whether `text` ends on a complete sentence, which is the assertion the whole-book check makes.
pub fn closes_on_a_sentence(text: &str) -> bool {
    let trimmed = text.trim();

    last_sentence_end(trimmed).is_none_or(|end| end >= trimmed.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The reader's case, 2026-12-16**: the page printed a caption after the sentence's tail, and the
    /// caption's full stop closed the chunk so the tail was left dangling. The caption stays at the foot and
    /// the tail is carried, so the next chunk opens on the completed sentence.
    #[test]
    fn a_trailing_caption_does_not_close_the_chunk_on_a_sentence() {
        let cut = cut(
            "The volume of a cube can be obtained simply by multiplying length by width by height. \
             There are other means for measuring\n\n\
             SINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY CAN COMPUTE ITS DENSITY."
        );

        assert!(cut.carried.starts_with("There are other means for measuring"), "carried: {}", cut.carried);
        assert!(cut.kept.ends_with("THEY CAN COMPUTE ITS DENSITY."), "kept: {}", cut.kept);
        assert!(cut.kept.contains("multiplying length by width by height"), "kept: {}", cut.kept);
    }

    /// The reader's own example: the sample chunk ended on `…irrelevant to the operation of`, and the
    /// sentence continues on the next page.
    #[test]
    fn the_chopped_tail_is_carried_and_not_truncated() {
        let cut = cut("The momentum of a system is the same. Pushing is irrelevant to the operation of");

        assert_eq!(cut.kept, "The momentum of a system is the same.");
        assert_eq!(cut.carried, "Pushing is irrelevant to the operation of");
    }

    /// Nothing is lost between the two halves: the carried text is exactly what the kept text ends
    /// without, and rejoined with one space it is the original.
    #[test]
    fn the_two_halves_rejoin_to_the_whole() {
        let text = "First sentence. Second one runs on";
        let cut = cut(text);

        assert_eq!(format!("{} {}", cut.kept, cut.carried), text);
    }

    /// A closing quotation mark sits inside the sentence, so the sentence ends after it and not before.
    #[test]
    fn a_closing_quote_does_not_cut_the_sentence_short() {
        let cut = cut("He said it was conserved.” The next sentence runs on");

        assert_eq!(cut.kept, "He said it was conserved.”", "the mark belongs to the sentence that closed");
        assert_eq!(cut.carried, "The next sentence runs on");
    }

    /// A text with no sentence at all — a figure caption, a list — is returned whole rather than dropped.
    #[test]
    fn a_fragment_with_no_sentence_is_not_dropped() {
        let cut = cut("Table 2.12 — the atria and ventricles");

        assert_eq!(cut.kept, "Table 2.12 — the atria and ventricles");
        assert_eq!(cut.carried, "");
    }

    /// A text that is already complete is cut nowhere and carries nothing.
    #[test]
    fn a_complete_passage_carries_nothing() {
        let text = "Mass is conserved. Charge is conserved.";

        assert!(closes_on_a_sentence(text));
        let cut = cut(text);

        assert_eq!(cut.kept, text);
        assert_eq!(cut.carried, "");
    }

    /// The rule the whole-book check asserts, on a mid-sentence ending.
    #[test]
    fn a_mid_sentence_ending_is_not_a_complete_one() {
        assert!(!closes_on_a_sentence("Mass is conserved. Charge is"));
    }

    /// A chunk's last line is a figure's provenance, `… — figure.*`, and it ends on an emphasis marker
    /// rather than on a space. Without the marker in the closing run the citation is cut off as unfinished
    /// text and carried out of the chunk.
    #[test]
    fn a_closing_emphasis_marker_does_not_cut_a_sentence_short() {
        let cut = cut("The atria and ventricles.\n\n![Table 2.12](figures/p00002-00.png)\n\n\
                        *Physical page 2, image object 0 — figure.*");

        assert_eq!(cut.carried, "", "the citation belongs to the chunk that carries the page");
        assert!(cut.kept.ends_with("*Physical page 2, image object 0 — figure.*"), "{}", cut.kept);
    }

    /// **The derived copy's own footnote marker is not a sentence** (task `00336`, leg F). Measured over the
    /// book: `Footnote (p. 11): Wave Motion` closed a sentence at `p.`, so the note was cut in two and the
    /// two copies of the same book disagreed on **73** of the **359** chunks present on both sides.
    #[test]
    fn a_page_number_after_a_period_does_not_close_a_sentence() {
        let cut = cut(
            "The volume of a cube can be obtained simply by multiplying length by width by height.\n\n\
             Footnote (p. 11): Wave Motion"
        );

        // **The note travels whole.** Before the guard the carried text was `11): Wave Motion` — the note cut
        // in two at its own page marker, and the chunk above it left holding `Footnote (p.`
        assert_eq!(cut.carried, "Footnote (p. 11): Wave Motion", "the note travels whole, not in two halves");
        assert!(cut.kept.ends_with("by width by height."), "{}", cut.kept);
    }

    /// **A decimal is one number**, and the guard is the same fact the page marker is: `10.5` puts a digit
    /// after the period, so neither half is cut at it.
    #[test]
    fn a_decimal_is_not_cut_at_its_own_period() {
        let cut = cut("The mass is 10.5 kilograms. The volume follows.");

        assert_eq!(cut.carried, "", "the decimal carries no sentence break");
        assert!(cut.kept.contains("10.5 kilograms"), "{}", cut.kept);
    }

    /// An empty passage cuts to nothing rather than panicking.
    #[test]
    fn an_empty_passage_cuts_to_nothing() {
        let cut = cut("   ");

        assert_eq!(cut.kept, "");
        assert_eq!(cut.carried, "");
    }

    /// **The reader's question, and the case it found**: a poetry page whose last line carries a poem's own
    /// closing *and* the attribution. `Look!` closes a sentence, so the cut stops there and the rest of the
    /// page — `This is Love - Poems of Rumi, Annemarie Schimme` — is carried. The chunk closed on the page
    /// seam and not on the poem's end, which is what the reader asked to know.
    #[test]
    fn a_page_closing_on_a_poem_and_its_attribution_carries_the_attribution() {
        let cut = cut("of dust into pure gold! Look! This is Love - Poems of Rumi, Annemarie Schimme");

        assert_eq!(cut.kept, "of dust into pure gold! Look!");
        assert_eq!(cut.carried, "This is Love - Poems of Rumi, Annemarie Schimme");
    }

}