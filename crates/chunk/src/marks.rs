//! The marks the text reader leaves behind, repaired by the program and not by the model (task `00367`).
//!
//! One concern: **a doubled underscore inside a word is the seam of a styled run, and the two halves join.**
//!
//! **The measurement is why this is not the model's work.** Over the whole book the scan raises **619** flagged lines,
//! and **356** of them are `broken-mark` — `_W__inters._`, `_N__ational`, `Aeron__autics`, `_Forces`. Every one is the
//! same artefact: the text layer splits a styled run at every size or weight change, so an emphasis that starts inside
//! a word arrives as two runs and the mark between them is left standing. The repair is arithmetic on the characters,
//! it is the same on every line, and it needs no reading of a page.
//!
//! **What is left to the model is the smaller half.** Of the remaining **263**, the `glued-digit` samples are
//! `base-10,` and `Q162.K678` — standards and catalogue numbers, correct as printed — and the `article-slip` samples
//! are `unique`, `hour.` and `x-axis,`. Those are the scan over-firing and not the book being wrong, which is a
//! count and not a repair.
//!
//! **The join is inside a word and nowhere else.** `A__B` becomes `AB`; two words joined by a space keep it, because
//! `Mark _Composition and` is two runs beside each other and not one word split in two.

/// **The seam a styled run leaves**, as the characters the text reader prints it.
const SEAM: &str = "__";

/// **Whether a word carries the seam** — two underscores with no space between them.
///
/// A space makes the two runs neighbours and not one word, so `Mark _Composition` carries neither half.
#[must_use]
pub fn carries_the_seam(word: &str) -> bool {
    word.contains(SEAM) && !word.contains([' ', '\t'])
}

/// **The word with the seam joined out**, and `None` where the word carries none.
///
/// The result is the two halves written together, which is what the page prints — `Aeron__autics` is one word on the
/// page and the chapter carries it as two runs.
#[must_use]
pub fn join(word: &str) -> Option<String> {
    carries_the_seam(word).then(|| word.replace(SEAM, ""))
}

/// **The whole line with every seam joined out**, and the number of seams it carried.
///
/// A line carries more than one, and the page's own copy is read once, so the line is repaired in one pass rather
/// than one word at a time. `0` where the line carries none, which is the fact a caller branches on.
#[must_use]
pub fn join_line(line: &str) -> (String, usize) {
    let mut carried = 0;
    let mut out = String::with_capacity(line.len());
    let mut word = String::new();

    // **A word is what runs between spaces**, so the seam is only joined where both halves sit in one word.
    for character in line.chars() {
        if character == ' ' || character == '\t' {
            out.push_str(&join(&word).unwrap_or(word.clone()));
            carried += usize::from(join(&word).is_some());
            word.clear();
            out.push(character);
            continue;
        }

        word.push(character);
    }

    out.push_str(&join(&word).unwrap_or(word.clone()));
    carried += usize::from(join(&word).is_some());

    (out, carried)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seam_inside_a_word_is_joined_and_the_page_reads_it_as_one_word() {
        // The four the whole book's own scan raised.
        assert_eq!(join("_W__inters._").as_deref(), Some("_Winters._"));
        assert_eq!(join("_N__ational").as_deref(), Some("_National"));
        assert_eq!(join("Aeron__autics").as_deref(), Some("Aeronautics"));
        assert_eq!(join("_Forces").as_deref(), None, "one mark is not a seam");
    }

    #[test]
    fn two_runs_beside_each_other_are_not_one_word_split_in_two() {
        assert_eq!(join("Mark _Composition").as_deref(), None, "a space makes them neighbours");
        assert_eq!(join("the mass is 5 kg/m^3^").as_deref(), None, "a clean word carries no seam");
        assert!(carries_the_seam("A__B"), "the seam is two underscores with nothing between");
        assert!(!carries_the_seam("A _ B"), "spaced marks are not the seam");
    }

    #[test]
    fn a_line_is_repaired_in_one_pass_and_counts_what_it_carried() {
        let (line, carried) = join_line("Aeron__autics and _N__ational Aeron__autics");

        assert_eq!(line, "Aeronautics and _National Aeronautics");
        assert_eq!(carried, 3, "every seam on the line is counted");

        let (clean, none) = join_line("The mass is 5 kg/m^3^.");
        assert_eq!(clean, "The mass is 5 kg/m^3^.");
        assert_eq!(none, 0, "a clean line carries none and answers zero");
    }
}
