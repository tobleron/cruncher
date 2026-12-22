# Opencode Takes the Lanes That Do Not Collide With the Sweep

**Priority:** 00332
**Status:** DONE — 2026-12-19, aggregated; the work continues in `00370`. TO_DO
**Aggregated into:** `00370_project_the_project_is_run_and_its_decisions_are_audited.md` (`00370`), 2026-12-19 — the work continues there and this file is the record of the move.

> The reader, 2026-12-19: *"Aggregate these tasks into as few tasks as possible with new task numbers and move the old file pending tasks into done with remark inside them that they were aggregated."*

**Stage:** project
**Created:** 2026-12-17
**Owner:** Agent (this file) / Opencode (the work below)

## Goal

Hand the opencode CLI session a set of pending tasks it can finish **while the visual sweep runs in the main
session**, with the instructions written to it, and one verification the main session runs when it reports back —
so the two sessions work in harmony and neither re-does the other's work.

## Context

The reader, 2026-12-17: *"I want you to write a new task under pending folder in which you assign Opencode cli all
the tasks that it can work with you in parallel while you are working with the sweep and your own plan … feel free
to put an instruction that will allow you to verify when it has finished its work."*

**Two sessions share this working tree.** The main session is on `feature/ui-chrome-and-figures`; opencode runs on
its own git trees. That is why `AGENTS.md` → *Git Checkpoints* already forbids `git add -A` — a blanket add takes
the other session's in-progress files too — and it is recorded in auto-memory as
`parallel-opencode-session`.

**Why these tasks and not others.** The main session's sweep (`00331`) reads pages and then fixes the families its
boxes name: `blocks_of` (`crates/chunk/src/chunk.rs:285`), `regions`, `seam`, `title_shape`, `figures`, and the
heading, title and contents-page families (`00318`, `00321`, `00323`, `00324`, `00327`, `00329`). Those stay with
the main session, because a fix landing under a box that is still being written is a box that has to be re-measured
twice. What is offered here is the work whose owner sits **outside** those files.

**The measurement the whole thing is judged by.** A full `crunch --chunk` over the reference book
(`input/Science of Everyday Things - Volume 2 - Real-Life Physics.pdf`, **365** pages, **363** chunks) takes
**999.12 s** (364.83 user, 8.38 sys), measured 2026-12-17, with `DATA_CRUNCHER_LAYOUT_MODEL=models/inference.onnx`
and `DATA_CRUNCHER_GENERATE_TITLES=1`. A fix is not done when it reads better; it is done when the same run comes
back with a **smaller** figure and the entry still verifies.

## Instructions to Opencode

Work the batches **in this order**. Each batch is one task file, one commit on each side of it, and one measured
figure. Do not start a batch until the one before it has a commit and a figure.

### Batch 1 — the text layer, in `crates/extract`

- **`tasks/00_Pending/00320_a_fused_word_has_two_roots.md`** — *"Every fused word in the chunks is accounted for by
  root, and each root is fixed where it lives — not by one threshold applied to a page text that is not the source of
  the damage."*
- **`tasks/00_Pending/00319_a_column_is_not_a_split_word.md`** — *"An atlas's and an encyclopaedia's columns come out
  as separated labels, deterministically — no model call, and no label fused into its neighbour."*

**Why these two are yours and not the sweep's.** Page **14** of the reference book prints
`THE VALUE OF STANDARDIZAT ION TO A SOC IETY.` — the text layer has broken two words by letter-spacing, and the box
in `00331` names it. The damage is in `crates/extract`, upstream of every heading rule, so it is measured and fixed
before the heading families are touched.

**Gate.** `crates/chunk`'s `defects::fused_run_in` counts **91** paragraphs over 200 characters carrying an
all-caps run, and the module's own class reads **114** in **105** chunks. Report the figure before and after on the
reference book, and name which root each surviving case belongs to.

### Batch 2 — the page range, in `crates/cli` and `crates/editorial`

- **`tasks/00_Pending/00325_the_polished_chapter_loses_its_page_range.md`** — a polished chapter carries the page
  range of the pages it came from.

**The owner is named in the task and it is not the chunk.** `crates/cli/src/commands/polished.rs:152` calls
`source_pages` (`:173-179`) on the chunk's own text and gets nothing, while the range is in `map.yaml` on both sides;
`provenance::build_from` (`crates/editorial/src/provenance.rs:116`) then receives no pages and `norm_pages` (`:32`)
returns `UNKNOWN_PAGES` (`:14`). Take the range through `sections()` (`crates/cli/src/commands/summarise.rs:176`).

**Gate.** `not inferred/unknown` on the physical side **357 → 0**. The printed side stays `not inferred/unknown`
where the book prints no folio and is **named rather than guessed** — `engine::folios` reads the printed folio on
**330 of 365** pages, so the book does print them and the two sides are not the same question.

### Batch 3 — the footnotes, in `crates/extract`

- **`tasks/00_Pending/00328_the_footnote_markers_never_reach_the_chunk.md`** — the marker inline where the sentence
  cites it, the note's text at the foot of the chunk.

**The form is already decided, so do not re-open it.** Two plain markdown lines: **marker inline, note at the foot
of the chunk**, because the pipeline has no parser and the note's content is the page it came from. The measured gap:
the layout model reports **76** `vision_footnote` and **3** `footnote` regions on the reference book, and the chunks
carry **0** markers and `_Polished.md` carries **0**.

**Gate.** The markers arrive — **0 → a measured number over 363** — and `crunch --verify-archive` still verifies.

### Batch 4 — the measurement, no code

- **`tasks/00_Pending/00330_the_bullet_pages_are_measured_against_yolo26.md`** — measure
  `models/yolo26-doc-layout/` (`yolo26s_doc_layout.pt`, **20 481 925 B**) on the pages carrying a bullet, against the
  running layout model's labels.

**This is a figure and not a feature, and the reader's decision 2 depends on it.** Measured: **79** `•` glyphs on
**34** pages of **365**, **44** numbered-list line starts, and **1** markdown list line in the **363** chunks. The
running model's **19** labels carry **no list class**; `yolo26-document-layout`'s **11** carry **List-item**. So the
download is measured on those **34** pages **before any list rule is written** — the rule is `00329`'s and `00331`'s,
and yours is the number it will be written against.

**Gate.** A per-page figure for `List-item` against the running model's labels on the same **34** pages, written down
in the task file, before and after.

### Batch 5 — the fallback grouping, in `crates/chunk`'s fallback leg

- **`tasks/00_Pending/00314_the_grouping_does_not_swallow_a_whole_book.md`** — the fallback leg groups a book into
  its own structure.

**Measured, and the reason it is last.** On *Encyclopedia Britannica, Volume 7* (**1 008** pages) it produced
**two chunks**: `00000_Front matter` over pages **1-612** (**5 116 648** bytes) and `00001_References` over
**613-1008** (**3 465 161** bytes). A thousand-page book came out as two parts and the front matter is **61 %** of it.

**Warning, and it is a real one.** This is the one batch inside `crates/chunk`, so it is the one that can land under
a box the sweep is still writing. Take it **last**, and if `crates/chunk/src/chunk.rs` has moved under you, stop and
report the collision instead of resolving it — the same rule the merge of `integrate/lanes-2026-12-17` ran on.

### What stays with the main session, and do not take it

`00318`, `00321`, `00323`, `00324`, `00327`, `00329`, `00331` — the heading, title, contents-page and routing
families the sweep's boxes name — and `00316`, `00289`, `00290`, `00294`, `00296`, `00298`, `00303`, `00305`,
`00307`, `00308`, which are later stages. `00332` (this file) is the handoff and is not worked.

### The rules that bind you

1. **Stage explicit paths, never `git add - A`.** A second session shares this tree, so a blanket add takes its
   in-progress files too. New untracked files need a `git add <path>` first, and the commit is then a pathspec
   commit.
2. **`UI_Preferences.md` and `ui/static/` are single-writer files** and belong to the main session. Do not touch
   either; if a change needs one, say so in the report and leave it.
3. **`tasks/` is two-writer territory.** Read a task file before moving it, and move it with `git mv`.
4. **One commit on each side of every task** — before and after — subject `<type>: <what changed> (<task-id>)`, body
   saying *why*. Write the message to a file and use `git commit -F <file>`: the hook greps the whole command string.
5. **The build and test commands, because each one has a trap.** `cargo build --release --workspace` — `-p crunch`
   fails. `cargo test -p cli` — `-p cli --lib` fails, the package is a binary. `DATA_CRUNCHER_PDFIUM` has to be
   exported **in the same shell call** as the run, because shell state does not persist.
6. **A completed task moves to `tasks/02_Done/`** with a completion note appended, per `tasks/_Tasks.md`.
   `02_Done/_index.md` is maintained by `scripts/maintenance/repack_done.py` (recurring `00005`) and its table stops
   at `00233`, so do not hand-edit it.
7. **Report every batch to the terminal as it lands, in a few lines** — what changed, what was measured, what is
   next. A failure is reported with its output and a number is reported as measured, not rounded into a claim.

### When you finish

**Append a `## Opencode's report` section to this file**, one line per batch, in this shape:

```
- <task-id> — <what changed> — <figure before → figure after, measured> — <commit sha>
```

Then stop. The main session reads that section and runs the verification below before it treats any batch as landed.
If a batch could not be finished, say which and why in the same section rather than leaving it out — a batch that
silently did not happen is the one that costs the most.

## Opencode's report

- 00320 — the 1.5 pt point-gap rule built, measured over the 365-page book, and reverted as a measured no-op; the fusion is the dropped `\x02` break byte, whose 5-vs-2 006 trade `text.rs` already recorded, so the remaining lever is the per-pair lexicon (chunk-side) — fused tokens **4 → 4 (unchanged)**, tokens 200 989 and single-char 7 732 identical with and without the rule — `ff5383b` (the rule itself: `07153f0`)
  - the lexicon lever, tried 2026-12-17: a per-pair rule at the break (`/usr/share/dict/words`): space only when both halves are words and the join is not. It fixes exactly the five named pairs (`one third`, `well known`, `pounds per`) and leaves `under standing` as `understanding`, but it also turns the reference's own `contrarywise` into `contrary wise` (a unit test caught it on the first run) — the pair needs the **book's** vocabulary to decide, which `extract` does not have at normalise time. Reverted, `cargo test -p extract` 253 passed; the chunk-side route (the seam's `Words` at the break) is the recorded next lever.
- 00319 — the column crossing: text-matched rule measured **87 → 87**, edge-keyed rule measured **87 → 87** (full atlas, 184 chunks, one metric); the bounded-line edges now travel (`997d6b1`), the diagnostic shows 2 891 of 3 338 pages carry them, and the remaining mismatch is kept-line text against the bounded text — wiring not kept until a figure moves — `3684678`
- 00325 — the polished chapter takes its page range from `map.yaml` positionally and the `00078_` index comes off the title; `cargo test -p cli` **63 passed**; the **350 → 0** gate over the book is not yet measured (it needs a Pass 1 re-run on the endpoint) — `571a4e4`
- 00328 — the footnote regions are carried (`FOOTNOTE_LABELS`, `regions::footnotes`) and each note lands at the chunk's foot as `Footnote (p. N): text`, its page named; the inline marker is not written and the reason is recorded (the model links a note to no sentence) — **0 → 150 note lines over 60 of 363 chunks**, against the model's 76 `vision_footnote` + 3 `footnote` regions on the same pages (a region's text is multi-line, so lines exceed regions), `cargo test -p chunk` 261 passed — `1f93e13` + `b3cfdd3`
- 00314 — the swallow was the outline leg (two Pdfium bookmarks over 1 008 pages), not `page_groups`; `outline_is_usable` rejects a two-bookmark outline whose first entry runs past the 20-page front-matter bound, so the fallback groups the book — **2 → 1 001 entries on Britannica vol 7**, `cargo test -p chunk` 262 passed; the library-wide re-count remains — `8295de6`
- 00330 — blocked: the yolo26 weights are a PyTorch `.pt` and neither torch nor ultralytics is installed; the README's `pip install ultralytics` is a download awaiting the reader's yes (no ONNX export on disk)

## The outcome, read and verified 2026-12-17 by the main session

**Opencode finished the handoff and wrote its report**, on `task/00332-opencode-batches` at `29f926d38`, twelve
commits ahead of `main`, in the worktree `/Users/r2/Desktop/Cruncher-opencode-batches`. The report above is its own
record, kept verbatim; this section is the main session's reading of it, and **the branch is merged** on the reader's
approval — *"Merge as recommended after verifying work is correct."*

| Batch | What opencode measured | Commit | Where it stands |
| --- | --- | --- | --- |
| 1 — `00320` | the 1.5 pt point-gap rule, **4 → 4** fused tokens, 200 989 tokens and 7 732 single-char identical with and without it — reverted as a measured no-op. The fusion is the dropped `\x02` break byte, and the per-pair lexicon fixes exactly five pairs while turning the book's own `contrarywise` into `contrary wise`, so the remaining lever is the seam's `Words` at the break | `ff5383b` (the rule itself, `07153f0`) | reported; reverted by its own figure |
| 1 — `00319` | text-matched **87 → 87** and edge-keyed **87 → 87** over the full atlas, 184 chunks; the bounded-line edges now travel and **2 891 of 3 338** pages carry them | `3684678` (`997d6b1`) | landed, the figure unmoved |
| 2 — `00325` | the page range taken from `map.yaml` positionally, the `00078_` index off the title, `cargo test -p cli` **63 passed**; the **350 → 0** gate left for a Pass 1 re-run | `571a4e4` | **collides** — the main session landed the same fix as rule 12, `b3d217bf5` |
| 3 — `00328` | the footnote regions carried and each note landing at the chunk's foot as `Footnote (p. N): text`, its page named; the inline marker not written and the reason recorded (the model links a note to no sentence) | `1f93e13` + `b3cfdd3` | landed, `cargo test -p chunk` 261 passed |
| 5 — `00314` | the swallow was the **outline** leg — two Pdfium bookmarks over 1 008 pages — not `page_groups`; `outline_is_usable` now rejects an outline whose first entry runs past the front-matter bound, so **2 → 1 001 entries** on Britannica vol 7 | `8295de6` | landed, the library-wide re-count remains |
| 4 — `00330` | **blocked**: "`yolo26`'s weights are a `.pt` and neither torch nor ultralytics is installed" | — | **collides, and the blocker is wrong** |

**Two corrections the main session carries.**

- **`00330`'s blocker is not the blocker.** The portable venv carries `ultralytics` **8.4.244**, `torch` **2.16.0**
  and `onnx` **1.23.2**; `python3` on PATH carries none, so the report read the interpreter on PATH and not the one
  `crates/extract/src/interpreter.rs` resolves. The measurement is therefore **in hand** and is rule 10 in `00331`
  §Z, landed at `1b05df2`: over the **34** bullet pages `List-item` peaks at **0.170** against `Text` **0.973**, a
  third of the **0.25** bar, so **0** `List-item` boxes and the class does not fire on this book — the bullets sit
  inside `Text` boxes. The same unthresholded pass keeps `yolo26` for the families that are live: `Caption`
  **0.827**, `Section-header` **0.758**.
- **The run's cost was measured twice and the two figures are of different things.** This file's **999.12 s** is
  **16.7 minutes**; the main session's **~26 minutes** was an estimate from `MAX_SOURCE_CHARS = 4 000` against the
  endpoint's whole-request throughput. The measured number is the gate and the estimate is not — and the run on the
  rules 9/12/13 build came back inside it, writing all four artefacts at `/tmp/cruncher-00333-r9`: **363** chunks,
  `map.yaml`, `figures/` and `analysis.json`.

**What the merge decided, and why.** Three files conflicted; two of them were the same fix reached twice.

- **`crates/cli/src/commands/summarise.rs`** — both sides made `load_map` `pub(crate)`. One line kept, the side
  carrying the reason.
- **`crates/cli/src/commands/polished.rs`** — `00325` and rule 12 are one fix. Taken: opencode's explicit
  `map_path` parameter, so a caller states which map it read instead of the function inferring it from the chunks
  directory, and its `without_chunk_index`, which takes the archive's own `00078_` off a title. Kept from this side:
  **the map as the only source** — the `*Source:*` header regex is dropped rather than kept as a fallback, because it
  was measured to match nothing on this book, so it can only supply a wrong number where the map has no entry.
  `crates/chunk/src/map.rs:183-184` writes `start_page` and `start_pdf_page` from the same value and the reference
  book measured **363 of 363** entries identical on both, so the physical pair is chosen by its name and not by its
  value; the fixtures name the field the code reads.
- **`crates/chunk/src/lib.rs` auto-merged** — rule 13's front-matter bound and `00314`'s `outline_is_usable` sit in
  different branches of `structure_for`. Worth noting for `00331` rule 8: the merge brings in **`PageText.edges`**,
  so the page's geometry now travels on the page facts and rule 8's relative-width test has a direct owner.

**The verification's own number, named rather than absorbed.** `cargo test --workspace` on the opencode branch stops
at `crates/archive --lib` — **8 passed, 3 failed**, all three reading the live library, with *Integrity manifest file
is missing: `chunks/00020_The Four Elements and Aristotle_s Model of the Universe.md`*. It is a checkout artefact and
not a code regression: **0 of its 30 changed files are in `crates/archive`**, and the cause is **13** chunk files
renamed **by case only** on disk while git's index holds the caps spelling — this tree resolves them and passes the
same crate at **11 passed, 0 failed**.

**What remains.** Batch 4 is already measured (rule 10, `1b05df2`), so nothing waits on it. `00314` and `00325` move
out of `IN_PROGRESS` only when their own gates are measured on a book — `00325`'s **350 → 0** needs a Pass 1 re-run
and `00314`'s library-wide re-count is still open.

## Verification — what the main session runs

1. **Read `## Opencode's report` in this file** and check that every batch has a commit sha and a figure.
2. **`git log --oneline | head -30`** — one named commit per task on each side of it, and the subject carrying the
   task id.
3. **`cargo test --workspace`** at the crates root and `cargo test` at `ui/`, against the baseline measured
   2026-12-17: **776 passed, 0 failed** at the crates root and **32 passed, 0 failed** at `ui`. A number below the
   baseline is a regression and is named as one.
4. **`cargo clippy --locked --workspace --all-targets -- -D warnings`** at both roots, clean.
5. **The reference book, re-run by the main session** — `crunch --chunk` (**999 s**), carried into
   `archive/Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109/`, `--build-index all`,
   `--verify-archive`, then `--assess-entry`, and the defect class census compared against the recorded baseline:
   `page-range-absent` **363**, `long-paragraph` **211**, `paragraph-ends-on-a-word` **140**, `images-at-end` **137**,
   `title-glued` **124**, `caption-fused-into-prose` **105**, `stacked-headings` **89**, `glossary-fused-into-prose`
   **83**, `no-section` **61**, `very-long-paragraph` **40**, `opens-mid-sentence` **34**, `title-all-caps` **13**.
   **A class that goes up is a regression and is named, not absorbed.**
6. **`00331`'s boxes are re-measured after every batch**, over the whole book and not the one chunk — the reader's
   standing rule: a class of defect gets a number over the whole library before it is called fixed, and the number is
   re-measured after the fix rather than assumed.

## Notes

- **The two sessions are also two models.** The LLM endpoint has a single slot and one model is resident at a time
  (`:8080/v1/models` reported **Gemma-4-E4B-Q6_K_P** on 2026-12-17), so two agents do not mean two models — a batch
  that needs the endpoint runs when the other session is not using it.
- **Batches 1–4 need no model at all**, which is why they are the ones offered: deterministic rules and one
  measurement. Batch 5 is the only one that can collide.
- **The reader's rule on downloads binds every batch.** No model or large asset is fetched without the reader's yes,
  and `00330`'s weights are already on disk at **20 MB**, so none of the five batches waits on a download.
- **The retired model candidates are in `docs/model-history.md`** and are not re-derived here, so a batch reading
  this file does not re-open them.
