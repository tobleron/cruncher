# LZMA Compressed Archive — Design & Format

**Task:** 029 (LZMA compressed archive design and format)
**Status:** Implemented (tasks 030/031/033). Recorded as an ADR by task `00214` (2026-12-13);
the addendum below records the decisions measured since.
**Created:** 2026-11-30
**Format unchanged by the migration:** task `00244` (2026-12-14) moved the implementation to Rust —
`pack` / `unpack` / `is_compressed` below are `crates/archive/src/writer.rs` and `crates/archive/src/lib.rs`
(`resolve`, `is_compressed`), and the readers in §9 are `verify_integrity`, the CLI's inspect/quality commands
and `crates/chat/src/retrieve.rs`. The names in the body are the Python ones the record was written against.

## Addendum (2026-12-13, task `00214`)

Decisions measured after implementation, recorded here rather than in prose
duplicated across the README:

- A compressed entry has **no `integrity.json` by design** — `manifest.json`
  is its per-artefact record. Calling it "legacy" was wrong (task `00205`);
  `verify_archive` now names the format, and `--verify-checksum` resolves
  the payload because `sha256sum -c cksum` cannot work inside an entry
  whose `original.*` lives in `payload.lzma`.
- `search_index.json` is a **derived, rebuildable** artefact: gitignored,
  tolerated when absent from an integrity manifest, reproduced
  byte-identically by `--build-index` (task `00211`).
- `cksum` stays plain (the identity key) in both layouts; verification of
  the contents goes through `resolve_archive()` for compressed entries.

## Goal

Store the archive's generated/derived artifacts LZMA-compressed so that large
archives (many chunks, full polished document, summaries, the original source)
occupy far less disk space, while keeping the identity key (`cksum`) and a small
manifest uncompressed for fast lookup. Compressed data is decompressed **only
when referenced** by the app. Must be **backwards compatible** with existing
uncompressed archives.

User directive (2026-11-30):
> "the original document first pass full document and the summary and any
> metadata files needed for the operation of the app will be lzma compressed
> (medium effort) and uncompressed only when referenced. The cksum of the
> original pdf/epub/document surviving and matched will tell the app that this
> is already archived."

## 1. Current (uncompressed) layout

```
data/archive/<doc>_<checksum16>/
├── cksum              # "sha256  filename.pdf"  — identity key (plain)
├── integrity.json     # sha256 of every artifact
├── map.yaml           # chapter/section -> page range map
├── original.pdf       # copy of the source
├── chunks_adoc/            # chunk_001_*.md ... (the core content, often many files)
├── _Polished.md       # (if --polished) first-pass full document
├── polished_chapters/ # (if --polished)
└── summaries/         # (if summarized)
    ├── summary.md
    └── summary.json
```

## 2. Proposed (compressed) layout

```
data/archive/<doc>_<checksum16>/
├── cksum              # "sha256  filename.pdf"  — identity key (PLAIN)
├── manifest.json      # small uncompressed JSON manifest (PLAIN)
├── payload.lzma       # LZMA-compressed tar of all artifacts (see §5)
└── (no other loose files)
```

### What is plain vs compressed

| File | Storage | Rationale |
|---|---|---|
| `cksum` | **plain** | Identity key. Read on every archive lookup; must not require decompression. |
| `manifest.json` | **plain** | Tiny. Lists members + checksums + compression params. Needed to unpack safely. |
| `original.pdf` (or `.epub`/`.docx`/`.txt`/`.html`) | **compressed** (in payload) | Largest single file; only needed on demand (verification, re-extraction). Its checksum is in `cksum` + manifest. |
| `map.yaml` | **compressed** | Needed for chat retrieval; decompressed on demand. |
| `chunks_adoc/*.md` | **compressed** | Core content; decompressed on demand. |
| `figures/*.png` | **compressed** | The pictures the chunks cite (task `00287`); derived from the original, so the same category as `chunks_adoc/`. `pack_entry` walks every member, so no rule here changes for them — the row records that they are covered. |
| `_Polished.md` | **compressed** | First-pass full document; decompressed on demand. |
| `polished_chapters/` | **compressed** | First-pass chapters; decompressed on demand. |
| `summaries/summary.md` | **compressed** | Decompressed on demand. |
| `summaries/summary.json` | **compressed** | Decompressed on demand. |

**Design rule:** anything the app reads during normal operation is stored
compressed and decompressed on demand. Only the identity key (`cksum`) and the
small `manifest.json` are kept plain so that archive detection/lookup stays fast
and does not require decompression.

## 3. Identity rule (cache / "already archived")

1. Compute SHA-256 of the input file.
2. Look up `data/archive/<doc>_<checksum16>/cksum`.
3. If `cksum` contains `<sha256>  <filename>` that matches the input's
   checksum **and** the entry is a complete, valid archive (manifest present,
   payload unpacks, all member checksums verify) → **already archived**: load
   the compressed payload on demand, do **not** re-process.
4. If the checksum matches but the archive is incomplete/corrupt → treat as a
   re-process candidate (or repair), per existing integrity rules.

`cksum` staying plain is what makes step 2/3 cheap and reliable.

## 4. `manifest.json` format (uncompressed, small)

```json
{
  "version": 1,
  "algorithm": "sha256",
  "compression": {
    "format": "lzma",
    "preset": 6
  },
  "original": {
    "name": "document.pdf",
    "sha256": "<64-hex of the original source>",
    "size": 12345678
  },
  "members": [
    { "path": "original.pdf",        "sha256": "<64-hex>", "size": 12345678 },
    { "path": "map.yaml",            "sha256": "<64-hex>", "size": 21794 },
    { "path": "chunks_adoc/chunk_001.md", "sha256": "<64-hex>", "size": 1234 }
  ],
  "created_at": "2026-11-30T12:00:00Z"
}
```

- `version`: format version (start at 1) so future changes can migrate.
- `compression.format`/`preset`: how the payload was compressed (for unpack).
- `original`: the source file's name, sha256, and size (must match `cksum`).
- `members`: every file inside the payload, with its relative path, sha256, and
  size. Used for per-member integrity verification on unpack.

The manifest itself is **not** listed in `members` (it is plain). It is small
(only metadata, not file contents) so it can stay uncompressed.

## 5. `payload.lzma` format

- A **tar** archive of the members (relative paths), **LZMA-compressed**.
- Build: `lzma.compress(tar_bytes, preset=6)`.
- Unpack: `lzma.decompress(...)` → tar → extract to a temp dir.

Using tar gives us a self-describing member list and portable extraction; LZMA
gives strong compression. The `lzma` stdlib module is used (no new dependency).

## 6. Decompression-on-demand API

Provide `_python_scripts/archive/compressed_store.py` (task 030):

```python
def pack(archive_dir, members, original=None, manifest=None) -> None
def unpack(archive_dir) -> Path          # returns temp dir with extracted files; caller cleans up
@contextmanager
def open_archive(archive_dir) -> Path    # context manager: unpack -> yield temp dir -> cleanup
def is_compressed(archive_dir) -> bool   # True if payload.lzma + manifest.json present
```

- `unpack`/`open_archive` extract into a **temp dir** (never into `data/archive/`),
  verify each member's sha256 against the manifest, and clean up on exit.
- Read-only consumers (chat retrieval, map loading, summary loading) use
  `open_archive` / `unpack`.

## 7. Integrity & failure behavior

- **Bad LZMA stream** (`lzma.LZMAError`, corrupt) → explicit error, e.g.
  `ArchiveError("payload.lzma: corrupt or truncated")`. **Never silently fall
  back** to a plain reading or to stale data.
- **Member checksum mismatch** (file inside payload differs from manifest) →
  `ArchiveError("member <path>: sha256 mismatch")`.
- **Missing member** (listed in manifest but not in payload) → explicit error.
- **Missing manifest** but payload present → explicit error (cannot verify).
- **Plain (legacy) archive** (no `payload.lzma`) → read directly, no decompression
  (backwards compatibility).
- **`cksum` missing/mismatched** → the entry is not considered a valid cached
  archive (existing behavior).

## 8. Backwards compatibility

- An archive is **legacy** if it has no `payload.lzma` / `manifest.json` and
  instead has loose files (`map.yaml`, `chunks_adoc/`, `original.*`, ...). Legacy
  archives are read exactly as today.
- An archive is **compressed** if `payload.lzma` **and** `manifest.json` both
  exist. Compressed archives are unpacked on demand.
- Migration (task 033): existing legacy archives are optionally recompressed
  on a background pass, or left as-is and read via the legacy path. Identity
  (via `cksum`) is unchanged by migration, so cache hits keep working.
- The presence of `manifest.json` is the authoritative marker for "compressed".

## 9. Interaction with existing code

- `find_archive_entry(checksum)` / `_archive_entry_valid(archive)` must be
  extended to recognize compressed archives (validity = manifest present + payload
  unpacks + member checksums verify), so cache detection works for both.
- `verify_archive` / `inspect_archive` / `quality_report` must read through the
  on-demand unpack (map.yaml, chunks, summaries) so they work for compressed
  entries.
- `list_archives` (and the web `/api/documents`) should not unpack every entry
  (see task 035 for caching).
- Chat retrieval (`_python_scripts/chat/chat.py`) must load chunks_adoc/map/summaries through
  the on-demand unpack rather than reading loose files.

## 10. Open questions / decisions to confirm

1. Should `chunks_adoc/` be in the payload, or kept plain? **Decision: in the payload**
   (core content, largest set of files, decompressed on demand). If chat perf on
   a single archive becomes an issue, a later task may split out hot chunks.
2. Should `original.*` be compressed by default? **Decision: yes** (largest file).
   The task allows it to be optional; defaulting to compressed maximizes savings.
3. Compression preset: **6** (good compression/throughput balance). Exposed in
   the manifest so it can change per archive.
4. Single payload for the whole archive vs per-file compression. **Decision:
   single payload** (one tar, one lzma stream) — simpler, atomic, and the
   decompress-on-demand temp-dir model already handles partial reads.

## 11. Verification (this stage)

- Design document present (this file).
- No code changes yet.
- Task 030 will add the helpers + unit tests (round-trip, corruption, no silent
  fallback, empty/missing members). Task 031 will integrate and E2E-verify.
  Task 033 will migrate existing archives with rollback.
