# The Fallback Leg Groups on Meaningful Context, and Titles What It Groups

**Priority:** 00278
**Status:** DONE
**Created:** 2026-12-15
**Owner:** Agent

## Goal

With no outline, a book is grouped by **meaningful context rather than by character count**, and every group the
pipeline invents carries an **AI-generated title that says it was not in the original ebook**.

## Context

The reader, 2026-12-15: *"If there is no TOC to be found a 2000 character target may be reasonable BUT I believe the
better preference grouping a chunk of information based on meaningful context not just character count and also give
AI generated titles to make processing it easier (given that we will mention that this is an enhancement feature
that was not in the original ebook)."*

Today the fallback is arithmetic: `crates/chunk/src/structure.rs` → `page_groups(pages, target_chars)` toward
`DATA_CRUNCHER_PDF_FALLBACK_CHARS` (2000 default, floor 1000), with `crates/extract/src/engine/mod.rs` reading the
variable. **No chunk is split at ingest and no overlap is produced**, and a single page larger than the target is
never split — so a group can exceed the budget, which is why the budget is a target and not a bound.

The reader's point is that a character count is a reasonable *default* and a poor *preference*: a group that breaks
mid-argument is two chunks that neither reader nor model can use, however well it fits the budget.

## Steps

1. **Find the boundary signals** a group can break on: a heading, a page break at a chapter start, a blank page, a
   shift in typeface or script. Measure which of them the stress library actually carries.
2. **Group on the strongest signal present**, and fall back to the character target only where none is — so the
   2000-character rule stays as the floor of the leg, not its definition.
3. **Title every invented group** through the local model, and mark it as an addition: the title carries the
   provenance the chunk already carries (`*Source:*`, and `00246`'s extraction-quality records), so a reader can tell
   an original heading from a generated one.
4. **Keep the archive's rule**: one chunk per `map.yaml` entry, which archive validation requires. So a generated
   title changes the *entry's name*, not the entry's size.

## Verification

- A book with no outline is grouped at signal boundaries, and every generated title is marked as generated.
- The character-count grouping still runs where no signal is present, and the two are told apart in `map.yaml`.

## Notes

- **It touches the parity jobs.** The Python reference groups by the same arithmetic
  (`legacy/scripts/chunking/`), so a change here breaks byte-for-byte parity and the fixtures in
  `tests/fixtures/oracle/` move with it — which is the cost to weigh, not a detail.
- Related: `00277` (the TOC leg), `00276` (the ranges), `00253` (the measured run the long ranges came from).

## Completed, 2026-12-15

### Step 1 — what the stress library carries as a boundary signal

`scripts/quality/evaluate_pdf_structure.py` over the three books with no outline:

| Book | Pages | Heading candidates | Outline candidates | Near-blank pages |
|---|---|---|---|---|
| *A Selection of Poetry by Rumi* | 33 | 0 | 0 | 1 |
| *Spinoza, Practical Philosophy* | 70 | 0 | 0 | 0 |
| *Sacred Geometry* | 18 | 0 | 0 | 1 |

Of the four signals the step names, **one has material**: a blank page, and it is rare — **2 of 121**.
The typography leg proposes nothing because a scan has no font metrics, and the heading pass finds
no numbered or uppercase marker on any of the three.

### Step 2 — the strongest signal present, and the target as the floor

`crates/chunk/src/structure.rs` → `page_groups` now closes a group on two signals, strongest first:

- **a blank page** (`BLANK_PAGE_CHARS`, 40 characters, trimmed) ends the group **before** the blank
  page rather than joining it, so the blank page is never absorbed into a group that then has to be
  named after pages it barely holds;
- **the character target**, unchanged, ends the group when the next page would carry it past.

Where no blank page is present the arithmetic is the target's alone —
`with_no_blank_page_the_arithmetic_is_the_target_alone` asserts the same two groups the leg produced
before the rule existed.

The constant is defined **once**, in `crates/extract`, and re-exported by `crates/chunk`, because the
second fallback leg breaks on the same boundary. That second leg is
`crates/extract/src/engine/map/entries.rs` → `fallback_groups`, reached from `engine/mod.rs` →
`structure_of` when the outline is empty: it decides `page_groups` and supplies the entries the
printed-contents cross-check reads, while `crates/chunk` produces the ranges `map.yaml` records. It
counted **untrimmed** text and had no blank-page rule, so the two legs could break on different
pages. Both now count the trimmed size and both break on a blank page.

**Measured effect on the capture set: none.** The one fallback book in the oracle, *The Biggest
Secret Companion Book*, came through the structure check **245 of 245 entries field for field** — its
page ranges are unchanged by the rule.

### Step 3 — the title, and the mark that does not depend on it

`crates/cli/src/titles.rs` is the generation; the **mark** is the invariant and sits in
`crates/chunk`, so a run with no endpoint still says which names it invented:

- `StructureEntry::generated` — `false` on the outline leg (both push sites), `true` on every group
  `flush` invents;
- `*Title added by the pipeline — not in the original ebook.*` in the chunk, after the `*Source:*`
  line and before the grouped-headings line;
- `title_generated: true` in `map.yaml`, emitted **only when true**, so an outline book's entries
  block stays byte-identical.

`DATA_CRUNCHER_GENERATE_TITLES` (`1|true|yes|on`, the same spelling the vision flag reads) turns the
replacement on; off by default. `MAX_SOURCE_CHARS = 4 000`, `MAX_TOKENS = 48`, temperature 0.0, **one
attempt and no retry** — a title is an addition, so a failed one costs a name and nothing else. A
group with no text is not sent at all.

**Measured end to end**, *Rumi*, 33 pages, `DATA_CRUNCHER_GENERATE_TITLES=1`,
`DATA_CRUNCHER_LLM_MODEL=Gemma-4-E4B-Q6_K_P`:

```
real 8.35     ← the whole `crunch --chunk` run, extraction included
19 of 19 entries carry title_generated: true
19 of 19 chunk files carry the marker
```

Titles the model produced: *Love Poems of Rumi*, *On the Deathbed / This Marriage / Emptiness*, *The
ocean of the soul*, *Attar's story on misapprehensions and change*, *A Star Without a Name and Dark
Wine*, *Gone to the Unseen*, *Departure*.

**One is weak, and it is recorded rather than smoothed.** The first group, pp. 1-3, came back named
*A Selection of Poetry by Rumi* — the **document's** title, not a section's. The mark is right; the
name is the book. Fixing it is a prompt change, not a structural one.

### Step 4 — the name moves, the size does not

The page ranges on *Rumi* are the same with the flag on and off (pp. 1-3, 4-5, …, 32-33), so a
generated title changes the entry's **name** and not its size — one chunk per `map.yaml` entry, which
archive validation requires. The chunk **file names** carry the title, so they move with it; that is
why the flag is off by default and the default run is unchanged
(`with_the_flag_off_no_title_is_asked_for_and_the_run_is_unchanged`).

### The parity cost, measured

| | chunks byte-identical | structure entries |
|---|---|---|
| before the marker | **4 163 of 4 166** | 245 of 245 |
| after marking the capture | **4 166 of 4 166** | 245 of 245 |

The three that differed were *The Biggest Secret Companion Book*'s, the one fallback book in the
capture set.

**The capture was marked, not regenerated**, and the reason is a measurement: the capture's page text
is PyMuPDF's, and a fresh Pdfium run over the archived original differs from it on this book — double
spaces collapsed, mid-sentence line breaks joined, `non-\njudicial` closed to `nonjudicial`.
Re-running would have moved the capture in two ways at once. `/tmp/cruncher-00278/markers.py` inserts
the one line at the product's position, and the parity job then passes on all 4 166.

**And the move is a working-tree one, not a committed one.** `tests/fixtures/oracle/*/chunks/` is
gitignored (`.gitignore:50`) — the 286 MB bulk, against the 68 tracked files beside it. So the three
marked chunk files are local, and **a fresh clone carries no chunk files for the job to diff at all**:
`oracle_parity` reads them from disk and compares bytes, so on a clone it fails on the missing files
rather than on anything this task changed. That is a standing property of the capture set, recorded here
because this task is the one that moved it.

### Tests

`cargo test --workspace` — **408 passed, 0 failed**, which includes
`crates/chunk/tests/two_legs_agree.rs` — five tests running the **same pages through both fallback
legs** and asserting the ranges match, because nothing in the product compares them and
`chunk_parity` is `#[ignore]`d. One of the five caught a wrong expectation of mine rather than a
divergence: an oversized page followed by a blank page gives `1-1` then `2-2` on **both** legs, which
is the blank-page rule working as written.
`cargo clippy --locked --workspace --all-targets -- -D warnings` clean.
`cargo test -p chunk --test oracle_parity -- --ignored` — **4 166 of 4 166**, structure **245 of 245**.
The Python suite — **282 passed, 23 skipped, 0 failed** in 747.78 s, over the reference's matching
changes (`BLANK_PAGE_CHARS`, the blank-page break, the marker line, `title_generated`).

New tests: `the_two_legs_are_told_apart_by_whether_the_name_is_the_documents_own`,
`a_blank_page_ends_the_group_before_it_rather_than_joining_it`,
`with_no_blank_page_the_arithmetic_is_the_target_alone`,
`the_generated_name_is_recorded_on_the_entry_and_only_on_it`,
`an_invented_name_is_marked_as_an_addition_and_a_read_one_is_not`,
`a_generated_name_is_replaced_when_one_arrives_and_left_alone_when_none_does`, and three in
`crates/cli/src/titles.rs`.

### Two gaps, stated

- **The rule fired on exactly one book, and that is measured.** *Sacred Geometry* (18 pages, on the
  fallback leg) went from `00276`'s **14 entries with a largest range of 4 pages** to **15 entries with a
  largest range of 3** — a four-page group closed before the near-blank page step 1 counted on it. Its
  ranges are now `1-2`, `3-3`, … `14-14`, `15-17`, `18-18`. **No other book in the library changed**:
  *Rumi*, which carries a near-blank page as well, produced the same 19 entries and the same largest range
  of 4 before and after, because its blank page was already a boundary. The capture set's one fallback
  book carries none, so the parity fixtures moved on the marker alone and not on a single range.
- **`chunk_parity` still cannot run its book.** It walks `input/` then the archive and asserts the two
  sides' counts agree; it is `#[ignore]`d, so CI has never run it, and `ingest_parity` skips because
  `input/David Icke - …` is not in `input/`. The two fallback legs agree by construction, not by a run.