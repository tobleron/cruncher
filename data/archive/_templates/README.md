# Archive Templates

Documentation skeletons for a new archive entry. Nothing reads this directory at
runtime — `is_live_archive_dir()` excludes `_templates` (and `_superseded`) from
the live library (`_python_scripts/processing/crunch.py:71`), so files here never become
entries, appear in `--list-archives`, or get retrieved.

The pipeline writes real entries itself; these files show the shapes it produces.
They are kept in step with `README.md` → *Archive Entry Format* and `Agents.md` →
*Archive Structure*, which are written from the code rather than from each other.

## Entry structure

```
data/archive/<document_name>_<sha256-16>/
├── cksum              ← "<sha256>  original.<ext>"
├── integrity.json     ← sha256 per immutable artefact
├── original.<ext>     ← copy of the original document
├── map.yaml           ← sections → source page ranges
├── search_index.json  ← BM25 index (written by --build-index)
├── chunks/
│   ├── chunk_001_Title.md
│   └── ...
├── summaries/         ← summary.json + summary.md (summarising runs only)
└── _Summary.md        ← aggregated pass-2 summary (--polished runs only)
```

`search_index.json`, `summaries/` and `_Summary.md` are conditional: an entry
processed without `--build-index`, a summarising run or `--polished` has no copy
of them. A compressed entry (`--compress-archive`) replaces the loose files with
`payload.lzma` + `manifest.json` and keeps `cksum` plain.

`map.yaml` and `integrity.json` here are the two shapes worth copying; the rest
are generated per document.

## Checksum file format

`cksum` uses the `sha256sum` format, naming the **archived** copy:

```
<64-character-hex-hash>  original.<ext>
```

Verify from inside the entry: `sha256sum -c cksum`.

Legacy entries whose manifest names the original input filename instead are
rewritten non-destructively:

```bash
portable_tools/venv_data_cruncher/bin/python _python_scripts/processing/crunch.py \
  --migrate-cksum all --dry-run      # omit --dry-run to apply
```

A bare 64-hex digest with no filename is repaired by the same command when it
matches the entry's own `original.*`, and rejected when it contradicts it.

## map.yaml format

`map.yaml` (see the skeleton beside this file) carries `document`, an `entries`
list, and `extraction_quality`. PDF pages are 1-based **physical** page
positions; `start_printed_page` / `end_printed_page` hold the printed numbering
where the document has one, and are `null` otherwise.

## Chunk file naming

`chunk_XXX_Title.md`, where `XXX` is zero-padded (`001`, `002`, …) and `Title` is
the sanitised section title. One chunk per entry in `map.yaml` — `_archive_entry_valid`
requires `len(chunks) == len(entries)` and non-empty files, so the two stay in step.

## Summary files

A summarising run writes `summaries/summary.json` (structured) and
`summaries/summary.md` (human-readable). A `--polished` run additionally writes
`_Summary.md` at the entry root, and `_Summary.md` is what the chat summary modes
read (`_python_scripts/chat/modes.py`).