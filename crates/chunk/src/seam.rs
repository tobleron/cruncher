//! The page seam: a word the page break split is rejoined (task `00315`).
//!
//! One concern. A composed page runs out mid-line, so the typesetter splits a word across the break and
//! the text layer hands back two halves: page 9's last line ends `…and the story of the blind men
//! beautifully illus` and page 10 resumes `trate the ways that frame of reference affects perceptions.`
//! Measured over *Science of Everyday Things*, the two halves land in **different chunks** — the first as
//! the carried tail of the sentence cut, the second as the next chunk's first body line — and `chunk.rs`
//! joins the blocks with `\n\n`, so the word never rejoins. The reader named it: a chunk that opens
//! `trate the ways…` is a chunk that opens mid-word.
//!
//! `prose.rs`'s [`prose::close_hyphens`] already closes a break **within** a page — U+00AD outright and the
//! ASCII rule between two word characters. This is the same arithmetic at the seam, and the seam has one
//! signal the interior does not: **whether the next page's first line is a paragraph start.** A book
//! indents a new paragraph, so a line that begins with an indented fragment opens a paragraph and the two
//! halves are unrelated; a line that begins with none continues the previous page's text and the split is
//! the seam's. Both halves of that signal are the page's own, read by `crates/extract` — `PageText.indents`
//! is the leading characters of each indented line — so nothing here knows a book's words.
//!
//! **Measured over five books, the class is universal and its size is not** (2026-12-16, the same route over
//! each book's chunks): seam wedges **115** (*Science of Everyday Things*, 357 chunks), **1 784** (*Netter
//! Atlas*, 183), **3** (*Sacred Geometry*, 15), **24** (*Spinoza*, 60), **68 645** (*Britannica* vol 7, 2
//! chunks — the collapse `00314` records). A rule written against one book's wedges would be wrong on the
//! other four, which is why the decision is a page's own geometry and not a word list.
//!
//! **What is not here.** A page with no text layer — an image the OCR leg substituted text into — has no
//! line geometry, so `crates/ocr` writes no `indents` and this module has nothing to read: the split has no
//! mark to close and the paragraph signal is absent. Those pages are `00289`/`00290`'s, not this one.

use std::collections::HashSet;

use crate::prose::{kept_lines, Furniture, MIN_FRAGMENT_CHARS};
use crate::syntax;

/// The book's own vocabulary — the tokens it prints, taken from its pages.
///
/// **One concern: deciding whether two lines are one word** (task `00315`, residue 1). At the seam the page
/// can answer it, because a new paragraph indents ([`is_continuation`]). **Inside a page it cannot**, and the
/// measurement is why: `…resistance of an object to a` + `change in its motion`, `Quantum Mechanics: Princi` +
/// `ples of Modern Physics` and `…at speeds` + `approaching c` are the same shape, because every line of a
/// justified paragraph ends on a letter and the next opens lowercase. A rule reading that shape fuses
/// `speeds` onto `approaching`, which is the failure the first version of `prose::join_lines` produced.
///
/// **The test is the book itself: the two halves are one word when the book prints the word.** Measured on
/// *Science of Everyday Things*, page 10 runs out at `…beautifully illus` and resumes `trate the ways…`, and
/// **`illustrate` appears 13 times across 36 chunks** of that same book — so the concatenation is a word the
/// book prints. `most` + `important` is not, and neither is `the` + `metric`.
///
/// **Built from the pages, not from the chunks.** The chunks are this leg's own output, so a vocabulary
/// taken from them carries the fusions it would go on to make: the first measurement of the rule read
/// `offorce`, `footand` and `thegovernor` as words, and every one of them is a pair this leg had already
/// fused. The pages hold the halves apart, which is what makes them a reference.
#[derive(Default)]
pub struct Words {
    tokens: HashSet<String>,
}

impl Words {
    /// Every token the pages print, lowercased and reduced to letters.
    #[must_use]
    pub fn from(pages: &[&str]) -> Self {
        let tokens = pages
            .iter()
            .flat_map(|page| page.split(|character: char| !character.is_alphanumeric()))
            .filter(|token| !token.is_empty())
            .map(|token| token.to_lowercase())
            .collect::<HashSet<String>>();

        Self { tokens }
    }

    /// Whether the two halves form a word the book prints.
    ///
    /// Only letters are compared, because the halves carry the typesetter's marks: `Co-noniste` +
    /// `contemporain.` is `co-nonistecontemporain`, and neither half is a word on its own.
    ///
    /// **A trailing hyphen is looked past, and the measurement is why** (task `00383`). `the conser-` +
    /// `vation` is `conservation`, and [`join`] closes the hyphen — but a letter run stops at the mark, so the
    /// head read as nothing and the fused form was never asked for. The hyphen is dropped before the letters are
    /// taken, the same way [`join`] drops it.
    #[must_use]
    pub fn prints_join(&self, previous: &str, following: &str) -> bool {
        let head = trailing_letters(close(previous.trim_end()));
        let tail = leading_letters(following.trim());

        if head.is_empty() || tail.is_empty() {
            return false;
        }

        self.tokens.contains(&format!("{head}{tail}").to_lowercase())
    }

    /// Whether the book prints `token` on its own, letters only.
    ///
    /// **The diagnostic beside the join rule** (`crates/chunk/examples/splits.rs`): the page's own break
    /// byte is sorted into four cells against this — **922** both halves printed, **615** head only,
    /// **784** tail only, **2 006** neither over **4 327** breaks — and the cells overlap, which is the
    /// measurement that says the break does not carry the word boundary. See `engine/text.rs`.
    #[must_use]
    pub fn prints_token(&self, token: &str) -> bool {
        let letters: String = token
            .chars()
            .filter(|character| character.is_alphanumeric())
            .collect::<String>()
            .to_lowercase();

        !letters.is_empty() && self.tokens.contains(&letters)
    }
}

/// **The typesetter's join marks, taken off the end of a line** — the same marks [`join`] closes, so the two
/// halves are read the same way twice and not once. [`wording`] reads the same halves and needs them, which is why
/// this is `pub(crate)` and not private (task `00403`).
pub(crate) fn close(text: &str) -> &str {
    text.trim_end_matches(['-', '\u{ad}'])
}

pub(crate) fn trailing_letters(text: &str) -> String {
    text.chars()
        .rev()
        .take_while(|character| character.is_alphanumeric())
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

pub(crate) fn leading_letters(text: &str) -> String {
    text.chars().take_while(|character| character.is_alphanumeric()).collect()
}

/// The shortest tail a split word can have and still be a fragment rather than a whole word.
///
/// **The bound is three, and it refuses `of`, `an`, `in` and `is`.** A page whose text ends `a matter of`
/// and whose next page opens `thing itself.` is not a split word, and two characters is below the bound.
///
/// **Length does not reach `the`, and the measurement says so.** `…the English system, the` + `metric
/// system is neatly…` is a word boundary, not a split — `the` is three characters, exactly the bound — so
/// the second guard is the page's own: a new paragraph indents on the new page, so [`is_continuation`]
/// answers false and the two blocks stay apart. The two guards are not redundant: length takes the short
/// words wherever the page marks nothing, and the indent takes the word boundary wherever the page marks a
/// paragraph.
pub const MIN_FRACTURED_CHARS: usize = 3;

/// Rejoin the previous page's last block with the next page's first block when the break split a word.
///
/// `None` is the answer whenever the two blocks are separate, and the caller keeps them separate — so a
/// wrong `None` costs a paragraph break and a wrong `Some` costs a fused word. That asymmetry is why every
/// guard here is a **page fact** and not a guess:
///
/// - `continuation` — the next page's first kept line is not an indented paragraph start
///   ([`is_continuation`]);
/// - the previous block ends on a letter, so no sentence, heading, citation or source line is joined;
/// - the book prints the fused form, which is the page's own answer and not a mark on a line.
///
/// **The case and the length are the page's indent, and the reader's choice of 2026-12-26.** The two bounds this
/// function ran — the following block opening lowercase, and the tail reaching [`MIN_FRACTURED_CHARS`] characters —
/// were character tests standing in for a fact about the page, and the page's fact for a break **across** pages is the
/// indent: a new paragraph indents, so `continuation` is false and the two blocks stay apart. Measured over the six
/// produced editions: **881** places end mid-word and continue on a letter, the length bound refuses **129** of them,
/// and the book's own printing alone would license **6** joins — **2** of them a real paragraph break in Rumi
/// (`…born to thee in` over `consequence of every action`) and a capitals table in the encyclopedia (`M. A. C` over
/// `M Ha.`), and the indent is what takes both.
pub fn split_word(previous: &str, following: &str, continuation: bool, words: &Words) -> Option<String> {
    let previous = previous.trim_end();
    let following = following.trim();

    if !continuation || !ends_mid_word(previous) {
        return None;
    }

    // **The break fell inside a word only when the book prints the word** (task `00383`), and the guards above
    // do not say so — they say the sentence runs on, which is `continues`' own case. Measured on *Encyclopedia
    // Britannica*, first hundred: page 18 ends `…the pedestal of which is preserved near the church` and page 19
    // opens `of St Irene.`, and the edition carried **`churchof St Irene`** because every guard passed and the join
    // takes no space out. The book prints `church` and `of` and never `churchof`, so the pair falls through to
    // [`continues`], which takes the break away and keeps the two words apart.
    //
    // **The genuine split still fuses**, and `illustrate` is the measurement behind it: page 9 runs out at
    // `…beautifully illus` and resumes `trate the ways…`, and the book prints `illustrate` **13 times** across 36
    // chunks — so the fused form is a word and the space would be wrong.
    if !joins(previous, following, words) {
        return None;
    }

    Some(join(previous, following))
}

/// **Whether the two halves are one token** — the book's own word, or a reference the typesetter wrapped.
///
/// **The reference exception is `prose::joins`' own**, lifted here so the seam and the page-join carry one test
/// and not two. The book's bibliography wraps an address across lines and the break is the typesetter's:
/// `…https://www.example.org/glos` + `sary/ff/frameref.html>` is one address, and `glosary` is not a word in any
/// book, so the vocabulary alone would put a space inside it and hand the reader two broken addresses.
#[must_use]
pub fn joins(previous: &str, following: &str, words: &Words) -> bool {
    crate::prose::continues_a_reference(following) || words.prints_join(previous, following)
}

/// **Whether the break fell inside a word and straddled a case change** (task `00405`, the reader's own place).
///
/// Page 309 of *Science of Everyday Things*, Volume 2 prints `120 dB: a rock band, for instance, can generate` as
/// **one line**, and the edition carried it as `…much louder than 120 d` over `B: a rock band, for instance…`,
/// because the split landed **between the `d` and the `B`**. [`split_word`] refuses that pair twice over: the
/// continuation opens on a capital, and the tail is one character, under [`MIN_FRACTURED_CHARS`]. Both guards are
/// right for a whole word and wrong here, because the fact is not the shape — it is that **the book prints the
/// joined token**: `dB` is on the page's own line, twice, `120 dB` and `125 dB`.
///
/// **The page's line, and not the case of the letters** (task `00410`, step 5, [`crate::halves`]). The reader took the
/// case and length bounds out of the production of a reading on 2026-12-26 and the page's own line is what replaces
/// them: a split inside `dB` looks like a case change only because the cut landed there, and the fact that decides it
/// is that **the page prints both halves on one line** — page 309 prints
/// `120 dB: a rock band, for instance, can generate` as **one** line.
///
/// **Measured over the six produced editions**, the case tests were never load-bearing: **754** of the **881** places
/// that end mid-word and continue on a letter open on a capital, and this rule reaches **1** line, because the book's
/// own printing refuses the other **753**. So the reading below is the page's where the page has lines, and the case
/// tests only where it does not — `None` keeps the reading every rule was measured against.
///
/// **The length bound goes with them**, on the same measurement: `…subject to constructive or destructive inter` over
/// `PERIOD: For wave motion…` (page 289) is not on one line of the page, so the page refuses it where the length bound
/// had to. `…120 d` is on one line and the page carries it.
#[must_use]
pub fn completes_a_split_word(
    previous: &str,
    following: &str,
    words: &Words,
    halves: &crate::halves::Halves,
) -> bool {
    let previous = previous.trim_end();
    let following = following.trim_start();

    let tail = previous.split_whitespace().next_back().unwrap_or_default();

    ends_mid_word(previous)
        && tail.chars().count() < MIN_FRACTURED_CHARS
        && halves
            .carries(previous, following)
            .unwrap_or(
                previous.chars().last().is_some_and(char::is_lowercase)
                    && following.chars().next().is_some_and(char::is_uppercase),
            )
        && words.prints_join(previous, following)
}

/// Whether the carried tail runs on into the next block, **at a word boundary**.
///
/// **The cut can land between two whole words** (task `00315`, residue 1), and the measurement is what
/// separates it from a split. Of the eleven wedges that survived *Science of Everyday Things*, every one ends
/// the carry on a whole short word — `…the resistance of an object to a`, `…throughout the universe, there
/// is`, `Rather, it` — and the next chunk opens lowercase, so the sentence runs on and the paragraph break is
/// the defect. [`split_word`] refuses those by length, and without this they would stay broken: the sentence
/// is whole and the two words are separate, so the join takes **no space out** and only the break away.
///
/// A heading, a citation and a source line are not prose, and a capitalised opening — a run-in title, a new
/// sentence — is not a continuation. **An open bracket is the exception, and the reader named it**
/// (2026-12-19): the front matter's own bibliography prints
/// *_Best Literature By and About Blacks_ (Gale,* at the foot of one page and *Introduction 2000);* at the head
/// of the next, so one citation is printed as two paragraphs and the capitalisation gate refuses exactly that
/// pair. A bracket left open by the previous block is a sentence still inside itself, whatever the next block
/// opens with.
///
/// **And the page's own answer outranks all three** (2026-12-20). Where the page says the next line is not an
/// indented paragraph start, the sentence carries on whatever that line opens with — a digit, a capital, a
/// bracket — because the page has answered the question the character tests were guessing at. `continuation`
/// false is the page marking a paragraph start, and then the readings above hold unchanged.
///
/// **A list is not a sentence, in either direction** (the reader's review, 2026-12-20). Page 3 of the carried book
/// ends `500–dc21 2001050121` and page 4 opens with the contents column, so the page's own answer said
/// *continuation* and the tail ran on into the first entry: `500–dc21 2001050121 - Introduction — v`, one line
/// carrying a catalogue number and a contents entry. The page answers whether a **paragraph** starts and it has
/// nothing to say about a **list** — the entry is not the sentence above it, and the entry above it is not the
/// sentence below. Measured over the whole book the join fires on **1** line, and it is that one.
#[must_use]
pub fn continues(previous: &str, following: &str, continuation: Option<bool>) -> bool {
    let previous = previous.trim_end();
    let following = following.trim();

    // **A term the page defines is not the sentence above it** (task `00401`, the reader's own `7.8`). A glossary
    // panel printed in a page's side column is read in sequence by the text layer, so the page above ends mid-clause
    // and the panel's first entry arrives as the next page's opening line — and the join took it for the sentence's
    // tail. Measured on *Science of Everyday Things*, Volume 2: page 37 ends *"…Not only is “pushing” irrelevant to
    // the operation of"* under the running head, page 38 opens `CONSERVATION LAWS: A set of principles…`, and the two
    // came back as one line of **1 486** characters carrying both. **5** such lines are in the assembled book and the
    // vision pass confirmed the shape on the page.
    //
    // **The reasoning is `00387`'s own, lifted from a list to an entry.** *"The page answers whether a paragraph
    // starts and it has nothing to say about a list — the entry is not the sentence above it, and the entry above it
    // is not the sentence below."* A definition is the same case: the panel is the page's apparatus and not the
    // body's continuation, and the four refusals above are the same kind of answer.
    //
    // **It reads the written mark and not the page's**, for the reason [`syntax::is_a_definition`] gives — the page
    // prints `CONSERVATION LAWS:` and the edition carries `CONSERVATION LAWS::`, and the page's own pattern matches
    // neither.
    if syntax::is_heading(following)
        || syntax::is_emphasis(following)
        || syntax::is_figure_furniture(following)
        || syntax::is_item(following)
        || syntax::is_a_definition(following)
        || syntax::is_item(previous)
    {
        return false;
    }

    // **The page's own answer is enough, and the opening character is not a gate** (the reader, 2026-12-20:
    // *"Explain the newline here?"*). Page 12 ends `In the above discussion—and indeed throughout` and page 13
    // opens `10, numeration system is taken for granted.`, so one sentence was printed as two paragraphs and the
    // reader saw the break. Both gates refused it on a **character**: the continuation opens on a digit, so
    // `starts_lowercase` is false and `bracket_open` is false — while the page had already answered the
    // question, that line not being an indented paragraph start.
    //
    // **The character tests stay, for a page that cannot say.** `continuation` false is the page marking a
    // paragraph start, and the old reading then holds: a capitalised opening is a new sentence and the two stay
    // apart. So the join widens only where the page has spoken, which is this module's own rule — the decision
    // is a page's geometry and not a character's, and no book is named in it.
    // **The page carries the sentence past a closing bracket, and the mark stands where the page cannot say** (task
    // `00410`, step 5). The bracket is not a mark that ends a thought, so the page's own answer takes the sentence on;
    // `None` is the page saying nothing — no indents on the page, or no page at all, as at a chunk seam — and then
    // [`ends_on_a_mark`] and the two character tests below are the reading every rule was measured against. The
    // measurement is the encyclopedia's page 95, which carries no indents: read as the page marking a paragraph start
    // the sentence split at `…by The Sea Lions (1849)` and `and finally by The Ways of the Hour (1850)`, one sentence
    // printed as two paragraphs.
    // **`Some(false)` is the page marking a paragraph start**, and it is the only answer the bracket takes as a
    // refusal; `None`, the page saying nothing, lets the mark stand. **The disjunction keeps the old reading**, where
    // the page has spoken and said so — the measurement is `prose`'s own two-column page, taken as a continuation it
    // joined the two columns into one block.
    (ends_on_a_mark(previous) || (closes_a_parenthetical(previous) && continuation != Some(false)))
        && (continuation.unwrap_or(false) || bracket_open(previous) || starts_lowercase(following))
}

/// **Whether the previous block leaves a bracket open** — a `(` or `[` with no closing partner in it.
///
/// The count is over the whole block, because the open bracket may sit several words from the break: the
/// measured case carries three closed citations and then `(Gale,`, which is the fourth left open.
fn bracket_open(previous: &str) -> bool {
    previous.matches('(').count() > previous.matches(')').count()
        || previous.matches('[').count() > previous.matches(']').count()
}

/// Whether the previous block stopped **inside a sentence**, and not at its end.
///
/// **A comma, a semicolon and a colon carry on; a full stop does not**, and `00015` is the measurement. The
/// reader named that chunk: p15's last line is `…Galileo and later Newton,` and p16's first is
/// `through their studies…`, so one sentence is printed as two paragraphs — and the reason the seam missed it is
/// that `is_alphanumeric` refuses a comma, which is the mark the sentence stops *on* rather than *at*.
///
/// **`Mass is conserved.` + `and charge is conserved.` stays apart**, and that is the test the full stop keeps:
/// a sentence ending on a full stop is a sentence ending, and joining it would run two thoughts together.
// **The ellipsis carries on too, and the measurement is the reader's own chunk** (task `00331`, rule 17). The
/// text layer prints it two ways — U+2026 and three ASCII dots — and `00015` carries the second: its last line
/// ends `…for most people, to whom Newtonian physics...` and `00016` opens `were perfectly comprehensible…`, so one
/// sentence is printed as two paragraphs. Measured over the **362** page breaks of the carried **363**: **35** open
/// lower-case, **30** of them end on a full stop and stay apart by the test above, **4** carry a figure citation
/// as the page's last prose block, and the **1** left is this one.
///
/// **A closing bracket is not a mark that ends a thought** (task `00410`, step 5, on `00405`'s place). Page 336 prints
/// `A period (represented by the symbol T) is` / `the amount of time required to complete one…` as one paragraph and the
/// edition carried them as two, because the bracket read as a full stop. **The page answers it and not the character:**
/// the page prints **10** paragraph starts on that page and neither half is among them, so `continues` takes the
/// sentence on past the bracket on the page's own answer, which is [`is_continuation`].
///
/// **The bracket is read by [`closes_a_parenthetical`] instead**, and the page decides where it is read. A full stop
/// still ends, so `00015`'s reading is unchanged.
#[must_use]
pub fn ends_on_a_mark(previous: &str) -> bool {
    let tail = previous.trim_end();

    tail.ends_with('…') || tail.ends_with("...") || tail.chars().last().is_some_and(|character| {
        character.is_alphanumeric() || matches!(character, ',' | ';' | ':')
    })
}

/// **Whether the block closes a parenthetical** — a `)` or a `]` on its last line (task `00410`, step 5).
///
/// The mark is the reader's own place, page 336's `A period (represented by the symbol T)`, and it is **not** a mark
/// that ends a thought: the bracket closes a parenthetical and the sentence runs on past it. So the mark is read here
/// and the page decides, in [`continues`], rather than the character deciding on its own — the same ordering the
/// reader took the other two exposed rules by on 2026-12-26.
#[must_use]
pub fn closes_a_parenthetical(previous: &str) -> bool {
    previous.trim_end().chars().last().is_some_and(|character| character == ')' || character == ']')
}

/// Whether a page's first kept line continues the previous page rather than opening a paragraph.
///
/// True when the line is not the start of an indented paragraph, and false when the page marks no
/// paragraph starts at all — a page with no `indents` cannot say, and **a page that cannot say is read as a
/// continuation**, because the alternative reading is that every page opens a new paragraph and no split
/// word is ever rejoined. The book's own furniture is taken out first (`prose::kept_lines`), so a running
/// head or a section name does not answer the question in place of the body's first line.
pub fn is_continuation(text: &str, fragments: &[String], furniture: &Furniture) -> bool {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

    kept_lines(&lines, furniture)
        .first()
        .map(|line| !paragraph_start(line, fragments))
        .unwrap_or(false)
}

/// **A line opens a paragraph when the page indented it**: one of the page's fragments leads the line.
///
/// The question is the page's own answer and it is asked in two places — at a page boundary by [`is_continuation`],
/// and **inside** the page by [`crate::prose::join_across_breaks`], which reads the page's indents over the block
/// below a break. The reader, 2026-12-24: *"Let the page decide, inside the page too."*
#[must_use]
pub fn paragraph_start(line: &str, fragments: &[String]) -> bool {
    fragments
        .iter()
        .map(|fragment| fragment.trim())
        .filter(|fragment| fragment.chars().count() >= MIN_FRAGMENT_CHARS)
        .any(|fragment| line.starts_with(fragment))
}

/// The previous block ran out inside a word, so the page ended mid-word.
///
/// A heading, a citation and a source line all fail this: `## Frame of Reference` ends on a letter too, so
/// the heading is refused by its own marker and the citation by its closing parenthesis. **A trailing
/// hyphen passes**, because that hyphen is the typesetter's mark on the same split — `conser-` at the foot
/// of a page is `conservation` continued, and [`join`] closes it the way `close_hyphens` closes it.
fn ends_mid_word(previous: &str) -> bool {
    let ends = previous.chars().last();

    !syntax::is_heading(previous)
        && ends.is_some_and(|character| character.is_alphanumeric() || character == '-' || character == '\u{ad}')
}

fn starts_lowercase(following: &str) -> bool {
    following.chars().next().is_some_and(|character| character.is_lowercase())
}

/// The two halves, without a space — the break fell **inside** the word, so a space would be wrong.
///
/// A trailing hyphen is the same case with a mark on it: `conser-` + `vation` is `conservation`, and the
/// hyphen goes with it, which is `prose::close_hyphens`' own rule applied at the seam.
fn join(previous: &str, following: &str) -> String {
    let tail = previous.trim_end();
    let head = following.trim_start();

    let stripped: String = tail
        .chars()
        .rev()
        .skip_while(|character| *character == '-' || *character == '\u{ad}')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    format!("{stripped}{head}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The measured case (task `00315`, residue 1): page 9 ends `…beautifully illus`, page 10 resumes
    /// `trate the ways…`, and `trate` is not one of page 10's indented paragraph starts.
    #[test]
    fn a_word_split_across_the_seam_rejoins() {
        let words = Words::from(&["illustrate perceptions"]);
        let joined = split_word(
            "On a complex level, syadvada is an illustration of relativity. And the story of the blind men beautifully illus",
            "trate the ways that frame of reference affects perceptions.",
            true,
            &words,
        )
        .expect("the seam split a word and the next line continues it");

        assert!(joined.ends_with("illustrate the ways that frame of reference affects perceptions."));
    }

    /// The two guards, each measured on its own case: a short whole word by length, a word boundary by the
    /// page's own indent.
    #[test]
    fn a_short_whole_word_is_refused_by_length() {
        assert!(split_word("a matter of", "thing itself.", true, &Words::default()).is_none());
    }

    #[test]
    fn a_word_boundary_is_refused_by_the_pages_own_indent() {
        assert!(split_word("the English system, the", "metric system is neatly described.", false, &Words::default()).is_none());
    }

    /// A paragraph start on the next page is a new paragraph, not a continuation.
    #[test]
    fn a_paragraph_start_stops_the_join() {
        assert!(split_word("…beautifully illus", "trate the ways…", false, &Words::default()).is_none());
    }

    /// A heading, a citation and a source line are not prose tails.
    #[test]
    fn a_heading_a_citation_and_a_source_line_are_not_joined() {
        assert!(split_word("## Frame of Reference", "trate the ways…", true, &Words::default()).is_none());
        assert!(split_word("![figure](figures/p00009-00.png)", "trate the ways…", true, &Words::default()).is_none());
        assert!(split_word("*Title added by the pipeline*", "trate the ways…", true, &Words::default()).is_none());
    }

    /// A capitalised first line — a heading, a caption, a run-in title — is not fused onto the tail.
    #[test]
    fn a_capitalised_line_is_not_fused() {
        assert!(split_word("…beautifully illus", "FRAME OF REFERENCE", true, &Words::default()).is_none());
    }

    /// **A contents entry is not the sentence above it** (the reader's review, 2026-12-20). Page 3 ends
    /// `500–dc21 2001050121` and page 4 opens with the contents column, so the page said *continuation* and the
    /// tail ran into the first entry — one line carrying a catalogue number and a contents entry.
    #[test]
    fn a_contents_entry_is_not_joined_onto_the_page_above_it() {
        assert!(!continues("500–dc21 2001050121", "- Introduction — v", Some(true)));
        assert!(!continues("- Introduction — v", "Momentum is conserved.", Some(true)));
    }

    /// **The page's own answer still carries a paragraph on** — the entry refuses a list, not a sentence.
    #[test]
    fn a_paragraph_still_runs_on_where_the_page_says_so() {
        assert!(continues("the correct orientation of left and right is still", "determined by the field.", Some(true)));
    }

    /// **A bracket left open carries on whatever the next block opens with** (task `00352`, the reader's remark
    /// on the front matter: *"There was a new line that was not intended in this part after Gale."*). The
    /// bibliography prints one citation across the page break, and the capitalisation gate alone refused it.
    #[test]
    fn an_open_bracket_rejoins_a_capitalised_continuation() {
        assert!(continues(
            "Among his publications are _When Technology Fails_ (Gale, 1994); _Best Literature By and About Blacks_ (Gale,",
            "Introduction 2000); _Contemporary Novelists,_ _7th ed._ (St. James 2000).",
            Some(false),
        ));
    }

    /// **The gate still holds where no bracket is open** — a closed citation and a capitalised opening stay
    /// apart, which is the run-in title the rule above keeps out.
    #[test]
    fn a_closed_bracket_still_keeps_a_capitalised_line_apart() {
        assert!(!continues(
            "See _Best Literature By and About Blacks_ (Gale, 2000).",
            "Introduction 2000",
            Some(false)
        ));
    }

    /// **The two halves are one word only when the book prints the word** (task `00383`). *Encyclopedia
    /// Britannica*, first hundred: page 18 ends `…the pedestal of which is preserved near the church` and page 19
    /// opens `of St Irene.`, and every guard passed, so the edition carried **`churchof St Irene`**. The book prints
    /// `church` and `of` and never `churchof`, so the pair is refused here and [`continues`] takes the break away
    /// with the two words apart.
    #[test]
    fn a_word_boundary_at_the_seam_is_not_fused_when_the_book_does_not_print_it() {
        let words = Words::from(&["church of irene augustaion"]);

        assert!(split_word("…the pedestal of which is preserved near the church", "of St Irene.", true, &words).is_none());
        assert!(
            continues("…the pedestal of which is preserved near the church", "of St Irene.", Some(true)),
            "the sentence runs on, so the break goes and the words stay apart"
        );
    }

    /// A sentence end is not a split word: the tail already closed.
    #[test]
    fn a_closed_sentence_is_not_joined() {
        assert!(split_word("Mass is conserved at rest.", "The momentum of a system", true, &Words::default()).is_none());
    }

    /// The hyphen case, closed at the seam the way `close_hyphens` closes it inside a page.
    #[test]
    fn a_trailing_hyphen_is_closed_at_the_seam() {
        let words = Words::from(&["conservation momentum"]);
        let joined = split_word("the conser-", "vation of both linear momentum", true, &words).expect("the hyphen closes");

        assert!(joined.ends_with("conservation of both linear momentum"));
    }

    /// An indented line opens a paragraph; an unindented one continues.
    #[test]
    fn the_paragraph_signal_reads_the_pages_own_indents() {
        let fragments = vec!["These two terms, of cour".to_string(), "AMERICA AND CHINA: FRAME".to_string()];

        assert!(paragraph_start("These two terms, of course, are not", &fragments));
        assert!(!paragraph_start("trate the ways that frame of reference affects perceptions.", &fragments));
    }

    /// **The book prints the whole word, so the two halves are one word** (task `00315`, residue 1). The
    /// measured case: page 10 of *Science of Everyday Things* runs out at `…beautifully illus` and resumes
    /// `trate the ways…`, and the book uses `illustrate` elsewhere.
    #[test]
    fn a_split_word_is_a_word_the_book_prints() {
        let words = Words::from(&[
            "the story of the blind men beautifully illus",
            "trate the ways that frame of reference affects perceptions.",
            "a topic that can illustrate the principle in another way",
        ]);

        assert!(words.prints_join("…beautifully illus", "trate the ways…"));
    }

    /// **Two whole words beside each other are not one word** — the shape that made the first version of the
    /// join fuse `speeds` onto `approaching`.
    #[test]
    fn an_ordinary_pair_is_not_a_word_the_book_prints() {
        let words = Words::from(&["Mass itself is relative at speeds", "approaching c, and becomes greater"]);

        assert!(!words.prints_join("…at speeds", "approaching c"));
        assert!(!words.prints_join("the English system, the", "metric system is neatly"));
    }

    /// **A vocabulary taken from the chunks would carry this leg's own fusions**, so the pages are the
    /// reference and an empty one answers nothing.
    #[test]
    fn an_empty_vocabulary_answers_nothing() {
        assert!(!Words::default().prints_join("…beautifully illus", "trate the ways…"));
    }

    /// **A word boundary at the cut is a sentence continuing** (task `00315`, residue 1). Measured on *Science
    /// of Everyday Things*, `…the resistance of an object to a` + `change in its motion` and `Rather, it` +
    /// `reaches its maximum density at 39.2°F` are both mid-sentence, and `split_word` refuses them by length.
    #[test]
    fn a_word_boundary_at_the_cut_continues_the_sentence() {
        assert!(continues("…the resistance of an object to a", "change in its motion—including a calculation.", Some(false)));
        assert!(continues("Rather, it", "reaches its maximum density at 39.2°F", Some(false)));
    }

    /// A capitalised opening, a citation and a heading are not continuations.
    #[test]
    fn a_capitalised_or_marked_opening_is_not_a_continuation() {
        assert!(!continues("…the judgment is made.", "These two terms, of course, have…", Some(false)));
        assert!(!continues("…beautifully illus", "![figure](figures/p00009-00.png)", Some(false)));
        assert!(!continues("…beautifully illus", "## Frame of Reference", Some(false)));
        assert!(!continues("Mass is conserved.", "and charge is conserved.", Some(false)), "a full stop ends a sentence");
        // **The reader's `00015`**, and the marks that carry on are a comma, a semicolon and a colon.
        assert!(continues("…Galileo and later Newton,", "through their studies of the heavens…", Some(false)));
        assert!(continues("…three states of matter;", "and the fourth is plasma", Some(false)));
        assert!(!continues("…Newton,", "## Frame of Reference", Some(false)), "a heading is not a continuation");
        assert!(!continues("…Newton,", "![figure](figures/p00016-00.png)", Some(false)), "a figure is not a continuation");
    }

    /// **A term the page defines is not the sentence above it** (task `00401`, the reader's own `7.8`). Page 37 of
    /// *Science of Everyday Things*, Volume 2 ends *"…irrelevant to the operation of"* under the running head and
    /// page 38 opens `CONSERVATION LAWS: A set of principles…`, so the panel's first entry was taken for the
    /// sentence's tail and the two came back as one line of **1 486** characters.
    #[test]
    fn a_definition_is_not_the_sentence_above_it() {
        let previous = "against which to push. Not only is \u{201c}pushing\u{201d} irrelevant to the operation of";
        let entry = "CONSERVATION LAWS:: A set of principles describing physical properties that remain constant";

        assert!(!continues(previous, entry, Some(true)), "the panel is the page's apparatus and not the sentence's tail");
        assert!(!continues(previous, entry, Some(false)), "the same pair holds apart where the page marks nothing");
        // **A prose opening still carries on**, so the rule narrows the entry and not the join.
        assert!(continues(previous, "and before a universe can even exist", Some(true)));
    }

    /// **The page's own answer carries a continuation that opens on a digit** (the reader, 2026-12-20:
    /// *"Explain the newline here?"*). Page 12 ends `In the above discussion—and indeed throughout` and page 13
    /// opens `10, numeration system is taken for granted.`, so one sentence was printed as two paragraphs and the
    /// reader saw the break. Both character gates refused the pair, because the opening is a digit.
    #[test]
    fn the_page_answers_for_a_continuation_that_opens_on_a_digit() {
        assert!(continues(
            "In the above discussion—and indeed throughout",
            "10, numeration system is taken for granted.",
            Some(true)
        ));
        // **A page marking a paragraph start still holds the pair apart**, so the digit is not a licence to join.
        assert!(!continues(
            "In the above discussion—and indeed throughout",
            "10, numeration system is taken for granted.",
            Some(false)
        ));
    }

    /// **The ellipsis carries on** (task `00331`, rule 17), in both shapes the text layer prints it. The reader's
    /// `00015` is the second: the carried chunk ends `…to whom Newtonian physics...` and `00016` opens
    /// `were perfectly comprehensible…`, so one sentence was printed as two paragraphs.
    #[test]
    fn an_ellipsis_carries_the_sentence_on() {
        assert!(continues(
            "…for most people, to whom Newtonian physics...",
            "were perfectly comprehensible…",
            Some(false)
        ));
        assert!(continues(
            "…for most people, to whom Newtonian physics…",
            "were perfectly comprehensible…",
            Some(false)
        ));
        // **The full stop still ends the sentence**, so the ellipsis is not a licence to join anything.
        assert!(!continues("…the road forward would be a long one.", "one of the world's greatest…", Some(false)));
    }

    /// A page the book prints no paragraph starts for is read as a continuation.
    #[test]
    fn a_page_with_no_indents_is_read_as_a_continuation() {
        let furniture = Furniture::default();

        assert!(is_continuation("Frame of\nReference\ntrate the ways that frame of reference affects.", &[], &furniture));
        assert!(!is_continuation("", &[], &furniture));
    }

    /// **A parenthetical closing is not the end of a thought** (task `00405`, the reader's place). Page 336 prints
    /// `A period (represented by the symbol T) is the amount of time…` as one paragraph and the edition split it at
    /// the bracket, so a full stop still ends a thought while a closing bracket carries on.
    #[test]
    fn a_closing_bracket_carries_the_sentence_on() {
        // **The mark is read off the page and not off the character** (task `00410`, step 5): the bracket closes a
        // parenthetical and the page's answer takes the sentence on past it.
        assert!(closes_a_parenthetical("A period (represented by the symbol T)"));
        assert!(closes_a_parenthetical("…a term [see also Period]"));
        assert!(
            continues("A period (represented by the symbol T)", "is the amount of time required", Some(true)),
            "the page prints ten paragraph starts and neither half is among them"
        );
        assert!(
            !continues("A period (represented by the symbol T)", "is the amount of time required", Some(false)),
            "the page marked a paragraph start, so the bracket carries nothing"
        );
        // **The full stop still ends**, the reading `00015` landed.
        assert!(!ends_on_a_mark("Mass is conserved."));
        assert!(!ends_on_a_mark("…he was an Englishman: Thomas Young (1773-1829)."));
        assert!(!closes_a_parenthetical("Mass is conserved."));
    }

    /// **A split inside a word is read when the page prints the joined form on one line** (task `00410`, step 5, on
    /// `00405`'s measurement). The carried book's page 309 prints `120 dB: a rock band…` as **one** line and the two
    /// halves arrive as `…120 d` over `B: a rock band…`.
    #[test]
    fn a_split_inside_a_word_is_read_when_the_page_prints_the_joined_form() {
        let pages = [
            "Of course, sounds can be much louder than 120 dB: a rock band, for instance, can generate",
            "CONSERVATION OF ELECTRICAL CHARGE: A physical law",
            "a stone falls rapidly on FORCE: The product of mass",
            "interperiod, and the interference",
        ];

        let words = Words::from(&pages);
        let halves = crate::halves::Halves::of(&pages);

        assert!(
            completes_a_split_word("Of course, sounds can be much louder than 120 d", "B: a rock band, for instance", &words, &halves),
            "the page prints dB on the line it split"
        );
        // **A wrapped title is capitals on both sides**, and a pair the page does not print on one line stays apart.
        assert!(
            !completes_a_split_word("CONSERVATION OF ELECTRICAL", "CHARGE: A physical law", &words, &halves),
            "the page carries them on two lines"
        );
        assert!(
            !completes_a_split_word("a stone falls rapidly on", "FORCE: The product of mass", &words, &halves),
            "onforce is not on one line of the page"
        );
        // **Five letters is a word, not a fragment** — and the length bound is the only thing refusing this pair,
        // because there is no indent to read inside a page (task `00405`, the regression on page 289).
        assert!(
            !completes_a_split_word("…subject to constructive or destructive inter", "PERIOD: For wave motion", &words, &halves),
            "the tail is a word the page printed"
        );
    }

    /// **A page with no lines to read falls back to the case tests**, so every reading `00405` measured stands.
    #[test]
    fn a_page_with_no_lines_keeps_the_reading_it_was_measured_against() {
        let pages = ["Of course, sounds can be much louder than 120 dB: a rock band, for instance"];
        let words = Words::from(&pages);
        let halves = crate::halves::Halves::case_only();

        assert!(
            completes_a_split_word("Of course, sounds can be much louder than 120 d", "B: a rock band", &words, &halves),
            "the case change is what a split inside dB looks like"
        );
        assert!(
            !completes_a_split_word("CONSERVATION OF ELECTRICAL", "CHARGE: A physical law", &words, &halves),
            "both halves are capitals"
        );
    }
}