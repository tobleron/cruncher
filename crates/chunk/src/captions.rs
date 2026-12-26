//! The caption a page prints among its body lines (task `00315`, the reader's mid-sentence chunks).
//!
//! The reader, inspecting the archive entry, 2026-12-16: *"00015_GALILEO_S REVOLUTION IN PHYSICS.md -->
//! Sentence starting mid way. Is that ok? 00023_Buoyancy_ Volume and Density.md --> Same problem and even
//! file 22 has no beginning of sentence, this means that you are actually removing entire sentences from
//! the original pdf. Are you?"*
//!
//! **Nothing is removed.** Measured over the entry, **66 of 357** chunks open lowercase, and `00022`'s first
//! sentence is the second half of one that begins on the previous page — *"Of course, the object being
//! measured cannot be water-soluble."* The page prints the caption `SINCE SCIENTISTS KNOW EARTH'S MASS AS
//! WELL AS ITS VOLUME, THEY ARE EASILY ABLE TO COMPUTE ITS DENSITY—APPROXIMATELY 5 G/CM3.` **between** the
//! two halves, Pdfium returns it among the body lines at its own vertical position, and the prose assembly
//! joined it into the sentence. The caption's own full stop then became the chunk's last sentence end, so
//! [`crate::sentences::cut`] found nothing to carry and the sentence's tail was left dangling at the foot of
//! the chunk instead of opening the next one. **104 of 357** chunks carry one.
//!
//! **The discriminator is the run's own terminator, not its length.** Two bounds were measured and both are
//! wrong:
//!
//! - *By tokens.* Over the whole book — 23 988 body lines, **917** capitals-only runs — the token counts run
//!   **2:112, 3:132, 4:131, 5:72, 6:41, 7:28, 8:28, 9:342** and the rest. The 2-to-8 buckets mix a part
//!   opener's section names (`WORK AND ENERGY WORK AND ENERGY`, six tokens, on one line) with a caption's
//!   wrapped halves (`HOW A STEEL SHIP FLOATS`, five), so no token count separates them.
//! - *By the absence of a terminator.* That is the residue this task measures, and it is backwards: the
//!   captions are the runs that **carry** one. Measured over the same 917 runs, **113** carry a sentence
//!   terminator and **804** do not, and the 113 are the captions — `CONSERVATION OF MASS.`,
//!   `HOW A STEAM ENGINE WORKS.`, `BERNOULLI'S PRINCIPLE. A`, `A HUMAN BONE HAS A GREATER "ULTIMATE
//!   STRENGTH"` / `THAN THAT OF CONCRETE. (` — while the 804 are the section names and the wrapped fragments
//!   (`GENERAL CONCEPTS`, `KINEMATICS AND PARTICLE`, `POINTING THE WAY TOWARD`).
//!
//! A run is the whole signal: a caption **wraps across the page's column**, so its halves are consecutive
//! lines and only the run carries the full stop. A part opener's list is consecutive capitals too, and prints
//! no full stop anywhere, which is what keeps it as prose.
//!
//! Two rules follow, and both read the page rather than judge it:
//!
//! - **A caption is not prose**, so a run of it is lifted out of the paragraph it interrupts and kept as a
//!   block of its own — the book prints it under its figure, and the figure is already its own line.
//! - **A trailing caption does not close a sentence**, so the prose tail before it is carried into the next
//!   chunk rather than left dangling. This is what [`crate::sentences::cut`] does with it.
//!
//! **A number is not a caption.** `-459.67°F (-273.15°C).`, `1.356 J.` and `Q162.K678 2001` all carry a full
//! stop and are all capitals by the case test, because digits have no case — so a run also has to print a word
//! of [`CAPTION_MIN_WORD_CHARS`] or more letters.

use crate::headings::capitals_only;
use crate::syntax;

/// How many letters a word needs for a capitals-only run to be a caption rather than a figure's label.
pub const CAPTION_MIN_WORD_CHARS: usize = 3;

/// Whether `line` is set entirely in capitals, **with a figure's credit taken off its end**.
///
/// **The credit rides on the caption's own line.** Measured on *Science of Everyday Things*, page 28 prints
/// `SINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY ARE EASILY ABLE TO COMPUTE ITS
/// DENSITY—APPROXIMATELY 5 G/CM3. (Corbis. Reproduced by permission.)` as **one** line, and the credit is
/// mixed case — so the case test failed on the whole line and the caption stayed fused into the prose above
/// it, which is why `00022` still closed on `…Of course, the object being`. The book prints the credit the
/// same way under every figure it photographs, so it is taken off before the case is read.
fn is_capitals(line: &str) -> bool {
    capitals_only(&without_furniture(line))
}

/// The line with the figure's **credit and its reference** taken off its end, in that order.
///
/// **Both ride on the caption's own line.** Measured on *Science of Everyday Things*, page 28 prints the
/// caption and `(Corbis. Reproduced by permission.)` as one line, and 12 chunks still opened mid-sentence
/// after the credit was taken off, because the figure reference `![figure](…)` sits on the same line and its
/// lower-case path defeats the case test. The reference is furniture under the caption, so it comes off with
/// the credit before the case is read.
fn without_furniture(line: &str) -> String {
    // **The reference comes off before the credit**, and the measurement is why: the line ends on the
    // reference's own `)`, so `without_credit` balances that parenthesis and hands back
    // `…DENSITY.![figure]` — which ends on `]`, not `)`, so `strip_figure` then finds nothing to take off and
    // the lower-case path stays in the line and defeats the case test.
    without_credit(&strip_emphasis(&strip_figure(line)))
}

/// A trailing **emphasis group** taken off before the case is read (the reader, 2026-12-24, on 8.2.2).
///
/// Page 51 prints the caption's second line with its credit wrapped in the edition's own italic mark —
/// `THAN NORMAL; AT THE BOTTOM, YOU FEEL HEAVIER. _(The Purcell Team/Corbis. Reproduced by permission.)_` — and the
/// line ends on `_`, not on `)`, so [`without_credit`] finds no parenthetical to balance and the credit's lower
/// case stays in the line and defeats the case test. Measured: the block read as prose, so the join took it for the
/// sentence's head and the tail below the picture arrived as a paragraph of its own.
fn strip_emphasis(text: &str) -> String {
    let trimmed = text.trim_end();

    if !trimmed.ends_with('_') {
        return trimmed.to_string();
    }

    // **The opening partner is the last mark before the closing one**, so a caption carrying an apostrophe or a
    // digit is not cut at the wrong underscore.
    match trimmed[..trimmed.len() - 1].rfind('_') {
        Some(at) => trimmed[..at].trim_end().to_string(),
        None => trimmed.to_string(),
    }
}

/// A trailing `![alt](src)` reference, removed when the line ends on one.
fn strip_figure(text: &str) -> String {
    let trimmed = text.trim_end();

    match trimmed.rfind("![") {
        // Offset 0 is kept for the same reason the credit's is: a line that is nothing but the reference strips
        // to the empty string, which `is_figure_line` then reads.
        Some(at) if trimmed.ends_with(')') => trimmed[..at].trim_end().to_string(),
        _ => trimmed.to_string(),
    }
}

/// The trailing parenthetical group of `line`, removed when there is one.
fn without_credit(line: &str) -> String {
    let trimmed = line.trim_end();

    if !trimmed.ends_with(')') {
        return trimmed.to_string();
    }

    let characters: Vec<char> = trimmed.chars().collect();
    let mut depth = 0;
    let mut open: Option<usize> = None;

    for (index, character) in characters.iter().enumerate().rev() {
        match character {
            ')' => depth += 1,
            '(' => {
                depth -= 1;
                if depth == 0 {
                    open = Some(index);
                    break;
                }
            }
            _ => {}
        }
    }

    match open {
        // **The offset is a character offset**, and the book's body carries `φ`, whose two bytes make a byte
        // slice panic: measured on *Science of Everyday Things*, page 28, `end byte index 19 is not a char
        // boundary; it is inside 'φ'`.
        //
        // Offset 0 is kept, not refused: a line that is **nothing but** the credit then strips to the empty
        // string, which is what [`is_credit`] reads — and [`is_capitals`] reads it as no caption, because
        // `capitals_only` needs a cased character.
        Some(at) => characters[..at].iter().collect(),
        _ => trimmed.to_string(),
    }
}

/// Which of `lines` are **caption** lines, position for position.
///
/// Consecutive capitals-only lines are one **run**, and a run is a caption when it carries a sentence
/// terminator and a word of [`CAPTION_MIN_WORD_CHARS`] or more letters. Every line of such a run is marked,
/// because a caption wraps and its halves are consecutive lines — marking only the line that happens to hold
/// the full stop would leave `HOW DOES A GIGANTIC STEEL SHIP, SUCH AS THE SUPERTANKER PICTURED HERE, STAY
/// AFLOAT, EVEN THOUGH IT HAS A WEIGHT` fused into the prose above it.
pub fn marks(lines: &[&str]) -> Vec<bool> {
    marked(lines, 1)
}

/// Which of `lines` are **a wrapped caption's own** lines, position for position.
///
/// **A wrapped caption is one sentence, and a run-in heading is one line each** (task `00339`, the reader,
/// 2026-12-18: *"Chapter 23 'THEM' as a title???"*). [`crate::headings`] promotes a capitals run closed by a
/// full stop to a heading, so a caption printed over **several** lines has its last one promoted — page 244
/// prints one over three and the third, `THEM. (Milepost 92 1/2/Corbis. Reproduced by permission.)`, came back
/// as `== THEM`. The wrap falls mid-sentence, so the caption closes after its first line and two consecutive
/// one-line heads each close their own.
///
/// The bar is the page's own typography and not this book's captions: **[`marks`] stays one line wide** for
/// [`crate::prose::join_lines`], where a caption fused into the sentence above it has nothing to wrap with,
/// and only the heading leg needs the wrap to tell the two apart.
pub fn wrapped(lines: &[&str]) -> Vec<bool> {
    marked(lines, 2)
}

/// The shared run walk, marking a run only when it reaches `minimum` lines.
fn marked(lines: &[&str], minimum: usize) -> Vec<bool> {
    let mut marked = vec![false; lines.len()];
    let mut run: Vec<usize> = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        if !is_capitals(line) {
            close_run(lines, &mut run, &mut marked, minimum);
            continue;
        }
        if run.last().is_some_and(|last| *last == index - 1) {
            // The run is still open: a caption wraps, so the next line joins it.
            run.push(index);
        } else {
            close_run(lines, &mut run, &mut marked, minimum);
            run.push(index);
        }
    }

    close_run(lines, &mut run, &mut marked, minimum);

    marked
}

/// Decide one closed run and mark its lines when it is a caption.
fn close_run(lines: &[&str], run: &mut Vec<usize>, marked: &mut [bool], minimum: usize) {
    if run.is_empty() {
        return;
    }

    let text: Vec<&str> = run.iter().map(|index| lines[*index]).collect();
    let joined = text.join(" ");
    let closes = |line: &&str| line.contains(['.', '!', '?']);
    // **A wrapped caption is one sentence printed across the column**, so it closes on a line *after* the
    // first. Two consecutive run-in headings each close their own line and stay two headings — measured on
    // the same book, where `["CONSERVATION OF MASS.", "ELECTRIC CHARGE."]` is two heads and page 244's
    // three-line caption closes only on its last.
    let wraps = minimum <= 1 || text.iter().position(closes).is_some_and(|at| at > 0);
    let terminates = text.iter().any(closes);
    let words = joined
        .split_whitespace()
        .any(|word| word.chars().filter(|character| character.is_alphabetic()).count() >= CAPTION_MIN_WORD_CHARS);

    if terminates && wraps && words {
        for index in run.iter().copied() {
            marked[index] = true;
        }
    }

    run.clear();
}

/// **The caption a page prints without a label**, lifted out of the line it is fused into.
///
/// `(prose, caption)` — the line with the run cut out, and the run itself.
///
/// **The reader's complaint, 2026-12-18:** *"Chunk 20 has double titles, and still the images are not
/// referenced."* Measured over the whole book: **146** pictures in the derived copy and **0** of them carrying
/// a caption — every one came back as `Description: [pending]`. The cause is `crates/extract`'s
/// [`crate::headings`] marker, which finds a caption only where the book **labels** the figure (`Figure 3`,
/// `Table 2.12`), and its own doc records the limit: *a caption the book does not label with a marker is not
/// detected*. *Science of Everyday Things* labels none of its plates, so the marker answers on none of them.
///
/// **The page does print the caption.** Pdfium returns it among the body lines at its own vertical position, so
/// it lands fused into the sentence around it: `…while remaining seated some distance away. THE LEVER, LIKE
/// THIS HYDROELECTRIC ENGINE LEVER, IS A SIMPLE MACHINE THAT PERFECTLY ILLUSTRATES THE`. The run is the
/// picture's caption and the sentence is not, so the two are cut apart here and the caption travels under the
/// picture instead of being read as prose.
///
/// **The bar is the window the defect class already reads** — three consecutive words of three or more
/// characters, none of them lowercase — so the class and the fix are the same measurement and cannot drift
/// apart. Measured on the same pages: **64** of the **133** chunks carrying a picture print such a run.
///
/// **Prose comes before the run, and that is the furniture guard** — and the prose may be **the line above**,
/// which is why this reads the page and not the line.
///
/// A page's section name is all capitals too (`AMERICA AND CHINA: FRAME`), and lifting it would promote a
/// heading to a caption and take the heading out of the chapter. A caption is *fused into* prose, so it has
/// prose ahead of it; a heading has none.
///
/// **Reading the guard per line was measured short**: the first version took only **11** of **146** pictures,
/// against the **56** fused runs the same pages carry. The reason is that Pdfium prints the caption as a line of
/// its own between two prose lines, so on the line itself the run starts at word 0 and a per-line guard reads it
/// as a section name. The prose ahead of it is the line above, and the guard has to look there.
#[must_use]
pub fn lift(page: &str) -> Option<(String, String)> {
    let lines: Vec<&str> = page
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !crate::syntax::is_heading(line) && !crate::syntax::is_figure_furniture(line))
        .collect();

    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let preceded = index > 0 && is_prose(lines[index - 1]);

            run_of(line, preceded)
        })
        .next()
}

/// Whether a line is **prose** — a word with a lowercase character in it, and not another capitals run.
///
/// The second half is the measurement that put it here: `WORK AND ENERGY` under `GENERAL CONCEPTS` is two
/// capitals runs and no prose, and reading the first as prose promoted the second to a caption.
fn is_prose(line: &str) -> bool {
    !is_capitals(line) && line.chars().any(|character| character.is_lowercase())
}

/// The caption run on one line, given whether prose comes before it.
///
/// `(prose, caption)` — the line with the run cut out, and the run itself.
fn run_of(line: &str, preceded: bool) -> Option<(String, String)> {
    let words: Vec<&str> = line.split_whitespace().collect();

    // **The window is exactly three words**, and it has to follow prose — on the same line, or on the line above.
    //
    // A window of three capitals words starting at index 0 with nothing before it is a section name
    // (`AMERICA AND CHINA: FRAME OF REFERENCE`), and lifting it would take the heading out of the chapter.
    let start = (0..words.len().saturating_sub(2))
        .find(|index| {
            capitals(&words[*index..*index + 3])
                && ((*index > 0 && words[*index - 1].chars().any(|c| c.is_lowercase())) || (*index == 0 && preceded))
        })?;

    // **The run stops at the first lowercase word, and the three-character floor does not apply inside it.**
    //
    // Measured: the first version read the floor through the whole run and took
    // `THE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER,` — stopping at `IS`, which is two characters. The floor
    // is what keeps a *number* out of the start test (`-459.67°F`, `1.356 J.` pass a case test alone), not what
    // bounds a caption, and a caption is made of short words: `IS`, `A`, `OF`, `TO`, `IN`.
    let mut end = start;
    while end < words.len() && !words[end].chars().any(|c| c.is_lowercase()) {
        end += 1;
    }

    if end - start < CAPTION_MIN_WORDS {
        return None;
    }

    // **The bar is read on the run as the page prints it, and the collapse comes after it** — so a doubled name
    // that halves below `CAPTION_MIN_WORDS` still carries the caption the page printed.
    let caption = collapse(&words[start..end]);
    let prose = [words[..start].join(" "), words[end..].join(" ")]
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    Some((prose, caption))
}

/// **A caption the page prints twice is one caption** (task `00339`, round 10).
///
/// Measured on the reference book: **2** of the **64** captions this leg lifts carry the same run twice —
/// `GENERAL CONCEPTS GENERAL CONCEPTS` on `00002` and `WORK AND ENERGY WORK AND ENERGY` on `00465` — the page's
/// running head set on one baseline and lifted whole. The halving is the same shape `prose::collapse_repeats` owns
/// for a section list, and it is safe here for the reason that module gives: a caption is **capitals only**, so a
/// same-case doubling is the page printing the name once and not English — `had had` never reaches this function.
///
/// **An odd-length run is left alone**, because there is no half to take: `ENERGY AND ITS USES ENERGY` is the
/// caption the page printed and a halving would invent one.
fn collapse(run: &[&str]) -> String {
    let half = run.len() / 2;

    if half >= 1 && run.len().is_multiple_of(2) && run[..half] == run[half..] {
        return run[..half].join(" ");
    }

    run.join(" ")
}

/// How many consecutive capitals words a caption has to carry.
///
/// **Three, and it is the defect class's own window.** A two-word run is a part opener's name
/// (`WORK AND ENERGY`) and a caption wraps, so the shortest caption this book prints is three words.
pub const CAPTION_MIN_WORDS: usize = 3;

/// The line with `run` cut out of it, the seam closed.
///
/// **The prose closes over the gap**, because the run sat inside the line and removing it leaves the sentence
/// before it and the sentence after it adjacent. Whitespace is collapsed rather than left, so the cut does not
/// print a double space where the caption was.
#[must_use]
pub fn cut(line: &str, run: &str) -> String {
    line.replace(run, " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether every word in `words` is capitals — three characters or more and no lowercase character.
///
/// **Digits have no case**, which is why the length floor is here and not in [`marks`]: `-459.67°F` and
/// `1.356 J.` pass a case test alone.
fn capitals(words: &[&str]) -> bool {
    !words.is_empty()
        && words
            .iter()
            .all(|word| word.chars().count() >= 3 && !word.chars().any(|character| character.is_lowercase()))
}

/// Whether a **paragraph** is a caption, by [`marks`] read on its own lines.
///
/// A caption wraps across the page's column, so `A HUMAN BONE HAS A GREATER “ULTIMATE STRENGTH”` prints on
/// one line and `THAN THAT OF CONCRETE.` on the next, and the pair is one caption.
pub fn is_caption_paragraph(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

    if lines.is_empty() {
        return false;
    }
    if lines.iter().all(|line| is_credit(line)) {
        return true;
    }

    // **The guards stay with `marks`**: a part opener's section list is all capitals and prints no full stop,
    // and `-459.67°F (-273.15°C).` passes the case test because digits have no case.
    marks(&lines).iter().any(|marked| *marked)
}

/// Whether `line` is **nothing but a figure's credit** — a parenthetical group with no text before it.
///
/// `00014` closes on `…it would seem reasonable—on the` with `## ARISTOTLE` and
/// `(The Bettmann Archive. Reproduced by permission.)` under it, and the credit's own full stop was the
/// chunk's last sentence end, so the sentence's tail was never carried and `00015` opened
/// `surface of it, at least—…`. The credit belongs to the figure above it and is not prose.
fn is_credit(line: &str) -> bool {
    let trimmed = line.trim();

    trimmed.contains('(') && without_credit(trimmed).trim().is_empty()
}

/// Whether a **block** is nothing but the edition's own italic mark — the figure's credit as the page prints it,
/// `_(AFP/Corbis. Reproduced by permission.)_`.
///
/// **The marks are the whole block**, and not a mark inside it: a prose paragraph carries `_Concorde,_` in its middle
/// and is prose, while a credit carries nothing outside the marks. [`is_credit`] reads the parenthetical form and
/// misses the marked one, because the line ends on `_` and not on `)`, so [`without_credit`] finds no group to
/// balance — the same gap [`strip_emphasis`] was written for on 8.2.2.
///
/// Measured over the re-cut of *Science of Everyday Things* on the page's own indents: **34** blocks were joined, and
/// the **10** that open and close on `_` are credits glued onto a sentence — `…thrown at one _(AFP/Corbis. Reproduced
/// by permission.)_` — against the **24** that are the sentence's own tail.
#[must_use]
pub fn is_a_credit_block(block: &str) -> bool {
    let trimmed = block.trim();

    trimmed.starts_with('_') && trimmed.ends_with('_') && trimmed.chars().filter(|character| *character == '_').count() == 2
}

/// Split `text` into its body and the **trailing** caption paragraphs, both rejoined.
///
/// A text with no trailing caption comes back whole with an empty tail, which is what
/// [`crate::sentences::cut`] needs to leave an ordinary chunk alone. A caption in the **middle** is not
/// peeled — it is already a block of its own by the time the cut runs, and peeling from the middle would
/// move prose past it.
pub fn split_trailing(text: &str) -> (String, String) {
    let paragraphs: Vec<&str> = text.split("\n\n").filter(|part| !part.trim().is_empty()).collect();

    // **The whole run of figure furniture is peeled, not the last paragraph of it.** Measured on *Science of
    // Everyday Things*, 43 chunks opened mid-sentence and **12** of them had a caption at the foot — but the
    // caption is followed by `![figure](…)`, so peeling only the last paragraph left the caption in the body
    // and its own full stop still closed the chunk. The peel runs back over every trailing non-prose
    // paragraph, so the prose before the furniture is cut on its own sentences.
    let mut at = paragraphs.len();
    while at > 0 && is_trailing(paragraphs[at - 1]) {
        at -= 1;
    }

    if at == paragraphs.len() {
        return (text.to_string(), String::new());
    }

    (paragraphs[..at].join("\n\n"), paragraphs[at..].join("\n\n"))
}

/// Whether a trailing paragraph is **figure furniture** — a caption, a bare credit or a figure line, in any
/// combination.
///
/// **The caption and the figure line are one paragraph in the chunk**, measured on *Science of Everyday
/// Things* where 12 chunks still opened mid-sentence after the first version of the peel: the caption and
/// `![figure](…)` are not separated by a blank line, so `split("\n\n")` keeps them together and a rule reading
/// the paragraph as a whole saw neither. The test is therefore per line — every line is furniture, or `marks`
/// marks one of them — and the figure line on its own counts, because it carries no sentence either.
fn is_trailing(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

    if lines.is_empty() {
        return false;
    }
    if lines.iter().all(|line| is_figure_line(line)) {
        return true;
    }

    marks(&lines).iter().any(|marked| *marked)
}

/// Whether one line is a **figure reference**, `![alt](src)`.
fn is_figure_line(line: &str) -> bool {
    let trimmed = line.trim();

    // A line is figure furniture when nothing is left after the furniture is taken off — which covers a bare
    // reference (`![figure](…)`) and a reference with a credit on it.
    syntax::is_figure_furniture(trimmed) || without_furniture(trimmed).trim().is_empty()
}



#[cfg(test)]
mod tests {
    use super::*;

    /// The reader's own case: the caption printed between the two halves of one sentence.
    #[test]
    fn the_caption_between_the_halves_is_marked() {
        let marked = marks(&[
            "Of course, the object being",
            "SINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY ARE EASILY ABLE TO COMPUTE",
            "ITS DENSITY—APPROXIMATELY 5 G/CM3.",
        ]);

        assert_eq!(marked, vec![false, true, true]);
    }

    /// **A caption wraps**, so both halves are marked and the run is one caption.
    #[test]
    fn both_halves_of_a_wrapped_caption_are_marked() {
        let marked = marks(&[
            "A HUMAN BONE HAS A GREATER “ULTIMATE STRENGTH”",
            "THAN THAT OF CONCRETE. (",
        ]);

        assert_eq!(marked, vec![true, true]);
    }

    /// **A part opener's section list prints no full stop anywhere**, so it stays prose. Measured over the
    /// book: 917 capitals-only runs, 113 carrying a terminator and 804 not, and these are the 804.
    #[test]
    fn a_section_list_is_not_a_caption() {
        let marked = marks(&[
            "GENERAL CONCEPTS GENERAL CONCEPTS",
            "FRAME OF REFERENCE",
            "KINEMATICS AND DYNAMICS",
            "DENSITY AND VOLUME",
            "CONSERVATION LAWS",
        ]);

        assert_eq!(marked, vec![false; 5]);
    }

    /// `WORK AND ENERGY WORK AND ENERGY` is six tokens on one line, so the token bound would have lifted a
    /// section name out of the list and left its doubling uncollapsed.
    #[test]
    fn a_six_token_section_name_is_not_a_caption() {
        assert!(!is_caption_paragraph("WORK AND ENERGY WORK AND ENERGY"));
        assert!(!is_caption_paragraph("KINEMATICS AND\nPARTICLE DYNAMICS"));
    }

    /// **The credit rides on the caption's own line** (task `00315`, the reader's `00022`). Page 28 prints
    /// the caption and `(Corbis. Reproduced by permission.)` as one line, and the credit is mixed case, so the
    /// case test has to take it off before it reads the caption.
    #[test]
    fn a_figures_credit_does_not_break_the_caption() {
        assert!(is_caption_paragraph(
            "SINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY ARE EASILY ABLE TO COMPUTE ITS DENSITY—APPROXIMATELY 5 G/CM3. (Corbis. Reproduced by permission.)"
        ));
        assert!(!is_capitals("Of course, the object being (see page 28)"));
        assert_eq!(without_credit("A SIMPLE MACHINE. (Photograph by Vince Streano/Corbis.)"), "A SIMPLE MACHINE. ");
        // **The marked form is read as a credit too**, and the measurement is the reader's own: on the page's own
        // indents **10** of the **34** joins were a credit glued onto a sentence.
        assert!(is_a_credit_block("_(AFP/Corbis. Reproduced by permission.)_"));
        assert!(is_a_credit_block("_Collection/Photo Researchers, Inc. Reproduced by permission.)_"));
        assert!(is_a_credit_block("_permission.)_"));
        // **A mark inside a prose paragraph is not the whole block**, so the sentence may run into it.
        assert!(!is_a_credit_block("…a relatively narrow wing span with a long chord line yields the fastest speeds."));
        assert!(!is_a_credit_block("B-2 “Stealth” bomber—do not have tails."));
        assert!(!is_a_credit_block("_a mark _ and another_"));
    }

    /// **A bare credit is not prose** (task `00315`, `00014` → `00015`). The credit's own full stop was the
    /// chunk's last sentence end, so `…it would seem reasonable—on the` was left dangling and the next chunk
    /// opened `surface of it, at least—…`.
    #[test]
    fn a_bare_credit_is_a_caption_paragraph() {
        assert!(is_caption_paragraph("(The Bettmann Archive. Reproduced by permission.)"));
        assert!(!is_caption_paragraph("The archive photographs the stone. (The Bettmann Archive.)"));
    }

    /// **The figure line under the caption is peeled with it** (task `00315`, the reader's mid-sentence
    /// chunks). 43 chunks opened mid-sentence and **12** had a caption at the foot, each followed by
    /// `![figure](…)`, so peeling only the last paragraph left the caption's full stop closing the chunk.
    #[test]
    fn a_figure_line_is_peeled_with_the_caption_above_it() {
        let text = "Of course, the object being\n\nSINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY CAN COMPUTE ITS DENSITY. (Corbis.)\n\n![figure](figures/p00029-00.png)";
        let (body, trailing) = split_trailing(text);

        assert_eq!(body, "Of course, the object being");
        assert!(trailing.contains("SINCE SCIENTISTS KNOW"), "the caption is peeled: {trailing}");
        assert!(trailing.contains("![figure](figures/p00029-00.png)"), "the figure is peeled: {trailing}");
    }

    /// **The caption and the figure line are one paragraph**, with no blank line between them — the shape the
    /// 12 chunks had after the first version of the peel.
    #[test]
    fn a_caption_and_a_figure_line_in_one_paragraph_are_peeled() {
        let text = "Of course, the object being\n\nSINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY CAN COMPUTE ITS DENSITY.![figure](figures/p00029-00.png)";
        // The same paragraph read as two lines, which is the shape the chunks carry.
        let two_lines = "Of course, the object being\n\nSINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY CAN COMPUTE ITS DENSITY.\n![figure](figures/p00029-00.png)";
        assert_eq!(split_trailing(two_lines).0, "Of course, the object being", "two lines peel too");
        let (body, trailing) = split_trailing(text);

        assert_eq!(body, "Of course, the object being");
        assert!(trailing.contains("![figure]("), "the figure stays with the caption: {trailing}");
    }

    /// **A number is not a caption.** Digits have no case, so `-459.67°F (-273.15°C).` passes the case test.
    #[test]
    fn a_figure_label_is_not_a_caption() {
        assert!(!is_caption_paragraph("-459.67°F (-273.15°C)."));
        assert!(!is_caption_paragraph("1.356 J."));
        assert!(!is_caption_paragraph("Q162.K678 2001"));
    }

    /// A caption that ends on a question mark is still a caption, and the question mark is on the run's
    /// **second** line, which is why the run and not the line carries the signal.
    #[test]
    fn a_question_mark_closes_a_caption() {
        assert!(is_caption_paragraph(
            "HOW DOES A GIGANTIC STEEL SHIP, SUCH AS THE SUPERTANKER PICTURED HERE, STAY AFLOAT, EVEN THOUGH IT\nHAS A WEIGHT DENSITY FAR GREATER THAN THE WATER BELOW IT?"
        ));
    }

    /// Prose in mixed case is never a caption, however many tokens it runs to.
    #[test]
    fn mixed_case_prose_is_not_a_caption() {
        let marked = marks(&["The volume of a cube can be obtained by multiplying length by width by height."]);

        assert_eq!(marked, vec![false]);
    }

    /// The trailing caption is peeled and the body keeps everything before it.
    #[test]
    fn a_trailing_caption_is_split_off_the_body() {
        let text = "The volume of a cube can be obtained.\n\nSINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY CAN COMPUTE ITS DENSITY.";
        let (body, trailing) = split_trailing(text);

        assert_eq!(body, "The volume of a cube can be obtained.");
        assert_eq!(trailing, "SINCE SCIENTISTS KNOW EARTH'S MASS AS WELL AS ITS VOLUME, THEY CAN COMPUTE ITS DENSITY.");
    }

    /// **A caption in the middle is not peeled** — the prose before it stays with it.
    #[test]
    fn a_middle_caption_leaves_the_body_whole() {
        let text = "Prose that runs on and on and on. More prose here.";
        let (body, trailing) = split_trailing(text);

        assert_eq!(body, text);
        assert!(trailing.is_empty());
    }

    /// A section list at the foot of a chunk is **not** peeled, so the part opener is left as it is.
    #[test]
    fn a_section_list_at_the_foot_is_not_a_trailing_caption() {
        let text = "The part opens here.\n\nGENERAL CONCEPTS\nFRAME OF REFERENCE";
        let (body, trailing) = split_trailing(text);

        assert_eq!(body, text);
        assert!(trailing.is_empty());
    }

    /// **The reader's own page** (task `00339`, round 5): the caption is fused into the sentence around it and
    /// the picture carries `Description: [pending]` in place of it.
    #[test]
    fn a_caption_fused_into_the_sentence_is_lifted_out_of_it() {
        let line = "…by moving a fully loaded ship single-handedly with the use of a lever, while remaining seated some distance away. THE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER, IS A SIMPLE MACHINE THAT PERFECTLY ILLUSTRATES THE";

        let (prose, caption) = lift(line).expect("the page prints a caption");

        assert_eq!(
            caption,
            "THE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER, IS A SIMPLE MACHINE THAT PERFECTLY ILLUSTRATES THE",
            "the book's own words travel as the caption"
        );
        assert!(prose.ends_with("away."), "the prose keeps its own sentence end: {prose}");
        assert!(!prose.contains("HYDROELECTRIC"), "the caption is out of the prose");
    }

    /// **A caption the page prints twice is one caption** (task `00339`, round 10) — the running head set on one
    /// baseline and lifted whole. Measured on the reference book: **2** of the **64** lifted captions carry the run
    /// doubled, `GENERAL CONCEPTS GENERAL CONCEPTS` and `WORK AND ENERGY WORK AND ENERGY`.
    #[test]
    fn a_doubled_running_head_carries_the_name_once() {
        let line = "the student can measure the density of a body. GENERAL CONCEPTS GENERAL CONCEPTS";

        let (_, caption) = lift(line).expect("the page prints a caption");

        assert_eq!(caption, "GENERAL CONCEPTS", "the name travels once");
    }

    /// **An odd-length run is left as the page printed it**, because there is no half to take and a halving would
    /// invent a name the book does not print.
    #[test]
    fn an_odd_length_doubling_is_left_as_the_page_printed_it() {
        let line = "the student can measure the density of a body. ENERGY AND ITS USES ENERGY";

        let (_, caption) = lift(line).expect("the page prints a caption");

        assert_eq!(caption, "ENERGY AND ITS USES ENERGY", "the page's own words travel whole");
    }

    /// **Prose comes before the run, and that is the furniture guard** — a section name is all capitals too and
    /// lifting it would take the heading out of the chapter.
    #[test]
    fn a_section_name_with_no_prose_before_it_is_not_a_caption() {
        assert!(lift("AMERICA AND CHINA: FRAME OF REFERENCE").is_none());
        assert!(lift("KINEMATICS AND DYNAMICS").is_none());
    }

    /// **Furniture above the run is furniture, not prose** — a part opener's list is consecutive capitals, and
    /// reading the line above as prose would promote the line below to a caption. The shape is two lines, because
    /// that is how the page prints it.
    #[test]
    fn a_run_under_another_capitals_line_is_not_a_caption() {
        assert!(lift("GENERAL CONCEPTS\nWORK AND ENERGY").is_none());
        assert!(lift("KINEMATICS AND PARTICLE\nPOINTING THE WAY TOWARD").is_none());
    }

    /// **The prose ahead of a caption may be the line above it**, and that is the measurement the page walk is
    /// for: Pdfium prints the caption as a line of its own between two prose lines, so a per-line guard read it
    /// as a section name and took only 11 of 146 pictures.
    #[test]
    fn a_caption_line_between_two_prose_lines_is_lifted() {
        let page = "He demonstrated the lever by moving a loaded ship.\nTHE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER, IS A SIMPLE MACHINE\nThe machine transmits force.";

        let (prose, caption) = lift(page).expect("the page prints a caption");

        assert_eq!(caption, "THE LEVER, LIKE THIS HYDROELECTRIC ENGINE LEVER, IS A SIMPLE MACHINE");
        assert!(!prose.contains("HYDROELECTRIC"), "the caption is out of the prose: {prose}");
    }

    /// **The run stops at the first lowercase word**, so a caption followed by prose on the same line carries
    /// the caption and not the sentence after it.
    #[test]
    fn a_caption_followed_by_prose_carries_the_caption_only() {
        let line = "The ship stays afloat. WHEN BILLIARD BALLS COLLIDE, THEIR HARDNESS RESULTS IN the prose after";

        let (prose, caption) = lift(line).expect("the page prints a caption");

        assert_eq!(caption, "WHEN BILLIARD BALLS COLLIDE, THEIR HARDNESS RESULTS IN");
        assert!(prose.contains("The ship stays afloat."), "the prose before it stays");
        assert!(prose.contains("the prose after"), "the prose after it stays");
    }

    /// **The cut closes the seam**, so removing the caption does not print a double space where it was.
    #[test]
    fn the_cut_closes_the_seam_and_leaves_no_double_space() {
        assert_eq!(cut("One sentence. THE CAPTION RUN HERE. Another.", "THE CAPTION RUN HERE."), "One sentence. Another.");
    }
}