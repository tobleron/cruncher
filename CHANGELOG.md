# Changelog

The releases of **CRUNCHER**, written for a reader rather than for `git log`: grouped by what changed,
newest on top, and phrased around what the reader can see and do.

**The version lives in `VERSION`** at the repository root — one file, and the manifests that have to carry it
(`ui/frontend/package.json`, `ui/Cargo.toml`, and the pipeline workspace's own `Cargo.toml`, whose
`[workspace.package]` version every crate inherits) are asserted equal to it by
`tests/test_docs_consistency.py`, so a bump that forgets one fails a test rather than drifting. A crate may not
hardcode its own version instead of inheriting the workspace's; the same test says so. The git tag for a release is
`v<version>`, cut on the commit that lands it.

**What gets tagged, and nothing else** (task `00236`, 2026-12-13). Two kinds of tag, each with one owner. A
**version tag** `v<version>` is cut on the commit that lands the version, as above. A **round tag** `round-<n>` is
cut at the close of a round of finished deliverable tasks — the moment `tasks/_Tasks.md` → *Running a Recurring
Task* treats as significant — and its message names the tasks it closes and what the round measured. The sequence
continues from the one round-shaped tag that exists (`webui-round-1-close` was round 1), so the next is `round-2`.
Dated snapshots are not made again: `snapshot-2026-11-29` and `webui-design-2026-12-12` are the two that were, and
a tag names a commit while a snapshot names a day — only the first can be checked out again as a state. No remote
exists, so every tag here is a local pointer: cutting or moving one costs nothing and diverges nothing.

## 0.1.0-alpha.1 — 2026-12-13

**Stage: alpha.** The shape is set — pipeline, archive, chat, notes — but interfaces and formats may still move before 0.2.0.

The first numbered release. Everything below is what the app does today.

### Added

- **A free chat web app over the books on the reader's own computer** — read a book, ask it questions, and get
  answers retrieved from the document's own chunks and cited to a chapter and a page range.
- **Extraction that is right before anything is done with the text**: PDF outline and headings drive the chunking,
  image-only pages are OCR'd, and drop caps are restored instead of lost.
- **An archive that survives** — every document is processed once, archived under its SHA-256, verified with
  `sha256sum -c cksum`, and never re-processed for the same bytes.
- **Notes, highlights and summaries** taken from an answer and kept beside it: a note carries the passage it came
  from and scrolls back to it.
- **The reader's own palette set** — 24 palettes, each one a mapping of a published scheme, with the app's own
  motion signature applied by family.
- **A tool rail and the CRUNCHER wordmark** in the right-hand bar: the app is named, and the tools sit under the
  brand rather than in a bar of their own.

### Fixed

- Summarising runs that complete nothing publish nothing, instead of empty summaries with a success exit.
- Retrieval keeps the paragraph that answers the question rather than a heading.
- A compressed archive entry can be verified from inside itself.

### Notes on this release

- The library was cleared to a single re-test entry during the pipeline review (task `00191`); the 45-entry figures
  in the older task records are a baseline of that library, not the current state.
- `search_index.json` is derived, not source: it is gitignored, and a clone without it still verifies.