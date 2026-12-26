# CRUNCHER

Document processing pipeline: extract, chunk, archive, summarize, and chat with documents.

## Purpose

**`docs/Objectives.md` is the statement of what this project is for** — read it first, and work to it. In short: Cruncher **restores trust between the user and the AI in document processing**, because most PDFs are bad and every tool today reads only *what remains* of one. So the document is restored to a perfect form **before** anything is done with it, and the user chats with that restored edition — retrieved with its exact page, free and local, and the cost is the time the restoration takes.

**The tie-break when a change could be made either way is the one that serves accuracy for the reader**, and the reason is written down — in `docs/UI_Preferences.md` for anything visual, in the task file for anything else.

Convert raw documents (PDF, DOCX, etc.) into structured, searchable chunks with a full archive lifecycle. Each document is processed once, archived with its checksum, and made available for targeted AI-assisted Q&A.

**The pipeline is Rust, end to end** (tasks `00244`, `00249`): `crates/` carries every stage and `crates/cli` builds the `crunch` binary that the wrapper script, the web app and the tests all call. The PDF engine is Pdfium in `crates/extract` and the default; `_python_scripts/` holds the Python implementation as the reference the parity jobs compare against, reached by `DATA_CRUNCHER_EXTRACTION_ENGINE=python`. The service is **not in the production pipeline** — the reader, 2026-12-15: *"this was an initial development measure before we made sure that pdfium is working as good as the python alternative"* — and task `00282` took the automatic fall into it out, so a machine with no Pdfium bound is told which variable would have prevented it instead of quietly running the reference.

## Folder Structure

**The tree has one home per kind** (task `00395`, the reader, 2026-12-23: *"One data folder, one home per kind"*). The top level holds the build files and the documents an agent opens before working — `AGENTS.md`, `README.md`, `VERSION` — and nothing else; **8** tracked files at depth 1. Every other kind has a folder, so a fresh session can name where a thing lives without searching.

- **`.tmp/`** — Ignored scratch storage for files moved out of the visible project folders. Nothing there is product source.
- **`data/`** — One folder for everything the pipeline consumes or produces, one sub-folder per kind. Nothing produced sits at the top level.
- **data/input/** — Place raw documents here. Supported: PDF, DOCX, TXT, HTML, EPUB. `data/input/_non_english/` holds the two Arabic books, outside the English rule (task `00252`).
- **data/assets/** — The two README logos, `logo2-dark.svg` and `logo2-light.svg`, and **`label-sans.ttf`** (**19 436** bytes, the sans-serif the reader's own interface renders its mathematics with) which `crates/extract/src/engine/tiles.rs` draws the page labels on a split-word crop with (task `00403`). The only reader of the two logos is `README.md`.
- **data/sample-chunks/** — The chunking route over three books, chunked under the reader's rules so the route can be compared by eye. Its own README carries the figures.
- **data/dictionary/** — The word lists the spelling leg reads (task `00381`; `--wordlist [DIR]`, whose default root is this folder). A reference asset, not source: **125.7 MiB** of JSON against the flat list the check reads.
- **data/output/** — Final results: summaries, indexes, chat-ready structures. Derived reports (`data/output/*.json`, `data/output/quality/`) are gitignored; the capture set is not here — it lives in `tests/fixtures/` (task `00251`, Fix 2).
- **data/archive/** — Serial archive of all previously processed documents. Never re-process if the same file (by checksum) exists here.
- **data/archive/_templates/** — Template files for new archive entries.
- **data/archive/_superseded/** — Entries a forced reprocess or `--cleanup-superseded` replaced: `<checksum>/<timestamp>/<entry_name>/` with a `supersession.json`. Local rollback store, gitignored, pruned rather than versioned (see `README.md` → *Superseded archive entries*); prune it with `crunch --prune-superseded` (task 00114) — buckets with no live counterpart are kept.
- **data/archive/_ui_legacy/** — Snapshot of the old single-file web UI (`page_legacy_2026-12-11.html` + pattern catalogue in its README). Not a document entry; in `NON_LIVE_ARCHIVE_DIRS` so listings skip it. Study material for `ui/`.
- **crates/** — The pipeline, in Rust (task `00244`): one crate per stage — **twelve**: `extract`, `chunk`, `archive`, `search`, `summarize`, `editorial`, `chat`, `llm`, `cli`, and the three the folder also carries, `ocr`, `phases` and `publish` — in a workspace at the repository root with the lint set at its root (`Cargo.toml`), which states why each of the last three has a crate. `crates/cli` is the `crunch` binary every command, the web app and the tests call; `ui/` is a second, separate workspace.
- **`legacy/`** — **Gone**, on the reader's call of 2026-12-23 (*"Remove it outright"*, task `00395`). It held one folder, the retired Python web app — **3** files, **3 293** lines, `webserver.py` and its single-file page — and nothing ran it: every citation was a comment or a docstring, and the two helpers the product needed were already extracted into `_python_scripts/web_docs.py` (task `00234`). The **earlier** page and its pattern catalogue stay in `data/archive/_ui_legacy/`; the removed copy is recoverable from `pre-recut-history`.
- **`_python_scripts/`** — Every Python file the project runs, in one folder (task `00395`; the reader, 2026-12-23: *"python scripts produced by the AI agent for doing work should be under _python_scripts and AGENTS.md should have an instruction to keep agent generated python scripts there so as to be tidy and not pollute root"*). The split between the two kinds it carries is **inside** the folder and not across the tree:
  - **The reference implementation**, moved here by task `00244`: `processing/`, `chunking/`, `summarizing/`, `chat/`, `archive/`, plus `utils.py`, `web_docs.py` and `extract_service.py` — **25** files. Nothing in the product runs it; it is the reference the parity jobs compare against (`crates/*/tests/*parity.rs` invoke it with the venv Python and compare artefacts byte for byte) and the subject of the Python unit suite in `tests/`. It keeps its namespace-package layout — no `__init__.py`, reached by `sys.path` insertion — so `_python_scripts/` on the path makes `chat.chat` importable.
  - **The operational scripts**, **27** files in four homes, wrappers included, and no pipeline stage among them (re-measured 2026-12-27 by recurring `00006` step 6, which found the figure this used to name — **12** — counted the root only while naming three files that live in folders, so both the number and the list were short of the tree). **12** sit at the root, **12** under `quality/`, **2** under `maintenance/`, **1** under `sounds/`. The ones a rule attaches to: `crunche.sh` wraps the `crunch` binary; `setup.sh` builds the venv; `check_frontend.py` is CI's stylesheet check; `quality/evaluate_pdf_structure.py` is the read-only structure diagnostic (task `00246`) and `quality/` carries the eleven further sheets and variant probes beside it; `publish_github.py` publishes the mirror snapshot (recurring `00009`); `notify_telegram.py`, `watch_telegram.sh` and `telegram_media.py` are the three ends of the reader's Telegram — the push, the watch and the media download, and *The reader is on Telegram* below owns when a session runs them; `run_book.py` is the temporary end-to-end run over a hard book (task `00253`). `sounds/make_clip_sounds.py` generates the UI's clip sounds (the two sound READMEs name it as their generator); `maintenance/repack_done.py` repacks `tasks/02_Done/` at a round close (recurring `00005`) and `maintenance/recurring_check.py` prints every recurring row at a session start (recurring `00010`'s gate aside — it runs the check, not the round) — `maintenance/`, not `tasks/`, so the script's folder and the task folder stop colliding (task `00251`, Fix 5). The rest are probes and one-off scripts: `probe_yolo_output.py`, `realesrgan_onnx.py`, `rename_chunk_folders.py`, `recut_paths.py`.
  - **A script a session writes goes here**, not at the root. `_python_scripts/recut_paths.py` is the re-cut's own citation pass, kept because the moves are repeatable with it.
- **ui/** — The web interface (the product): Axum (Rust) backend relaying `/v1/*` from a local llama-server + Svelte 5/Vite frontend (llama.cpp-style design, sidebar right, port 8090; `PORT`/`LLAMA_BASE_URL` overrides). `target/` and `frontend/node_modules/` are gitignored, `static/` ships the pre-built frontend. Hot-reload dev server: `cd ui/frontend && npm run dev` on :5173 (proxies `/api` to :8090).
- **tests/** — The Python suites, and `tests/fixtures/oracle/` — the Phase 0 capture set the parity jobs diff against (task `00244`, relocated by task `00251`, Fix 2; 68 tracked files, the 286 MB bulk gitignored). `tests/e2e/` drives the **Rust binary** (`resolve_crunch()` in `e2e_helpers.py`, the same override `crunche.sh` and `ui/src/pipeline.rs` honour, so a missing build fails loudly instead of falling back to the retired `crunch.py`); the rest test the reference implementation and the operational scripts, both under `_python_scripts/`. The Rust side has its own suites in `crates/*/tests/`.
- **`docs/`** — Every document that is not a build file and not one of the three at the root: `GLOSSARY.md` (the project's vocabulary, one line per term pointing at the implementing file), `adr/` (recorded architecture decisions, currently the compressed-archive format — read before changing the archive layout), `Objectives.md`, `CHANGELOG.md`, `UI_Preferences.md` (the canonical record of UI decisions), `CRUNCHER_REQUIREMENTS.txt` (the requirements an agent works to), `base_book_rules.md` and its machine table, `Plan.md`, and `config_preserve_terms.example.txt`, the example beside `DATA_CRUNCHER_PRESERVE_TERMS` — which moved here with the rest, reversing the ruling that left it at the root (task `00251`, finding 6, superseded by `00395`).
- **`graphify-out/`** — The code graph, **49 MB** at **9 097 nodes** (re-measured 2026-12-27; the **22 MB** it used to name is stale and `00006` step 6 is the rule that caught it), rebuildable and gitignored: `graphify update . --force --no-cluster` then `graphify cluster-only . --no-label --no-viz` (recurring `00010`). `.graphifyignore` beside it **is** tracked, and both stay at the root because the tool resolves them from there.
- **portable_tools/** — Self-contained virtual environment with all dependencies.
- **`.crush/`** — another tool's state, not this project's: the Charm `crush` agent CLI wrote its SQLite session store (`crush.db`), its log and its captured shell output here when it was run in this directory (2026-12-03). Nothing in `crates/`, `ui/` or `_python_scripts/` reads or writes it, and its own `.gitignore` (`*`) keeps it out of the repository. Not a document entry — deleting it costs the CLI's history and nothing else (task `00251`, Fix 4).
- **tasks/** — Task management: `00_Pending/`, `01_In_Progress/`, `02_Done/`, `03_Postponed/`, `04_Recurring/`, plus `tasks/_Tasks.md`.
- **sessions/** — Timestamped session notes, one file per session; `sessions/_Sessions.md` is the instruction for writing them (naming, template, contents). Pre-system session documents are in `sessions/history/`.

## Task Management

**`tasks/_Tasks.md` is the canonical task system — read it before creating, starting, completing, postponing or cancelling any task, and follow it exactly.** Every rule lives there and nowhere else: structure, naming, the lifecycle, mid-task requests, what runs in parallel and what is single-writer. `tasks/04_Recurring/_Recurring.md` owns recurring work — the trigger, each task's gate, the run order and the measured cost table.

This section states nothing those two files say. It exists so a session that has not opened them yet knows **which file to open**, and that is all:

- Start by reading `tasks/00_Pending/` and `tasks/01_In_Progress/`; the lowest prefix is the highest priority.
- **Run `python3 -I _python_scripts/maintenance/recurring_check.py` at the start of a session.** A `SessionStart` hook does it, and the reader asked for it on 2026-12-27 — *"if we put the recurring tasks in the loop, you will not forget to do that."* It prints every recurring row in run order with its state and the figure behind it, so the work is **computed and not remembered**. The reason is measured: the round-close trigger it replaced was *pending queue empty and the tag cut*, and it had **not fired once in fourteen days across 243 commits**, so none of the ten recurring tasks ran. **A round is one every 20 commits**, from the reader's own correction — *"20 tasks or 60 commits is too far. I would say every 20 commits and start one round now because some files are TOOO huge to wait."*
- A request arriving mid-task becomes a new file in `00_Pending/` without pausing the current work.
- On a custom/local model, **the session's own model work runs in the foreground** (reader, 2026-12-26: *"no background task using the model. All foreground"*): the main session does the work and waits for it, and the only model work that leaves it is **at most one sub-agent, in sequence** — a second waits for the first to finish, anything parallelisable is done inline instead of fanned out, and `Workflow` is not run at all. **Background is left for work with no model in it**: the Telegram watcher, and a long build or test run moved aside. **The one exception is the product's own model passes** — the local model configured in Cruncher, vision included — which run for the book restoration itself and may go off to the side. The full rule and the measurement behind it are in `_Tasks.md` → *Completing a Task*; the sub-agent cap is hook-enforced.
- `docs/UI_Preferences.md` and `ui/static/` are single-writer files.
- Cite a task by **filename**, not bare number, whenever its number is shared.

## Asking, and working unattended

**Two rules, and one question decides which of them binds** (reader, 2026-12-23).

- **The reader is present and not idle: prompt.** Any confusion over a choice in the work — which route to take, which home for a folder, which of two readings of a measurement — goes to the reader as **human-readable, concise, simplified choices** to pick from, with the recommendation first and the figure behind it. Nothing is settled by assumption while the reader is watching.
- **The reader has left the agent with a goal: do not prompt.** A conflict is settled by taking the **best recommended choice** automatically, and the choice **and its reason are recorded in the session file**, so the reader reads what was decided instead of being asked. The record is what makes the difference recoverable: a decision taken unattended is only safe if it is written down where the reader will read it.

**What decides it is one question, asked when a goal is set.** Before a goal exists the reader is **always prompted**. Once a goal is set, the session asks whether that goal runs **unattended** or whether the prompting continues — and **that answer is the factor** for the rest of the goal. The answer is written beside the goal, because a session resumed later has no other way to know it, and *Sessions* below owns where a note carries it.

The two are not a toggle per question. A session that starts prompting inside an unattended goal has taken the reader's attention back without asking; a session that decides inside a prompted one has assumed attention the reader may not be giving.

## Reporting

**Report every chunk of work to the terminal as it lands, in a few lines.** A chunk is one finished unit — a module
compiling, a test run, a commit, a measurement — not one tool call. Say what changed, what was measured, and what
is next; leave out the reasoning that got there. Long tables and long quotes belong in the task file and the session
note, where they are kept, not in the terminal.

Two things this does not shorten: a **failure** is reported with its output, and a **number** is reported as
measured rather than rounded into a claim. The writing itself follows `write-concisely`
(`~/.claude/skills/`, installed 2026-12-14 at the reader's request).

**Between the chunks, say the line before the work runs.** The reader, 2026-12-21: *"in your turn after turn agentic
workflow you just mention what you are doing in one ultra concise line."* So a long turn is not silent while it runs:
before the tool call that does the work, one line in plain words says what is being done — `Measuring the fused words
on the re-cut book.` — and after it lands, the line says what came back and what is next. The line is the reader's
only view of a turn they are not watching, so it carries the verb and the object and nothing else: no file names, no
reasoning, no second sentence of setup. A turn that runs several units in a row carries several such lines, one per
unit, and the reasoning stays in the task file.

**Those lines are the terminal's and not Telegram's.** The reader, 2026-12-21: *"what goes to telegram is summaries of
task instructions completed not on EVERY turn which should be put only on the terminal not on telegram."* So a turn's
line is written here and nowhere else — a notice per turn puts the whole session on the reader's phone and leaves
nothing worth reading on it.

**A progress report or a summary is written for the reader, not for the work.** Ultra concise, in plain words, and
**without technical jargon** — no crate names, no function names, no line numbers, no internal class labels in the
report itself. Those belong in the task file and the commit, where they are kept and can be looked up; the report
says what the reader can see and what it cost. The reader, 2026-12-17: *"I need ultra concise answers for my
questions from now on."* So a report answers the question, gives the number, and stops — the detail stays one click
away in the task file rather than in front of the reader.

**The reader, 2026-12-20: *"Integrate into AGENTS.md the instruction to be ultra concise in your responses with
highly human readable responses that are none technical and non-complex."*** The three words are three tests, and a
report passes only when it passes all three:

- **Ultra concise** — the answer, the number, and it stops.
- **Human readable** — short sentences, one idea each, in the order the reader meets them. Someone who has never
  seen the work follows it without a glossary.
- **Non-complex** — no nested clauses, no stacked qualifiers, no list inside a list. A figure that needs a table
  belongs in the task file; the report carries one number.

Plain words are the first test and not the only one: jargon-free sentences four clauses long still fail the reader,
so the shape of a sentence is bound here too and not left to taste.

## The reader is on Telegram, and both ends are scripts

**The reader works away from the terminal, so a session runs the watcher and pushes every achievement.** The reader,
2026-12-21: *"Fix telegram watcher make it part of the AGENTS.md to run it during our sessions."*

- **Run it at the start of a session**, in the background: `bash _python_scripts/watch_telegram.sh`. It prints one `REPLY`
  line per message the reader sent, so a question arrives mid-turn instead of after it. Start it before the first
  piece of work, not after — a session that opens the watcher late spends its early turns unwatched.
- **Restart it when it stops.** The process does not expire on its own, but a machine sleep or a killed shell ends
  it, and nothing re-arms it from inside. Check it is running before trusting silence: no `REPLY` lines can mean
  either that the reader has nothing to say or that nothing is listening.
- **Push a notice when a task instruction is completed**, with `python3 -I _python_scripts/notify_telegram.py "one line"`. The
  reader, 2026-12-21: *"summaries of task intructions completed not on EVERY turn"*. So the notice is the reader's own
  request, finished, and says what came of it — not a chunk of work, not a tool call, and not a turn. A session that
  pushes per achievement puts the whole run on the phone; the measure is the instruction, so one request that took
  three steps sends one notice at the end of the three.
- **A notice that does not land is retried, not reported.** This machine's route to Telegram stalls roughly every
  other call — measured over one afternoon, **191** sent against **58** timing out at **20 s**, each landing on the
  next try — so the script sends again and says which try it was on. `DATA_CRUNCHER_TELEGRAM_ATTEMPTS` sets the count.

Both scripts keep their own settings: `DATA_CRUNCHER_TELEGRAM_TOKEN_FILE` (the token, never printed),
`DATA_CRUNCHER_TELEGRAM_CHAT_ID`, and `DATA_CRUNCHER_TELEGRAM_OFFSET_FILE`, which is where the read position lives so
a restart picks up where the last one stopped rather than re-delivering every message.

## Sessions

**Open the newest session note before any work.** The reader, 2026-12-22: *"Read the newest note before any work."* The note exists for the resume and the reader resumes later, so reading it is the step that makes the whole system do anything — and nothing made it happen. Measured the same day: **20** notes written, every one committed the day it was written, and **no rule that read one**. The newest file is `ls sessions/ | tail -1`; the timestamp prefix makes the listing chronological, newest last.

**`sessions/_Sessions.md` is the instruction for documenting a session** — read it before writing a session note at the close of a session, a round, or a handoff. It owns the naming, the template and what belongs in a note; nothing here restates them. Session files are dated snapshots, so a stale one is expected and is never edited to "fix" its numbers — living state stays in `tasks/` and in git log.

**A note is written at the close of every session that changed the tree**, whatever its length — the reader, the same day. The four conditions the instruction lists are what a note *carries* and not a filter on whether one is written; the measured reason is **174** commits over two days with no note at all, **132** of them on the busiest day in the window. A turn that changed nothing changed no tree, and that is the test.

## Engineering Awareness

Software-engineering and architecture awareness belong in day-to-day development, so
files stay manageable over time instead of bloating into monoliths. Size every file
for its long-term shape, not its first draft: when one file starts carrying more than
one concern, split it. **Modularization is the recommended default organization** — one component per concern in the
`ui/` frontend, one handler per route group in the Rust backend, one crate per stage in the pipeline with
one concern per module inside it. The file lists are the tree's own; naming them here only gives them a second
home to drift out of. Prefer new small modules over growing existing large ones. The audits that apply this standard are recurring `00001`/`00002`, gated on what the round touched (`tasks/04_Recurring/_Recurring.md`) — and **`crates/` is inside that gate**, on the measurement of 2026-12-27: **45** source files over 600 lines, **37** of them in `crates/`, and the four largest at **2 742**, **2 264**, **2 232** and **2 194** lines. `recurring_check.py` prints that census every session, so the standard is read against the tree and not recalled.

The same standard binds a claim about the product: **a claim about the finished edition is measured on a book, not
asserted.** A class of defect gets a number over the whole library before it is called fixed, and the number is
re-measured after the fix rather than assumed.

## Functional JavaScript

**`modern-javascript-patterns`** (installed globally in `~/.claude/skills/`) is the standing skill for the
project's JavaScript — invoke it while developing anything in `ui/frontend/src`. What it binds:

- `const` by default and **no mutation**: spread and array methods instead of reassignment.
- **Pure functions** for anything that turns data into data, so new logic goes into
  `ui/frontend/src/lib/` (33 modules, one concern each) rather than into a component.
- Array methods over loops; small single-responsibility functions; modules for organisation.
- The functional material is `references/advanced-patterns.md` §1-§4 — array methods, higher-order
  functions (currying, partial application, memoization), composition and piping, purity and immutability —
  and the same file's *Common Pitfalls* section carries the bug classes (`this` binding, promise
  anti-patterns, memory leaks).

**Svelte 5 runes are the exception**: `$state` / `$derived` live in `.svelte` files and keep their own
shape. The rule binds the logic, not the reactivity syntax.

Four further skills are installed as concept references only — TypeScript/`fp-ts`/React material, none of
which is this project's stack (plain JavaScript + Svelte 5 runes). The choice, its measured evidence and the
re-check cadence live in `04_Recurring/00007`, gated on rounds that touched the frontend.

## Rust

**The pipeline is Rust, and an external engine is permitted only where there is no Rust equivalent.** The reader,
2026-12-15: *"We need to affirm the rule in the AGENTS.md that this project prefers rust crates."* So the test is
stated once, here, and every non-Rust dependency is measured against it:

- **The test.** A stage is a Rust crate. An external engine is allowed only where no Rust equivalent exists, and the
  reason is written down beside it — the same rule the reader gave for the OCR leg (*"if it is not in rust, then we
  need to find rust alternative … GIVEN that there is no other option than using it or equivalent product"*).
- **The three engines present today, and their standing.** **Pdfium** is bound at runtime through
  `DATA_CRUNCHER_PDFIUM`; a machine without it is told which variable would have prevented it and **stops** — task
  `00282` took the automatic fall into the Python service out of the production pipeline, so the reference is reached
  only by `DATA_CRUNCHER_EXTRACTION_ENGINE=python`. **Tesseract has been replaced** (`00284`, 2026-12-15): the
  reading engine is **`oar-ocr` 0.11**, Rust and in process — PP-OCRv6 Small for a Latin page and the registered
  Arabic recognizer routed for a right-to-left one, **41.93 MiB** of registered weights against the **180 MB** `00281`
  measured free beside the resident model. The C++ binary is reached only by `DATA_CRUNCHER_OCR_ENGINE=tesseract`,
  because `00255`'s figures were taken with it and the parity jobs compare against them; nothing defers to it
  automatically, which is `00282`'s rule applied to the reader. The native dependency **moved rather than
  disappeared** — ONNX Runtime through `ort`, fetched at build time by `download-binaries`, a default feature — and
  the weights land in `$OAR_HOME` SHA-256 verified, so a warm cache reads with no network. Measured: **472 passed,
  0 failed**, clippy clean on both roots. A **fourth** candidate is postponed rather than taken —
  **Tectonic**, the LaTeX route, `00300` in `03_Postponed/`: one self-contained binary against a ~5 GB TeX Live tree,
  so it would be the largest external dependency the project could carry, and it is reached only against a book whose
  mathematics goes past Typst's equation set.
  **Pandoc** (`/opt/homebrew/bin/pandoc`, a Mach-O arm64 binary — **Haskell, not Python**) has **no dependency in the
  product**: it is the measuring stick the publisher's costs were taken with, in the standing `_python_scripts/` has.
  It reads and writes every markup format in both directions, which is why it is the comparison rather than the
  component — and every direction the product needs has a Rust crate, so nothing is reached through it at run time.
  **The stored form is AsciiDoc and it is canonical** (task `00336`, the reader, 2026-12-18: *"it is going to be the
  main format produced from which ANY other format will be converted later"*; confirmed 2026-12-19: *"it will be used
  as the cannonical format from which all formats will be converted, to pdf, to epub, to markdown, to any format"*),
  and **it takes no dependency at all** — writing AsciiDoc is string building, so `crates/chunk/src/syntax.rs` writes
  each mark and no parser is in the pipeline. The markdown the chat, the index and the app read is **a second
  rendering of the same blocks**, not a parse of the AsciiDoc. **The two are not compared with each other** (reader,
  2026-12-24: *"Asciidoc being the canonical format DO NOT compare it with markdown AT ALL, compare asciidoc directly
  with the pdfium output"* … *"Make this the default behaviour"*), because the grain differs — **1 305** topic files
  against **31** chapters — so the comparison measures the cut and not the book. **The canonical copy is measured
  against the source**, and where the read is not clear the page is photographed and read with a vision pass on the
  reader's own model. **The words are identical to the source and the layout is preserved where it carries meaning**
  (reader, 2026-12-19; the rule and the list it preserves are `docs/CRUNCHER_REQUIREMENTS.txt` §4). The earlier
  figure — *"the same text
  character for character, 1 197 323 on both sides, identical to the last character"* over **363** entries — is
  **stale**: measured on *Science of Everyday Things* on 2026-12-19 the two copies carry **1 212 067** and
  **1 209 019** characters, over **31** canonical files and **1 236** derived ones, and the assembled books are
  **540** words apart. `asciidocr` and `tree-sitter-asciidoc` stay **out** for that reason, and **`asciidoc-parser`
  0.31.2 is adopted for review only** — a dev-dependency, never in the pipeline, so *"no parser is in the pipeline"*
  stands unchanged. The reader, 2026-12-19: *"maybe you need a rust asciidoc parser to install so that you can review
  your own produced asciidoc, if so then do it."* The one place this rule could license an external engine is EPUB
  *from* AsciiDoc, which `00295` still owns.
- **Where the Rust equivalent does exist, it is taken.** An **EPUB** is a zip of XHTML — `content.opf`, `nav.xhtml`,
  the chapters and `media/` — and `zip` 9.9.0 is already in the workspace (`crates/extract` carries it for the DOCX
  and EPUB readers) and writes as well as reads. A **PDF** is Typst, which is Rust: `typst` 0.15.1 and `typst-pdf`
  0.15.1, 5 277 426 and 4 792 197 downloads on crates.io, with `printpdf` 0.13.2 beneath it. The markdown side has
  one too — `comrak` 1.4.0 is *"a 100% CommonMark-compatible GitHub Flavored Markdown parser"*, 12 074 319 downloads,
  with `pulldown-cmark` 0.13.6 (244 646 642) as the pull-parser alternative. **AsciiDoc has one as well** (`00305`,
  on the reader's request for a presented form that carries footnotes, which CommonMark has no syntax for):
  **`asciidocr` 0.4.0**, MIT, pure Rust, 9 139 downloads, with HTMLBook, an **Asciidoctor-style HTML** backend
  (`-b asciidoctor`), docx and json — and **no EPUB and no PDF**, so the ebook stays `zip`'s and the printed edition
  stays Typst's. Two more parse it: `asciidoc-parser` 0.31.2 (82 409 downloads) and `tree-sitter-asciidoc` 0.9.0
  (113 779). **The one place this rule could license an external engine is EPUB from AsciiDoc**, and the measurement
  is of this machine: Ruby **2.6.10** is the macOS system Ruby, **`nokogiri` 1.13.8** is installed as a gem, and
  **`asciidoctor` and `asciidoctor-epub3` are not** — so the reader's *"Asciidoc can produce epub format"* is true of
  Asciidoctor and false of `asciidocr`, whose backends are HTMLBook, that HTML, docx and json. `zip` 9.9.0 is already
  in the workspace and measured producing a 5 128-byte package, so the Rust route costs no dependency and carries the
  footnotes by hand; the venv's **`python-docx` 1.2.0** and **`lxml` 6.1.3** weaken the case for `asciidocr`'s docx
  backend. `docs/markup-formats.md` carries the measured routes.

**`rust-best-practices`** (installed globally in `~/.claude/skills/`, 2026-12-13, on the reader's request —
*"Add a new skill for best rust development patterns"*) is the standing skill for the project's Rust — invoke
it while developing anything in `crates/` or in `ui/src/`. What it binds:

- **Borrowing over cloning**, `Copy` where it is free, iterators over indexed loops
  (`references/chapter_01.md`).
- **Errors as `Result`**, `thiserror` for a library's own error type and `anyhow` at the edges — the pipeline
  is a chain of stages that must report *which* stage failed, so an error hierarchy is the shape, not a string
  (`chapter_04.md`). The extraction service is the case that needs it: it answers a schema-versioned JSON
  document, and a failure has to name itself.
- **Clippy as part of the build**, workspace lint configuration included (`chapter_02.md`) — the twelve crates
  share one workspace and `ui/` is a second root, so the lint set is set once at each root rather than per
  crate; CI runs `cargo clippy --locked --workspace --all-targets -- -D warnings` at each.
- **Performance measured, not assumed** (`chapter_03.md`): profile before optimising, and the redundant-clone
  class is the one this codebase would hit first.

**`rust-async-patterns`** (same install, `wshobson/agents`) sits beside it for the async half only — the Axum
relay in `ui/src/` and the `tokio` job runner that spawns the pipeline. The synchronous pipeline (chunking,
archive writes, LZMA, BM25) is not async work and is governed by the rulebook above. `04_Recurring/00008`
re-checks both every round, the way `00007` does for JavaScript.

## UI Preferences

**`docs/UI_Preferences.md` is the canonical record of UI decisions — read it before touching anything in `ui/`, and add an entry there whenever a change fixes a design choice.** It is not repeated here (deduped 2026-12-13; the file itself states which grain belongs there — global rules, not one component's detail). The two standing rules a session must not violate even before opening it, stated in full with measurements in `docs/UI_Preferences.md` §1–§2: **every menu-bar icon opens a centred dialog over a blurred background** (focus), and **one motion signature applied by family** — similar forms behave similarly, all dialogs opening on the same `appear` animation while conversation pop-ins like the thought bubbles slide, and signals (caret, reasoning bulb) keep their own rhythm.

## Archive Structure

One directory per processed document, named `<document_name>_<first 16 hex of the sha256>`, plus a
`_forced_<timestamp>` suffix on a forced reprocess. **`README.md` → *Archive Entry Format* holds the tree** and
`docs/GLOSSARY.md` names each file; nothing here restates them, because two trees drift apart the first time one is
extended.

What this section keeps is the part a session needs before editing an entry:

- `cksum` contains `sha256hash  original.<ext>` — the name of the **archived** copy, not the input filename — so
  `sha256sum -c cksum` works from inside an **uncompressed** entry only. A compressed entry's named file lives
  inside `payload.lzma`; use `crunch --verify-checksum <entry>` (task 00205), or `--verify-archive <entry>` for
  the full check. Legacy manifests naming the input file are rewritten non-destructively by
  `crunch --migrate-cksum all --dry-run` (omit `--dry-run` to apply).
- `map.yaml` maps every chapter/section to its source page range in the original document.
- Which files an entry actually carries depends on how it was produced — derive them (`--list-archives`,
  `--quality-report`) rather than assuming.

## Chunking Strategy

Documents are chunked by analyzing the document's own structure:

1. **Table of Contents extraction** — Parse the PDF's TOC (outline) to identify chapters/sections and their page ranges.
2. **Heading detection** — Within each page, detect heading-level text (large font, bold, capitalized patterns) to find sub-sections.
3. **Page-range mapping** — Each chunk maps to specific source pages in the original PDF for traceability.
4. **Fallback chunking** — If no TOC exists, group pages toward a ~2000-char target (`DATA_CRUNCHER_PDF_FALLBACK_CHARS`); a single page larger than the target is never split, so fallback chunks can exceed it. **`00278` re-cuts this leg**: the reader, 2026-12-15 — *"a 2000 character target may be reasonable BUT I believe the better preference grouping a chunk of information based on meaningful context not just character count"* — so the character count becomes the floor of the leg and not its definition, a group breaks on the strongest boundary signal present, and every invented group carries an AI-generated title marked as an addition. It touches the parity jobs, because `_python_scripts/chunking/` groups by the same arithmetic. **No chunk is split at ingest and no overlap is produced**: a TOC chunk is the whole outline entry — one chunk per `map.yaml` entry, however large, which archive validation requires. The size bound lives at *retrieval*, and every hit path obeys it (task `00237`): the evidence for a hit is the **whole chapter** when it fits the request's fair share of `DATA_CRUNCHER_LLM_MAX_CHAT_CHARS` (120 000 default), else that chapter's **generated summary** from `summaries/summary.json`, else the best-matching paragraphs trimmed to `DEFAULT_TRIM_CHARS` (8000, `DATA_CRUNCHER_CHUNK_TRIM_CHARS` to override; task `00218`). **The concept graph replaces both bounds on its own path** (reader, 2026-12-19; `00351`, `00343` round 5): the depth of a question — the count of key concept points, chunks and topics its answer needs — sets how far the graph is traversed and how long the answer may run, and the two above keep governing the keyword path until that path is retired. `_python_scripts/chunking/chunk_cleanup.py`'s `split_oversized` (8000 cap, 200 overlap) remains an uncalled utility, not pipeline behaviour. (Measured detail, incl. the largest chunk seen: task `00207`'s record.)

## Processing Workflow

1. **Check archive** — Compute SHA-256 of the input file. If it exists in `data/archive/`, skip processing and use cached chunks.
2. **Extract text** — `crates/extract` reads the document in process: Pdfium for a PDF (`DATA_CRUNCHER_PDFIUM` names the library), and the text readers for DOCX / EPUB / HTML / plain text. The schema-versioned JSON document is the contract both engines answer.
3. **Build map.yaml** — Parse TOC/outline, detect headings, create page-range map (`crates/chunk`).
4. **Generate chunks** — Split document into chapter/section **AsciiDoc** files (`crates/chunk`); the markdown the chat, the index and the app read is the derived second rendering of the same blocks.
5. **Summarize** — Generate summaries for each chunk and for the full document (`crates/summarize`).
   *(One request per chapter, **300 s timeout, no retry, no resume** — so a restart redoes every section. The
   cost is days, not minutes, and a run whose sections all fail publishes nothing through the pipeline while the
   standalone `crunch --summarize-entry` publishes a partial pair. Task `00215`'s record holds the measured
   figures and the `source:` level rule (`ui/src/library.rs`); it is archived in `tasks/02_Done/` and listed in
   `tasks/02_Done/_index.md`.)*
6. **Archive** — Copy original + checksum + map.yaml + chunks to archive.
7. **Index** — Build a search index for targeted retrieval during chat.

## Chat Interface

After processing, query the document:

- The AI agent reads `map.yaml` to find the most relevant chunk(s) for a given question.
- Chunk content is loaded and passed to the AI for answering.
- Responses cite the source chapter and page range.

## The requirements an agent works to

**`docs/CRUNCHER_REQUIREMENTS.txt` is the file**, and the reader's instruction for it, 2026-12-18: *"just make AGENTS.md
point to a new file called REQUIREMENTS.txt instead of filling it unnecessarily. It should include instructions only
for agentic operation."* So this section is a pointer and nothing else — the model requirement, the two retrieval
bounds, the run-time environment, the two editions and the rules an agent must not break all live there.

**The name is `CRUNCHER_` and not bare**, on the reader's choice, 2026-12-18: *"then make it CRUNCHER_REQUIREMENTS.
txt"* — and the bare name was taken anyway: `requirements.txt` is the pip pin list (task `00112`) and this machine
is case-insensitive, so a file named `REQUIREMENTS.txt` resolves to that one and overwrites it. The collision was
measured, not anticipated — the first write landed on the pin list and was restored from git.

## Vision double-check

**Double-checking uses the reader's own vision, not Gemma's.** Measured on *Encyclopedia Britannica*, Volume 7, page 14: Gemma read Constantine Pavlovich's dates as **1772–1851**, where the page prints **1779–1831** — wrong on both, and it garbled the sentence. The reader's own vision read both dates right. So a vision pass is trusted only after the reader's eyes have confirmed it, and Gemma's reading is the check against the `book.adoc`, never the other way round.

**Where the eyes sit** (the reader, 2026-12-23; the standard is the successor — `docs/base_book_rules.md` → *Who reads the page*). The reader's own eyes read the **finished editions — AsciiDoc, EPUB and PDF — after they are published**, to fix the defects the pipeline did not detect. **A sample of 5 of 365 pages is read before publication**, and that sample is what keeps the trust rule above alive rather than dropping it: the model's own read-back returned **0 agreeing** pages out of **19** on one set and out of **70** on another, so a pre-publication pass with no human check has no authority. The reader's vision is the only one that has read a page correctly.

**The eyes are a development instrument and not a pipeline stage** (the reader, 2026-12-24: *"my eyes are actually during development period only. After we succed to scan and recover all types of PDF files, my eyes will not be part of the pipeline … cruncher is designed to run smoothly without much user intervention"*). So the sample above is what the **development** period buys, and every document that puts the eyes inside a run is superseded by this line — the readings stay trustworthy while they last and the product stops waiting on them.

**What takes their place is a mark, not a silence.** Where a part of the page cannot be recovered, the word is **generated and marked**: an AsciiDoc highlight around it with an ultra-concise bracketed marker, so a reader meets a word the pipeline supplied and knows it may not be the book's (the shape is `[ai]#word#`). The reason is the reader's own: *"worst case scenario the missing/invalid part will be ai generated with an asciidoc marker highlight around the generated word and between brackets … to hint to the user that this part might not have been in the original."* **A marked word is a defect the reader can see, and an unmarked one is a defect they cannot** — which is why the mark is the fallback and not a failure.

## Portable Setup

**Any download over 200 MB during autonomous agentic work requires the reader's permission first** — the internet is on a budget quota. Crates and small assets are exempt; a model, a TeX tree, or a binary larger than 200 MB is not.

All dependencies are in `portable_tools/venv_data_cruncher/`. Activate it:

```bash
source $PROJECT_DIR/portable_tools/venv_data_cruncher/bin/activate
```

The venv is needed for the **reference implementation and the Python suites**, not for the pipeline — that is a Rust
binary (`cargo build --release`, then `target/release/crunch`):

```bash
crunch data/input/document.pdf                     # or: bash _python_scripts/crunche.sh crunch data/input/document.pdf
```

`portable_tools/` is untracked, so a fresh clone has no venv, and neither does it have a Pdfium library. The pipeline
needs the second and not the first: the engine is Rust, but **a PDF needs Pdfium bound**. `_python_scripts/setup.sh` looks in
the obvious homes for `libpdfium.*` and exports `DATA_CRUNCHER_PDFIUM` when it finds one, and says what would prevent
the failure when it does not (task `00282`, step 4).

The interpreter is reached by the parity jobs and the Python suites, where it is resolved rather than assumed —
`DATA_CRUNCHER_PYTHON`, the portable venv, `.venv/bin/python`, then `python3` on PATH
(`crates/extract/src/interpreter.rs`). **Nothing reaches it by falling into it**: `00282` took the automatic Pdfium
fallback out, so an unbound clone stops on a PDF naming the variable, and an extension no reader takes is
`ExtractError::Format` rather than a subprocess the service could not have read either.

## Git Checkpoints

**Always create a git commit before and after any task.** This provides a clean savepoint for rollback and a clear record of what changed.

- **Before starting:** commit the baseline — captures the state the task starts from.
- **After completing:** commit what changed — records the task's own work.
- Skip the pre-commit if a pre-existing task checkpoint already exists (check `git log --oneline | head -5` for recent task commits).
- Skip the post-commit if no files were actually modified.

**The subject is `<type>: <what changed> (<task-id>)`** — `feat`, `fix`, `refactor`, `test`, `docs`, `chore`,
`build` — with the body saying *why*, not *what* (recurring `00004`). `Pre-task <id>:` / `Post-task <id>:` is the
earlier wording for the same two savepoints and stays findable in history; what the rule binds is that a task
has a named commit on each side of it, not the literal prefix.

**Stage explicit paths, never `git add -A`.** A second Claude Code session shares this working tree, so a blanket
add takes its in-progress files too, and `.claude/worktrees/` (gitignored) would be staged whole if it were not.
New untracked files need a `git add <path>` first; the commit is then a pathspec commit. The commit hook greps the
whole command string, so write the message to a file and use `git commit -F <file>`.

**Tags are a policy, not a habit** (task `00236`): the rule and the whole list of what gets tagged are
`docs/CHANGELOG.md` → *What gets tagged, and nothing else*. Nothing here restates it, because two copies of a tag
policy drift the first time one is extended.

**The public mirror is a snapshot, and a script publishes it** (recurring `00009`): the procedure, the commands
and when it runs are `README.md` → *Publishing to GitHub*. This repository keeps no remote, so its full history
is the rollback source and the mirror is a force-pushed snapshot of it — the mirror goes stale silently, which is
why the script runs at a round close and whenever its newest commit predates the round's work.

The checksum system ensures:
- Identical files processed twice produce identical archive entries.
- Modified files are detected (different checksum → re-process).
- Archive integrity can be verified at any time.

To verify an archive entry:
```bash
cd data/archive/document_name/
sha256sum -c cksum
```
That form works only on an uncompressed entry — a compressed entry's `original.*` is inside `payload.lzma`. For those (and equivalently, anywhere):
```bash
crunch --verify-checksum document_name   # cksum digest vs archived original, resolved
crunch --verify-archive document_name    # full integrity check
```

## Precomputed search indexes

`crunch --build-index all` builds/rebuilds `search_index.json` (BM25) for every live archive (`--build-index <doc>`, `--dry-run` supported); it is idempotent and refreshes `integrity.json`. Chat also lazily builds and caches an index on first query.

The indexes are derived, not source: `data/archive/*/search_index.json` is gitignored, and a clone without them still verifies — `verify_integrity` tolerates an absent file named in `REBUILDABLE_ARCHIVE_FILES`, and for anything else a missing file is still an integrity error.
