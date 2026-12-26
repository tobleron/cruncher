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
//! `_python_scripts/chat/cli.py`'s command line. One binary now carries both scripts' surfaces, and the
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
    /// (`_python_scripts/summarizing/summarize.py <archive_dir>`), with `--output` for a second target.
    pub summarize_entry: Option<String>,
    /// `--polished-entry NAME`: Pass 1 over an entry already archived
    /// (`_python_scripts/processing/editorial.py <archive_dir>`), with `--output` for the target.
    pub polished_entry: Option<String>,
    /// `--chunk FILE`: the standalone chunker over one document
    /// (`_python_scripts/chunking/toc_chunker.py <file>`), with `--output` for the target. The file is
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
    /// `--suspicion-entry NAME | all` (`00400`): the entry's **finished edition**, scanned for what looks wrong — a
    /// glossary written inside a prose sentence, and a stray mark in front of a caption. `suspicion.tsv` names the
    /// line, the shape and the heading the line sits under. **It reads `book.adoc` and changes nothing**, because the
    /// reader, 2026-12-24: *"the role of the model vision pass is to verify if the suspicion is correct that there is
    /// a problem, NOT to verify that the exact look and layout of the original PDF page must match the output."*
    pub suspicion_entry: Option<String>,
    /// `--confirm-entry NAME` (`00400`, step 2): **one vision pass per shape, not per flag**, so the cost is bounded by
    /// the shapes the scan raised and not by the places it found. `confirmations.tsv` carries what the page prints at
    /// the flagged place and whether it carries the suspected defect. The reader's cost rule, 2026-12-24: *"on the first
    /// confirmed suspicion on the model vision pass a solution is attempted and when the new modified rules applied no
    /// longer produce the defect then the heuristic will not trigger and more suspicions will be resolved so we will
    /// need less vision model passes."*
    pub confirm_entry: Option<String>,
    /// `--edition-entry NAME | all` (`00409`): the entry's **finished edition**, read for its shape — the reader's
    /// four families, 2026-12-25: *"mid-sentence cut-offs, wrong hyphens, wrong page geometry or wrong element places
    /// … normal editorial heuristics + vision capability in case the heuristics were not able to detect."* The rules
    /// are `editorial::edition_shape`'s, and `edition.tsv` names the line, the shape and the heading it sits under.
    /// **It reads `book.adoc` and changes nothing** — the vision pass behind it confirms a suspicion.
    pub edition_entry: Option<String>,
    /// `--word-splits NAME` (`00403`, step 4): **one batched pass over the pairs the cut left open**. The cut scores
    /// every break — the page first, then the dictionaries — and writes the pairs it could not settle to
    /// `data/output/word-splits.json`, each with both of its pages; this leg cuts the two pages, tiles them with a
    /// label on each, and asks the reader's own question: *"you do not ask if the word is whole or not, you ask if it
    /// is cut because of a column or because they are two words."*
    pub word_splits: Option<String>,
    /// `--trace-entry NAME` (`00400`, step 3): **the source of a confirmed defect** — the page's own lines at the place
    /// beside the edition's line, and the rules the entry's own reports recorded for that chapter. `trace.tsv` carries
    /// both. The reader, 2026-12-24: *"the source of the problem is traced by looking at the very first text extracted
    /// by the padlock/yolo models of that region, see how the rules applied produced that final format."* **It runs no
    /// model**, so the rule change is made against a measurement and not against taste.
    pub trace_entry: Option<String>,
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
    /// `--element-confidence NAME` (`00397`, step 4): **one confidence figure per element over an entry**, over the
    /// **20** elements and the **5** classes of the look — **25** scopes. `element-confidence.tsv` carries both readings
    /// beside each other, the element's own evidence against the book's pages and the layout model's own score for the
    /// regions labelled for it, with the lower of the two as the figure. The reader, 2026-12-23: *"The confidence level
    /// is what will decide that for professional work."* **Gate B reads this file**, so the figure is a number and not
    /// a claim, and a gate that opens means the model pass runs rather than being offered.
    pub element_confidence: Option<String>,
    /// `--element-pass NAME` (`00398`, steps 3 and 4): **the model pass on a crop of the exact place**, one request per
    /// place. The reader, 2026-12-23: *"automatic when gate opens but it should be done in a smart way like cropping
    /// the exact place where the problem occured"* — so the crop is cut where the element's own detector fired and
    /// **not** from the page holding it, which `00367` measured returning **5** for a page's **5.52**. The row carries
    /// which gate opened, **whether the box came from a region or from the fallback**, and the mark of the fallback,
    /// because a place read from a wrong box has to be visible and not silent. `--read-pages` narrows the run and
    /// costs it; with none named the set is the entry's own hard pages, the same set `--read-back-entry` reads.
    pub element_pass: Option<String>,
    /// `--wordlist [DIR]` (`00381`): **every dictionary source under a root collapsed into one flat word list** — the
    /// reader's 2026-12-21 question, *"Will you aggregate them all into a single json or what?"* The list is one word
    /// per line, built from every source under a `refined_output_json` folder, so the spelling check reads a list and
    /// never the 5.4 GB of source JSON. The default root is the project's own `data/dictionary/`.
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
    /// invents. The reader's goal, `docs/Objectives.md` → *What "restored" means*, item 5: *"Every hard page is read
    /// back."* The name is not `--verify-entry`, which the integrity check already owns as `verify-`.
    pub read_back_entry: Option<String>,
    /// `--read-pages 9,143,201` (`00399`): narrows `--read-back-entry` to **named pages** instead of the entry's own
    /// confidence set. The reader's answer 13 bound a vision pass to the unexplained part only, and the unexplained
    /// part is named by measurement — so the leg reads the pages it was pointed at and no others.
    pub read_pages: Vec<u32>,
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
    /// `--publish-entry NAME` (`00368`): the assembled book as **an ebook and a printed edition**, both generated from
    /// the one assembly and with no external engine — `book.epub` and `book.pdf` at the entry root. The run assembles
    /// rather than reading `--assemble-entry`'s files, so the artefacts cannot come from two assemblies that disagree.
    pub publish_entry: Option<String>,
    /// `--title-gap NAME` (`00399`): **the canonical edition against the source**, chapter by chapter. The reader,
    /// 2026-12-24: *"Asciidoc being the canonical format DO NOT compare it with markdown AT ALL, compare asciidoc
    /// directly with the pdfium output, and if the pdfium output is not clear, take a screenshot of the PDF page and
    /// run it with model vision pass"* … *"Make this the default behaviour"* — the reason being the grain, since the
    /// markdown is cut into **1 305** topic files where the canonical copy carries **31** chapters. The entry's own
    /// archived original is read through Pdfium and the layout model, and what the page prints is compared against
    /// what the copy marks, in **both directions**, because the direction is the finding. A page the read answered
    /// nothing for is named, and the vision pass runs on it.
    pub title_gap: Option<String>,

    /// `--recut-entry NAME` (`00360`): an entry's own chapters cut again **in place**, over the structure its
    /// `map.yaml` already records. Re-deriving the structure does not reach the same chapters — measured on
    /// *Science of Everyday Things, Volume 2*: **31** chapters in the entry, **1** from the outline route on
    /// today's tree and **350** from the reference implementation — so the entry's own page ranges are the fact
    /// the writer is handed and the chapter names come back as the map carries them.
    pub recut_entry: Option<String>,

    /// `--replate-entry NAME` (`00411`): an entry's own plates re-cut from its archived original, written back into
    /// `figures/`. The picture leg runs on masters and `00404` took them out, so an entry holding only renditions has
    /// nothing for it to run on — measured on *A Selection of Poetry by Rumi*, `--assemble-entry` ran in **0.99 s**
    /// and printed no picture line, because **0** of its members is a master.
    pub replate_entry: Option<String>,

    /// `--repair-entry NAME` (`00347`, carried by `00361` step 1): an entry's archived original **with a text
    /// layer laid over its own pages** — `repaired.pdf` at the entry root. The reader, 2026-12-19, asked what the
    /// "pdf form" of a restoration is and chose **"A repaired PDF"**: *"the original pages with a clean text
    /// layer, so the book reads, searches and prints as a PDF."* It is **not** the published edition, which `00295`
    /// and `00305` lay **out** from the canonical AsciiDoc; this keeps the reader's own pages, so a two-column page
    /// stays two-column and a figure stays where the author put it. The layer is written in **invisible rendering
    /// mode** at the line each word came from, so the scan is searched and copied and nothing prints over it.
    pub repair_entry: Option<String>,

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
    /// A leading `chat`: `_python_scripts/chat/cli.py`'s command line, parsed by `crate::chat_args`.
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
[--summarize-entry DOC_NAME] [--polished-entry DOC_NAME] [--assemble-entry DOC_NAME] [--publish-entry DOC_NAME] \
[--title-gap DOC_NAME] [--recut-entry DOC_NAME] [--replate-entry DOC_NAME] [--repair-entry DOC_NAME] \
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
data/archive/_superseded (combine with --dry-run to preview)
  --prune-superseded    Remove data/archive/_superseded/<checksum> buckets whose checksum still has a \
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
  --publish-entry DOC_NAME
                        The assembled book as an ebook and a printed edition — book.epub and book.pdf at the entry \
root, both generated from the one assembly with no external engine (00368)
  --title-gap DOC_NAME
                        The canonical edition against the source, chapter by chapter — what the page prints and what the copy marks \
(00399) — the reader's rule, 2026-12-24: errors are found deterministically and the vision pass is a discovery aid \
and not the method
  --recut-entry DOC_NAME
                        Cut an entry's own chapters again in place, over the structure its map.yaml already \
records (00360) — the reader's defects reach the edition without re-deriving where its chapters begin
  --replate-entry DOC_NAME
                        An entry's own plates re-cut from its archived original, back into figures/ (00411) — the \
picture leg runs on masters and 00404 took them out, so an entry holding only renditions has none to run on
  --repair-entry DOC_NAME
                        The entry's archived original with a text layer laid over its own pages — repaired.pdf at the \
entry root (00347, 00361 step 1). The reader's own choice of \"A repaired PDF\": the pages are the scan, the layer is \
invisible, and a page the scan carries no text for is laid from the margin and counted as derived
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
  --read-pages PAGES
                        Which pages a page-narrowed leg reads, by number (00399) — a comma-separated list. The \
entry's own score is not consulted, so the pass covers only what was named. Read by --read-back-entry and \
--element-pass (00398)
  --restore-entry DOC_NAME
                        The entry's chapters repaired line by line against the book's own pages (00367), writing \
restore.tsv — one row per suspect line, naming the page, the rule and what came of it
  --layout-entry DOC_NAME
                        The entry's chapters formatted to the book's own look (00379), writing layout.tsv — one row
                        per chapter counting the marks closed, titles demoted, printer runs taken and paragraphs split
  --strip-entry DOC_NAME
                        The entry's chapters with the page furniture taken out (00378), writing furniture.tsv — one \
row per removed line, naming the line and the shape it was; run it before --restore-entry
  --suspicion-entry DOC_NAME
                        The entry's finished edition scanned for what looks wrong (00400), writing suspicion.tsv — \
one row per flagged line, naming the line, the shape and the heading it sits under; run it after --assemble-entry
  --confirm-entry DOC_NAME
                        One vision pass per shape over the flagged places (00400, step 2), writing confirmations.tsv — \
what the page prints at the place and whether it carries the suspected defect. The cost is bounded by the shapes: \
72 flags over 2 shapes is 2 passes and 2 rule changes, not 72
  --edition-entry DOC_NAME
                        The entry's finished edition read for its shape (00409), writing edition.tsv — one row per \
flagged place, naming the line, the shape and the heading it sits under. 23 shapes over the reader's four families and \
the elements a polished ebook carries: headings, lists, tables, figures, geometry and layout, proper formatting. It \
reads book.adoc and changes nothing
  --trace-entry DOC_NAME
                        The source of a confirmed defect (00400, step 3), writing trace.tsv — the page's own lines at \
the place beside the edition's line, and the rules the entry's own reports recorded. It runs no model
  --word-splits DOC_NAME
                        One batched pass over the word pairs the cut left open (00403, step 4). The two pages of each \
pair are cropped, labelled and stacked into one picture, and the reader's question is asked once: is the break inside \
one word, or are the two halves two words. Run it after --recut-entry, which writes the pairs
  --spellcheck-entry DOC_NAME
  --spelling-entry DOC_NAME
    --wordlist [DIR]
                        Every dictionary source under a root collapsed into one flat word list (00381), written as \
wordlist.txt — one word per line. The default root is the project's data/dictionary/ folder
  --check-entry DOC_NAME
                        Every chapter counted against the base model (00380), writing check.tsv — one named row per \
shortfall, the chapter, its count and a line that shows it; run it after the legs that write
  --element-confidence DOC_NAME
                        One confidence figure per element over an entry (00397), writing element-confidence.tsv — both \
readings beside each other and the lower of the two as the figure, over 25 scopes; Gate B reads it
  --element-pass DOC_NAME
                        The model pass on a crop of the exact place (00398), one request per place, writing \
element-pass.tsv — which gate opened, whether the box came from a region or the fallback, and the mark of the fallback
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
(crates/chunk — the document's own outline and headings; writes map.yaml and chunks_adoc/ into --output)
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
  crunch data/input/document.pdf                    # Process a PDF (summaries on by default)
  crunch data/input/document.pdf --no-summarize     # Skip LLM summaries
  crunch data/input/document.pdf --force            # Force re-process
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
  crunch --publish-entry document_name         # The ebook and the printed edition, from the one assembly
  crunch --title-gap document_name            # The canonical edition against the source, counted by kind
  crunch --recut-entry document_name           # Cut the entry's own chapters again over its own map
  crunch --replate-entry document_name          # The entry's plates re-cut from its archived original
  crunch --repair-entry document_name           # The scan, with a text layer over its own pages
  crunch --assess-entry document_name          # The reader's triage, one row per chunk
  crunch --route-pages data/input/document.pdf      # Which leg reads which page, before anything is read
  crunch --redraw-entry document_name          # The figures read with vision, the plots redrawn
  crunch --read-back-entry document_name       # The hard pages read back against the text
  crunch --read-back-entry document_name --read-pages 9,143   # Only the pages named
  crunch --element-pass document_name         # The model pass on a crop of the exact place, per element
  crunch --element-pass document_name --read-pages 9   # Only the pages named, and the cost of one pass
  crunch --restore-entry document_name         # Every suspect line repaired against the page it came from
  crunch --keypoints-entry document_name       # The subjects the book turns on
  crunch --review-queue all                    # The least certain pages, worst first, per book
  crunch --chunk data/input/document.pdf --output chunks_adoc/   # Chunk one document, write nothing to the archive
  crunch --process-dir data/input/                  # Process all files in directory
  crunch --process-dir data/input/ --jobs 2         # Same, two workers at a time
  crunch --process-dir data/input/ --dry-run        # Preview, write nothing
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
    ("--suspicion-entry", "suspicion_entry"),
    ("--edition-entry", "edition_entry"),
    ("--confirm-entry", "confirm_entry"),
    ("--trace-entry", "trace_entry"),
    ("--word-splits", "word_splits"),
    ("--layout-entry", "layout_entry"),
    ("--check-entry", "check_entry"),
    ("--element-confidence", "element_confidence"),
    ("--element-pass", "element_pass"),
    ("--wordlist", "wordlist"),
    ("--spellcheck-entry", "spellcheck_entry"),
    ("--spelling-entry", "spelling_entry"),
    ("--read-back-entry", "read_back_entry"),
    ("--read-pages", "read_pages"),
    ("--keypoints-entry", "keypoints_entry"),
    ("--agreement-entry", "agreement_entry"),
    ("--review-queue", "review_queue"),
    ("--assemble-entry", "assemble_entry"),
    ("--publish-entry", "publish_entry"),
    ("--title-gap", "title_gap"),
    ("--recut-entry", "recut_entry"),
    ("--replate-entry", "replate_entry"),
    ("--repair-entry", "repair_entry"),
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

/// **A comma-separated list of page numbers**, sorted and deduplicated.
///
/// **A blank entry is skipped rather than an error**, so a trailing comma does not fail a run, and a value that is not
/// a number is skipped too — the run then reports the pages it read, and an empty result reads as no pages named
/// rather than as a crash. The ordering is the caller's to lose: [`crate::commands::read_back`] reads the set in
/// writing order, and a sorted list is the same set in the order a reader writes it down.
fn split_pages(value: &str) -> Vec<u32> {
    let mut pages: Vec<u32> = value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u32>().ok())
        .collect();

    pages.sort_unstable();
    pages.dedup();
    pages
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
        "suspicion_entry" => arguments.suspicion_entry = Some(value.to_string()),
        "edition_entry" => arguments.edition_entry = Some(value.to_string()),
        "confirm_entry" => arguments.confirm_entry = Some(value.to_string()),
        "trace_entry" => arguments.trace_entry = Some(value.to_string()),
        "word_splits" => arguments.word_splits = Some(value.to_string()),
        "layout_entry" => arguments.layout_entry = Some(value.to_string()),
        "check_entry" => arguments.check_entry = Some(value.to_string()),
        "element_confidence" => arguments.element_confidence = Some(value.to_string()),
        "element_pass" => arguments.element_pass = Some(value.to_string()),
        "wordlist" => arguments.wordlist = Some(value.to_string()),
        "spellcheck_entry" => arguments.spellcheck_entry = Some(value.to_string()),
        "spelling_entry" => arguments.spelling_entry = Some(value.to_string()),
        "read_back_entry" => arguments.read_back_entry = Some(value.to_string()),
        "read_pages" => arguments.read_pages = split_pages(value),
        "keypoints_entry" => arguments.keypoints_entry = Some(value.to_string()),
        "agreement_entry" => arguments.agreement_entry = Some(value.to_string()),
        "review_queue" => arguments.review_queue = Some(value.to_string()),
        "assemble_entry" => arguments.assemble_entry = Some(value.to_string()),
        "publish_entry" => arguments.publish_entry = Some(value.to_string()),
        "title_gap" => arguments.title_gap = Some(value.to_string()),
        "recut_entry" => arguments.recut_entry = Some(value.to_string()),
        "replate_entry" => arguments.replate_entry = Some(value.to_string()),
        "repair_entry" => arguments.repair_entry = Some(value.to_string()),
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
        let arguments = parse(&owned(&["data/input/document.pdf", "--no-summarize"])).arguments.expect("parses");
        assert_eq!(arguments.input_file.as_deref(), Some("data/input/document.pdf"));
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
        let arguments = parse(&owned(&["--chunk", "data/input/book.pdf", "--output", "out/", "--verbose"]))
            .arguments
            .expect("parses");
        assert_eq!(arguments.chunk.as_deref(), Some("data/input/book.pdf"));
        assert_eq!(arguments.output.as_deref(), Some(Path::new("out/")));
        assert!(arguments.verbose);
        assert_eq!(parse(&owned(&["--chunk"])).exit_code, 2, "the flag takes a file");
        let routed = parse(&owned(&["--route-pages", "data/input/book.pdf", "--output", "out/"])).arguments.expect("parses");
        assert_eq!(routed.route_pages.as_deref(), Some("data/input/book.pdf"));
        assert_eq!(parse(&owned(&["--route-pages"])).exit_code, 2, "the flag takes a file");
        // `--confirm-entry` (`00400`, step 2) takes an entry name and runs one pass per shape, so the name is the
        // entry's own and not a page's — the page comes off the chapter the flag was raised in.
        let confirmed = parse(&owned(&["--confirm-entry", "an_entry"])).arguments.expect("parses");
        assert_eq!(confirmed.confirm_entry.as_deref(), Some("an_entry"));
        assert_eq!(parse(&owned(&["--confirm-entry"])).exit_code, 2, "the flag takes an entry");
        // `--trace-entry` (`00400`, step 3) takes an entry name and runs no model, so its name is the entry's own.
        let traced = parse(&owned(&["--trace-entry", "an_entry"])).arguments.expect("parses");
        assert_eq!(traced.trace_entry.as_deref(), Some("an_entry"));
        assert_eq!(parse(&owned(&["--trace-entry"])).exit_code, 2, "the flag takes an entry");
        // `--redraw-entry` (`00289`) takes an **entry name** and not a document, like `--assess-entry`.
        let redrawn = parse(&owned(&["--redraw-entry", "an_entry"])).arguments.expect("parses");
        assert_eq!(redrawn.redraw_entry.as_deref(), Some("an_entry"));
        assert_eq!(parse(&owned(&["--redraw-entry"])).exit_code, 2, "the flag takes an entry");
        // `--read-back-entry` (`00290`) is the page leg's own: an entry name, like the two above it.
        let read_back = parse(&owned(&["--read-back-entry", "an_entry"])).arguments.expect("parses");
        assert_eq!(read_back.read_back_entry.as_deref(), Some("an_entry"));
        assert_eq!(parse(&owned(&["--read-back-entry"])).exit_code, 2, "the flag takes an entry");
        // `--read-pages` (`00399`) narrows that leg to named pages, so the set is the caller's own list.
        let named = parse(&owned(&["--read-back-entry", "an_entry", "--read-pages", "143,9,9,  "])).arguments
            .expect("parses");
        assert_eq!(named.read_pages, vec![9, 143], "sorted, deduplicated, blanks skipped");
        assert!(
            parse(&owned(&["--read-back-entry", "an_entry", "--read-pages", "not,a,number"]))
                .arguments
                .expect("parses")
                .read_pages
                .is_empty(),
            "a value that is not a page names nothing rather than failing the run"
        );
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
        let arguments = parse(&owned(&["data/input/book.pdf", "--estimate"])).arguments.expect("parses");
        assert!(arguments.estimate, "--estimate is a flag on the document");
        let arguments = parse(&owned(&["--estimate"])).arguments.expect("parses");
        assert!(arguments.estimate);
        let arguments = parse(&owned(&["data/input/book.pdf", "--phases"])).arguments.expect("parses");
        assert!(arguments.phases, "--phases is a flag on the document");
        // `--run` takes the document from the positional, as `--phases` and `--estimate` do, and `--output`
        // names its work directory — so the two flags parse together and neither eats the other's value.
        let arguments = parse(&owned(&["data/input/book.pdf", "--run", "--output", "/tmp/job"])).arguments.expect("parses");
        assert!(arguments.run, "--run is a flag on the document");
        assert_eq!(arguments.output, Some(PathBuf::from("/tmp/job")), "--output names the work directory");
        let arguments = parse(&owned(&["--run"])).arguments.expect("parses");
        assert!(arguments.run);
        assert_eq!(arguments.input_file, None, "--run with no document is a parse, and the command reports it");
        // `--floor` takes no document (`00281`): the floor is a fact about the install, so it parses
        // with and without a positional and the command ignores whichever is there.
        assert!(parse(&owned(&["--floor"])).arguments.expect("parses").floor);
        assert!(parse(&owned(&["data/input/book.pdf", "--floor"])).arguments.expect("parses").floor);
                let arguments = parse(&owned(&["--jobs", "2", "--summarize-timeout", "300"])).arguments.expect("parses");
        assert_eq!(arguments.jobs, Some(2));
        assert_eq!(arguments.summarize_timeout, Some(300));
    }
}