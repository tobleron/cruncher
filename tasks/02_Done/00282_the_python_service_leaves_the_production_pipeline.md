# The Python Service Leaves the Production Pipeline

**Priority:** 00282
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

**Pdfium is the production engine**, and the Python service is reached only by naming it — so a machine with no
Pdfium library is told which variable would have prevented it and stops, rather than quietly running the reference.

## Context

The reader, 2026-12-15: *"We do not need a fallback to python at all, this was an initial development measure before
we made sure that pdfium is working as good as the python alternative, but now since we are sure we keep python
alternative in legacy folder just in case we needed to test something but it will no longer be in the production
pipeline for the cruncher app."*

Today the fallback is automatic. `crates/extract/src/client.rs:132-142`:

```rust
Engine::Rust if engine::handles(source) => match engine::native::available() {
    Ok(()) => engine::document_with(source, self.ocr),
    Err(message) => { warn_unbound(&message); self.run(source) }
},
```

so an unbound Pdfium **warns and runs the service**, and the reason recorded beside it is *"so a fresh clone still
processes and CI still runs"* (`client.rs:12-13`). `crates/extract/src/interpreter.rs` resolves the interpreter
four ways — `DATA_CRUNCHER_PYTHON`, the portable venv, `.venv/bin/python`, then `python3` on PATH — and
`portable_tools/` is untracked, so a fresh clone has no venv either.

The measurement that made the fallback unnecessary is `00249`'s: the parity jobs compare the Rust engine against
`legacy/scripts/` byte for byte, and the Rust engine is the one that passes.

## Steps

1. **Make the fallback opt-in.** `Engine::Python` stays reachable by naming
   `DATA_CRUNCHER_EXTRACTION_ENGINE=python`, which is what the parity jobs already set; the automatic path stops.
2. **Name the variable on failure.** An unbound Pdfium reports `DATA_CRUNCHER_PDFIUM` and the fact that nothing was
   bound, and does not run the service — the same shape `Availability` uses for a missing leg (`00264`).
3. **Keep the text readers unaffected.** DOCX / EPUB / HTML / plain text need no native library and never fell back
   (`client.rs:135`), so they are unchanged.
4. **Say what a fresh clone needs.** `scripts/setup.sh` binds `DATA_CRUNCHER_PDFIUM`, or the README names it — the
   clone's first run has to say what to do rather than fail silently into the reference.
5. **Leave the parity jobs alone.** They set the variable, so they keep working; `legacy/scripts/` keeps its
   standing as the reference the comparison is taken against.

## Verification

- A machine with no Pdfium bound reports the variable and stops, on a PDF; the text formats still process.
- `DATA_CRUNCHER_EXTRACTION_ENGINE=python` still reaches the service, and the parity jobs still pass.

## Completed, 2026-12-15

### Steps 1 and 2 — the automatic path is gone, and the failure names the variable

`crates/extract/src/client.rs` no longer falls. The branch that warned and ran the service became:

```rust
Engine::Rust if engine::handles(source) => match engine::native::available() {
    Ok(()) => engine::document_with(source, self.ocr),
    Err(message) => Err(ExtractError::Engine { message }),
},
```

`warn_unbound` and its `OnceLock` went with it, because the thing it warned about no longer happens.

**A second fall was found and closed, and the task file did not name it.** `Engine::Rust` had a
catch-all — `Engine::Rust | Engine::Python => self.run(source)` — which reached the service for any
extension the Rust engine does not read. `engine::sources::handles` covers `.epub .docx .txt .html`
and `engine::handles` covers `.pdf`, so a `.rtf` started an interpreter to be answered by a service
that reads the same five. It is now `ExtractError::Format { path }`, **a new variant of
`ExtractError`** — its own because an engine failure is a document the engine could not read and this
is a document no reader was written for, and no exhaustive `match` over the enum existed, so the
addition broke nothing.

The message an unbound library carries was rewritten beside the change (`engine/native.rs`): it said
*"the Python service stays reachable as the reference while it is missing"*, which described the fall.
It now says the run stops, names `DATA_CRUNCHER_PDFIUM`, and says the reference is reached only by
`DATA_CRUNCHER_EXTRACTION_ENGINE=python`.

### Step 3 — the text readers are unchanged, and measured so

`engine::sources::handles` never touched Pdfium and never fell back, so nothing moved. A test asserts
it: a `.txt` runs through `Engine::Rust` on a machine with nothing bound and answers a sectioned
document with no physical pages.

### Step 4 — a fresh clone is told, before it runs

`scripts/setup.sh` now looks in the obvious homes for `libpdfium.*` — `portable_tools/pdfium`,
`portable_tools/pdfium/lib`, `/opt/homebrew/lib`, `/usr/local/lib` — and exports
`DATA_CRUNCHER_PDFIUM` when one is found. **It does not download one**: `pdfium-render` does not build
Pdfium, `brew` carries no formula (measured 2026-12-14, task `00249` step 2), and a download waits on
the reader's approval. When nothing is found it prints what would prevent the failure.

Its closing lines also stopped naming a retired entry point. They told the reader to run
`legacy/scripts/processing/crunch.py`, which no command starts; they now name
`cargo build --release` and `target/release/crunch`.

### Step 5 — the parity jobs, and a premise that turned out to be false

**The task file says the reference is "what the parity jobs already set" through
`DATA_CRUNCHER_EXTRACTION_ENGINE=python`. A grep over the whole tree finds the variable set nowhere** —
`crates/`, `ui/`, `tests/` and `.github/` contain no `set_var`, no `export` and no assignment of it. So
the parity jobs never named it; what reached the service was the automatic fall this task removes.

What actually happened, measured:

- `crates/extract/tests/engine_parity.rs` **does not run the service at all** — it compares the Rust
  probe against the frozen capture, `tests/fixtures/oracle/*/extraction.json`, written under PyMuPDF.
  Untouched by the change.
- The two CLI parity jobs run `crunch` itself. With the library bound they pass: **`chunk_parity` and
  `ingest_parity`, both `--ignored`, over the library.**
- `tests/e2e`, 35 tests, **0 failures and 23 skipped in 705 s** with `DATA_CRUNCHER_PDFIUM` bound. The
  eight that failed unbound are the same eight, and every one of them is a PDF test — the change is
  visible in them and nowhere else.

**Three defects in `chunk_parity.rs` were exposed by the move and fixed, and none of them is the
pipeline's:**

1. `documents()` took **every** entry of `input/` — `read_dir` does not filter — and handed the
   working tree's directories and stray files to `--chunk`. It now takes only the five extensions the
   pipeline reads, the same list `ExtractError::Format` names.
2. The table's name column used `document.parent().file_name()`, so **every row under `input/` printed
   `input`** — the table is the job's deliverable and it said nothing about which book a row was. It
   now prints the file's own name.
3. It asserted exit 0 for every entry, including ***Fk It (Fuck It)***, which `00277` recorded as
   `FormatError` — unreadable by Pdfium, and unreadable by the reference too. A book **neither**
   implementation reads is now printed with both exit codes and skipped; one non-zero exit is still a
   divergence and still asserts.

Two measurement artefacts this session had left in `input/` — a directory named
`A Selection of Poetry by Rumi (33p).pdf.rust` and a 162-byte `.structure.json` — were moved to
`/tmp/cruncher-00282-input-clean/`. `input/` holds raw documents (`AGENTS.md`), and the file's own note
that *"`input/` is empty in a working tree"* had stopped being true when the library arrived in it.

### The docs that described the fall

`README.md` (Quick Start, Dependencies, First run), `AGENTS.md` (the Rust rule and Portable Setup),
`scripts/crunche.sh`, `ui/src/pipeline.rs`, `crates/extract/src/interpreter.rs`,
`crates/cli/src/commands/{chunk,ingest}.rs` — six files said the service is reached by falling into it.
All six now say what is true: the reference is reached by naming it, a PDF needs the library bound, and
the venv is the interpreter the reference and the Python suites are reached by.

`tests/test_docs_consistency.py` — **14 passed**.

### Measured

- `cargo test --locked --workspace` — **428 passed, 0 failed** (425 before; the three new `client.rs`
  tests: an unbound library stops and names the variable, an unreadable format starts nothing, and a
  supported text format needs no library).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean.
- `tests/e2e` — 35 tests, 0 failures, 23 skipped, 705 s, library bound.
- One clippy failure caught during the work: `assert_eq!(…, true)` and `String::truncate` returning
  `()`, both in the new tests.

## Notes

- **This is a contract change, not a deletion.** `interpreter.rs` stays, because the parity jobs and the Python
  suites reach it; what changes is that nothing falls into it by accident.
- Related: `00249` (the migration and the parity job), `00264` (a missing leg is reported, not guessed at),
  `00284` (OCR in Rust, the same rule applied to the C++ binary).