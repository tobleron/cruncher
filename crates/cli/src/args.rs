//! The command surface (task 00244, Phase 6).
//!
//! `crunch.py`'s argparse declaration, reproduced flag for flag: the same names, the same
//! arities, the same exit codes. argparse is not available to Rust, so this is a hand-written
//! parser — but the surface it accepts is the one the scripts, the tests and the README name.
//!
//! One decision the parser reproduces rather than improves: **the flags are actions, not
//! options.** `--list-archives`, `--verify-archive`, `--chat` and the rest are checked in the
//! order `main()` checks them, and the first one wins. A run does two of them at once.
//!
//! A **leading `chat`** hands the rest of the line to [`crate::chat_args`], which parses
//! `legacy/scripts/chat/cli.py`'s command line. One binary now carries both scripts' surfaces, and the
//! two are told apart by the first word rather than by flag names that collide.

use std::path::PathBuf;

/// A parsed command line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arguments {
    pub input_file: Option<String>,
    pub project_dir: Option<PathBuf>,
    pub dry_run: bool,
    pub force: bool,
    pub compress: bool,
    pub polished: bool,
    pub cleanup_superseded: bool,
    pub prune_superseded: bool,
    pub quality_report: bool,
    /// `--summarize` / `--no-summarize`, defaulting to on.
    pub summarize: Option<bool>,
    /// `--ocr` / `--no-ocr`, defaulting to auto.
    pub ocr: Option<bool>,
    pub summarize_timeout: Option<i64>,
    pub jobs: Option<i64>,
    pub list_archives: bool,
    pub verify_archive: Option<String>,
    pub verify_checksum: Option<String>,
    pub inspect_archive: Option<String>,
    /// `--assess-entry NAME`: the reader's triage, step 1 (`00326`) — one row per chunk into
    /// `assessment.tsv`, and the well-formed ones copied into `tmp_good_chunks/`.
    pub assess_entry: Option<String>,
    pub migrate_cksum: Option<String>,
    pub compress_archive: Option<String>,
    pub build_index: Option<String>,
    pub chat: Option<(String, String)>,
    pub process_dir: Option<PathBuf>,
    /// `--summarize-entry NAME`: the standalone summariser on an entry already archived
    /// (`legacy/scripts/summarizing/summarize.py <archive_dir>`), with `--output` for a second target.
    pub summarize_entry: Option<String>,
    /// `--polished-entry NAME`: Pass 1 over an entry already archived
    /// (`legacy/scripts/processing/editorial.py <archive_dir>`), with `--output` for the target.
    pub polished_entry: Option<String>,
    /// `--chunk FILE`: the standalone chunker over one document
    /// (`legacy/scripts/chunking/toc_chunker.py <file>`), with `--output` for the target. The file is
    /// the flag's own value, not the positional — a chunking run is not an ingest.
    pub chunk: Option<String>,
    /// `--estimate`: how long this book will take, before it runs (`00261`).
    pub estimate: bool,
    /// `--route-pages FILE`: which leg reads which page, decided before anything is read
    /// (`00326`, round 3½), writing `routes.tsv` into `--output` or the project directory. The reader's
    /// decision was *"route first, vision on the routed classes"*, so this is the step every later one is aimed by.
    pub route_pages: Option<String>,

    /// `--phases`: which phases run, in what order, holding what (`00274`).
    pub phases: bool,
    /// `--run`: drive the phases over the document — measured seconds and the artefacts each leaves
    /// (`00274`, step 5). `--phases` prices; this runs.
    pub run: bool,
    /// `--floor`: the hardware budget and the models on disk against it (`00281`).
    pub floor: bool,
    /// `--verbose`: `TOCChunker.log`'s lines, printed by the `--chunk` command.
    pub verbose: bool,
    pub output: Option<PathBuf>,
    /// A leading `chat`: `legacy/scripts/chat/cli.py`'s command line, parsed by `crate::chat_args`.
    pub chat_session: Option<crate::chat_args::ChatCommand>,
}

/// What the parser answered: an exit code and, for `--help` or a bad flag, the text to print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub arguments: Option<Arguments>,
    pub exit_code: i32,
    pub message: Option<String>,
}

const USAGE: &str = "\
usage: crunch [-h] [--summarize | --no-summarize] [--summarize-timeout SECONDS] [--force] \
[--ocr | --no-ocr] [--compress] [--polished] [--list-archives] [--verify-archive DOC_NAME] \
[--verify-checksum DOC_NAME] [--migrate-cksum NAME] [--inspect-archive DOC_NAME] \
[--compress-archive NAME] [--dry-run] [--cleanup-superseded] [--prune-superseded] \
[--build-index DOC] [--quality-report] [--chat DOC_NAME QUESTION] [--process-dir DIR] \
[--summarize-entry DOC_NAME] [--polished-entry DOC_NAME] [--chunk FILE] [--output DIR] [--estimate] [--phases] \
[--run] [--floor] [--jobs N] [--project-dir DIR] [--verbose] [input_file]

CRUNCHER: Document processing pipeline

positional arguments:
  input_file            Input document file path

options:
  -h, --help            show this help message and exit
  --summarize, --no-summarize
                        Generate LLM summaries (default: on; use --no-summarize to disable)
  --summarize-timeout SECONDS
                        Per-request LLM timeout for summarization (default: \
DATA_CRUNCHER_LLM_TIMEOUT_SECONDS or 300; timed-out requests are not retried)
  --force               Force re-processing
  --ocr                 Force OCR low-text PDF pages with local Tesseract (default: auto — OCR only \
when image-only pages are detected)
  --compress            Store archive artifacts in a compressed LZMA payload (default: uncompressed \
layout)
  --no-ocr              Disable OCR even when image-only pages are detected
  --polished            Pass 1: editorial-format chunks into _Polished.md via local LLM (opt-in; \
requires endpoint)
  --list-archives       List all archived documents
  --verify-archive DOC_NAME
                        Verify archive integrity
  --verify-checksum DOC_NAME
                        Check the cksum digest against the archived original (resolves compressed \
entries; unlike 'cd <entry> && sha256sum -c cksum', which only works uncompressed)
  --migrate-cksum NAME  Rewrite legacy cksum manifests to name the archived original (NAME or \
'all'). Combine with --dry-run to preview.
  --inspect-archive DOC_NAME
                        Inspect archive map, quality, and sections
  --compress-archive NAME
                        Migrate archive <NAME> to the compressed format (NAME or 'all'). Combine \
with --dry-run to preview.
  --dry-run             Preview the archive migration without modifying files
  --cleanup-superseded  Report duplicate live archives and move non-canonical copies under \
archive/_superseded (combine with --dry-run to preview)
  --prune-superseded    Remove archive/_superseded/<checksum> buckets whose checksum still has a \
live entry, reporting sizes first; buckets with no live counterpart are reported and kept (combine \
with --dry-run to preview)
  --build-index DOC     Build/rebuild precomputed BM25 search_index.json for archive <DOC> or \
'all'. Combine with --dry-run.
  --quality-report      Print aggregate archive quality report
  --chat DOC_NAME QUESTION
                        Chat with archived document — retrieval only: the ranked chunks and their citations, no model call. The grounded answer is `crunch chat DOC \"q\"`
  --summarize-entry DOC_NAME
                        Summarise an entry the archive already holds, writing summaries/ into it \
(legacy/scripts/summarizing/summarize.py <archive_dir>; --list-chunks and --from-map are script-only)
  --polished-entry DOC_NAME
                        Pass 1 editorial formatting on an entry the archive already holds, writing \
_Polished.md into it (legacy/scripts/processing/editorial.py <archive_dir>)
  --chunk FILE          Chunk one document by its own structure without archiving it \
(legacy/scripts/chunking/toc_chunker.py <file>; writes map.yaml and chunks/ into --output)
  --output DIR          Second publication target for --summarize-entry (the script's -o), the \
target for --polished-entry, or the output directory for --chunk (the script's -o)
  --estimate              Print how long this document will take, before it runs (00261)
  --phases              Print the phase schedule — which phases run, holding what (00274)
  --run                 Drive the phases over the document — measured seconds and artefacts (00274)
  --floor               Print the hardware floor and the models on disk against it (00281)
  --verbose             Print the chunker's own debug lines (the script's -v, under --chunk)
  --process-dir DIR     Process all documents in directory (parallel unless --jobs 1)
  --jobs N              Workers for a --process-dir batch (default: min(4, CPU count); \
DATA_CRUNCHER_JOBS is read when the flag is omitted; 1 = sequential)
  --project-dir DIR     Project directory (default: script's parent)

Examples:
  crunch input/document.pdf                    # Process a PDF (summaries on by default)
  crunch input/document.pdf --no-summarize     # Skip LLM summaries
  crunch input/document.pdf --force            # Force re-process
  crunch --list-archives                        # List all archives
  crunch --verify-archive document_name        # Verify archive integrity
  crunch --verify-checksum document_name       # sha256sum -c cksum, incl. compressed entries
  crunch --migrate-cksum all --dry-run          # Preview legacy manifest fixes
  crunch --chat document_name \"your question\"  # Chat with document (retrieval)
  crunch chat document_name \"your question\"    # The grounded answer, with its sources
  crunch chat --list                            # List the archived documents
  crunch --summarize-entry document_name       # Summarise an entry already in the archive
  crunch --polished-entry document_name        # Copy-edit an entry's chunks into _Polished.md
  crunch --chunk input/document.pdf --output chunks/   # Chunk one document, write nothing to the archive
  crunch --process-dir input/                  # Process all files in directory
  crunch --process-dir input/ --jobs 2         # Same, two workers at a time
  crunch --process-dir input/ --dry-run        # Preview, write nothing
";

/// Flags that take a value, and the field each fills.
const VALUE_FLAGS: &[(&str, &str)] = &[
    ("--summarize-timeout", "summarize_timeout"),
    ("--migrate-cksum", "migrate_cksum"),
    ("--verify-archive", "verify_archive"),
    ("--verify-checksum", "verify_checksum"),
    ("--inspect-archive", "inspect_archive"),
    ("--assess-entry", "assess_entry"),
    ("--compress-archive", "compress_archive"),
    ("--build-index", "build_index"),
    ("--process-dir", "process_dir"),
    ("--jobs", "jobs"),
    ("--project-dir", "project_dir"),
    ("--summarize-entry", "summarize_entry"),
    ("--polished-entry", "polished_entry"),
    ("--chunk", "chunk"),
    ("--route-pages", "route_pages"),
    ("--output", "output"),
];

const BOOL_FLAGS: &[(&str, &str)] = &[
    ("--force", "force"),
    ("--compress", "compress"),
    ("--polished", "polished"),
    ("--dry-run", "dry_run"),
    ("--cleanup-superseded", "cleanup_superseded"),
    ("--prune-superseded", "prune_superseded"),
    ("--quality-report", "quality_report"),
    ("--list-archives", "list_archives"),
    ("--summarize", "summarize"),
    ("--no-summarize", "summarize_off"),
    ("--ocr", "ocr"),
    ("--no-ocr", "ocr_off"),
    ("--verbose", "verbose"),
    ("--estimate", "estimate"),
    ("--phases", "phases"),
    ("--run", "run"),
    ("--floor", "floor"),
];

fn answer(arguments: &mut Arguments, flag: &str, field: &str) {
    match field {
        "force" => arguments.force = true,
        "compress" => arguments.compress = true,
        "polished" => arguments.polished = true,
        "dry_run" => arguments.dry_run = true,
        "cleanup_superseded" => arguments.cleanup_superseded = true,
        "prune_superseded" => arguments.prune_superseded = true,
        "quality_report" => arguments.quality_report = true,
        "estimate" => arguments.estimate = true,
        "phases" => arguments.phases = true,
        "run" => arguments.run = true,
        "floor" => arguments.floor = true,
        "list_archives" => arguments.list_archives = true,
        "summarize" => arguments.summarize = Some(true),
        "summarize_off" => arguments.summarize = Some(false),
        "ocr" => arguments.ocr = Some(true),
        "ocr_off" => arguments.ocr = Some(false),
        "verbose" => arguments.verbose = true,
        _ => {}
    }
    let _ = flag;
}

fn assign(arguments: &mut Arguments, field: &str, value: &str) {
    match field {
        "summarize_timeout" => arguments.summarize_timeout = value.parse().ok(),
        "migrate_cksum" => arguments.migrate_cksum = Some(value.to_string()),
        "verify_archive" => arguments.verify_archive = Some(value.to_string()),
        "verify_checksum" => arguments.verify_checksum = Some(value.to_string()),
        "inspect_archive" => arguments.inspect_archive = Some(value.to_string()),
        "assess_entry" => arguments.assess_entry = Some(value.to_string()),
        "compress_archive" => arguments.compress_archive = Some(value.to_string()),
        "build_index" => arguments.build_index = Some(value.to_string()),
        "process_dir" => arguments.process_dir = Some(PathBuf::from(value)),
        "jobs" => arguments.jobs = value.parse().ok(),
        "project_dir" => arguments.project_dir = Some(PathBuf::from(value)),
        "summarize_entry" => arguments.summarize_entry = Some(value.to_string()),
        "polished_entry" => arguments.polished_entry = Some(value.to_string()),
        "chunk" => arguments.chunk = Some(value.to_string()),
        "route_pages" => arguments.route_pages = Some(value.to_string()),
        "output" => arguments.output = Some(PathBuf::from(value)),
        _ => {}
    }
}

/// Parse a command line. `argv` excludes the program name.
pub fn parse(argv: &[String]) -> Outcome {
    // `crunch chat …` is the chat CLI, not `crunch.py`'s: the first word decides which parser
    // takes the line, so no chat flag can be confused with a pipeline flag.
    if argv.first().map(String::as_str) == Some("chat") {
        return crate::chat_args::parse(&argv[1..]);
    }
    let mut arguments = Arguments::default();
    let mut positional: Vec<String> = Vec::new();
    let mut index = 0;
    while index < argv.len() {
        let flag = argv[index].as_str();
        index += 1;
        if flag == "-h" || flag == "--help" {
            return Outcome { arguments: None, exit_code: 0, message: Some(USAGE.to_string()) };
        }
        if let Some((_, field)) = VALUE_FLAGS.iter().find(|(name, _)| *name == flag) {
            let value = argv.get(index).cloned();
            match value {
                None => return unknown(flag, "expected one value"),
                Some(value) => {
                    assign(&mut arguments, field, &value);
                    index += 1;
                }
            }
            continue;
        }
        if let Some((_, field)) = BOOL_FLAGS.iter().find(|(name, _)| *name == flag) {
            answer(&mut arguments, flag, field);
            continue;
        }
        if flag == "--chat" {
            let (first, second) = (argv.get(index).cloned(), argv.get(index + 1).cloned());
            match (first, second) {
                (Some(name), Some(question)) => {
                    arguments.chat = Some((name, question));
                    index += 2;
                }
                _ => return unknown("--chat", "expected DOC_NAME and QUESTION"),
            }
            continue;
        }
        if flag.starts_with('-') && flag.len() > 1 {
            return unknown(flag, "unrecognized");
        }
        positional.push(flag.to_string());
    }
    // `input_file` is the only positional, and argparse takes the first.
    arguments.input_file = positional.into_iter().next();
    Outcome { arguments: Some(arguments), exit_code: 0, message: None }
}

fn unknown(flag: &str, why: &str) -> Outcome {
    Outcome {
        arguments: None,
        exit_code: 2,
        message: Some(format!("crunch: error: argument {flag}: {why}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn owned(flags: &[&str]) -> Vec<String> {
        flags.iter().map(|flag| (*flag).to_string()).collect()
    }

    #[test]
    fn the_archive_commands_parse_with_their_names() {
        let outcome = parse(&owned(&["--verify-checksum", "an_entry", "--dry-run"]));
        let arguments = outcome.arguments.expect("parses");
        assert_eq!(arguments.verify_checksum.as_deref(), Some("an_entry"));
        assert!(arguments.dry_run);
        assert_eq!(outcome.exit_code, 0);

        let all = parse(&owned(&["--compress-archive", "all"])).arguments.expect("parses");
        assert_eq!(all.compress_archive.as_deref(), Some("all"));
        assert!(!all.dry_run);
    }

    #[test]
    fn a_positional_input_file_is_taken() {
        let arguments = parse(&owned(&["input/document.pdf", "--no-summarize"])).arguments.expect("parses");
        assert_eq!(arguments.input_file.as_deref(), Some("input/document.pdf"));
        assert_eq!(arguments.summarize, Some(false));
    }

    #[test]
    fn a_flag_with_no_value_is_an_error_and_help_exits_zero() {
        assert_eq!(parse(&owned(&["--verify-archive"])).exit_code, 2);
        assert_eq!(parse(&owned(&["--chat", "only"])).exit_code, 2);
        let help = parse(&owned(&["--help"]));
        assert_eq!(help.exit_code, 0);
        assert!(help.message.expect("help text").contains("CRUNCHER: Document processing pipeline"));
    }

    #[test]
    fn a_negative_option_is_reported_rather_than_taken_as_a_file() {
        let outcome = parse(&owned(&["--nonsense"]));
        assert_eq!(outcome.exit_code, 2);
        assert!(outcome.arguments.is_none());
    }

    #[test]
    fn the_entry_summariser_and_its_output_target_parse() {
        let arguments = parse(&owned(&["--summarize-entry", "an_entry", "--output", "out/"])).arguments.expect("parses");
        assert_eq!(arguments.summarize_entry.as_deref(), Some("an_entry"));
        assert_eq!(arguments.output.as_deref(), Some(Path::new("out/")));
        assert_eq!(parse(&owned(&["--summarize-entry"])).exit_code, 2, "the flag takes a name");
    }

    #[test]
    fn the_entry_editorial_pass_parses_with_its_name_and_target() {
        let arguments = parse(&owned(&["--polished-entry", "an_entry", "--output", "out/"])).arguments.expect("parses");
        assert_eq!(arguments.polished_entry.as_deref(), Some("an_entry"));
        assert_eq!(arguments.output.as_deref(), Some(Path::new("out/")));
        assert_eq!(parse(&owned(&["--polished-entry"])).exit_code, 2, "the flag takes a name");
        // `--polished` (the ingest pass) and `--polished-entry` (the entry pass) are different flags.
        let both = parse(&owned(&["--polished", "--polished-entry", "an_entry"])).arguments.expect("parses");
        assert!(both.polished && both.polished_entry.as_deref() == Some("an_entry"));
    }

    /// The standalone chunker's own command line: a file the flag carries, an output directory,
    /// and the debug switch. `--chunk` takes its file rather than reading the positional, because
    /// a chunking run and an ingest are different commands on one binary.
    #[test]
    fn the_standalone_chunker_parses_with_its_file_output_and_debug_flag() {
        let arguments = parse(&owned(&["--chunk", "input/book.pdf", "--output", "out/", "--verbose"]))
            .arguments
            .expect("parses");
        assert_eq!(arguments.chunk.as_deref(), Some("input/book.pdf"));
        assert_eq!(arguments.output.as_deref(), Some(Path::new("out/")));
        assert!(arguments.verbose);
        assert_eq!(parse(&owned(&["--chunk"])).exit_code, 2, "the flag takes a file");
        let routed = parse(&owned(&["--route-pages", "input/book.pdf", "--output", "out/"])).arguments.expect("parses");
        assert_eq!(routed.route_pages.as_deref(), Some("input/book.pdf"));
        assert_eq!(parse(&owned(&["--route-pages"])).exit_code, 2, "the flag takes a file");
        // `--verbose` is the chunker's switch, not a pipeline one: it leaves the other flags alone.
        assert!(!parse(&owned(&["--verbose"])).arguments.expect("parses").force);
    }

    #[test]
    fn numeric_flags_keep_their_values() {
        let arguments = parse(&owned(&["input/book.pdf", "--estimate"])).arguments.expect("parses");
        assert!(arguments.estimate, "--estimate is a flag on the document");
        let arguments = parse(&owned(&["--estimate"])).arguments.expect("parses");
        assert!(arguments.estimate);
        let arguments = parse(&owned(&["input/book.pdf", "--phases"])).arguments.expect("parses");
        assert!(arguments.phases, "--phases is a flag on the document");
        // `--run` takes the document from the positional, as `--phases` and `--estimate` do, and `--output`
        // names its work directory — so the two flags parse together and neither eats the other's value.
        let arguments = parse(&owned(&["input/book.pdf", "--run", "--output", "/tmp/job"])).arguments.expect("parses");
        assert!(arguments.run, "--run is a flag on the document");
        assert_eq!(arguments.output, Some(PathBuf::from("/tmp/job")), "--output names the work directory");
        let arguments = parse(&owned(&["--run"])).arguments.expect("parses");
        assert!(arguments.run);
        assert_eq!(arguments.input_file, None, "--run with no document is a parse, and the command reports it");
        // `--floor` takes no document (`00281`): the floor is a fact about the install, so it parses
        // with and without a positional and the command ignores whichever is there.
        assert!(parse(&owned(&["--floor"])).arguments.expect("parses").floor);
        assert!(parse(&owned(&["input/book.pdf", "--floor"])).arguments.expect("parses").floor);
                let arguments = parse(&owned(&["--jobs", "2", "--summarize-timeout", "300"])).arguments.expect("parses");
        assert_eq!(arguments.jobs, Some(2));
        assert_eq!(arguments.summarize_timeout, Some(300));
    }
}