//! The client: one seam over two engines, and the answer turned into the contract.
//!
//! The Python engine is a CLI — `_python_scripts/extract_service.py` run once per document — so
//! that leg is a blocking subprocess call: no server, no port, no async runtime
//! (`rust-async-patterns` governs the Axum relay and the job runner, not this). A failure
//! names its own stage: the service's `{"status": "error", "stage": …}` becomes
//! [`ExtractError::Stage`], and a service that died without answering keeps its exit code
//! and stderr.
//!
//! The Rust engine (`crate::engine`, task 00249) is in-process, so it has no exit code and
//! no stderr — [`ExtractError::Engine`] is the whole of its reporting. **It is the default**
//! (task 00249, step 8) and **nothing falls into the reference by accident** (task `00282`):
//! a machine with no Pdfium library is told which variable would have prevented it and stops,
//! rather than quietly running the service. The reader, 2026-12-15 — *"this was an initial
//! development measure before we made sure that pdfium is working as good as the python
//! alternative … it will no longer be in the production pipeline for the cruncher app."*
//!
//! The reference is reached by naming it — `DATA_CRUNCHER_EXTRACTION_ENGINE=python` — which is
//! what the parity job sets, and it keeps its standing as the comparison the Rust engine is
//! measured against (`_python_scripts/`, task `00249`).
//!
//! A non-PDF source goes to the Rust engine's own readers (`engine::sources`) — DOCX, TXT,
//! HTML and EPUB are text readers with no native library behind them (`engine::handles`), so
//! they never touched the service and are unchanged by that move. An extension no reader takes
//! is [`ExtractError::Format`], not a subprocess.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::ExtractError;
use crate::interpreter;
use crate::{accepts_schema, engine, Document, Extraction, SCHEMA_VERSION};

/// How much of a failed run's stderr survives into the error.
const STDERR_TAIL_CHARS: usize = 400;

/// The environment variable choosing the engine, and the value that picks the Rust one.
pub const ENGINE_VARIABLE: &str = "DATA_CRUNCHER_EXTRACTION_ENGINE";
pub const ENGINE_RUST: &str = "rust";

/// Which engine [`ExtractionClient`] runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Engine {
    /// The in-process Pdfium engine — the product (task 00249). A machine with no Pdfium
    /// library is told which variable would have prevented it and stops (task `00282`).
    #[default]
    Rust,
    /// `_python_scripts/extract_service.py` (PyMuPDF) — the parity reference, reached by naming
    /// it and by nothing else. Not in the production pipeline (task `00282`).
    Python,
}

/// The value that reaches the reference rather than the product.
pub const ENGINE_PYTHON: &str = "python";

impl Engine {
    /// The engine a value names. [`ENGINE_PYTHON`] reaches the reference; anything else,
    /// including an unrecognised value, is the product — so a typo degrades to the engine
    /// rather than to a slower path.
    pub fn from_value(configured: &str) -> Self {
        if configured.trim().to_lowercase() == ENGINE_PYTHON {
            Engine::Python
        } else {
            Engine::Rust
        }
    }

    /// The engine the environment asks for.
    pub fn from_env() -> Self {
        Engine::from_value(std::env::var(ENGINE_VARIABLE).ok().as_deref().unwrap_or_default())
    }
}

/// Runs extraction over one document at a time, through either engine.
#[derive(Debug, Clone)]
pub struct ExtractionClient {
    python: PathBuf,
    service: PathBuf,
    /// The tree root the service resolves relative sources and the archive against. `None`
    /// leaves it to the service's own resolution (`DATA_CRUNCHER_PROJECT_DIR`, then a walk up
    /// from the service's own file) — task 00251, Fix 1: the reference used to derive it from
    /// its own location and so wrote `legacy/archive/`, `legacy/input/` and `legacy/output/`
    /// into the reference's folder.
    project_dir: Option<PathBuf>,
    engine: Engine,
    /// The OCR request the caller made: `Some(true)` forces it, `Some(false)` disables it,
    /// `None` is auto. Only the Rust engine reads it — the service decides for itself.
    ocr: Option<bool>,
}

impl ExtractionClient {
    /// A client wired to the project's own interpreter and service, from the
    /// project root. The interpreter is [`interpreter::resolve`]d rather than assumed to be the
    /// portable venv — that venv is untracked, so a fresh clone has no `portable_tools/` and the
    /// venv path is what an error names when nothing on the machine can run the service.
    pub fn new(project_root: impl AsRef<Path>) -> Self {
        let root = project_root.as_ref();
        Self {
            python: interpreter::resolve(root).unwrap_or_else(|| interpreter::venv_path(root)),
            service: root.join("_python_scripts/extract_service.py"),
            project_dir: Some(root.to_path_buf()),
            engine: Engine::from_env(),
            ocr: None,
        }
    }

    /// A client over an interpreter and a service chosen by the caller. The project root is
    /// unknown here, so the service resolves it for itself.
    pub fn with_executables(python: impl Into<PathBuf>, service: impl Into<PathBuf>) -> Self {
        Self {
            python: python.into(),
            service: service.into(),
            project_dir: None,
            engine: Engine::from_env(),
            ocr: None,
        }
    }

    /// The engine this client runs, chosen by the caller rather than by the environment.
    pub fn with_engine(mut self, engine: Engine) -> Self {
        self.engine = engine;
        self
    }

    /// The OCR request this client passes to the engine — `--ocr`, `--no-ocr` or neither.
    /// The Python service reads its own flag, so this is ignored on that leg.
    pub fn with_ocr(mut self, requested: Option<bool>) -> Self {
        self.ocr = requested;
        self
    }

    /// Extract one document and keep the whole answer, so a caller that needs the
    /// `map.yaml` facts (task 00244, Phase 7) can read them beside the extraction.
    pub fn extract_document(&self, source: impl AsRef<Path>) -> Result<Document, ExtractError> {
        let source = source.as_ref();
        if !source.is_file() {
            return Err(ExtractError::Source { path: source.to_path_buf() });
        }
        match self.engine {
            // The text readers need no native library, so they never touch Pdfium and never
            // reach the service.
            Engine::Rust if engine::sources::handles(source) => engine::document_with(source, self.ocr),
            // Pdfium does. **An unbound library stops the run** and names the variable that
            // would have prevented it (task `00282`): the reader, 2026-12-15 — *"We do not need
            // a fallback to python at all, this was an initial development measure before we made
            // sure that pdfium is working as good as the python alternative"*. The reference is
            // reached by naming `DATA_CRUNCHER_EXTRACTION_ENGINE=python`, which is what the
            // parity jobs set, and not by falling into it.
            Engine::Rust if engine::handles(source) => match engine::native::available() {
                Ok(()) => engine::document_with(source, self.ocr),
                Err(message) => Err(ExtractError::Engine { message }),
            },
            // No reader in the Rust engine takes this format. There is nothing to fall back to:
            // the service reads the same five extensions and would answer the same way, having
            // been started for nothing — so the format is named instead of a process.
            Engine::Rust => Err(ExtractError::Format { path: source.to_path_buf() }),
            Engine::Python => self.run(source),
        }
    }

    /// Extract one document. One engine is reached, for one file.
    pub fn extract(&self, source: impl AsRef<Path>) -> Result<Extraction, ExtractError> {
        // `extract_document` has already checked the schema version and the exit code, so an
        // `Error` document reaching here means an engine answered with a failure that was
        // read as one — and there is no extraction to return.
        match self.extract_document(source)? {
            Document::Ok { extraction, .. } => Ok(extraction),
            Document::Error { .. } => Err(ExtractError::Stage { stage: "extraction".into(), message: "no extraction".into() }),
        }
    }

    /// The Python leg: one service run, its answer parsed, its failure attributed.
    /// The document's existence is checked by the caller, before either engine is reached.
    fn run(&self, source: impl AsRef<Path>) -> Result<Document, ExtractError> {
        let source = source.as_ref();
        let mut command = Command::new(&self.python);
        command.arg("-I").arg(&self.service).arg(source);
        if let Some(project_dir) = &self.project_dir {
            command.arg("--project-dir").arg(project_dir);
        }
        let output = command.output()?;
        let code = output.status.code().unwrap_or(-1);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();

        let document = parse_document(&stdout).map_err(|malformed| {
            if code == 0 {
                malformed
            } else {
                ExtractError::Service { code, message: tail_of(&stderr) }
            }
        })?;
        into_document(document, code, &stderr)
    }
}

/// Parse the service's answer. Exposed so a failure can be tested without a
/// process: the mapping from document to result is the part worth pinning down.
pub fn parse_document(stdout: &str) -> Result<Document, ExtractError> {
    serde_json::from_str(stdout).map_err(ExtractError::from)
}

/// Turn a parsed document into a readable one, keeping the exit code in view.
pub fn into_document(document: Document, code: i32, stderr: &str) -> Result<Document, ExtractError> {
    match document {
        Document::Ok { schema_version, .. } => {
            // A range, not one version: a version-2 document is still readable, and the
            // Phase 0 captures are all of that version.
            if !accepts_schema(schema_version) {
                return Err(ExtractError::Schema { found: schema_version, expected: SCHEMA_VERSION });
            }
            if code != 0 {
                return Err(ExtractError::Service { code, message: tail_of(stderr) });
            }
            Ok(document)
        }
        Document::Error { stage, error, .. } => Err(ExtractError::Stage { stage, message: error }),
    }
}

/// [`into_document`] for a caller that only wants the extraction.
pub fn into_extraction(document: Document, code: i32, stderr: &str) -> Result<Extraction, ExtractError> {
    match into_document(document, code, stderr)? {
        Document::Ok { extraction, .. } => Ok(extraction),
        Document::Error { .. } => Err(ExtractError::Stage { stage: "extraction".into(), message: "no extraction".into() }),
    }
}

fn tail_of(text: &str) -> String {
    let start = text.len().saturating_sub(STDERR_TAIL_CHARS);
    text[start..].trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OutlineEntry;

    const OK_DOCUMENT: &str = r#"{"schema_version": 2, "status": "ok",
        "source": {"path": "/t/book.pdf", "name": "book.pdf", "format": ".pdf", "sha256": "ab"},
        "extraction": {"format": ".pdf", "paged": true, "page_count": 1,
        "pages": [{"n": 1, "text": "text", "ocr": false}], "outline": [[1, "Chapter One", 0]], "sections": []}}"#;

    #[test]
    fn an_ok_document_becomes_the_extraction() {
        let document = parse_document(OK_DOCUMENT).expect("parses");
        let extraction = into_extraction(document, 0, "").expect("no failure");
        assert_eq!(extraction.page_count, 1);
        assert_eq!(extraction.outline[0],
                   OutlineEntry { level: 1, title: "Chapter One".to_string(), page: 0 });
    }

    #[test]
    fn an_error_document_keeps_the_stage_it_names() {
        let raw = r#"{"schema_version": 2, "status": "error", "stage": "extraction",
                      "error": "RuntimeError: outline unreadable",
                      "source": {"path": "/t/book.pdf", "name": "book.pdf", "format": ".pdf"}}"#;
        let document = parse_document(raw).expect("parses");
        let failure = into_extraction(document, 1, "").expect_err("the service failed");
        assert_eq!(failure.stage(), Some("extraction"));
        assert!(failure.to_string().contains("outline unreadable"));
    }

    #[test]
    fn a_schema_this_crate_does_not_speak_is_named() {
        let raw = OK_DOCUMENT.replace("\"schema_version\": 2", "\"schema_version\": 5");
        let document = parse_document(&raw).expect("parses");
        let failure = into_extraction(document, 0, "").expect_err("version mismatch");
        assert!(matches!(failure, ExtractError::Schema { found: 5, .. }));
    }

    #[test]
    fn a_service_that_died_without_answering_keeps_its_exit_code() {
        let failure = parse_document("not json at all").expect_err("not a document");
        let rerouted = ExtractError::Service { code: 3, message: "Traceback: boom".to_string() };
        assert!(matches!(failure, ExtractError::Malformed(_)));
        assert!(rerouted.to_string().contains("exited with 3"));
        assert_eq!(tail_of(&"x".repeat(900)).len(), STDERR_TAIL_CHARS);
    }

    #[test]
    fn a_missing_document_is_refused_before_the_service_runs() {
        let client = ExtractionClient::new(env!("CARGO_MANIFEST_DIR"));
        let failure = client.extract("/no/such/book.pdf").expect_err("no such file");
        assert!(matches!(failure, ExtractError::Source { .. }));
    }

    #[test]
    fn the_rust_engine_is_named_by_one_value_and_nothing_else() {
        assert_eq!(Engine::from_value("rust"), Engine::Rust);
        assert_eq!(Engine::from_value(" RUST "), Engine::Rust, "trimmed and case-insensitive");
        assert_eq!(Engine::from_value(""), Engine::Rust, "the default is the product");
        assert_eq!(Engine::default(), Engine::Rust);
        // The reference is named, and an unrecognised value does not reach it by accident.
        assert_eq!(Engine::from_value("python"), Engine::Python);
        assert_eq!(Engine::from_value("PYTHON"), Engine::Python, "trimmed and case-insensitive");
        assert_eq!(Engine::from_value("pdfium"), Engine::Rust, "a typo stays on the product");
    }

    #[test]
    fn the_rust_engine_reaches_a_pdf_without_starting_an_interpreter() {
        // Either it reads the book, or it names the library it could not bind — the point
        // is that no subprocess is started, so the failure is `Engine`, never `Io`.
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../input/David Icke - Alice In Wonderland And The Wtc Disaster.Pdf");
        if !source.is_file() {
            eprintln!("skipped: {}", source.display());
            return;
        }
        match ExtractionClient::new(env!("CARGO_MANIFEST_DIR")).with_engine(Engine::Rust).extract_document(&source) {
            Err(failure) => {
                assert!(matches!(failure, ExtractError::Engine { .. }), "{failure}");
                assert!(failure.to_string().contains(crate::engine::native::PDFIUM_LIBRARY));
            }
            Ok(Document::Ok { extraction, .. }) => assert!(extraction.page_count > 0),
            Ok(Document::Error { stage, .. }) => panic!("the engine answered a failure at {stage}"),
        }
    }

    /// Task `00282`, step 2: an unbound Pdfium **names the variable and stops**. The shape of the
    /// answer is what is pinned here, because the point is that no subprocess is started — a run
    /// that fell into the reference produced `Io` or `Service`, and this produces `Engine`.
    #[test]
    fn an_unbound_library_stops_the_run_and_names_the_variable() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../input/David Icke - Alice In Wonderland And The Wtc Disaster.Pdf");
        if !source.is_file() {
            eprintln!("skipped: {}", source.display());
            return;
        }

        match ExtractionClient::new(env!("CARGO_MANIFEST_DIR")).with_engine(Engine::Rust).extract_document(&source) {
            Ok(Document::Ok { extraction, .. }) => {
                assert!(extraction.page_count > 0, "the library bound and the book was read");
                assert!(engine::native::available().is_ok(), "the bind and the run agree");
            }
            Ok(Document::Error { stage, .. }) => panic!("the engine answered a failure at {stage}"),
            Err(failure) => {
                assert!(matches!(failure, ExtractError::Engine { .. }), "{failure}");
                // The variable is named, the fact that nothing was bound is stated, and the
                // message no longer promises a service the pipeline no longer reaches.
                assert!(failure.to_string().contains(crate::engine::native::PDFIUM_LIBRARY), "{failure}");
                assert!(failure.to_string().contains("does not build"), "{failure}");
                assert!(!failure.to_string().contains("stays reachable"), "{failure}");
                assert!(!matches!(failure, ExtractError::Io(_) | ExtractError::Service { .. }),
                        "no subprocess was started: {failure}");
            }
        }
    }

    /// Task `00282`, step 1: nothing falls into the reference by accident, and an extension no
    /// reader takes is named rather than passed to a process that could not read it either.
    #[test]
    fn a_format_no_reader_takes_is_named_and_starts_nothing() {
        let directory = std::env::temp_dir().join("cruncher-00282-format-test");
        std::fs::create_dir_all(&directory).expect("the directory is made");
        let source = directory.join("a-book.rtf");
        std::fs::write(&source, b"{\\rtf1 a book}").expect("the file is written");

        let failure = ExtractionClient::new(env!("CARGO_MANIFEST_DIR"))
            .with_engine(Engine::Rust)
            .extract_document(&source)
            .expect_err("no reader takes .rtf");

        assert!(matches!(failure, ExtractError::Format { .. }), "{failure}");
        assert!(failure.to_string().contains("a-book.rtf"), "{failure}");
        // The message says what *is* read, so the failure names the formats rather than only the file.
        assert!(failure.to_string().contains(".pdf"), "the message says what is read: {failure}");

        std::fs::remove_dir_all(&directory).ok();
    }

    /// The text readers never fell back and are unchanged by the move (`00282`, step 3): a
    /// supported extension reaches the engine without an interpreter on any machine.
    #[test]
    fn a_supported_text_format_needs_no_library_and_no_interpreter() {
        let directory = std::env::temp_dir().join("cruncher-00282-text-test");
        std::fs::create_dir_all(&directory).expect("the directory is made");
        let source = directory.join("a-book.txt");
        std::fs::write(&source, b"A book, with a chapter and some text in it.").expect("the file is written");

        match ExtractionClient::new(env!("CARGO_MANIFEST_DIR"))
            .with_engine(Engine::Rust)
            .extract_document(&source)
        {
            Ok(Document::Ok { extraction, .. }) => {
                assert!(!extraction.paged, "a sectioned source has no physical pages");
                assert!(!extraction.sections.is_empty(), "the reader found a section");
            }
            Ok(Document::Error { stage, error, .. }) => panic!("the engine failed at {stage}: {error}"),
            Err(failure) => panic!("the text reader failed: {failure}"),
        }

        std::fs::remove_dir_all(&directory).ok();
    }

    /// The Rust engine reaches every format it reads, so a scan-style EPUB is answered
    /// without an interpreter — and carries the non-paged map block with it.
    #[test]
    #[ignore = "reads the library's EPUBs — cargo test -- --ignored"]
    fn the_rust_engine_reaches_a_text_source_without_starting_an_interpreter() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let source = std::fs::read_dir(root.join("data").join("input"))
            .ok()
            .and_then(|entries| entries.filter_map(Result::ok).map(|entry| entry.path()).find(|path| path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("epub"))));

        let Some(source) = source else {
            eprintln!("skipped: no EPUB in data/input/");
            return;
        };

        match ExtractionClient::new(&root).with_engine(Engine::Rust).extract_document(&source) {
            Ok(Document::Ok { extraction, map, .. }) => {
                assert!(!extraction.paged, "a sectioned source has no physical pages");
                assert!(!extraction.sections.is_empty(), "the readers found sections");
                assert!(map["total_pdf_pages"].is_null(), "no PDF, so no PDF page count");
                assert_eq!(
                    map["page_numbering"]["non_pdf_locations"],
                    serde_json::json!("logical section order; page numbers are unavailable")
                );
                assert!(map["page_numbering"]["start_page_end_page_semantics"].is_null());
                assert!(map.get("extraction_quality").is_none(), "the quality pass is a PDF fact");
            }
            Ok(Document::Error { stage, error, .. }) => panic!("the engine answered a failure at {stage}: {error}"),
            Err(failure) => panic!("the engine failed: {failure}"),
        }
    }

    #[test]
    #[ignore = "runs the Python service — cargo test -- --ignored"]
    fn parity_against_the_phase_0_capture() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let source = root.join("data/input/David Icke - Alice In Wonderland And The Wtc Disaster.Pdf");
        let capture = root.join(
            "tests/fixtures/oracle/David_Icke_-_Alice_In_Wonderland_And_The_Wtc_Disaster_7e80ef8e884c030a/extraction.json",
        );
        if !source.is_file() || !capture.is_file() {
            eprintln!("skipped: {} / {}", source.display(), capture.display());
            return;
        }
        let extraction = ExtractionClient::new(&root).extract(&source).expect("the service answers");
        let captured: Extraction = serde_json::from_str(
            &std::fs::read_to_string(&capture).expect("the capture reads"),
        ).expect("the capture is the contract shape");
        assert_eq!(extraction, captured, "the service must reproduce the frozen capture");
    }
}