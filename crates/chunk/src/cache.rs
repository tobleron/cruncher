//! **A model leg's answer, stored and read back** (task `00304` step 6).
//!
//! The reader, 2026-12-22: *"Cache both, keyed on the line and the model."* The rule it serves is
//! `docs/CRUNCHER_REQUIREMENTS.txt` §5 — a leg's answer is computed once and read back, and a line the rules left
//! untouched keeps its answer while a line they changed is asked again. The reason is the archive's own: an identical
//! file processed twice produces an identical entry, which a leg that drifts between runs breaks unless its answer is
//! computed once.
//!
//! **The key is what the question carried, and not the line alone.** [`crate::restore::question`] puts three things in
//! front of the model — the rule that raised the line, the line as the chapter reads it, and the page's own copy of it
//! where a page was found. An answer taken against one of those is not evidence about another, so all three are in the
//! key: the same line under two rules is two questions, and the same line against two pages is two questions.
//!
//! **A refusal is cached, and that is where the cost is.** Measured on the first run: **86** lines were refused for
//! running past one line, and the repair leg cost **2.20 h** for **246** lines on *Science of Everyday Things*. A
//! refused line costs the endpoint what a repaired one costs, so caching only the repairs would leave most of a run to
//! be paid again.
//!
//! **The shape is the picture cache's, and deliberately.** [`crate::descriptions`] stores one reading per picture
//! keyed on the figure's name and carries the model that made it, for the reason `00335` step 3 gives. This is the same
//! store under a different key, because two caches that drift apart are two rules. **One difference is taken and
//! recorded**: `descriptions` carries the model without gating on it, and this one gates — a reading taken by one model
//! is not evidence about another, which is the sentence the picture cache's own note gives, so the gate is that
//! sentence applied rather than a second rule invented.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

/// **The file the answers are cached in**, in the entry root beside the report the run writes.
///
/// Beside the report and not inside a chapter, for the reason the other two legs give: the answers are a measurement
/// of a run and not the run's content, and a chapter is read by the reader.
pub const FILE: &str = "answers.json";

/// **The separator between the parts of a key.** A typeset page prints none, so no line can carry one and collide with
/// another — and the key stays readable in the file, which a hashed key would not be.
const SEPARATOR: char = '\u{1f}';

/// **What one entry's model answers are**, keyed on what the question carried and carrying the model that made them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Answers {
    model: String,
    outcomes: BTreeMap<String, String>,
}

impl Answers {
    /// Nothing answered yet — an entry that has never been through a model leg, and the case a fresh clone is in.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// **The answers on disk, under the model that made them.** A missing file is an empty set and not a failure, and
    /// so is a file whose model is not the one asking — a reading taken by one model is not evidence about another.
    #[must_use]
    pub fn read(path: &Path, model: &str) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::empty() };
        let Ok(parsed) = serde_json::from_str::<Value>(&text) else { return Self::empty() };

        let holder = parsed.get("model").and_then(Value::as_str).unwrap_or("").to_string();
        if holder != model {
            return Self::empty();
        }

        let outcomes = parsed
            .get("answers")
            .and_then(Value::as_object)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|(key, value)| value.as_str().map(|text| (key.clone(), text.to_string())))
                    .collect()
            })
            .unwrap_or_default();

        Self { model: model.to_string(), outcomes }
    }

    /// Write the set with the model named — a reading taken by one model is not evidence about another, and the
    /// reader's answer keys the cache on both.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        let mut entries = Map::new();
        for (key, outcome) in &self.outcomes {
            entries.insert(key.clone(), Value::String(outcome.clone()));
        }

        let mut root = Map::new();
        root.insert("model".into(), Value::String(self.model.clone()));
        root.insert("answers".into(), Value::Object(entries));

        std::fs::write(path, serde_json::to_string_pretty(&Value::Object(root))?)
    }

    /// **The key a question is stored and read under** — the rule that raised the line, the line as the chapter reads
    /// it, and the page's own copy of it where a page was found. All three are in the question, so all three are in
    /// the key, and a line the rules moved is a different question and is asked again.
    #[must_use]
    pub fn key_of(rule: &str, line: &str, printed: Option<&str>) -> String {
        format!("{rule}{SEPARATOR}{line}{SEPARATOR}{}", printed.unwrap_or(""))
    }

    /// One question's answer, by its key.
    #[must_use]
    pub fn lookup(&self, key: &str) -> Option<&str> {
        self.outcomes.get(key).map(String::as_str)
    }

    /// Record one answer. **An empty outcome is not recorded**, so the line keeps its own question next run rather
    /// than being answered with nothing — the same reading [`crate::descriptions`] takes over a picture that will not
    /// be described.
    pub fn put(&mut self, key: &str, outcome: String) {
        let outcome = outcome.trim().to_string();
        if !key.is_empty() && !outcome.is_empty() {
            self.outcomes.insert(key.to_string(), outcome);
        }
    }

    /// **Replace one answer**, so a line answered twice under one question keeps one entry.
    pub fn record(&mut self, rule: &str, line: &str, printed: Option<&str>, outcome: String) {
        self.put(&Self::key_of(rule, line, printed), outcome);
    }

    /// The model whose answers these are.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// **How many questions are answered**, which is the count a run reports beside the ones it asked.
    #[must_use]
    pub fn len(&self) -> usize {
        self.outcomes.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.outcomes.is_empty()
    }

    /// Set the model these answers belong to.
    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// **The answer is read back on a second run**, which is the whole point: the line is the same, the rule is the
    /// same and the page is the same, so the question is the same and the endpoint is not asked twice.
    #[test]
    fn an_answer_is_read_back_on_a_second_run_under_the_same_model() {
        let directory = std::env::temp_dir().join("cruncher-cache-read-back");
        fs::create_dir_all(&directory).expect("makes the directory");
        let path = directory.join(FILE);

        let mut first = Answers::empty().with_model("the-test-model");
        let key = Answers::key_of("glued_word", "the churchof St Irene", None);
        first.record("glued_word", "the churchof St Irene", None, "repaired: the church of St Irene".to_string());
        first.write(&path).expect("writes");

        let second = Answers::read(&path, "the-test-model");
        assert_eq!(second.len(), 1, "the answer is on disk");
        assert_eq!(second.lookup(&key), Some("repaired: the church of St Irene"));
        assert_eq!(second.model(), "the-test-model");
    }

    /// **A line the rules moved is asked again** — the reader's own test for the cache, and the one that keeps it from
    /// answering a question nobody asked any more.
    #[test]
    fn a_line_the_rules_changed_is_asked_again() {
        let before = Answers::key_of("glued_word", "the churchof St Irene", None);
        let after = Answers::key_of("glued_word", "the church of St Irene", None);

        assert_ne!(before, after, "the line moved, so the question moved");

        let mut answers = Answers::empty().with_model("the-test-model");
        answers.record("glued_word", "the churchof St Irene", None, "repaired: the church of St Irene".to_string());

        assert_eq!(answers.lookup(&after), None, "the new line is not answered by the old one");
    }

    /// **The rule and the page are in the key too** — the same line under a second rule is a second question.
    #[test]
    fn the_same_line_under_a_second_rule_is_a_second_question() {
        let one = Answers::key_of("glued_word", "the churchof", None);
        let two = Answers::key_of("split_word", "the churchof", None);
        let three = Answers::key_of("glued_word", "the churchof", Some("the church of"));

        assert_ne!(one, two);
        assert_ne!(one, three);
    }

    /// **A refusal is kept**, because a refused line costs the endpoint what a repaired one costs — measured: **86**
    /// lines refused for running past one line on the first run.
    #[test]
    fn a_refusal_is_kept_and_read_back() {
        let mut answers = Answers::empty().with_model("the-test-model");
        answers.record("glued_word", "a very long line", None, "a paragraph — the answer ran past one line".to_string());

        assert_eq!(
            answers.lookup(&Answers::key_of("glued_word", "a very long line", None)),
            Some("a paragraph — the answer ran past one line")
        );
    }

    /// **A missing file is an empty set and not a failure** — every entry that has not had a model leg is a legal
    /// state, the same reading the picture cache takes.
    #[test]
    fn a_missing_file_is_an_empty_set() {
        let missing = std::env::temp_dir().join("cruncher-cache-no-such-file.json");
        let _ = fs::remove_file(&missing);

        assert_eq!(Answers::read(&missing, "the-test-model"), Answers::empty());
        assert!(Answers::read(&missing, "the-test-model").is_empty());
    }

    /// **Another model reads nothing**, which is the reader's answer taken literally — keyed on the line *and the
    /// model*, and the picture cache's own sentence: a reading taken by one model is not evidence about another.
    #[test]
    fn another_model_reads_nothing() {
        let directory = std::env::temp_dir().join("cruncher-cache-model");
        fs::create_dir_all(&directory).expect("makes the directory");
        let path = directory.join(FILE);

        let mut held = Answers::empty().with_model("the-first-model");
        held.record("glued_word", "the churchof", None, "repaired: the church of".to_string());
        held.write(&path).expect("writes");

        assert_eq!(Answers::read(&path, "the-second-model"), Answers::empty());
        assert_eq!(Answers::read(&path, "the-first-model").len(), 1);
    }

    /// **An empty outcome is not recorded**, so the line keeps its question next run rather than being answered with
    /// nothing — a failed call is reported and the line is left as it was.
    #[test]
    fn an_empty_outcome_is_not_recorded() {
        let mut answers = Answers::empty().with_model("the-test-model");
        answers.record("glued_word", "the churchof", None, "   ".to_string());

        assert!(answers.is_empty(), "nothing was recorded");
    }
}