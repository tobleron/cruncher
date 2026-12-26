//! **Whether the two halves of a break are one word or two** (task `00403`).
//!
//! The reader, 2026-12-24, on the section 24.14 report: *"Determine the best heuristics cascaded to resolve the
//! problem. First you need a score of confidence if that is 2 words or 1 word, then you check spelling, then you
//! check sentence symantic sense. Also when you ask the model for the cropped region of the PDF you do not ask if the
//! word is whole or not, you ask if it is cut because of a column or because they are two words. … use the model
//! cropped region question as a last resort."*
//!
//! **The cascade the reader settled, in the order they gave it** (three answers, 2026-12-24, plus the hyphen):
//!
//! 1. **The page first, then the dictionaries.** *"I agree with the page first then dictionaries."*
//! 2. **The page's own mark — the hyphen — and the page's edges decide it.** *"what if the page puts `-` because of
//!    a column hit, this means the page is saying they are 2 words, because the remaining part is on the second
//!    line. Do you still follow the page in that case?"* → a hyphen **inside** a line is hyphenation and the word
//!    continues; a hyphen at the **end of a column** is the column's own break and the two parts stay apart.
//! 3. **The model reads only what the score leaves open**, on a crop of the page at the break, gathered after the cut
//!    and read in one pass.
//!
//! **The measurement that shapes it.** Over the re-cut of *Science of Everyday Things*, Volume 2, **7 426** distinct
//! pairs where the sentence runs on across a break and the page says the line below is not a paragraph start:
//!
//! | Signal | Pairs | What it settles |
//! | --- | --- | --- |
//! | the book prints the fused form | **33** | mixed — `seawater` reads right, `longwavelength` reads wrong |
//! | the fused form is in `wordlist-current.txt` | **57** | too permissive — `highschool`, `flagon`, `andiron` |
//! | the fused form is in `wordlist.txt` | **53** more | the same |
//! | the tail is a derivational suffix | **14** | catches `quick + er` and `the + less` alike |
//! | neither list carries the fused form | **7 305** | two words |
//!
//! **No list settles the reader's own pair.** `high + school` and `quick + er` carry the **same signature** in every
//! list — the fused form is in it, the tail is a word of its own, the fused form is not a headword — and `quicker` is
//! not an Oxford headword at all, it is an inflection of `quick`. So the dictionaries **rank and do not decide**, and
//! the pairs they leave open are the reader's crop question: **121** of the **7 426** are in some list and the other
//! **7 305** are in neither.
//!
//! **The hyphen is measured, not assumed.** **5** hyphenated breaks on this book, **4** genuine — `fric-`/`tion`,
//! `mer-`/`cury`, `col-`/`lide`, `wide-`/`spread` — and **none** a column hit, which is why the edge test below is
//! the page's own and not a guess about one.

use std::collections::HashSet;
use std::path::Path;

use crate::seam::Words;

/// **What the page and the book answer about two halves of a break.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// **One word** — the page's own mark says the word continues.
    One,
    /// **Two words** — the fused form is in no list, and the page has nothing saying otherwise.
    Two,
    /// **Open** — the page and the lists cannot settle it, and the crop of the page answers.
    Open,
}

/// **The facts the break itself carries** — the two a score reads off the page and not off the words.
///
/// Both are the page's own, which is why the reader put them first: *"the page first then dictionaries"*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Break {
    /// Whether the two lines sit off their own page's modal margin, [`crate::lines::held_apart_at_the_edges`] — the
    /// page saying the break fell **between** two lines it holds apart and not inside one.
    pub held_apart: bool,
    /// The page the second half prints on — the page the break falls onto.
    pub page: u32,
    /// The page the first half prints on, the one before it.
    ///
    /// **Both pages, and the reader chose the picture** (2026-12-24: *"Both pages cropped then tile vertically first
    /// page crop then below it second page crop then combined in one image send to the model"*) — the break falls
    /// between two pages and one photograph of either shows only one side of it.
    pub before: u32,
}

/// **One pair, scored**, with the facts behind the answer beside it.
///
/// The facts travel with the pair because the reader's own question is asked of them: *"you do not ask if the word is
/// whole or not, you ask if it is cut because of a column or because they are two words"* — and a crop read with no
/// evidence beside it is the model guessing at the page rather than reading it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    /// The answer the page's own facts and the dictionaries reach.
    pub answer: Answer,
    /// The head half, lowercased.
    pub head: String,
    /// The tail half, lowercased.
    pub tail: String,
    /// The two halves put together — the form the question is about.
    pub fused: String,
    /// Whether the tail is a derivational suffix, which is what makes `quick + er` look like one word split.
    pub suffix: bool,
    /// Whether the tail is a word the book prints on its own, which is what `of` in `churchof` carries.
    pub tail_prints: bool,
    /// The page the second half prints on — the page the break falls onto.
    pub page: u32,
    /// The page the first half prints on, the one before it, so the crop can be taken from both.
    pub before: u32,
}

/// **What the cut found over the pairs it scored** (task `00403`) — the figures the task file reports, and the only
/// way to tell a small open set from a score that never ran.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    /// Pairs the page says are **one word**.
    pub one: usize,
    /// Pairs the page and the lists say are **two words**.
    pub two: usize,
    /// Pairs left **open** for the page's crop.
    pub open: usize,
    /// Pairs with **no halves** to score — a block ending on a mark, which is the seam's own case.
    pub unscored: usize,
}

impl Tally {
    /// One more pair, counted under whatever the score answered.
    pub fn note(&mut self, score: Option<&Score>) {
        match score.map(|score| score.answer) {
            Some(Answer::One) => self.one += 1,
            Some(Answer::Two) => self.two += 1,
            Some(Answer::Open) => self.open += 1,
            None => self.unscored += 1,
        }
    }

    /// Every pair the score saw, scored or not.
    #[must_use]
    pub fn total(&self) -> usize {
        self.one + self.two + self.open + self.unscored
    }
}

/// **The derivational suffixes a page's tail arrives as** (task `00403`, step 2 — spelling).
///
/// **A score input and not a verdict**, on the measurement above: **14** pairs on this book carry one, and the list
/// catches the reader's own pair alongside `the + less`, `its + ing` and `somewhat + less`, which are plainly two
/// words. The list says only that a tail of this kind is one the language **builds a word from**, which is what makes
/// the pair worth asking the page about.
const SUFFIXES: [&str; 14] = [
    "er", "ers", "ing", "tion", "sion", "ment", "ness", "able", "ible", "ful", "less", "ly", "ive", "ity",
];

/// **The word list the spelling leg reads** (task `00403`, step 2 — *"the page first then dictionaries"*).
///
/// The list `00381` builds, `crunch --wordlist`, one word a line — **184 860** current words under the default root.
/// **Absent where the root carries none**, and the cut runs without it the way a machine with no Pdfium bound runs:
/// nothing fails, but the fused form is then in no list and every pair reads as two words. The run is told which
/// variable would have changed it, by [`extract::engine::text::word_list`], which prints it once per process.
pub struct Lists {
    held: HashSet<String>,
}

impl Lists {
    /// The current list under a word-list root, and `None` where the root carries none.
    #[must_use]
    pub fn load(root: &Path) -> Option<Self> {
        Self::of(&std::fs::read_to_string(root.join("wordlist-current.txt")).ok()?)
    }

    /// The list from `DATA_CRUNCHER_WORDLIST`, which the pipeline reads as a **file** and the requirements state as
    /// `DATA_CRUNCHER_WORDLIST=data/dictionary/wordlist-current.txt` (`docs/CRUNCHER_REQUIREMENTS.txt` §106).
    ///
    /// A directory is looked inside for the current list, so both shapes answer — the same variable the extract leg
    /// resolves its own break byte against, [`extract::engine::text::word_list`].
    #[must_use]
    pub fn from_environment() -> Option<Self> {
        let value = std::env::var("DATA_CRUNCHER_WORDLIST")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())?;

        let path = Path::new(&value);

        if path.is_dir() {
            return Self::load(path);
        }

        Self::of(&std::fs::read_to_string(path).ok()?)
    }

    fn of(text: &str) -> Option<Self> {
        let held: HashSet<String> = text
            .lines()
            .map(|line| line.trim().to_lowercase())
            .filter(|word| !word.is_empty())
            .collect();

        if held.is_empty() {
            return None;
        }

        Some(Self { held })
    }

    /// Whether the list carries `word`.
    #[must_use]
    pub fn prints(&self, word: &str) -> bool {
        self.held.contains(&word.to_lowercase())
    }

    /// How many words the list carries, for the report.
    #[must_use]
    pub fn count(&self) -> usize {
        self.held.len()
    }
}

/// **The score, in the order the reader gave it: the page first, then the dictionaries.**
///
/// Returns `None` where the pair has no halves to score — a block ending on a mark carries no word to fuse, and the
/// caller keeps the two blocks apart, which is the seam's own case and not this leg's.
#[must_use]
pub fn score(previous: &str, following: &str, words: &Words, lists: Option<&Lists>, at: Break) -> Option<Score> {
    let previous = previous.trim_end();
    let following = following.trim();

    let head = crate::seam::trailing_letters(crate::seam::close(previous));
    let tail = crate::seam::leading_letters(following);

    if head.is_empty() || tail.is_empty() {
        return None;
    }

    let tail = tail.to_lowercase();
    let head = head.to_lowercase();
    let fused = format!("{head}{tail}");
    let suffix = SUFFIXES.contains(&tail.as_str());
    let tail_prints = words.prints_token(&tail);

    let facts = Score {
        answer: Answer::Two,
        head,
        tail,
        fused: fused.clone(),
        suffix,
        tail_prints,
        page: at.page,
        before: at.before,
    };

    // **The page's own mark is the first fact, and the page's edges decide it** (the reader, 2026-12-24). A hyphen
    // inside a line is the typesetter's mark on a split — `conser-` at the foot of a page is `conservation`
    // continued, task `00383` — and the word goes on. A hyphen at the end of a column is the column's own break, the
    // page is saying two words, and the mark goes with the column and not with the word.
    if previous.ends_with(['-', '\u{ad}']) {
        let answer = if at.held_apart { Answer::Two } else { Answer::One };

        return Some(Score { answer, ..facts });
    }

    // **Then the book itself** (task `00383`): the pair is one word when the book prints the word, which is the
    // strongest fact a page can give and the one the seam has always read — `illustrate` **13 times** across 36
    // chunks against `churchof` never.
    //
    // **A wrapped reference is the page's own fact too**, and it is `seam::joins`' second half carried here rather
    // than dropped: the bibliography prints one address across two lines — `…/glos` + `sary/ff/frameref.html>` — and
    // `glosary` is in no book, so the vocabulary alone would put a space inside it and hand the reader two broken
    // addresses. The score reads the same two halves `seam::joins` reads, so nothing it covers is lost.
    if words.prints_join(previous, following) || crate::prose::continues_a_reference(following) {
        return Some(Score { answer: Answer::One, ..facts });
    }

    // **Then the dictionaries**, and they leave the pair **open** rather than answering it. `high + school` and
    // `quick + er` carry the same signature in every list, so a list can say which pairs are worth asking the page
    // about and can say nothing about which of them is right — and `quicker` is an inflection, not a headword, so no
    // list carries it as a word the page prints.
    if lists.is_none_or(|lists| !lists.prints(&fused)) {
        return Some(facts);
    }

    Some(Score { answer: Answer::Open, ..facts })
}

/// **Where the open pairs are written** (task `00403`, the reader, 2026-12-24: *"Written to a file"*).
///
/// The cut finds the pairs while it runs and the question is asked after it, so the two do not share a process — and
/// a file is what lets the question be re-run on the same pairs without cutting the book again.
pub const SPLITS_VARIABLE: &str = "DATA_CRUNCHER_WORD_SPLITS";

/// **The file the open pairs travel in** — the variable above, and the derived-report home beside it, because
/// `data/output/*.json` is the project's own place for a derived report and is gitignored.
#[must_use]
pub fn splits_path() -> std::path::PathBuf {
    std::env::var(SPLITS_VARIABLE)
        .ok()
        .map(std::path::PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::PathBuf::from("data/output/word-splits.json"))
}

/// **The pairs the cut left open, written out** — one document, every pair, each carrying **both** of its pages,
/// because the reader's picture is cut from both (2026-12-24: *"Both pages cropped then tile vertically … combined in
/// one image"*).
///
/// The cut writes it whether or not anything is open, so a re-run reads the same file it wrote and the batched pass
/// has nothing to do rather than nothing to read.
pub fn write(path: &Path, splits: &[Score], tally: &Tally, held: usize) -> std::io::Result<()> {
    let document = serde_json::json!({
        "tally": {
            "seen": tally.total(),
            "one": tally.one,
            "two": tally.two,
            "open": tally.open,
            "unscored": tally.unscored,
        },
        "list": held,
        "open": splits
            .iter()
            .map(|score| serde_json::json!({
                "page": score.page,
                "before": score.before,
                "head": score.head,
                "tail": score.tail,
                "fused": score.fused,
                "suffix": score.suffix,
                "tail_prints": score.tail_prints,
            }))
            .collect::<Vec<_>>(),
    });

    std::fs::write(path, serde_json::to_vec_pretty(&document)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader's own pair, page 241: *"I see this on 24.14 / er temperature readings"*. `quicker` is in the
    /// current list and the book never prints it, so the pair is **open** and the page's crop answers it.
    fn reader_pair(words: &Words, lists: Option<&Lists>) -> Score {
        score(
            "changes as well. This makes possible much quick",
            "er temperature readings than those offered by a thermometer.",
            words,
            lists,
            Break { held_apart: false, page: 241, before: 241 - 1 },
        )
        .expect("both halves are letters")
    }

    #[test]
    fn a_fused_form_in_the_list_is_open_and_not_a_verdict() {
        let list = Lists::of("quick\nquicker\nschool\nhigh\n").expect("the words are there");

        let scored = reader_pair(&Words::from(&["quick", "er", "temperature"]), Some(&list));

        assert_eq!(scored.answer, Answer::Open, "no list settles the reader's own pair");
        assert!(scored.suffix, "`er` is the tail the language builds a word from");
        assert!(scored.tail_prints, "the book prints `er` on its own");
        assert_eq!(scored.page, 241);
    }

    /// **`high + school` carries the same signature**, which is the measurement that says the lists rank and do not
    /// decide — the same path has to leave both open.
    #[test]
    fn a_pair_a_list_carries_is_open_on_the_same_evidence() {
        let list = Lists::of("high\nschool\nhighschool\n").expect("the words are there");

        let scored = score(
            "the high",
            "school is a good idea.",
            &Words::from(&["high", "school"]),
            Some(&list),
            Break { held_apart: false, page: 12, before: 12 - 1 },
        )
        .expect("both halves are letters");

        assert_eq!(scored.answer, Answer::Open);
        assert!(!scored.suffix, "`school` is not a derivational tail");
    }

    /// **A fused form in no list is two words** — the **7 305** of the **7 426** on this book, and the `churchof` case
    /// task `00383` measured: the book prints `church` and `of` and never `churchof`.
    #[test]
    fn a_fused_form_in_no_list_is_two_words() {
        let list = Lists::of("church\nof\n").expect("the words are there");

        let scored = score(
            "the pedestal of which is preserved near the church",
            "of St Irene.",
            &Words::from(&["church", "of"]),
            Some(&list),
            Break { held_apart: false, page: 19, before: 19 - 1 },
        )
        .expect("both halves are letters");

        assert_eq!(scored.answer, Answer::Two);
        assert!(scored.tail_prints);
    }

    /// **The book printing the word is the strongest fact a page gives**, and it outranks the lists — the reader's
    /// decision 1, *"the page first then dictionaries"*.
    #[test]
    fn a_word_the_book_prints_is_one_word() {
        let list = Lists::of("illustrate\nillus\ntrate\n").expect("the words are there");

        let scored = score(
            "the story of the blind men beautifully illus",
            "trate the ways that frame of reference affects perceptions.",
            &Words::from(&["illustrate", "illus", "trate"]),
            Some(&list),
            Break { held_apart: false, page: 10, before: 10 - 1 },
        )
        .expect("both halves are letters");

        assert_eq!(scored.answer, Answer::One);
    }

    /// **The hyphen inside a line is hyphenation** — task `00383`'s own case, and the reader's decision of 2026-12-24
    /// keeps it. Measured: **4** such breaks on this book.
    #[test]
    fn a_hyphen_inside_a_line_carries_the_word_on() {
        let list = Lists::of("friction\n").expect("the words are there");

        let scored = score(
            "a material of low fric-",
            "tion is measured on the surface.",
            &Words::from(&["friction"]),
            Some(&list),
            Break { held_apart: false, page: 44, before: 44 - 1 },
        )
        .expect("both halves are letters");

        assert_eq!(scored.answer, Answer::One);
    }

    /// **The hyphen at a column's end is the column's own break** (the reader, 2026-12-24: *"the page is saying they
    /// are 2 words, because the remaining part is on the second line"*), and the mark goes with the column.
    #[test]
    fn a_hyphen_at_a_column_end_keeps_the_two_parts_apart() {
        let list = Lists::of("wide\nspread\nwidespread\n").expect("the words are there");

        let scored = score(
            "a wide-",
            "spread over the surface",
            &Words::from(&["wide", "spread"]),
            Some(&list),
            Break { held_apart: true, page: 55, before: 55 - 1 },
        )
        .expect("both halves are letters");

        assert_eq!(scored.answer, Answer::Two);
    }

    /// **A wrapped reference is the page's own fact as well**, and it is `seam::joins`' second half carried here
    /// rather than dropped: the bibliography prints one address across two lines and `glosary` is in no book.
    #[test]
    fn a_wrapped_reference_stays_one_token() {
        let scored = score(
            "see https://www.example.org/glos",
            "sary/ff/frameref.html> for the whole list",
            &Words::from(&["glos", "sary"]),
            Some(&Lists::of("glos\nsary\n").expect("the words are there")),
            Break { held_apart: false, page: 7, before: 7 - 1 },
        )
        .expect("both halves are letters");

        assert_eq!(scored.answer, Answer::One, "the address is one token and the space would break it");
    }

    /// **A pair with no halves is not this leg's** — `Mass is conserved.` ends on a mark and carries no word to fuse.
    #[test]
    fn a_block_ending_on_a_mark_is_not_scored() {
        assert!(score(
            "Mass is conserved.",
            "and charge is conserved.",
            &Words::from(&[]),
            None,
            Break { held_apart: false, page: 3, before: 3 - 1 }
        )
        .is_none());
    }

    /// **The list is absent and the cut runs** — the rule `00282` set for a machine with no Pdfium bound, applied
    /// here: nothing fails, and every pair reads as two words.
    #[test]
    fn a_missing_list_leaves_no_pair_open() {
        assert_eq!(
            reader_pair(&Words::from(&["quick"]), None).answer,
            Answer::Two,
            "with no list the fused form is in none, so the pair is two words"
        );
    }

    /// **The file carries both of the pair's pages**, because the reader's picture is cut from both and tiled —
    /// *"first page crop then below it second page crop then combined in one image"*.
    #[test]
    fn the_open_pairs_travel_with_both_pages() {
        let root = std::env::temp_dir().join("cruncher-wording-splits");

        std::fs::create_dir_all(&root).expect("the home is made");
        let path = root.join("word-splits.json");

        let list = Lists::of("quick\nquicker\n").expect("the words are there");
        let scored = reader_pair(&Words::from(&["quick", "er"]), Some(&list));
        let mut tally = Tally::default();
        tally.note(Some(&scored));

        write(&path, &[scored], &tally, list.count()).expect("the file is written");

        let read: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("the file reads"))
            .expect("the document is JSON");

        assert_eq!(read["tally"]["open"], 1, "the tally travels with the pairs");
        assert_eq!(read["open"][0]["page"], 241);
        assert_eq!(read["open"][0]["before"], 240, "and the page the first half prints on");
        assert_eq!(read["open"][0]["fused"], "quicker");

        std::fs::remove_dir_all(&root).ok();
    }

    /// **The cut writes the file whether or not anything is open**, so a re-run reads the same document and the
    /// batched pass has nothing to do rather than nothing to read.
    #[test]
    fn an_empty_cut_still_writes_the_document() {
        let root = std::env::temp_dir().join("cruncher-wording-nothing");

        std::fs::create_dir_all(&root).expect("the home is made");
        let path = root.join("word-splits.json");

        write(&path, &[], &Tally::default(), 0).expect("the file is written");

        let read: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("the file reads"))
            .expect("the document is JSON");

        assert_eq!(read["open"].as_array().map(Vec::len), Some(0));

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_list_reads_words_off_the_lines_it_is_given() {
        let list = Lists::of("  Quick\n  ER\n\n").expect("the words are there");

        assert_eq!(list.count(), 2, "a blank line is not a word");
        assert!(list.prints("QUICK"), "the list is read case-insensitively");
        assert!(list.prints("er"));
        assert!(!list.prints("quicker"), "and a word the list does not carry is not in it");
    }

    #[test]
    fn a_directory_root_reads_the_current_list_inside_it() {
        let root = std::env::temp_dir().join("cruncher-wording-root");
        let nested = root.join("data").join("dictionary");

        std::fs::create_dir_all(&nested).expect("the root is made");
        std::fs::write(nested.join("wordlist-current.txt"), "quick\nquicker\n").expect("the list is written");

        let list = Lists::load(&nested).expect("the root carries the current list");

        assert_eq!(list.count(), 2);
        assert!(list.prints("quicker"));

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_list_with_no_words_is_absent_and_not_empty() {
        let root = std::env::temp_dir().join("cruncher-wording-empty");

        std::fs::create_dir_all(&root).expect("the root is made");
        std::fs::write(root.join("wordlist-current.txt"), "\n\n").expect("the list is written");

        assert!(Lists::load(&root).is_none(), "a list with no words carries nothing to rank by");

        std::fs::remove_dir_all(&root).ok();
    }
}