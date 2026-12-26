# 00001 — Architecture audit (recurring)

- **Status:** RECURRING
- **Created:** 2026-12-11
- **Owner:** Claude Code
- **Skill:** `mattpocock/skills@improve-codebase-architecture`

## Goal

Walk the whole repo with the architecture skill and report where the structure has drifted: modules
that carry more than one concern, seams in the wrong place, deep modules that grew shallow.

## Why it recurs

Runs after every round of completed tasks (when `00_Pending/` is empty). It never completes — the
structure is re-audited each round, so the file stays here.

## Short form — what actually runs every round

**Gate:** runs only if the round's diff touched `crates/`, `_python_scripts/`, `ui/src/` or `ui/frontend/src/` (`_Recurring.md` table). One shared diff read for the round, computed once by `_python_scripts/maintenance/recurring_check.py`.

**`crates/` joined the gate on 2026-12-27, and the measurement is the reason.** The gate as written named the Python half and the UI half only, while **37 of the 45** source files over 600 lines sit in `crates/` — so the pass meant to catch the oversized modules was gated away from all of them. The reader raised it directly: *"some modules are oversized it seems 2500+ lines."* Measured that day: **45** files over 600, **7** over 1 000, **4** over 2 000, and the four largest are `crates/chunk/src/chunk.rs` **2 742**, `crates/chunk/src/prose.rs` **2 264**, `crates/chunk/src/headings.rs` **2 194** and `_python_scripts/processing/crunch.py` **2 232**.

**Step 1 is now a measured census and not a recall** — `recurring_check.py` prints the counts by area and the largest files, and `tests/test_recurring_check.py` asserts the three largest figures against the tree, so the number a round works from cannot drift from the tree it is read from.


**Measured cost of the full pass** (2026-12-13, one `improve-codebase-architecture` sweep of the whole
repo): **5 747 s** wall-clock (96 min) and **83.9k** subagent tokens. The short form is the same audit
with the scope cut and **no sub-agents**:

1. Audit only what the round touched (`git diff --name-only <previous round close>..HEAD`), plus any file
   over roughly 600 lines — the census `recurring_check.py` prints, over **all four** areas including `crates/`.
2. One pass, no second opinion and no parallel axis: file, the concern it mixes, and the smallest split
   that restores one concern per file.
3. Apply the high-confidence ones; file the decisions in `00_Pending/`.
4. Name the files **not** covered, so the next round can take them.

**Stop rule:** one pass, no sub-agents. The full sweep — both halves, every module — is
parked in [`03_Postponed/00238_architecture_audit_full_pass.md`](../03_Postponed/00238_architecture_audit_full_pass.md)
and runs when the project is complete, and then it runs **in the foreground too** (reader, 2026-12-26: *"no
background task using the model. All foreground"*): the two halves are taken one after the other in the session, not
as parallel agents, so its cost is the sum of the two passes and not their overlap.

## Steps

1. Run the `improve-codebase-architecture` skill over the repo.
2. Cover **four** areas separately, not two: the pipeline (`crates/`), the reference (`_python_scripts/`), the Rust
   backend (`ui/src/`) and the Svelte frontend (`ui/frontend/src/`). The two halves this file named before
   `00244` left the twelve crates out of the audit entirely, which is how **37** of the 45 oversized files came to
   sit outside it.
3. For each finding: file, the concern it mixes, and the smallest split that restores one concern per
   file — `AGENTS.md` → *Engineering Awareness* is the standard being applied.
4. Report findings; act on them only when the user asks, or when a finding blocks the next task.

---

## Run of 2026-12-13 — the round that closed on `round-2` (short form)

**Scope:** `git diff --name-only webui-round-1-close..HEAD` plus every file over ~600 lines in the two
halves (`_python_scripts/`, `ui/src/`, `ui/frontend/src/`). **Six files clear 600 lines and all six were touched by
the round** — so the scope cut and the size rule pick out the same set:

| file | lines | what it carries |
|---|---|---|
| `_python_scripts/processing/crunch.py` | **2 184** | `DataCruncher`, 54 methods, 1 716 of them method bodies |
| `_python_scripts/chat/chat.py` | **1 634** | `DocumentChat`, 37 methods, 1 259 lines, plus 14 free functions beside it |
| `_python_scripts/archive/archive_store.py` | **802** | 22 module functions across four concerns |
| `ui/frontend/src/App.svelte` | **761** | down from 992 by `00233`; the remaining mix |
| `_python_scripts/chunking/toc_chunker.py` | **662** | `TOCChunker`, 564 lines |
| `_python_scripts/summarizing/summarize.py` | **628** | `DocumentSummarizer`, 468 lines |

### Findings, each with the smallest split

1. **`crunch.py` mixes five concerns.** Archive bookkeeping (lines 116–186, 1 681–1 703), the PDF outline and
   section-detection pass (189–614, ~470 lines over 10 methods), page metadata / OCR / drop caps (614–965),
   non-PDF extraction (1 024–1 243) and the driver (`process_document` **314 lines**, `main` **293**).
   Smallest split: the PDF structure pass into `_python_scripts/chunking/`, leaving `DataCruncher` to dispatch.
   **Filed → `00_Pending/00246`.**
2. **Two parsers do the same job, and nothing compares them.** `crunch.py` parses the outline itself
   (`extract_pdf_outline` 52 lines, `_validate_outline_destinations` 35, `extract_pdf_pages_from_outline` 61);
   `toc_chunker.py` parses it again (`_get_outline_v2`, `_parse_outlines_list`, `_parse_outline_list`,
   `_get_outline_from_text`, `calibrate_page_numbers`). No Python module imports `TOCChunker` — the only hit
   outside the file is a comment at `_python_scripts/web_docs.py:173` — and they are reached by different commands:
   `crunche.sh process` runs `crunch.py` (`_python_scripts/crunche.sh:87`), `crunche.sh chunk` runs `toc_chunker.py`
   (`_python_scripts/crunche.sh:141`). Two answers to "what are this book's chapters" can disagree and no test
   catches it. **Same task, step 2 — and the retirement half is the reader's call**, because `crunche.sh chunk`
   is a documented command (`README.md:92` names the file) and `00244` freezes the CLI surface.
3. **Three LLM transports.** `chat.py:1581 complete_with_retry` (54 lines, documented as "shared"),
   `summarize.py:51 _complete` (43) and `editorial.py:222 _complete`, whose own comment at `editorial.py:221`
   says it *mirrors* `DocumentSummarizer._complete`. Only two of the three read
   `DATA_CRUNCHER_LLM_TIMEOUT_SECONDS`. Smallest split: one transport with the no-retry rule (`00217`) as a
   parameter. **Filed → `00246` step 3 and `00247`'s Notes**, whichever lands first owns it.
4. **`chat.py` keeps the retrieval mathematics beside the chat.** The 14 module-level functions (~190 lines)
   carry no class state — ranking, fusion, evidence fitting, query resolution, vector maths — and inside the
   class the payload-shaping pair alone is `_prepare_summary_payload` **163** and `prepare_question_payload`
   **172** lines. Smallest split: `_python_scripts/chat/retrieval.py` and `_python_scripts/chat/evidence.py`.
   **Filed → `00247`.**
5. **`archive_store.py` carries four concerns**, and one of them is already shared with another module: the
   packing row (`collect_archive_members`, `remove_loose_archive_files`, `compress_archive`,
   `migrate_archive_to_compressed`, ~160 lines) sits beside `compressed_store.py`, which owns `pack` /
   `unpack`. Smallest split: the packing row into `compressed_store.py`, the superseded store into
   `supersession.py`. **Filed → `00_Pending/00248`.**
6. **`App.svelte` is the one that moved this round** (992 → 761 by `00233`, ten `ui/src` modules and
   `lib/` 19 → 28). What is left is the conversation store, the send cycle and the labelling — the same
   in-place-mutation finding `00006` and `00007` both recorded. **Not filed**: `00002` owns the seam and
   `00239` carries the full pass.

### A Middle Man measurement, recorded rather than applied

Twenty of `DataCruncher`'s methods are two-to-three-line forwardings onto
`_python_scripts/archive/archive_store.py` (lines 116–186 and 1 681–1 703). They are not dead: `capture_oracle.py:141`
and `:170` call `compute_checksum` and `build_archive_search_index`, and six test files call
`compute_checksum`, `migrate_cksum`, `build_search_index` and friends. Deleting the layer means repointing
those callers, which is task-sized work — so it is recorded in `00246`'s Notes rather than applied here.

### Files not covered by this run

`_python_scripts/chat/budget.py`, `modes.py`, `_python_scripts/chunking/chunk_cleanup.py`, `chunk_format.py`,
`_python_scripts/quality/`, `_python_scripts/sounds/`, `_python_scripts/extract_service.py` (untracked, the migration's Phase 1),
`tests/` (not a live path), and the whole `ui/frontend/src` tree beyond `App.svelte` — `00238` carries the
full pass.

## Run of 2026-12-27 — the first round under the count trigger (short form)

**Scope.** `git diff --name-only round-2..HEAD` — **245** commits — plus every file over 600 lines in **all four**
areas, the census `recurring_check.py` prints. **45** files clear the line: **37** in `crates/`, **3** in `ui/`,
**5** in `_python_scripts/`. **37 of the 45 were outside the gate this pass ran under before this round**, which is
the finding the reader raised: *"some modules are oversized it seems 2500+ lines."*

**`crates/chunk` is 57 modules and 31 310 lines**, so the crate is modularised and the finding is three files
inside it, not its shape:

| file | lines | production | tests | test share | what it carries |
|---|---|---|---|---|---|
| `crates/chunk/src/chunk.rs` | **2 743** | **1 914** | **829** | 30 % | 22 functions, **five** concerns |
| `crates/chunk/src/prose.rs` | **2 264** | **1 281** | **983** | 43 % | 44 functions, no defect class shared |
| `crates/chunk/src/headings.rs` | **2 195** | **1 339** | **856** | 39 % | 38 functions, `classify_with` **313** |
| `_python_scripts/processing/crunch.py` | **2 232** | — | — | — | the reference, not the pipeline |

**The test share is the measurement that reframes the complaint**, and it is recorded because it changes the split.
The four largest files are not one giant function each — **30 %** to **43 %** of each is its own tests — so the split
is not a move of tests into `crates/*/tests/`, which reaches only the public surface while these tests call private
functions (`chunk_name`, `prose_blocks`, `blocks_of`). Widening the interface to shrink the file is the wrong trade,
and the split is by concern inside the crate.

### Findings, each with the smallest split

1. **`chunk.rs` carries five concerns in 1 914 production lines.** The two routes (`for_paged` **488**,
   `for_sections` **31**), the block assembly (`blocks_of` **319**, `prose_blocks` **331**, plus
   `block_offset`, `is_display_head`, `is_body_continuation`), chapter naming (nine functions), and topic marking
   with closure (`mark_topics`, `close_every_chunk`, `last_prose_part`, `prepend`). **Smallest split: the two routes
   leave**, into `route_paged.rs` and `route_sections.rs` — **519** lines out, and the cleanest boundary in the file
   because both are `pub fn` entries the CLI calls and nothing else in the crate calls them. **Filed →
   `00_Pending/00412` step 1.**
2. **`headings.rs` has one function over 150 lines and its blast radius is measured.** `classify_with` is **313**
   lines and `graphify affected "crates/chunk/src/headings.rs::classify_with" --depth 1` returns **5** nodes naming
   `blocks_of()` at `crates/chunk/src/chunk.rs:1108` as its only production caller. **Smallest split: the classifier
   and its reading leave as `heading_read.rs`. Filed → `00412` step 2.**
3. **`prose.rs` is 44 functions with no shared defect class**, and no function over 150 lines — so the finding is
   the collection, not a cut. **Filed → `00412` step 3**, and that step is marked the least confident of the three:
   the call graph has to be measured before the cut, because 44 functions in one file means the coupling is inside
   it and the line count does not say where it is.
4. **A name collision the graph exposed, recorded rather than applied.** Two symbols are named `classify` in one
   crate — `headings::classify`, a wrapper, and `page_class::classify`, answering a `PageClass`. `graphify affected`
   on the wrapper's name returns **29 tests and no caller**, so the audit query has to name `classify_with` to see
   the production path at all. Renaming either side touches the tests that name them. **Recorded in `00412` step 2
   and in `00010`'s run of the same day.**
5. **`crunch.py` is not re-filed.** `00246` step 1 already carries its split, and it is the reference implementation
   rather than a pipeline stage. It is named in `00412` so the four largest files are one list.

### Files not covered by this run

`crates/cli` (5 files over 600), `crates/extract` (3), `crates/editorial` (3), `crates/summarize` (2),
`crates/publish` (2), `crates/llm`, `crates/chat`, `crates/archive` (1 each), the five `_python_scripts/` files, and
`ui/`'s three. `00412` carries the four largest; the rest are named here so the next round can take them, and the
full sweep is parked in `00238`.

## Verification

- The report names files, not vibes: every finding has a path and a concrete split.
- No file in this folder moved to `02_Done/`.

## Notes

Installed 2026-12-11 alongside `00002`. Snyk flagged the audit skill CRITICAL at install time; the
two skills are the standing pair for this folder.