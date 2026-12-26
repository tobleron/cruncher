# The Rust migration closes: the CLI is Python-free, the reference lives in `legacy/`, and the guidelines follow it

- **When:** 2026-12-14 11:30 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures`, committed with this file (the session's commits are listed below; the tree is clean at the close)
- **Goal of the session:** complete the Rust migration (task `00244_rust_migration.md`), bring the project guidelines in line with the implementation, test the e2e suites against the new setup, move the old scripts to `legacy/` as the reference, and report what was done.

## Summary of progress

**The migration is complete and the CLI runs with no Python on the path except the extraction service.** Every command goes through the `crunch` binary the root workspace builds; the only interpreter left is `scripts/extract_service.py`, reached by `crates/extract` for the PDF engines. The Python pipeline moved to `legacy/scripts/` as the reference the parity jobs compare against, and `tests/` now exercises it there. The guidelines (`AGENTS.md`, `README.md`, `GLOSSARY.md`, `UI_Preferences.md`, the ADR) were rewritten to describe the Rust shape rather than the Python one. The remaining Python question is the one the reader set: the PDF engines stay until the Rust equivalents are solid.

Two things were found by measurement rather than assumed. The **parity jobs need the library on disk** — the artefacts they diff are gitignored — so CI now runs them behind `if: hashFiles('archive/*/original.*') != ''` instead of passing them vacuously on a clean checkout. And **one parity job failed on a shared endpoint**, not on a divergent port: the same command re-run alone exits 0. The job now carries both streams into its assertion, so the next failure names its own stage.

## What was done

Commits, in order, all `(00244)` unless named otherwise:

- `8010c3c7 chore` — the checkout moved to `Cruncher`; the live references follow it.
- `5e9546e0 feat` — the extraction contract lands (Phase 1): `scripts/extract_service.py` answering a schema-versioned JSON document, `crates/extract` reaching it as a subprocess.
- `b939b5f6 feat` — the archive crate reads and writes entries (Phase 2).
- `f4ceddae feat` — the structure pass and the chunker (Phase 3); `a7f9816e` — BM25 (Phase 4, first half); `019c16da feat` — retrieval and citations (Phase 4, second half).
- `9b01bdcd feat` — the summarising stage (Phase 5); `7f9c419c feat` — the editorial pass and the CLI (Phases 5b and 6).
- `1d1e6868`, `3f73b48c`, `857cab13`, `9b1bdf76`, `b95007d7`, `a507b1e3 feat` — the web app, the chat engine, the driver script and the editorial pass run the Rust pipeline (Phase 7).
- `c74b8ee8 fix` — the extraction service is found from the crate's own directory; `resolve_crunch()` in `tests/e2e/e2e_helpers.py` asserts on a missing build instead of falling back.
- `c3c86922 feat` — **the standalone chunker runs in Rust**, the last Python-free CLI path; `crunche.sh` no longer starts an interpreter for any command.
- `5a422b2b refactor` — **the Python pipeline moves to `legacy/scripts/`**; `crates/web` and `crates/quality` removed as dead stubs; `scripts/extract_service.py` reaches across the tree for the modules it still builds on.
- `8b096995 docs` — `GLOSSARY.md` rewritten row by row against the Rust files; `AGENTS.md` gains `crates/`, `tests/`, `legacy/scripts/`; `README.md` re-pointed; the ADR header notes the format is unchanged.
- `d6822185 fix` — the moved scripts derive the project root one level further out.
- `b9c65cb3 fix` — a printed page is published as the number the source carried (`Option<String>` → `Option<Value>`), closing the Pass 2 divergence.
- `a9b669c0 docs`, `b80a4b37 docs` — the UI README says what the app runs; `UI_Preferences.md` §19 records that a job the machine cannot start names the build that fills it.
- `3a00ce1d docs` — the version lives in three manifests, not two.
- `55f49a8e chore` — the parity jobs run where the library is, and say so.
- `17ba0fc6 fix` — **the unit job stops running the e2e suites it cannot drive**: `unittest discover -s tests` also picks up `tests/e2e`, whose every test drives the binary through `resolve_crunch()`, which asserts on a missing build — so in a job with no Rust toolchain those tests errored rather than skipped. Filtered to `-k "tests.test_*"`.
- `af6e058`, `7317a7d`, `a921521 docs` — `00249_the_pdf_engine_moves_to_rust_with_the_python_parity_job.md` filed and re-pointed at the migration brief's own crate survey.
- `6580c55 docs` — `00246` re-measured against the migration: three of its premises moved, and what survives has an owner in `00249`.

Task files: `00247_chat_carries_the_retrieval_mathematics_beside_the_chat.md` and `00248_archive_store_carries_integrity_compression_and_supersession.md` were completed earlier in the session and sit in `tasks/02_Done/`. `00244_rust_migration.md` closes in this session.

## Decisions

- **The extraction service stays Python, by the reader's own ordering.** "Eventually eliminate python from the entire pipeline but the pdf engine related libraries will be left till the end until we make sure that the rust equivalents are solid." So `scripts/extract_service.py` is the one live interpreter, and the parity jobs are what would show the Rust equivalents solid.
- **The parity jobs run where the library is.** They diff gitignored artefacts (`archive/*/original.*`, `output/oracle/*/chunks`, `output/oracle/*/extraction.json`) against the tracked derived ones (4 218 chunk files, 14 `map.yaml`, 68 oracle files). Running them on a clean checkout would pass vacuously, so the CI step is gated on `hashFiles`. Recorded in `.github/workflows/ci.yml` and `README.md`.
- **`cargo fmt` stays out of the build.** Clippy is enforced (`rust-best-practices` ch. 2); the pipeline workspace carries 715 fmt hunks across 77 files, mostly rustfmt expanding the compact error enums, so formatting is a style decision for the reader rather than a 77-file diff on the migration's commits.
- **A failed run names its stage.** The parity job's `run()` returns stdout, stderr and the code, and the assertion carries the tails — a bare exit code was the reason the 2026-12-14 failure said nothing.
- **The e2e suites belong to the job that builds the binary.** CI's unit job was running them and could not drive them; the filter is on the test id, not on a directory, because `unittest`'s `-k` has no negation (`-k "not e2e"` collects nothing at all).
- **The test bed is the laptop's own server, and one model stays resident.** CRUNCHER's `DATA_CRUNCHER_LLM_BASE_URL` default *is* `http://localhost:8080/v1`, so the local `master.sh` server needs no override and does not compete with the agent's own endpoint. Three models were probed with two fixed commands (`--summarize-entry` over a one-chunk fixture; `chat` on the Alice in Wonderland entry) and the server's own timings: Granite-4.0-H-350M 10 s / 15 s but invented content, Gemma-4-E4B-Q6_K_P 44 s / 148 s and the richest grounding (verbatim quotes, named gaps), **LFM2.5-8B-A1B-Hermes-GTAPv3 3 s / 18 s at 83 tok/s, grounded and citing the right chunks and pages**. LFM2 stays resident; the reader's constraint is one model at a time, so a candidate is a swap, not a second port.
- **The per-chapter cost in task `00215` is a property of the model, not of the pipeline.** 67–77 s per chapter is the slow endpoint's figure; on LFM2 the same 24-chapter e2e ingest that had hit a **3 600 s** budget passes in **22 s**. The budgets stay where they are — they are the ceiling a contended endpoint needs — but the whole-library estimate (245 chapters ≈ days) is two orders of magnitude cheaper on the resident model.
- **The PDF engine takes existing crates, in the brief's order.** The reader asked for the surveyed crates rather than a new engine, so `00249` starts from Part 4 of `cruncher-rust-migration-prompt.md` and keeps the survey's negative results on the page so they are not re-litigated.

## Verification

Every figure below was measured in this session by the command named.

- `cargo test --offline --workspace` → **174 passed, 0 failed, 17 ignored**.
- `cargo clippy --offline --workspace --all-targets` → **zero warnings**.
- `cargo test --offline --workspace -- --ignored` → **9 parity jobs run: 8 pass, 1 fails** (`summarise_entry_parity`, exit 1 against the script's 0, 933 s). The same command re-run alone against the same prepared entry → **exit 0**, both files published, a real overview.
- `cd ui && cargo test --offline` → **17 passed, 0 failed**.
- `crunch --verify-archive <entry>` over every live entry → **13 of 13, 0 fail**.
- `crunch --quality-report` → **13 archives, 13 valid, 0 incomplete, 13/13 with `integrity.json`, 4 166 chunks, 12 with structure/OCR warnings**.
- `crunch --verify-checksum <entry>` → **`original.Pdf: OK`**, exit 0.
- `scripts/crunche.sh list` → **13 archived document(s)**; `scripts/crunche.sh verify <entry>` → integrity verified, original checksum matches, chunk SHA-256s match `integrity.json`. The wrapper routes every command at the binary and starts no interpreter of its own; the one interpreter left on that path is the one `crates/extract` reaches for extraction.
- `scripts/check_frontend.py` → **checked=18 issues=0**.
- `legacy/scripts/chunking/chunk_format.py archive --sample 50` → **checked=50 issues=0**.
- `tests.test_docs_consistency` → **14 tests, OK**.
- Python unit suite (`unittest discover -s tests -t . -k "tests.test_*"`) → **270 tests, OK, 11.5 s**.
- `tests/e2e/test_e2e_compressed_archive.py::test_llm_chat_modes_against_compressed_archive` with `DC_LIVE_LLM=1` → **ok in 22 s** (`DC_LIVE_LLM=1`, LFM2 resident). The same test on the previous endpoint ran **3 607 s and errored** at the raised 3 600 s budget; 27 further requests were served under the new model, at ~800 tok/s prefill and 15–306 tokens per chapter.
- The two model probes, both exit 0: `crunch --summarize-entry charter_3608a703e5f75ad6` on a one-chunk fixture and `crunch chat <Alice in Wonderland entry> "What is the main argument of the book?"` — Granite-4.0-H-350M **10 s / 15 s**, Gemma-4-E4B-Q6_K_P **44 s / 148 s**, LFM2.5-8B-A1B-Hermes-GTAPv3 **3 s / 18 s**. The server's own timings for the last: 82.8–83.2 tok/s generation, 525–810 tok/s prefill.

## Open items / blocked on

- **`00_Pending/` holds two files** — `00246_the_pipeline_carries_its_own_pdf_structure_pass.md` (its live reference is `scripts/quality/evaluate_pdf_structure.py`) and `00249_the_pdf_engine_moves_to_rust_with_the_python_parity_job.md`. Their file sets overlap, so they serialise; `00246` folds into `00249` or is postponed, the reader's call.
- **Reader verdicts** carried from the previous round: `00227`'s glyph sheet, `00226` §5's naming answer, `00224`'s bleed bands.
- **`02_Done/` holds 22 loose task files** (23 once this one lands), over the 20 the compression rule keeps loose, against an archive of **218 members** — so `04_Recurring/00005`'s compression run is owed at the next round close, which needs `00_Pending/` empty and a `round-<n>` tag. `00_Pending/` now holds two files (`00246`, `00249`), so the close is further off than it was.
- **The recurring audits** (`00001`/`00002`/`00004`/`00007`/`00008`) are gated on a round close; `00008` (the Rust pattern review) is gated on rounds touching `crates/` or `ui/src/`, both of which this round touched.

## Next steps, in order

1. Take up `00249`, the Rust PDF engine — the brief's crate order (`pdfium-render` first), the Python engines kept as the parity reference with their differences named. Decide on the way whether `00246` folds into it or is postponed.
2. When `00_Pending/` empties, cut `round-2` and run the recurring short forms on that round's diff, including `00005`'s `02_Done/` compression.
3. The reader's three verdicts, whenever they are given.