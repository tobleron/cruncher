# The Two Chunk Folders Are Named for What They Carry

**Priority:** 00406
**Status:** DONE — 2026-12-25, filed from the reader's comment of 2026-12-24 and worked in the same turn.
**Stage:** archive
**Created:** 2026-12-25
**Owner:** Agent

## Goal

**The two folders an entry's chunks live in say what they hold**, so a reader who opens `data/archive/<entry>/` can
name where the canonical edition is and where the derived one is without opening a document first.

**The reader's own names, 2026-12-24:** *"we need to do some folder renames to be more accurate / chunks folder will
be asciidoc_chunks_ebook / and the llm folder will be markdown_chunks_llm"* — narrowed the same day: *"sorry make it
chunks_adoc chunks_md more compact this way"*. **The pair that landed is `chunks_adoc/` and `chunks_md/`**, so the two
folders read alike in a listing and differ only in the mark they carry.

## Context

**The two names are the ones the reader's decision 1 made two renderings of one assembly** — AsciiDoc is canonical
and the markdown is derived from it (`00336`), so every reader has to pick between them (`crates/archive/src/lib.rs`
→ `Edition`, `CANONICAL_CHUNKS_DIR`, `DERIVED_CHUNKS_DIR`).

**What the old names hide.** `chunks/` does not say AsciiDoc, and `llm/` does not say markdown — it says who reads
the file, which is a second fact about it and not what it is. A reader meeting `llm/` in a directory listing has to
open a document to learn it holds the derived markdown edition.

**Where the pair is written.** Two constants carry the names, but **8 readers were carrying the literal pair**
(`crates/archive/src/lib.rs` → `is_derived_chunk`'s own note), and the rename reaches the writers, the readers, the
manifest that lists them, the ignore rules, the entries on disk and the documents.

## Steps

1. Rename the two constants and the two manifest entries in `crates/archive/src/lib.rs`.
2. Rename every literal in the Rust crates, `ui/`, `_python_scripts/` and `tests/`, leaving the JSON keys and the
   book-level labels alone — `"chunks": files.len()` is a count and `"source": "chunks"` is a level, not a folder.
3. Rename the folders on disk in every live entry, the oracle capture set and the superseded store, and rewrite the
   `integrity.json` paths with them.
4. Move the ignore rules to the new names.
5. Update the documents that name the folders — `README.md`, `AGENTS.md`, `docs/GLOSSARY.md`,
   `docs/CRUNCHER_REQUIREMENTS.txt`, `docs/base_book_rules.md`.

## Notes

- **The superseded store and the oracle capture set are gitignored**, so their folders move on disk and not in git.
- **`_python_scripts/` is the reference the parity jobs compare against**, so both sides carry the same names or the
  comparison fails on the folder and not on the artefacts.

## Progress

- [x] **Both folders are named for what they carry**, on the reader's own names — narrowed to **`chunks_adoc/`** and
  **`chunks_md/`**. `crates/archive/src/lib.rs` → `CANONICAL_CHUNKS_DIR`, `DERIVED_CHUNKS_DIR`.
- [x] **Every writer and every reader moved with them**, and the two copies still agree. **115 files** rewritten by
  `_python_scripts/rename_chunk_folders.py`, and the workspace suite passes at **exit 0**.
- [x] **The entries on disk and the manifest agree**, verified rather than assumed: `crunch --verify-archive
  Science_of_Everyday_Things_-_Volume_2_-_Real-Life_Physics_3eca697a132ba109` — *"Archive integrity verified … Source,
  map, and chunk SHA-256 checksums match integrity.json."*

## What the rename reached, measured

| | count |
|---|---|
| files rewritten by the pass | **115** |
| live archive entries whose folders moved | **6** ( **12** folders) |
| oracle capture entries moved | **13** |
| superseded entries moved | **39** |
| `integrity.json` manifests rewritten | **7** |
| Rust literals in the two names, before | **163** |
| Python mentions, before | **169** |
| documents, before | **48** |

**The three things the pass leaves alone, and the guard that holds them:**

- **A JSON key or an index** — `"chunks": files.len()` is a count, `"chunks": listings` is a payload field, and
  `document["llm"]` reads the endpoint block. All **10** survive.
- **A book level** — `"source": "chunks"` is the level an open is at (`ui/frontend/src/lib/conversation.js` →
  `BOOK_LEVEL`), not a directory. It survives.
- **A crate path** — `crates/llm/` is the workspace member. All **9** survive, and `README.md`'s crate tree keeps
  `├── llm/`.

**One guard was wrong on the first pass and the suite caught it.** `tmp_good_chunks/`, `tmp_bad_chunks/` and
`pdf_chunks/` were read as the folder, because the test for "part of a longer word" saw the `n` of an escaped `\n` in a
Rust fixture and took it for the tail of an identifier. **Two tests in `crates/cli/src/commands/trace.rs` failed** — the
fixture kept `chunks/a.adoc` while the key it looked up became `chunks_adoc/a.adoc`, so `the_rules_are_counted_per_chapter`
read `None` against `Some(Some(2))` and `both_reports_are_named_and_an_untouched_chapter_reads_as_none` read
`"none recorded"` against the two reports. **A backslash is a boundary and not a letter**, and the character before it
decides it; the three compound names were put back and the pass re-run, which rewrote **2** files.

**Where the old names still stand, and why.** `tasks/` and `sessions/` were left alone: the task files in `02_Done/` are
records and a session file is a dated snapshot, so a citation to `chunks/` there is a citation to the folders as they
were. The pass ran over `crates`, `ui/src`, `_python_scripts`, `tests`, `README.md`, `AGENTS.md`, `docs` and
`.gitignore`.

**`AGENTS.md` names neither folder.** It points at `README.md` → *Archive Entry Format* for the tree, so there was
nothing to move and the pointer is what carries the names.

## Verification

- `cargo test --workspace` — **exit 0**, every suite ok. `cargo clippy --locked --workspace --all-targets -- -D warnings` clean at the workspace root and at `ui/` (`--manifest-path ui/Cargo.toml`).
- `pytest tests/ -q --ignore=tests/e2e` — **268 passed, 2 skipped**. `pytest tests/e2e -q` — **8 failed** on the first run and the cause is **Pdfium unbound**, not the rename: `dlopen(libpdfium.dylib …) (no such file)`. Re-run with `DATA_CRUNCHER_PDFIUM=portable_tools/pdfium`: **12 passed, 23 skipped**, in **984.96 s**.
- `crunch --verify-archive <entry>` over the moved entry — verified, checksums match.
- `git ls-files "data/archive/*/chunks_adoc/*"` — **0**, because `data/archive/*/chunks_adoc/` and `*/chunks_md/` are ignored (`.gitignore` lines **57-58**), and `tests/fixtures/oracle/*/chunks_adoc/` at line **125**.