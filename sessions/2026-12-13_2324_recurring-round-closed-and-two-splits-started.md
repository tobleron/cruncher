# The recurring round closes, a real summary defect is fixed, and two splits start

- **When:** 2026-12-13 23:24 (local)
- **Branch / HEAD at close:** `feature/ui-chrome-and-figures` at `c9fcce53` (the peer session's migration scaffold — `Cargo.toml`, `crates/`, `scripts/extract_service.py` — is still untracked and deliberately uncommitted)
- **Goal of the session:** work the standing goal unattended — finish every pending task, then run the recurring round — plus two mid-turn requests: the thought-bubble deletion fix and the Rust skill install with a migration answer.

## Summary of progress

The round that opened on `round-2` is closed: all eight recurring files ran their short form, and three findings were filed as tasks (`00246`, `00247`, `00248`). One **real defect** was found and fixed in that pass — a book whose four sections all timed out was listed as summarised and served as a stub labelled *the whole book*, which hid the retry trigger from the reader. `00_Pending/` was emptied by taking up `00247` and `00248`; both were started as one sub-agent each and **both were stopped at this restart before writing a file**, so their work is not in the tree and the next session re-runs them from scratch. `00246` is the only pending task left.

## What was done

- **`ui/src/library.rs`** — one pure predicate, `summary_section_count`, plus its disk wrapper; both readers (`library()`, `document()`) now gate on it instead of on the presence of a `summaries/` directory. New test `a_run_whose_sections_all_failed_is_not_a_summary` covers the failed payload, the complete payload, the legacy array shape, non-JSON and `{}`. `cargo test --offline` → **14 passed**.
- **`ui/Cargo.toml`** — `[workspace]` declared above `[package]`, restoring `cargo build` / `cargo test` from `ui/`; cargo was walking up to the root manifest and failing on `crates/web`, which has no targets. `6cca60a2`.
- **`ui/frontend/src/lib/relay.js`** — six route functions (`searchDocuments`, `listJobs`, `uploadDocument`, `listStudyNotes`, `saveStudyNote`, `deleteStudyNote`); the four components that called `fetch` directly now import them. `grep -rn 'fetch(' ui/frontend/src/components ui/frontend/src/App.svelte` returns nothing. `aa05b468`.
- **`ui/frontend/src/lib/transcript.js`** — `blocksOf` rebuilt from an accumulator into composition (recurring `00007`). `4fbc84a4`.
- **`ui/frontend/src/lib/jobPoll.js`**, **`components/{LibraryDialog,Uploader}.svelte`** — `watchJob(id, {interval, onTick, onSettled})`, focus restored to the triggering row, a `role="status"` badge on the run. `39e64079`, `a03e0b2c`.
- **`scripts/tasks/repack_done.py`** + **`tests/test_repack_done.py`** — the `02_Done/` compression is code in the repository now, with `status_label()` normalising the row text to the house style. `9722ea78` → `1f4f18d2`.
- **`Agents.md`/`AGENTS.md`** (hard-linked; `cmp`-clean and same inode after every edit) — two Rust skills named in a new *Rust* section, and *Git Checkpoints* rewritten: the subject is `<type>: <what changed> (<task-id>)`, stage explicit paths, never `git add -A`, commit with `git commit -F <file>`. `a2ebd110`, `5da36b30`.
- **`tasks/04_Recurring/0000{1,2,4,5,7,8}_*.md`** — per-file run records for the round; `00008` is new (`rust-best-practices` + `rust-async-patterns`, market searches every fourth round).
- **Tasks by filename:** `00_Pending/00246_the_pipeline_carries_its_own_pdf_structure_pass.md` filed and still pending; `00247_chat_carries_the_retrieval_mathematics_beside_the_chat.md` and `00248_archive_store_carries_integrity_compression_and_supersession.md` moved to `01_In_Progress/` (`2287cdbb`).
- **`archive/…Alice_In_Wonderland…/summaries/`** and **`archive/…Exposing_the_Dream_World…/summaries/`** — the two all-sections-failed pairs, committed as the evidence for the predicate (`b0245ab5`, `c9fcce53`).

## Decisions

- **The summary predicate is a count, not a directory check.** A published pair with `completed_sections: 0` is not a summary, so both readers ask the payload. The alternative — trusting the presence of `summaries/` — is what produced the defect.
- **`library.rs` still does not read `integrity.json`.** Recorded in `00002` rather than applied: making the list check the Python side's manifest is a coupling the Rust migration would rather break than add.
- **One sub-agent per task, not two.** `5bcf89f2`: the local llama-server reports `total_slots = 1`, so concurrent agents queue on one inference pipe; the cap is hook-enforced and the name dates from `00243`. This session ran two and stopped them at the restart — the next session runs one.
- **The migration's next phase is Phase 1**, the extraction contract: `scripts/extract_service.py` answering a schema-versioned JSON document, so a failure names its own stage (`rust-best-practices` ch. 4 is the one chapter Phase 1 needs first). Phase 0 is done — `output/oracle/`, 13 books.

## Verification

- `cargo test --offline` in `ui/` → **14 passed**.
- `:8090` after the rebuild, Playwright probe: **13 entries**, **2** with a summary (was 3 before the predicate), Alice `has_summary: false`, opening her serves `source: "chunks"`, **57 235 bytes**.
- `:8090` relay-seam probe → `errors: []`, search **8 hits**, `POST /api/study-notes` **201**, `DELETE` **204**. Two probe failures were the probe's own fault, not the code's (`.study-col` / `#note-input` selectors, and the search card's backdrop intercepting pointer events over the right pair — so the notes are probed before the dialog opens).
- `tar -tJf tasks/02_Done/archived_tasks.tar.xz | wc -l` → **218**; `_index.md` rows → **218**.
- `scripts/processing/crunch.py --verify-archive` passes on the Alice entry.
- `git rev-list --count main..HEAD` → **160**, `HEAD..main` → **0**, so the next merge is a fast-forward.
- Commit typing, re-measured after a corrected pattern (the first `sed`/`re` pattern never matched because `!` is only a breaking-change marker): **134 of 148** commits carry a type.

## Open items / blocked on

- **`00247` and `00248` have no work in the tree.** Both sub-agents were stopped before writing; the task files stay `IN_PROGRESS` with the splits described. Re-run them one at a time.
- **`00246`** is pending, and its step 2 — whether `crunche.sh chunk` retires or `toc_chunker.py` becomes a thin CLI — is **the reader's decision**, because `README.md:92` names the file and `00244` freezes the CLI surface.
- **Three summarising runs were still alive at the close** (`pgrep -fl 'summarize.py'`): Bloodlines of the Illuminati, Protocol of the Learned Elders of Zion, The Biggest Secret. The job board shows **0** because the relay's in-memory job state was lost on the `:8090` restart, not because nothing is running.
- **Reader verdicts still owed:** `00227`'s glyph sheet, `00226` §5's naming answer (*Paranoid → Evidence-first*), `00224`'s bleed bands.
- **The peer session's scaffold is untracked** — `Cargo.toml`, `crates/` (11 directories, only `crates/extract` has source), `scripts/extract_service.py`. Left alone deliberately; a second session shares the index.

## Next steps, in order

1. Re-run `00247_chat_carries_the_retrieval_mathematics_beside_the_chat.md` alone (`scripts/chat/` only): split into `retrieval.py` / `evidence.py` / `citation.py`, keep `tests/test_chat.py` importing `_resolve_query` working, check retrieval parity against `output/oracle/<entry>/hits.json`.
2. Then `00248_archive_store_carries_integrity_compression_and_supersession.md` (`scripts/archive/` only): the packing row into `compressed_store.py`, the superseded store into `supersession.py`, then `--verify-checksum` / `--verify-archive` on one uncompressed and one compressed entry.
3. Check the three summarising runs and commit whatever `summaries/` they published; re-arm the watch with the same `pgrep`/`ls -d archive/*/summaries` loop.
4. `00246`, once the reader answers step 2 — and before Phase 2 of `00244`, since its step 2 changes the CLI surface.
5. When `00_Pending/` is empty and a round tag is cut, run the recurring short forms on that round's diff (`tasks/04_Recurring/_Recurring.md`), recording any gated-out task as one line in the session note.