//! A tracked letter run is one word (task `00331`, rule 1).
//!
//! Letter-spacing puts a space between glyphs, so the text layer carries the word in pieces: page 14 prints
//! `THE VALUE OF STANDARDIZAT ION TO A SOC IETY.` and the chunk receives `STANDARDIZAT ION` and `SOC IETY` as two
//! words each. **The page also prints the word complete** — the same line carries `Standardization of weights and
//! measures` three words later — and that is the fact the repair reads: not a word list, and not the geometry.
//!
//! **Measured over the carried 363**, at the bar this rule reads — two adjacent **capital** tokens of three letters
//! or more whose join is a token the same chunk prints: **32** instances over **25** shapes. `GRAV ITY` ×4,
//! `MECHAN ICAL` ×3, `PHYS ICAL` ×2, `AMPL ITUDE` ×2, then `STANDARDIZAT ION`, `SOC IETY`, `REAL ITY`, `TERM INAL`,
//! `VELOC ITY`, `FRONT IERS`, `RESOLV ING`, `ULT IMATE` once each.
//!
//! **Two readings of the same family were measured and only this one is the defect.** The lowercase fragments
//! (`wave motion` ×13, `Gay Lussac` ×8, `roller coaster` ×7, `per second` ×5, `inertial frame` ×3) join to **109**
//! pairs over **46** shapes and every one of them is two words the page prints as two — the join exists because
//! the text layer *also* fused them elsewhere, so joining would take the worse reading. The fused lowercase
//! tokens (`airflow` ×41, `cannot`, `aircraft`, `gravity`, `without`) come to **528** over **162** shapes and are
//! overwhelmingly real compounds. **The capitals are the defect and the lower case is not**, which is why the bar
//! is the case and not the join.
//!
//! **Why the page's own vocabulary is the guard and not a dictionary.** `NEW YORK` and `Gay Lussac` are capitals
//! whose join is not a word, so the join has to be a token the page itself prints; the test is the page's own
//! spelling and nothing is inferred from this book's subject matter. `crates/chunk/src/headings.rs` already makes
//! the same comparison in the other direction — *"`ELECTRIC CHARGE` has to match the page's `E L E C T R I C C H A
//! R G E`, and both reduce to the same character sequence once the spaces are removed"* — and this is that
//! comparison read inside the body rather than against a title.
//!
//! **The repair keeps the fragments' own case.** `STANDARDIZAT ION` is a heading printed in capitals and takes
//! `STANDARDIZATION`, not the body's `Standardization`; the vocabulary settles *whether* the word exists and the
//! page's typography settles *how* it is spelled.
//!
//! **What is not here.** `E L E C T R I C C H A R G E .` carries no wide gap and no complete copy beside it, so it
//! stays as the page prints it — the figure `crates/extract/src/engine/structure/runin.rs` records — and a
//! fragment whose word the page never prints complete is left alone rather than guessed at.

use std::collections::HashSet;

/// The shortest a fragment may be and still be a piece of a word. `A B` is an initial and `IT IS` is prose.
const MIN_FRAGMENT: usize = 3;

/// Every word the text prints, lowercased. The key is the comparison and nothing else: the repair keeps the
/// fragments' own case, so the spelling is never taken from here.
fn words_of(text: &str) -> HashSet<String> {
    text.split(|character: char| !character.is_alphabetic())
        .filter(|token| token.len() >= MIN_FRAGMENT)
        .map(|token| token.to_lowercase())
        .collect()
}

/// Every alphabetic token in the text, as byte spans in reading order.
fn tokens_of(text: &str) -> Vec<(usize, usize)> {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<usize> = None;

    for (offset, character) in text.char_indices() {
        if character.is_alphabetic() {
            if open.is_none() {
                open = Some(offset);
            }
            continue;
        }

        if let Some(start) = open.take() {
            spans.push((start, offset));
        }
    }

    if let Some(start) = open {
        spans.push((start, text.len()));
    }

    spans
}

/// Every tracked fragment pair in the text, repaired to one word.
///
/// The rest of the text is returned as it arrived, so a chunk with no fragment is unchanged and the pass costs
/// nothing where it does not apply.
#[must_use]
pub fn restore(text: &str) -> String {
    let words = words_of(text);
    let tokens = tokens_of(text);

    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    let mut index = 0usize;

    while index < tokens.len() {
        let (start, end) = tokens[index];
        out.push_str(&text[cursor..start]);
        cursor = end;

        // The pair is read against the token *after* this one, so the join is only considered where the two sit
        // side by side with nothing but whitespace between them.
        let joined = tokens.get(index + 1).and_then(|&next| repair(text, (start, end), next, &words));

        match joined {
            Some((spelling, span)) => {
                out.push_str(&spelling);
                cursor = span;
                index += 2;
            }
            None => {
                out.push_str(&text[start..end]);
                index += 1;
            }
        }
    }

    out.push_str(&text[cursor..]);
    out
}

/// Whether two neighbouring capitals are one word, and the spelling and the span it takes.
fn repair(text: &str, head: (usize, usize), next: (usize, usize), words: &HashSet<String>) -> Option<(String, usize)> {
    let between = &text[head.1..next.0];
    if between.is_empty() || !between.chars().all(char::is_whitespace) {
        return None;
    }

    let head_word = &text[head.0..head.1];
    let next_word = &text[next.0..next.1];

    if !fragment(head_word) || !fragment(next_word) {
        return None;
    }

    let key = format!("{head_word}{next_word}").to_lowercase();

    words.contains(&key).then(|| (format!("{head_word}{next_word}"), next.1))
}

/// A piece of a word: three letters or more, and every one of them a capital.
fn fragment(word: &str) -> bool {
    word.len() >= MIN_FRAGMENT && word.chars().all(|character| character.is_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The measured shape, page 14's own line** (task `00331`, rule 1). `STANDARDIZAT ION` and `SOC IETY` are one
    /// word each, and the page prints both complete — `Standardization` three words later on the same line.
    #[test]
    fn a_tracked_fragment_takes_the_word_the_page_also_prints() {
        let text = "THE VALUE OF STANDARDIZAT ION TO A SOC IETY. \
                    Standardization of weights and measures has always been an important function of government, \
                    and society has recorded it.";

        assert_eq!(
            restore(text),
            "THE VALUE OF STANDARDIZATION TO A SOCIETY. \
             Standardization of weights and measures has always been an important function of government, \
             and society has recorded it."
        );
    }

    /// **The capitals are one word and the case is the page's**, so a heading printed in capitals does not take the
    /// body's mixed spelling. `GRAV ITY` ×4 and `MECHAN ICAL` ×3 are the measured instances.
    #[test]
    fn the_fragment_keeps_the_case_the_page_prints_it_in() {
        let text = "## GRAV ITY AND THE ORBIT\n\nGravity holds the satellite. GRAVITY is the same force.";

        assert_eq!(restore(text), "## GRAVITY AND THE ORBIT\n\nGravity holds the satellite. GRAVITY is the same force.");
    }

    /// **Two capitals whose join is not a word are left alone** — the guard is the page's own spelling, so a name
    /// and a two-word phrase survive. Measured as the false positives the join alone would have taken: `wave motion`
    /// ×13 and `Gay Lussac` ×8.
    #[test]
    fn two_capitals_that_are_not_one_word_are_left_alone() {
        let text = "HAINES CITY, FLORIDA. Gay Lussac and NEW YORK are both printed.";

        assert_eq!(restore(text), text);
    }

    /// **A fragment whose word the page never prints complete is left alone**, so the repair is read off the page
    /// and not guessed at.
    #[test]
    fn a_fragment_with_no_complete_copy_is_left_alone() {
        let text = "THE SOC IETY OF THE PERIOD.";

        assert_eq!(restore(text), text, "no SOCIETY anywhere in the chunk");
    }

    /// **A chunk with no fragment is unchanged**, which is every page but the ones that print a spaced heading.
    #[test]
    fn a_chunk_with_no_fragment_is_unchanged() {
        let text = "Calibration is the process of checking and correcting the performance of an instrument.\n\n## THE VALUE OF STANDARDIZATION\n";

        assert_eq!(restore(text), text);
    }
}