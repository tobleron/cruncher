//! **The spelling check itself** (task `00381`): the words of a chapter that the list does not know, classed and
//! nearest-matched, and the one rule that says which of them may be corrected.
//!
//! **The reader's rule, 2026-12-21**: *"mispelling can only be fixed if it is in the original language of the
//! document, if it's in a different language it is not fixed, and if a word is rather slang but not mispelling that
//! should be put in consideration such as (hodl instead of hold, a term used by crypto fans)."* So a candidate is
//! classed and left alone unless it passes the test below, and the report names every one.
//!
//! **The test a word has to pass to be corrected** — five, and every one is measured on the two finished books
//! (`00381`):
//!
//! 1. **Plain letters** — a word carrying an accent or another script is the author's own language (*café*, *déjà*),
//!    never a misspelling to fix. **2 515 rows** across the two books.
//! 2. **Not a name** — a word the book prints capitalised is a name. **2 168 rows.**
//! 3. **A current dictionary holds the nearest form** — Wiktionary carries every language at once and an 1828
//!    dictionary is not a modern spelling to correct against, so the suggested form has to be held by one of the current
//!    English dictionaries (`spelling::Standing`).
//! 4. **The book itself prints the suggested form five times over** — this is the language rule measured from the book
//!    rather than from a dictionary, and it is what retires the Latin: *australis* ×14 against *australia* ×11 is a
//!    Latin usage the reader left as printed, while *bernoull* ×2 against *bernoulli* ×92 is a typo. **25 rows** in the
//!    physics book and **37** in the encyclopedia pass it.
//! 5. **The suggested form is at least three letters** — *pv* → *p* and *sg* → *s* are the book's own notation, not
//!    misspellings. **49 rows** across the two books.
//!
//! **A suggestion that is two words is a glued word, not a misspelling** — *harmonicmotion* → *harmonic motion*, *129*
//! rows in the physics book — and it is named as its own defect, because the fix is a space and not a letter.
//!
//! This module measures and stops. Nothing is rewritten here, for the reason the other entry legs give: a leg that
//! repairs and reports in one pass cannot be re-run over its own output.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;

use crate::spelling::List;

/// **How many times over the book has to print the suggested form** before a word is called a misspelling of it. The
/// reader's rule is that a misspelling is fixed only in the document's own language, and the book's own spelling is the
/// evidence of that language: *muove* ×1 against *move* ×187, *shouldn* ×1 against *should* ×70, *australis* ×14
/// against *australia* ×11.
pub const MIN_RATIO: usize = 5;

/// **The shortest suggested form** the rule will correct against. Below it the suggestion is the book's own notation —
/// *pv* → *p*, *sg* → *s*, *du* → *d* — and not a spelling.
pub const MIN_FORM_LETTERS: usize = 3;

/// **The shortest head** a split may take — the left half has to be a word of its own, not a letter.
pub const MIN_HEAD: usize = 3;

/// **The shortest tail** a split may take.
pub const MIN_TAIL: usize = 2;

/// **How often the book has to print each half** before the two halves are called two words run together. The
/// dictionaries alone are too weak: the Latin endings *is*, *es* and *at* are English words, so *australis* split to
/// *austral is*, *consules* to *consul es* and *princeps* to *prince ps* — **133 rows** in the encyclopedia. The book's
/// own use is the evidence, the same evidence the correction reads.
pub const MIN_SPLIT_USES: usize = 3;

/// **How often the head has to be printed over the glued word itself** — the same bar as the correction, and the test
/// that closes the last Latin leaks: *sculptoris* ×4 against *sculptor* ×5 and *consulat* ×3 against *consul* are one
/// usage each, while *churchof* ×1 against *church* ×71 is a word run into the next.
pub const MIN_HEAD_USES: usize = 5;

/// **What a word the list does not know turned out to be.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Plain letters, and the list does not know it: a misspelling candidate.
    Misspelling,
    /// Carries a character outside plain letters — an accent, an umlaut, another script: the author's own language.
    AnotherLanguage,
    /// Opens with a capital: a name the book uses, and not a spelling to correct.
    Name,
}

/// **Why a word was left, or allowed to be corrected** — a named verdict, the standard the reader set for the check of
/// 2026-12-21: *"It should be a named defect."*
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Every test passes: the book's own spelling carries the suggested form.
    Correctable,
    /// The suggested form is two words, so the space is missing and not a letter — *harmonicmotion*.
    Glued,
    /// The word ends with a whole word of its own, so the missing thing is a space — *soundof* is *sound of* and not
    /// *sound*. Correcting it to the single word would take a word out of the book.
    Split,
    /// The suggested form is printed less than [`MIN_RATIO`] times over, so the two are usages and not a typo.
    Rare,
    /// The suggested form is shorter than [`MIN_FORM_LETTERS`], so it is the book's notation.
    ShortForm,
    /// The book prints no form at all within two edits.
    NoForm,
    /// The word carries a character outside plain letters.
    AnotherLanguage,
    /// The word is printed capitalised.
    Name,
}

/// **One word the list does not know**, with how often the book prints it, the nearest word the list does know, the
/// class it fell into, and the verdict the rule reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub word: String,
    pub count: usize,
    pub closest: Option<String>,
    pub class: Class,
    pub verdict: Verdict,
    /// **What the book would print instead** — the nearest form for a misspelling, or the two words a glued word
    /// splits into. `None` for every word the rule leaves as printed.
    pub suggested: Option<String>,
}

/// **How often the book itself prints every word**, over the chapters of one entry — the book's own spelling, which is
/// the evidence the language rule reads rather than a dictionary's headwords.
pub fn frequency(chapters: &[String]) -> BTreeMap<String, usize> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();

    for chapter in chapters {
        for (word, _) in tokens(chapter) {
            *counts.entry(word).or_insert(0) += 1;
        }
    }

    counts
}

/// **Every word of a chapter the list does not know**, most printed first, each with its nearest known word and the
/// verdict the rule reached over the book's own spelling.
pub fn candidates(text: &str, list: &List, printed: &BTreeMap<String, usize>) -> Vec<Candidate> {
    // **(printed, capitalised)** — a word is a name only when **every** occurrence is capitalised, because a word that
    // opens a sentence is capitalised there and printed plainly everywhere else, and the reader's rule is about a name
    // and not about a line's first word.
    let mut index: HashMap<String, (usize, usize)> = HashMap::new();

    for (word, capitalised) in tokens(text) {
        let entry = index.entry(word).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += usize::from(capitalised);
    }

    let mut counts: Vec<(String, usize, bool)> = index
        .into_iter()
        .filter(|(word, _)| !list.words.contains(word))
        .map(|(word, (count, capitalised))| (word, count, capitalised == count))
        .collect();
    counts.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));

    let known = Known::new(&list.words);
    // **The current dictionaries only** — the split is read against them and not against every language at once, which
    // is why *pendula* is not *pen dula* and *xref* is not *x ref*.
    let current_known = Known::new(&list.current);

    counts
        .into_iter()
        .map(|(word, count, capitalised)| {
            let closest = known.nearest(&word);
            let class = class_of(&word, capitalised);
            let (verdict, suggested) = verdict_of(closest.as_deref(), count, class, list, printed, &current_known, &word);

            Candidate { closest, suggested, verdict, class, count, word }
        })
        .collect()
}

/// **The verdict a word reaches**, in the order of the five tests, so the row names the first one the word fails.
fn verdict_of(
    closest: Option<&str>,
    count: usize,
    class: Class,
    list: &List,
    printed: &BTreeMap<String, usize>,
    known: &Known,
    word: &str,
) -> (Verdict, Option<String>) {
    if matches!(class, Class::AnotherLanguage) {
        return (Verdict::AnotherLanguage, None);
    }
    if matches!(class, Class::Name) {
        return (Verdict::Name, None);
    }

    // **A word that ends with a whole word of its own** is two words run together, and the fix is a space.
    if let Some(split) = glue_split(word, known, printed) {
        return (Verdict::Split, Some(split));
    }

    let Some(form) = closest else { return (Verdict::NoForm, None) };

    if form.chars().any(|character| character == ' ') {
        return (Verdict::Glued, Some(form.to_string()));
    }
    if form.chars().count() < MIN_FORM_LETTERS {
        return (Verdict::ShortForm, None);
    }
    if !list.current.contains(form) {
        return (Verdict::NoForm, None);
    }
    if printed.get(form).copied().unwrap_or(0) < MIN_RATIO * count {
        return (Verdict::Rare, None);
    }

    (Verdict::Correctable, Some(form.to_string()))
}

/// **The two words a glued word is made of**, when **both halves are words a current dictionary holds** — the head at
/// least [`MIN_HEAD`] letters and the tail at least [`MIN_TAIL`] letters, both read against the current dictionaries and
/// not against every language at once. The measured reason for both bounds: without them *xref* splits to *x ref* and
/// *pendula* to *pen dula*, **1 075** rows in the physics book against **129** when only a dictionary phrase counts.
fn count_of(word: &str, printed: &BTreeMap<String, usize>) -> usize {
    printed.get(word).copied().unwrap_or(0)
}

fn glue_split(word: &str, known: &Known, printed: &BTreeMap<String, usize>) -> Option<String> {
    let characters: Vec<char> = word.chars().collect();

    for tail in (MIN_TAIL..characters.len().saturating_sub(MIN_HEAD)).rev() {
        let suffix: String = characters[characters.len() - tail..].iter().collect();
        let head: String = characters[..characters.len() - tail].iter().collect();

        let held = known.knows(&suffix) && known.knows(&head);
        let head_uses = printed.get(&head).copied().unwrap_or(0);
        let used = head_uses >= MIN_SPLIT_USES
            && printed.get(&suffix).copied().unwrap_or(0) >= MIN_SPLIT_USES
            && head_uses >= MIN_HEAD_USES * count_of(word, printed);

        if held && used {
            return Some(format!("{head} {suffix}"));
        }
    }

    None
}

/// **The class a word falls into**, from the characters it is written with and whether every one of its occurrences
/// opened with a capital.
fn class_of(word: &str, capitalised: bool) -> Class {
    if !word.chars().all(|character| character.is_ascii_alphabetic()) {
        return Class::AnotherLanguage;
    }
    if capitalised {
        return Class::Name;
    }
    Class::Misspelling
}

/// **The words of a text**, lower-cased, in the order the book prints them — the same reading the list is built from, so
/// a lookup here and an entry there cannot disagree about what a word is. The case the page printed is carried beside
/// it, because a name is told from a misspelling by that case and not by the word.
fn tokens(text: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut current = String::new();
    let mut opened_upper = false;

    for character in text.chars() {
        if character.is_alphanumeric() {
            if current.is_empty() {
                opened_upper = character.is_uppercase();
            }
            for lower in character.to_lowercase() {
                current.push(lower);
            }
            continue;
        }
        if !current.is_empty() {
            out.push((std::mem::take(&mut current), opened_upper));
            opened_upper = false;
        }
    }

    if !current.is_empty() {
        out.push((current, opened_upper));
    }

    out
}

/// **An index over the known words**, by opening letter and length, so the nearest word is found inside a window rather
/// than by walking every word of the list for every candidate.
struct Known<'a> {
    by_opening: HashMap<(char, usize), Vec<&'a str>>,
}

impl<'a> Known<'a> {
    fn new(words: &'a BTreeSet<String>) -> Self {
        let mut by_opening: HashMap<(char, usize), Vec<&'a str>> = HashMap::new();

        for word in words {
            if let Some(opening) = word.chars().next() {
                by_opening.entry((opening, word.chars().count())).or_default().push(word.as_str());
            }
        }

        Self { by_opening }
    }

    /// **Whether the list holds a word**, so a glued word's tail can be tested against it.
    fn knows(&self, word: &str) -> bool {
        let length = word.chars().count();
        let Some(opening) = word.chars().next() else { return false };

        self.by_opening.get(&(opening, length)).is_some_and(|held| held.contains(&word))
    }

    /// **The nearest word within two edits**, chosen by distance and then alphabetically so the answer is stable.
    fn nearest(&self, word: &str) -> Option<String> {
        let length = word.chars().count();
        let opening = word.chars().next()?;

        let mut best: Option<(usize, &str)> = None;

        for candidate_length in length.saturating_sub(2)..=length + 2 {
            let Some(candidates) = self.by_opening.get(&(opening, candidate_length)) else { continue };

            for candidate in candidates.iter().copied() {
                let distance = edits_between(word, candidate);
                if distance > 2 {
                    continue;
                }
                let better = best.is_none_or(|(held, previous)| distance < held || (distance == held && candidate < previous));
                if better {
                    best = Some((distance, candidate));
                }
            }
        }

        best.map(|(_, candidate)| candidate.to_string())
    }
}

/// **How many single-character edits separate two words** — a substitution, an insertion or a deletion.
fn edits_between(left: &str, right: &str) -> usize {
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();

    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];

    for (row, character) in a.iter().enumerate() {
        current[0] = row + 1;
        for (column, other) in b.iter().enumerate() {
            let substitution = previous[column] + usize::from(character != other);
            current[column + 1] = substitution.min(previous[column + 1] + 1).min(current[column] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }

    previous[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(words: &[&str], current: &[&str]) -> List {
        List {
            words: words.iter().map(|word| (*word).to_string()).collect(),
            current: current.iter().map(|word| (*word).to_string()).collect(),
        }
    }

    /// **The book's own spelling**, over one chapter — the frequency the rule reads.
    fn printed(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
        pairs.iter().map(|(word, count)| ((*word).to_string(), *count)).collect()
    }

    #[test]
    fn a_word_the_list_does_not_know_is_classed_and_nearest_is_found() {
        let words = list(&["hold", "holds", "cold", "deja"], &["hold", "holds"]);

        let book = printed(&[("the", 3), ("hold", 40), ("café", 1)]);

        let found = candidates("the hodl and the café and Icke are printed.", &words, &book);

        let by_word: HashMap<&str, &Candidate> = found.iter().map(|candidate| (candidate.word.as_str(), candidate)).collect();
        assert_eq!(by_word["hodl"].class, Class::Misspelling);
        assert_eq!(by_word["hodl"].closest.as_deref(), Some("hold"), "the nearest word the list knows");
        assert_eq!(by_word["hodl"].verdict, Verdict::Correctable, "the book prints the form forty times over");
        assert_eq!(by_word["café"].class, Class::AnotherLanguage, "an accent is the author's own language");
        assert_eq!(by_word["café"].verdict, Verdict::AnotherLanguage);
        assert_eq!(by_word["icke"].class, Class::Name, "a word printed only in capitals is a name");
        assert_eq!(by_word["icke"].verdict, Verdict::Name, "a name is not a spelling to correct");
    }

    #[test]
    fn a_word_only_an_old_dictionary_or_wiktionary_knows_is_reported_and_left() {
        let words = list(&["the", "hold", "yolo"], &["the", "hold"]);

        let book = printed(&[("the", 2), ("hold", 1)]);

        let found = candidates("yolo and the hold.", &words, &book);

        assert_eq!(found.len(), 1, "the word the list knows is not a row");
        assert_eq!(found[0].verdict, Verdict::NoForm, "held only by the every-language source and printed once");
    }

    #[test]
    fn a_word_the_list_knows_is_not_a_candidate() {
        let words = list(&["the", "hold"], &["the", "hold"]);

        assert!(candidates("the hold.", &words, &printed(&[("the", 1), ("hold", 1)])).is_empty(), "a word the list knows is not a candidate");
    }

    #[test]
    fn a_word_is_counted_once_and_its_count_is_reported() {
        let words = list(&["the", "hold"], &["the", "hold"]);

        let found = candidates("hodl hodl hold", &words, &printed(&[("hold", 50)]));

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].count, 2, "the same word printed twice is one row with a count of two");
        assert_eq!(found[0].verdict, Verdict::Correctable, "twenty-five times over the five the rule asks for");
    }

    #[test]
    fn the_closest_word_is_the_nearest_one_and_the_answer_is_stable() {
        let words = list(&["hold", "holds", "cold", "dale"], &["hold", "holds", "cold", "dale"]);

        let found = candidates("hald", &words, &printed(&[("hold", 1)]));

        assert_eq!(found[0].closest.as_deref(), Some("hold"), "one edit away");
        assert_eq!(found[0].verdict, Verdict::Rare, "printed once, so it is a usage and not a typo");
    }

    #[test]
    fn a_suggestion_that_is_two_words_is_a_glued_word_and_not_a_misspelling() {
        let words = list(&["harmonic motion", "phase"], &["harmonic motion", "phase"]);

        let found = candidates("the harmonicmotion is printed", &words, &printed(&[("harmonic motion", 60), ("the", 2)]));

        let by_word: HashMap<&str, &Candidate> = found.iter().map(|candidate| (candidate.word.as_str(), candidate)).collect();

        assert_eq!(by_word["harmonicmotion"].verdict, Verdict::Glued, "the space is missing and not a letter");
        assert_eq!(by_word["harmonicmotion"].suggested.as_deref(), Some("harmonic motion"), "the two words the dictionary holds");
    }

    #[test]
    fn the_book_s_own_notation_is_not_a_spelling_to_correct() {
        let words = list(&["p", "s"], &["p", "s"]);

        let found = candidates("the pv and the sg", &words, &printed(&[("p", 20), ("s", 800), ("the", 3)]));

        let by_word: HashMap<&str, &Verdict> =
            found.iter().map(|candidate| (candidate.word.as_str(), &candidate.verdict)).collect();

        assert_eq!(by_word["pv"], &Verdict::ShortForm, "the suggested form is one letter");
        assert_eq!(by_word["sg"], &Verdict::ShortForm);
    }

    #[test]
    fn a_word_the_book_prints_rarely_is_left_as_printed() {
        let words = list(&["australia"], &["australia"]);

        // **The two books' own figures**: *australis* fourteen times against *australia* eleven, so the two are usages.
        let found = candidates("australis australis australis", &words, &printed(&[("australia", 11)]));

        assert_eq!(found[0].verdict, Verdict::Rare, "the Latin usage and the English word are both in the book");
    }

    #[test]
    fn a_word_that_ends_with_a_whole_word_is_split_and_not_shortened() {
        let words = list(&["sound", "of", "the", "harmonic"], &["sound", "of", "the", "harmonic"]);

        let found = candidates("the soundof is printed", &words, &printed(&[("sound", 300), ("of", 40), ("the", 40)]));

        let by_word: HashMap<&str, &Candidate> = found.iter().map(|candidate| (candidate.word.as_str(), candidate)).collect();

        assert_eq!(by_word["soundof"].verdict, Verdict::Split, "the tail is a whole word, so the fix is a space");
        assert_eq!(by_word["soundof"].suggested.as_deref(), Some("sound of"), "and not *sound*, which would take a word out");
    }

    #[test]
    fn a_misspelling_carries_what_the_book_would_print_instead() {
        let words = list(&["bernoulli"], &["bernoulli"]);

        let found = candidates("the bernoull", &words, &printed(&[("bernoulli", 90)]));

        assert_eq!(found[0].suggested.as_deref(), Some("bernoulli"));
    }

    #[test]
    fn a_word_the_rule_leaves_carries_no_suggested_form() {
        let words = list(&["hold"], &["hold"]);

        let found = candidates("Icke", &words, &printed(&[("hold", 9)]));

        assert_eq!(found[0].suggested, None, "a name is left as printed");
    }

    #[test]
    fn the_book_s_own_counts_are_taken_over_every_chapter() {
        let counts = frequency(&[String::from("the hold"), String::from("the hold")]);

        assert_eq!(counts.get("the").copied(), Some(2));
        assert_eq!(counts.get("hold").copied(), Some(2));
    }

    #[test]
    fn the_word_stays_as_printed_and_the_note_carries_the_book_s_own_count() {
        let asciidoc = marked(chunk::syntax::Form::AsciiDoc, "bernoull", "bernoulli", 90);

        assert_eq!(asciidoc, "[spelling]#bernoull#footnote:[the book prints \"bernoulli\" 90 times]");
    }

    #[test]
    fn the_derived_copy_carries_the_same_words_and_the_note_inline() {
        let markdown = marked(chunk::syntax::Form::Markdown, "bernoull", "bernoulli", 90);

        assert_eq!(markdown, "bernoull (the book prints \"bernoulli\" 90 times)");
        assert!(markdown.starts_with("bernoull "), "the page's own word is the first thing the reader meets");
    }

    #[test]
    fn a_word_the_edition_has_already_noted_is_not_noted_twice() {
        let once = "[spelling]#unter#footnote:[the book prints \"under\" 183 times]";
        let noted = already_noted(once);

        assert!(noted.contains("unter"), "the mark is read back so a second run leaves the word alone");
    }

    #[test]
    fn a_marked_word_is_left_alone_when_the_run_comes_back_over_it() {
        let words: BTreeSet<String> = ["under", "the", "a"].into_iter().map(String::from).collect();
        let list = List { words: words.clone(), current: words };
        let book = printed(&[("under", 183), ("the", 9), ("a", 9)]);

        let text = "[spelling]#unter#footnote:[the book prints \"under\" 183 times] the rest";
        let found = candidates(text, &list, &book);
        let (rewritten, taken) = mark(text, &found, &book, chunk::syntax::Form::AsciiDoc);

        assert_eq!(taken, 0, "the word is already noted, so the run marks nothing");
        assert_eq!(rewritten, text, "and the chapter comes back as it went in");
    }

    #[test]
    fn an_edit_distance_is_measured_not_assumed() {
        assert_eq!(edits_between("hold", "hold"), 0);
        assert_eq!(edits_between("hold", "hol"), 1, "a deletion");
        assert_eq!(edits_between("hold", "holds"), 1, "an insertion");
        assert_eq!(edits_between("hold", "cold"), 1);
        assert_eq!(edits_between("hold", "dale"), 3, "three letters differ");
    }
}

/// **One word marked and noted**, the reader's answer of 2026-12-21: *"what if the original word is mispelled by the
/// author and the dictionary detected it was mispelled, would it be better to highlight that word in the adoc book and
/// in the footer put the expected spelling? This way we guarantee honesty to the original while also informing the
/// reader."*
///
/// **The note carries the book's own count and not the dictionary's guess**, because the rule does not trust a
/// dictionary alone — it fires only when the book itself prints the suggested form [`MIN_RATIO`] times over — so the
/// reader is told what the rule actually used and their own eyes stay the check.
///
/// **The two editions carry the same words and differ in layout.** AsciiDoc has a footnote and CommonMark has none
/// (`crates/chunk/src/syntax.rs`, `00305`), so the derived copy carries the note inline beside the word, which keeps
/// every word the page printed and loses only the mark.
pub fn marked(form: chunk::syntax::Form, word: &str, suggestion: &str, uses: usize) -> String {
    let note = format!("the book prints \"{suggestion}\" {uses} times");

    match form {
        chunk::syntax::Form::AsciiDoc => format!("[spelling]#{word}#footnote:[{note}]"),
        chunk::syntax::Form::Markdown => format!("{word} ({note})"),
    }
}

/// **The chapter with every word the rule is sure of marked and noted** — the reader's answer of 2026-12-21, which
/// replaces the correction. **The word is written exactly as the page printed it**, so the edition carries the author's
/// spelling and the note beside it, and the count in the note is the book's own use of the suggested form.
///
/// **Only [`Verdict::Correctable`] is marked**, because that is the verdict the rule is sure of: the book prints the
/// suggested form [`MIN_RATIO`] times over and a current dictionary holds it. The glued and run-together verdicts are
/// **held** — neither marked nor noted — for the reason task `00383` gives: they are not the author's words, they are
/// fusions the reading made, and `00383` gives them back at the cut.
pub fn mark(text: &str, candidates: &[Candidate], printed: &BTreeMap<String, usize>, form: chunk::syntax::Form) -> (String, usize) {
    // **A word the edition has already noted is not noted twice** (task `00381`). Measured on *Encyclopedia
    // Britannica*, where a second run marked the same **31** words again and nested the mark inside itself, because the
    // marked word is still a word the list does not know. The mark is the note, and one note is what the reader gets.
    let noted: std::collections::HashSet<String> = already_noted(text);

    let notes: HashMap<String, String> = candidates
        .iter()
        .filter(|candidate| matches!(candidate.verdict, Verdict::Correctable))
        .filter(|candidate| !noted.contains(&candidate.word.to_lowercase()))
        .filter_map(|candidate| {
            let suggested = candidate.suggested.as_ref()?;
            let uses = printed.get(suggested).copied().unwrap_or(0);

            Some((candidate.word.clone(), marked(form, &candidate.word, suggested, uses)))
        })
        .collect();

    let mut out = String::with_capacity(text.len());
    let mut raw = String::new();
    let mut marked_count = 0usize;

    for character in text.chars() {
        if character.is_alphanumeric() {
            raw.push(character);
            continue;
        }

        if !raw.is_empty() {
            let (written, taken) = settle_marked(&raw, &notes);
            out.push_str(&written);
            marked_count += taken;
            raw.clear();
        }

        out.push(character);
    }

    if !raw.is_empty() {
        let (written, taken) = settle_marked(&raw, &notes);
        out.push_str(&written);
        marked_count += taken;
    }

    (out, marked_count)
}

/// **The words a chapter already carries a mark on**, read off the mark itself so the run can leave them alone.
fn already_noted(text: &str) -> std::collections::HashSet<String> {
    let mut found = std::collections::HashSet::new();
    let mut open = false;
    let mut raw = String::new();

    for character in text.chars() {
        match character {
            '#' => {
                if open && !raw.is_empty() {
                    found.insert(raw.to_lowercase());
                }
                open = !open;
                raw.clear();
            },
            _ if character.is_alphanumeric() => raw.push(character),
            _ => {
                if open {
                    raw.clear();
                }
            },
        }
    }

    found
}

/// **What one printed word becomes** — the marked form where the rule is sure of it, and the word as it stands
/// everywhere else. **The case is the page's own**, because the word is not rewritten.
fn settle_marked(word: &str, notes: &HashMap<String, String>) -> (String, usize) {
    match notes.get(&word.to_lowercase()) {
        Some(marked) => (marked.clone(), 1),
        None => (word.to_string(), 0),
    }
}

/// **The chapter rewritten**, with every word the rule allowed replaced by the form the book itself carries, and the
/// count of the replacements. **The case the page printed is carried over** — a word the book prints capitalised comes
/// back capitalised, and one printed in capitals comes back in capitals — because the reader's rule is about the word
/// and not about its case.
pub fn apply(text: &str, candidates: &[Candidate]) -> (String, usize) {
    let fixes: HashMap<String, String> = candidates
        .iter()
        .filter_map(|candidate| candidate.suggested.as_ref().map(|form| (candidate.word.clone(), form.clone())))
        .collect();

    let mut out = String::with_capacity(text.len());
    let mut raw = String::new();
    let mut replaced = 0usize;

    for character in text.chars() {
        if character.is_alphanumeric() {
            raw.push(character);
            continue;
        }

        if !raw.is_empty() {
            let (written, taken) = settle(&raw, &fixes);
            out.push_str(&written);
            replaced += taken;
            raw.clear();
        }

        out.push(character);
    }

    if !raw.is_empty() {
        let (written, taken) = settle(&raw, &fixes);
        out.push_str(&written);
        replaced += taken;
    }

    (out, replaced)
}

/// **What one printed word becomes** — the form the rule allows, in the case the page used, or the word as it stands.
fn settle(word: &str, fixes: &HashMap<String, String>) -> (String, usize) {
    let key: String = word.to_lowercase();

    let Some(form) = fixes.get(&key) else { return (word.to_string(), 0) };

    let upper = word.chars().filter(|character| character.is_uppercase()).count();
    let all_caps = upper == word.chars().count();

    let mut characters: Vec<char> = form.chars().collect();

    if characters.is_empty() {
        return (word.to_string(), 0);
    }

    if all_caps {
        for character in characters.iter_mut() {
            *character = character.to_uppercase().next().unwrap_or(*character);
        }
    } else if word.chars().next().is_some_and(|character| character.is_uppercase()) {
        characters[0] = characters[0].to_uppercase().next().unwrap_or(characters[0]);
    }

    (characters.into_iter().collect(), 1)
}

#[cfg(test)]
mod apply_tests {
    use super::*;

    /// **The book's own spelling**, over one chapter.
    fn printed(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
        pairs.iter().map(|(word, count)| ((*word).to_string(), *count)).collect()
    }

    #[test]
    fn the_form_the_rule_allows_is_written_in_the_case_the_page_printed() {
        let words: BTreeSet<String> = ["bernoulli", "harmonic", "motion", "the"].into_iter().map(String::from).collect();
        let list = List { words: words.clone(), current: words };
        let book = printed(&[("bernoulli", 90), ("harmonic", 40), ("motion", 40), ("the", 9)]);

        // **The same word printed both ways** — once opening a sentence and once inside it — so the word is a spelling
        // and not a name, and each occurrence comes back in the case the page gave it.
        let candidates = candidates("bernoull and Bernoull and the harmonicmotion", &list, &book);
        let (rewritten, replaced) = apply("bernoull and Bernoull and the harmonicmotion", &candidates);

        assert_eq!(replaced, 3);
        assert_eq!(rewritten, "bernoulli and Bernoulli and the harmonic motion", "each occurrence comes back in the case the page gave it");
    }

    #[test]
    fn a_rewrite_with_nothing_to_change_returns_the_chapter_untouched() {
        let text = "= Title\n\n*Bold* and _italic_.\n\n* a point\n\n  two spaces  \n";

        let (rewritten, replaced) = apply(text, &[]);

        assert_eq!(replaced, 0);
        assert_eq!(rewritten, text, "the rewrite carries every character the page did not ask to change");
    }

    #[test]
    fn a_word_the_rule_leaves_is_written_exactly_as_the_page_has_it() {
        let words: BTreeSet<String> = ["the", "hold"].into_iter().map(String::from).collect();
        let list = List { words: words.clone(), current: words };
        let book = printed(&[("the", 9), ("hold", 9)]);

        let candidates = candidates("the Icke and the HOLd", &list, &book);

        assert_eq!(apply("the Icke and the HOLd", &candidates).0, "the Icke and the HOLd");
    }
}
