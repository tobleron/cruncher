# A Per-Page Confidence Line, in the Archive Entry

**Priority:** 00302
**Status:** IN_PROGRESS
**Created:** 2026-12-15
**Owner:** Agent

## Goal

Store `00280`'s score **per page** in the archive entry, so the review loop can put a single page in the queue and
the agreement score can name a single page as falling short.

## Context

`00280` asks for the score *"per page and per chunk, in the archive entry"*, and step 4 shipped only the
per-chunk half. The reason is recorded there: `map.yaml` is **one entry per chunk** and a chunk spans pages, so a
per-page number is a new artefact in the entry and not a new key on an existing one — and the archive layout is
decided in `docs/adr/`, which `AGENTS.md` says to read before changing it.

Both consumers read pages, and that is why this is a task and not an optional refinement:

- **`00298`** — *"the pages the pipeline is least sure of are shown to the reader, the reader points at what is
  wrong"*. A chapter number narrows the search to a chapter; it cannot put a page in the queue.
- **`00296`** — *"matching 100% accuracy with the original … per book, per page"*, reporting *"the pages that fall
  short, by name"*.

The per-chunk key already in `map.yaml` is `extract::engine::confidence::over` — **the weakest page in the
range**, not the mean — so the per-page number is the same score at the grain it is computed at, and no new
arithmetic is needed. What is needed is a place for it.

## Steps

1. **Record the layout decision in `docs/adr/`** — a new artefact per entry, beside `map.yaml`, and whether it is
   **immutable** (hashed into `integrity.json`, alongside `cksum`, source, map and chunks) or **derived** (added to
   `REBUILDABLE_ARCHIVE_FILES`, the way `search_index.json` is, so a clone without one still verifies).
2. **Write it** — one line per page carrying `n` and the score, emitted by the same pass that already computes it,
   and read back through PyYAML/`serde_json` the way `00280` step 4's key was.
3. **Make it travel** — a compressed entry replaces its loose files with `payload.lzma` + `manifest.json`
   (`docs/adr/lzma-compressed-archive-design.md`), so the artefact has to be in the payload and named in the
   manifest, and `archive::resolve` has to hand it to a reader.
4. **Tolerate its absence in the 13 live entries** — measured 2026-12-15 with `crunch --list-archives`. Either a
   migration (`--migrate-cksum all` is the precedent for a non-destructive rewrite) or the same tolerance
   `verify_integrity` takes of a rebuildable file.
5. **Point `00298` and `00296` at it** — the review queue sorts on the per-page score and the agreement report
   names pages, instead of both working off a chapter figure.

## Verification

- The ADR is written before the layout changes, and `README.md` → *Archive Entry Format* carries the new line.
- `crunch --verify-archive <entry>` passes on an entry that has the artefact and on one that does not.
- A per-page figure over the capture set: pages below the threshold, by book, agreeing with `00280` step 5's
  per-page table (0.90 → **50 of 1 890 pages, 2.6 %**).

## Notes

- **The score is computed, not asked for** — no model call, so the number is available before anything is read.
- Related: `00280` (the score and its weights), `00298` (the review), `00296` (the agreement bar),
  `00290` (vision reads every hard page back — the pair of answers that would fit the weights),
  `00248` (integrity, compression and supersession).

## Progress tracking — archive side, 2026-12-17 (parallel lane, worktree `../Cruncher-00302`)

Status stays **IN_PROGRESS**: steps 1, 3 and 4 (archive side) are done; step 2's emission and step 5's
consumers remain, named below. Branch `task/00302-per-page-confidence` from the main tree's `4a1b36a5f`
(the same base as the `00299`/`00304`/`00313` lanes). The neighbouring Claude session's footprint at last
check was still only `crates/chunk` + `crates/cli` on `00326`; this lane touches `crates/archive`,
`legacy/scripts/archive/`, `docs/adr/` and `README.md` — disjoint from it.

**Step 1 — decided and recorded:** `docs/adr/per-page-confidence.md`. The artefact is **derived/
rebuildable**, like `search_index.json`: `confidence::of` is deterministic arithmetic over page facts
the entry already hashes, so immutability buys no integrity and would fail every existing entry until
migrated. Format: `confidence.tsv`, one `<page>\t<score>` line per page beside `map.yaml`.

**Steps 3–4 — the archive side, both implementations.** `confidence.tsv` joins
`REBUILDABLE_ARCHIVE_FILES` (Rust and Python), is recorded by `core_files`/`archive_core_files` when
present, is packed into `payload.lzma` + `manifest.json` when a compressed entry carries it (Rust packs
via the generic `resolve`; the Python packer enumerates members, so it gained the explicit block), and
its loose copy goes with the other artefacts at compression on both sides. `resolve` already handed
every file back generically; `Members::confidence()` + `parse_confidence` are the typed reader —
strict: a malformed line, bad page/score or a duplicated page is an error naming its line. Absence is
tolerated by `verify_integrity` on the rebuildable rule, so entries predating the line verify unchanged.

**Verification, measured 2026-12-17 in the worktree:** `cargo test -p archive` — **11 passed, 0 failed**,
including `confidence_travels_packed_and_its_absence_is_tolerated`: recorded at 6 checked artefacts,
tolerated at 5 after removal, packed round-trip returning `[(1, 0.95), (2, 0.4)]` through `resolve`.
`cargo clippy --locked -p archive --all-targets -- -D warnings` clean; `cargo check -p cli -p chat`
clean. Python mirror suites (`test_compressed_store`, `test_archive_checksum`,
`test_archive_migration`): **30 passed**. `README.md` → *Archive Entry Format* carries the new line.

**Remaining, recorded rather than claimed:** step 2's *emission* — one `confidence::of` line per page
written into the entry by the chunk pass, beside the per-chunk key at `crates/chunk/src/map.rs:96`.
That crate is the `00326` footprint in the main tree, so the wiring waits for its landing; the ADR names
the exact point. The capture-set figure (step 5's verification: 0.90 → 50 of 1 890 pages) can only be
measured once emission exists, and `00298`/`00296` point at the new artefact after that.