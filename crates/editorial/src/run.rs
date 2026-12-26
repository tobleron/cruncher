//! The editorial run (task 00244, Phase 5b): Pass 1 over an entry's chunks.
//!
//! `EditorialPolisher` from `_python_scripts/processing/editorial.py` — one request per chapter, a
//! checkpoint per chapter, and the aggregate `_Polished.md` built from the per-chapter
//! documents. What is here is the loop and the disk work; the request texts, the provenance
//! block, the term restoration and the aggregation live in the modules beside it.
//!
//! The endpoint is `crates/llm`, so the retry rule is the measured one (task `0217`): a transient
//! status or a connection failure is sent again with a doubling wait, a timeout is not. One
//! divergence is carried rather than hidden — Python retries an **empty** answer (`ValueError`
//! inside its `except` clause), and `crates/llm` classifies an empty answer as malformed, which
//! is not retried. The summarising run made the same choice, so both passes fail the same way
//! rather than one of them quietly asking twice.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use thiserror::Error;

use crate::body::{clean_polished_output, strip_generated_header};
use crate::document::{
    CheckpointMeta, PolishedChapter, assemble, chapter_document, content_hash, meta_matches, safe_name,
};
use crate::provenance::build_from;
use crate::prompt::{EDITOR_SYSTEM_PROMPT, PROMPT_VERSION, user_prompt};
use crate::terms::{english_words, load_glossary, restore_protected_terms};

/// `DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS`'s default, and the floor it is raised to.
pub const DEFAULT_MAX_SOURCE_CHARS: usize = 900_000;
pub const MIN_SOURCE_CHARS: usize = 1_000;

/// The temperature both Python helpers ask the editor at.
pub const TEMPERATURE: f64 = 0.1;

/// One chapter as the archive's `chunks_adoc/` directory yields it: the file's name, its title, and
/// its text.
///
/// `pages` is the physical range the chunk's own `*Source: … pages X-Y*` header names, which the
/// ingest path reads off the file before the pass (task `026`) so the provenance block carries
/// real pages. The standalone script reads no such field — its chapters carry none, and the block
/// reports them unknown.
#[derive(Debug, Clone)]
pub struct Chapter<'a> {
    pub name: String,
    pub title: String,
    pub content: &'a str,
    pub pages: Option<(u32, u32)>,
}

/// The identity a polished chapter carries: the name the checkpoint is keyed by, the title the
/// aggregate prints, and the checkpoint file's base name. `polish_chapters` computes it per
/// chapter — `key = name or title or f"section-{index}"`, then `title = title or key`.
#[derive(Debug, Clone, PartialEq)]
pub struct Identity {
    pub name: String,
    pub title: String,
    pub safe_name: String,
}

/// [`Identity`] for one chapter, `index` its zero-based position.
pub fn identity(chapter: &Chapter<'_>, index: usize) -> Identity {
    let name = if !chapter.name.is_empty() {
        chapter.name.clone()
    } else if !chapter.title.is_empty() {
        chapter.title.clone()
    } else {
        format!("section-{}", index + 1)
    };
    Identity {
        title: if chapter.title.is_empty() { name.clone() } else { chapter.title.clone() },
        safe_name: safe_name(&name),
        name,
    }
}

/// What the run can fail on. `EmptyChunk` is the script's `ValueError`: a chapter with no body
/// to copy-edit is reported by name rather than sent to the model.
#[derive(Debug, Error)]
pub enum Error {
    #[error("Cannot polish empty chunk: {0}")]
    EmptyChunk(String),
    #[error(transparent)]
    Llm(#[from] llm::LlmError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A checkpoint's metadata not serialising. `CheckpointMeta` is five strings, so this is
    /// unreachable in practice; it is a variant rather than an `unwrap` so nothing is hidden.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// A chapter's polished document, before `polish_chapters` attaches its identity to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Polished {
    pub body: String,
    /// The model's copy-edited text **before** the protected terms are put back — what a checkpoint
    /// caches (`00325`, measured 2026-12-24). The wrapper around it — the title, the provenance block
    /// and the audit comment — is derived from the chapter's own fields and is rebuilt on every path,
    /// so a cache never hands back a title or a page range an earlier derivation wrote.
    pub cleaned: String,
    pub provenance: String,
    /// The source terms whose exact spelling was put back, for the audit comment.
    pub restored: Vec<String>,
    /// The tokens the copy-edit replaced (`00285`, step 4) — a record, not a gate: the pass writes
    /// what it wrote and this says what it wrote differently.
    pub changes: Vec<crate::report::Change>,
}

/// One entry's pass, as `polish_document` returns it: the aggregated document, and what each
/// chapter's copy-edit changed (`00285`, step 4).
///
/// A struct and not a tuple because the two halves are read differently — the document is written
/// and the changes are reported — and because a third field would otherwise force every caller to
/// destructure a wider tuple.
#[derive(Debug, Clone, PartialEq)]
pub struct PolishedDocument {
    pub document: String,
    pub chapters: Vec<crate::document::PolishedChapter>,
}

/// The copy-editor over one entry's chapters.
#[derive(Debug, Clone)]
pub struct Polisher {
    pub config: llm::Config,
    pub max_source_chars: usize,
    /// Terms the user's own list protects regardless of the dictionary.
    pub preserve_terms_exact: Vec<String>,
    /// The system word list, read once: the script caches it with `lru_cache(maxsize=1)`.
    pub words: Vec<String>,
}

impl Polisher {
    /// The environment, with `editorial.py`'s defaults: `DATA_CRUNCHER_LLM_*` through
    /// [`llm::Config::from_environment`], `DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS` (900 000, floored
    /// at 1 000) and `DATA_CRUNCHER_PRESERVE_TERMS` naming a term list.
    pub fn from_environment() -> Self {
        let max_source_chars = std::env::var("DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(DEFAULT_MAX_SOURCE_CHARS)
            .max(MIN_SOURCE_CHARS);
        let glossary = std::env::var("DATA_CRUNCHER_PRESERVE_TERMS")
            .unwrap_or_default()
            .trim()
            .to_string();
        Self {
            config: llm::Config::from_environment(),
            max_source_chars,
            preserve_terms_exact: if glossary.is_empty() { Vec::new() } else { load_glossary(&glossary) },
            words: english_words(),
        }
    }

    /// A word list of the caller's own, so a test decides which dictionary applies.
    pub fn with_words(mut self, words: Vec<String>) -> Self {
        self.words = words;
        self
    }

    /// `polish_chunk`: the per-chapter document — `# title`, the provenance block, the audit
    /// comment when anything was restored, then the copy-edited body.
    pub fn polish_chunk(&self, chapter: &Chapter<'_>) -> Result<Polished, Error> {
        let title = chunk::chunk::normalize_title(if chapter.title.is_empty() { "Untitled section" } else { &chapter.title });
        // The check is on the chapter's own text, before the generated header comes off it:
        // `raw = chunk.get("content") …` then `if not raw.strip()`.
        if chapter.content.trim().is_empty() {
            return Err(Error::EmptyChunk(title));
        }
        let provenance = build_from(&chapter_fields(chapter));
        let body = strip_generated_header(chapter.content);

        // `_split_preserving_text` returns nothing for an empty body, and the join of nothing is
        // the empty body — so a chapter that is only a generated header is copy-edited as no
        // request at all, which is what the script does with it too.
        let parts = summarize::split::split_preserving_text(&body, self.max_source_chars);
        let total = parts.len();
        let mut polished: Vec<String> = Vec::with_capacity(total);
        for (index, part) in parts.iter().enumerate() {
            let reply = llm::complete(
                &self.config,
                &[
                    llm::Message::system(EDITOR_SYSTEM_PROMPT),
                    llm::Message::user(user_prompt(part, &title, index + 1, total)),
                ],
                TEMPERATURE,
                None,
            )?;
            polished.push(reply.content);
        }
        // Lossless multipart: concatenate. A synthesis would invite the model to drop a half.
        let joined = polished.join("\n\n");

        // `modelled` is the model's own text and nothing else; the restoration below is derived from
        // it and from the source, so a checkpoint stores it and the wrapper is rebuilt (`00325`).
        let modelled = clean_polished_output(&joined, &title);
        let (cleaned, restored) = restore_protected_terms(&body, &modelled, &self.preserve_terms_exact, &self.words);
        // `00285`, step 4 — the two bodies are comparable here and nowhere else: `body` is the
        // source with the pipeline's own header stripped and `cleaned` is the model's answer with
        // the fences and the heading it added taken off. Anything measured further out would be
        // comparing a document against a chunk file.
        let changes = crate::report::changes(&body, &cleaned);
        Ok(Polished {
            body: chapter_document(&title, &provenance, &restored, &cleaned),
            cleaned: modelled,
            provenance,
            restored,
            changes,
        })
    }

    /// `polish_chapters`: every chapter in order, reusing a checkpoint when one matches.
    ///
    /// `on_chapter` is called once per chapter with `(done, total, detail)`, the shape the
    /// progress mirror takes.
    pub fn polish_chapters(
        &self,
        chapters: &[Chapter<'_>],
        checkpoint_dir: Option<&Path>,
        on_chapter: &dyn Fn(usize, usize, &str),
    ) -> Result<Vec<PolishedChapter>, Error> {
        let total = chapters.len().max(1);
        let mut results: Vec<PolishedChapter> = Vec::with_capacity(chapters.len());

        for (index, chapter) in chapters.iter().enumerate() {
            let identity = identity(chapter, index);
            let hash = content_hash(chapter.content);

            // `(document, changes)` — a chapter restored from a checkpoint has no comparison, so
            // the changes half is empty there (`PolishedChapter::changes`, `00285`, step 4).
            let (document, changes) =
                match checkpoint_dir.and_then(|directory| load_checkpoint(&self.config, directory, &identity.safe_name, &hash)) {
                    Some(cached) => {
                        on_chapter(index + 1, total, &format!("Restored chapter {} of {total}: {}", index + 1, identity.name));
                        // **The wrapper is rebuilt, not read back** (`00325`). The title, the provenance
                        // block and the audit comment come off the chapter's own fields and not off the
                        // model, so a checkpoint written under an earlier derivation handed back the
                        // earlier title and the earlier page numbers on a re-run that made **no request**
                        // — measured 2026-12-24 over a real entry: **8** chapters, every one carrying the
                        // file's index in its heading and **0** carrying the page the map names. The cache
                        // holds the model's text; the wrapper is computed from what the chapter carries now.
                        let title = chunk::chunk::normalize_title(if chapter.title.is_empty() { "Untitled section" } else { &chapter.title });
                        let source = strip_generated_header(chapter.content);
                        let (cleaned, restored) = restore_protected_terms(&source, &cached, &self.preserve_terms_exact, &self.words);
                        (chapter_document(&title, &build_from(&chapter_fields(chapter)), &restored, &cleaned), Vec::new())
                    }
                    None => {
                        let polished = self.polish_chunk(chapter)?;
                        on_chapter(index + 1, total, &format!("Polished chapter {} of {total}: {}", index + 1, identity.name));
                        if let Some(directory) = checkpoint_dir {
                            write_checkpoint(&self.config, directory, &identity.safe_name, &hash, &polished)?;
                        }
                        let changes = polished.changes;
                        (polished.body, changes)
                    }
                };

            results.push(PolishedChapter {
                name: identity.name,
                title: identity.title,
                polished: document,
                provenance: build_from(&chapter_fields(chapter)),
                safe_name: identity.safe_name,
                changes,
            });
        }
        Ok(results)
    }

    /// `polish_document`: every chapter in order, optionally written chapter by chapter, and
    /// aggregated into one document.
    ///
    /// [`PolishedDocument`] carries the per-chapter change report beside it (`00285`, step 4) —
    /// the document is written and the changes are reported, so returning them together is one
    /// call site rather than two reads of the same run.
    pub fn polish_document(
        &self,
        chapters: &[Chapter<'_>],
        doc_title: &str,
        checkpoint_dir: Option<&Path>,
        chapters_out: Option<&Path>,
        on_chapter: &dyn Fn(usize, usize, &str),
    ) -> Result<PolishedDocument, Error> {
        let polished = self.polish_chapters(chapters, checkpoint_dir, on_chapter)?;
        if let Some(directory) = chapters_out {
            std::fs::create_dir_all(directory)?;
            for chapter in &polished {
                write_atomically(
                    &directory.join(format!("{}.md.tmp", chapter.safe_name)),
                    &directory.join(format!("{}.md", chapter.safe_name)),
                    &chapter.polished,
                )?;
            }
        }
        Ok(PolishedDocument { document: assemble(doc_title, &polished), chapters: polished })
    }
}

/// The chapter fields `build_provenance` reads. A chapter with no page range gives the block the
/// chunk label and an unknown title page, which is what the script's
/// `chunks = [{"name": …, "title": …, "content": …}]` produces on its own path.
fn chapter_fields(chapter: &Chapter<'_>) -> Map<String, Value> {
    let mut fields = Map::new();
    fields.insert("name".to_string(), Value::String(chapter.name.clone()));
    if let Some((start, end)) = chapter.pages {
        // The script sets `start_page`/`start_pdf_page` and `end_page`/`end_pdf_page` together;
        // the block reads the `_pdf` pair, so one write covers both lookups.
        fields.insert("start_pdf_page".to_string(), Value::from(start));
        fields.insert("end_pdf_page".to_string(), Value::from(end));
    }
    fields
}

/// `<safe>.md` and `<safe>.meta.json`, the pair a checkpoint is written as.
fn checkpoint_paths(directory: &Path, safe: &str) -> (PathBuf, PathBuf) {
    (
        directory.join(format!("{safe}.md")),
        directory.join(format!("{safe}.meta.json")),
    )
}

/// A cached chapter, when there is one and its metadata still matches (task `006`). An absent
/// file, a blank body and an unreadable or mismatching `.meta.json` all mean "polish it again",
/// which is what the script's `meta = {}` fallback does.
///
/// **What comes back is the model's text and not the chapter's document** (`00325`, measured
/// 2026-12-24): the title, the provenance block and the audit comment are derived from the chapter's
/// own fields, so they are rebuilt by the caller and a checkpoint never carries a derivation. The
/// reuse check (`meta_matches`) compares prompt version, model, endpoint and content hash.
fn load_checkpoint(config: &llm::Config, directory: &Path, safe: &str, hash: &str) -> Option<String> {
    let (chapter, metadata) = checkpoint_paths(directory, safe);
    let cached = std::fs::read_to_string(&chapter).ok()?;
    if cached.trim().is_empty() {
        return None;
    }
    let meta: CheckpointMeta = serde_json::from_str(&std::fs::read_to_string(&metadata).ok()?).ok()?;
    meta_matches(&meta, PROMPT_VERSION, &config.model, &config.base_url, hash).then_some(cached)
}

/// Write the pair, each through a `.tmp` sibling and a rename, so a reader never sees a half
/// checkpoint. The metadata is written with `serde_json`'s compact separators rather than
/// Python's `", "`/`": "` — nothing reads it back as text; the reuse check parses it.
fn write_checkpoint(config: &llm::Config, directory: &Path, safe: &str, hash: &str, polished: &Polished) -> Result<(), Error> {
    let (chapter, metadata) = checkpoint_paths(directory, safe);
    std::fs::create_dir_all(directory)?;
    // **The model's text and not the assembled document** (`00325`): the wrapper is rebuilt on every
    // path, so caching it would cache a derivation as well as an answer.
    write_atomically(&chapter.with_extension("md.tmp"), &chapter, &polished.cleaned)?;
    let meta = CheckpointMeta {
        prompt_version: PROMPT_VERSION.to_string(),
        model: config.model.clone(),
        base_url: config.base_url.clone(),
        content_hash: hash.to_string(),
        provenance: polished.provenance.clone(),
    };
    write_atomically(&metadata.with_extension("json.tmp"), &metadata, &serde_json::to_string(&meta)?)?;
    Ok(())
}

/// `tmp.write_text(...)` then `tmp.replace(target)`.
fn write_atomically(temporary: &Path, target: &Path, contents: &str) -> Result<(), Error> {
    std::fs::write(temporary, contents)?;
    std::fs::rename(temporary, target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chapter for the tests below. Named `sample` rather than `chunk`, which is a crate.
    fn sample<'a>(name: &'a str, title: &'a str, content: &'a str) -> Chapter<'a> {
        Chapter { name: name.to_string(), title: title.to_string(), content, pages: None }
    }

    /// A polisher that reaches no endpoint: the endpoint is exercised by `crates/llm`'s own tests
    /// and by the CLI's parity job, and these tests are about the disk work around it.
    fn polisher() -> Polisher {
        Polisher {
            config: llm::Config {
                base_url: "http://localhost:8080/v1".to_string(),
                api_key: "local".to_string(),
                model: "granite".to_string(),
                timeout: std::time::Duration::from_secs(300),
                // `00374`'s switch, added after this fixture was written; `false` because these tests are about the
                // disk work and not about a reasoning model.
                thinking: false,
            },
            max_source_chars: DEFAULT_MAX_SOURCE_CHARS,
            preserve_terms_exact: Vec::new(),
            // An empty word list protects nothing, so the assertions below are about the code
            // paths that do not depend on the machine's dictionary.
            words: Vec::new(),
        }
    }

    #[test]
    fn a_chapter_with_no_body_is_reported_by_title() {
        let error = polisher().polish_chunk(&sample("chunk_001_River.md", "The River", "  \n\n")).expect_err("no body");
        assert!(matches!(&error, Error::EmptyChunk(title) if title == "The River"), "{error}");
        // A missing title is reported under the placeholder the script substitutes.
        let unnamed = polisher().polish_chunk(&sample("chunk_002.md", "", "\n  \n")).expect_err("no body");
        assert!(matches!(&unnamed, Error::EmptyChunk(title) if title == "Untitled section"), "{unnamed}");
        // A chapter that is only a generated header is *not* empty — `raw.strip()` sees the header —
        // so it is not reported, and the empty body it leaves behind makes no request.
        assert!(polisher().polish_chunk(&sample("chunk_009.md", "Front", "# Front matter\n")).is_ok());
    }

    #[test]
    fn the_provenance_block_names_the_chunk_and_an_unknown_title_page() {
        // The block is built from the chapter fields alone, before any request, so it is compared
        // without an endpoint: the chunk label keeps its extension, and no page is invented.
        let block = build_from(&chapter_fields(&sample("chunk_003_River Chapter.md", "River", "the body")));
        assert!(block.contains("PDF physical pp. not inferred/unknown;"), "{block}");
        assert!(block.contains("chunk=chunk_003_River_Chapter.md;"), "{block}");
        assert!(block.contains("title_page=unknown"), "{block}");
    }

    #[test]
    fn a_generated_header_only_chapter_makes_no_request() {
        // `_split_preserving_text("")` returns nothing, and joining nothing is nothing.
        let polished = polisher().polish_chunk(&sample("chunk_004.md", "Front", "# Front matter\n\n*Source: book.pdf*")).expect("no body");
        let expected = "# Front\n\n<!-- SOURCE PAGE RANGE (original): PDF physical pp. not inferred/unknown; printed pp. not inferred/unknown; chunk=chunk_004.md; title_page=unknown -->\n**Source page range (original document):** PDF physical pages not inferred/unknown; printed pages not inferred/unknown; chunk=chunk_004.md; title_page=unknown.\n\n\n";
        assert_eq!(polished.body, expected, "{expected}");
    }

    #[test]
    fn a_page_range_read_off_the_chunk_reaches_the_provenance_block() {
        // Task `026`: the ingest path reads `*Source: …, pages X-Y*` before the pass, so the block
        // carries real pages instead of the unknown form.
        let without = sample("chunk_007.md", "Seven", "the body");
        let with_pages = Chapter { pages: Some((12, 30)), ..without };
        let block = build_from(&chapter_fields(&with_pages));
        assert!(block.contains("PDF physical pp. 12-30;"), "{block}");
        assert!(block.contains("title_page=12"), "{block}");
        // And a chapter with none still reports the unknown form rather than inventing one.
        assert!(build_from(&chapter_fields(&sample("chunk_008.md", "Eight", "the body"))).contains("pp. not inferred/unknown;"));
    }

    #[test]
    fn a_matching_checkpoint_is_reused_without_a_request() {
        let directory = std::env::temp_dir().join("cruncher-editorial-checkpoints");
        let _ = std::fs::remove_dir_all(&directory);
        let polisher = polisher();
        let chapter = sample("chunk_005_River.md", "River", "the body");
        let cached = "the cached body";
        let expected = build_from(&chapter_fields(&chapter));

        // A checkpoint written by an earlier run, which the reuse gate accepts. **The cache holds the
        // model's text** (`00325`), so what is written is the body and not an assembled document.
        write_checkpoint(&polisher.config, &directory, "chunk_005_River", &content_hash("the body"), &Polished {
            body: String::new(),
            cleaned: cached.to_string(),
            provenance: expected.clone(),
            restored: Vec::new(),
            // A checkpoint stores the body and its metadata and not the comparison, so what it
            // writes carries no report; the run must still report one for the chapter it reuses.
            changes: Vec::new(),
        })
        .expect("the checkpoint is written");

        let chapters = [chapter];
        let results = polisher
            .polish_chapters(&chapters, Some(&directory), &|done, total, detail| {
                assert_eq!((done, total), (1, 1));
                assert!(detail.starts_with("Restored chapter 1 of 1:"), "{detail}");
            })
            .expect("the run completes");
        assert!(results[0].polished.starts_with("# River\n\n"), "{}", results[0].polished);
        assert!(results[0].polished.contains(&expected), "the provenance is rebuilt, not cached");
        assert!(results[0].polished.contains(cached), "the model's text is the cache's");
        assert_eq!(results[0].provenance, expected, "the provenance is rebuilt, not cached");
        assert!(results[0].changes.is_empty(), "a reused chapter was not re-polished, so nothing changed");

        // The gate is the hash: a checkpoint written for one content is not offered to another, so
        // changed content is polished again rather than served from the cache.
        assert!(load_checkpoint(&polisher.config, &directory, "chunk_005_River", &content_hash("a different body")).is_none());
        assert!(load_checkpoint(&polisher.config, &directory, "chunk_005_River", &content_hash("the body")).is_some());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_restored_chapter_carries_the_page_range_the_map_names_now() {
        // Task `00325`, measured 2026-12-24: the checkpoint's block was written before the range came
        // off `map.yaml`, so a re-run over an unchanged entry made **no request** and re-emitted the
        // old unknowns on every chapter. The cache keeps the model's text and the block is recomputed.
        let directory = std::env::temp_dir().join("cruncher-editorial-stale-block");
        let _ = std::fs::remove_dir_all(&directory);
        let polisher = polisher();
        let chapter = Chapter { pages: Some((11, 24)), ..sample("chunk_009_River.md", "River", "the body") };
        let stale = build_from(&chapter_fields(&Chapter { pages: None, ..sample("chunk_009_River.md", "River", "the body") }));
        let expected = build_from(&chapter_fields(&chapter));
        assert!(stale.contains("pp. not inferred/unknown;") && expected.contains("pp. 11-24;"), "the two blocks differ");

        write_checkpoint(&polisher.config, &directory, "chunk_009_River", &content_hash("the body"), &Polished {
            body: String::new(),
            cleaned: "the cached body".to_string(),
            provenance: stale.clone(),
            restored: Vec::new(),
            changes: Vec::new(),
        })
        .expect("the checkpoint is written");

        let chapters = [chapter];
        let results = polisher.polish_chapters(&chapters, Some(&directory), &|_, _, _| {}).expect("the run completes");
        assert!(results[0].polished.contains("PDF physical pp. 11-24;"), "{}", results[0].polished);
        assert!(!results[0].polished.contains(&stale), "the earlier block is off the restored chapter");
        assert_eq!(results[0].provenance, expected, "the block the chapter carries now");
        assert!(results[0].changes.is_empty(), "a reused chapter made no request");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_blank_checkpoint_is_polished_again_rather_than_reused() {
        let directory = std::env::temp_dir().join("cruncher-editorial-blank-checkpoint");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("the directory");
        let (cached_path, meta_path) = checkpoint_paths(&directory, "chunk_006.md");
        std::fs::write(&cached_path, "   \n").expect("a blank chapter");
        std::fs::write(&meta_path, "{}").expect("empty metadata");
        let config = polisher().config;
        assert!(load_checkpoint(&config, &directory, "chunk_006", "any").is_none(), "a blank body is not a checkpoint");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_missing_name_or_title_falls_back_to_the_position() {
        // `key = name or title or f"section-{index}"`, and `title = title or key`.
        assert_eq!(
            identity(&sample("", "", "the body"), 0),
            Identity { name: "section-1".to_string(), title: "section-1".to_string(), safe_name: "section-1".to_string() }
        );
        assert_eq!(identity(&sample("chunk_002.md", "", "the body"), 1).title, "chunk_002.md");
        assert_eq!(identity(&sample("", "River Chapter", "the body"), 0).name, "River Chapter");
        // The checkpoint's base name keeps the allowed characters and loses the extension.
        assert_eq!(identity(&sample("chunk_003_River Chapter.md", "River", "the body"), 2).safe_name, "chunk_003_River_Chapter");
    }
}