//! What the editorial pass changed (task `00285`, step 4).
//!
//! The reader's item 5: *"Making sure that every english word is in fact with proper
//! spelling/grammar …"*. The pass does that — `EDITOR_SYSTEM_PROMPT` tells the model to *"Fix
//! spelling, grammar, punctuation, capitalization, and obvious typos in ENGLISH prose"* — and one
//! direction of the result was already recorded: `restore_protected_terms` puts unknown source
//! spellings back and `chapter_document` writes `<!-- PRESERVED NON-ENGLISH TERMS: … -->`. What was
//! not recorded is a **correction**: a token the model replaced. This is that record.
//!
//! **A record, not a gate.** The pass writes what it wrote; this says what it wrote differently.
//! `docs/Objectives.md` puts accuracy first, and a copy-edit that cannot be read back is not verifiable —
//! so the changes are listed rather than applied silently, and the list is the evidence a reader
//! checks when the edition is compared against the original (`00296`).
//!
//! **The grain is the token, and the measure is `difflib`'s.** Both reasons are measured rather than
//! chosen:
//!
//! - *Tokens, because the pass reformats.* It normalises whitespace, rejoins words split across a
//!   line break and rebuilds the markdown, so a character-level comparison reports hundreds of
//!   differences that are formatting. A token ignores whitespace and the two bodies come out
//!   comparable.
//! - *`difflib`'s alignment, because `ratio` already runs on it.* [`crate::difflib::matching_blocks`]
//!   is the recursion `ratio` is computed from, so a report and a similarity figure come off one
//!   alignment and cannot disagree about what two texts share.
//!
//! **Every script, not only Latin.** `terms::ascii_tokens` is `[A-Za-z]{4,}`, so the protection rule
//! never proposes an Arabic token; this module tokenises on `is_alphanumeric`, which covers every
//! script, so a book in another language is reported too and not silently skipped (`00285`, step 2).

/// One token the pass replaced: the source spelling, and what was written instead.
///
/// Either side may be empty — a token the pass removed has no `to`, and one it added has no `from`.
/// That is a change of the same kind as a substitution and is reported the same way, because a
/// removal is the change a reader most wants to see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub from: String,
    pub to: String,
}

impl Change {
    /// Whether the pass put a spelling in place of another, rather than adding or dropping one.
    pub fn is_substitution(&self) -> bool {
        !self.from.is_empty() && !self.to.is_empty()
    }
}

/// The tokens the two bodies disagree about, in document order.
///
/// `source` and `polished` are **bodies** — the text a chapter is made of — and not the documents
/// around them: a title heading or a provenance comment is wrapper, and comparing it would report
/// the pass's own bookkeeping as an edit. [`crate::run::polish_chunk`] holds both bodies at the one
/// place they are comparable, which is why the report is computed there.
pub fn changes(source: &str, polished: &str) -> Vec<Change> {
    let left = tokens(source);
    let right = tokens(polished);
    let blocks = crate::difflib::matching_blocks(&left, &right);

    let mut out = Vec::new();
    let mut a = 0usize;
    let mut b = 0usize;
    for (start, other, size) in blocks {
        pair_gap(&left[a..start], &right[b..other], &mut out);
        a = start + size;
        b = other + size;
    }
    pair_gap(&left[a..], &right[b..], &mut out);
    out
}

/// The tokens one side of a gap holds and the other does not, paired positionally where the two
/// runs are the same length and reported as additions or removals where they are not.
fn pair_gap(left: &[String], right: &[String], out: &mut Vec<Change>) {
    let paired = left.len().min(right.len());
    out.extend(
        (0..paired).map(|index| Change {
            from: left[index].clone(),
            to: right[index].clone(),
        }),
    );
    out.extend(left[paired..].iter().map(|token| Change { from: token.clone(), to: String::new() }));
    out.extend(right[paired..].iter().map(|token| Change { from: String::new(), to: token.clone() }));
}

/// Every run of letters and digits, in any script, in document order.
///
/// **Published because two measurements must not disagree about what a token is** (`00296`, step 1):
/// the correction count above and the edition's agreement with the original are two figures over
/// the same text, and a second tokeniser would let them drift the first time one was relaxed.
/// [`crate::agreement::agreement`] takes this one.
#[must_use]
pub fn tokens(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for character in text.chars() {
        if character.is_alphanumeric() {
            current.push(character);
        } else if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// **Whether a token carries a digit** — the reader's equation-and-number clause, as a test on one token.
///
/// `00296`, the reader, 2026-12-19: *"word accuracy resemblance and equation or number resemblance"* — so the two are
/// measured apart, because a book can carry every word and still lose an exponent. Any digit in any script answers
/// true, which includes a decimal in a footnote and a number set in another script.
///
/// **Published beside [`tokens`] so the two figures cannot disagree about what a token is** — the reason `tokens` is
/// published. [`crate::fidelity`] filters a side with it.
#[must_use]
pub fn numeric(token: &str) -> bool {
    token.chars().any(char::is_numeric)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spelling_correction_is_reported_as_the_two_spellings() {
        let changes = changes("the kabbalah was discussed", "the Kabbalah was discussed");
        assert_eq!(changes, vec![Change { from: "kabbalah".to_string(), to: "Kabbalah".to_string() }]);
        assert!(changes[0].is_substitution());
    }

    #[test]
    fn formatting_is_not_a_change() {
        // The pass normalises whitespace and rejoins a word split across a line break. Neither is
        // an edit of the text, and a character-level comparison would report both.
        assert!(changes("the   river\n charter", "the river charter").is_empty());
        assert!(changes("the river and the\ncharter", "the river and the charter").is_empty());
    }

    #[test]
    fn a_removed_token_is_reported_with_nothing_in_its_place() {
        let changes = changes("the river charter", "the charter");
        assert_eq!(changes, vec![Change { from: "river".to_string(), to: String::new() }]);
        assert!(!changes[0].is_substitution());
    }

    #[test]
    fn an_added_token_is_reported_with_nothing_behind_it() {
        let changes = changes("the charter", "the river charter");
        assert_eq!(changes, vec![Change { from: String::new(), to: "river".to_string() }]);
    }

    #[test]
    fn a_body_in_another_script_is_reported_too() {
        // `terms::ascii_tokens` is ASCII-only, so the protection rule never sees an Arabic token;
        // this module does, and the report is the place a foreign book is not silently skipped.
        let changes = changes("نهج accesible", "نهج accessible");
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].to, "accessible");
    }

    #[test]
    fn identical_bodies_report_nothing() {
        let body = "The Kabbalah of the O.T.O. was discussed at length, on pages 3 to 9.";
        assert!(changes(body, body).is_empty());
        assert!(changes("", "").is_empty());
    }

    #[test]
    fn tokens_run_over_every_script_and_drop_the_separators() {
        assert_eq!(tokens("a b, c!"), vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert_eq!(tokens(""), Vec::<String>::new());
        assert_eq!(tokens("   \n "), Vec::<String>::new());
        // Digits are tokens, so a page of figures is reported rather than skipped.
        assert_eq!(tokens("pp. 3-9"), vec!["pp".to_string(), "3".to_string(), "9".to_string()]);
    }
}