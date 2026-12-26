# The tree has one home per kind

- **When:** 2026-12-23 21:16 (local)
- **Branch / HEAD at close:** `main` at `2ba9db891`
- **Goal of the session:** land the re-cut — every kind of file in one named home — on a fresh history, and keep the
  reader's own calls that arrived while it ran.

## Summary of progress

**Done.** The re-cut that task `00395` filed is landed and closed: the produced folders moved under one data folder,
the documents moved under the documents folder, every Python file took one home, the assembled books went into the
book's own entry, and the retired web app was removed on the reader's call. The top level now holds **8** tracked
files. The history was re-cut on a fresh line with the old one kept on a branch, and the code graph was rebuilt
afterwards. A new standing rule — when to ask and when to decide — was written into `AGENTS.md` at the reader's
dictation.

## What was done

- `6e6bb2e6f` — the re-cut itself: `data/` carrying six sub-folders, five documents under `docs/`, **37** Python
  files in `_python_scripts/`, the reference editions into the book's own entry, and the citation pass.
- `53c24807b` — the fresh line: one root commit, **941** tracked files. `pre-recut-history` holds the old line at
  **930** commits.
- `b0a6efe34` — the task closes; `tasks/00_Pending/00395_Stage13_project_the_tree_has_one_home_per_kind.md` moved to
  `tasks/02_Done/`, each criterion carrying the figure that closed it.
- `2ba9db891` — `AGENTS.md` → *Asking, and working unattended*, the reader's two rules and the deciding question.
- The folder list in `AGENTS.md` and the tree in `README.md` were rewritten by hand: three bullets had come to claim
  the same name and one phrase had been mangled by the pass.
- `_python_scripts/recut_paths.py` is kept — the moves are repeatable with it.

## Decisions

- **The reader moved two more documents after the round** — `CRUNCHER_REQUIREMENTS.txt` and `UI_Preferences.md` — so
  the root holds **8** files rather than the **10** filed. Recorded in the task, not argued.
- **The retired web app was removed outright**, over folding it into the old-UI home. Measured first: **3** files,
  **3 293** lines, and every citation of it was a comment or a docstring; its two live helpers were already in
  `_python_scripts/web_docs.py`. The **earlier** page and its pattern catalogue stay in `data/archive/_ui_legacy/`;
  the removed copy is recoverable from `pre-recut-history`.
- **Two folders the filing did not name were folded into `data/`** — `input/` and `dictionary/`. A consumed document
  and a word list are the same kind as a produced one, and leaving them at the root would have split the pair.
  `graphify-out/` stayed at the root beside the tracked `.graphifyignore`, because the tool resolves both from there.
- **The records were left as written.** `sessions/`, `tasks/02_Done/` and `tasks/03_Postponed/` describe the tree as
  it was on their day, so **23** citations there still name the old paths. That is the answer, not a miss.
- **Three `.py` files stay where a suite owns them**, named as exceptions in the task: the three in
  `crates/*/tests/support/`.

## Verification

- `git ls-files | awk -F/ 'NF==1'` — **8** files. `git ls-files | grep '\.py$'` outside `_python_scripts/` and
  `tests/` — **3**.
- `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` — exit **0** at both roots.
- `cargo test --offline --workspace` with `DATA_CRUNCHER_PDFIUM` bound — **1 442 passed, 0 failed** across 50 suites.
- `pytest tests -q --ignore tests/e2e` — **268 passed, 2 skipped, 0 failed**.
- `crunch --verify-archive <the moved entry>` — **0**, checksum, map and chunks all match from the new path.
- A guarded path check over the live tree — **0** unresolved for every moved folder and every moved document.
- `graphify update . --force --no-cluster` then `graphify cluster-only . --no-label --no-viz` — **7 859 nodes,
  18 060 edges, 327 communities**, up **190 / 617** and one community over the run before the re-cut.
- `git log --oneline` on `main` — **1** commit; on `pre-recut-history` — **930**, resolving.
- Telegram: one notice, **sent 275 on try 2 of 3**.

**The pass needed three guards to be stable.** Without them a second run prefixed an already-prefixed path again —
measured at **74** quadrupled joins, and a `data/data/input` reaching the batch tests at run time. The guards: a
folder name takes the prefix only when the character before it is not a letter, digit, `_`, `.`, `/` or `-`; a path
segment only when the preceding segment is not `"data"`; a `join(…)` only when it is not preceded by `).`.

**One bug the move exposed and the suites did not catch.** The reference derived the project root with **four**
parents, correct when the tree sat under `legacy/` and one level too high after the move — it reached the Desktop, not
the project. Every test passes an explicit project directory, so nothing failed. Fixed to three in
`_python_scripts/processing/crunch.py`, and the empty `scripts/` directory the constructor used to create is gone.

## Open items / blocked on

- The four restoration rules of `00394` — page-break word join, run-in headings, heading role against appearance,
  vector figures — still paused at the reader's direction.
- Defect 1's **58** captions without a caption mark; the **398** held-open rows across the eight elements; **31**
  absent page ranges.
- The second layout classifier has never run; the first's figures are kept and marked until it does.
- The summariser's resume leg, un-stopped by the reader's decision.
- `feature/ui-chrome-and-figures` still points at the old tip; a branch delete is hook-blocked, so it stays until the
  reader drops it.
- The 100-book re-score of the provisional core — **6** live books today.

## Next steps, in order

1. `git branch` — confirm `main` is the working line and `pre-recut-history` still resolves.
2. `ls tasks/00_Pending/` — the re-cut is closed, so the next task is the lowest prefix there.
3. `crunch --chunk data/input/<book>` — the restoration rules, when the reader un-pauses them.
4. `graphify affected "crates/chunk/src/headings.rs::classify" --depth 1` — before the run-in work, to re-read the
   blast radius on the re-cut graph.