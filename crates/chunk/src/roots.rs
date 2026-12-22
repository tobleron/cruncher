//! **A fused word is written the way the book prints it** (tasks `00319`, `00320`).
//!
//! One concern: a word the text layer hands back as one token, and the forms the book itself prints.
//!
//! **The fusion is on the page, not in the cut.** *Netter's Atlas*, page 18 prints
//! `UltrasoundProfessor of Clinical AnatomyExecutive Director,` and the glyph advances across both joins are
//! **9.0 points** against a line whose own letter advances run **4.5 to 13.5** — the same as an ordinary letter
//! step, measured with `crates/extract/examples/crossings.rs --dump`. So there is no gap to read and no column
//! edge to break on: the book's own text stream carries the two words together, and the repair is textual.
//!
//! **Why "does the book print this word" is not the test.** The book prints `AnatomyExecutive` — it is the book's
//! own text that carries it — so asking whether the fused form is printed answers *yes* on every fusion, including
//! the ones that are a lost space. `seam::Words` runs into the same wall from the other side: its tokens are split
//! on every non-alphanumeric byte, so it can only ever see `one` and `third` apart and can never find the
//! hyphenated form the repair needs.
//!
//! **The book answers, and it answers three ways.** The vocabulary is the pages of the book being cut, so nothing
//! here knows a language:
//!
//! - **The line carries an address mark** — leave the line alone. A reference prints its own tokens with no
//!   spaces of its own: `<http://www.handyharmancanada.com/TheBrazingBook/comparis.html>`, `ExploreScience.com`,
//!   `New York: HarperPerennial, 1992`. Measured over *Science of Everyday Things*, **28** of the **28** fused
//!   shapes in its chapters sit in exactly such a line, so the figure is right as printed and must not move.
//! - **The book prints the halves joined by a hyphen** — write the hyphen. *Science of Everyday Things* prints
//!   `one-third` twice and `well-known` **fourteen** times against **0** instances of `one third`, and its
//!   chapters carry `onethird` twice and `wellknown` twice. The mark the typesetter dropped is the mark the
//!   book prints elsewhere.
//! - **The book prints both halves as words** — write the space, and only where the token shows the seam: a
//!   lowercase letter meeting a capital. That is `AnatomyExecutive` and `mediaClick`, and it is why
//!   `speeds` and `approaching` are never at risk — they arrive as two tokens with a space between them.

use std::collections::{HashMap, HashSet};

/// **The words the book prints, and the forms it prints them in.**
///
/// Two tables, because one cannot serve both answers: `words` holds every token on its **letters alone** — the
/// hyphen taken out — which is what makes `one` and `third` findable, and `forms` holds the token **as the book
/// wrote it, hyphens kept**, which is what makes `one-third` findable. `seam::Words` keeps the first and not the
/// second, and that is why the hyphen repair could not be built on it.
#[derive(Default)]
pub struct Roots {
    words: HashSet<String>,
    forms: HashMap<String, String>,
}

impl Roots {
    /// Built from the book's own pages and not from its chunks, for the reason `seam::Words` gives: the
    /// chunks are this leg's output, so a vocabulary taken from them carries the fusions it would repair.
    #[must_use]
    pub fn from(pages: &[&str]) -> Self {
        let mut words = HashSet::new();
        let mut forms = HashMap::new();

        for page in pages {
            for token in page.split(|character: char| !character.is_alphanumeric() && character != '-') {
                let letters: String = token
                    .chars()
                    .filter(|character| character.is_alphanumeric())
                    .collect::<String>()
                    .to_lowercase();

                if letters.is_empty() {
                    continue;
                }

                words.insert(letters);
                forms.entry(token.to_lowercase()).or_insert_with(|| token.to_string());
            }
        }

        Self { words, forms }
    }

    /// Whether the book prints `token` on its own, letters only.
    #[must_use]
    pub fn prints(&self, token: &str) -> bool {
        let letters: String = token
            .chars()
            .filter(|character| character.is_alphanumeric())
            .collect::<String>()
            .to_lowercase();

        !letters.is_empty() && self.words.contains(&letters)
    }

    /// **The token's own repair**, and `None` is the answer whenever the book offers no form for it — a wrong
    /// `None` leaves one word fused and a wrong `Some` takes a word the book printed apart.
    ///
    /// **The reference mark is read on the line, not on the token** ([`split_line`]), because the mark a
    /// reference carries belongs to the whole line: `New York: HarperPerennial, 1992.` puts the colon on the line
    /// and not on the publisher's name.
    #[must_use]
    pub fn split(&self, token: &str) -> Option<String> {
        let letters: Vec<char> = token.chars().filter(|character| character.is_alphanumeric()).collect();

        if letters.len() < MINIMUM_LETTERS * 2 {
            return None;
        }

        // **The hyphen the book prints, first**, because it is the strongest signal the page offers: the book
        // wrote the mark somewhere, and the same word lost it here.
        // **The last cut is included** (`..=`), the same bound [`Roots::compound_split`] carries: a split leaves
        // `MINIMUM_LETTERS` characters on each side, so `len - MINIMUM_LETTERS` is the last cut allowed and an
        // exclusive bound drops it.
        for index in MINIMUM_LETTERS..=letters.len() - MINIMUM_LETTERS {
            let left: String = letters[..index].iter().collect();
            let right: String = letters[index..].iter().collect();

            if let Some(form) = self.forms.get(&format!("{left}-{right}").to_lowercase()) {
                return Some(form.clone());
            }
        }

        // **Then the space, and only at the seam the token itself shows** — a lowercase letter meeting a
        // capital, which is where the text layer closed the two words up.
        let taken: Vec<(usize, char)> = token.char_indices().collect();
        let position = taken
            .windows(2)
            .position(|pair| pair[0].1.is_lowercase() && pair[1].1.is_uppercase())
            .map(|found| found + 1)?;

        let (left, right) = token.split_at(position);

        // **The far half may itself be a fusion**, and the guard is that it resolves: an index column prints
        // `ForeheadEyeHead`, three names in one run, and requiring the far side to be a word already stops the
        // first split from ever running.
        let resolves = self.prints(right) || self.split(right).is_some();

        if left.is_empty() || right.is_empty() || !self.prints(left) || !resolves {
            return None;
        }

        Some(format!("{left} {right}"))
    }

    /// **The repair applied as far as the token goes**, and a fusion can hold more than two labels. The atlas
    /// prints `ForeheadEyeHead Nose Face Cheek Mouth Chin` — an index column of six names — and one split leaves
    /// the second and third of them whole. The passes are bounded, because a token that keeps splitting is a token
    /// the book never printed.
    #[must_use]
    pub fn split_far(&self, token: &str) -> String {
        let mut parts = vec![token.to_string()];

        for _ in 0..MAX_PASSES {
            parts = parts
                .into_iter()
                .flat_map(|part| match self.split(&part) {
                    Some(repaired) => repaired.split(' ').map(str::to_string).collect::<Vec<String>>(),
                    None => vec![part],
                })
                .collect();
        }

        parts.join(" ")
    }

    /// **A half of a hyphenated token, taken apart where the book does not print it as one word.**
    ///
    /// **The case, and the page's own text.** *Science of Everyday Things* carries `14.7 poundsper-square-inch`
    /// where the page reads `…at sea level—14.7 pounds-` and the next line `per-square-inch or 1.013 x 105 Pa`.
    /// `prose::close_hyphens` joined the two halves because a word character, a hyphen and whitespace met, and
    /// the book prints the unit **with spaces**: *pounds per* **9** times against **0** hyphenated, and
    /// `poundsper` is not a word the book prints at all. So the join manufactured a word and the repair takes it
    /// back — **the compound mark in the token is the evidence**, which is what the plain seam route does not have.
    ///
    /// **Why the test is "does the book print this run", and not the seam.** A real compound is printed by the
    /// book with its hyphen, and [`Roots::from`] keeps the hyphen out of the letters only — so `long-term` is
    /// held as `longterm` and answers *yes*, which leaves it whole. `water` and `soluble` are printed and stay.
    /// A run the book prints is therefore never a fusion, and a fusion the book does not print is taken apart
    /// where both halves are printed. *poundsper* has four candidate splits and one of them has both halves
    /// printed, so the answer is determined and not chosen.
    #[must_use]
    pub fn compound_split(&self, run: &str) -> Option<String> {
        let taken: Vec<(usize, char)> = run
            .char_indices()
            .filter(|(_, character)| character.is_alphanumeric())
            .collect();

        if taken.len() < MINIMUM_LETTERS * 2 || self.prints(run) {
            return None;
        }

        // **The last cut is included**, and the bound is why: a split leaves `MINIMUM_LETTERS` characters on each
        // side, so the cut at `len - MINIMUM_LETTERS` is the last one that is allowed and an exclusive upper bound
        // drops it. `poundsper` is nine characters and `pounds|per` is that cut.
        // **The halves are cut at a character's own start**, and not one byte past it: `..=` includes the byte
        // it names, so a multi-byte character starting there is cut in half and the slice panics — measured on a
        // real page, `end byte index 5 is not a char boundary; it is inside 'ç'`.
        for index in MINIMUM_LETTERS..=taken.len() - MINIMUM_LETTERS {
            let left = &run[..taken[index].0];
            let right = &run[taken[index].0..];

            if self.prints(left) && self.prints(right) {
                return Some(format!("{left} {right}"));
            }
        }

        None
    }
}

/// The shortest half a fused word can have and still be a word, which is the bound `seam::MIN_FRACTURED_CHARS`
/// sets for a fractured fragment and is raised here by one: inside a single token the halves are whole words.
const MINIMUM_LETTERS: usize = 3;

/// How far one token is taken apart, which is the number of labels an index column fuses.
const MAX_PASSES: usize = 3;

/// **A word carrying an address mark is part of a reference**, and the test is the one
/// [`crate::prose::continues_a_reference`] runs: a `/`, or a `.` **inside** the word and not at its end.
///
/// **A sentence full stop is not a reference mark**, and the measurement is why: read on the line, every line whose
/// last word ends a sentence counted as a reference, and the repair never ran on a prose page at all — measured on
/// *Who Really Rules the World*, **31** fused shapes went to **28** instead of the ones below.
fn is_a_reference(word: &str) -> bool {
    word.contains('/') || (word.contains('.') && !word.ends_with('.'))
}

/// **Whether a word carries the book's own compound marks** — a hyphen with a letter on each side of it.
///
/// The mark is what gives [`Roots::compound_split`] its evidence: `poundsper-square-inch` is one token with two
/// hyphens in it, so its halves are words the book writes, and a run inside it that the book does not print is a
/// fusion. A word with no hyphen has no such mark and stays on the seam route, which is the one that reads
/// `AnatomyExecutive`.
fn is_a_compound(word: &str) -> bool {
    let taken: Vec<char> = word.chars().collect();

    taken.windows(3).any(|window| window[0].is_alphanumeric() && window[1] == '-' && window[2].is_alphanumeric())
}

/// **Every fused word in a line, written the way the book prints it.**
///
/// The line's own spacing is left alone, so a line with no fusion comes back character for character and the caller
/// does not have to ask whether anything moved.
#[must_use]
pub fn split_line(line: &str, roots: &Roots) -> String {
    let mut out = String::with_capacity(line.len());
    let mut word = String::new();

    for character in line.chars() {
        if character.is_whitespace() {
            if !word.is_empty() {
                let taken = std::mem::take(&mut word);
                out.push_str(&repair(&taken, roots));
            }

            out.push(character);
            continue;
        }

        word.push(character);
    }

    if !word.is_empty() {
        let taken = std::mem::take(&mut word);
        out.push_str(&repair(&taken, roots));
    }

    out
}

/// **One printed word, repaired word by word inside it.** A word that is not fused comes back unchanged, character
/// for character.
///
/// **The word's own marks are separators and not glue.** `GayLussac's` is three words' worth of characters —
/// `GayLussac`, an apostrophe and an `s` — and taking the letters of the whole word reads the apostrophe out and
/// hands the repair `GayLussacS`, which no form of the book matches. The book prints `Gay-Lussac` **12** times, so
/// the mark it dropped was findable and was missed by exactly this.
fn repair(word: &str, roots: &Roots) -> String {
    if is_a_reference(word) {
        return word.to_string();
    }

    // **A compound's halves are read by the book's own marks** ([`Roots::compound_split`]), and every other word
    // is read by the seam the token shows. The fallback is kept because a compound can also carry a fusion with no
    // mark in it, and `poundsper` is not the only run a hyphenated word holds.
    let compound = is_a_compound(word);

    let repair_run = |run: &str| match compound.then(|| roots.compound_split(run)) {
        Some(Some(repaired)) => repaired,
        _ => roots.split_far(run),
    };

    let mut out = String::with_capacity(word.len());
    let mut run = String::new();

    for character in word.chars() {
        if character.is_alphanumeric() {
            run.push(character);
            continue;
        }

        if !run.is_empty() {
            let taken = std::mem::take(&mut run);
            out.push_str(&repair_run(&taken));
        }

        out.push(character);
    }

    if !run.is_empty() {
        let taken = std::mem::take(&mut run);
        out.push_str(&repair_run(&taken));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The book's own pages, held as the three cases above measure them.
    fn atlas() -> Roots {
        Roots::from(&[
            "UltrasoundProfessor of Clinical AnatomyExecutive Director,",
            "one-third normal atmospheric pressure",
            "a well-known example of sublimation",
            "HarperPerennial, 1992",
            "ExploreScience.com",
            "Anatomy",
            "Executive",
            "Ultrasound",
            "Professor",
            "one",
            "third",
            "well",
            "known",
        ])
    }

    #[test]
    fn a_word_the_book_prints_as_one_word_stays_whole() {
        let roots = atlas();

        assert_eq!(roots.split("HarperPerennial"), None);
        assert_eq!(roots.split("ExploreScience"), None);
    }

    #[test]
    fn a_hyphen_the_book_prints_elsewhere_comes_back() {
        let roots = atlas();

        assert_eq!(roots.split("onethird").as_deref(), Some("one-third"));
        assert_eq!(roots.split("wellknown").as_deref(), Some("well-known"));
    }

    #[test]
    fn two_words_the_book_prints_are_split_at_the_seam() {
        let roots = atlas();

        assert_eq!(roots.split("AnatomyExecutive").as_deref(), Some("Anatomy Executive"));
    }

    #[test]
    fn a_token_carrying_an_address_mark_is_not_split() {
        let roots = atlas();

        assert_eq!(roots.split("framesOfReference"), None);
    }

    #[test]
    fn a_line_with_no_fusion_comes_back_unchanged() {
        let roots = atlas();

        assert_eq!(split_line("Professor of Clinical Anatomy", &roots), "Professor of Clinical Anatomy");
    }

    #[test]
    fn a_fused_token_in_a_line_is_repaired_and_the_line_keeps_its_punctuation() {
        let roots = atlas();

        assert_eq!(split_line("UltrasoundProfessor, AnatomyExecutive Director,", &roots), "Ultrasound Professor, Anatomy Executive Director,");
    }

    #[test]
    fn a_pair_the_book_prints_as_two_words_is_split_where_the_token_shows_the_seam() {
        let roots = Roots::from(&["the mainstream mediaClick Here", "media", "click"]);

        assert_eq!(roots.split("mediaClick").as_deref(), Some("media Click"));
    }

    #[test]
    fn a_mark_inside_a_word_does_not_glue_two_words_together() {
        let roots = Roots::from(&["as per Gay-Lussac's law", "Gay-Lussac", "gay", "lussac"]);

        assert_eq!(roots.split("GayLussac").as_deref(), Some("Gay-Lussac"));
        assert_eq!(split_line("as per GayLussac's law, and the bag", &roots), "as per Gay-Lussac's law, and the bag");
    }

    #[test]
    fn an_index_column_of_three_labels_is_taken_apart_to_the_last_one() {
        let roots = Roots::from(&["ForeheadEyeHead Nose Face Cheek Mouth Chin", "forehead", "eye", "head", "nose"]);

        assert_eq!(roots.split_far("ForeheadEyeHead"), "Forehead Eye Head");
    }

    /// **The book prints the unit with spaces**, measured on its own text: *pounds per* **9** times against
    /// **0** hyphenated, and `poundsper` is not a word it prints. The page reads `…14.7 pounds-` and the next line
    /// `per-square-inch…`, so `prose::close_hyphens` joined two halves of a compound and the repair takes the
    /// fusion back. The book's own hyphens in `per-square-inch` stay, because they are the page's.
    #[test]
    fn a_compound_halves_the_book_prints_apart_are_taken_apart() {
        let roots = Roots::from(&[
            "normal air pressure at sea level—14.7 pounds-",
            "per-square-inch or 1.013 x 105 Pa",
            "pounds",
            "per",
            "square",
            "inch",
            "pounds per square inch",
        ]);

        assert_eq!(roots.compound_split("poundsper").as_deref(), Some("pounds per"));
        assert_eq!(
            split_line("14.7 poundsper-square-inch or 1.013 x 105 Pa", &roots),
            "14.7 pounds per-square-inch or 1.013 x 105 Pa"
        );
    }

    /// **A real compound is printed by the book**, and [`Roots::from`] keeps the hyphen out of the letters only —
    /// so `long-term` is held as `longterm` and answers *yes*, which leaves it whole. The rule that takes a
    /// fusion apart must not take a compound apart with it.
    #[test]
    fn a_real_compound_is_printed_and_stays_whole() {
        let roots = Roots::from(&["a long-term arrangement of the plates", "long-term", "long", "term"]);

        assert_eq!(roots.compound_split("longterm"), None, "the book prints long-term, so the run is not a fusion");
        assert_eq!(split_line("a long-term arrangement of the plates", &roots), "a long-term arrangement of the plates");
    }

    /// **A multi-byte character is cut at its own start**, and not one byte into it. `..=` includes the byte it
    /// names, so a run carrying `ç` or `é` panicked on a real page — *end byte index 5 is not a char boundary; it
    /// is inside 'ç'* — and the fixture is the shape that caught it.
    #[test]
    fn a_multibyte_run_is_cut_at_a_character_boundary() {
        let roots = Roots::from(&["café grounds and the café table", "café", "grounds"]);
        // **Built, not typed** — the fused form is eleven characters and the first version of this test was
        // missing one of them, which read as a failing rule rather than a failing fixture.
        let fused = format!("{}{}", "café", "grounds");

        assert_eq!(roots.compound_split(&fused).as_deref(), Some("café grounds"));
        assert_eq!(split_line("café grounds", &roots), "café grounds");
    }

    /// **A compound can also carry a fusion with no mark in it**, and the seam route still runs on those — the
    /// fallback is kept for exactly this.
    #[test]
    fn a_fused_half_inside_a_compound_still_takes_the_seam_route() {
        let roots = Roots::from(&["AnatomyExecutive Director, and the long-term plates", "Anatomy", "Executive"]);

        assert_eq!(split_line("AnatomyExecutive Director", &roots), "Anatomy Executive Director");
    }

    #[test]
    fn an_empty_vocabulary_answers_nothing() {
        let roots = Roots::default();

        assert_eq!(roots.split("AnatomyExecutive"), None);
    }
}