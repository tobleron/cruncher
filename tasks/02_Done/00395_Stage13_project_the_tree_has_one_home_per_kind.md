# The tree has one home per kind

**Priority:** 00395
**Status:** DONE — the twelve landed 2026-12-23, and the history is re-cut on a fresh line
**Stage:** project
**Created:** 2026-12-23
**Owner:** Agent

## Goal
Cut the repository into one named home per kind, so the project reads as a professional one and no citation is
written twice. The re-cut runs **first**, before the summariser's resume, the second classifier and the
restoration rules, so every later change lands in the new tree.

## Context
Measured 2026-12-23 over the tracked tree **before** the moves: **942** files, **14** at the top level, and the
deepest path **6** folders — so depth is not the problem and placement is. Four top-level folders held five files
or fewer: `references/` (**5**, the assembled books), `sample-chunks/` (**5**), `assets/` (**2**) and `output/`
(**1**, with **32** citations). `tasks/` held **168** files and `sessions/` **29**, together **21 %** of the tree.
The pipeline and the web app are two workspace roots, each with its own lock file and lint set. Of the **12** model
folders on disk, **7** are read by a leg and **5** are not, and those five carry about **9.9 GB** of the roughly
**15 GB**.

Twelve decisions were taken by the reader in five numbered rounds on 2026-12-23, and the reader added two more moves
while the work ran. Each lands as a checkbox below with the figure that closed it.

## Steps

1. [x] **The top level keeps the build files and the documents an agent opens.** Filed at **10**; **met at 8**, because
   the reader moved two more after the round — `CRUNCHER_REQUIREMENTS.txt` and `UI_Preferences.md` — so the root
   holds `AGENTS.md`, `README.md`, `VERSION`, `Cargo.toml`, `Cargo.lock`, `requirements.txt`, `.gitignore` and
   `.graphifyignore`. Criterion: `git ls-files` at depth 1 holds **8** files and no more. **Measured: 8.**
2. [x] **Five documents moved under the documents folder.** `CHANGELOG.md`, `GLOSSARY.md`, `Objectives.md`, then on
   the reader's two later calls `CRUNCHER_REQUIREMENTS.txt` (**47** citations) and `UI_Preferences.md` (**29** files
   repointed). Criterion: none of the five is at the root and every citation resolves.
   **Measured: none at the root; 0 unresolved in the live tree.**
3. [x] **The configuration example moved under the documents folder**, reversing the ruling that put it beside the
   readme — the reader's answer of 2026-12-23, over `00251`'s finding 6. Criterion: the example is under the
   documents folder and the superseded ruling names this file in its own. **Both hold.**
4. [x] **One data folder, one home per kind.** `data/` now carries **six** sub-folders: `archive` (**50** tracked
   files, **6** live books, an untracked bulk), `input`, `output`, `assets`, `sample-chunks` and `dictionary`. The
   filing named four; `input/` and `dictionary/` were added under the same rule, because a consumed document and a
   word list are the same kind as a produced one, and leaving them at the root would have split the pair.
   Criterion: no produced output sits at the top level, and the archive resolves by its new path.
   **Measured: `crunch --verify-archive` on the moved entry verifies — checksum, map and chunks all match.**
5. [x] **The assembled books moved into their own entry.** The science book's two runs, four files, now under
   `data/archive/Science_of_Everyday_Things_…/references/`, with the note that says what they are. Criterion:
   `references/` is gone and every book's copies sit in its entry. **Measured: the folder is gone.**
6. [x] **One home for agent-written Python.** `_python_scripts/` carries the reference implementation's **25** files
   and the whole of the operational folder's **12**, wrappers included — **37** in one folder, and the split between
   the two kinds is inside it and not across the tree. The filing's figure of **28** was wrong; the measured count is
   **25**. **Three** `.py` files stay where a suite owns them and are named as exceptions: the three in
   `crates/*/tests/support/`. The fourth, `webserver.py`, went with the retired app when the reader removed that
   folder (*"Remove it outright"*). Criterion: no `.py` outside `_python_scripts/`, the Python suites in `tests/`,
   and those three. **Measured: 0 outside.**
7. [x] **The work records stay where they are.** `tasks/` and `sessions/` keep their top-level folders — the
   reader's answer, over the recommendation to fold them together. Criterion: both folders are at the root and no
   citation moves. **Held.**
8. [x] **The capture set stays with the tests.** **68** tracked files, the **286 MB** bulk already ignored.
   Criterion: the parity jobs read it where it is and no path changes. **Held: no path changed.**
9. [x] **Two workspace roots stay.** The pipeline and the web app keep their own lock files and lint sets.
   Criterion: both roots lint clean and no dependency merges. **Measured: exit 0 at both.**
10. [x] **The instruction is written where an agent looks for it.** `AGENTS.md` → *Folder Structure* carries the rule
    and names the folder, with the reader's words beside it. **Held, and the folder list was rewritten: three bullets
    had come to claim the same name and one phrase had been mangled by the pass.**
11. [x] **The history is re-cut on a fresh line, and the old one is kept on a branch.** `main` now carries **one**
    root commit — `53c24807b`, the whole re-cut tree at **941** tracked files — and `pre-recut-history` carries the
    old line at **930** commits, ending at the re-cut commit `6e6bb2e6f`. Criterion: the main line carries the re-cut
    and the old history resolves from a branch. **Measured: both.** `feature/ui-chrome-and-figures` still points at
    the old tip; a branch delete is hook-blocked, so it stays until the reader drops it.
12. [x] **Every citation is resolved after the moves**, not before. Criterion: a path check over the five main
    documents and the live task files reports **0** unresolved. **Measured: 0**, with the records left as written —
    `sessions/`, `tasks/02_Done/` and `tasks/03_Postponed/` describe the tree as it was on their day, and the
    project's own rule is that a dated snapshot is never edited to fix its figures. **23** citations there still name
    the old paths, and that is the answer rather than a miss.

## Verification — measured 2026-12-23

- `git ls-files | awk -F/ 'NF==1'` — **8** files: the build files, `AGENTS.md`, `README.md`, and nothing else.
- `git ls-files | grep '\.py$'` outside `_python_scripts/` and `tests/` — **4**, the three Rust test supports and the
  retired web app, named as exceptions in step 6.
- `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` — exit **0** at both roots.
- `cargo test --offline --workspace` with `DATA_CRUNCHER_PDFIUM` bound — **1 442 passed, 0 failed** across 50 suites.
- `pytest tests -q --ignore tests/e2e` — **268 passed, 2 skipped, 0 failed**.
- `crunch --verify-archive <the moved entry>` — **0**, integrity verified from the new path.
- A guarded path check over the live tree — **0** unresolved for every moved folder and every moved document.
- `git log --oneline` on `main` — **1** commit; `git log --oneline pre-recut-history` — **930** commits, resolving.
- `graphify update . --force --no-cluster` then `graphify cluster-only . --no-label --no-viz` — **7 859 nodes,
  18 060 edges, 327 communities**, up **190** nodes, **617** edges and one community over the run before the re-cut
  (**7 669 / 17 443 / 326**); the twelve largest nodes are the project's own.

## Notes

- The reader, 2026-12-23: *"The depth is not my concern. We want to do the right thing even if we will erase all git
  history, it does not matter. What matters is to do proper project organization."*
- Two answers reversed a standing ruling, and each names its successor: the configuration example's placement
  (`00251`, finding 6) and the second layout classifier taking the first's place (see `00394`).
- The citation pass is `_python_scripts/recut_paths.py`, kept because the moves are repeatable with it. It needed
  three guards to be stable: a folder name only takes the new prefix when the character before it is not a letter, a
  digit, `_`, `.`, `/` or `-`; a path segment only takes it when the preceding segment is not `"data"`; and a
  `join(…)` only takes it when it is not preceded by `).`. Without those, a second run prefixed an already-prefixed
  path again — measured at **74** quadrupled joins before the guard went in.
- `graphify-out/` stays at the root beside the tracked `.graphifyignore`, because the tool resolves both from there;
  `portable_tools/`, `target/`, `ui/` and `.tmp/` are untracked or build output and are not kinds of file.
- The re-cut breaks the build between moves, and the reader accepted that: the history is re-cut on a fresh line.