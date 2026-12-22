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
    /// `--redraw-entry NAME` (`00289`): the entry's own figures read with vision, and the ones that are a plot
    /// redrawn as vector graphics — `figures/<stem>.svg` beside `figures/<stem>.png`, cited in the chapter file
    /// under the page it came from, with `figures.tsv` naming what each picture turned out to be. The reader's
    /// instruction, 2026-12-16: *"use the LLM vision capabilities to re-generate some stuff with vector web
    /// graphics and embed it inside the markdown."*
    pub redraw_entry: Option<String>,
    /// `--restore-entry NAME` (`00367`): the entry's chapters **repaired line by line against the book's own
    /// pages** — a suspect line is raised by the deterministic scan, the page is chosen off `map.yaml`, the crop is
    /// cut from the block the page's own search settles on, and the model repairs the line against the page's copy
    /// of it. `restore.tsv` names what each line came of it. The reader's objective, 2026-12-20: *"proceed until
    /// cruncher can restore without agentic-cli intervention."*
    pub restore_entry: Option<String>,
    /// `--strip-entry NAME` (`00378`): the entry's chapters with the **page furniture taken out** — column
    /// fragments, browser stamps, spaced capitals and repeated labels. `furniture.tsv` names every line removed and
    /// the shape it was. **It runs before `--restore-entry`**, for the reason `00378` records: the repair leg fixed
    /// the words inside the menus on *Who Really Rules the World* and left the menus standing, and the reader,
    /// 2026-12-21: *"The final output is what matters, if it's bad then the assembled book will be bad."*
    pub strip_entry: Option<String>,
    /// `--layout-entry NAME` (`00379`): the entry's chapters **formatted to the book's own look** — a mark closed
    /// mid-word carried to the end of its word, a second level-one heading demoted, a paragraph over 1 200
    /// characters split at sentence ends, and the printer's print-run count taken out. `layout.tsv` counts each
    /// chapter. The reader, 2026-12-21: *"this frontmatter is a good example of a good formatted book-like text. We
    /// need to put this look-and-feel as a base for what we measure on."*
    pub layout_entry: Option<String>,
    /// `--check-entry NAME` (`00380`): every chapter of an entry **counted against the base model** — the reader's
    /// guarantee of 2026-12-21, element by element, and the look: spacing, double spaces, trailing whitespace,
    /// indentation. `check.tsv` carries one **named row** per shortfall, the chapter it was found in, its count and a
    /// line that shows it. The reader, 2026-12-21: *"Yes, 1. But, make sure to include design beautification measures
    /// and making the formatting look pretty without losing original meaning"* and *"It should be a named defect"*.
    /// **It runs after the legs that write**, because a check of what was intended is not a check of what landed.
    pub check_entry: Option<String>,
    /// `--wordlist [DIR]` (`00381`): **every dictionary source under a root collapsed into one flat word list** — the
    /// reader's 2026-12-21 question, *"Will you aggregate them all into a single json or what?"* The list is one word
    /// per line, built from every source under a `refined_output_json` folder, so the spelling check reads a list and
    /// never the 5.4 GB of source JSON. The default root is the project's own `dictionary/`.
    pub wordlist: Option<String>,
    /// `--spellcheck-entry NAME` (`00381`): every chapter of an entry **spell-checked against the word list**, with the
    /// reader's language rule deciding which words may be corrected — *"mispelling can only be fixed if it is in the
    /// original language of the document … if a word is rather slang but not mispelling that should be put in
    /// consideration"*. `spelling.tsv` carries one row per word the list does not know: the chapter, the count, the
    /// class, the nearest form a current dictionary holds, and whether the rule allows the correction.
    pub spellcheck_entry: Option<String>,
    /// `--spelling-entry NAME` (`00381`): the entry's chapters **rewritten with the words the rule allows** — a
    /// misspelling whose form the book itself prints five times over, and two words held apart where the page ran them
    /// together. `spelling-applied.tsv` counts each chapter. Idempotent: a corrected word is a known word next pass.
    pub spelling_entry: Option<String>,
    /// `--read-back-entry NAME` (`00290`): the entry's **hard pages** rendered and read back, each against the
    /// text written from it — `readback.tsv` naming what the page says, what the text omits and what the text
    /// invents. The reader's goal, `Objectives.md` → *What "restored" means*, item 5: *"Every hard page is read
    /// back."* The name is not `--verify-entry`, which the integrity check already owns as `verify-`.
    pub read_back_entry: Option<String>,
    /// `--keypoints-entry NAME` (`00294`): the entry's **keypoint topics** — 50 to 100 subjects the book turns on,
    /// generated from the book's own text beyond the topics its index yields, each with the page range it belongs
    /// to, stored in the entry as `keypoints.json` and offered to the reader. The reader's item 10: *"To generate
    /// from 50 to 100 keypoint topics aside from the topics extracted from the index so the user can actually have
    /// insight about what to chat about when they need to dive deeper."*
    pub keypoints_entry: Option<String>,
    /// `--agreement-entry NAME` (`00296`): how much of the **original** reached the edition — **four** figures per page
    /// over the whole book: the whole page, the author's words with the book's repeated heads set aside, the digits and
    /// equations alone, and the **order** the information comes in, with the bar the edition has to clear written beside
    /// them. The reader's claim it measures: *"matching 100 % accuracy with the original."*
    pub agreement_entry: Option<String>,
    /// `--review-queue NAME | all` (`00302`, step 5): the reader's own review queue — the pages the pipeline was least
    /// sure of, **worst first, per book**, read off the entry's per-page confidence line and named with the chapter
    /// written from each. `00298` step 1: *"sort the queue below `00280`'s threshold worst first per book."* A review
    /// and not a gate, so it writes nothing.
    pub review_queue: Option<String>,
    /// `--assemble-entry NAME` (`00341`): the entry's chapters as **one book per rendering** — `book.adoc` and
    /// `book.md` at the entry root, the canonical side in `=` headings and the derived side in `#`, each artefact
    /// named where it enters the book so a reader's remark can point at one place. The reader's request,
    /// 2026-12-19: *"aggregated into one adoc file for the Science of Everyday.. ebook, and also an aggregated
    /// since markdown file for the llm."*
    pub assemble_entry: Option<String>,

    /// `--recut-entry NAME` (`00360`): an entry's own chapters cut again **in place**, over the structure its
    /// `map.yaml` already records. Re-deriving the structure does not reach the same chapters — measured on
    /// *Science of Everyday Things, Volume 2*: **31** chapters in the entry, **1** from the outline route on
    /// today's tree and **350** from the reference implementation — so the entry's own page ranges are the fact
    /// the writer is handed and the chapter names come back as the map carries them.
    pub recut_entry: Option<String>,

    /// `--describe-figures NAME` (`00376`): one line per cited picture — the figure's number and what the plate
    /// shows — cached beside the pictures it describes. The reader, 2026-12-21: *"the picture figure number + the
    /// description generated for that picture in ultra concise output … as if it is like metadata."*
    pub describe_figures: Option<String>,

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
[--summarize-entry DOC_NAME] [--polished-entry DOC_NAME] [--assemble-entry DOC_NAME] [--recut-entry DOC_NAME] \
[--chunk FILE] [--output DIR] \
[--assess-entry DOC_NAME] [--route-pages FILE] [--redraw-entry DOC_NAME] [--read-back-entry DOC_NAME] \
[--restore-entry DOC_NAME] [--describe-figures DOC_NAME] \
[--keypoints-entry DOC_NAME] [--agreement-entry DOC_NAME] [--review-queue DOC_NAME] \
[--estimate] [--phases] \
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
  --ocr                 Force OCR on low-text PDF pages (default: auto — OCR only when image-only pages are \
detected). The reader is oar-ocr 0.11, in process; DATA_CRUNCHER_OCR_ENGINE=tesseract reaches the C++ binary \
the earlier figures were taken with (00284)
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
(crates/summarize — one request per chapter, 300 s, no retry, no resume. Two of the reference script's four \
modes are not reproduced: --list-chunks and --from-map)
  --polished-entry DOC_NAME
                        Pass 1 editorial formatting on an entry the archive already holds, writing \
_Polished.md into it (crates/editorial)
  --assemble-entry DOC_NAME
                        Assemble an entry the archive already holds into one book per rendering — book.adoc and \
book.md at the entry root, each artefact named where it enters the book (00341)
  --recut-entry DOC_NAME
                        Cut an entry's own chapters again in place, over the structure its map.yaml already \
records (00360) — the reader's defects reach the edition without re-deriving where its chapters begin
  --assess-entry DOC_NAME
                        The reader's triage, step 1 (00326) — one row per chunk into assessment.tsv, and the \
well-formed ones copied into tmp_good_chunks/
  --route-pages FILE    Which leg reads which page, decided before anything is read (00326, round 3½), writing \
routes.tsv into --output or the project directory
  --redraw-entry DOC_NAME
                        The entry's own figures read with vision, and the ones that are a plot redrawn as vector \
graphics (00289), with figures.tsv naming what each picture turned out to be
  --read-back-entry DOC_NAME
                        The entry's hard pages rendered and read back against the text written from them (00290), \
writing readback.tsv — what the page says, what the text omits, what the text invents
  --restore-entry DOC_NAME
                        The entry's chapters repaired line by line against the book's own pages (00367), writing \
restore.tsv — one row per suspect line, naming the page, the rule and what came of it
  --layout-entry DOC_NAME
                        The entry's chapters formatted to the book's own look (00379), writing layout.tsv — one row
                        per chapter counting the marks closed, titles demoted, printer runs taken and paragraphs split
  --strip-entry DOC_NAME
                        The entry's chapters with the page furniture taken out (00378), writing furniture.tsv — one \
row per removed line, naming the line and the shape it was; run it before --restore-entry
  --spellcheck-entry DOC_NAME
  --spelling-entry DOC_NAME
    --wordlist [DIR]
                        Every dictionary source under a root collapsed into one flat word list (00381), written as \
wordlist.txt — one word per line. The default root is the project's dictionary/ folder
  --check-entry DOC_NAME
                        Every chapter counted against the base model (00380), writing check.tsv — one named row per \
shortfall, the chapter, its count and a line that shows it; run it after the legs that write
  --keypoints-entry DOC_NAME
                        The entry's keypoint topics — 50 to 100 subjects the book turns on (00294), each with the \
page range it belongs to, stored in the entry as keypoints.json
  --agreement-entry DOC_NAME
                        How much of the original reached the edition — four figures per page (00296). The flag \
runs; its task is POSTPONED, stopped by the reader 2026-12-19, so the figures are not yet a bar the edition clears
  --review-queue DOC_NAME
                        The pages the pipeline was least sure of, worst first per book (00302, step 5), named with \
the chapter written from each. A review and not a gate, so it writes nothing. DOC_NAME or 'all'
  --chunk FILE          Chunk one document by its own structure without archiving it \
(crates/chunk — the document's own outline and headings; writes map.yaml and chunks/ into --output)
  --output DIR          The second target for --summarize-entry and --polished-entry, or the output \
directory for --chunk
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
  crunch --assemble-entry document_name        # One book per rendering, for the reader to revise
  crunch --recut-entry document_name           # Cut the entry's own chapters again over its own map
  crunch --assess-entry document_name          # The reader's triage, one row per chunk
  crunch --route-pages input/document.pdf      # Which leg reads which page, before anything is read
  crunch --redraw-entry document_name          # The figures read with vision, the plots redrawn
  crunch --read-back-entry document_name       # The hard pages read back against the text
  crunch --restore-entry document_name         # Every suspect line repaired against the page it came from
  crunch --keypoints-entry document_name       # The subjects the book turns on
  crunch --review-queue all                    # The least certain pages, worst first, per book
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
    ("--redraw-entry", "redraw_entry"),
    ("--restore-entry", "restore_entry"),
    ("--strip-entry", "strip_entry"),
    ("--layout-entry", "layout_entry"),
    ("--check-entry", "check_entry"),
    ("--wordlist", "wordlist"),
    ("--spellcheck-entry", "spellcheck_entry"),
    ("--spelling-entry", "spelling_entry"),
    ("--read-back-entry", "read_back_entry"),
    ("--keypoints-entry", "keypoints_entry"),
    ("--agreement-entry", "agreement_entry"),
    ("--review-queue", "review_queue"),
    ("--assemble-entry", "assemble_entry"),
    ("--recut-entry", "recut_entry"),
    ("--describe-figures", "describe_figures"),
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
        "redraw_entry" => arguments.redraw_entry = Some(value.to_string()),
        "restore_entry" => arguments.restore_entry = Some(value.to_string()),
        "strip_entry" => arguments.strip_entry = Some(value.to_string()),
        "layout_entry" => arguments.layout_entry = Some(value.to_string()),
        "check_entry" => arguments.check_entry = Some(value.to_string()),
        "wordlist" => arguments.wordlist = Some(value.to_string()),
        "spellcheck_entry" => arguments.spellcheck_entry = Some(value.to_string()),
        "spelling_entry" => arguments.spelling_entry = Some(value.to_string()),
        "read_back_entry" => arguments.read_back_entry = Some(value.to_string()),
        "keypoints_entry" => arguments.keypoints_entry = Some(value.to_string()),
        "agreement_entry" => arguments.agreement_entry = Some(value.to_string()),
        "review_queue" => arguments.review_queue = Some(value.to_string()),
        "assemble_entry" => arguments.assemble_entry = Some(value.to_string()),
        "recut_entry" => arguments.recut_entry = Some(value.to_string()),
        "describe_figures" => arguments.describe_figures = Some(value.to_string()),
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
        // `--redraw-entry` (`00289`) takes an **entry name** and not a document, like `--assess-entry`.
        let redrawn = parse(&owned(&["--redraw-entry", "an_entry"])).arguments.expect("parses");
        assert_eq!(redrawn.redraw_entry.as_deref(), Some("an_entry"));
        assert_eq!(parse(&owned(&["--redraw-entry"])).exit_code, 2, "the flag takes an entry");
        // `--read-back-entry` (`00290`) is the page leg's own: an entry name, like the two above it.
        let read_back = parse(&owned(&["--read-back-entry", "an_entry"])).arguments.expect("parses");
        assert_eq!(read_back.read_back_entry.as_deref(), Some("an_entry"));
        assert_eq!(parse(&owned(&["--read-back-entry"])).exit_code, 2, "the flag takes an entry");
        // `--keypoints-entry` (`00294`) is the keypoint leg's own: an entry name, like the three above it.
        let keypoints = parse(&owned(&["--keypoints-entry", "an_entry"])).arguments.expect("parses");
        assert_eq!(keypoints.keypoints_entry.as_deref(), Some("an_entry"));
        assert_eq!(parse(&owned(&["--keypoints-entry"])).exit_code, 2, "the flag takes an entry");
        // `--review-queue` (`00302`, step 5) takes an entry name **or `all`**, the way `--build-index` does, because
        // the reader's review runs over the library and not over one book.
        let queued = parse(&owned(&["--review-queue", "all"])).arguments.expect("parses");
        assert_eq!(queued.review_queue.as_deref(), Some("all"));
        assert_eq!(parse(&owned(&["--review-queue"])).exit_code, 2, "the flag takes an entry or `all`");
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