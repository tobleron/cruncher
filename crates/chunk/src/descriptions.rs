//! **What a picture is, in one line the model can read** (task `00376`).
//!
//! The reader, 2026-12-21: *"The markdown will have the picture figure number + the description generated for that
//! picture in ultra concise output so that it does not add a lot of noise the content but still let the model that
//! will process the markdown chunk later to have a gist of what it is, as if it is like metadata."*
//!
//! One concern: **the reading and its record**. The description is a reading the vision model makes and not a fact
//! the book prints, so it is cached per figure and marked as generated — the same standing rule the summaries and
//! the redraw carry, and the reason `00335` step 3 asked for a cache keyed on the figure and the model.
//!
//! **The slot it fills already exists.** `syntax::figure` writes `Description: [pending]` into the derived copy
//! precisely so a vision pass has *one line to write into instead of a block to find*, and measured over the entry
//! today: **92** picture lines in the book and **92** empty slots — **184** lines the model reads and cannot use,
//! against **0** descriptions filled. The two lines become one, and the number replaces the file name, because a
//! path is not a number and a model does not open it.
//!
//! **The author's caption is not touched.** The reader, 2026-12-18: the caption is the page's own printed line and
//! travels in both editions; the description is a third member of the block and not a substitution for either.
//!
//! **And the reading travels in one edition and not the other** (the reader, 2026-12-24: *"the markdown chunks hold
//! the model's description of the image, and the asciidoc hold just the image and the caption, and epub and PDF also
//! like that"*), which supersedes `00376` and `00390` putting it in both. **Measured, over all 31 chapters:** the
//! canonical copy carried **92** picture citations and **92** caption lines and **all 92** of those lines were this
//! module's own output — so the canonical copy had no caption of the book's own wherever a vision pass had reached,
//! and the reader's own caption was displaced rather than carried beside it.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

/// **The file the readings are cached in**, beside the pictures it describes — `figures/descriptions.json`.
///
/// Beside them and not in the entry root because the name is the picture's own and a reader looking for what a
/// plate is looks at the plate.
pub const FILE: &str = "descriptions.json";

/// **The longest description the leg writes**, and the reason it is a bound and not a target.
///
/// The reader asked for *ultra concise* output that does not add noise to the content. A plate described in a
/// paragraph is a paragraph of the book's own kind arriving from a model, and the answer check refuses anything
/// longer than [`MAX_CHARACTERS`] rather than trimming it mid-sentence.
pub const MAX_CHARACTERS: usize = 160;

/// **The most words one description carries**, stated in the question as well as checked after it.
pub const MAX_WORDS: usize = 25;

/// **The tokens the reading is answered under**, and the measurement is why it is not the length of the answer.
///
/// The answer is one sentence, but the model **thinks first** and the thinking takes the budget: on
/// `p00011-00` the same ask came back with **1 379** characters of reasoning beside **372** completion tokens, and
/// the first run of the whole leg — capped at `MAX_CHARACTERS * 4`, **640** — returned `p00011-00` as *"the answer
/// was not a line"* while this cap returned a **25**-word sentence for it. A cap sized for the answer alone buys a
/// refusal, which is the same failure `restore::TOKENS` records on the repair leg.
pub const TOKENS: u32 = 1_000;

/// **What the vision model is asked for**, in plain words, and bounded so the answer is a line.
///
/// The caption the book prints is offered when there is one, because the page's own wording is the author's and the
/// description is what the plate *shows* — the two are not the same thing and the question says which is which.
#[must_use]
pub fn question(caption: Option<&str>) -> String {
    let mut out = String::new();

    out.push_str("This is one picture from a book. Say what it shows.\n\n");

    match caption.map(str::trim).filter(|caption| !caption.is_empty()) {
        Some(caption) => {
            out.push_str("The book prints this caption under it:\n\n");
            out.push_str(caption);
            out.push_str("\n\n");
            out.push_str("Do not repeat the caption. Say what is in the picture that the caption does not say.\n\n");
        }
        None => out.push_str("The book prints no caption for it, so say what is in the picture.\n\n"),
    }

    out.push_str("One sentence. No more than ");
    out.push_str(&MAX_WORDS.to_string());
    out.push_str(" words. No heading, no explanation, no quotation marks.\n\n");
    out.push_str("Answer straight away.\n");

    out
}

/// **The figure's own number**, read off the name the pipeline gives it: `p00002-01.png` is page 2, object 01, and
/// the number the reader asked for is **2.1**.
///
/// Zero padding is taken out because `p00002-01` is a file name and `2.1` is a number, and the derived copy carries
/// the second one. A name that does not carry the shape comes back empty rather than guessed at.
#[must_use]
pub fn number_of(figure: &str) -> String {
    let stem = figure.rsplit('/').next().unwrap_or(figure);
    let stem = stem.split('.').next().unwrap_or(stem);
    let mut parts = stem.split('-').filter_map(|part| part.trim().trim_start_matches('p').parse::<u32>().ok());

    match (parts.next(), parts.next()) {
        (Some(page), Some(object)) => format!("{page}.{object}"),
        _ => String::new(),
    }
}

/// **The line the reading is carried in** — the figure number and the reading, one line.
///
/// **One edition and not two** (the reader, 2026-12-24): the canonical copy carries the picture and the author's
/// caption, so this line belongs to the derived copy alone. It stays one function because the number is read off the
/// picture's own file name and both callers would otherwise re-derive it.
///
/// Empty when the reading is missing, so the caller keeps the slot it had rather than writing a number beside
/// nothing.
#[must_use]
pub fn line(number: &str, description: &str) -> String {
    let description = description.trim();

    if number.is_empty() || description.is_empty() {
        return String::new();
    }

    format!("Figure {number} — {description}")
}

/// **The readings of one entry**, keyed on the picture's own file name and carrying the model that made them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Descriptions {
    model: String,
    readings: BTreeMap<String, String>,
}

impl Descriptions {
    /// Nothing read yet — an entry that has never been through the vision pass, and the case a fresh clone is in.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// **The readings on disk**, and a missing file is an empty set and not a failure: `00335`'s pass is a scheduled
    /// phase, so every entry that has not had one is a legal state.
    #[must_use]
    pub fn read(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::empty() };
        let Ok(parsed) = serde_json::from_str::<Value>(&text) else { return Self::empty() };

        let model = parsed.get("model").and_then(Value::as_str).unwrap_or("").to_string();
        let readings = parsed
            .get("descriptions")
            .and_then(Value::as_object)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|(name, value)| value.as_str().map(|text| (name.clone(), text.to_string())))
                    .collect()
            })
            .unwrap_or_default();

        Self { model, readings }
    }

    /// Write the set beside the pictures, with the model named — a reading taken by one model is not evidence about
    /// another, and `00335` step 3 keys the cache on both.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        let mut entries = Map::new();
        for (name, description) in &self.readings {
            entries.insert(name.clone(), Value::String(description.clone()));
        }

        let mut root = Map::new();
        root.insert("model".into(), Value::String(self.model.clone()));
        root.insert("descriptions".into(), Value::Object(entries));

        std::fs::write(path, serde_json::to_string_pretty(&Value::Object(root))?)
    }

    /// **The key a reading is stored and read under**, and the extension is taken off because the two sides name
    /// the picture differently.
    ///
    /// The pass files a reading under `p00021-00` — the picture's own name with no extension, because the name it
    /// was given by `--describe-figures` is the file's stem. A chapter cites `../figures/p00021-00.webp`, with the
    /// extension, so a lookup that took the path's last stretch verbatim asked for the whole name and found
    /// nothing: measured on the re-cut of 2026-12-21, **0** of **92** descriptions were carried and all **92**
    /// slots stayed `Description: [pending]` while the cache held **92** readings.
    ///
    /// **The extension is read and not assumed** (task `00404`) — [`crate::figures::stem_of`] is the one place that
    /// takes it off, so a picture stored under another extension is still found.
    #[must_use]
    pub fn key_of(figure: &str) -> String {
        crate::figures::stem_of(figure).to_string()
    }

    /// One figure's reading, by its file name.
    #[must_use]
    pub fn lookup(&self, figure: &str) -> Option<&str> {
        let name = Self::key_of(figure);
        self.readings.get(&name).map(String::as_str)
    }

    /// Record one reading. An empty description is not recorded, so the slot survives rather than being filled
    /// with nothing.
    pub fn put(&mut self, figure: &str, description: String) {
        let name = Self::key_of(figure);
        let description = description.trim().to_string();

        if !name.is_empty() && !description.is_empty() {
            self.readings.insert(name, description);
        }
    }

    /// The model whose readings these are.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Name the model the readings were taken by, so a set written by two of them says which it is.
    pub fn with_model(&mut self, model: impl Into<String>) {
        self.model = model.into();
    }

    /// How many figures carry a reading.
    #[must_use]
    pub fn count(&self) -> usize {
        self.readings.len()
    }
}

/// **The figure number a reply echoes back is taken out**, and the reason is that the line carries one already: a
/// model answering `Figure 2.1 — a balloon rises.` would put the number on the line twice.
///
/// Only a leading `Figure`/`Fig.`, a bare number and a separator are dropped, and the first word that is neither
/// ends the stripping — so a sentence that happens to open on a word is left alone.
fn strip_number(reply: &str) -> &str {
    let mut rest = reply;

    loop {
        let leading = rest.trim_start();
        let end = leading.find(char::is_whitespace).unwrap_or(leading.len());
        let token = &leading[..end];

        let named = token.eq_ignore_ascii_case("figure") || token.eq_ignore_ascii_case("fig") || token.eq_ignore_ascii_case("fig.");
        let numbered = !token.is_empty() && token.chars().all(|character| character.is_ascii_digit() || matches!(character, '.' | '-'));

        if named || numbered {
            rest = &leading[end..];
            continue;
        }

        return leading.trim_start_matches(|character: char| character.is_whitespace() || matches!(character, ':' | '-' | '—'));
    }
}

/// **Whether a reply is a description and not a paragraph**, and the bound is [`MAX_CHARACTERS`].
///
/// A plate described in a paragraph is the book's own kind of text arriving from a model, which is the noise the
/// reader asked the line not to carry. `None` when the answer runs past the bound, so the caller keeps the slot and
/// the run reports the count rather than writing a paragraph into a line.
#[must_use]
pub fn settled(reply: &str) -> Option<String> {
    let cleaned: String = strip_number(reply.trim().trim_matches('*')).trim().to_string();

    let words = cleaned.split_whitespace().count();

    (words > 0 && words <= MAX_WORDS && cleaned.chars().count() <= MAX_CHARACTERS).then_some(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_figure_number_is_read_off_the_name_and_not_guessed() {
        assert_eq!(number_of("figures/p00002-01.png"), "2.1");
        assert_eq!(number_of("../figures/p00364-00.png"), "364.0");
        assert_eq!(number_of("p00011-12.png"), "11.12");
        assert_eq!(number_of("cover.jpg"), "", "a name that carries no shape is empty");
    }

    #[test]
    fn the_line_is_one_line_and_carries_no_path() {
        assert_eq!(line("2.1", "a balloon rising over a city"), "Figure 2.1 — a balloon rising over a city");
        assert_eq!(line("2.1", "  "), "", "nothing to say is no line");
        assert_eq!(line("", "something"), "", "a number is not invented");
    }

    #[test]
    fn a_paragraph_is_refused_and_a_sentence_is_taken() {
        assert_eq!(settled("A balloon rises over a city skyline while hot air lifts it."), Some("A balloon rises over a city skyline while hot air lifts it.".to_string()));
        assert_eq!(settled("Figure 2.1 — a balloon rises."), Some("a balloon rises.".to_string()), "the number the book prints is taken out");
        assert_eq!(settled(&"word ".repeat(MAX_WORDS + 1)), None, "a paragraph is not a description");
        assert_eq!(settled(""), None);
    }

    #[test]
    fn a_reading_survives_the_write_and_the_read() {
        let directory = std::env::temp_dir().join("cruncher-descriptions-test");
        std::fs::create_dir_all(&directory).expect("the directory");
        let path = directory.join(FILE);

        let mut written = Descriptions::empty();
        written.with_model("gemma");
        // **The key the pass files it under** — the stem, with the extension off — and the lookup below asks for
        // both forms, because the two sides name the picture differently.
        written.put("p00002-01", "a balloon rising over a city".to_string());
        written.put("figures/p00003-00.png", String::new());
        written.write(&path).expect("the set is written");

        let read = Descriptions::read(&path);

        assert_eq!(read.model(), "gemma");
        assert_eq!(read.count(), 1, "an empty description is not recorded");
        assert_eq!(read.lookup("figures/p00002-01.png"), Some("a balloon rising over a city"));
        assert_eq!(read.lookup("p00002-01.png"), Some("a balloon rising over a city"), "the name is the key, not the path");
        assert_eq!(read.lookup("../figures/p00002-01.png"), Some("a balloon rising over a city"), "and not the path a chapter cites");

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn a_missing_file_is_an_empty_set_and_not_a_failure() {
        let read = Descriptions::read(Path::new("/tmp/cruncher-descriptions-absent.json"));

        assert_eq!(read.count(), 0);
        assert_eq!(read.lookup("p00002-01.png"), None);
    }

    #[test]
    fn the_question_offers_the_caption_and_says_not_to_repeat_it() {
        let asked = question(Some("THE FOUR ELEMENTS."));

        assert!(asked.contains("THE FOUR ELEMENTS."), "the page's own wording travels");
        assert!(asked.contains("Do not repeat the caption"), "the description is what the caption does not say");
        assert!(asked.contains("One sentence."), "the answer is bounded");

        let bare = question(None);
        assert!(bare.contains("The book prints no caption"), "the absence is named, not left blank");
    }
}