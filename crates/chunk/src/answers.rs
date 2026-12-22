//! Reading one answer out of a reply (task `00367`).
//!
//! One concern: **the shape of what came back**, and where the answer sits in it. [`crate::restore`] holds the check
//! — what an answer had to be and which of those it failed — and this module holds the reading that gets the answer
//! to the check in the first place. The split is the same one the reader's architecture rule fixes: the judgement
//! stays in one module and the mechanics of pulling a line out of a reply stay in another.
//!
//! **The marks and not the position, and the measurement is why.** Of the first seven lines answered on the real
//! entry, **four** were refused for running past one line, and every one of those four opened with the model's own
//! thinking — *"Here's a thinking process to arrive at t"*, *"1. **Analyze the Request:**"*, *"The user wants me to
//! correct a single li"* — and closed in the page's own prose. A reasoning model puts its reasoning **inside** the
//! answer, so neither end is the line and *where* the answer sits carries nothing. The reply is asked to carry the
//! line between fixed marks, and the marks are read wherever they land.
//!
//! **Reading is not repairing.** The marks are taken out and the text between them is handed on untouched, which is
//! the same rule [`crate::restore`] states for the answer itself: the repair is the model's and not the program's.

/// **The marks a corrected line is asked to sit between.** Chosen because a typeset page prints neither, so a mark
/// that already appears in the book's own text cannot be confused with the one the answer carries.
pub const OPEN: &str = "⟦";
pub const CLOSE: &str = "⟧";

/// **The corrected line, between the marks** — `None` where the reply carries no opening mark at all.
///
/// The first pair is taken, and a reply that opens two is the model quoting the question back at itself. Where the
/// pair holds more than one line the text is handed on whole and [`crate::restore`] refuses it as a paragraph, which
/// is the fact the check exists to report and not one this module smooths over.
///
/// **An opening mark with no closing one is a truncated answer, and its text is still the repair.** Measured: a
/// **1 978**-character line answered at a **2 000**-token budget came back cut mid-ISBN — `0-7876-56` — with the
/// closing mark never reached, so a reading that required both marks threw the whole repair away and wrote the marks
/// into the chapter. The text after the opening mark is the answer the model reached, and taking it is reading and
/// not repairing.
#[must_use]
pub fn delimited(reply: &str) -> Option<String> {
    let from = reply.find(OPEN)? + OPEN.len();

    match reply[from..].find(CLOSE) {
        Some(at) => (!reply[from..from + at].trim().is_empty()).then(|| reply[from..from + at].trim().to_string()),
        None => (!reply[from..].trim().is_empty()).then(|| reply[from..].trim().to_string()),
    }
}

/// **The reply's lines**, blank ones dropped and each trimmed — what the share test reads when no marks are present.
///
/// A reply with no pair of marks is the older shape of the ask, and reading it line by line keeps the run working
/// against a model that answers plainly instead of reasoning.
#[must_use]
pub fn lines(reply: &str) -> Vec<String> {
    reply.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_read_out_from_under_the_models_own_reasoning() {
        // The real entry's own shape: the model thinks first, and the corrected line sits inside the marks.
        let reply = "The user wants me to correct a single line of text that was read by a text reader.\n\
                     The mass is 5 kg/m^3^ of water. ⟦the mass is 5 kg/m^3^ of water⟧\n\
                     That keeps the page's own superscript.";

        assert_eq!(delimited(reply).as_deref(), Some("the mass is 5 kg/m^3^ of water"), "the marks carry the line");
    }

    #[test]
    fn the_first_pair_is_taken_and_an_empty_pair_is_no_answer() {
        assert_eq!(delimited("⟦a⟧ then ⟦b⟧").as_deref(), Some("a"), "the first pair is the answer");
        assert_eq!(delimited("⟦  ⟧ and prose"), None, "an empty pair carries no line");
        assert_eq!(delimited("no marks at all"), None, "a reply with no pair falls back to the lines");
    }

    #[test]
    fn an_answer_cut_before_its_closing_mark_still_carries_the_repair() {
        // The real entry's own truncation: the answer stopped mid-ISBN and never reached the closing mark.
        let cut = "⟦ISBN 0-7876-5631-3 (set) 0-7876-56";

        assert_eq!(delimited(cut).as_deref(), Some("ISBN 0-7876-5631-3 (set) 0-7876-56"), "the text is the repair");
    }

    #[test]
    fn a_line_spanning_several_lines_is_handed_on_whole_and_left_to_the_check() {
        let reply = "⟦the first half\nof the line⟧";

        assert_eq!(delimited(reply).as_deref(), Some("the first half\nof the line"), "the reading does not repair it");
    }

    #[test]
    fn the_lines_are_taken_in_order_and_blank_ones_dropped() {
        let taken = lines("  first  \n\n  second \n");

        assert_eq!(taken, vec!["first".to_string(), "second".to_string()]);
        assert!(lines("").is_empty());
    }
}