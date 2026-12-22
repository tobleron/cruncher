# The Seventeen Answers, and the Graph Takes the Retrieval Question

- **When:** 2026-12-19 17:18 (local)
- **Branch / HEAD at close:** `worktree-resume-pending-queue` at `d143a25b7`, with this file committed alongside the
  work it describes — so its own commit follows it rather than being named here.
- **Goal of the session:** Resume the last session's work, deliver the two assembled books for the reader's
  revision, then grill the project — seventeen questions answered — and re-direct it to the reader's own intention.

## Summary of progress

The book assembly from `00341_the_book_is_one_adoc_and_one_markdown_for_the_model.md` was already landed and
committed at the start of this session; both books are on the reader's Desktop. The rest of the session was the
grilling: seventeen questions put to the reader, all answered, and every answer recorded in its canonical home.
Four of them re-direct the project — **AsciiDoc is canonical**, **the two copies must carry the same words with the
layout preserved where it carries meaning**, **Gemma-4-E4B-Q6_K_P is the unified model**, and **the retrieval
question is answered by a new technique rather than by measurement**. That technique is filed as
`00343_the_concept_topic_graph_is_built_once_and_traversed_at_query_time.md`, and the mindmap task it absorbs is
cancelled. Two commits carry the session; the four record fixes the reader selected all landed.

## What was done

- **`crates/cli/src/args.rs`** — the help text gains the seven commands that parse and dispatch but were missing
  from it (`--assess-entry`, `--route-pages`, `--redraw-entry`, `--read-back-entry`, `--keypoints-entry`,
  `--agreement-entry`, `--review-queue`), with example lines; `--agreement-entry` is marked as its task being
  postponed; the OCR line names `oar-ocr` instead of Tesseract; three lines that named a Python script as what runs
  now name the Rust leg.
- **`crates/summarize/src/lib.rs`, `crates/summarize/src/prompt.rs`** — the two headers that said the model call is
  owned by the Python side now say it is made in `crates/summarize/src/run.rs` through `crates/llm`, and that the
  reference is frozen.
- **`scripts/run_book.py`** — the seven stages it named as absent are marked present with the command that drives
  each and the task that still stands; the engine note reflects `00282`'s rule that an unbound machine stops; the
  chunk-counting function states which edition it counts.
- **`AGENTS.md`, `README.md`** — the standing figure for the two renderings is replaced with today's measurement,
  and the frontend module count is corrected to **32**, which the consistency gate caught.
- **`Objectives.md`, `CRUNCHER_REQUIREMENTS.txt`** — the reader's decisions, with their quotes (§1 the model, §4 the
  two copies and the canonical form, §6 the frozen reference).
- **Tasks:** `00343` filed (the graph); `00340_a_mindmap_looks_up_the_whole_book_by_relationship.md` cancelled into
  `02_Done/` as adopted by `00343`; `00342_the_whole_book_is_summarised_against_a_supplied_word_list.md` postponed
  with its precondition; `00345_what_the_reader_is_offered_in_the_app.md` filed postponed;
  `00331_a_composite_page_treated_as_a_cover.md` renumbered to **`00344`**, with its three citations updated.
- Commits: `fix: the records say what the code does (00006)` and `docs: the reader's decisions are recorded and the
  queue absorbs them (00343)`.

## Decisions

All seventeen are in `Objectives.md`, `CRUNCHER_REQUIREMENTS.txt` and the task files; this list points.

- **AsciiDoc is canonical** and every other format is converted from it. The developer revises the generated AsciiDoc
  and markdown as the quality control of the restoration. → `Objectives.md` → *What Cruncher is*, item 1.
- **The two copies must carry the same words**; the layout is preserved where it carries meaning, and the list of
  what that is is in the requirements file. The permitted difference is an image carried as a vision description plus
  the author's caption. → `CRUNCHER_REQUIREMENTS.txt` §4.
- **A disagreement between the copies is resolved by vision against the original page**, later, not by preferring one
  copy. → `CRUNCHER_REQUIREMENTS.txt` §4.
- **Gemma-4-E4B-Q6_K_P is the model**, resolved from the endpoint rather than named. → §1, and `Objectives.md` item 4.
- **Dropped:** the review-or-automatic choice at job start, and the library-wide page-range measurement. →
  `Objectives.md` items 5 and 3.
- **Frozen:** the reference implementation. **Accepted as it is:** days-long runs, no resume. **Still later:** the
  published edition. → §6, and `00345`.
- **The retrieval bar is postponed** in favour of the graph. → `00343`.
- **Both a sweep now and the recurring gate** for drift. → `04_Recurring/00006`.

## Verification

- `cargo test --workspace --no-fail-fast` — **1 112 passed, 0 failed, 51 ignored**, summed over the result lines;
  unchanged from before the edits.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean at **both** roots.
- `cargo build --release` — finished.
- `pytest tests -q` — **271 passed, 9 failed, 25 skipped** before the corrections, and the one documentation failure
  (`test_living_counts_match_the_tree`, **31 != 32**) passes after them: **14 passed**.
- The other **8** failures are `tests/e2e/`, all *"no archive produced"* — the worktree has no `DATA_CRUNCHER_PDFIUM`
  exported, and `00282`'s rule is that an unbound machine stops. Re-run with the variable bound in the same shell
  call: **8 passed in 879.19 s (14:39)**. So all eight were the unbound case and none was an edit. The standing
  lesson is that a worktree carries no bound library, so the export has to be in the same command as the run.
- **The two renderings, re-measured** (`python -I`, reading the entry's own directories): canonical **1 212 067**
  characters over **31** files, derived **1 209 019** over **1 236** — a **3 048** gap. Minus front matter:
  **1 201 606** / **1 199 652**. Marks stripped: **1 208 171** / **1 203 920**. **No population reproduces the
  standing 1 197 323**, which is why the three documents carrying it are corrected.
- The endpoint serves **Gemma-4-E4B-Q6_K_P**, multimodal (`/v1/models`, local port 8080).

## Open items / blocked on

- **The reader's own revision of the two books** — `00341`'s stated remainder, and the reader's answer that the
  latest AsciiDoc and markdown "has a lot of problems that I will feedback soon".
- **The eight open questions inside `00343`** — whether the graph sits above the index or replaces it, what a
  relationship's confidence score is measured as, what "90 % comprehension" is measured against, who the one-to-many
  parent is, what the build costs, whether the mindmap returns, what happens to `keypoints.json`, and whether the
  retrieval bounds still apply.
- **`00293_the_book_is_assembled.md` step 4** — the summary edition has no command, so `00316_speed_reading_runs_a_
  paragraph_at_a_time.md` still waits on it.
- **The derived copy losing 2 085 words** at the subdivision — recorded in `00341`, belongs to `00339`'s leg.
- **`scripts/maintenance/repack_done.py`** — `02_Done/` holds more loose files than the newest-20 rule allows.
- **`scripts/notify_telegram.py`** timed out (`curl: (28)`) in the earlier session; unresolved, non-blocking.

## Next steps, in order

1. **Wait for the reader's revision remarks** on the two books — they are the near-term input, and the reader said
   the problems are coming.
2. **Put `00343`'s eight open questions to the reader** before any code, because each changes the artefact.
3. **Re-measure the two renderings across the library** once the reader's rule is implemented, and record the number
   the objective is judged on.
4. **`00293` step 4** — the summary edition's command, which unblocks speed reading.