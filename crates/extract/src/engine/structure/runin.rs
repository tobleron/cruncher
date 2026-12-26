//! The third heading signal (task `00288`): the book's own titles, set in spaced capitals.
//!
//! *Science of Everyday Things* measures **0 embedded outline entries and 0 text heading
//! candidates** — the structure diagnostic reports both on the book — because its section titles
//! are **run-in**: set in spaced capitals on the same line as the body text. No line is larger than
//! any other, so the line-scoring leg in [`super::typography`] finds none, and the outline leg has
//! nothing to read. The titles are in the text all the same.
//!
//! Measured across the book: **320 distinct runs**, the real ones being
//! `C O N S E R V AT I O N   OF   MASS.` and `E L E C T R I C C H A R G E .`, against a running
//! head that repeats on every page.
//!
//! **The runs are returned verbatim, and not de-spaced.** Inter-letter gaps are single spaces and
//! inter-word gaps are wide — measured at **9 and 6** spaces around `OF` and `MASS` — so a rule
//! could rejoin them. But `E L E C T R I C C H A R G E .` carries **no wide gap at all**, and
//! de-spacing it would yield `ELECTRICCHARGE` for a title printed as *Electric Charge*. The model
//! reads the spaced form; this leg only finds it, and the reader's chosen route (2026-12-15) is that
//! **the book supplies the titles and the model groups them**.
//!
//! The running head is **not** filtered here. Excluding the book's furniture is a second concern
//! and belongs to whoever builds the digest, not to the leg that reads the page.

/// A spaced-capital run on a page, as the page prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunInSection {
    /// 1-based physical page, the numbering the map reports.
    pub page: u32,
    /// The run with its gaps intact — `C O N S E R V AT I O N         OF      MASS`.
    pub printed: String,
}

/// A token is one or two capitals. `C O N S E R V AT I O N` arrives as `…R`, `V`, `AT`, `I`…:
/// Pdfium and Poppler both group kerned letters, so a token is not always one.
const MAX_TOKEN_LETTERS: usize = 2;

/// Below four spaced capitals a run is an initial or a name, not a title. `A B` is two.
const MIN_RUN_TOKENS: usize = 4;

/// The widest gap a run may cross and still be one title. Measured on *Science of Everyday
/// Things*: **9** spaces between `ION` and `OF`, **6** between `OF` and `MASS`. Sixteen is the
/// measurement with room beside it, and a gap wider than this ends the run rather than being
/// guessed at — the same rule [`super::typography`] applies to an absent resolution.
const MAX_WORD_GAP: usize = 16;

/// Every spaced-capital run on every page, in reading order.
pub fn sections(pages: &[(u32, &str)]) -> Vec<RunInSection> {
    pages
        .iter()
        .flat_map(|(page, text)| {
            text.lines()
                .flat_map(move |line| runs_in(line))
                .map(move |printed| RunInSection { page: *page, printed: printed.to_string() })
        })
        .collect()
}

/// The runs on one line, as slices of it.
///
/// A run **ends** at the first character that is not part of a spaced-capital token: a full stop,
/// or the first lower-case letter of the body text. That is what separates
/// `C O N S E R V AT I O N   OF   MASS.` from the `required to stop it.` that follows it, and it
/// needs no rule of its own — [`token_end`] refuses both.
fn runs_in(line: &str) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    let mut cursor = 0;

    while cursor < line.len() {
        let Some(first) = token_end(line, cursor) else {
            // Step past whatever it was by its own width, so a multi-byte character is never
            // cut in half and `&line[cursor..end]` stays on a boundary.
            cursor += line[cursor..].chars().next().map_or(1, char::len_utf8);
            continue;
        };

        let (end, tokens) = walk(line, first);
        if tokens >= MIN_RUN_TOKENS {
            found.push(&line[cursor..end]);
            cursor = end;
        } else {
            cursor += line[cursor..].chars().next().map_or(1, char::len_utf8);
        }
    }

    found
}

/// The offset one past a one- or two-letter uppercase token starting at `from`, or `None` when the
/// character there is not an uppercase letter.
fn token_end(line: &str, from: usize) -> Option<usize> {
    let mut end = from;
    let mut letters = 0;

    for (offset, character) in line[from..].char_indices().take(MAX_TOKEN_LETTERS) {
        if !character.is_uppercase() {
            break;
        }
        letters += 1;
        end = from + offset + character.len_utf8();
    }

    (letters > 0).then_some(end)
}

/// How far a run reaches from the end of its first token, and how many tokens it holds.
///
/// It crosses **any** gap — single or wide — provided what follows the gap is another uppercase
/// token. A wide gap into body text ends the run, which is why `… MASS.` does not swallow
/// `required to stop it.`: `token_end` refuses the lower-case `r`.
fn walk(line: &str, from: usize) -> (usize, usize) {
    let mut end = from;
    let mut tokens = 1;

    loop {
        let rest = &line[end..];
        let gap = rest.chars().take(MAX_WORD_GAP + 1).take_while(|character| *character == ' ').count();
        if gap > MAX_WORD_GAP {
            break;
        }
        let Some(next) = token_end(line, end + gap) else { break };
        end = next;
        tokens += 1;
    }

    (end, tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The measured line, verbatim from `pdftotext -layout` on page 36.
    const MEASURED: &str = "                   C O N S E R V AT I O N         OF      MASS.         required to stop it. Linear momentum is equal to";

    #[test]
    fn a_measured_run_in_is_recovered_and_stops_at_the_full_stop() {
        let runs = runs_in(MEASURED);
        assert_eq!(runs, vec!["C O N S E R V AT I O N         OF      MASS"]);
    }

    #[test]
    fn a_run_with_no_wide_gap_is_still_one_run() {
        // *Electric Charge* is printed with single spaces throughout, so no gap rule can split it —
        // which is why the runs are returned verbatim and not de-spaced.
        let line = "               the value of v, the smaller the value of the                 E L E C T R I C C H A R G E . The conser-";
        assert_eq!(runs_in(line), vec!["E L E C T R I C C H A R G E"]);
    }

    #[test]
    fn two_spaced_capitals_are_an_initial_and_not_a_title() {
        assert!(runs_in("A B and C D").is_empty(), "four tokens are the floor");
    }

    #[test]
    fn body_text_alone_yields_nothing() {
        assert!(runs_in("mass is conserved at speeds well below c").is_empty());
    }

    #[test]
    fn a_gap_wider_than_the_bound_ends_the_run_rather_than_being_guessed_at() {
        let wide = " ".repeat(MAX_WORD_GAP + 1);
        let line = format!("C O N S E R V AT I O N{wide}OF MASS");
        let runs = runs_in(&line);
        assert_eq!(runs, vec!["C O N S E R V AT I O N"], "the far side of an over-wide gap is not joined");
    }

    #[test]
    fn a_run_is_reported_against_the_page_that_printed_it() {
        let sections = sections(&[(36, MEASURED)]);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].printed, "C O N S E R V AT I O N         OF      MASS");
        assert_eq!(sections[0].page, 36);
    }

    #[test]
    fn every_page_is_read_and_the_order_is_the_pages_order() {
        let sections = sections(&[(1, MEASURED), (36, MEASURED)]);
        assert_eq!(
            sections.iter().map(|section| section.page).collect::<Vec<_>>(),
            vec![1, 36],
            "reading order, and the page number travels with the run"
        );
    }
}