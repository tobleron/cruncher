# The archive module carries integrity, compression and the superseded store

**Priority:** 00248
**Status:** IN_PROGRESS
**Created:** 2026-12-13
**Owner:** Agent

## Goal

Split `scripts/archive/archive_store.py` (802 lines, 22 module-level functions) so each archive concern has
its own module.

## Context

Filed by recurring `00001` on 2026-12-13 over the round that closed on `round-2`.

`scripts/archive/` holds `archive_store.py` (802 lines) and `compressed_store.py` (the LZMA payload,
`resolve_archive`, `pack`, `unpack`), and `archive_store.py`'s 22 functions cover four concerns:

| concern | functions | lines |
|---|---|---|
| integrity and the manifest | `parse_cksum`, `_bare_digest`, `archive_core_files`, `write_integrity_manifest`, `integrity_manifest_errors`, `verify_archive_contents`, `archive_entry_valid`, `verify_archive`, `verify_checksum`, `migrate_cksum` | ~300 |
| packing into the payload | `collect_archive_members`, `remove_loose_archive_files`, `compress_archive`, `migrate_archive_to_compressed` | ~160 |
| the superseded store | `supersede_archive`, `cleanup_superseded`, `_tree_size`, `prune_superseded` | ~130 |
| reporting and lookup | `build_archive_search_index`, `find_archive_entry`, `list_archives`, `inspect_archive`, `is_live_archive_dir`, `is_superseded_path` | ~210 |

The second row is the one that overlaps `compressed_store.py`: `archive_store.py` gathers members and removes
loose files, `compressed_store.py` packs and unpacks them. Two modules already share one concern.

`AGENTS.md` → *Archive Structure* and `docs/adr/` (the compressed-archive format) are the documents that
describe this layout, and `docs/adr/` says to read it before changing the archive layout.

## Steps

1. Move the packing row into `compressed_store.py`, which already owns `pack` / `unpack` — one module per
   concern, and the member-gathering rule sits next to the payload it feeds.
2. Move the superseded store into `scripts/archive/supersession.py` (`00114`'s prune path and the
   `_superseded` layout live there).
3. Keep `archive_store.py` as integrity, verification, lookup and reporting, which is what its name says.
4. Run `python scripts/processing/crunch.py --verify-archive <entry>` over a live entry and a compressed one,
   and re-run `tests/test_archive_checksum.py`, `tests/test_supersession.py` and
   `tests/test_compressed_store.py`.

## Verification

- Every live archive entry still verifies (`--verify-checksum`, `--verify-archive` on both an uncompressed
  and a compressed entry).
- The three archive test modules pass unchanged.
- `archive_store.py` is under the ~600-line bound `00001` audits against.
- `docs/adr/` and `AGENTS.md` → *Archive Structure* still describe the layout honestly, or are updated in the
  same commit.

## Notes

- The archive layout itself does not change — this is a move inside `scripts/archive/`, not a change to
  `archive/<entry>/`. `00244` Phase 2 ("Rust reads and writes entries the Python version also accepts") is
  the reason to do it before the migration rather than during it.
- `_index.md`-style bookkeeping is not involved: this is the document archive, not `tasks/02_Done/`.

## Completion (2026-12-14)

**What was done.** Three modules, one concern each, and `crunch.py` re-exports the same names as before:

- `collect_archive_members` and `remove_loose_archive_files` moved into `compressed_store.py`, above `pack` —
  the member list now sits next to the payload it feeds and the code that unpacks it.
- `supersede_archive`, `cleanup_superseded`, `_tree_size` and `prune_superseded` moved into a new
  `scripts/archive/supersession.py`, which imports `is_live_archive_dir` / `parse_cksum` from `archive_store`
  (one direction only: nothing in `archive_store` reaches back into it, so no cycle).
- `archive_store.py` keeps cksum, the integrity manifest, verification, lookup, listing and reporting, and
  imports the member list from `compressed_store`. `shutil` and `datetime` left with the code that used them.
- `scripts/processing/crunch.py` pulls the supersession names from the new module; the re-export list is
  unchanged in shape, so `from processing.crunch import parse_cksum` and the `DataCruncher` wrappers hold.
- `GLOSSARY.md`: the *superseded entry* row now points at `supersession.py`, and the *archive store* row names
  all three modules. `README.md` and `docs/adr/` needed no change — they name functions that stayed, and the
  layout itself did not move.

**Deviation from step 1.** `compress_archive` and `migrate_archive_to_compressed` stayed in `archive_store.py`.
Both verify through `archive_entry_valid`, which is integrity-side; moving them would have `compressed_store`
importing `archive_store` at call time and closing the cycle the split is meant to remove. The overlap the task
named — one module gathering members and dropping loose files while another packs and unpacks them — is what
moved; the two wrappers are the pipeline-facing operations that orchestrate both sides.

**Line counts.** `archive_store.py` **802 → 585** (under the ~600 bound), `compressed_store.py` 273 → 367,
`supersession.py` 157.

**How to verify.**

- `pytest tests/test_archive_checksum.py tests/test_supersession.py tests/test_compressed_store.py
  tests/test_archive_migration.py -q` → **41 passed**.
- In a throwaway project dir (`--project-dir`, two copies of one entry so a duplicate group exists):
  `--verify-checksum` and `--verify-archive` on the **uncompressed** entry pass; `--compress-archive` on the
  duplicate then passes both again on the **compressed** one (`payload.lzma` + `manifest.json`, `cksum` plain);
  `--cleanup-superseded` previews then moves, and `--prune-superseded` previews then prunes the bucket, whose
  checksum has a live counterpart. The live library still verifies after all of it; `--list-archives` → 13.
- `pytest tests/test_docs_consistency.py -q` → **14 passed** (the GLOSSARY pointers resolve).

**Run in parallel with.** `00247_chat_carries_the_retrieval_mathematics_beside_the_chat.md` — `scripts/chat/`
against `scripts/archive/`, disjoint file sets, no shared document between them.