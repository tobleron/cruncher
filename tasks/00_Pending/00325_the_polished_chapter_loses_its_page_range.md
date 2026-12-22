# The Polished Chapter Loses Its Page Range, and Every One of Them Does

**Priority:** 00325
**Back in the queue:** 2026-12-19 — moved out of `01_In_Progress/` on the reader's instruction, because the file carries no stage marker. The status line below is left as it was: the work this file records is not lost, and only the folder changed.

**Status:** IN_PROGRESS — 2026-12-17, measured on Pass 1's own checkpoints over the titled close.
**Stage:** editorial
**Created:** 2026-12-17
**Owner:** Agent

## Goal

A polished chapter carries the page range of the pages it came from, so a reader can go back to the book — which
is the objective the whole pipeline is for (`Objectives.md` → *Needle in a haystack*: an answer that cannot name
the page it came from is not evidence).

## What was measured

Pass 1 (`crunch --polished-entry`, `granite` at `:8080`, `prompt_version editorial-polish-v1`) ran over the
**357** chunks of the titled close. Its checkpoints are the per-chapter record, and over the **350** written at
the time of measurement:

| Measure | Count |
| --- | --- |
| Checkpoints with `not inferred/unknown` in the provenance | **350 of 350** |
| Polished files with a leading `# ` line | **350 of 350** |
| Polished files with the chunk index prepended to the title | **350** — `# 00078_Golf balls are dimpled…` |

Every polished chapter prints

```
<!-- SOURCE PAGE RANGE (original): PDF physical pp. not inferred/unknown; printed pp. not inferred/unknown; chunk=00078_…md; title_page=unknown -->
**Source page range (original document):** PDF physical pages not inferred/unknown; …
```

with the **chunk filename** standing where the page range should be.

## The cause, and it is the plan's own acceptance gate, item 2

`crates/cli/src/commands/polished.rs:174`:

```rust
let pattern = Regex::new(r"\*Source:[^*]*?pages\s+(\d+)\s*-\s*(\d+)\*").ok()?;
```

`source_pages` reads the range off the **chunk's own text**, and the plan's gate named this before the round —
*"No `*Source:*` line — `polished.rs:173-179` reads it for the page range … on this book `map.yaml` already
carries it and the chunk omits it, so verify rather than assume."* Verified, and it fails on every chapter
rather than a few: this book's chunks carry **no** `*Source:*` line, because `map.yaml` holds the ranges instead.
So the fallback is not a rare branch, it is the whole book.

`map.yaml` carries what is needed per entry — `title_pdf_page`, `end_page`, `actual_page_count`, and the printed
page where the book prints one (`summary_page_range_printed` is `null` on this book, so the printed side has no
source and `not inferred/unknown` is the right answer for it).

## The gate, stated before the round

- `not inferred/unknown` on the **physical** side goes **350 → 0**, and the range on a polished chapter is the
  range `map.yaml` names for that chunk.
- The **printed** side stays `not inferred/unknown` where the book prints no folio, and is named rather than
  filled with a guess.
- The chunk index stops standing in the title: the `# ` line is the chunk's own title, not `00078_Golf balls…`.
- `cargo test -p cli` passes and clippy is clean; a re-run over an unchanged entry makes **no request**, which is
  the checkpoint store's own purpose (`.gitignore`, `archive/*/.polished-checkpoints/`).
## Progress, 2026-12-17 (opencode, worktree `../Cruncher-opencode-batches`)

Implemented and committed at `571a4e4`: `read_chunks` pairs chunks with `map.yaml` positionally
(the summariser's pairing) and takes `start_page`/`end_page` from the entry, the header regex
staying as fallback; the `00078_` index comes off the polished title. Measured: `cargo test -p cli`
**63 passed**, a fixture holding the map-derived range, the index strip, and the no-source case;
clippy clean at the workspace root.

**Still open:** the 350 → 0 gate is a statement about Pass 1's own checkpoints over the book, so
it needs a Pass 1 re-run (`crunch --polished-entry`, one request per chapter) with the endpoint
free; the printed side stays `not inferred/unknown` where the book prints no folio, as the gate says.
