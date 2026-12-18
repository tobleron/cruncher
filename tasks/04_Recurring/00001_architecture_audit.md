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

**Gate:** runs only if the round's diff touched `scripts/`, `ui/src/` or `ui/frontend/src/` (`_Recurring.md` table). One shared diff read for the round.


**Measured cost of the full pass** (2026-12-13, one `improve-codebase-architecture` sweep of the whole
repo): **5 747 s** wall-clock (96 min) and **83.9k** subagent tokens. The short form is the same audit
with the scope cut and **no sub-agents**:

1. Audit only what the round touched (`git diff --name-only <previous round close>..HEAD`), plus any file
   over roughly 600 lines.
2. One pass, no second opinion and no parallel axis: file, the concern it mixes, and the smallest split
   that restores one concern per file.
3. Apply the high-confidence ones; file the decisions in `00_Pending/`.
4. Name the files **not** covered, so the next round can take them.

**Stop rule:** one pass, no sub-agents. The full sweep — both halves, every module, parallel agents — is
parked in [`03_Postponed/00238_architecture_audit_full_pass.md`](../03_Postponed/00238_architecture_audit_full_pass.md)
and runs when the project is complete.

## Steps

1. Run the `improve-codebase-architecture` skill over the repo.
2. Cover both halves separately: the Python pipeline (`scripts/processing/`, `scripts/chat/`) and the
   Rust + Svelte UI (`ui/src/`, `ui/frontend/src/`).
3. For each finding: file, the concern it mixes, and the smallest split that restores one concern per
   file — `AGENTS.md` → *Engineering Awareness* is the standard being applied.
4. Report findings; act on them only when the user asks, or when a finding blocks the next task.

---

## Run of 2026-12-13 — the round that closed on `round-2` (short form)

**Scope:** `git diff --name-only webui-round-1-close..HEAD` plus every file over ~600 lines in the two
halves (`scripts/`, `ui/src/`, `ui/frontend/src/`). **Six files clear 600 lines and all six were touched by
the round** — so the scope cut and the size rule pick out the same set:

| file | lines | what it carries |
|---|---|---|
| `scripts/processing/crunch.py` | **2 184** | `DataCruncher`, 54 methods, 1 716 of them method bodies |
| `scripts/chat/chat.py` | **1 634** | `DocumentChat`, 37 methods, 1 259 lines, plus 14 free functions beside it |
| `scripts/archive/archive_store.py` | **802** | 22 module functions across four concerns |
| `ui/frontend/src/App.svelte` | **761** | down from 992 by `00233`; the remaining mix |
| `scripts/chunking/toc_chunker.py` | **662** | `TOCChunker`, 564 lines |
| `scripts/summarizing/summarize.py` | **628** | `DocumentSummarizer`, 468 lines |

### Findings, each with the smallest split

1. **`crunch.py` mixes five concerns.** Archive bookkeeping (lines 116–186, 1 681–1 703), the PDF outline and
   section-detection pass (189–614, ~470 lines over 10 methods), page metadata / OCR / drop caps (614–965),
   non-PDF extraction (1 024–1 243) and the driver (`process_document` **314 lines**, `main` **293**).
   Smallest split: the PDF structure pass into `scripts/chunking/`, leaving `DataCruncher` to dispatch.
   **Filed → `00_Pending/00246`.**
2. **Two parsers do the same job, and nothing compares them.** `crunch.py` parses the outline itself
   (`extract_pdf_outline` 52 lines, `_validate_outline_destinations` 35, `extract_pdf_pages_from_outline` 61);
   `toc_chunker.py` parses it again (`_get_outline_v2`, `_parse_outlines_list`, `_parse_outline_list`,
   `_get_outline_from_text`, `calibrate_page_numbers`). No Python module imports `TOCChunker` — the only hit
   outside the file is a comment at `scripts/web_docs.py:173` — and they are reached by different commands:
   `crunche.sh process` runs `crunch.py` (`scripts/crunche.sh:87`), `crunche.sh chunk` runs `toc_chunker.py`
   (`scripts/crunche.sh:141`). Two answers to "what are this book's chapters" can disagree and no test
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
   **172** lines. Smallest split: `scripts/chat/retrieval.py` and `scripts/chat/evidence.py`.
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
`scripts/archive/archive_store.py` (lines 116–186 and 1 681–1 703). They are not dead: `capture_oracle.py:141`
and `:170` call `compute_checksum` and `build_archive_search_index`, and six test files call
`compute_checksum`, `migrate_cksum`, `build_search_index` and friends. Deleting the layer means repointing
those callers, which is task-sized work — so it is recorded in `00246`'s Notes rather than applied here.

### Files not covered by this run

`scripts/chat/budget.py`, `modes.py`, `scripts/chunking/chunk_cleanup.py`, `chunk_format.py`,
`scripts/quality/`, `scripts/sounds/`, `scripts/extract_service.py` (untracked, the migration's Phase 1),
`tests/` (not a live path), and the whole `ui/frontend/src` tree beyond `App.svelte` — `00238` carries the
full pass.

## Verification

- The report names files, not vibes: every finding has a path and a concrete split.
- No file in this folder moved to `02_Done/`.

## Notes

Installed 2026-12-11 alongside `00002`. Snyk flagged the audit skill CRITICAL at install time; the
two skills are the standing pair for this folder.