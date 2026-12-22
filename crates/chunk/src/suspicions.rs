//! The words of a chapter that do not seem to be where they are (task `00367`).
//!
//! One concern: **the count of the defects, and their addresses** — nothing else. The reader, 2026-12-20: *"Glued
//! and split words will be fixed by the model not deterministically because the current programmatic repairs are
//! already at peak, any more changes to the rules will break existing fixes so far as our tests show."* So the
//! program raises a suspicion and the model repairs it, and the chapter file keeps the book's own marks and no
//! highlight of any kind.
//!
//! **This module is the one home of the rules**, moved out of `crates/publish/examples/suspicion.rs` so the route
//! that repairs a chapter and the instrument that reports one cannot drift about what counts. The example's
//! measurements are recorded in [`scan`] and in the task file, and the rules are unchanged by the move.
//!
//! **Four rules, and two were dropped on a measurement.** Over the assembled book the earlier version marked
//! **17 246** words and **232** on a chapter already clean, and the commonest of those were `The`, `This`, `object`
//! and `Earth` — the mark rule flagged every legitimate `kg/m^3^`. A reader routed by those marks was being pointed
//! at clean text, so *"a capitalised word after a lowercase word"* and *"a word carrying any mark"* are gone. On a
//! chapter cut correctly the count fell **232 → 86**.
//!
//! The four that remain:
//!
//! 1. `lowercase-start` — a word beginning lowercase where a paragraph opens;
//! 2. `broken-mark` — a word carrying `__`, or a `*` / `_` that is unpaired on its line;
//! 3. `glued-digit` — a word ending in a digit whose first character is a letter (`m2`, `kg/m3`);
//! 4. `article-slip` — `a` before a vowel, `an` before a consonant. The first writing had both ways round, which is
//!    why it marked `an astronomer` and `a planet`.

/// **Whether a lowercase line opens a paragraph**, which is the fact [`suspicions`] needs to tell a paragraph's
/// opening from a wrapped line.
///
/// **The measurement is why, and it is on both books.** `lowercase-start` is **89** of Science's **619** flagged lines
/// and **93** of Britannica's **320**, and the samples are `prices`, `so`, `use`, `another`, `likewise,` — every one a
/// **continuation line** of a paragraph the page wrapped, which starts lowercase because the sentence did. A line that
/// opens a paragraph follows a full stop or opens the page, and those are the only two places a lowercase opening is
/// the book's own defect.
#[must_use]
fn opens(before: Option<&str>) -> bool {
    match before.map(str::trim) {
        // **A blank line above is a paragraph opening**, which is how the chapter carries one.
        None => true,
        Some(previous) => previous.trim().is_empty() || previous.ends_with(['.', '?', '!']),
    }
}

/// The rules, in the order the scan reports them, kebab-case and stable across runs.
pub const RULES: [&str; 4] = ["lowercase-start", "broken-mark", "glued-digit", "article-slip"];

/// One suspicion, at the position it was read from.
///
/// The position is the reason this is a side-car and not a mark: a repair has to open the file at the word, and an
/// inline highlight would write into the chapter the archive holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suspect {
    /// The 1-based line of the chapter.
    pub line: usize,
    /// The 1-based character offset of the word in its line, so a reader can open the file at it.
    pub column: usize,
    /// Which rule fired. One of [`RULES`].
    pub rule: &'static str,
    /// The word as the chapter prints it, marks and punctuation included.
    pub word: String,
}

/// Every suspicion in a chapter, in reading order.
#[must_use]
pub fn scan(text: &str) -> Vec<Suspect> {
    let mut found: Vec<Suspect> = Vec::new();

    for (index, line) in text.lines().enumerate() {
        // **The chapter's own machinery is not the book's text**, for the reason [`machinery`] gives: the front
        // matter's first run raised **64** suspicions and every one of the first twenty was an `xref:` line.
        if machinery(line) {
            continue;
        }

        for suspicion in suspicions(line, text.lines().take(index).last()) {
            found.push(Suspect { line: index + 1, column: suspicion.column, rule: suspicion.rule, word: suspicion.word });
        }
    }

    found
}

/// **One suspicion per line**, keeping the first the scan raised on it.
///
/// **The measurement is why, and it is the run's own cost.** The whole book raises **589** suspicions over **227**
/// distinct lines, because a line with an unpaired mark raises one for every word carrying it — so the repair route
/// was making **589** model calls where **185** were needed after the program took the 42 seam lines. One pass per
/// line is the same work and a third of the calls.
#[must_use]
pub fn one_per_line(suspects: &[Suspect]) -> Vec<Suspect> {
    let mut seen: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();

    suspects
        .iter()
        .filter(|suspect| seen.insert(suspect.line))
        .cloned()
        .collect()
}

/// **The marks a chapter carries as its own furniture**, and the words that open a line carrying one.
///
/// **The measurement is why, and it was the front matter.** Of the first twenty suspicions the scan raised on
/// `00000_Front matter.adoc`, **every one** was the chapter's own machinery: `xref:chapter-00000-introduction`
/// opening at column 3 and raising `lowercase-start`, `Reference,source-page=3]` raising `glued-digit`. None of those
/// lines is a line the book prints, so none of them can be repaired against a page, and each one cost a model call
/// that could only come back *the page prints it nowhere*.
///
/// **The line number is kept**, because the count is 1-based and [`super::restore::write_back`] writes back at the
/// line it came from — a skipped line is skipped and not renumbered.
const MACHINERY: [&str; 10] = ["=", "[[", "* ", "image::", "|", "xref:", "link:", "footnote:", "- xref:", "<"];

/// **Whether a line is the chapter's own machinery rather than the book's text.**
///
/// **A bare link is machinery too, and the measurement is why.** Chapter 4's `broken-mark` suspicions were the three
/// URLs under *Where to Learn More* — `<http://student.biology.arizona.edu/…>` — and a URL carries no mark the page
/// could correct, so each one cost a call that could only come back the same way.
///
/// **This covers only a line that opens on one.** An address further into the line was read as prose until
/// [`super::links::masked`] ran, and that is the half of the skip the reader asked for, 2026-12-21: *"the existing
/// rules should detect and skip links by default right?"* A line opening on `<` is skipped here; an address mid-line
/// is skipped by the mask, and the two together are the answer.
#[must_use]
pub fn machinery(line: &str) -> bool {
    let trimmed = line.trim_start();

    MACHINERY.iter().any(|mark| trimmed.starts_with(mark))
}

/// The side-car: one tab-separated row per suspicion, headed, and the counts per rule on the side.
///
/// The form is the one the reader approved on 2026-12-20 — *line, column, rule, word* — and it goes to a file and
/// not into the chapter, which is what makes the chapter clean.
#[must_use]
pub fn side_car(suspects: &[Suspect]) -> String {
    let mut out = String::from("line\tcolumn\trule\tword\n");
    for suspect in suspects {
        out.push_str(&format!("{}\t{}\t{}\t{}\n", suspect.line, suspect.column, suspect.rule, suspect.word));
    }
    out
}

/// How many suspicions each rule raised, over every rule in [`RULES`] including the empty ones.
///
/// A rule that raised nothing is reported at zero rather than dropped, because a rule that silently stops firing is
/// the failure this module would hide best.
#[must_use]
pub fn counts(suspects: &[Suspect]) -> Vec<(&'static str, usize)> {
    RULES.iter().map(|&rule| (rule, suspects.iter().filter(|s| s.rule == rule).count())).collect()
}

/// The words of one line that a rule fires on, in the order they appear.
#[must_use]
pub fn suspicions(line: &str, before: Option<&str>) -> Vec<Suspect> {
    // **An address is skipped by default**, and the reason is the reader's own question, 2026-12-21: *"the existing
    // rules should detect and skip links by default right?"* They did not — `MACHINERY` carries `<`, but a mark is
    // tested only at a line's opening, so an address mid-line was read as prose and every underscore in a host
    // counted as an unpaired mark. [`super::links::masked`] takes the addresses out at the **same length**, so the
    // columns below still point at the characters they did.
    let masked = crate::links::masked(line);
    let line = masked.as_str();
    let trimmed = line.trim_start();

    // Furniture, not prose: a heading, an anchor, a list marker, a figure or a footnote. A heading is set at a size
    // of its own, so a sentence starting lowercase under it is not a defect.
    let furniture = trimmed.starts_with('=')
        || trimmed.starts_with('[')
        || is_list_marker(trimmed)
        || trimmed.starts_with("image::")
        || trimmed.starts_with("footnote:");
    if furniture || trimmed.is_empty() {
        return Vec::new();
    }

    let unpaired_star = count_of(line, '*') % 2 == 1;
    let unpaired_underscore = count_of(line, '_') % 2 == 1;

    let mut found: Vec<Suspect> = Vec::new();
    let mut column = 1usize;
    let mut previous: Option<String> = None;

    for word in line.split(' ') {
        let bare = bare_word(word);
        let first = bare.chars().next();

        let rule = if bare.is_empty() {
            None
        } else if bare.contains("__") || (unpaired_star && bare.contains('*')) || (unpaired_underscore && bare.contains('_')) {
            Some("broken-mark")
        } else if bare.len() > 1
            && bare.chars().last().is_some_and(|c| c.is_ascii_digit())
            && first.is_some_and(|c| c.is_alphabetic())
            // **A set exponent is not a glued unit.** The chapter's own form for a cubic metre carries the `^` mark,
            // so `kg/m^3^` reads as an exponent and `kg/m3` as a digit run onto the unit. Measured: without this
            // carve-out the rule fired on every legitimate `kg/m^3^`, which is the same false positive the dropped
            // mark rule made — the reader's 2026-12-20 measurement of **232** on a clean chapter is what caught it.
            && !word.contains('^')
        {
            Some("glued-digit")
        } else if first.is_some_and(|c| c.is_alphabetic()) {
            let vowel = first.is_some_and(|c| "aeiouAEIOU".contains(c));
            // `a` before a vowel is the slip, and `an` before a consonant.
            let slip = match previous.as_deref() {
                Some("a") => vowel,
                Some("an") => !vowel,
                _ => false,
            };
            if slip {
                Some("article-slip")
            } else if previous.is_none() && first.is_some_and(|c| c.is_lowercase()) && opens(before) {
                Some("lowercase-start")
            } else {
                None
            }
        } else {
            None
        };

        if let Some(rule) = rule {
            found.push(Suspect { line: 0, column, rule, word: word.to_string() });
        }

        if !bare.is_empty() {
            previous = Some(bare);
        }
        // Advance by the word plus the space that follows it, so a column is the position a reader sees.
        column += word.chars().count() + 1;
    }

    found
}

/// A list marker is an asterisk followed by a space, and nothing else on the line is one.
fn is_list_marker(line: &str) -> bool {
    line.starts_with('*') && line.as_bytes().get(1) == Some(&b' ')
}

fn count_of(line: &str, target: char) -> usize {
    line.chars().filter(|c| *c == target).count()
}

/// The word without the punctuation around it, so a rule reads the word and not its edge. The AsciiDoc marks are
/// **kept**, because an unpaired one is a suspicion of its own.
fn bare_word(word: &str) -> String {
    word.trim_matches(|c: char| c.is_ascii_punctuation() && c != '*' && c != '_').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_glued_to_its_own_unit_is_a_suspicion_and_a_set_exponent_is_not() {
        let glued = suspicions("the mass is 5 kg/m3 of water", None);
        assert!(glued.iter().any(|s| s.rule == "glued-digit" && s.word == "kg/m3"), "got {glued:?}");

        // The chapter's own form raises nothing, which is the measurement the mark rule failed on.
        let set = suspicions("the density is kg/m^3^ and the mass is _M_ • _D_ / _t_^2^", None);
        assert!(set.iter().all(|s| s.rule != "glued-digit"), "got {set:?}");
    }

    #[test]
    fn a_paragraph_opening_lowercase_is_a_suspicion_and_a_mid_sentence_is_not() {
        assert!(suspicions("the volume of the cone is one-third", None).iter().any(|s| s.rule == "lowercase-start"));
        assert!(suspicions("It is one-third that of a cylinder", None).is_empty());
    }

    #[test]
    fn the_article_rule_fires_both_ways_round_and_only_on_the_wrong_one() {
        assert!(suspicions("a astronomer measured it", None).iter().any(|s| s.rule == "article-slip"));
        assert!(suspicions("an planet was weighed", None).iter().any(|s| s.rule == "article-slip"));
        assert!(suspicions("a planet was weighed", None).iter().all(|s| s.rule != "article-slip"));
        assert!(suspicions("an astronomer measured it", None).iter().all(|s| s.rule != "article-slip"));
    }

    #[test]
    fn an_unpaired_mark_is_a_suspicion_and_a_paired_one_is_not() {
        // Three marks on one line, so one of them is open: the reader's own defect, not a test's invention.
        assert!(suspicions("the _M_ and the D_", None).iter().any(|s| s.rule == "broken-mark"));
        assert!(suspicions("the _M_ and the _D_", None).iter().all(|s| s.rule != "broken-mark"));
        assert!(suspicions("the *steel* ship floated", None).iter().all(|s| s.rule != "broken-mark"));
    }

    #[test]
    fn furniture_is_not_prose_and_raises_nothing() {
        for line in ["= Kinematics and Dynamics", "== CONCEPT", "[[chapter-00003-x]]", "* item", "image::fig.png[]", "footnote:[note]"] {
            let raised = suspicions(line, None);
            assert!(raised.is_empty(), "{line:?} raised {raised:?}");
        }
    }

    #[test]
    fn a_scan_numbers_every_line_it_raises_on_and_the_side_car_heads_it() {
        let chapter = "= Title\n\nthe mass is 5 kg/m3\n\na planet was weighed\n";
        let suspects = scan(chapter);

        // Line 3 raises twice — the paragraph opening lowercase and the unit glued to its digit.
        assert_eq!(suspects.iter().map(|s| s.line).collect::<Vec<_>>(), vec![3, 3, 5], "the lines are 1-based");
        assert_eq!(
            suspects.iter().map(|s| s.column).collect::<Vec<_>>(),
            vec![1, 15, 1],
            "the column is the position a reader sees"
        );

        let car = side_car(&suspects);
        assert!(car.starts_with("line\tcolumn\trule\tword\n"), "the side-car is headed, got {car:?}");
        assert_eq!(car.lines().count(), suspects.len() + 1);
    }

    #[test]
    fn a_rule_that_raised_nothing_is_reported_at_zero_and_not_dropped() {
        let counted = counts(&scan("the mass is 5 kg/m3"));

        assert_eq!(counted.len(), RULES.len());
        assert!(counted.iter().any(|&(rule, count)| rule == "article-slip" && count == 0));
    }

    #[test]
    fn every_rule_the_scan_raises_on_is_named_in_the_list() {
        let raised: Vec<&str> = scan("the mass is 5 kg/m3 and a astronomer saw it").iter().map(|s| s.rule).collect();

        for rule in raised {
            assert!(RULES.contains(&rule), "{rule} is not a named rule");
        }
    }
}

#[cfg(test)]
mod machinery_tests {
    use super::*;

    #[test]
    fn the_chapters_own_lines_are_machinery_and_the_books_own_are_not() {
        assert!(machinery("- xref:chapter-00002[Frame of Reference,source-page=3]"), "a cross-reference is furniture");
        assert!(machinery("[[chapter-00000-contents]]"), "an anchor is furniture");
        assert!(machinery("= Front matter"), "a heading is furniture");
        assert!(machinery("|A SCHLAGER INFORMATION GROUP BOOK"), "a line block is furniture");
        assert!(!machinery("A SCHLAGER INFORMATION GROUP BOOK"), "the book's own line is text");
        assert!(!machinery("The mass is 5 kg/m3 of a body."), "prose is text");
    }

    #[test]
    fn the_front_matter_raises_the_books_own_lines_and_not_its_cross_references() {
        let chapter = "= Front matter\n\n- xref:chapter-00002[Frame\n\nA SCHLAGER INFORMATION GROUP BOOK\n";

        let raised = scan(chapter);
        let words: Vec<&str> = raised.iter().map(|suspect| suspect.word.as_str()).collect();

        assert!(!words.iter().any(|word| word.contains("xref")), "a cross-reference raises nothing, got {words:?}");
        assert!(raised.iter().all(|suspect| suspect.line > 1), "the heading is skipped and the lines keep their numbers");
    }
}

#[cfg(test)]
mod one_per_line_tests {
    use super::*;

    fn suspect(line: usize, rule: &'static str, word: &str) -> Suspect {
        Suspect { line, column: 1, rule, word: word.to_string() }
    }

    #[test]
    fn a_line_raises_one_pass_and_not_one_per_word() {
        let raised = vec![suspect(4, "broken-mark", "T__A_"), suspect(4, "broken-mark", "T__B_"), suspect(9, "glued-digit", "kg/m3")];

        let taken = one_per_line(&raised);

        assert_eq!(taken.len(), 2, "two lines, one pass each");
        assert_eq!(taken[0].word, "T__A_", "the first suspicion on the line is the one kept");
        assert_eq!(taken.iter().map(|suspect| suspect.line).collect::<Vec<_>>(), vec![4, 9]);
    }

    #[test]
    fn an_empty_scan_answers_empty_and_the_order_is_kept() {
        assert!(one_per_line(&[]).is_empty());

        let raised = vec![suspect(9, "glued-digit", "kg/m3"), suspect(4, "broken-mark", "T__A_")];

        assert_eq!(one_per_line(&raised).iter().map(|suspect| suspect.line).collect::<Vec<_>>(), vec![9, 4], "the scan's own order");
    }
}
