# The Oversized Modules Are Split to One Concern Per File

**Priority:** 00412
**Status:** TO_DO — 2026-12-27, filed by the recurring architecture audit `00001`, which is now gated on `crates/`.
**Stage:** project
**Created:** 2026-12-27
**Owner:** Agent

## Goal

**Every module carries one concern**, and the four files the reader named are under the standard rather than over
it. The reader, 2026-12-27: *"some modules are oversized it seems 2500+ lines."*

## Context

**Filed by recurring `00001`**, whose short form is *"audit only what the round touched, plus any file over roughly
600 lines"* and whose gate now includes `crates/`. The measurement is in that file's run of 2026-12-27; this task
carries the splits.

**The standard being applied** is `AGENTS.md` → *Engineering Awareness*: *"Size every file for its long-term shape,
not its first draft: when one file starts carrying more than one concern, split it… Prefer new small modules over
growing existing large ones."*

**The count that put `crates/` in the gate.** Measured 2026-12-27: **45** source files over 600 lines — **37** in
`crates/`, **3** in `ui/`, **5** in `_python_scripts/`. The gate as written named the Python half and the UI half
only, so **37 of the 45** sat outside the pass meant to catch them. `crates/chunk` alone carries **19**.

**The test share is measured, and it reframes the complaint.** The four largest files are not one giant function
each; a large part of each is its own tests:

| file | lines | production | tests | test share |
|---|---|---|---|---|
| `crates/chunk/src/chunk.rs` | **2 743** | **1 914** | **829** | 30 % |
| `crates/chunk/src/prose.rs` | **2 264** | **1 281** | **983** | 43 % |
| `crates/chunk/src/headings.rs` | **2 195** | **1 339** | **856** | 39 % |
| `_python_scripts/processing/crunch.py` | **2 232** | — | — | the reference, not the pipeline |

So the split is **not** a move of tests out to an integration target: `crates/*/tests/` reaches only the public
surface, and these tests call private functions — `chunk_name`, `prose_blocks`, `blocks_of` — so moving them would
mean making those public, which widens the interface to shrink the file. The split is by **concern**, inside the
crate.

## The four files, each with its smallest split

**1. `crates/chunk/src/chunk.rs` — 1 914 production lines, 22 functions, five concerns.**

| concern | what is in it | size |
|---|---|---|
| the paged route | `for_paged` | **488** lines |
| the block assembly | `blocks_of`, `prose_blocks`, `block_offset`, `is_display_head`, `is_body_continuation` | **650** |
| the sectioned route | `for_sections` | **31** |
| chapter naming | `normalize_title`, `safe_filename_component`, `chunk_name`, `chapter_digits`, `slug_of`, `anchored_headings`, `targets_of`, `drop_repeated_leading_heading`, `part_of` | — |
| topic marking and closure | `mark_topics`, `close_every_chunk`, `last_prose_part`, `prepend` | — |

**Smallest split:** the two routes leave — `crates/chunk/src/route_paged.rs` and `route_sections.rs` — leaving
`chunk.rs` the chunk type, its naming and the closure pass. That is **519** lines out of a 2 743-line file and the
cleanest boundary in it, because both routes are `pub fn` entries the CLI calls and nothing else in the crate calls
them. **The block assembly is the second split and the harder one**: `prose_blocks` is **331** lines and `blocks_of`
**319**, and they share the `Block` shape with `headings.rs`.

**2. `crates/chunk/src/prose.rs` — 1 281 production lines, 44 functions, no function over 150.**

Forty-four functions is the finding, not any one of them: the file is a collection of repairs — hyphenation,
folios, drop caps, running heads — with no single concern. **Smallest split:** by the defect class each repairs,
taking the ones `crates/editorial` also names. Measure the call graph first (`graphify affected`) before cutting,
because 44 functions in one file means the coupling is inside it.

**3. `crates/chunk/src/headings.rs` — 1 339 production lines, 38 functions, `classify_with` 313 lines.**

**Smallest split:** `classify_with` and the reading it produces leave as `crates/chunk/src/heading_read.rs`. It is
the one function over 150 lines in the file, and the graph gives its blast radius: `graphify affected
"crates/chunk/src/headings.rs::classify_with" --depth 1` returns **5** nodes, naming `blocks_of()` at
`crates/chunk/src/chunk.rs:1108` as its only production caller.

**A name collision the split has to settle.** Two symbols are named `classify` in this crate —
`headings::classify`, a wrapper, and `page_class::classify`, which answers a `PageClass` and is unrelated. The graph
answers `affected` on the wrapper's name with **29 tests and no caller**, which is why the audit query has to name
`classify_with`. Renaming either side touches the tests that name them (`00010`'s run of 2026-12-27 records it).

**4. `_python_scripts/processing/crunch.py` — 2 232 lines, and it is not a pipeline stage.**

**The reference implementation**, which `AGENTS.md` states nothing in the product runs: it is the stick the parity
jobs compare against. **`00001`'s 2026-12-13 run already filed its split** — the PDF structure pass into
`_python_scripts/chunking/`, leaving `DataCruncher` to dispatch — as `00246` step 1. **This task does not re-file
it**; it is listed here so the four largest files are one list and the reader can see which three are the product's
own.

## Steps

1. **Split `chunk.rs`'s two routes** into `route_paged.rs` and `route_sections.rs`, keeping every test with the code
   it tests. Verify: `cargo test -p chunk`, `cargo clippy --locked --workspace --all-targets -- -D warnings` at the
   workspace root.
2. **Split `classify_with` and its reading** into `heading_read.rs`, and settle the `classify` collision by naming
   the wrapper for what it does.
3. **Measure `prose.rs`'s call graph** before cutting it, then split by defect class. This step is the least
   confident of the three and is filed rather than assumed — 44 functions in one file is a coupling finding, and the
   cut has to follow the graph and not the line count.
4. **Re-measure the census after the splits**, with `recurring_check.py`, and put the figures in this file: the
   count over 600, over 1 000 and over 2 000 before and after.
5. **Record the reason** in this file for each split taken and each one left, so a later session does not re-derive
   it.

## Verification

- `crates/chunk/src/chunk.rs` is under the standard it is measured against, and the census `recurring_check.py`
  prints shows it: **45** files over 600 before, and the figure after.
- **No test is lost.** The three modules carry **2 668** test lines between them (829 + 983 + 856); the count after
  the splits is the same number, in a different file.
- `cargo test --workspace` passes and clippy is clean at both roots — the workspace and `ui/`.
- The `graphify affected` query for `classify_with` still resolves to `blocks_of()` as its production caller, and
  the wrapper's query no longer answers with 29 tests and no caller.
- `_python_scripts/processing/crunch.py` is **not** split here, and its own split stays `00246`'s.

## Notes

- **Filed by an audit, not by a defect.** `00001`'s rule is *"Apply the high-confidence ones; file the decisions in
  `00_Pending/`"*, and its 2026-12-13 run filed `00246`, `00247` and `00248` rather than applying them. This file is
  the same reading applied to `crates/`, once the gate admitted it.
- **The check that surfaced it runs every session.** `recurring_check.py` prints the census, so a file crossing the
  threshold is reported rather than noticed — which is the reader's own reason for putting the recurring work in the
  loop: *"if we put the recurring tasks in the loop, you will not forget to do that."*
- **`crates/chunk` is 57 modules and 31 310 lines**, so the crate is already modularised and the finding is three
  files inside it, not the crate's shape.