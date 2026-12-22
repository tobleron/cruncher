# Task Plan: Organizational Structure Audit, and the Recommendations That Come Out of It

**Status:** DONE — the scan, the six findings and all four fixes landed 2026-12-14/15

## 🎯 Objective

Scan every file in the project, find the ones that are **not where they are supposed to
be**, and report what the tree should look like instead — then put best-practice
recommendations to the user rather than moving files on assumption.

The request replaced this task's earlier description (the OCR-crate split, which landed
as `4c89644c` and `af2ba24`); the audit is the work this task now carries.

## 🔍 What the scan covers

- **Where each file is declared to live.** `AGENTS.md` → *Folder Structure* is the
  statement of intent, and every deviation from it is a finding: a script that carries a
  pipeline stage, a module carrying two concerns, a document that has moved out of its
  folder.
- **What the tree actually holds.** Every tracked file, plus the untracked ones a fresh
  clone would not have — `input/`, `output/`, `portable_tools/`, `.tmp/` — since those are
  where a lean tree is won or lost.
- **Duplication as an organisational fact.** Two copies of one rule drift; the audits that
  exist for it are recurring `00001`/`00002`, and `docs-sync-audit` is the standing tool.

## ✅ Proposed action plan

1. **Inventory** — list the tree by folder, with each file's declared home beside it.
2. **Findings** — one line per file that is out of place, or carries more than one concern,
   with the folder it belongs in.
3. **Recommendations** — ranked, each saying what moves and why, and what breaks if it moves.
4. **To the user** — the list is reported for decision; nothing is moved before it is read.

## 🔎 What the scan found — 2026-12-14

Measured against `AGENTS.md` → *Folder Structure*, over every tracked file (`git ls-files`)
and the untracked ones a fresh clone would not have.

**1. `legacy/` grows data folders when the reference runs, and its venv lookup is wrong.**
`legacy/archive/`, `legacy/input/`, `legacy/output/` are three **empty directories** created
today by running `legacy/scripts/extract_service.py`: `legacy/scripts/utils.py::get_venv_dir()`
takes `Path(__file__).parent.parent`, which is now `legacy/`, so the service looks for
`legacy/portable_tools/venv_data_cruncher` — a path that does not exist — and resolves paths
from there. The run survives only because `_core_deps_importable()` rescues it. **Recommend:**
the service takes the project root as an argument (or `DATA_CRUNCHER_PROJECT_DIR`) instead of
deriving it from its own file location; delete the three folders. Until then, every run of the
reference recreates them.

**2. `output/oracle/` is a fixture set living under "final results".** 68 tracked files —
`cksum`, `hits.json`, `integrity.json`, `manifest.json`, `map.yaml` per book — read by eight
code paths (`crates/chat/tests/hits_parity.rs`, `crates/chunk/tests/oracle_parity.rs`,
`crates/extract/tests/engine_parity.rs`, `crates/editorial/tests/term_parity.rs`,
`crates/extract/src/{client,lib}.rs`, `crates/extract/src/engine/{text,mod}.rs`,
`legacy/scripts/extract_service.py`). `AGENTS.md` declares `output/` as *final results*.
**Recommend:** one home for the oracle — `tests/fixtures/oracle/`, with `output/` left for what
the pipeline writes — or an explicit entry in *Folder Structure* naming it as the capture set.

**3. The archive is 4 218 tracked files, and 4 172 of them are chunk markdown.** 3 931 come
from the four Britannica EPUBs; the eight David Icke entries account for the rest. The archive
is declared as *the serial archive*, so tracking is defensible — but the repository's weight is
now dominated by derived text. **Recommend:** decide in the open. Either the archive ships in
git and the README says so, or the chunks are derived and gitignored with a checksum manifest
carrying the record.

**4. `.crush/` is undeclared runtime data.** 6.5 MB `crush.db`, `logs/`, `shell-output/`, and a
`.gitignore` of its own (`*`). Nothing in `AGENTS.md`, `README.md` or the code names it.
**Recommend:** one line in *Folder Structure* — what writes it, that it is gitignored, and that
it is not a document entry — or a rename to a name that says so.

**5. `scripts/` carries two scripts the folder list does not name.** `scripts/sounds/make_clip_sounds.py`
(read by `ui/frontend/public/sounds/README.md` and `ui/static/sounds/README.md`) and
`scripts/tasks/repack_done.py` (named by `tasks/_Tasks.md` as the recurring `00005` script). Both
are operational, so they belong; `scripts/tasks/` sits one folder away from `tasks/` and reads
as a duplicate. **Recommend:** name both in *Folder Structure*, and consider `scripts/maintenance/`
for `repack_done.py` so the two `tasks` homes stop colliding.

**6. `config_preserve_terms.example.txt` is a root-level example.** It documents
`DATA_CRUNCHER_PRESERVE_TERMS`, and the project's other template home is `archive/_templates/`.
**Recommend:** leave it (it is user-facing at the root, next to `README.md`) or move it beside
the setting's documentation — the finding is that no folder list claims it.

**What the scan did not find.** No source file exceeds the size standard: the largest are
`legacy/scripts/processing/crunch.py` (2 193) and `legacy/web_app/webserver.py` (1 950), both
the reference kept as it is, then `ui/frontend/LICENCES`-adjacent page snapshots at 1 310.
`assets/` holds the two README logos and belongs at the root; `requirements.txt` is CI's;
`VERSION` is read by the build. `.DS_Store` and `.pytest_cache` are ignored.

## 🔧 The fixes, in the order they landed — 2026-12-14

**Fix 1 — the reference takes the project root.** `legacy/scripts/utils.py` gained
`project_root(explicit, cwd)`: a caller's argument, then `DATA_CRUNCHER_PROJECT_DIR`, then a
walk up from the module's own directory for `Cargo.toml`, then the working directory. The
service takes `--project-dir` and resolves relative sources and the archive against that root;
`get_venv_dir()` resolves through the same function, so it points at the real portable venv
again rather than `legacy/portable_tools/`. `legacy/archive`, `legacy/input` and
`legacy/output` are deleted and stay deleted: two runs — one from `/tmp`, one from
`legacy/scripts` with a relative source — left `legacy/` holding `scripts` and `web_app` only.
`crates/extract` passes `--project-dir` when it knows the root, and leaves it to the service's
own resolution when it does not (`with_executables`).

**The regression Fix 1's measurement found.** Rebuilding `target/release/crunch` after the
service moved made **every** document fail with `PdfiumLibraryBindingsAlreadyInitialized`,
including books the same probe had just processed. The cause was in `crates/extract`:
`native::available()` called `bind()` directly rather than through the `OnceLock`, so the first
call took the library via `Pdfium::new` and the second — `pdfium()`, which the client reaches
after asking whether the library is available — answered `AlreadyInitialized`. The stale
release binary had hidden it: it predated step 8, when `available()` was added. Both callers now
go through one `bound()`, and `asking_and_using_agree_whichever_order_they_come_in` asserts the
question and the answer agree whichever order they arrive in.

**Measured after the fix.** `cargo build --offline --workspace`, `cargo test --offline
--workspace` with `DATA_CRUNCHER_PDFIUM` set — **0 failed**, `crates/extract` 172 → 173 unit
tests; `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` clean at both
roots. `tests/e2e` — **12 passed, 23 skipped, 0 failed in 819.68 s** (the 8 failures before the
rebuild were the stale binary naming `scripts/extract_service.py`).

**Fix 2 — one home for the oracle.** `git mv output/oracle tests/fixtures/oracle`: 68 tracked
files moved, the 286 MB bulk stays where it was (gitignored, under the new patterns
`tests/fixtures/oracle/*/{chunks,extraction.json,search_index.json}/`). Every reader was
repointed — `crates/{chunk,editorial,chat,extract}`'s parity tests, the two fixture paths inside
`crates/extract/src/`, `legacy/scripts/processing/capture_oracle.py` (its `--out` default, its
usage line and its `captured_by` manifest field), `legacy/scripts/extract_service.py`'s
docstring, `README.md`, and `AGENTS.md` → *Folder Structure*, where `output/` now says the capture
set is not there and `tests/` says it is. `capture_oracle.py` also stopped naming its own old
path in the manifest it writes.

**Fix 3 — the archive's weight, decided in the open.** It **ships in git**, and the README now says
so under *Archive Entry Format* → *What the archive carries in git*. Measured: **4 218 tracked
files, 52 MB**, of which **4 172 are chunk markdown** (3 931 from the four Britannica EPUBs);
`.git` is 261 MB, so the archive is a third of it. The reason is that the originals do not ship —
`*.pdf`, `*.docx`, `*.epub` are ignored by extension — so the tracked text is the only copy of a
document's content a clone holds; deriving the chunks would leave a clone with checksums and page
maps and no text.

**Fix 4 + 5 — the two script folders and `.crush/`, declared.** `scripts/tasks/` is
`scripts/maintenance/` (`git mv`, with `tests/test_repack_done.py`'s import, the script's own usage
line, `tasks/_Tasks.md`, `tasks/04_Recurring/_Recurring.md` and `00005`'s command line repointed —
its test passes, 5 in 0.01 s). `AGENTS.md` → *Folder Structure* now names `scripts/sounds/`,
`scripts/maintenance/`, `publish_github.py`, `.crush/` and `config_preserve_terms.example.txt`.
`.crush/` is measured as **another tool's state, not this project's**: its log is
`github.com/charmbracelet/crush` structured logging from a run on 2026-12-03, and its `crush.db`
holds `sessions`, `messages`, `files`, `read_files` and the MCP/skill tables. No file in `crates/`,
`ui/` or `scripts/` reads or writes it, and its own `.gitignore` (`*`) keeps it out.

**Measured after all four.** `cargo test --offline --workspace` with `DATA_CRUNCHER_PDFIUM` set —
**0 failed** across 38 suites; the fixture-reading parity jobs `cargo test -p chunk -p editorial -p
chat -- --ignored` — **0 failed** (642.07 s for the largest); `pytest tests -q --ignore tests/e2e`
— **270 passed**; `tests/e2e` — **12 passed, 23 skipped, 0 failed**. Clippy `-- -D warnings` clean
at both roots.

## ✅ Completed — 2026-12-15

**What was done.** The scan ran over every tracked file and the untracked ones a fresh clone would
not have, and produced six findings; all four fixes the reader chose were implemented, and the two
findings that needed no move were declared instead. The regression the first fix's measurement found
(`native::available()` taking the library outside the `OnceLock`, so every document failed once the
release binary caught up with step 8) is fixed and carries a test.

**How to verify.**

```bash
cargo test --offline --workspace                       # 0 failed across 38 suites
cargo test --offline -p chunk -p editorial -p chat -- --ignored   # the fixture-reading parity jobs
pytest tests -q --ignore tests/e2e                     # 270 passed
cargo clippy --offline --locked --workspace --all-targets -- -D warnings   # and the same at ui/
ls legacy                                              # scripts and web_app only — no data folders
```

**What is left.** Nothing in this task. Two housekeeping items belong to a round close, not here:
`02_Done/` holds **25 loose files** against the newest-20 rule (recurring `00005`,
`scripts/maintenance/repack_done.py`), and this session's note is written at the close.

## 📝 Commit Message Drafts

* **Pre-task:** `chore: the organisational audit is opened, naming what it looks at (00251)`
* **Post-task:** `docs: the tree audit lands, with the recommendations it produced (00251)`
* **Fixes:** `fix: the reference takes the project root, and the Pdfium bind is taken once (00251)` — `cbb1611`
* **Fixes:** `refactor: the capture set has one home, and the tree's remaining folders are named (00251)` — `7434b9dc`