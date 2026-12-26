# The reader is grilled, and the run is planned against a standing goal

- **When:** 2026-12-25 18:48 (local)
- **Branch / HEAD at close:** `main` at `833366e20`
- **Goal of the session:** surface every inconsistency that could stop an agent, take the reader's
  answers, and cohere them into a plan the work can be run under with nobody watching.

## Summary of progress

The grilling ran to a closed frontier: **22** questions were asked in six rounds and every one was
answered. The answers landed in three places — the standing goal in `docs/CRUNCHER_REQUIREMENTS.txt`
§7 with the unattended flag beside it, the sequence in `docs/plan-2026-12-25-autonomous.md`, and the
queue itself, whose **30** folder/status disagreements were resolved and are now held by a test. The
tree is clean apart from `portable_tools/`, which is untracked by design.

Two things were fixed on the way: the question timer, which defaulted to **90 s** and is now **600 s**
(`hermes config set agent.clarify_timeout 600`, gateway restarted at 18:04, CLI restarted by the
reader), and the housekeeping rule, whose three leftover files are committed.

## What was done

- `docs/plan-2026-12-25-autonomous.md` — the plan: an honest tree, one proved book, the queue worked,
  the queue emptying, then the bar re-taken. Committed with the two files below.
- `docs/CRUNCHER_REQUIREMENTS.txt` §7 — the standing goal and the unattended flag, with what the flag
  settles and the figure behind each line. Same commit.
- `tasks/03_Postponed/00408_Stage11_model_a_64k_floor_is_tried_on_a_machine_with_limited_video_memory.md`
  — filed by the reader's answer. Same commit.
- `tasks/04_Recurring/00010_rebuild_the_code_graph.md`, `crates/chunk/examples/stray_word.rs`,
  `crates/extract/examples/edge_lines.rs` — committed under the housekeeping rule; all three are named
  by tasks already in the queue. Commit `b2c791852`.
- **24** status fields rewritten to the folder they sit in, and **5** files carrying no status line
  gained the header: `00384`, `00385`, `00386`, `00387`, `00404`.
- `tasks/_Tasks.md` — *The Folder Binds, and the Field Follows It*, with the allowed pairing and
  `04_Recurring/` exempt.
- `tests/test_docs_consistency.py` — `test_task_folder_binds_over_the_status_field` and
  `test_stage_field_names_one_of_the_thirteen`. Commit `833366e20`.

## Decisions

- **The folder binds over the status field**, and a test holds them in step. The alternative — trusting
  the field — was rejected because a field that contradicts its folder is the first thing a resumed
  session reads. The date and the reason after a status are kept: the field is corrected, not the record
  erased.
- **The thirteen stages in `tasks/_Tasks.md` name files.** The nineteen-row table in
  `docs/plan-2026-12-15.md` stays as plan detail. The stage check reads both shapes actually in use —
  `**Stage:** editorial (…)` and `**Stage:** 9 — editorial (…)` — because **56** files name no stage and
  inventing one for them would be a guess, not a record.
- **A task is proven twice**: its own verification step, and the one bar — the queue emptying. Clean
  books are a bonus.
- **The 70 % confidence bar is read per page**; a book below it is parked with its defects named.
- **The vision machine is probed at the start of a run**, not assumed: the second machine named in six
  documents has no address anywhere in the tree.
- **The Python reference keeps its files and stops gating.** The comparisons stay runnable on demand.
- **The checks run locally on every change**, the workflow file staying as the record — the repository
  has no remote, so none of its five jobs has ever run.
- **The public copy is published when the queue empties**, and the alpha version goes up a notch then.
- **Acceptance lines are written as each file is worked**, not retrofitted in one pass.

## Verification

- `pytest tests/test_docs_consistency.py -q` → **16 passed**.
- `pytest tests/ -q --ignore=tests/e2e` → **270 passed, 2 skipped** in 4.67 s.
- Folder/status sweep over `tasks/*/*.md` → **30** disagreements before, **0** after; **174** files.
- Verification steps in task files → **148** of **174** carry one, **26** do not.
- `data/input/` page counts, measured with PyMuPDF → smallest **9 pages / 4 MB**, then **18 / 2 MB**,
  largest **39 883 pages / 199 MB**; **18** PDFs against **6** live archive entries.
- `git status --short` → only `portable_tools/`, untracked by design.

## Open items / blocked on

- `00378` — **430** of **841** lines on the largest book are pipe-led and repetition finds **1** line
  across **40** pages. Blocked on a rule, not on the reader.
- `00382` — one fused pair, `NETZWERKGDIE WAHRHEIT IST`, at y **214.4** and **247.2**.
- `00394` — **58** citations without a caption mark and **31** underline rows reading `no_page_evidence`.
- The concept graph's own gate has never been run over the live books, so the keyword path is still the
  default; `00363` carries it.
- The **70 %** bar has never been measured per page over a whole library.

## Next steps, in order

1. `ls sessions/ | tail -1` — read the newest note before any work.
2. `bash _python_scripts/watch_telegram.sh` — start the watcher before the first piece of work.
3. `cargo test --workspace` and `cargo clippy --locked --workspace --all-targets -- -D warnings` — the
   local checks the reader settled on running with every change.
4. Take the lowest prefix in `tasks/00_Pending/`:
   `ls tasks/00_Pending/*.md | head -1` — `00304_the_model_passes_are_a_sequence_with_evictions.md`.
5. Before any run, probe the endpoints for an image leg:
   `curl -s http://127.0.0.1:8080/v1/models` and record which one answers with an image.
6. Prove the run on the smallest book: `crunch "data/input/Britannica_Volume_7_no_text_layer.pdf"` with
   `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium`, then read its pages against **70 %**.