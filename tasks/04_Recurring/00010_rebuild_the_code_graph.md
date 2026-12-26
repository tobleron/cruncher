# 00010 — Rebuild the code graph (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-15
- **Owner:** Claude Code
- **Rules:** `tasks/_Tasks.md` → *Recurring tasks*; `_Recurring.md` → *What a round costs*

## Goal

Keep `graphify-out/` a picture of **this** tree. The graph is what the structural audits read — `00001` (the
architecture pass), `00002` (module/interface seams), `00006` (inconsistency) — and it goes stale exactly like a
build output when nothing runs it: every task moves `crates/`, so a graph built last round names functions that no
longer exist and misses the ones that do.

The reader, 2026-12-15: *"set it up and decide when to run."* This file is the deciding.

## Why it recurs

**Two costs, named rather than smoothed.**

1. **Staleness.** The graph is derived, not source — `graphify-out/` is gitignored (`.gitignore`, measured 22 MB)
   and rebuilt by two commands. A clone has no graph and rebuilds it, the same category as
   `data/archive/*/search_index.json`.
2. **A fourth non-Rust dependency.** `graphifyy` is Python (`uv tool install graphifyy` → **graphify 0.9.130**, two
   executables, `tree-sitter-rust==0.24.2` among the grammars). `AGENTS.md` → *Rust* permits an external engine
   where no Rust equivalent exists and the reason is written down beside it; this one is a **developer tool**, not
   a pipeline stage — nothing in `crates/`, `ui/` or the binary reaches it at run time, and the code mapping runs
   local, deterministic and offline. Beside Pandoc (the measuring stick), Tesseract (`crates/ocr`) and
   `_python_scripts/` (the reference), it is the fourth, and the cheapest of the four because it never runs in the
   product.

## Steps

**Gate:** runs only if the round's diff touched `crates/`, `ui/src/`, `ui/frontend/src/` or `_python_scripts/` — the same
scope `00001` and `00002` are gated on, since those are the audits that read the graph. A gated-out round is
**skipped, not failed**, and the skip goes in the round's session note.

1. **Code only, no LLM.** `graphify update . --force --no-cluster` then
   `graphify cluster-only . --no-label --no-viz`.
   - `--force` is not optional here: `cluster-only` **refuses to overwrite** a graph whose rebuild has fewer nodes
     (*"new graph has 4665 nodes but existing graph.json has 4666 (net -1)"*), and a round that deletes code is
     exactly that case. `update --force`'s own help says so — *"use after refactors that delete code"*.
   - `--no-label` keeps `Community N` placeholders. The named-community pass calls the configured LLM backend, and
     the standing rule is that no model is reached without the reader's yes (`memory` → *No download without
     approval*); the placeholders are fine for a hub list, which is what the audits read.
   - `--no-viz` skips `graph.html` — 359 KB at 5 373 nodes, and it is not read by any audit.
2. **Read the hub list against the round.** `graphify god-nodes --top 12` — every entry should be a symbol this
   project's own documents name. A third-party one means an ignore rule is missing.
3. **Check the graph, not just its shape.** `graphify diagnose multigraph` — 0 dangling endpoints, 0 exact
   duplicates. Self-loops are expected; `graphify cycles` reports the `pub use` re-export pattern as a cycle
   (see the run below), so a cycle count is not a defect count.
4. **Record the counts** in this file's run log. The graph is not committed, so the numbers are the only durable
   record that a run happened.

## Verification

- `graphify-out/graph.json` exists and its node count matches the run log's figure.
- `graphify god-nodes --top 12` carries **no** vendored bundle and **no** data-file key.
- `graphify diagnose multigraph` reports `missing_endpoint_edges: 0` and `exact_duplicate_edges: 0`.
- A query the audits actually ask resolves: `graphify affected <path>::<symbol>` names the callers and tests.

## Run of 2026-12-15 (setup, not a round close)

**Installed and measured.** `uv tool install graphifyy` → graphify 0.9.130. `graphify install` wrote
`~/.claude/skills/graphify/SKILL.md` (**836 lines**) plus `references/`, and **created `~/.claude/CLAUDE.md`**
(3 lines). `--strict` was **not** taken: it blocks the first raw Read or Grep of a session, and this project's
workflows open files before any graph exists.

Three extractions, each measured, and each one narrower than the last:

| run | what was parsed | nodes | edges | communities | `graphify-out/` |
|---|---|---|---|---|---|
| raw, no ignore file | **424** code files | **7 179** | **15 141** | 340 | 20 MB |
| + 3 ignore rules | 9 re-extracted, 1 806 pruned from 32 files, 70 excluded | **5 373** | **11 361** | 273 | 20 MB |
| + `data/archive/` | 63 re-extracted, 715 pruned from 24 files, 42 excluded | **4 666** | **10 284** | **231** | 21 MB |

Cargo introspection held at **11 nodes / 21 edges** throughout. 4 299 non-code files were skipped on the first run
(4 286 docs, 2 papers, 11 images) and 20 files yielded no symbols.

**The finding the ignore rules bought.** `graphify god-nodes --top 12` on the raw graph put **6 of the 12** hubs in
minified vendored bundles — `xs()` (110 edges), `e()` (58), `cm()` (52), `Yu()` (44), `s()` (37), `o()` (36), all
under `ui/static/assets/` (`html2canvas`, `jspdf.es.min`, `purify.es`). A hub list that reads them is a list of a
library. After the rules the top twelve are the project's own:

`DataCruncher` 126, `DocumentChat` 119, `ExtractError` 57, `AppState` 56, `PageFacts` 50, `DocumentSummarizer` 43,
`ArchiveEntry` 34, `Handler` 30, `run()` 28, `OutlineEntry` 27, `Kind` 26, `TempProject` 25.

**Two readings that are not defects.**

- **`graphify cycles --top 8` returned 8** — two length-1 self-edges and six length-2 pairs:
  `chat/src/lib.rs ↔ {budget, prompt, retrieve}`, `editorial/src/lib.rs ↔ {prompt, report, run}`. Those are the
  `pub use` re-export pattern read as a cycle: `chat/src/lib.rs:42-66` re-exports each module while
  `budget.rs:29` does `use crate::text::word_tokens` and `lib.rs:40` declares `pub mod text;`. The list reports the
  re-export shape, not circular dependencies.
- **`graphify update` is not idempotent at the edge level.** Three runs over an unchanged tree reported
  **10 259 → 10 366 → 10 284** edges, and the `update` path warned on **19** files with no symbols where `extract`
  warned on **1** (`crates/chat/src/lib.rs` and the `Cargo.toml` files among them). Node counts are stable; edge
  counts drift. So a **full rebuild is the reference** and an incremental `update` is the cheap round-close path —
  the drift is bounded and visible, not silent.

**What the graph answers immediately.** `graphify affected "crates/chunk/src/map.rs::MapEntry" --depth 1` names the
twelve nodes a change to the entry type touches — `map_records()` in `commands/chunk.rs`, `emit()`, `emit_document()`,
`emit_file()`, and eight tests in `chunk/src/map.rs` — which is `00280`'s blast radius read off the graph instead of
off a grep. `graphify diagnose multigraph` on the same graph: **0 unverified code nodes, 0 dangling endpoints,
7 self-loops, 0 exact duplicates, 0 collapsed same-endpoint edges**.

**Two ambiguities, and they are the tool working.** `graphify callers emit_document` and
`graphify affected MapEntry` both refuse to guess and print the candidates — `emit_document` matches two
definitions, `MapEntry` matches three nodes in different files (`crates/extract/src/engine/map/entries.rs`,
`crates/chunk/src/map.rs`, and a bare `mapentry`). The disambiguated form is
`<path>::<Symbol>`, which is what the verification step above uses.

## Run of 2026-12-23 (a round close, gated in)

**Gate.** The round's diff is **5 085 files over 923 commits** since `round-2`, and it touches `crates/`, so the
task runs rather than being skipped. The scope is handed to every gated task once, as `_Recurring.md` requires.

**Rebuilt, and the counts against the last run.** `graphify update . --force --no-cluster` then
`graphify cluster-only . --no-label --no-viz`, exit 0:

| run | nodes | edges | communities | `graphify-out/` |
|---|---|---|---|---|
| 2026-12-15 (setup, + `data/archive/` ignored) | 4 666 | 10 284 | 231 | 21 MB |
| **2026-12-23 (this round)** | **7 669** | **17 443** | **326** | rebuilt |

The graph grew **3 003 nodes, 7 159 edges and 95 communities** over the December round. That is more than the
December figure's own growth, and the cause is named rather than smoothed: the December run was taken with the
archive ignore rule **not yet** in force, and this round's tree carries the Rust migration's crates and the
newest example tools, which the earlier graph did not hold.

**The verification, all four.** `graphify-out/graph.json` exists and its node count is the run log's **7 669**.
`graphify god-nodes --top 12` carries **no** vendored bundle and **no** data-file key — `DataCruncher` 124,
`DocumentChat` 115, `Form` 83, `ExtractError` 77, `PageFacts` 76, `AppState` 65, `Chunk` 51, `for_paged()` 47,
`classify()` 45, `run()` 45, `DocumentSummarizer` 43, `settle()` 40. `graphify diagnose multigraph` reports
**0** dangling endpoints, **0** exact duplicates, **0** unverified code nodes and **11** self-loops, the expected
reading. `graphify affected "crates/chunk/src/headings.rs::classify" --depth 1` resolves and names **17** nodes:
one production caller, `blocks_of()` at `crates/chunk/src/chunk.rs:882`, and sixteen tests.

**The finding the hub list bought, again.** `Form` is new in the top twelve at **83** edges, and it is the
project's own — `crates/chunk/src/syntax.rs`'s AsciiDoc/Markdown enum, which the canonical-edition rule turns on.
A third-party hub would have meant a missing ignore rule; there is none.

**What the graph read off for the work it was rebuilt for.** The run-in heading rule's blast radius: of the
seventeen nodes `classify()` touches, **fourteen** are run-in tests — `a_line_that_is_only_a_run_in_becomes_the_
heading`, `a_run_in_after_a_sentence_is_still_a_heading`, `a_run_in_with_prose_on_the_same_line_is_split_at_the_
period` and the rest. So reversing that rule is a change to fourteen named tests and one caller, which is the
figure the run-in work is filed against rather than an estimate.

**Two readings that are not defects, again.** The `update` path skipped **13** files with no supported extension
(`.gitignore`, the two web fonts, and an assembled `.adoc` among them) and warned on **20** code files with no
symbols — the `Cargo.toml` manifests and `crates/chat/src/lib.rs`. The AST cache served **177 of 460** files
(**38 %**), and edge counts drift between runs while node counts hold, so a full rebuild stays the reference.

## Run of 2026-12-25 (requested rebuild)

**Gate.** The reader explicitly requested this rebuild.

**Rebuilt.** `graphify update /Users/r2/Desktop/Cruncher --force --no-cluster` then `graphify cluster-only /Users/r2/Desktop/Cruncher --no-label --no-viz`: **8 688 nodes**, **20 165 raw edges**, **20 060 post-build edges**, **351 communities**, `graphify-out/` **46 MB**.

**Verification.** `graphify-out/graph.json` exists and contains **8 688 nodes**. `graphify god-nodes --top 12` carries no vendored bundle and no data-file key. `graphify diagnose multigraph` reports **0 missing endpoints**, **0 dangling endpoints**, **0 exact duplicates** and **0 unverified code nodes**; **11 self-loops** are the expected reading. `graphify affected "crates/chunk/src/headings.rs::classify" --depth 1` resolves to `blocks_of()` and the chapter's tests.

## Run of 2026-12-27 (a round close, under the new trigger)

**Gate.** `_Recurring.md` now triggers on a **count** — one round every 20 commits — and the check reports
**245** commits since `round-2`, so **12** rounds are owed and this one runs. The round's diff is handed to every
gated task once, as the folder requires.

**Rebuilt, and the counts against the last run.** `graphify update . --force --no-cluster` then
`graphify cluster-only . --no-label --no-viz`, exit **0**; the AST cache served **414 of 531** files (**77 %**) and
**117** were extracted:

| run | nodes | edges | communities | `graphify-out/` |
|---|---|---|---|---|
| 2026-12-15 (setup) | 4 666 | 10 284 | 231 | 21 MB |
| 2026-12-23 | 7 669 | 17 443 | 326 | rebuilt |
| 2026-12-25 | 8 688 | 20 165 | 351 | 46 MB |
| **2026-12-27 (this round)** | **9 097** | **20 972** | **375** | **49 MB** |

**The verification, all four.** `graphify-out/graph.json` exists and holds **9 097** nodes.
`graphify god-nodes --top 12` carries **no** vendored bundle and **no** data-file key — `DataCruncher` 118,
`DocumentChat` 111, `Form` 88, `ExtractError` 86, `PageFacts` 77, `AppState` 66, `LineFacts` 64, `Members` 57,
`run()` 56, `for_paged()` 55, `Chunk` 52, `PageText` 44. `graphify diagnose multigraph` reports **0** missing
endpoints, **0** dangling endpoints, **0** exact duplicates, **0** unverified code nodes and **12** self-loops, the
expected reading. `graphify affected` resolves on a named symbol — see below.

**The finding the hub query bought, and it is a name collision.** `graphify affected
"crates/chunk/src/headings.rs::classify" --depth 1` returns **29** nodes and **every one of them is inside
`headings.rs`** — all tests, no production caller. The cause is two symbols named `classify` in one crate:
`headings::classify`, a wrapper, and `page_class::classify`, which answers a `PageClass` and is unrelated. The
production path does not go through the wrapper: `crates/chunk/src/chunk.rs:1108` calls
**`classify_with`**, and `graphify affected "…::classify_with" --depth 1` returns **5** nodes naming
`blocks_of()` at `chunk.rs:1108` as the caller. **So the 2026-12-23 reading is reproducible only when the query
names the function the production code actually calls**, and an audit that asks the wrapper's name is answered
with tests. Recorded rather than worked around: the collision is in the source, and renaming either side touches
the tests that name them.

**Two readings that are not defects, again.** `update` warned on **20** code files with no symbols — the
`Cargo.toml` manifests and `crates/chat/src/lib.rs` among them — and `graphify watch`'s own line reports
**9 097 / 21 083** raw edges against the post-build **20 972**, the collapse the diagnostic accounts for.

**`AGENTS.md`'s figure was stale and is re-measured.** It named the graph at **22 MB**; `du -sh graphify-out/`
reads **49 MB** today. `00006` step 6 — every number a document asserts is re-measured rather than trusted — is the
rule that caught it, and the fix is the document and not the code.

## Notes

- **The document half waits.** `.md`, PDFs and images need a semantic backend, and a graph over the books would
  pre-empt `00286`–`00299`, which decide the figure legs, assembly, citation and review on measurement. So the
  cadence decided here is **code only**, and the semantic pass is not scheduled until that queue lands.
- **`graphify watch <path>`** rebuilds on code changes and would keep the graph fresh without a round — but it is
  a resident process on a machine whose single-slot endpoint is the constraint, so the round-close form is chosen.
- **`graphify merge-graphs`** exists for cross-repo graphs; nothing here needs it, and it is recorded so a later
  session does not re-derive it.