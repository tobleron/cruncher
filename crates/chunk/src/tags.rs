//! The book's own vocabulary, and the tags its topics carry (task `00339` step 4, `00340`).
//!
//! **The reader's own rule for what a tag is**, task `00339`: *"unique tags will be extracted from these topics
//! … and included either in the yaml file or some other place whatever suits better. This way the yaml will have
//! the chunk representing which page ranges, which topics, and which tags."* And the verification line beside it:
//! *"Every tag carries the pages it prints on, and a tag that appears once in the whole book is not a tag."*
//!
//! So a tag is **a word the book repeats**, carrying **the pages it prints on** — and a word printed once is
//! vocabulary, counted and not promoted.
//!
//! **Why the pages are a list and not a range** (the reader, earlier in `00339`): *"I prefer yaml to hold the
//! actual pages and not use - to represent a range, so in this case it will not be 20-25, it will be pages
//! 20,21,22,23,24,25 for that chunk recorded in the yaml. That way it will reduce guess work for the LLM to
//! deduce that a page was in the range by doing the math."* `map.yaml` already carries `pages:` that way, so a
//! tag's pages are recorded the same way and the two cannot disagree.
//!
//! **Reproducible by construction.** The same book processed twice yields the same tags, because nothing here
//! consults a model and every figure is read off the page's own text. That is `00339`'s verification line — *"the
//! same book processed twice yields the same tags, so the vocabulary is reproducible and not generated"* — and it
//! is why the function takes pages and not an extraction: the input is the text and the answer is the text.

use std::sync::OnceLock;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// **One tag: the term, the pages it prints on, and how often it prints.**
///
/// `count` is carried beside `pages` rather than derived from it, because the two are different facts once a
/// frequency bar exists: a term can print on one page twice, and a term can print on five pages once each. The
/// bar reads `count`; the citation reads `pages`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// The term, **case-folded** — one spelling for one subject, for the reason in [`tokens_of`].
    pub term: String,

    /// **The pages it prints on, one entry per page** — not a range, for the reason above.
    pub pages: Vec<u32>,

    /// How many times the term prints across the whole book. The frequency bar reads this.
    pub count: usize,
}

/// **The floor the reader set, and no further**: a term printed once in the whole book is not a tag.
///
/// Kept because it is the reader's own number rather than a measured one, and [`TAG_MIN_PAGES`] stands above it
/// with the measurement that put it there.
pub const MIN_PAGES: usize = 2;

/// **The number of pages a term has to print on to be a tag.**
///
/// **Measured on the pages, and the measurement is recorded.** The first read the carried book's 31 **chapters**
/// and counted the chapters a term printed in: a floor of 2 gave 4 698 terms, 3 gave 3 206, 4 gave 2 458, 5 gave
/// 1 921, **6 gave 1 583**, 10 gave 831, 15 gave 401.
///
/// The second read the book at **page** grain, through `crates/chunk/examples/tags.rs`, with the book's own
/// furniture taken out first: **365 pages read, 364 carrying prose, 10 117 distinct subject terms**. That table is
/// the one behind the number kept here, and it moved twice as [`STOP_WORDS`] widened — the first page-grain pass
/// gave 2 897 tags over 49 311 page citations at a bar of 6, with `fact`, `two`, `example` and `hence` at the head
/// of the list; the final one gives the figures below:
///
/// | bar | tags | page citations | multi-word |
/// |-----|------|----------------|------------|
/// | 2   | 12 619 | 59 171 | 8 477 |
/// | 3   |  6 365 | 52 907 | 3 128 |
/// | 4   |  4 390 | 49 604 | 1 741 |
/// | 5   |  3 365 | 46 963 | 1 105 |
/// | **6** | **2 749** | **44 856** | **796** |
/// | 8   |  2 006 | 41 266 |   457 |
/// | 10  |  1 569 | 38 418 |   280 |
/// | 15  |    965 | 32 619 |    94 |
/// | 20  |    694 | 28 612 |    39 |
/// | 25  |    516 | 24 946 |    21 |
///
/// **What the table says.** The count is large at every bar — 516 terms still print on a quarter of the book — so
/// **the bar alone does not make a usable vocabulary**. At 6 the head of the list is the book's own subjects
/// (`object` 168 pages, `force` 162, `time` 154, `point` 147, `motion` 142, `energy` 140, `water` 126), and that
/// is the normalisation's doing, not the bar's (see [`tokens_of`] and [`STOP_WORDS`]): the same book at the same
/// bar before the list widened named `fact`, `two`, `example` and `hence` above them. **The number kept here is
/// only the floor.**
///
/// And the **cost is the page citations, not the term count**: 44 856 enumerated page entries for the vocabulary,
/// and the carried `map.yaml` is **789 185** bytes of which the tags block is **456 670** — **57.9 %** of the file,
/// against **330 390** for the chapter records it sits beside (task `00339`, measured over the carried entry). And
/// the citations barely fall as the bar rises (59 171 → 24 946 across 2 → 25) because the popular terms cover most
/// of the book either way. So the figure is **reported rather than tuned**: `vocabulary_at` answers any bar and
/// `examples/tags` re-reads the table, so the number comes off the data rather than off this constant.
pub const TAG_MIN_PAGES: usize = 6;

/// **The longest multi-word term counted.** Three carries the book's own idioms — *"frame of reference"*, *"point
/// of view"*, *"law of motion"* — without counting every adjacent pair in the book as a phrase.
pub const PHRASE_WORDS: usize = 3;

/// **The shortest token counted.** A two-letter word carries no subject in English prose, and the two that do
/// (`of`, `to`) are in [`STOP_WORDS`] anyway.
pub const MIN_CHARS: usize = 3;

/// **The words that name nothing**, in the book's own English.
///
/// A vocabulary of every repeated word is not a list a reader can use, and the measurement says why: over the
/// carried book, the top of a bar of 6 is `fact` (171 pages), `two` (165), `example` (158), `hence` (133) beside
/// the subject words `force` (157), `motion` (142), `energy` (139), `water` (126). **The bar is not the whole
/// answer** — three kinds of word sit above the subjects at every bar measured, and each is a fact about the
/// language rather than about this book:
///
/// - **function words** — the words a sentence is built on, which name nothing in any book;
/// - **numerals** — `two` printed on 165 pages is a count, not a subject;
/// - **the book talking about itself** — `example`, `instance`, `term`, `result`, `case`, `form`, `place`, `part`,
///   `known`, `greater`, `mean`, `fact`, `number`, `use` are how a book explains itself, and they out-print the
///   book's own subjects.
///
/// **Written here rather than fetched**, because no stop-word corpus is installed on this machine and fetching one
/// needs the reader's approval (memory: *No download without approval*). **Grouped by kind in the source and
/// sorted once**, by [`stop_words`], so the list stays readable and cannot rot out of order the first time a word
/// is added — a hand-kept sort is the one a list breaks, and the first version of this one did.
pub const STOP_WORDS: &[&str] = &[
    // Function words: the words a sentence is built on.
    "a", "about", "above", "after", "again", "against", "all", "almost", "along", "also", "although", "always",
    "among", "an", "and", "another", "any", "anyone", "anything", "are", "around", "as", "at", "away", "back",
    "be", "became", "because", "become", "been", "before", "behind", "being", "below", "beside", "best", "better",
    "between", "beyond", "both", "but", "by", "came", "can", "cannot", "come", "comes", "could", "course", "did",
    "do", "does", "doing", "done", "down", "due", "during", "each", "either", "else", "enough", "even", "ever",
    "every", "few", "first", "for", "from", "further", "get", "go", "goes", "gone", "had", "has", "have", "having",
    "he", "her", "here", "hers", "herself", "him", "himself", "his", "how", "however", "if", "in", "into", "is",
    "it", "its", "itself", "just", "last", "least", "less", "let", "like", "made", "make", "many", "may", "might",
    "more", "most", "much", "must", "my", "myself", "no", "nor", "not", "nothing", "now", "of", "off", "often",
    "on", "once", "one", "only", "onto", "or", "other", "others", "our", "out", "over", "own", "per", "perhaps",
    "please", "plus", "possible", "present", "put", "rather", "really", "same", "see", "several", "shall", "so",
    "some", "something", "sometimes", "still", "such", "sure", "take", "than", "that", "the", "their", "them",
    "themselves", "then", "there", "therefore", "these", "they", "this", "those", "though", "through", "thus",
    "to", "too", "toward", "under", "until", "up", "upon", "us", "used", "very", "was", "way", "well", "were",
    "what", "when", "where", "whether", "which", "while", "who", "whom", "why", "will", "with", "within",
    "without", "would", "yes", "yet", "you", "your",
    // Connectives the measurement put at the head of every bar.
    "furthermore", "hence", "indeed", "moreover", "never", "nonetheless", "otherwise", "instead", "since",
    "whereas",
    // Qualifiers: words that qualify a sentence rather than name anything in it.
    "actually", "certain", "certainly", "different", "far", "high", "large", "long", "new", "relatively",
    "simply", "typically",
    // Numerals: a count, not a subject.
    "eight", "eleven", "five", "four", "fourth", "hundred", "million", "nine", "second", "seven", "six", "ten",
    "third", "thousand", "three", "twelve", "two",
    // The book talking about itself: how a book explains, and not what it is about.
    "case", "example", "fact", "form", "greater", "instance", "known", "mean", "number", "part", "place", "result",
    "term", "terms", "use",
    // The book's own verbs: what the book does with its subject, not the subject.
    "applied", "called", "discussed", "given", "makes", "means",
];

/// **The sorted list the lookup reads.** [`STOP_WORDS`] is grouped by kind for the reader; [`is_stop`] reads it by
/// binary search, so the two orders are built once rather than maintained by hand.
fn stop_words() -> &'static [&'static str] {
    static SORTED: OnceLock<Vec<&'static str>> = OnceLock::new();

    SORTED.get_or_init(|| {
        let mut sorted = STOP_WORDS.to_vec();
        sorted.sort_unstable();
        sorted
    })
}

/// **Whether a word is one that names nothing rather than a subject.**
fn is_stop(word: &str) -> bool {
    stop_words().binary_search(&word).is_ok()
}

/// **A page's words, in the order the page prints them, case-folded.**
///
/// **One spelling, chosen once.** The book prints the same word as a capitalised heading and in lower case in
/// prose, so a vocabulary that kept both would carry two tags for one subject; the folded form is the one the
/// matcher reads, so it is the form a tag carries. A word is a run of letters and digits with `'` and `-` allowed
/// inside it, so `co-2` stays whole and `don't` stays whole; a run breaks at punctuation and at every line break,
/// because a heading split across two lines is two words and not one.
#[must_use]
pub fn tokens_of(text: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut surface = String::new();

    for character in text.chars() {
        if character.is_alphanumeric() || character == '\'' || character == '-' {
            surface.push(character);
        } else if !surface.is_empty() {
            flush(&mut tokens, &mut surface);
        }
    }
    flush(&mut tokens, &mut surface);

    tokens
}

/// **Keep one finished run as a token**, and drop the runs that carry nothing.
fn flush(tokens: &mut Vec<String>, surface: &mut String) {
    let trimmed = surface.trim_matches(['-', '\'']).to_string();
    surface.clear();

    if trimmed.chars().count() < 2 || !trimmed.chars().any(char::is_alphabetic) {
        return;
    }

    tokens.push(trimmed.to_lowercase());
}

/// **One term's readings across the whole book.**
#[derive(Debug, Default)]
struct Tally {
    /// The pages it prints on, in the order the pages run.
    pages: BTreeSet<u32>,

    /// How many times it prints, across all of them. The frequency bar reads this.
    count: usize,
}

impl Tally {
    /// **Record one printing of this term on this page.**
    fn see(&mut self, page: u32) {
        self.pages.insert(page);
        self.count += 1;
    }

    /// **Combine a second reading of the same term**, so two forms that fold together carry one set of pages and
    /// one count instead of whichever reading arrived last.
    fn merge(&mut self, other: &Tally) {
        self.count += other.count;
        self.pages.extend(other.pages.iter().copied());
    }
}

/// **The marks that say a line is a credit rather than the book's prose.**
///
/// A figure credit is not repeated across the book, so the furniture leg does not catch it — and the first
/// measurement caught *it*: `permission`, `reproduced`, `works` and `site` came out among the most repeated
/// terms of the carried book. A rule here is cheaper than a rule in the furniture leg, because the credit line is
/// the book's own printing and not a line repeated between pages.
const CREDIT_MARKS: &[&str] = &["permission", "reproduced by", "copyright", "all rights", "©"];

/// **Whether a line is a credit.**
fn is_credit(line: &str) -> bool {
    let lowered = line.to_lowercase();
    CREDIT_MARKS.iter().any(|mark| lowered.contains(mark))
}

/// **The book's pages with the book's own furniture taken out.**
///
/// A footer prints on every page and a running head on most of them, so a vocabulary taken before this step
/// reports the footer as the most repeated word in the book. [`crate::prose::Furniture::from_book`] is the same
/// leg `crates/chunk/src/chunk.rs` builds for its own prose, and it is built over the **whole book** for the same
/// reason: a page cannot know which lines repeat across the book on its own. Taking the same route keeps the two
/// readings of a page from drifting apart.
///
/// **A fourth leg reads the model's own labels** (task `00336`, leg D): [`heads`] is the page's `doc_title` text,
/// and [`crate::prose::Furniture::heads`] is the set of those printed on more than two pages. The text routes take
/// a running head only where the text layer prints it in the shape the page's first three lines repeat, and
/// measured over pages 2–97 of *Science of Everyday Things* the book's **73** patterns reach **3** of the **19**
/// column heads — so the other **16** would name the vocabulary. A `doc_title` that repeats is the running head
/// and a `doc_title` that does not is a chapter title, which is content and stays (`regions::titles`).
#[must_use]
pub fn prose_of(pages: &[(u32, &str)], heads: &[Vec<String>]) -> Vec<(u32, String)> {
    let texts: Vec<&str> = pages.iter().map(|(_, text)| *text).collect();
    let furniture = crate::prose::Furniture::from_book(&texts, heads);

    pages
        .iter()
        .map(|(number, text)| {
            let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();

            let prose = crate::prose::kept_lines(&lines, &furniture)
                .iter()
                .filter(|line| !furniture.heads.contains(&crate::regions::collapse(line).to_lowercase()))
                .filter(|line| !is_credit(line))
                .map(String::as_str)
                .collect::<Vec<&str>>()
                .join(" ");

            (*number, prose)
        })
        .collect()
}

/// **Every multi-word term the book prints, with its readings.**
///
/// Phrases are counted over the **unfiltered** token stream, so *"frame of reference"* stays whole even though
/// `of` is a function word — filtering first would report `frame`, `reference` and `of` as three subjects and lose
/// the idiom. A phrase has to carry **two** subject words: one real word beside a link is most of the time an
/// accident of the sentence, and counting those is what filled the vocabulary up in the first measurement.
type Readings = Vec<(u32, Vec<String>)>;

fn phrase_tallies(readings: &Readings) -> BTreeMap<String, Tally> {
    let mut phrases: BTreeMap<String, Tally> = BTreeMap::new();

    for (page, tokens) in readings {
        for span in 2..=PHRASE_WORDS {
            for start in 0..tokens.len().saturating_sub(span) {
                let words = &tokens[start..start + span];

                if words.iter().filter(|word| !is_stop(word)).count() < 2 {
                    continue;
                }

                phrases.entry(words.join(" ")).or_default().see(*page);
            }
        }
    }

    phrases
}

/// **Whether `longer` carries every word window of `inside`, in order.**
///
/// Read over **word windows** and not as a text substring, so `proof` is not inside `of` and `point of view` does
/// not lose `of view` by an accident of the letters.
fn covers(longer: &[&str], inside: &[&str]) -> bool {
    longer.windows(inside.len()).any(|window| window == inside)
}

/// **The phrases that clear the bar, with the shorter ones a longer one already covers taken out.**
///
/// Two phrases of one subject are one tag: when *"frame of reference"* is a tag, *"frame of"* is not.
fn surviving_phrases(phrases: &BTreeMap<String, Tally>, bar: usize) -> HashSet<String> {
    let surviving: Vec<&str> = phrases
        .iter()
        .filter(|(_, tally)| tally.pages.len() >= bar)
        .map(|(key, _)| key.as_str())
        .collect();

    let parts: Vec<Vec<&str>> = surviving.iter().map(|key| key.split(' ').collect()).collect();

    (0..surviving.len())
        .filter(|index| {
            !surviving.iter().enumerate().any(|(other, _longer)| {
                other != *index && parts[other].len() > parts[*index].len() && covers(&parts[other], &parts[*index])
            })
        })
        .map(|index| surviving[index].to_string())
        .collect()
}

/// **Whether a word is a subject worth counting**: not a function word, long enough to carry one, and made of
/// letters. Public so the measurement can count the vocabulary before the bar is applied to it.
pub fn is_subject(word: &str) -> bool {
    !is_stop(word) && word.chars().count() >= MIN_CHARS && word.chars().any(char::is_alphabetic)
}

/// **The single words the book prints, counted where no surviving phrase covers them.**
///
/// The two passes are why a subject is not counted twice: `frame` inside *"frame of reference"* belongs to the
/// phrase, and counting it there as well would give the phrase's own words a second share of the book.
fn word_tallies(readings: &Readings, phrases: &HashSet<String>) -> BTreeMap<String, Tally> {
    let mut words: BTreeMap<String, Tally> = BTreeMap::new();

    for (page, tokens) in readings {
        let mut covered = vec![false; tokens.len()];

        for span in 2..=PHRASE_WORDS {
            for start in 0..tokens.len().saturating_sub(span) {
                let key = tokens[start..start + span].join(" ");

                if phrases.contains(&key) {
                    covered.iter_mut().skip(start).take(span).for_each(|slot| *slot = true);
                }
            }
        }

        for (index, word) in tokens.iter().enumerate() {
            if covered[index] || !is_subject(word) {
                continue;
            }

            words.entry(word.clone()).or_default().see(*page);
        }
    }

    words
}

/// **The singular of a term**, by the three English shapes and no more.
///
/// The candidate is a **proposal and not a rule**: [`group_of`] takes it only where the book also prints the
/// singular, so `qualities` folds into `quality` and `movies` folds into nothing, because `movy` is not a word the
/// book prints. That is what keeps the spelling rules from deciding the vocabulary.
fn singular(word: &str) -> String {
    if word.len() < 4 {
        return word.to_string();
    }

    if let Some(stem) = word.strip_suffix("ies") {
        return format!("{stem}y");
    }

    if word.ends_with("ses")
        || word.ends_with("xes")
        || word.ends_with("zes")
        || word.ends_with("ches")
        || word.ends_with("shes")
    {
        return word.trim_end_matches("es").to_string();
    }

    if word.ends_with('s') && !word.ends_with("ss") && !word.ends_with("us") && !word.ends_with("is") {
        return word.trim_end_matches('s').to_string();
    }

    word.to_string()
}

/// **The group a counted term belongs to** — the term itself, unless the book prints its singular too.
fn group_of(key: &str, counts: &BTreeMap<String, Tally>) -> String {
    let candidate = match key.rsplit_once(' ') {
        Some((head, last)) => format!("{head} {}", singular(last)),
        None => singular(key),
    };

    if counts.contains_key(&candidate) {
        candidate
    } else {
        key.to_string()
    }
}

/// **The counted terms with the plural shapes merged into the form the book also prints.**
fn folded(counts: BTreeMap<String, Tally>) -> BTreeMap<String, Tally> {
    let groups: BTreeMap<String, String> = counts
        .keys()
        .map(|key| (key.clone(), group_of(key, &counts)))
        .collect();

    let mut merged: BTreeMap<String, Tally> = BTreeMap::new();

    for (key, tally) in &counts {
        let group = groups.get(key).cloned().unwrap_or_else(|| key.clone());
        merged.entry(group).or_default().merge(tally);
    }

    merged
}

/// **The tags among the counted terms**, ordered by how much of the book each one carries.
///
/// Pages first and then count, so the head of the list is the vocabulary the reader meets across the whole book
/// and not a word printed twice on one page. The term breaks a tie, which is what makes the order reproducible
/// rather than merely stable.
fn promoted(counts: &BTreeMap<String, Tally>, bar: usize) -> Vec<Tag> {
    let mut tags: Vec<Tag> = counts
        .iter()
        .filter(|(_, tally)| tally.pages.len() >= bar)
        .map(|(term, tally)| Tag {
            term: term.clone(),
            pages: tally.pages.iter().copied().collect(),
            count: tally.count,
        })
        .collect();

    tags.sort_by(|left, right| {
        right
            .pages
            .len()
            .cmp(&left.pages.len())
            .then(right.count.cmp(&left.count))
            .then(left.term.cmp(&right.term))
    });

    tags
}

/// **The vocabulary a book's pages carry, and the tags among it.**
///
/// Three answers, and each is a fact read off the page rather than a judgement:
///
/// 1. **The terms** — the words the book prints, with its own furniture taken out first, because a footer prints on
///    every page and would otherwise make the footer the most repeated word in the book ([`prose_of`]).
/// 2. **The pages each term prints on** — one entry per page, in the order the pages run, so the citation a tag
///    carries is the book's own and not a range the reader has to do arithmetic on.
/// 3. **Which of them are tags** — those clearing [`TAG_MIN_PAGES`]. Everything else is vocabulary: present,
///    counted, and not promoted.
///
/// **Reproducible by construction**, for the reason in the module documentation: nothing here consults a model, so
/// the same book processed twice yields the same tags. The reader's placement question (*"either in the yaml file
/// or some other place whatever suits better"*) is answered by the book-level block in `map.yaml` carrying term,
/// pages and count, and each record carrying **names** read out of that one vocabulary ([`names_in`]).
#[must_use]
pub fn vocabulary(pages: &[(u32, &str)]) -> Vec<Tag> {
    vocabulary_at(pages, TAG_MIN_PAGES)
}

/// **The same reading at any bar**, so the number can be re-read from the data rather than argued from a constant.
///
/// The measurement instrument runs this over the whole book; [`TAG_MIN_PAGES`] is one reading of it.
#[must_use]
pub fn vocabulary_at(pages: &[(u32, &str)], bar: usize) -> Vec<Tag> {
    let readings: Readings = pages
        .iter()
        .map(|(number, text)| (*number, tokens_of(text)))
        .collect();

    let phrases = phrase_tallies(&readings);
    let surviving = surviving_phrases(&phrases, bar);
    let mut counts = word_tallies(&readings, &surviving);

    for (key, tally) in &phrases {
        if surviving.contains(key) {
            counts.entry(key.clone()).or_default().merge(tally);
        }
    }

    promoted(&folded(counts), bar)
}

/// **The tags a set of pages carries**, by name, in the order the vocabulary runs.
///
/// **The vocabulary stays in one place.** A chapter's own pages are too few to clear a book-wide bar, so reading
/// each chapter on its own would report that chapter's rare words and put a second vocabulary beside the first —
/// the two would then have to agree, and nothing would make them. A record carries names out of the book's list,
/// which is the shape `00339` step 4 prescribes: term, pages and count at the book level, names on each record.
#[must_use]
pub fn names_in(tags: &[Tag], pages: &[u32]) -> Vec<String> {
    let here: BTreeSet<u32> = pages.iter().copied().collect();

    tags.iter()
        .filter(|tag| tag.pages.iter().any(|page| here.contains(page)))
        .map(|tag| tag.term.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a reading of these pages names this term.
    fn carries(pages: &[(u32, &str)], bar: usize, term: &str) -> bool {
        vocabulary_at(pages, bar).iter().any(|tag| tag.term == term)
    }

    #[test]
    fn the_stop_list_carries_no_duplicate_and_answers_both_kinds_of_word() {
        let unique: HashSet<&str> = STOP_WORDS.iter().copied().collect();

        assert_eq!(unique.len(), STOP_WORDS.len(), "a duplicate would be read twice");

        // **The lookup, not the order** — the list is grouped by kind in the source, so what it has to prove is that
        // a word a book talks with is one and a word a book is about is not.
        assert!(is_stop("the"), "a function word is not a subject");
        assert!(is_stop("two"), "a numeral is a count, not a subject");
        assert!(is_stop("hence"), "a connective is not a subject");
        assert!(is_stop("example"), "the book talking about itself is not its subject");

        assert!(!is_stop("gyroscope"), "the book's own subject must survive the list");
        assert!(!is_stop("frame"), "so must a word an idiom is made of");
        assert!(!is_stop("water"), "and one printed on 126 pages of the carried book");
    }

    #[test]
    fn a_term_printed_once_in_the_whole_book_is_not_a_tag() {
        let pages = [(1u32, "gyroscope"), (2, "gyroscope"), (3, "leverage")];

        assert!(carries(&pages, 2, "gyroscope"), "the reader's own rule: printed twice, so a tag");
        assert!(!carries(&pages, 2, "leverage"), "printed once, so vocabulary and not a tag");
    }

    #[test]
    fn the_pages_a_tag_carries_are_the_pages_it_prints_on() {
        let pages = [(4u32, "motion"), (9, "motion"), (11, "motion")];

        let tags = vocabulary_at(&pages, 2);

        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].pages, vec![4, 9, 11], "one entry per page, not a range");
        assert_eq!(tags[0].count, 3);
    }

    #[test]
    fn the_same_book_tagged_twice_yields_the_same_tags() {
        let pages = [
            (1u32, "A force acts on a body and the body moves."),
            (2, "The force is measured with a spring."),
            (3, "Motion is measured from the point of view."),
        ];

        assert_eq!(vocabulary(&pages), vocabulary(&pages), "the vocabulary is reproducible, not generated");
    }

    #[test]
    fn a_multi_word_term_stays_whole() {
        let pages = [
            (1u32, "a frame of reference is chosen"),
            (2, "the frame of reference moves with it"),
            (3, "another frame of reference is fixed"),
        ];

        assert!(carries(&pages, 2, "frame of reference"), "the idiom stays whole");
        assert!(!carries(&pages, 2, "frame"), "the phrase's own words are not counted a second time");
    }

    #[test]
    fn a_plural_the_book_also_prints_is_one_tag() {
        let pages = [
            (1u32, "the qualities of a body"),
            (2, "one quality is measured"),
            (3, "the qualities are recorded"),
        ];

        assert!(carries(&pages, 2, "quality"), "the two forms are one subject");
        assert!(!carries(&pages, 2, "qualities"), "the form the vocabulary matched on is the one it prints");
    }

    #[test]
    fn a_higher_bar_never_names_more_tags_than_a_lower_one() {
        let pages = [
            (1u32, "motion is measured"),
            (2, "the motion of a body"),
            (3, "force acts on the body"),
            (4, "a spring measures motion"),
        ];

        let wide = vocabulary_at(&pages, 2).len();
        let narrow = vocabulary_at(&pages, 4).len();

        assert!(narrow <= wide, "a bar of {narrow} against {wide}");
    }

    #[test]
    fn a_line_the_whole_book_repeats_is_not_the_book_s_prose() {
        let pages: Vec<(u32, &str)> = (1..=12).map(|page| (page, "Physics of Motion")).collect();

        let prose = prose_of(&pages, &[]);

        assert!(
            prose.iter().all(|(_, text)| text.is_empty()),
            "a line printing on every page is furniture, so the footer is not the book's subject"
        );
    }

    #[test]
    fn a_credit_line_is_not_the_book_s_prose() {
        let prose = prose_of(&[(1u32, "Reproduced by permission of the photographer.")], &[]);

        assert!(prose[0].1.is_empty(), "a figure credit is the publisher's, not the book's prose");
    }

    #[test]
    fn a_record_carries_the_names_a_page_set_carries() {
        let pages = [(1u32, "motion"), (2, "motion"), (5, "force"), (6, "force")];

        let names = names_in(&vocabulary_at(&pages, 2), &[1, 2]);

        assert_eq!(names, vec!["motion"], "the record carries names, and the vocabulary stays in one place");
    }
}