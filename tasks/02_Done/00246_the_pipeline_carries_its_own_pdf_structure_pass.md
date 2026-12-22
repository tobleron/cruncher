# The pipeline carries its own PDF-structure pass, and a second TOC parser beside it

**Priority:** 00246
**Status:** DONE (folded into `00249`)
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Give `scripts/processing/crunch.py` (2 184 lines) one concern per module by moving the PDF structure pass
out of it, and settle the two independent TOC parsers the repository now carries.

## Context

Filed by recurring `00001` (architecture audit, short form) on 2026-12-13 over the round that closed on
`round-2`. Two measurements:

1. **`DataCruncher` is 1 716 lines and 54 methods**, of which **1 653 are method bodies**. The concerns it
   mixes, by line range: archive bookkeeping (116–186, 1681–1703), PDF outline and section detection
   (189–614, ~470 lines over 10 methods), page metadata / OCR / drop caps (614–965), non-PDF extraction
   (1 024–1 243), and the driver (`process_document` 314 lines, `chunk_document`, `main` 293 lines).
   `AGENTS.md` → *Engineering Awareness* is the standard: when one file carries more than one concern, split.
2. **Two parsers do the same job.** `crunch.py` parses the outline itself (`extract_pdf_outline` 52 lines,
   `_parse_outline`, `_validate_outline_destinations`, `extract_pdf_pages_from_outline` 61), and
   `scripts/chunking/toc_chunker.py` (662 lines, `TOCChunker` 564) parses it again —
   `_get_outline_v2`, `_parse_outlines_list`, `_parse_outline_list`, `_get_outline_from_text`,
   `calibrate_page_numbers`. They are reached by different commands: `crunche.sh process` runs `crunch.py`
   (`scripts/crunche.sh:87`), `crunche.sh chunk` runs `toc_chunker.py` (`scripts/crunche.sh:141`), and no
   Python module imports `TOCChunker` — `grep -rn 'TOCChunker' scripts tests` returns only a comment in
   `scripts/web_docs.py:173`. So the two can disagree about the same book and nothing catches it.

A third measurement, recorded here because it is the same class: **three LLM transports.**
`chat.py:1581 complete_with_retry` (54 lines, "shared"), `summarize.py:51 _complete` (43) and
`editorial.py:222 _complete` (whose own comment at `editorial.py:221` says it *mirrors*
`DocumentSummarizer._complete`). Only `crunch.py` and `summarize.py` read
`DATA_CRUNCHER_LLM_TIMEOUT_SECONDS`.

## Steps

1. Move the PDF structure pass out of `DataCruncher` into its own module under `scripts/chunking/` —
   outline parsing, destination validation, section detection — leaving `DataCruncher` to dispatch. Prove it
   by re-running `scripts/processing/capture_oracle.py` over one book and diffing `map.yaml` against the
   Phase 0 capture in `output/oracle/`.
2. Decide the two parsers: either `toc_chunker.py` becomes a thin CLI over the moved module, or the
   `chunk` subcommand retires. **This is the developer's decision** — `crunche.sh chunk` is a documented
   command (`README.md:92` names the file), so retiring it is a change to the CLI surface, which task
   `00244` freezes.
3. One LLM transport: `complete_with_retry` and the two `_complete` methods into one module, with the
   no-retry rule (`00217`) as a parameter rather than a second implementation.
4. Re-measure the file sizes after the split and record them.

## Verification

- `map.yaml` for a re-run book is byte-identical to the Phase 0 capture (`output/oracle/<entry>/map.yaml`).
- `cargo test`-equivalent: the Python suite passes (`unittest discover -s tests`), including
  `tests/test_pdf_structure.py`, which reads `crunch.py` today.
- `DataCruncher` carries one concern; the file is under the ~600-line bound `00001` audits against.
- The CLI surface is unchanged, or the change is written down in the task file.

## Notes

- `00244` (Rust migration) freezes the CLI surface and the archive layout, so step 2 has to land before or
  with Phase 2 rather than after it.
- The 20 one-to-two-line forwarding methods in `DataCruncher` (116–186, 1681–1703) are a Middle Man layer over
  `scripts/archive/archive_store.py`, and they have real callers — `capture_oracle.py:141,170` and six test
  files — so deleting them is not a quick fix. Left to this task rather than applied.

## Step 2 decided by the reader — 2026-12-14

**`toc_chunker.py` becomes a thin CLI over the moved module.** The `chunk` subcommand is *not* retired, so the
CLI surface `00244` freezes stays as it is and `README.md:92` keeps pointing at a file that exists. The reader's
reason, in their words: the migration to Rust is the first priority because all of this will change — so the
Python side gets the cheapest change that removes the disagreement between two parsers, not a redesign.

Consequences for the steps above: step 1 (the moved outline module) is the precondition, step 2 is a delegation
rather than a deletion, and step 3 imports the transport `00247` owns rather than writing a third one —
`00247` lands first, so `complete_with_retry` belongs to whichever module it lands in.
## Re-measured against the migration — 2026-12-14

The paths above name the tree as it was before `00244_rust_migration.md` closed: the Python pipeline now
lives under `legacy/scripts/`, and `scripts/` holds what runs. Three of this file's premises moved with it.

1. **`crunch.py` is the reference implementation, not the pipeline.** `legacy/scripts/processing/crunch.py`
   is run by nothing in the product — the parity jobs compare against it and `tests/` exercises it. Splitting
   `DataCruncher` is now work on the oracle rather than on the live path, which is a different reason to do it.
2. **Step 2 has nowhere to delegate to.** `crunche.sh chunk` no longer runs `toc_chunker.py`; it runs
   `crunch --chunk` (`crates/cli/src/commands/chunk.rs`, landed in `c3c86922`). The two parsers already
   disagree, measured by `crates/cli/tests/chunk_parity.rs` over 13 documents: the script segfaults on 7 and
   produces 5 chunks in total, while the Rust pass exits 0 on all 13 and produces 4 166. The delegation the
   reader chose would move a parser that nothing runs.
3. **One LLM transport exists.** `crates/llm` is one client for every stage, and `00247`'s retrieval maths
   sits beside `crates/chat`, so step 3's three transports are a Python-side fact with no Rust counterpart.

What survives is the structure question itself, and it now has an owner: `00249_the_pdf_engine_moves_to_rust_with_the_python_parity_job.md` — which engine reads the outline, and what the pipeline does with what it finds. `scripts/quality/evaluate_pdf_structure.py` stays as the read-only diagnostic (task `00246`'s subject, per `AGENTS.md`).

**So this file is folded into `00249`, or postponed.** Both are the reader's call; neither is applied here, because folding it would close a task whose step 2 the reader decided in favour of a CLI that now runs in Rust.

## Closed by fold into `00249` — 2026-12-14

Taken as the reader's recommended action (*"Take recommended action given that migration to rust should be first priority as all of that will change"*): the migration is first priority, and the surviving question — which parser reads the outline, and what the pipeline does with what it finds — is owned by `00249_the_pdf_engine_moves_to_rust_with_the_python_parity_job.md`, whose steps 1–5 answer it over the whole library. Step 2's delegation target (`toc_chunker.py`) is no longer a parser the product runs (`crunche.sh chunk` runs `crunch --chunk`, landed in `c3c86922`), so delegating to it would move code nothing executes.

What is *not* inherited: step 1's module split (of `DataCruncher`) stays Python-side reference work and is not folded — `legacy/scripts/` is the parity reference, and splitting the oracle would move the thing the parity jobs diff against. Step 3 (the three LLM transports) is closed independently by `crates/llm` and `00247`. Step 4's re-measurement is superseded by `00244`'s recorded file sizes.

`scripts/quality/evaluate_pdf_structure.py` stays where `AGENTS.md` → Folder Structure puts it — the read-only structure diagnostic, task `00246`'s subject.
