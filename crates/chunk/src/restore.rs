//! The repair: one suspect line, what the page prints, and the corrected line (task `00367`).
//!
//! One concern: **the judgement and the check**, in that split the reader's architecture rule fixes. The pipeline has
//! no agentic CLI looping over problems — *"cruncher has to depend on its own deterministic + model orchestration"* —
//! so this module holds what the model is asked and what its answer has to pass, and the route that reads a chapter
//! and writes one back is `crates/cli`. That is the same split [`super::redraw`] carries.
//!
//! **The program counts and the model repairs.** The reader, 2026-12-20: *"Glued and split words will be fixed by the
//! model not deterministically because the current programmatic repairs are already at peak, any more changes to the
//! rules will break existing fixes so far as our tests show."* [`crate::defects`] states the same reason for keeping
//! the defect classes model-free — the generative legs drift **2.6%** of tokens between two runs on the same page —
//! so the count is reproducible and the repair is not required to be.
//!
//! **The answer is checked and refused, not smoothed over.** A model asked to repair one line can answer with a
//! paragraph, with a heading, or with the line unchanged because it read nothing wrong. [`answer`] names which of
//! those happened, so a refusal is a fact the route reports and not a quiet substitution.
//!
//! **What the page prints travels with the question** when the crop located it, and the question says why: the page
//! is the author's own copy, and the chapter's line is the text layer's reading of it. Where the page prints the
//! phrase nowhere the question says so, and the model is asked to repair the line on its own evidence — which is the
//! case a split or a glued word lands in, because the page prints neither form the chapter carries.

use crate::suspicions::Suspect;

/// What a repair is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// Which rule raised the line, so the question can name the kind of defect.
    pub rule: &'static str,
    /// The chapter's own line, verbatim.
    pub line: String,
    /// What the page prints where the line stands, when the page was found. `None` when it was not.
    pub printed: Option<String>,
    /// **Whether the model is asked to think before it answers**, and the route sets it from
    /// [`thinks`] — the line's own length is the only thing the route knows before the call.
    pub thinking: bool,
}

impl Ask {
    /// One suspicion, taken as it was raised.
    #[must_use]
    pub fn from(suspect: &Suspect, line: &str, printed: Option<String>) -> Self {
        Self { rule: suspect.rule, line: line.to_string(), printed, thinking: thinks(line) }
    }
}

/// **The line length the reasoning is worth paying for** (task `00374`, step 4).
///
/// Below it a short line is answered straight away, because the reasoning is the cost and not the answer: measured on
/// the live endpoint, the same ask returned **1 392** characters of reasoning and **585** completion tokens with the
/// switch left on, and **291** and **59** with it off — the same answer, a tenth of the tokens, and **0.9–2.5 s**
/// against **11.1–14.6 s**.
///
/// **The figure is a floor and not a majority**, and the measurement is why. The repaired lines of the last run are
/// **166** long and their median is **823** characters, so **132** of them run past this cut: the routing takes the
/// thinking off a short line and leaves the long ones exactly as every earlier figure was taken.
pub const THINKING_CUTOFF: usize = 200;

/// **Whether a line is short enough to be answered without thinking.**
#[must_use]
pub fn thinks(line: &str) -> bool {
    line.chars().count() > THINKING_CUTOFF
}

/// **The shortest word the page can be searched for.** A single letter is printed on every page, so a one-letter
/// suspect locates a block that carries nothing and the repair reads the wrong line.
pub const SEARCH_MINIMUM: usize = 3;

/// **The characters a page does not print**, and the word a suspect leaves once they are taken out.
///
/// **This is what 65% of the first run was missing, and the measurement is the reason.** Of 245 lines answered, 159
/// came back *the page prints it nowhere* — because the word searched for was `_Reprod__uced`, `T_B__x_` and
/// `(1.22)_T__A_,`: the emphasis run **as the chapter carries it**, marks and all. The page prints `Reproduced`, `T`
/// over `B x`, and no page prints a doubled underscore. So the search takes the marks out before it looks, and a
/// word with nothing left in it answers [`SEARCH_MINIMUM`] and is reported rather than searched for.
const MARKS: [char; 5] = ['_', '*', '^', '~', '`'];

/// **The word a page can be searched for**, with every mark the chapter carries taken out. `None` where too little
/// is left to find.
#[must_use]
pub fn searchable(word: &str) -> Option<String> {
    let bare: String = word.chars().filter(|character| !MARKS.contains(character)).collect();
    let trimmed = bare.trim();

    (trimmed.chars().count() >= SEARCH_MINIMUM).then(|| trimmed.to_string())
}

/// **The largest number of words one line offers the page**, and the reason is that the search is per page per word.
///
/// [`Catalog::locate_on`] walks a page's text layer for each word it is given, so an unbounded list turns one line
/// into a walk over every page of the chapter for every run in it. Six is past the longest measured line's own run
/// count and keeps the walk bounded.
pub const KEY_LIMIT: usize = 6;

/// **The words a line offers the page, in the order they are asked for** — and the measurement is the two failures
/// this replaces.
///
/// *Who Really Rules the World* lost **10** of **40** lines before a call was made: **5** carried no word of
/// [`SEARCH_MINIMUM`] characters once the emphasis marks came off, and **5** were a word the page printed nowhere.
/// All **10** recorded page **0**, so no picture was cut and the model was never asked — the loss is in the key and
/// not in the answer.
///
/// **The flagged word first, and the line's own letter runs after it.** The scan raises the word a mark sits in, so
/// `Lodg**e` arrives as one run while the page prints `Lodge`; the bare form is the first candidate and is what every
/// earlier figure was taken with, so nothing that already works changes. Where that leaves too little — `**` standing
/// alone, five times in this book — the line's own runs answer instead, marks taken out first so `Lodg**e` is read as
/// `Lodge` and not as `Lodg` and `e`.
///
/// **Longest first, and the order is the reason.** A reader looking for a line on a page searches for its longest
/// word, and a fixed order keeps the answer deterministic rather than chosen.
#[must_use]
pub fn keys(line: &str, flagged: &str) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();

    if let Some(word) = searchable(flagged) {
        candidates.push(word);
    }

    let bare: String = line.chars().filter(|character| !MARKS.contains(character)).collect();
    let mut runs: Vec<String> = bare
        .split(|character: char| !character.is_alphanumeric())
        .flat_map(searchable)
        .collect();

    runs.sort_by(|left, right| {
        right.chars().count().cmp(&left.chars().count()).then_with(|| left.cmp(right))
    });

    for run in runs {
        if candidates.len() >= KEY_LIMIT {
            break;
        }
        if !candidates.contains(&run) {
            candidates.push(run);
        }
    }

    candidates
}

/// **The page a line belongs to, when no page prints the word** — the chapter's own claim, taken by proportion.
///
/// **The claim is already in the entry**, off `map.yaml`, and it is the same list the search runs over, so the fallback
/// reads the book where the book says the line is and not somewhere guessed. The line's position inside its chapter
/// fixes the page inside the chapter's range: a line a third of the way down a chapter that covers pages **12-17**
/// belongs on page **14**.
///
/// **`None` where the chapter claims no page**, which is a fact the report carries rather than a page invented.
#[must_use]
pub fn page_for(position: usize, total: usize, claimed: &[u32]) -> Option<u32> {
    let count = claimed.len();
    let first = *claimed.first()?;

    if count == 1 {
        return Some(first);
    }

    let total = total.max(1);
    let step = position.saturating_sub(1).min(total - 1);

    claimed.get(step * count / total).copied().or_else(|| claimed.last().copied())
}

/// **The question put to the model**, in plain words and with the page's own copy beside the chapter's.
///
/// The line is asked for **on its own**, one line and nothing else, because the answer is written back into the
/// chapter at the line it came from and anything longer would take neighbouring prose with it.
#[must_use]
pub fn question(ask: &Ask) -> String {
    let mut out = String::new();

    out.push_str("This is one line of a book, copied from the typeset page by a text reader. ");
    out.push_str(&format!("A check raised it as suspect: **{}**.\n\n", ask.rule));
    out.push_str("The line as the book reads it:\n\n");
    out.push_str(&ask.line);
    out.push_str("\n\n");

    match ask.printed.as_deref() {
        Some(printed) => {
            out.push_str("The same place on the page, printed:\n\n");
            out.push_str(printed);
            out.push_str("\n\n");
            out.push_str("The page is the author's own copy. Repair the line so it reads as the page prints it, ");
        }
        None => {
            out.push_str("The page prints this wording nowhere, so the two disagree and the line is the suspect one. ");
            out.push_str("Repair it so it reads as English, keeping every fact the line already carries. ");
        }
    }

    out.push_str("Keep the book's own marks — _emphasis_, ^superscript^, *bold* — where the line already has them.\n\n");
    out.push_str("Answer with the corrected line only. One line. No heading, no explanation, no quotation marks.\n");
    out.push_str(&format!("Put it between {} and {}.\n\n", crate::answers::OPEN, crate::answers::CLOSE));
    out.push_str(&format!("Example: {}the mass is 5 kg/m^3^ of water{}\n\n", crate::answers::OPEN, crate::answers::CLOSE));
    // The instruction follows the switch, because a model told to think as much as it needs to will spend the budget
    // on thinking when the route has already decided the line is too short to earn it.
    if ask.thinking {
        out.push_str(&format!("Think as much as you need to. Only what sits between {} and {} is read.\n\n", crate::answers::OPEN, crate::answers::CLOSE));
    } else {
        out.push_str(&format!("Answer straight away. Only what sits between {} and {} is read.\n\n", crate::answers::OPEN, crate::answers::CLOSE));
    }

    out
}

/// **The tokens an answer is allowed for its reasoning**, and the measurement is why it is not the size of the answer.
///
/// **A reasoning model spends the budget on its thinking first.** Measured on the same ask twice: at **200** tokens
/// the answer came back **empty** — every token went to the reasoning and the corrected line was never reached — and
/// at **2 000** the same question returned `⟦a planet was weighed on the balance⟧` with **274** characters of
/// reasoning beside it and `finish: stop`. A cap sized for the answer alone therefore buys silence, which the check
/// would report as an empty answer and the run would lose as a line.
pub const TOKENS: u32 = 2_000;

/// **The tokens a line's own length is allowed**, and the measurement is why the budget is not one number.
///
/// **The long line is cut by a short budget.** The same **1 978**-character front-matter line was answered three ways
/// on the same endpoint: at **2 000** tokens the answer stopped mid-ISBN at `0-7876-56` and never reached its closing
/// mark; at **8 000** it came back complete — `finish: stop`, **1 991** characters against the line's own **1 978** —
/// in **69** seconds over **17 571** characters of reasoning. A **42**-character line at **2 120** came back correct
/// in **1.6** seconds. So one flat budget either truncates a long line or spends a minute on a short one, and the
/// budget follows the line it is answering.
pub const TOKENS_PER_CHARACTER: u32 = 3;

/// **The largest budget the leg asks for**, and the reason it is a ceiling and not a formula's end.
///
/// A chapter's longest line measured **2 053** characters, which [`TOKENS_PER_CHARACTER`] already carries past this
/// figure; the ceiling is there for a line longer than any measured one, so the ask cannot run past the endpoint's own
/// output limit on a book nobody has measured yet.
pub const CEILING: u32 = 8_000;

/// **The budget one line's repair is answered under** — the reasoning allowance plus the line's own length.
#[must_use]
pub fn budget(line: &str) -> u32 {
    TOKENS.saturating_add(TOKENS_PER_CHARACTER * line.chars().count() as u32).min(CEILING)
}

/// **The share of the original's words a candidate line carries.** Below it the line is the model's own reasoning or
/// the page's own prose, and neither is the repaired line.
pub const OVERLAP_MINIMUM: f64 = 0.5;

/// **The fewest words an original must carry for a share to mean anything.** One word is printed on every line of a
/// page, so a one-word original would score every candidate at one.
pub const MINIMUM_WORDS: usize = 2;

/// **The answer's line that is the repaired one** — the line carrying the most of the original's words. `None` where
/// no line reaches [`OVERLAP_MINIMUM`], which is the refusal the route reports.
///
/// **The words and not the position**, for the reason [`answer`] gives: a reasoning model puts its reasoning first
/// and quotes the page into the answer, so neither end of a long answer is the line and the count of shared words is
/// the only fact that separates the three.
#[must_use]
pub fn closest(original: &str, candidates: &[String]) -> Option<String> {
    let wanted: Vec<String> = words_of(original);

    // **Two words, and the measurement is why.** The page's own prose carries *the* three times, and counted per
    // occurrence it scored 0.6 against a five-word original and passed a bar meant to exclude it. Distinct words,
    // and an original too short to carry a share — one word is printed on every line of a page.
    if wanted.len() < MINIMUM_WORDS {
        return None;
    }

    let scored: Vec<(f64, &String)> = candidates
        .iter()
        .map(|candidate| {
            let carried: Vec<String> = words_of(candidate);
            let shared = carried.iter().filter(|word| wanted.contains(word)).collect::<std::collections::BTreeSet<_>>().len();

            (shared as f64 / wanted.len() as f64, candidate)
        })
        .collect();

    let best = scored.into_iter().max_by(|left, right| left.0.total_cmp(&right.0))?;

    (best.0 >= OVERLAP_MINIMUM).then(|| best.1.to_string())
}

/// **The words a line carries**, lowercased and with the marks a page does not print taken out — the same reading
/// [`searchable`] runs, so a line and its repair are compared on the same words.
fn words_of(line: &str) -> Vec<String> {
    line.chars()
        .filter(|character| !MARKS.contains(character))
        .collect::<String>()
        .split_whitespace()
        .map(|word| word.to_lowercase())
        .collect()
}

/// **What an answer had to be**, and which of those it failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The answer carried nothing at all.
    Empty,
    /// The answer was more than one line, so writing it back would take the neighbouring prose with it.
    MoreThanOneLine,
    /// The answer carried a mark the line did not have — a heading, an anchor, a list — so it is a new block and
    /// not a repaired one.
    CarriesAMarkTheLineDidNot,
    /// The answer was the line unchanged, which is either the model agreeing or the model having read nothing.
    Unchanged,
}

impl Refusal {
    /// What happened, in the words the route reports.
    #[must_use]
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Empty => "the answer was empty",
            Self::MoreThanOneLine => "the answer ran past one line",
            Self::CarriesAMarkTheLineDidNot => "the answer carried a mark the line did not have",
            Self::Unchanged => "the answer left the line as it was",
        }
    }
}

/// The marks that make a block rather than a line. A line of prose carries none of them.
const BLOCK_MARKS: [&str; 4] = ["=", "[[", "* ", "image::"];

/// **An answer, checked against the line it was asked to repair.**
///
/// Four checks and no rewriting: the answer is taken as given once it passes, because the reader's rule is that the
/// repair is the model's and not the program's — a check that repaired the answer would be the same peak the reader
/// measured the deterministic repairs against.
///
/// **The marks are read before the share test**, for the reason [`crate::answers`] gives: a reasoning model puts its
/// thinking inside the answer, so four of the real entry's first seven lines were refused for running past one line
/// and not one of those four had the repaired line anywhere in it.
pub fn answer(original: &str, reply: &str) -> Result<String, Refusal> {
    let cleaned = strip_quote(reply);

    if cleaned.trim().is_empty() {
        return Err(Refusal::Empty);
    }

    // **The marks first, and the measurement is why.** Of the real entry's first seven lines, four were refused for
    // running past one line and every one of those four opened with the model's own thinking — *"Here's a thinking
    // process to arrive at t"*, *"1. **Analyze the Request:**"* — so the answer is asked to sit between fixed marks
    // and read from wherever they land. The share test is kept as the fallback, for a reply carrying no pair.
    // **The wrapper is taken off the marked text too**, and the measurement is why: the marks are inside the reply, so
    // a wrapper the answer picked up sits **inside** them and [`strip_quote`] on the whole reply never sees it.
    // Measured: a repaired line came back 261 characters against the book's own 259, the two characters being a pair of
    // backticks the answer wrapped the line in — inline literal where the page prints plain prose.
    let chosen: Option<String> = match crate::answers::delimited(&cleaned) {
        Some(marked) => Some(strip_quote(&marked)),
        None => match crate::answers::lines(&cleaned) {
            taken if taken.len() == 1 => Some(taken.into_iter().next().expect("one line")),
            _ => closest(original, &crate::answers::lines(&cleaned)),
        },
    };

    // **An answer carrying a newline is refused, and the measurement is why.** One repaired line came back with the
    // book's own line break inside it, so `write_back` put two lines where the chapter carried one and every later
    // line number in the chapter moved — and the row the route recorded for that line was split by the same break,
    // which is how `restore.tsv` came to hold a chapter named *"November 30 & December 1, 2002"* and a rule named
    // `3.13`. The whole-page fallback makes this likelier than the block crop does: a page in full carries more lines
    // than one block does, so the answer has more of the book to take from it.
    let Some(corrected) = chosen.filter(|line| !line.is_empty() && !line.contains('\n')) else {
        return Err(Refusal::MoreThanOneLine);
    };

    // **The marks are read at the line's opening and nowhere else**, and the measurement is why. Two of the first
    // thirty-one lines were refused for carrying a mark the line did not have, and both carried `=` — the first inside
    // the book's own formula `_V_ = π_r_^2^_h` and the second inside `Velocity = Speed + Direction`. A heading, an
    // anchor, a list marker and a figure all *open* a line; an equals sign inside prose is the book's own arithmetic,
    // and reading it as a heading threw away every repair of a line that carries an equation.
    if BLOCK_MARKS.iter().any(|mark| corrected.starts_with(mark)) {
        return Err(Refusal::CarriesAMarkTheLineDidNot);
    }

    if corrected == original.trim() {
        return Err(Refusal::Unchanged);
    }

    Ok(corrected)
}

/// **What an answer looked like**, cut to a length a report carries.
///
/// **The refusal is right and the figure was blind.** 86 of the first run's 245 lines were refused for running past
/// one line, and nothing in the report said *what* came back — so the count could be read as a bad model and not as a
/// bad ask. The excerpt goes into the row beside the reason, and the run is measured rather than assumed.
pub const EXCERT_CHARS: usize = 40;

/// **What an answer looked like**, its head and its tail both cut to [`EXCERT_CHARS`] characters.
///
/// **Both ends, and not one.** The first run's two refused answers were read at the head and both began with the
/// model's own reasoning — *"The user wants me to correct a single line of text that was"* and
/// *"1. **Analyze the input:**"* — which says where the reasoning is and not where the answer is. The tail is the
/// other half of the measurement, and the rule that follows it is read off both.
#[must_use]
pub fn excerpt(reply: &str, characters: usize) -> String {
    let lines: Vec<&str> = reply.lines().collect();
    let head: String = reply.chars().take(characters).collect();
    let tail: String = reply.chars().skip(reply.chars().count().saturating_sub(characters)).collect();
    let extra = lines.len().saturating_sub(1);

    format!("head {head:?} | tail {tail:?} | {extra} more lines")
}

/// A quotation wrapper the answer picked up, taken off — a model asked for a line often returns it in quotes.
fn strip_quote(reply: &str) -> String {
    let trimmed = reply.trim();

    for pair in [('`', '`'), ('"', '"'), ('*', '*')] {
        if trimmed.len() > 1 && trimmed.starts_with(pair.0) && trimmed.ends_with(pair.1) {
            return trimmed[1..trimmed.len() - 1].trim().to_string();
        }
    }

    trimmed.to_string()
}

/// **The chapter with one line repaired**, every other line untouched.
///
/// The line number is 1-based, which is what [`crate::suspicions`] reports, and a number past the end of the chapter
/// returns the chapter unchanged rather than panicking — the route reports the count and the chapter is written once.
#[must_use]
pub fn write_back(chapter: &str, line: usize, corrected: &str) -> String {
    // A 1-based count has no line zero, so zero is out of range and not the first line. Saturation alone would have
    // mapped it onto line one and replaced the chapter's opening line, which is the worst place to lose a line.
    let target = if line == 0 { usize::MAX } else { line - 1 };

    let mut written: String = chapter
        .lines()
        .enumerate()
        .map(|(index, original)| if index == target { corrected } else { original })
        .collect::<Vec<_>>()
        .join("\n");

    // `lines()` drops the file's own trailing newline, and a chapter file ends with one. It is put back, so a
    // repaired chapter differs from the one it came from at the repaired line and nowhere else.
    if chapter.ends_with('\n') {
        written.push('\n');
    }

    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_names_the_rule_and_carries_the_pages_own_copy_when_there_is_one() {
        let asked = question(&Ask {
            rule: "glued-digit",
            line: "the mass is 5 kg/m3 of water".to_string(),
            printed: Some("the mass is 5 kg/m^3^ of water".to_string()),
            thinking: true,
        });

        assert!(asked.contains("glued-digit"), "the rule is named, got {asked:?}");
        assert!(asked.contains("5 kg/m3"), "the chapter's line travels with it");
        assert!(asked.contains("5 kg/m^3^"), "the page's own copy travels with it");
        assert!(asked.contains("One line. No heading, no explanation, no quotation marks."), "the answer is bounded");
        assert!(
            asked.ends_with("Only what sits between ⟦ and ⟧ is read.\n\n"),
            "the reasoning is allowed and the marks are what is read, got {asked:?}"
        );
    }

    #[test]
    fn a_line_the_page_prints_nowhere_asks_for_a_repair_and_not_a_comparison() {
        let asked = question(&Ask { rule: "lowercase-start", line: "one-third of a cylinder".to_string(), printed: None, thinking: true });

        assert!(asked.contains("The page prints this wording nowhere"), "the disagreement is stated, got {asked:?}");
        assert!(!asked.contains("The same place on the page, printed:"), "no comparison is offered");
    }

    /// **The question follows the switch** (task `00374`, step 4). A line the route has already priced as short is
    /// told to answer straight away, because the instruction is what makes the model spend the budget on thinking.
    #[test]
    fn a_short_line_is_told_to_answer_and_a_long_line_to_think() {
        let short = question(&Ask {
            rule: "lowercase-start",
            line: "one-third of a cylinder".to_string(),
            printed: None,
            thinking: false,
        });
        let long = question(&Ask {
            rule: "lowercase-start",
            line: "one-third of a cylinder".to_string(),
            printed: None,
            thinking: true,
        });

        assert!(short.contains("Answer straight away"), "the short line is not told to think, got {short:?}");
        assert!(long.contains("Think as much as you need to"), "the long line keeps the reasoning, got {long:?}");
        assert!(!thinks("one-third of a cylinder"), "{}", THINKING_CUTOFF);
        assert!(thinks(&"a".repeat(THINKING_CUTOFF + 1)), "{}", THINKING_CUTOFF);
    }

    #[test]
    fn a_repaired_line_passes_and_the_answer_is_taken_as_given() {
        let ok = answer("the mass is 5 kg/m3", "the mass is 5 kg/m^3^");

        assert_eq!(ok, Ok("the mass is 5 kg/m^3^".to_string()), "the program does not touch the repair");
    }

    #[test]
    fn the_repaired_line_is_taken_out_of_a_long_answer_and_not_truncated_at_its_head() {
        // The first run's own shape: the model reasons first and quotes the page after.
        let chosen = answer(
            "the mass is 5 kg/m3",
            "The user wants me to correct a single line of text that was read by a text reader.\nThe paper used in the publication meets the minimum requirements of American National Standard for Information Sciences.",
        );

        assert_eq!(chosen, Err(Refusal::MoreThanOneLine), "neither line carries the original's words");
    }

    #[test]
    fn the_budget_follows_the_line_and_stops_at_the_ceiling() {
        assert_eq!(budget("an planet was weighed"), 2_063, "a short line is answered cheaply");
        assert_eq!(budget(&"x".repeat(1_978)), 7_934, "the measured long line is answered whole");
        assert_eq!(budget(&"x".repeat(100_000)), CEILING, "a line nobody has measured does not run past the endpoint");
    }

    #[test]
    fn the_marked_line_is_taken_from_under_the_models_own_reasoning() {
        // The real entry's own failure: the model reasons out loud and none of its lines carry the repair.
        let chosen = answer(
            "the mass is 5 kg/m3",
            "Here's a thinking process to arrive at the correction.\nThe paper used in the publication meets the minimum requirements.\n\
             ⟦the mass is 5 kg/m^3^⟧",
        );

        assert_eq!(chosen, Ok("the mass is 5 kg/m^3^".to_string()), "the marks carry the line past the reasoning");
    }

    #[test]
    fn a_reasoning_preamble_does_not_stop_the_repair_from_being_taken() {
        let chosen = answer(
            "the mass is 5 kg/m3",
            "The user wants me to correct a single line of text.\nThe mass is 5 kg/m^3^.",
        );

        assert_eq!(chosen, Ok("The mass is 5 kg/m^3^.".to_string()), "the line carrying the words is the repair");
    }

    #[test]
    fn the_share_of_the_originals_words_is_the_bar_and_it_is_measured() {
        let candidates: Vec<String> = vec![
            "The user wants me to correct a single line.".to_string(),
            "The mass is 5 kg/m^3^.".to_string(),
            "The paper used in the publication.".to_string(),
        ];

        assert_eq!(closest("the mass is 5 kg/m3", &candidates).as_deref(), Some("The mass is 5 kg/m^3^."));
        assert_eq!(closest("a", &candidates), None, "an original with no words answers nothing");
        // The bar is stated at the two candidates above and not asserted against itself: the page's own prose sits
        // below it and the repair above it, which is the fact the constant carries.
    }

    #[test]
    fn an_empty_answer_and_an_unchanged_one_are_both_refused() {
        assert_eq!(answer("the mass is 5 kg/m3", "   "), Err(Refusal::Empty));
        assert_eq!(answer("the mass is 5 kg/m3", "the mass is 5 kg/m3"), Err(Refusal::Unchanged));
    }

    #[test]
    fn an_answer_carrying_the_books_own_line_break_is_refused_so_nothing_moves_under_it() {
        // The measured case: the repaired line came back inside the marks with a break in it, the chapter grew a line,
        // every later line number moved, and the row recorded for that line was split by the same break.
        assert_eq!(
            answer("U.S. Constitution Bill of Rights", "⟦U.S. Constitution Bill of Rights & U.N.\nHuman Rights Declaration⟧"),
            Err(Refusal::MoreThanOneLine)
        );

        // **The unmarked reply is read line by line instead**, so it cannot carry a break into the chapter — the
        // share test takes one line of the answer and the break stays in the report.
        assert_eq!(
            answer("U.S. Constitution Bill of Rights", "U.S. Constitution Bill of Rights & U.N.\nHuman Rights Declaration"),
            Ok("U.S. Constitution Bill of Rights & U.N.".to_string())
        );
        assert_eq!(
            answer("U.S. Constitution Bill of Rights", "⟦U.S. Constitution Bill of Rights & U.N.\nHuman Rights Declaration⟧"),
            Err(Refusal::MoreThanOneLine)
        );
    }

    #[test]
    fn an_equals_sign_inside_prose_is_the_books_own_arithmetic_and_not_a_heading() {
        // The two lines the first run lost: the book's own formula and the book's own velocity equation.
        assert_eq!(
            answer("the volume of a cylinder", "the formula is _V_ = π_r_^2^_h, where _h_ is the height"),
            Ok("the formula is _V_ = π_r_^2^_h, where _h_ is the height".to_string())
        );
        assert_eq!(
            answer("motion was described", "Velocity = Speed + Direction"),
            Ok("Velocity = Speed + Direction".to_string())
        );
    }

    #[test]
    fn an_answer_carrying_a_heading_or_an_anchor_is_a_new_block_and_not_a_repair() {
        assert_eq!(answer("the mass is 5 kg/m3", "== Mass"), Err(Refusal::CarriesAMarkTheLineDidNot));
        assert_eq!(answer("the mass is 5 kg/m3", "[[chapter-00004-mass]]"), Err(Refusal::CarriesAMarkTheLineDidNot));
        assert_eq!(answer("the mass is 5 kg/m3", "* the mass"), Err(Refusal::CarriesAMarkTheLineDidNot));
    }

    #[test]
    fn a_book_mark_inside_the_line_is_kept_and_is_not_a_block() {
        // The marks are asked for, so a repaired line carrying them is the repair working and not a new block.
        assert_eq!(
            answer("the density is kg/m^3^", "the density is kg/m^3^ of sea water"),
            Ok("the density is kg/m^3^ of sea water".to_string())
        );
    }

    #[test]
    fn a_wrapper_sitting_inside_the_marks_is_taken_off_too() {
        // The real entry's own shape: the marks are outside and the backticks are inside them.
        assert_eq!(
            answer("the mass is 5 kg/m3", "⟦`the mass is 5 kg/m^3^`⟧").as_deref(),
            Ok("the mass is 5 kg/m^3^"),
            "the marks are outside and the backticks are inside them"
        );
    }

    #[test]
    fn a_quotation_wrapper_the_answer_picked_up_is_taken_off() {
        assert_eq!(answer("the mass is 5 kg/m3", "`the mass is 5 kg/m^3^`"), Ok("the mass is 5 kg/m^3^".to_string()));
        assert_eq!(answer("the mass is 5 kg/m3", "\"the mass is 5 kg/m^3^\""), Ok("the mass is 5 kg/m^3^".to_string()));
    }

    #[test]
    fn the_repaired_line_lands_on_its_own_line_and_nothing_else_moves() {
        let chapter = "= Title\n\nthe mass is 5 kg/m3\n\na planet was weighed\n";
        let written = write_back(chapter, 3, "the mass is 5 kg/m^3^");

        assert_eq!(written, "= Title\n\nthe mass is 5 kg/m^3^\n\na planet was weighed\n");
        assert_eq!(written.lines().count(), chapter.lines().count(), "the chapter keeps its own length");
    }

    #[test]
    fn a_line_number_past_the_end_returns_the_chapter_and_does_not_panic() {
        let chapter = "= Title\n";

        assert_eq!(write_back(chapter, 99, "replaced"), chapter);
        assert_eq!(write_back(chapter, 0, "replaced"), chapter, "a 1-based count has no zero line");
    }
}

#[cfg(test)]
mod searchable_tests {
    use super::*;

    #[test]
    fn the_marks_a_page_does_not_print_are_taken_out_before_the_page_is_searched() {
        // The first run's own words: 159 of 245 lines came back *the page prints it nowhere* on these.
        assert_eq!(searchable("_Reprod__uced").as_deref(), Some("Reproduced"));
        assert_eq!(searchable("T_B__x_").as_deref(), Some("TBx"));
        assert_eq!(searchable("(1.22)_T__A_(0.707)–100").as_deref(), Some("(1.22)TA(0.707)–100"));
        assert_eq!(searchable("kg/m^3^").as_deref(), Some("kg/m3"), "the chapter's own correct form keeps its digits");
    }

    #[test]
    fn a_word_with_nothing_left_in_it_is_reported_and_not_searched_for() {
        assert_eq!(searchable("x"), None, "a single letter is printed on every page");
        assert_eq!(searchable("___"), None, "a run of marks carries no word");
        assert_eq!(searchable("ab"), None, "two characters are below the bar");
        assert_eq!(searchable("abc").as_deref(), Some("abc"), "three characters is the bar");
    }

    /// **The flagged word keeps its place**, so a line that already resolves is searched for exactly as every earlier
    /// figure was taken with it — the reason the change cannot regress the **26** lines that resolve today.
    #[test]
    fn the_flagged_word_is_offered_first_and_unchanged() {
        let offered = keys("Reproduced by permission of the publisher", "Reprod__uced");

        assert_eq!(offered.first().map(String::as_str), Some("Reproduced"), "the flagged word leads, got {offered:?}");
    }

    /// **The book's own marked runs**, and the measurement is the five lines this book lost on them: `Lodg**e`,
    /// `Table**ts`, `th**e` and `Form**ula` are read as the words the page prints, and not as two halves.
    #[test]
    fn a_mark_inside_a_word_is_read_as_the_word_the_page_prints() {
        let offered = keys("Stay at the Lodg**e Inn", "Lodg**e");

        assert_eq!(offered.first().map(String::as_str), Some("Lodge"), "the marked run resolves to one word, got {offered:?}");
        assert!(
            keys("The Table**ts are listed", "Table**ts").contains(&"Tablets".to_string()),
            "the second marked run is offered too"
        );
    }

    /// **A run of marks alone leaves nothing**, and the line's own words answer instead — the five lines that carried
    /// no word of [`SEARCH_MINIMUM`] characters.
    #[test]
    fn a_line_of_marks_alone_is_searched_by_the_words_it_does_carry() {
        let offered = keys("See the chapter on Waves and Oscillation", "**");

        assert_eq!(offered.first().map(String::as_str), Some("Oscillation"), "the longest word leads, got {offered:?}");
        assert!(offered.contains(&"Waves".to_string()), "the shorter words follow it");
    }

    /// **The list is bounded**, because the search walks a page's text layer per word.
    #[test]
    fn the_offered_words_are_capped() {
        let offered = keys("Alpha Beta Gamma Delta Epsilon Zeta Eta Theta Iota Kappa", "x");

        assert_eq!(offered.len(), KEY_LIMIT, "the walk stays bounded, got {offered:?}");
        assert_eq!(offered.first().map(String::as_str), Some("Epsilon"), "the longest leads, got {offered:?}");
    }

    /// **The duplicate is taken out**, so a word the line carries twice is not walked for twice.
    #[test]
    fn a_word_the_line_carries_twice_is_offered_once() {
        let offered = keys("Water water everywhere", "Water");

        assert_eq!(offered.iter().filter(|word| *word == "Water").count(), 1, "got {offered:?}");
    }

    /// **The fallback reads the book where the book says the line is**, and the claim is `map.yaml`'s own.
    #[test]
    fn the_page_a_line_belongs_to_follows_the_chapters_own_claim() {
        assert_eq!(page_for(1, 6, &[12, 13, 14, 15, 16, 17]), Some(12), "the first line is the first page");
        assert_eq!(page_for(6, 6, &[12, 13, 14, 15, 16, 17]), Some(17), "the last line is the last page");
        assert_eq!(page_for(3, 6, &[12, 13, 14, 15, 16, 17]), Some(14), "a line a third down is a third in");
        assert_eq!(page_for(4, 12, &[58]), Some(58), "a single-page chapter has one answer");
        assert_eq!(page_for(1, 3, &[]), None, "a chapter claiming no page is reported, not invented");
    }
}
