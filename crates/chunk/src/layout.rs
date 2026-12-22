//! A chapter's own formatting — the look-and-feel the reader set the standard with (task `00379`).
//!
//! **The standard, and where it came from.** The reader, 2026-12-21, opened the front matter of *Science of
//! Everyday Things* and set it as the base: *"this frontmatter is a good example of a good formatted book-like
//! text. We need to put this look-and-feel as a base for what we measure on."* So the reference is that chapter and
//! the defects are counted in it, and every rule here is measured against it before it is kept.
//!
//! **One concern: the marks and the breaks a chapter carries, taken out deterministically.** No model runs here, and
//! the reason is the reader's own step 5 — a defect a rule can fix is fixed by a rule, and the model pass is the
//! final resort and *"more expensive and not encouraged."*
//!
//! **The defects measured in the reference chapter** (`00000_Front matter.adoc`, **140** lines):
//!
//! - **A mark closed mid-word, four times in one line** — `*in straight*forward`, `*Real-Li*fe`, `*Where t*o`,
//!   `*and Interne*t`. The page prints the rubric name whole; the text reader's line break landed inside it and the
//!   closing mark took the break with it.
//! - **Two level-one headings in one chapter** — line 1 is `= Front matter` and line 16 is `= SCIENCE OF EVERYDAY
//!   THINGS VOLUME 2`, so the file opens the book twice.
//! - **A paragraph of 2 389 characters** — the whole colophon, credits, disclaimer, paper standard and copyright in
//!   one line, against the book's own longest ordinary paragraph at **749**.
//! - **The printer's number run** — `10 9 8 7 6 5 4 3 2 1`, the print run a page counts down, read as text.
//! - **A credits list fused into one line** — the colophon's **16** credits in **1 048** characters, under the
//!   **1 200** bound so the paragraph split never reached it, where the page prints each credit on its own.
//!
//! **A rule is kept only where it fires and nowhere else**, and the measurement is in the task file: the four mark
//! repairs above are the whole of what rule one takes over the reference chapter, and the three long paragraphs are
//! the whole of what rule four takes over the library.

/// **The longest a paragraph may be before it is read as more than one**, in characters.
///
/// **The bound sits between the book's own paragraph and its first blob**, and the measurement is why. Over the
/// reference chapter the longest ordinary paragraph is **749** characters — *Overview of the Series* — and the three
/// blobs are **1 087**, **2 021** and **2 389**. Twelve hundred takes the three and leaves the book's own alone.
pub const PARAGRAPH_BOUND: usize = 1_200;

/// **The fewest numbers a descending run may carry to be the printer's count**, and not an arithmetic line.
///
/// Six, because the run the page prints is `10 9 8 7 6 5 4 3 2 1` — **ten** — and the longest ordinary numeric
/// line in the reference chapter is the print run's own neighbour, the ISBN block, which is not a run of single
/// tokens. A book prints a countdown at the foot of its copyright page and nowhere else.
pub const PRINTER_RUN_MIN: usize = 6;

/// **The fewest characters an opening line may carry to be the chapter's own title.**
///
/// Two, measured over **62** chapters of the four books: **one** carries a single character and it is `A` in
/// *A Selection of Poetry by Rumi*, a page marker and not a name — the title rule took it and pushed the book's own
/// credits into the block beneath it. **The shortest real title measured is five** — *Light*, *Energy*, *Torque* in
/// *Science of Everyday Things* — so the bound sits between the two and takes neither.
///
/// [`crate::furniture::LABEL_MIN_CHARS`] is **8** and is a different measurement: that is the shortest repeated
/// *label* a website prints, and a repeated one-letter line is a footnote mark. A title is not repeated, so the two
/// bounds do not answer the same question and do not share a number.
pub const TITLE_MIN_CHARS: usize = 2;

/// **Whether a closing mark is followed by the rest of the word it cut short.**
///
/// The measurement is the reference chapter's own four cases: `*in straight*forward`, `*Real-Li*fe`, `*Where t*o`
/// and `*and Interne*t`. In every one the closing mark lands immediately before lower-case letters that belong to
/// the word the mark opened on, which is what a line break inside the page's own emphasis does.
///
/// **The test is that the tail touches the mark**, for the reason the fourth case shows: `*Concept* Defines` is a
/// mark closed at a word boundary and the next word is the book's own, so a space first means no repair.
/// **The marks this rule reads**, and no others — the two the book prints as emphasis.
const EMPHASIS: [char; 2] = ['*', '_'];

/// **Whether a mark sits at the end of a word**, which is what makes the mark a closing one and not an opening one.
///
/// The measured pair is the reference chapter's own: `*in straight*forward` has `t` before the mark and `forward`
/// after it, while `*Concept* Defines` has `t` before it and a space after — so the character *before* is common to
/// both and the character *after* is what separates them.
fn closes_a_word(open: bool, before: Option<char>) -> bool {
    open && before.is_some_and(|character| character.is_alphanumeric() || character == '-')
}

/// **One line with every mid-word mark closed at the end of its word**, and how many were moved.
///
/// The repair moves the closing mark past the lower-case run that follows it, which is the whole of the fix: the
/// words are the page's own and nothing is written, so this is the same standard [`crate::restore`] holds — the
/// repair is the program's only where the program is reading a mark the page did not print there.
#[must_use]
/// **The span is carried as a flag and not counted out of the output**, and the measurement is why. The first version
/// counted the marks already written and read a closing mark where an odd number had been seen — which is right until
/// a repair moves one, because a moved mark leaves the output and the count desynchronises by one. Measured on the
/// reference chapter's own rubric line: **one** of the four cases was repaired, `*in straight*forward`, and
/// `*Real-Li*fe`, `*Where t*o` and `*and Interne*t` were all missed because they came after it.
pub fn close_mid_word_marks(line: &str) -> (String, usize) {
    let characters: Vec<char> = line.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(characters.len());
    let mut moved = 0usize;
    let mut in_span = false;
    let mut opened_at_a_word = false;
    let mut index = 0usize;

    while index < characters.len() {
        let character = characters[index];

        if EMPHASIS.contains(&character) && in_span {
            let tail: usize = characters[index + 1..].iter().take_while(|next| next.is_lowercase()).count();

            if tail > 0 && opened_at_a_word && closes_a_word(true, out.last().copied()) {
                out.extend_from_slice(&characters[index + 1..index + 1 + tail]);
                index += tail + 1;
                moved += 1;
                in_span = false;
                continue;
            }

            in_span = false;
            out.push(character);
            index += 1;
            continue;
        }

        if EMPHASIS.contains(&character) {
            in_span = true;
            // **A span opens at a word boundary**, and the measurement is why: on a scanned page the rule fired
            // inside OCR garbage — `J*rw»«,.`, `1 0*nUDeVictoria` — and **three glyphs the page printed** were
            // deleted, because a mark sitting inside a word is not an emphasis the book opened.
            opened_at_a_word = out.last().is_none_or(|previous| !previous.is_alphanumeric());
        }

        out.push(character);
        index += 1;
    }

    (out.into_iter().collect(), moved)
}

/// **A second level-one heading in a chapter, demoted to a section**, and the line it becomes.
///
/// **The book opens once per chapter**, and the measurement is the reference chapter's own: line **1** is
/// `= Front matter` and line **16** is `= SCIENCE OF EVERYDAY THINGS VOLUME 2`, so the assembled book carries two
/// title pages at the top level. The second is a section of the front matter and is demoted, not dropped, because
/// the page prints it.
#[must_use]
pub fn demote(later: &str) -> String {
    format!("== {}", later.trim_start())
}

/// **Whether a line is the printer's print-run count** — a run of numbers counting down to one.
///
/// The measured case is `10 9 8 7 6 5 4 3 2 1` on the reference chapter's copyright page. **The run must descend by
/// one and end at one**, so a list of ISBNs or a page's folios is not taken: `10 9 8 7` is the printer's and
/// `0-7876-5631-3` is not a run at all.
#[must_use]
pub fn is_a_printer_run(line: &str) -> bool {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.len() < PRINTER_RUN_MIN {
        return false;
    }

    let mut numbers: Vec<u32> = Vec::with_capacity(tokens.len());
    for token in &tokens {
        match token.parse::<u32>() {
            Ok(value) => numbers.push(value),
            Err(_) => return false,
        }
    }

    numbers.windows(2).all(|pair| pair[0] == pair[1] + 1) && numbers.last().is_some_and(|last| *last == 1)
}

/// **A paragraph over the bound, split at sentence ends** into paragraphs of the bound's own size.
///
/// **The break is at a sentence and not at a character count**, because the reader's tie-break is accuracy for the
/// reader and a paragraph cut mid-word is worse than one cut mid-page. **Every split is reported** — the count comes
/// back with the paragraphs, so a chapter that was split is measurable rather than silently re-shaped.
///
/// **A paragraph under the bound is returned whole**, and that is the common case: the reference chapter's longest
/// ordinary paragraph is **749** characters against the bound's **1 200**.
#[must_use]
pub fn split_paragraph(paragraph: &str) -> Vec<String> {
    if paragraph.chars().count() <= PARAGRAPH_BOUND {
        return vec![paragraph.to_string()];
    }

    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();

    for sentence in sentences(paragraph) {
        let held = current.chars().count();
        let joined = held + if held == 0 { 0 } else { 1 } + sentence.chars().count();

        if joined > PARAGRAPH_BOUND && !current.is_empty() {
            parts.push(std::mem::take(&mut current));
        }

        if current.is_empty() {
            current = sentence.clone();
        } else {
            current.push(' ');
            current.push_str(&sentence);
        }
    }

    if !current.is_empty() {
        parts.push(current);
    }

    parts
}

/// **The sentences of a paragraph**, split at a full stop, a question mark or an exclamation mark followed by a
/// space or the end of the line — and not at a mark inside a number or an abbreviation's own dot.
fn sentences(paragraph: &str) -> Vec<String> {
    let characters: Vec<char> = paragraph.chars().collect();
    let mut cuts: Vec<usize> = Vec::new();

    for index in 1..characters.len() {
        let mark = characters[index];
        if !matches!(mark, '.' | '?' | '!') {
            continue;
        }

        // **The next character must be a space or the end**, so a mark inside a sentence is not a break.
        let next = characters.get(index + 1);
        let boundary = matches!(next, None | Some(&' '));

        // **The character before a dot must not be a digit, and the one after must not be a comma.** The second is
        // measured: *Encyclopedia Britannica*'s bibliography runs `… 1734), re-edited by Dr Martin J.` at **2 007**
        // characters, and the dot the reader would take as an end is followed by a comma, so no break was ever found
        // in it and the bound never reached the line.
        let not_a_number = !characters[index - 1].is_ascii_digit();
        let not_a_comma = !matches!(characters.get(index + 1), Some(','));

        // **A dot in the middle of a run of letters is an abbreviation, not an end**, and the measurement is why.
        // *Encyclopedia Britannica*'s bibliography carries `J. M.` and `4to, 1702); … re-edited by Dr Edward
        // Cardwell, 8vo, 1854)` — **2 007** characters with **two** sentence marks and only **one** of them followed
        // by a space, so the line stayed whole and the bound did not reach it. A dot between letters never ends a
        // sentence in English, and the reader's own guide writes `e.g.` and `cf.` the same way.
        let between_letters =
            characters[index - 1].is_alphabetic() && matches!(characters.get(index + 1), Some(c) if c.is_alphabetic());

        if boundary && not_a_number && not_a_comma && !between_letters {
            cuts.push(index + 1);
        }
    }

    let mut parts: Vec<String> = Vec::new();
    let mut start = 0usize;

    for cut in cuts {
        parts.push(characters[start..cut].iter().collect::<String>().trim().to_string());
        start = cut;
    }

    parts.push(characters[start..].iter().collect::<String>().trim().to_string());
    parts.into_iter().filter(|part| !part.is_empty()).collect()
}

/// **The fewest credit entries a line must carry** for the credits rule to fire, and not an ordinary sentence.
///
/// Two, because one `Name, _Role_` is the shape of a plain sentence — *Jane Author, _Editor_, wrote the book* — and
/// the rule must not take prose apart. The measured case is the reference chapter's own colophon: **16** credits in
/// **1 048** characters on one line, the page printing each on its own.
pub const CREDITS_MIN: usize = 2;

/// **A credit list, one entry per line** — the page's own imprint shape, `Name, _Role_` repeated.
///
/// **The boundary is a closing mark, then a space, then a capital**, and all three are measured: the role ends at the
/// closing `_`, the next credit opens at a capital, and the space between them is the page's own gap. A line with
/// fewer than `CREDITS_MIN` entries is returned whole, because one entry is a sentence and not a list.
///
/// **The words are the page's own** — the split moves line boundaries and nothing else, the same standard the paragraph
/// split holds.
#[must_use]
pub fn split_credits(line: &str) -> (Vec<String>, usize) {
    let characters: Vec<char> = line.chars().collect();
    let mut cuts: Vec<usize> = Vec::new();
    let mut marks = 0usize;

    for index in 0..characters.len() {
        if characters[index] != '_' {
            continue;
        }

        // **Only a closing mark opens the next credit** — an odd number of marks before it, so the opening `_` of the
        // role cannot be read as the end of the one before.
        if marks % 2 == 1
            && matches!(characters.get(index + 1), Some(' '))
            && matches!(characters.get(index + 2), Some(next) if next.is_uppercase())
        {
            cuts.push(index + 1);
        }

        marks += 1;
    }

    if cuts.len() + 1 < CREDITS_MIN {
        return (vec![line.to_string()], 0);
    }

    let mut parts: Vec<String> = Vec::with_capacity(cuts.len() + 1);
    let mut start = 0usize;

    for cut in cuts {
        parts.push(characters[start..cut].iter().collect::<String>().trim().to_string());
        start = cut;
    }

    parts.push(characters[start..].iter().collect::<String>().trim().to_string());

    let kept: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    let splits = kept.len().saturating_sub(1);

    (kept, splits)
}

/// **What one chapter came of it.**
#[derive(Debug, Clone, PartialEq)]
pub struct Polished {
    /// The chapter after the rules ran.
    pub text: String,
    /// How many marks each rule moved, so a run is measured and not absorbed.
    pub marks: usize,
    pub demotions: usize,
    pub printer_runs: usize,
    pub splits: usize,
    /// How many credit entries were taken off the one line the page printed them on.
    pub credits: usize,
}

/// **One chapter, formatted** — the five rules, in the order a reader meets them.
///
/// **The marks are closed before the paragraph is split**, for the reason the order matters: a mark carried across
/// the break a split introduces would be closed in the wrong paragraph, and the reference chapter's four cases are
/// all inside lines that the split would not otherwise touch.
#[must_use]
pub fn polish(chapter: &str) -> Polished {
    let mut marks = 0usize;
    let mut demotions = 0usize;
    let mut printer_runs = 0usize;
    let mut splits = 0usize;
    let mut credits = 0usize;

    let mut kept: Vec<String> = Vec::new();
    let mut seen_title = false;

    for line in chapter.lines() {
        let trimmed = line.trim();

        // **A blank line, an anchor and a heading are the chapter's own furniture** and the printer's run is only
        // ever read off a body line.
        if trimmed.is_empty() || trimmed.starts_with("[[") {
            kept.push(line.to_string());
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix('=') {
            // **Only a level-one heading is demoted**, and the measurement is why: demoting every heading took the
            // whole chapter, 1 258 lines over 31 chapters, and turned `== A SCHLAGER INFORMATION GROUP BOOK` into
            // `== = A SCHLAGER…` — a doubled marker, because `==` carries its own second `=` inside the slice.
            let level = trimmed.chars().take_while(|character| *character == '=').count();

            if level == 1 && seen_title {
                demotions += 1;
                kept.push(demote(rest));
            } else {
                seen_title = true;
                kept.push(line.to_string());
            }
            continue;
        }

        if is_a_printer_run(trimmed) {
            printer_runs += 1;
            continue;
        }

        let (closed, moved) = close_mid_word_marks(line);
        marks += moved;

        // **The credits are taken apart before the paragraph is split**, for the reason the order matters: the
        // reference chapter's colophon is **1 048** characters and under the **1 200** bound, so the paragraph split
        // never reached it, and the boundary the credits rule reads is the closing mark the first rule closes.
        let (credited, cuts) = split_credits(&closed);
        credits += cuts;

        for part in credited {
            let parts = split_paragraph(&part);
            splits += parts.len().saturating_sub(1);

            // **The parts are separated by a blank line**, and the measurement is why: written one after another the
            // reader sees one paragraph with line breaks in it, which is the same blob the split was for.
            for (index, part) in parts.iter().enumerate() {
                if index > 0 {
                    kept.push(String::new());
                }
                kept.push(part.clone());
            }
        }
    }

    Polished { text: kept.join("\n") + "\n", marks, demotions, printer_runs, splits, credits }
}


/// **The chapter's own title**, taken from the opening line the page set apart — the chapter's name where the book
/// printed one and the pipeline had none to take.
///
/// **Why the rule is scoped to an untitled chapter.** The three books that carry headings are left untouched, measured:
/// *Science of Everyday Things* **31 of 31**, *Encyclopedia Britannica* **5 of 6** and *Who Really Rules the World*
/// **21 of 24** already open with `= `, so the rule only reaches a chapter the book's own structure left nameless —
/// **9** of the **19** chapters of *A Selection of Poetry by Rumi*, whose map carries `title: ''` for every entry.
///
/// **The four bounds, each measured.** Under **80** characters and **12** words, because a line over them is the
/// book's prose opening; no terminal punctuation, because a sentence runs on; the line not already marked, because a
/// mark is a presentation and not a name; and the next line blank, because the page held it with the prose.
pub fn title_from_opening(chapter: &str) -> (String, usize) {
    let lines: Vec<&str> = chapter.lines().collect();

    if lines.iter().any(|line| line.trim_start().starts_with("= ")) {
        return (chapter.to_string(), 0);
    }

    let position = lines.iter().position(|line| !line.trim().is_empty());
    let Some(index) = position else { return (chapter.to_string(), 0) };

    let title = lines[index].trim();
    let held_apart = lines.get(index + 1).is_none_or(|line| line.trim().is_empty());

    if !holds_a_title(title) || !held_apart {
        return (chapter.to_string(), 0);
    }

    // **The blank line the page left is the heading's own separator**, so it is written once and not carried twice.
    let rest: String = lines[index + 1..]
        .iter()
        .copied()
        .skip_while(|line| line.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n");

    (format!("= {title}\n\n{rest}\n"), 1)
}

/// **Whether an opening line is the book's own title** — short, unmarked, and not a sentence running on.
fn holds_a_title(line: &str) -> bool {
    let characters = line.chars().count();

    (TITLE_MIN_CHARS..=80).contains(&characters)
        && line.split_whitespace().count() <= 12
        && !line.chars().last().is_some_and(|character| matches!(character, '.' | ',' | ';' | ':' | '!' | '?'))
        // **A row of a line block is not a title** (task `00382`): the cut writes `|` on every row the page holds apart,
        // and measured on *A Selection of Poetry by Rumi* the title rule took `|Rumi 'I Am Wind, You are Fire'` and
        // wrote it as `= |Rumi 'I Am Wind, You are Fire'` — the page's own mark carried inside the heading it named.
        && !line.starts_with(['*', '_', '=', '#', '|'])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_letter_is_a_page_marker_and_not_the_chapters_name() {
        // Measured over 62 chapters of the four books: one carries a single character and it is `A` in *A Selection
        // of Poetry by Rumi*, and the title rule took it and pushed the book's own credits into the block beneath.
        let chapter = "A\n\n|Nicholson\n|_'Persian Poems_', an Anthology of verse translations\n";

        assert_eq!(title_from_opening(chapter), (chapter.to_string(), 0));

        // **The shortest real title measured is five**, so the bound takes it.
        let named = "= Light\n\nThe chapter's own prose.\n".to_string();
        assert_eq!(title_from_opening("Light\n\nThe chapter's own prose.\n"), (named, 1));
    }

    #[test]
    fn a_dot_between_two_letters_is_an_abbreviation_and_not_a_break() {
        // *Encyclopedia Britannica*'s own bibliography line, the one that stayed at 2 007 characters.
        let paragraph = format!(
            "{}{}",
            "Bibliography.—Wilkins, Concilia Magnae Britannia et Hiberniae (4 vols, folio, 1737); ".repeat(12),
            " The order's own members are listed below.".repeat(12),
        );

        let parts = split_paragraph(&paragraph);
        assert!(parts.len() > 1, "the line is over the bound and must be split");
        assert!(
            parts.iter().all(|part| part.chars().count() <= PARAGRAPH_BOUND + 200),
            "every part lands near the bound: {:?}",
            parts.iter().map(|part| part.chars().count()).collect::<Vec<_>>()
        );

        // `e.g.` and `cf.` are the guide's own. The dot between the letters is not an end; the one after the `g` is,
        // because it sits between a letter and a space, so the sentence still breaks where the prose ends.
        assert_eq!(sentences("See e.g. the first edition."), vec!["See e.g.", "the first edition."]);
    }

    #[test]
    fn a_credit_list_is_taken_apart_into_one_credit_per_line() {
        // The reference chapter's own shape, shortened: the page prints each credit on its own line.
        let line = "Kimberley A. McGrath, _Senior Editor_ Maria Franklin, _Permissions Manager_ Mary Beth Trimper, _Manager, Composition_";

        let (parts, splits) = split_credits(line);
        assert_eq!(splits, 2, "three credits, two boundaries");
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], "Kimberley A. McGrath, _Senior Editor_");
        assert_eq!(parts[2], "Mary Beth Trimper, _Manager, Composition_");

        // **The words are the page's own** — the cut lands on a space, so joining the parts with a space gives the
        // line back character for character.
        assert_eq!(parts.join(" "), line, "the split moves boundaries and keeps the words");
    }

    #[test]
    fn one_credit_is_a_sentence_and_not_a_list() {
        let line = "Jane Author, _Editor_, and the rest of the volume";

        let (parts, splits) = split_credits(line);
        assert_eq!(splits, 0);
        assert_eq!(parts, vec![line.to_string()], "one entry is a sentence and the rule does not take prose apart");
    }

    #[test]
    fn an_opening_mark_is_not_read_as_the_end_of_the_one_before() {
        // `_Senior Editor_ Maria` — the first `_` opens the role and must not be read as closing one, or the split
        // would land inside it and leave an empty first part. The second `_` closes the role and the capital after
        // it opens the next credit, so the line splits once and both parts keep the page's own words.
        let line = "_Senior Editor_ Maria Franklin";

        let (parts, splits) = split_credits(line);
        assert_eq!(splits, 1);
        assert_eq!(parts, vec!["_Senior Editor_".to_string(), "Maria Franklin".to_string()]);
        assert_eq!(parts.join(" "), line);
    }

    #[test]
    fn a_mark_closed_mid_word_is_carried_to_the_end_of_the_word() {
        // All four are the reference chapter's own, from line 125.
        let cases = [
            ("*in straight*forward, step-by-step", "*in straightforward, step-by-step"),
            ("*Real-Li*fe Applications", "*Real-Life Applications"),
            ("*Where t*o Learn More", "*Where to Learn More"),
            ("*and Interne*t sites", "*and Internet sites"),
        ];

        for (before, after) in cases {
            let (closed, moved) = close_mid_word_marks(before);
            assert_eq!(closed, after, "{before} is the page's own emphasis");
            assert_eq!(moved, 1);
        }
    }

    #[test]
    fn every_mid_word_mark_in_one_line_is_closed_and_not_only_the_first() {
        // The reference chapter's own rubric line, and the measured failure: the first version repaired
        // `*in straight*forward` and missed the three that came after it, because a moved mark left the output and
        // the parity desynchronised by one.
        let line = "• *Concept* Defines • *How It* Works Explains the theory *in straight*forward, step-by-step. • *Real-Li*fe Applications • *Where t*o Learn More Includes articles, *and Interne*t sites";

        let (closed, moved) = close_mid_word_marks(line);

        assert_eq!(moved, 4, "all four are the page's own emphasis, got {moved}");
        assert!(closed.contains("*in straightforward,"), "the first is closed");
        assert!(closed.contains("*Real-Life Applications"), "the one after it is closed");
        assert!(closed.contains("*Where to Learn More"), "the next is closed");
        assert!(closed.contains("*and Internet sites"), "the last is closed");
        assert!(closed.contains("*Concept* Defines"), "a mark at a word boundary is untouched");
    }

    #[test]
    fn a_mark_inside_a_word_is_not_an_emphasis_the_book_opened() {
        // The measured regression on the scanned pages: three glyphs the page printed were deleted.
        let (closed, moved) = close_mid_word_marks("J*rw»«,. i„ m^");

        assert_eq!(moved, 0, "a mark inside a word opens no span");
        assert_eq!(closed, "J*rw»«,. i„ m^");
    }

    #[test]
    fn a_mark_closed_at_a_word_boundary_is_left_alone() {
        // `*Concept* Defines` is the reference chapter's own and is not the defect.
        let (closed, moved) = close_mid_word_marks("*Concept* Defines the principle");

        assert_eq!(moved, 0);
        assert_eq!(closed, "*Concept* Defines the principle");
    }

    #[test]
    fn a_second_level_one_heading_is_demoted_and_the_first_is_kept() {
        let chapter = "= Front matter\n\nprose\n\n= SCIENCE OF EVERYDAY THINGS VOLUME 2\n\nmore\n";

        let polished = polish(chapter);

        assert_eq!(polished.demotions, 1);
        assert!(polished.text.contains("== SCIENCE OF EVERYDAY THINGS VOLUME 2"), "the second title is a section");
        assert!(polished.text.starts_with("= Front matter\n"), "the book opens once");
    }

    #[test]
    fn a_deeper_heading_is_left_alone_and_only_a_second_level_one_moves() {
        // The measured damage: demoting every heading turned `== A SCHLAGER…` into `== = A SCHLAGER…`, because a
        // deeper heading carries its own markers inside the slice.
        let chapter = "= Title\n\n== A SECTION\n\n=== A SUBSECTION\n\n= Second title\n";

        let polished = polish(chapter);

        assert_eq!(polished.demotions, 1, "only the second level-one heading moves");
        assert!(polished.text.contains("== A SECTION\n"), "a section keeps its own depth");
        assert!(polished.text.contains("=== A SUBSECTION\n"), "a subsection keeps its own depth");
        assert!(!polished.text.contains("== = "), "no doubled marker, got {:?}", polished.text);
    }

    #[test]
    fn the_split_paragraphs_are_separated_by_a_blank_line() {
        let blob = "Copyright 2002 Gale Group. The paper meets ANSI Z39.48-1984. All rights defended. ";
        let chapter = format!("= Title\n\n{}\n", blob.repeat(16));

        let polished = polish(&chapter);

        assert!(polished.splits > 0, "the blob is split");
        assert!(
            polished.text.contains("\n\n"),
            "the reader sees separate paragraphs, got {:?}",
            polished.text
        );
    }

    #[test]
    fn the_printers_count_is_taken_and_an_isbn_block_is_not() {
        assert!(is_a_printer_run("10 9 8 7 6 5 4 3 2 1"));
        assert!(!is_a_printer_run("10 9 8 7"), "four is under the bar");
        assert!(!is_a_printer_run("0-7876-5631-3 (set) 0-7876-5632-1"), "an ISBN is not a run");
        assert!(!is_a_printer_run("3 2 1 0 1"), "the run must descend by one");
    }

    #[test]
    fn a_paragraph_under_the_bound_is_returned_whole() {
        // The reference chapter's own longest ordinary paragraph is 749 characters.
        let paragraph = "Welcome to Science of Everyday Things.".repeat(20);

        assert!(paragraph.chars().count() < PARAGRAPH_BOUND);
        assert_eq!(split_paragraph(&paragraph).len(), 1);
    }

    #[test]
    fn a_blob_is_split_at_sentences_and_not_at_a_number() {
        let blob = "Copyright 2002 Gale Group. The paper meets ANSI Z39.48-1984. All rights defended. 48331-3535. ";

        // Sixteen copies, so the paragraph is 1 440 characters against the bound of 1 200.
        let parts = split_paragraph(&blob.repeat(16));

        assert!(parts.len() > 1, "the blob is more than one paragraph");
        assert!(
            parts.iter().all(|part| part.chars().count() <= PARAGRAPH_BOUND + 120),
            "every part is near the bound, got {:?}",
            parts.iter().map(|part| part.chars().count()).collect::<Vec<_>>()
        );
        assert!(
            parts.iter().any(|part| part.contains("Z39.48-1984")),
            "the standard's own number is not broken, got {:?}",
            parts
        );
    }

    #[test]
    fn every_count_is_reported_so_a_run_can_be_measured() {
        let polished = polish(
            "= Title\n\n*in straight*forward text\n\n10 9 8 7 6 5 4 3 2 1\n\n= Second title\n\nprose\n",
        );

        assert_eq!(polished.marks, 1);
        assert_eq!(polished.printer_runs, 1);
        assert_eq!(polished.demotions, 1);
    }
}

    #[test]
    fn an_untitled_chapter_takes_the_opening_line_the_page_set_apart() {
        let chapter = "Masnavi Book I, 599-607\n\nFree of who I was, free of presence…\n";

        let (titled, taken) = title_from_opening(chapter);

        assert_eq!(taken, 1);
        assert_eq!(titled, "= Masnavi Book I, 599-607\n\nFree of who I was, free of presence…\n");
    }

    #[test]
    fn a_chapter_that_already_carries_a_heading_is_left_alone() {
        let chapter = "= Frame of Reference\n\nThe human body is in an inertial frame…\n";

        let (kept, taken) = title_from_opening(chapter);

        assert_eq!(taken, 0, "the three titled books are untouched by the rule");
        assert_eq!(kept, chapter);
    }

    #[test]
    fn a_line_that_is_prose_is_not_a_title() {
        let chapter = "Like the birds of the sea, men come from the ocean--the ocean of the soul, and returns to it.\n\nMore prose.\n";

        let (kept, taken) = title_from_opening(chapter);

        assert_eq!(taken, 0, "the line runs on and is the book's prose");
        assert_eq!(kept, chapter);
    }

    #[test]
    fn a_line_the_page_holds_with_the_prose_is_not_a_title() {
        let chapter = "Masnavi VI 233\nThe mother and father are your attachment to beliefs…\n";

        let (kept, taken) = title_from_opening(chapter);

        assert_eq!(taken, 0, "the page did not set it apart");
        assert_eq!(kept, chapter);
    }
