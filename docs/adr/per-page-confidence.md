# Per-Page Confidence — a Derived Artefact in the Entry

**Task:** 00302 (the per-page confidence line, in the archive entry)
**Status:** Archive side implemented 2026-12-17; the emitting pass is the remaining wiring (see below).
**Created:** 2026-12-17

## Decision

An entry may carry **`confidence.tsv`** beside `map.yaml`: one line per source page,
`<page>\t<score>`, the score being `extract::engine::confidence::of` for that page —
the same arithmetic `00280` step 4 already applies per chunk (there as the weakest
page in the range, `confidence::over`). It is a **derived, rebuildable** artefact:

- recorded in `integrity.json` when present, like `search_index.json`;
- **tolerated when absent** — `REBUILDABLE_ARCHIVE_FILES` on both implementations —
  so every entry written before the line existed verifies unchanged, and a clone
  without one still verifies;
- packed into a compressed entry's `payload.lzma` and named in `manifest.json`
  with the other members, and handed back by `archive::resolve` /
  `Members::confidence()`.

## Why derived, not immutable

The score is deterministic arithmetic over the page facts of the archived original —
`confidence::of` reads `PageFacts` and nothing else. Anything recomputable from
artefacts the entry already hashes gains no integrity from being hashed immutably
itself, and immutability would instead fail verification on every existing entry
until a migration rewrote them. That is exactly the `search_index.json` reasoning
(`00251` Fix 3, the LZMA ADR's addendum), and the score belongs to the same class:
a rebuild costs a pass over facts already on disk, never a model call.

## Format

```
# page	confidence
1	1.0
2	0.4
```

Tab-separated (`<page>\t<score>`), `#` comments and blank lines ignored on read,
pages 1-based physical positions as in `map.yaml`. A malformed line, an unparseable
page or score, or a page appearing twice is a parse error naming its line
(`ArchiveError::Confidence`) — the consumers (`00298`'s review queue sorting on the
per-page score, `00296`'s agreement report naming pages) must never be handed a
silently dropped or guessed value.

## Remaining wiring (recorded, not in this change)

Emission belongs to the pass that already computes the per-chunk value:
`crates/chunk/src/map.rs` (the map entry's confidence key, emitted only when
present via `confidence::over`) writing one `confidence::of` line per page into the
entry before the archive writer records `integrity.json`. That crate is the active
`00326` footprint in the main tree; this ADR and the archive-side handling land
first so the emitter has a format to write to.
