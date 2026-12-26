//! Pass 2: summaries from Pass 1's polished chapters (task 00244, Phase 7).
//!
//! `_python_scripts/summarizing/summarize_polished.py`. The difference from the ordinary summarising
//! stage (`run.rs`) is not the model call — it is **what the model is handed**. A Pass 2 section
//! is an editorial chapter: it already carries a title, a physical page pair, the printed book
//! pages, and a `chunk=` label, so the provenance is read out of the chapter's own header
//! rather than derived from a chunk name, and the summary is grounded in polished text with the
//! scope saying so (`"generated summary of polished chapter; not raw full text"`). The chapter
//! text loses nothing but its provenance comment lines.
//!
//! The second thing worth reproducing exactly is the **reuse gate**, because it decides whether
//! Pass 2 costs a run of the model or none at all: `_inputs_fingerprint` is a sha256 over
//! `name\0content\0page_range\0` per input sorted by name, then `model\0prompt_version`, and a
//! saved run is reused when `_Summary.md`, `summaries/summary.json` and the recorded fingerprint
//! all exist and the fingerprint matches. A drift in the digest is not visible — it silently
//! re-runs Pass 2 forever — so the byte sequence is asserted against the Python helper.
//!
//! `_load_map` degrades instead of failing: an unreadable `map.yaml` costs the document metadata
//! block, never the run.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sha2::Digest;
use thiserror::Error;

use crate::{prompt, run, save};

/// `PDF_RANGE_RE`, case-insensitive: the chapter's physical page pair.
const PDF_RANGE_RE: &str = r"(?i)PDF physical pp\.\s*(\d+)(?:-(\d+))?";
/// `PRINTED_RANGE_RE`: the printed book page pair, kept apart from the physical one.
const PRINTED_RANGE_RE: &str = r"(?i)printed pp\.\s*(\d+)(?:-(\d+))?";
/// `TITLE_PAGE_RE`: the page the chapter's title sits on, or the wording `unknown`.
const TITLE_PAGE_RE: &str = r"(?i)title_page=(\d+|unknown)";
/// `CHUNK_RE`: the chunk this polished chapter came from; absent means the file is its own name.
const CHUNK_RE: &str = r"(?i)chunk=([^\s;]+)";

/// `page_range`'s wording when no page was found (`_page_range_str`'s default).
const NOT_AVAILABLE: &str = "not available";
/// `page_range_printed`'s wording, and its own default in the Python call.
const NOT_INFERRED: &str = "not inferred";
/// `summary_scope`: what a Pass 2 summary is grounded in, so a reader can tell it apart from a
/// summary of the raw text.
const POLISHED_SCOPE: &str = "generated summary of polished chapter; not raw full text";

/// One summary input, as `polished_chapters_to_summary_inputs` builds it from a chapter file.
///
/// The three fields the dict carries as constants — `"source_range": None`,
/// `"raw_text_available": True`, `"polished": True` — are not fields here: they are
/// [`Input::to_json`]'s, written where the Python dict writes them.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    /// `chunk=`'s value, or the file's own name. Also the summariser's checkpoint key.
    pub name: String,
    pub title: String,
    /// The chapter's text with the provenance lines dropped and the result stripped.
    pub content: String,
    pub start_pdf_page: Option<i64>,
    pub end_pdf_page: Option<i64>,
    /// The title's page, falling back to the chapter's start when the wording is not a number.
    pub title_pdf_page: Option<i64>,
    pub title_printed_page: Option<i64>,
    pub start_printed_page: Option<i64>,
    pub end_printed_page: Option<i64>,
    pub page_range: String,
    pub page_range_printed: String,
    pub chunk_file: String,
}

impl Input {
    /// The dict the Python function returns, key for key and in its insertion order — the
    /// comparison the parity job makes, and the record of what a Pass 2 section claims.
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "title": self.title,
            "content": self.content,
            "start_pdf_page": self.start_pdf_page.map_or(Value::Null, |page| json!(page)),
            "end_pdf_page": self.end_pdf_page.map_or(Value::Null, |page| json!(page)),
            "title_pdf_page": self.title_pdf_page.map_or(Value::Null, |page| json!(page)),
            "title_printed_page": self.title_printed_page.map_or(Value::Null, |page| json!(page)),
            "start_printed_page": self.start_printed_page.map_or(Value::Null, |page| json!(page)),
            "end_printed_page": self.end_printed_page.map_or(Value::Null, |page| json!(page)),
            "page_range": self.page_range,
            "page_range_printed": self.page_range_printed,
            // A polished chapter carries no source range of its own: the pages came off the
            // chapter, not off a `map.yaml` entry.
            "source_range": Value::Null,
            "summary_scope": POLISHED_SCOPE,
            "raw_text_available": true,
            "polished": true,
            "chunk_file": self.chunk_file,
        })
    }

    /// The fields `run::generate` asks for, and the defaults the Python dict already carries.
    ///
    /// `_printed_or_none` returns `int(...)`, so a printed page here is a **number** and reaches
    /// the published block as one (`summary.json` writes `11`, not `"11"`). The ingest path's
    /// printed pages are labels from the map's table and stay strings — [`run::Section`] carries
    /// either, because the Python code publishes whichever type its source held.
    fn to_section(&self) -> run::Section<'_> {
        let printed = |page: Option<i64>| page.map(|page| json!(page));
        run::Section {
            name: self.name.clone(),
            title: self.title.clone(),
            content: &self.content,
            start_pdf_page: self.start_pdf_page,
            end_pdf_page: self.end_pdf_page,
            title_pdf_page: self.title_pdf_page,
            title_printed_page: printed(self.title_printed_page),
            start_printed_page: printed(self.start_printed_page),
            end_printed_page: printed(self.end_printed_page),
            page_range: self.page_range.clone(),
            // `_page_range_str` always returns wording — a pair, or the unknown string — never
            // `None`, so this is never a null in the published block.
            page_range_printed: json!(self.page_range_printed),
            summary_scope: Some(POLISHED_SCOPE.to_string()),
            raw_text_available: Some(true),
        }
    }
}

/// What a Pass 2 run produced: the document, how many chapters it covers, and whether the run
/// reached the model at all.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub document: Value,
    pub chapters: usize,
    pub reused: bool,
}

/// What went wrong, in the shape a caller branches on.
#[derive(Debug, Error)]
pub enum Error {
    /// `RuntimeError`: the entry has no polished chapters, so Pass 1 has not run. Reported, not
    /// an empty run — an empty Pass 2 would publish a summary of nothing.
    #[error("no polished chapters found in {directory}; run Pass 1 first")]
    NoPolishedChapters { directory: PathBuf },
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Llm(#[from] llm::LlmError),
}

/// The pure half: every polished chapter of one entry, as a summary input. Errors only come off
/// the filesystem — a directory that cannot be read is a failure, and an entry with no
/// `polished_chapters/` is an empty list rather than one.
pub fn inputs(archive_path: &Path) -> std::io::Result<Vec<Input>> {
    let directory = archive_path.join("polished_chapters");
    markdown_files(&directory)?
        .into_iter()
        .map(|path| read_input(&path))
        .collect()
}

/// `sorted(chapters_dir.glob("*.md"))`, with the extension matched as the glob does: exactly
/// `.md`, case as written, and a directory of that name is not a chapter.
fn markdown_files(directory: &Path) -> std::io::Result<Vec<PathBuf>> {
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(directory)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().and_then(|extension| extension.to_str()) == Some("md"))
        .collect();
    files.sort();
    Ok(files)
}

/// One chapter file, read and taken apart.
fn read_input(path: &Path) -> std::io::Result<Input> {
    let markdown = std::fs::read_to_string(path)?;
    // The two fallbacks are **different** names in the script: `_title` falls back to `f.stem`
    // (no extension) and `chunk_file` to `f.name` (with it).
    let stem = path.file_stem().map_or(String::new(), |stem| stem.to_string_lossy().into_owned());
    let file_name = path.file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
    let (start_pdf, end_pdf) = range(PDF_RANGE_RE, &markdown);
    let (start_printed, end_printed) = range(PRINTED_RANGE_RE, &markdown);
    // `int(...) if (m_tp and m_tp.group(1).isdigit()) else start_pdf`: the wording `unknown` is
    // not a page, so the title's page falls back to the chapter's start.
    let title_pdf = group(TITLE_PAGE_RE, &markdown)
        .filter(|group| !group.is_empty() && group.chars().all(|character| character.is_ascii_digit()))
        .and_then(|group| group.parse::<i64>().ok())
        .or(start_pdf);

    // `chunk=…`, and the file name when the label is absent — the same value the script puts in
    // both `name` and `chunk_file`, so the checkpoint key and the reported file agree.
    let chunk_file = group(CHUNK_RE, &markdown).unwrap_or(file_name);

    Ok(Input {
        name: chunk_file.clone(),
        title: title(&markdown, &stem),
        content: body(&markdown),
        start_pdf_page: start_pdf,
        end_pdf_page: end_pdf,
        title_pdf_page: title_pdf,
        title_printed_page: start_printed,
        start_printed_page: start_printed,
        end_printed_page: end_printed,
        page_range: page_range(start_pdf, end_pdf, NOT_AVAILABLE),
        page_range_printed: page_range(start_printed, end_printed, NOT_INFERRED),
        chunk_file,
    })
}

/// `_title`: the first `# ` heading, or the fallback the caller passes.
fn title(markdown: &str, fallback: &str) -> String {
    markdown
        .lines()
        .find_map(|line| line.strip_prefix("# ").map(str::trim))
        .unwrap_or(fallback)
        .to_string()
}

/// The body sent for summarisation: every line that is not a provenance comment, stripped. The
/// provenance line itself stays in the text — the comment that carries the page range is what
/// goes, and the `PDF physical pp.` wording the regexes read survives.
///
/// The script filters over `md.splitlines()`, which also breaks on `\v`, `\f` and the Unicode line
/// separators; this breaks on `\n`. A chapter whose body carries one of those is the one place the
/// two would join differently, and no artefact the pipeline writes contains one.
fn body(markdown: &str) -> String {
    markdown
        .lines()
        .filter(|line| !line.starts_with("<!-- SOURCE PAGE RANGE"))
        .collect::<Vec<&str>>()
        .join("\n")
        .trim()
        .to_string()
}

/// `_range` and `_printed_or_none` — the same function written twice in the Python source, and
/// the same function here: the pair, with the second end defaulting to the first.
fn range(pattern: &str, markdown: &str) -> (Option<i64>, Option<i64>) {
    match pair(pattern, markdown) {
        Some((start, end)) => (Some(start), Some(end)),
        None => (None, None),
    }
}

/// The pair the regex found, with the second end closed at the first when it was absent.
fn pair(pattern: &str, markdown: &str) -> Option<(i64, i64)> {
    let (start, end) = first_pair(pattern, markdown)?;
    let start = start.parse::<i64>().ok()?;
    Some((start, end.and_then(|end| end.parse::<i64>().ok()).unwrap_or(start)))
}

/// `_page_range_str`: `"start-end"`, the start alone, or the unknown wording.
fn page_range(start: Option<i64>, end: Option<i64>, unknown: &str) -> String {
    match start {
        None => unknown.to_string(),
        Some(start) => match end {
            Some(end) => format!("{start}-{end}"),
            None => start.to_string(),
        },
    }
}

/// `pattern.search(markdown)`'s first capture, and the optional second one beside it.
///
/// The pattern is compiled per read: a chapter carries four of them and there are few chapters,
/// so a cache would be a global for nothing.
fn first_pair(pattern: &str, markdown: &str) -> Option<(String, Option<String>)> {
    let found = regex::Regex::new(pattern).ok()?.captures(markdown)?;
    Some((found.get(1)?.as_str().to_string(), found.get(2).map(|group| group.as_str().to_string())))
}

/// The first capture alone — `TITLE_PAGE_RE` and `CHUNK_RE` have no second group to carry.
fn group(pattern: &str, markdown: &str) -> Option<String> {
    first_pair(pattern, markdown).map(|(first, _)| first)
}

/// `_inputs_fingerprint`, byte for byte: `name\0content\0page_range\0` per input **sorted by
/// name**, then `model\0prompt_version`. The sort is Python's `sorted(key=…name…)`, and it is
/// stable — two chapters named alike keep file order, as they do there.
pub fn fingerprint(inputs: &[Input], model: &str, prompt_version: &str) -> String {
    let mut ordered: Vec<&Input> = inputs.iter().collect();
    ordered.sort_by(|left, right| left.name.cmp(&right.name));

    let mut digest = sha2::Sha256::new();
    for input in ordered {
        digest.update(input.name.as_bytes());
        digest.update(b"\0");
        digest.update(input.content.as_bytes());
        digest.update(b"\0");
        digest.update(input.page_range.as_bytes());
        digest.update(b"\0");
    }
    digest.update(model.as_bytes());
    digest.update(b"\0");
    digest.update(prompt_version.as_bytes());
    hex::encode(digest.finalize())
}

/// Pass 2 on one entry: the polished chapters, then one summary each and the document-wide
/// synthesis, then `_Summary.md` beside `summaries/summary.md`.
///
/// With `reuse`, a saved run whose fingerprint still matches is returned **without a single
/// request** — the gate is `_inputs_fingerprint`, and the three artefacts it reads are
/// `_Summary.md`, `summaries/summary.json` and `summaries/.polished_summary_fingerprint`.
///
/// `on_chapter` is called once per section with `(done, total, detail)`, the way
/// `generate_document_summary` calls its progress callback.
pub fn run(
    archive_path: &Path,
    config: &llm::Config,
    reuse: bool,
    on_chapter: &dyn Fn(usize, usize, &str),
) -> Result<Outcome, Error> {
    let inputs = inputs(archive_path)?;
    if inputs.is_empty() {
        return Err(Error::NoPolishedChapters { directory: archive_path.join("polished_chapters") });
    }

    let summaries = archive_path.join("summaries");
    std::fs::create_dir_all(&summaries)?;
    // `prompt_version` is `getattr(summarizer, "prompt_version", "grounded-summary-v2")` — the
    // summariser carries no such attribute, so the fallback is what the digest is made of, and
    // that wording is `prompt::PROMPT_VERSION`.
    let fingerprint = fingerprint(&inputs, &config.model, prompt::PROMPT_VERSION);

    if reuse {
        if let Some(document) = cached(archive_path, &summaries, &fingerprint) {
            return Ok(outcome(&document, true));
        }
    }

    let map = load_map(archive_path);
    let sections: Vec<run::Section<'_>> = inputs.iter().map(Input::to_section).collect();
    let generated = run::generate(config, &sections, &map, Some(&summaries.join(".summary-checkpoints")), None, on_chapter)?;

    // `save_summaries(data, summaries_dir, archive_dir=archive_path)`: the entry's `summaries/`
    // is the one target, and the directory it publishes into is the same directory it was handed.
    let (json_content, markdown) = save::payloads(&generated.document, &generated.markdown)?;
    save::publish_pair(&summaries, &json_content, &markdown)?;

    // `_Summary.md` is the user-named aggregated artefact beside `summary.md`; both are kept.
    let summary_markdown = summaries.join("summary.md");
    if summary_markdown.is_file() {
        std::fs::copy(&summary_markdown, archive_path.join("_Summary.md"))?;
    }
    std::fs::write(summaries.join(".polished_summary_fingerprint"), fingerprint)?;
    Ok(outcome(&generated.document, false))
}

/// The saved run, when the gate admits it: every artefact present, the recorded fingerprint
/// matching after the strip, and a `summary.json` that parses. Any one of those failing is not a
/// cache miss the caller hears about — the Python `except` falls through to a fresh run.
fn cached(archive_path: &Path, summaries: &Path, fingerprint: &str) -> Option<Value> {
    let aggregate = archive_path.join("_Summary.md");
    let saved = summaries.join("summary.json");
    let recorded_path = summaries.join(".polished_summary_fingerprint");
    if !aggregate.is_file() || !saved.is_file() || !recorded_path.is_file() {
        return None;
    }
    let recorded = std::fs::read_to_string(&recorded_path).ok()?;
    if recorded.trim() != fingerprint {
        return None;
    }
    let saved = std::fs::read_to_string(&saved).ok()?;
    serde_json::from_str(&saved).ok()
}

/// `_load_map`: YAML, and **any** failure degrades to `{}` — including an empty document, which
/// `yaml.safe_load(...) or {}` treats as falsy. No error escapes.
fn load_map(archive_path: &Path) -> Value {
    let raw = std::fs::read_to_string(archive_path.join("map.yaml")).ok();
    let parsed = raw
        .as_deref()
        .and_then(|text| serde_yaml::from_str::<serde_yaml::Value>(text).ok())
        .filter(|document| !document.is_null());
    parsed
        .and_then(|document| serde_json::to_value(&document).ok())
        .unwrap_or_else(|| json!({}))
}

/// The chapter count the caller reports: `total_chapters`, absent as zero.
fn outcome(document: &Value, reused: bool) -> Outcome {
    Outcome {
        document: document.clone(),
        chapters: document.get("total_chapters").and_then(Value::as_u64).unwrap_or_default() as usize,
        reused,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, content: &str, page_range: &str) -> Input {
        Input {
            name: name.to_string(),
            title: name.to_string(),
            content: content.to_string(),
            start_pdf_page: None,
            end_pdf_page: None,
            title_pdf_page: None,
            title_printed_page: None,
            start_printed_page: None,
            end_printed_page: None,
            page_range: page_range.to_string(),
            page_range_printed: NOT_INFERRED.to_string(),
            chunk_file: name.to_string(),
        }
    }

    /// The digest is byte-for-byte the Python one. The recorded value is what
    /// `_inputs_fingerprint` prints for these two rows, in the order they were given — which is
    /// the point: the digest sorts them, so the order the files arrived in does not reach it.
    #[test]
    fn the_fingerprint_digest_matches_the_python_one() {
        let inputs = vec![
            input("chunk_002.md", "the mill", "14-18"),
            input("chunk_001.md", "the charter", "3-12"),
        ];
        assert_eq!(
            fingerprint(&inputs, "granite", prompt::PROMPT_VERSION),
            "5f9327728717fedf725620a8e643c8b76a755c30e1a45f767f4595f183b1cfa4"
        );
        // The model and the prompt version are in the digest, so either one re-opens the run.
        assert_ne!(fingerprint(&inputs, "other", "grounded-summary-v2"), fingerprint(&inputs, "granite", prompt::PROMPT_VERSION));
        assert_ne!(fingerprint(&inputs, "granite", "v3"), fingerprint(&inputs, "granite", prompt::PROMPT_VERSION));
    }

    /// Sorting is by name, not by file order: the same two chapters in the other order give the
    /// same digest, and the order does not reach the run's own section order.
    #[test]
    fn the_fingerprint_ignores_the_order_the_chapters_arrived_in() {
        let first = vec![input("a.md", "one", "1"), input("b.md", "two", "2")];
        let second = vec![input("b.md", "two", "2"), input("a.md", "one", "1")];
        assert_eq!(fingerprint(&first, "granite", prompt::PROMPT_VERSION), fingerprint(&second, "granite", prompt::PROMPT_VERSION));
    }

    #[test]
    fn the_unknown_wordings_are_the_two_the_python_uses() {
        assert_eq!(page_range(None, None, NOT_AVAILABLE), NOT_AVAILABLE);
        assert_eq!(page_range(None, None, NOT_INFERRED), NOT_INFERRED);
        // A single end is a start alone, never `"5-None"`.
        assert_eq!(page_range(Some(5), None, NOT_AVAILABLE), "5");
        assert_eq!(page_range(Some(5), Some(9), NOT_AVAILABLE), "5-9");
    }

    /// A pair is read with the second end defaulting to the first — `_range` and
    /// `_printed_or_none` both do it, and both are the same code.
    #[test]
    fn a_single_end_range_closes_itself_at_its_start() {
        assert_eq!(range(PDF_RANGE_RE, "PDF physical pp. 14, printed pp. 11"), (Some(14), Some(14)));
        assert_eq!(range(PRINTED_RANGE_RE, "printed pp. 11-14"), (Some(11), Some(14)));
        assert_eq!(range(PDF_RANGE_RE, "no page named here"), (None, None));
    }

    /// `title_page=unknown` is not a page, so the title falls back to the chapter's start.
    #[test]
    fn an_unknown_title_page_falls_back_to_the_chapter_start() {
        let markdown = "# The Mill\n\nPDF physical pp. 14, title_page=unknown\nchunk=the_mill.md\n";
        let entry = read_into(markdown, "the_mill.md");
        assert_eq!(entry.title_pdf_page, Some(14));
        assert_eq!(entry.name, "the_mill.md");
        assert_eq!(entry.title, "The Mill");

        let numbered = read_into("# The Ferry\n\ntitle_page=22\n", "ferry.md");
        assert_eq!(numbered.title_pdf_page, Some(22), "a numeric wording is the title's page");

        let absent = read_into("PDF physical pp. 30\n", "notes.md");
        assert_eq!(absent.title_pdf_page, Some(30), "no wording at all falls back to the start");
        // `f.stem`, not the file name: `Path("notes.md").stem` is `notes`.
        assert_eq!(absent.title, "notes", "no `# ` heading, so the file stem is the title");
    }

    /// A printed page reaches the published block as a **number**, the way `_printed_or_none`'s
    /// `int(...)` does. A string here would be a difference the port invented rather than
    /// reproduced — `summary.json` would carry `"11"` where the script writes `11` — and the
    /// ingest path's printed pages stay strings, because those are labels from the map's table.
    #[test]
    fn a_printed_page_is_published_as_a_number_and_not_a_string() {
        let markdown = "# The Charter\n\nPDF physical pp. 3-12, printed pp. 11-13\nchunk=the_charter.md\n";
        let entry = read_into(markdown, "the_charter.md");
        assert_eq!(entry.start_printed_page, Some(11));
        assert_eq!(entry.end_printed_page, Some(13));
        let section = entry.to_section();
        assert_eq!(section.start_printed_page, Some(json!(11)), "a number, not \"11\"");
        assert_eq!(section.title_printed_page, Some(json!(11)), "the title's printed page is the chapter's start");
        assert_eq!(section.page_range_printed, json!("11-13"), "the wording is still wording");
    }

    /// Only the provenance comment lines leave the body, and the result is stripped.
    #[test]
    fn the_body_drops_only_the_source_range_lines() {
        let markdown = "\n# The River\n<!-- SOURCE PAGE RANGE: pdf 3-12 -->\n\nThe charter opens.\n";
        assert_eq!(body(markdown), "# The River\n\nThe charter opens.");
        // The wording the regexes read is not a comment, and it stays.
        assert_eq!(body("PDF physical pp. 3-12\n<!-- SOURCE PAGE RANGE -->\n"), "PDF physical pp. 3-12");
    }

    /// A saved run is returned with no request at all, which is the point of the gate. The config
    /// points nowhere reachable, so a call would fail — the assertion is that none was made.
    #[test]
    fn a_matching_fingerprint_reuses_the_saved_document() {
        let entry = std::env::temp_dir().join("cruncher-polished-reuse");
        let _ = std::fs::remove_dir_all(&entry);
        std::fs::create_dir_all(entry.join("polished_chapters")).expect("the chapters directory");
        std::fs::write(entry.join("polished_chapters/chunk_001.md"), "# The Mill\n\nPDF physical pp. 14\n").expect("the chapter");
        std::fs::create_dir_all(entry.join("summaries")).expect("the summaries directory");
        std::fs::write(entry.join("_Summary.md"), "# Summary: the mill\n").expect("the aggregate");
        std::fs::write(entry.join("summaries/summary.json"), "{\"total_chapters\": 2}").expect("the saved document");
        let inputs = inputs(&entry).expect("the input");
        std::fs::write(entry.join("summaries/.polished_summary_fingerprint"), fingerprint(&inputs, "granite", prompt::PROMPT_VERSION))
            .expect("the fingerprint");

        let config = llm::Config {
            base_url: "http://127.0.0.1:1/v1".into(),
            api_key: "local".into(),
            model: "granite".into(),
            timeout: std::time::Duration::from_secs(1),
            // `00374`'s switch, added after this fixture was written; `false` because the test is about a saved run
            // being reused and not about a reasoning model.
            thinking: false,
        };
        let outcome = run(&entry, &config, true, &|_, _, _| {}).expect("the saved run is reused");
        assert!(outcome.reused);
        assert_eq!(outcome.chapters, 2);
        assert_eq!(outcome.document["total_chapters"], json!(2));

        // A drifted fingerprint is not a cache hit: the run goes to the model, and with an
        // unreachable endpoint the section is *recorded* (task 037) rather than fatal — the run
        // comes back unused, with the failure named in it.
        std::fs::write(entry.join("summaries/.polished_summary_fingerprint"), "drifted").expect("the fingerprint");
        assert!(cached(&entry, &entry.join("summaries"), "granite").is_none());
        let rerun = run(&entry, &config, true, &|_, _, _| {}).expect("a stale cache re-runs, not a failure");
        assert!(!rerun.reused);
        assert_eq!(
            rerun.document["failed_sections"].as_array().map(Vec::len),
            Some(1),
            "the unreachable endpoint leaves a recorded failure"
        );

        // An entry with no polished chapters is a reported failure, not an empty run.

        let bare = std::env::temp_dir().join("cruncher-polished-empty");
        let _ = std::fs::remove_dir_all(&bare);
        std::fs::create_dir_all(&bare).expect("the entry");
        assert!(matches!(run(&bare, &config, true, &|_, _, _| {}), Err(Error::NoPolishedChapters { .. })));
        let _ = std::fs::remove_dir_all(&entry);
        let _ = std::fs::remove_dir_all(&bare);
    }

    /// `_load_map` never fails: a missing file, an empty one and a broken one all give `{}`.
    #[test]
    fn a_map_that_cannot_be_read_degrades_instead_of_failing() {
        let entry = std::env::temp_dir().join("cruncher-polished-map");
        let _ = std::fs::remove_dir_all(&entry);
        std::fs::create_dir_all(&entry).expect("the entry");
        assert_eq!(load_map(&entry), json!({}), "no map.yaml at all");
        std::fs::write(entry.join("map.yaml"), "").expect("an empty map");
        assert_eq!(load_map(&entry), json!({}), "an empty document is falsy");
        std::fs::write(entry.join("map.yaml"), "document: river\ntotal_pages: 9\nentries: []\n").expect("a map");
        assert_eq!(load_map(&entry)["document"], json!("river"));
        std::fs::write(entry.join("map.yaml"), "\tbroken: [").expect("a broken map");
        assert_eq!(load_map(&entry), json!({}), "a parse failure costs the metadata, not the run");
        let _ = std::fs::remove_dir_all(&entry);
    }

    /// Read one chapter's worth of markdown as if it were a file.
    ///
    /// **One directory per call.** The tests run in parallel, and a fixed path lets one test's
    /// cleanup delete another's chapter between the write and the read — two tests failed that way
    /// the moment a third used the helper (task 00244).
    fn read_into(markdown: &str, name: &str) -> Input {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
        let directory = std::env::temp_dir().join(format!(
            "cruncher-polished-read-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("polished_chapters")).expect("the chapters directory");
        std::fs::write(directory.join("polished_chapters").join(name), markdown).expect("the chapter");
        let mut read = inputs(&directory).expect("the chapter reads");
        let _ = std::fs::remove_dir_all(&directory);
        read.pop().expect("one chapter")
    }
}