# Fifty to One Hundred Keypoint Topics

**Priority:** 00294
**Status:** DONE — 2026-12-19. The carried book, 365 pages over 31 chapters, yields **70** subjects in **9** requests
over 365 pages, **67** of them traceable to a page (**957** per thousand), **3** unplaced, **0** outside the book,
**4** repeating the outline's own titles. The reader opens one from the library list and lands on its pages.
**Created:** 2026-12-15
**Owner:** Agent

**Superseded in part, 2026-12-19 — upgraded, not retired.** The reader: *"The keypoints will not be retired, they will
be upgraded. In the beginning it was defined as 50 to 100 keypoints for any book, but that does not hold true for short
documents OR big books like the holy bible in which 100 keypoints will be too few."* So the **count is retired and the
artefact stays**: the set is unbounded and judged by comprehension, the list remains something the reader explores and
goes deeper into on request, and the graph pre-calculates which chunks each point needs (`00343`, round 5, question 7;
`00349`; `00353`).

## Goal

50–100 keypoint topics per document, beyond the topics its own index yields, stored with the entry and
offered to the reader.

## Context

The reader's item 10: *"To generate from 50 to 100 keypoint topics aside from the topics extracted from the
index so the user can actually have insight about what to chat about when they need to dive deeper."*
`map.yaml` carries the document's own outline; the keypoints are a second, generated set, and each has to be
traceable to a page to be worth offering.

## Steps

1. **Generate them from the chapters**, grounded in the text rather than written free. — `llm/src/keypoints.rs`
   builds the request and `chunk/src/keypoints.rs` holds the record, the parse and the grounding; the reading, the
   writing and the measurement are `cli/src/commands/keypoints.rs` behind `--keypoints-entry NAME`.
   **Per stretch of pages, not per chapter**, because the carried book's map carries **2 781** entries over 365
   pages and one request per entry would be 2 781 calls before a reader opened the book.
2. **Store them in the entry** (`keypoints.json`), each with the page range it belongs to. — written beside the map
   with the manifest refreshed over it, so `--verify-archive` after a run is the proof; the map, the chunks and the
   index are left exactly as they were, because the set is a second set and not a revision of the outline.
3. **Surface them in the web app** — a list the reader picks from, each opening its page range. — `ui/src/keypoints.rs`
   answers two routes (`/api/library/{name}/keypoints` and `/keypoints/{index}`), `Keypoints.svelte` is the list and
   `LibraryDialog.svelte` carries the trigger beside `Summaries` on rows that have a set.
4. **Measure the grounding**: how many are traceable to a page, and how many duplicate the outline's own. — measured
   in the artefact itself: `traceable`, `unplaced`, `outOfRange`, `duplicated`, `traceablePerMille`.

## Verification

- A book yields 50–100 keypoints, each with a page range that resolves in the original. — **70** against the band,
  `inTarget: true`; **67** resolve to a page inside the book's **365**, **0** fall outside it.
- The UI lists them and one of them opens. — **37** tests pass in `ui/`, clippy clean on that root, the frontend
  builds in **321 ms** and `scripts/check_frontend.py` checks **19** stylesheets with **0** issues.

## Notes

- The count is the reader's number, so it is a target with a measured floor rather than a hard promise — a
  14-page booklet will not carry 100. **Nothing is padded to the bound**: the run reports the count against the band
  and exits `1` only when nothing came back at all, the convention `--assess-entry` and `--read-back-entry` carry.

## What the run measured (2026-12-19)

| Figure | Measured |
| --- | --- |
| Subjects generated | **70** (`inTarget: true` against 50–100) |
| Traceable to a page | **67** — `957` per thousand |
| Unplaced / outside the book | **3** / **0** |
| Repeating the outline's own titles | **4** |
| Pages / chapters / requests | **365** / **31** / **9** |

**The ask was cut per stretch after measuring the front-of-book bias** (`cli/src/commands/keypoints.rs`, measured on
the carried book): reading the first 4 000 characters of a stretch's concatenated text put every character in its
front pages — a **41**-page stretch read **four** pages, and the subjects named for its back came back generic
(*"Absolute nature of something"*, *"Something that is observed"*) while the front half of the same run named
*"Static friction coefficient"* and *"Sliding friction coefficient"*. The source is now read per chapter across the
stretch, so every chapter the stretch holds is represented.

**The chapter of a subject is cut at the mark that separates it from a subheading**, measured over every file name in
the archive: **1 389** markdown files, **1 234** carry one such mark, **155** carry none, **none** carry two. So the
cut is at the first one and a name without one keeps its whole title.

**No keyed list**, because **69** of the **70** titles repeat — a keyed `{#each}` would have handed Svelte the same
key twice, so the list is keyed on position and the title is not a key.

**The subjects list is a drill-down inside one dialog** (`UI_Preferences.md` §24), on the standing rule that every
menu-bar icon opens a centred dialog over a blurred background rather than a second window.

## The map/chunk mismatch this turned up

The suite that checks every live entry against its own records went red on one book — **15** map records against
**14** chapter files — and the cause was that the "one map record per chunk" rule had been written on **one** route
only: `--chunk` dropped the records of a merged tail, while the two routes that actually publish an entry
(`ingest`, `run`) threw the survivors away and built their records one per structure entry.

**The rule now lives once, in `crates/chunk/src/merge.rs`** (`merge::keep_survivors`), beside the walk it serves, and
all three routes take it from there. **Measured after the fix**: the book was republished through the corrected route
in **1.23 s**, carrying **14** records against **14** chapter files, and the live library reads **5 of 5** valid. The
previous copy went to `archive/_superseded/`, the rollback store, and the whole workspace re-measured at
**1 057** passed, **0** failed, clippy clean on both roots.

One asymmetry is stated rather than widened: a merged record keeps the **first** page's printed folio, because the
folios are read off an entry's own range before the merge and re-reading them over the wider span would be a change
of its own.