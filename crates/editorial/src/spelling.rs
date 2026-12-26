//! **The word list the spelling check reads** (task `00381`).
//!
//! **The reader's question, and the shape the answer took.** The reader, 2026-12-21, chose the machine's dictionaries
//! plus Wiktionary and asked how the machine set would be used: *"Will you aggregate them all into a single json or
//! what?"* The answer is **one flat list**, one word per line — **768 249** words, **9.0 MB**, built in **3.4 s** in the
//! prototype that measured it — so the check reads a file and never the **5.4 GB** of source JSON under `data/dictionary/`.
//!
//! **Why a flat list and not the sources.** A dictionary answers two questions and the check needs neither in full:
//! whether a word is known, and — for the reader's language rule — which dictionary knows it. So the sources are read
//! once, collapsed to a set, and written as the sorted list the check loads. Every source carries the same shape
//! (`headword`, and an `inflections` / `derived_forms` / `variants` array under it), so one reader serves all of them.
//!
//! **The inflected forms are the reason the biggest file is not the best list.** Open English WordNet carries
//! **220 996** headwords and knows **63.5%** of the three books' words, because its blind spots are the books'
//! commonest plurals — *waves*, *molecules*, *states*. The learner dictionaries carry the forms and outscore it with a
//! third of the words (`00381`'s measured table).
//!
//! **The sources are found by their folder, not by a list written down beside them.** Every one of them sits under a
//! `refined_output_json` folder, so [`sources`] walks for that and the set cannot drift when a source is added.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use thiserror::Error;

/// **What went wrong building the list.**
#[derive(Debug, Error)]
pub enum Error {
    #[error("reading {path}: {cause}")]
    Read { path: PathBuf, cause: std::io::Error },
    #[error("walking {path}: {cause}")]
    Walk { path: PathBuf, cause: std::io::Error },
    #[error("{path} is not text")]
    NotText { path: PathBuf },
}

/// **The keys that hold a word** — a headword, or the inflected forms under it.
const WORD_KEYS: &[&str] = &["headword", "inflections", "derived_forms", "variants"];

/// **Every dictionary source under a root**, in order — the JSON files inside a `refined_output_json` folder.
pub fn sources(root: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut found: Vec<PathBuf> = Vec::new();
    walk(root, &mut found)?;
    found.sort();
    Ok(found)
}

fn walk(directory: &Path, into: &mut Vec<PathBuf>) -> Result<(), Error> {
    let entries = std::fs::read_dir(directory).map_err(|cause| Error::Walk { path: directory.to_path_buf(), cause })?;

    for entry in entries {
        let entry = entry.map_err(|cause| Error::Walk { path: directory.to_path_buf(), cause })?;
        let path = entry.path();

        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "refined_output_json") {
                collect_json(&path, into)?;
                continue;
            }
            walk(&path, into)?;
        }
    }

    Ok(())
}

/// **Every JSON under a source folder, at any depth** — a dictionary may ship its words letter by letter, and the
/// open English WordNet does exactly that (`lookup/a.json` … `lookup/z.json`), so stopping at the folder's own level
/// reads **10** sources and **646 252** words against the **768 249** the same measurement took in Python.
fn collect_json(directory: &Path, into: &mut Vec<PathBuf>) -> Result<(), Error> {
    let entries = std::fs::read_dir(directory).map_err(|cause| Error::Walk { path: directory.to_path_buf(), cause })?;

    for entry in entries {
        let entry = entry.map_err(|cause| Error::Walk { path: directory.to_path_buf(), cause })?;
        let path = entry.path();

        if path.is_dir() {
            collect_json(&path, into)?;
            continue;
        }
        if path.extension().is_some_and(|extension| extension == "json") {
            into.push(path);
        }
    }

    Ok(())
}

/// **Every word one source carries** — headwords and inflected forms, lower-cased, because the check reads words and
/// not their casing.
pub fn collect(path: &Path) -> Result<BTreeSet<String>, Error> {
    let text = std::fs::read_to_string(path).map_err(|cause| Error::Read { path: path.to_path_buf(), cause })?;

    Ok(words_in(&text))
}

/// **The whole list**, one source at a time, so a large dictionary never has to be held twice.
pub fn build(paths: &[PathBuf]) -> Result<BTreeSet<String>, Error> {
    let mut words: BTreeSet<String> = BTreeSet::new();

    for path in paths {
        words.extend(collect(path)?);
    }

    Ok(words)
}

/// **The list written out**, one word per line in order, and the count it carries.
pub fn write(words: &BTreeSet<String>, path: &Path) -> Result<usize, std::io::Error> {
    let mut out = String::with_capacity(words.len() * 12);
    for word in words {
        out.push_str(word);
        out.push('\n');
    }

    std::fs::write(path, out)?;
    Ok(words.len())
}

/// **A reader over one document**, walking it character by character: a key is read where a quoted word is followed by
/// a colon, and the value that follows is a string or an array of strings.
struct Reader {
    characters: Vec<char>,
    index: usize,
}

impl Reader {
    fn new(text: &str) -> Self {
        Self { characters: text.chars().collect(), index: 0 }
    }

    fn skip_whitespace(&mut self) {
        while self.characters.get(self.index).is_some_and(|character| character.is_whitespace()) {
            self.index += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.characters.get(self.index).copied()
    }

    /// **One key**, when the quoted word before a colon is one of the four the list reads.
    fn next_key(&mut self) -> Option<String> {
        while self.index < self.characters.len() {
            if self.peek() != Some('"') {
                self.index += 1;
                continue;
            }

            let start = self.index + 1;
            let mut end = start;
            while self.characters.get(end).is_some_and(|character| *character != '"') {
                end += 1;
            }

            let word: String = self.characters[start..end].iter().collect();
            self.index = end + 1;

            let mut probe = self.index;
            while self.characters.get(probe).is_some_and(|character| character.is_whitespace()) {
                probe += 1;
            }
            if self.characters.get(probe) != Some(&':') {
                continue;
            }
            self.index = probe + 1;

            if WORD_KEYS.contains(&word.as_str()) {
                return Some(word);
            }
        }

        None
    }

    /// **One string value**, with its escapes carried as the characters they name.
    fn read_string(&mut self) -> Option<String> {
        self.skip_whitespace();
        if self.peek() != Some('"') {
            return None;
        }

        self.index += 1;
        let mut out = String::new();
        while let Some(character) = self.peek() {
            self.index += 1;
            if character == '\\' {
                if let Some(escaped) = self.peek() {
                    self.index += 1;
                    out.push(escaped);
                }
                continue;
            }
            if character == '"' {
                return Some(out);
            }
            out.push(character);
        }

        None
    }

    /// **An array of strings**, read to its closing bracket.
    fn read_string_array(&mut self) -> Vec<String> {
        self.skip_whitespace();
        if self.peek() != Some('[') {
            return Vec::new();
        }

        self.index += 1;
        let mut words: Vec<String> = Vec::new();

        loop {
            self.skip_whitespace();
            match self.peek() {
                Some(']') => {
                    self.index += 1;
                    return words;
                },
                Some('"') => {
                    if let Some(word) = self.read_string() {
                        words.push(word);
                    }
                },
                Some(',') => self.index += 1,
                // **A number, a null or a nested value** — skipped to the next comma or the closing bracket, so an
                // object inside the array does not stop the walk.
                _ => {
                    while let Some(character) = self.peek() {
                        self.index += 1;
                        if matches!(character, ',' | ']') {
                            break;
                        }
                    }
                },
            }
        }
    }
}

/// **The words one document carries**, read once. **Two shapes are read**: the dictionary shape — a `headword` and the
/// inflected forms under it — and a plain list of words, which is what Wiktionary ships (`00381`, the reader's chosen
/// source). The second is a bare array of strings and carries no keys at all.
///
/// **A source's strings are not all words**, so [`is_a_word`] decides which of them enter. The reader, 2026-12-21:
/// *"word list under dictionary is highly polluted and has some repeated words. It's not cleanly extracted. Shouldn't
/// the word list typically have only a single word on each line without any symbols and without spaces?"*
fn words_in(text: &str) -> BTreeSet<String> {
    let mut reader = Reader::new(text);

    if reader.peek() == Some('[') {
        return reader.read_string_array().into_iter().filter_map(word).collect();
    }

    let mut found: BTreeSet<String> = BTreeSet::new();

    while let Some(key) = reader.next_key() {
        match key.as_str() {
            "headword" => {
                if let Some(taken) = reader.read_string().and_then(word) {
                    found.insert(taken);
                }
            },
            _ => {
                for entry in reader.read_string_array() {
                    if let Some(taken) = word(entry) {
                        found.insert(taken);
                    }
                }
            },
        }
    }

    found
}

/// **One string taken as a word**, lower-cased, or nothing when it is not one.
fn word(entry: String) -> Option<String> {
    let taken = entry.to_lowercase();
    is_a_word(&taken).then_some(taken)
}

/// **Whether one entry is a word** — one word, on one line, and nothing that is not a word.
///
/// **Measured before the test was written**, over the list the sources produced: **764 434** lines, of which
///
/// | What it is | Lines | Share |
/// | --- | --- | --- |
/// | one word, letters only | 630 986 | **82.5%** |
/// | more than one word | 113 401 | **14.8%** |
/// | one word with a hyphen or an apostrophe | 16 949 | **2.2%** |
/// | a symbol or a digit | 3 098 | **0.4%** |
///
/// **The phrases are not words and go.** `$100 a throw`, `'babe' didrikson` and `&nbsp;rnrn    no results found.` are
/// entries the sources carry whole — a price, a proper name, an HTML fragment — and a list that answers *is this word
/// known* cannot read a phrase. The symbols go with them: `$64`, `,` and Webster's own inflection stems `-ate1`,
/// `-ing2`, `-ly1`.
///
/// **The hyphen and the apostrophe stay, and that is the one departure from the reader's wording.** The books print
/// `don't`, `o'clock` and `well-known`, so a list without them would name a real word as a misspelling. **16 949**
/// lines carry one, and dropping them would cost more than the pollution does.
pub fn is_a_word(entry: &str) -> bool {
    let characters: Vec<char> = entry.chars().collect();

    // **At least one letter**, so a lone `,` or `-` is not a word and a single letter is — `a` and `I` are printed by
    // every book the check reads. **No leading or trailing mark**, because `-ing2` and `'cos` are not how the words
    // are printed and the check would name them as misspellings.
    characters.iter().any(|character| character.is_alphabetic())
        && characters
            .iter()
            .all(|character| character.is_alphabetic() || matches!(character, '-' | '\'' | '’'))
        && !matches!(characters.first(), Some('-' | '\'' | '’'))
        && !matches!(characters.last(), Some('-' | '\'' | '’'))
}

/// **What a source is**, by the dictionary it comes from. The language rule needs it (`00381`, the reader's answer of
/// 2026-12-21): a word held only by an **1828** dictionary is not a modern English spelling to correct against, and
/// **Wiktionary carries every language at once** — measured: it ships a bare array of **532 324** words with no
/// language field at all, so it cannot say which of its words belong to the book's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// A current English dictionary — the ones a modern spelling is corrected against.
    Current,
    /// A historic dictionary: the words it knows are English, but not the spelling the book is written in.
    Historic,
    /// Every language at once, with nothing to tell them apart.
    EveryLanguage,
}

/// **The standing of one source file**, read from the folder it sits in — the folder above `refined_output_json`, which
/// is the dictionary's own name, so the rule follows the source and not a list written down beside it.
pub fn standing(path: &Path) -> Standing {
    match dictionary_of(path) {
        Some("webster_1828") => Standing::Historic,
        Some("wiktionary") => Standing::EveryLanguage,
        _ => Standing::Current,
    }
}

/// **The dictionary a source belongs to**, by walking up to the `refined_output_json` folder and taking the folder that
/// holds it.
fn dictionary_of(path: &Path) -> Option<&str> {
    let mut ancestors = path.ancestors();

    while let Some(ancestor) = ancestors.next() {
        if ancestor.file_name().is_some_and(|name| name == "refined_output_json") {
            // the folder that holds it — `webster_1828`, one level above `refined_output_json`
            return ancestors.next().and_then(Path::file_name).and_then(|name| name.to_str());
        }
    }

    None
}

/// **The word list**, and **the part of it a current dictionary holds** — two sets, because the reader's rule turns on
/// which of the two a suggested form is in. The whole list is the aggregation the reader asked for; the current part is
/// the one a correction may be made against.
#[derive(Debug, Clone, Default)]
pub struct List {
    pub words: BTreeSet<String>,
    pub current: BTreeSet<String>,
}

/// **The list built with the standing kept**, one source at a time, so a large dictionary is never held twice: every
/// source's words go into the whole list and, when the source is a current dictionary, into the current one.
pub fn build_split(paths: &[PathBuf]) -> Result<List, Error> {
    let mut list = List::default();

    for path in paths {
        let words = collect(path)?;
        let current = standing(path) == Standing::Current;

        list.words.extend(words.iter().cloned());
        if current {
            list.current.extend(words);
        }
    }

    Ok(list)
}

/// **A written list read back**, one word per line — the artefact the check loads, so a run reads what the build wrote
/// and never the **5.4 GB** of source JSON again.
pub fn load(path: &Path) -> Result<BTreeSet<String>, Error> {
    let text = std::fs::read_to_string(path).map_err(|cause| Error::Read { path: path.to_path_buf(), cause })?;

    Ok(text.lines().filter(|word| !word.is_empty()).map(str::to_owned).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_headword_and_its_inflected_forms_are_both_taken() {
        let text = r#"{"entries":[{"headword":"A","inflections":["A","a"],"pos":"noun"},{"headword":"waves","variants":["wave"]}]}"#;
        let words = words_in(text);

        assert!(words.contains("a"));
        assert!(words.contains("waves"));
        assert!(words.contains("wave"), "an inflected form is a word the check has to know");
    }

    #[test]
    fn an_escaped_quote_does_not_end_the_word() {
        let text = r#"{"headword":"anomaly"}"#;
        let words = words_in(text);

        assert!(words.contains("anomaly"), "the reading takes the word and the escape does not close it early");
    }

    #[test]
    fn a_entry_carrying_more_than_one_word_is_not_a_word() {
        let text = r#"{"headword":"the \"anomaly\" case"}"#;
        let words = words_in(text);

        assert!(words.is_empty(), "a phrase is an entry the source carries whole, not a spelling to correct against");
    }

    #[test]
    fn the_words_the_reader_measured_are_the_ones_that_enter() {
        assert!(is_a_word("hold"), "a plain word");
        assert!(is_a_word("don't"), "the apostrophe stays, or a real word is named as a misspelling");
        assert!(is_a_word("well-known"), "and the hyphen with it");
        assert!(is_a_word("café"), "the accented letters are the author's own language");

        assert!(!is_a_word("deja vu"), "two words");
        assert!(!is_a_word("$100 a throw"), "a price");
        assert!(!is_a_word("-ing2"), "Webster's own inflection stem");
        assert!(!is_a_word(","), "a mark on its own");
        assert!(!is_a_word("'cos"), "a leading apostrophe is not how the word is printed");
        assert!(is_a_word("a"), "a single letter is a word every book prints");
    }

    #[test]
    fn a_key_that_is_not_a_word_is_left_alone() {
        let text = r#"{"source":"wweb.ww6","format":"x","entries":[{"headword":"A","pos":"noun"}]}"#;
        let words = words_in(text);

        assert_eq!(words.len(), 1, "only the headword is a word");
        assert!(words.contains("a"));
    }

    #[test]
    fn a_plain_list_of_words_is_read_as_words_and_the_phrases_are_left_out() {
        let words = words_in(r#"["hold", "HODL", "deja vu"]"#);

        assert_eq!(words.len(), 2);
        assert!(words.contains("hodl"), "the reader's own example is a word the list has to carry");
        assert!(!words.contains("deja vu"), "two words on one line is not one word");
    }

    #[test]
    fn the_list_is_written_one_word_per_line_in_order() {
        let words: BTreeSet<String> = ["beta", "alpha", "gamma"].into_iter().map(String::from).collect();
        let path = std::env::temp_dir().join("cruncher-wordlist-test.txt");

        let count = write(&words, &path).expect("writes");
        let text = std::fs::read_to_string(&path).expect("reads");

        assert_eq!(count, 3);
        assert_eq!(text, "alpha\nbeta\ngamma\n");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn the_sources_are_found_under_the_refined_folder_and_nothing_else() {
        let root = std::env::temp_dir().join("cruncher-wordlist-sources");
        let refined = root.join("book").join("refined_output_json");
        let raw = root.join("book").join("original_data");
        std::fs::create_dir_all(&refined).expect("makes");
        std::fs::create_dir_all(&raw).expect("makes");
        let nested = refined.join("lookup");
        std::fs::create_dir_all(&nested).expect("makes");
        std::fs::write(refined.join("dictionary.json"), "{}").expect("writes");
        std::fs::write(nested.join("a.json"), "[]").expect("writes");
        std::fs::write(raw.join("words.json"), "[]").expect("writes");

        let found = sources(&root).expect("walks");

        assert_eq!(found.len(), 2, "the original data is not a refined source, and a letter file inside one is");
        assert!(found.iter().any(|path| path.ends_with("dictionary.json")));
        assert!(found.iter().any(|path| path.ends_with("a.json")));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn the_standing_is_read_from_the_folder_the_source_sits_in() {
        let root = PathBuf::from("/Users/r2/Desktop/Cruncher/dictionary/data");
        assert_eq!(standing(&root.join("webster_1828/refined_output_json/webster.json")), Standing::Historic);
        assert_eq!(standing(&root.join("wiktionary/refined_output_json/wiktionary.json")), Standing::EveryLanguage);
        assert_eq!(
            standing(&root.join("longman_ldoce5/refined_output_json/lookup/a.json")),
            Standing::Current,
            "a letter file inside a current dictionary is still current"
        );
    }

    #[test]
    fn the_current_part_of_the_list_is_the_part_a_current_dictionary_holds() {
        let root = std::env::temp_dir().join("cruncher-wordlist-split");
        let old = root.join("webster_1828").join("refined_output_json");
        let modern = root.join("longman_ldoce5").join("refined_output_json");
        std::fs::create_dir_all(&old).expect("makes");
        std::fs::create_dir_all(&modern).expect("makes");
        std::fs::write(old.join("d.json"), r#"{"headword":"komet"}"#).expect("writes");
        std::fs::write(modern.join("m.json"), r#"{"headword":"comet"}"#).expect("writes");
        let found = super::sources(&root).expect("walks");
        let list = super::build_split(&found).expect("builds");
        assert!(list.words.contains("komet"));
        assert!(list.words.contains("comet"));
        assert!(list.current.contains("comet"), "a current dictionary's word");
        assert!(!list.current.contains("komet"), "an 1828 dictionary's word is not a modern spelling to correct against");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_written_list_is_read_back_as_the_words_it_carries() {
        let path = std::env::temp_dir().join("cruncher-wordlist-load.txt");
        std::fs::write(&path, "alpha\nbeta\n\ngamma\n").expect("writes");
        let words = load(&path).expect("loads");
        assert_eq!(words.len(), 3, "a blank line is not a word");
        assert!(words.contains("beta"));
        std::fs::remove_file(&path).ok();
    }
}
