#!/usr/bin/env python3
"""Phase 1 of the Rust migration (task 00244): the extraction contract.

One document per invocation, one JSON document on stdout, and a failure that
names its own stage — `rust-best-practices` ch. 4, the chapter Phase 1 needs
first. `crates/extract` codes against this shape:

    python _python_scripts/extract_service.py data/input/some_book.pdf
    python _python_scripts/extract_service.py data/input/some_book.pdf --out data/output/extraction.json

The project root comes from `--project-dir` (or `DATA_CRUNCHER_PROJECT_DIR`),
otherwise from a walk up from this file — never from a caller's working directory,
which is how the reference used to write `legacy/archive/` into the reference's
own folder.

    {"schema_version": 3, "status": "ok",
     "source": {"path": ..., "name": ..., "sha256": ..., "format": ".pdf"},
     "extraction": {"format": ..., "paged": ..., "page_count": ..., "pages": [...],
                    "outline": [...], "sections": [...]},
     "map": {...}}

    {"schema_version": 3, "status": "error", "stage": "source|checksum|extraction",
     "error": "...", "source": {"path": ..., "name": ..., "format": ...}}

Exit **0** on `ok`, **1** on a named failure, **2** on a usage error. The
`extraction` block is the Phase 0 capture's own shape — the same keys
`tests/fixtures/oracle/<entry>/extraction.json` carries — so the Rust port is diffed
against the frozen bytes rather than against a re-description of them.

**Two decisions worth stating.** The extraction is not reimplemented here: it is
`capture_oracle.capture_extraction`, the function the Phase 0 set was captured
with, so the service is a CLI around the code the oracle froze rather than a
second reading of it. And the `extraction` block carries **no clock** — no
timestamp anywhere in it — because the same input has to yield the same bytes for
a diff to mean anything. Failures are attributed to the stage that produced them;
inside the extraction itself the underlying exception text names the inner cause.

**Version 3 (Phase 7, task 00244) adds a sibling `map` block.** `map.yaml` is the
traceability record, and most of it is facts only the PDF engine can supply: page
numbering and printed-page labels, the extraction-quality pass, structure detection,
warnings. The Rust side writes the *entries* itself (Phase 3's structure pass, measured
field for field against the capture) and takes the rest from here, so an entry the
Rust pipeline writes carries the same map a Python one did. `document`, `entries` and
`processed_at` are stripped — the first two are the writer's own, and the timestamp is
stamped here because this is the side with a clock. Version 2 documents (the Phase 0
captures, and every `tests/fixtures/oracle/*/extraction.json`) have no `map` key, which
`crates/extract` reads as "not supplied".
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Task 00244 moved the pipeline's Python modules to `_python_scripts/` — they are the
# reference implementation now — and this service moved with them, so the three
# modules below sit beside it rather than across the tree. The modules are what the
# extraction contract is built from: the oracle's own extraction function, the reader
# that produces the map facts, and the checksum helper.
sys.path.insert(0, str(HERE))

from processing.capture_oracle import capture_extraction  # noqa: E402
from processing.crunch import DataCruncher, normalize_title  # noqa: E402
from utils import compute_sha256, project_root  # noqa: E402

# **2 (Phase 3, task 00244):** `pages[].text` is the text the pipeline chunks — drop caps
# restored from the page's word geometry, OCR text substituted where the quality pass
# found images with no text — and `pages[].ocr` marks those pages. Version 1 recorded
# `page.get_text("text")`, which is not what the chunker consumes; measured over the
# library that difference touches 4 books by page count and 3 more through OCR.
# **3 (Phase 7, task 00244):** a sibling `map` block carrying the `map.yaml` facts the
# PDF engine supplies, so the Rust writer can publish a complete map. The `extraction`
# block is unchanged; a version-2 document simply has no `map`.
SCHEMA_VERSION = 3
SUPPORTED_SUFFIXES = (".pdf", ".epub", ".docx", ".txt", ".html")


class StageError(Exception):
    """A failure that knows which stage produced it."""

    def __init__(self, stage: str, message: str):
        super().__init__(message)
        self.stage = stage
        self.message = message


def _run(stage: str, call):
    """Run one stage; a failure leaves that stage's name on it."""
    try:
        return call()
    except StageError:
        raise
    except Exception as exc:
        raise StageError(stage, f"{type(exc).__name__}: {exc}") from exc


def source_record(source: Path, checksum: str = None) -> dict:
    """What the document says about the file it was asked about."""
    record = {"path": str(source), "name": source.name, "format": source.suffix.lower()}
    if checksum is not None:
        record["sha256"] = checksum
    return record


def map_facts(cruncher: DataCruncher, source: Path, extraction: dict) -> dict:
    """The `map.yaml` blocks only the PDF engine can supply (task 00244, Phase 7).

    The same sequence `process_document` runs for steps 4 and 5 — resolve the outline
    into page ranges, or fall back to physical page groups, then `create_map_yaml` —
    with the two keys the writer owns stripped (`document`, `entries`) and the clock
    left in, because this is the side that has one. `_finalize_ocr_quality` runs here
    too: `capture_extraction` has already read every page, so the OCR pages it actually
    used are known, and the map has to say which pages came from tesseract.
    """
    if extraction.get("paged"):
        outline = extraction.get("outline") or []
        if outline:
            entries = cruncher.extract_pdf_pages_from_outline(source, outline)
            for entry in entries:
                entry["title"] = normalize_title(entry["title"])
        else:
            entries = cruncher._fallback_pdf_page_groups(source)
    else:
        entries = [{"title": section["title"], "level": section.get("level", 0),
                    "start_page": None, "end_page": None, "page_range": None,
                    **({"source_range": section["source_range"]} if section.get("source_range") else {}),
                    **({"source_locations": section["source_locations"]} if section.get("source_locations") else {})}
                   for section in extraction.get("sections") or []]

    map_data = cruncher.create_map_yaml(entries, source)
    cruncher._finalize_ocr_quality(map_data)
    if cruncher._restored_drop_caps:
        map_data.setdefault("extraction_quality", {})["restored_drop_caps"] = [
            {"physical_page": page, **detail}
            for page, detail in sorted(cruncher._restored_drop_caps.items())
        ]
    return {key: value for key, value in map_data.items() if key not in ("document", "entries")}


def build_document(source: Path, cruncher: DataCruncher) -> dict:
    """The `ok` document: source identity plus the extraction, in the Phase 0 shape."""
    if not source.is_file():
        raise StageError("source", f"no such file: {source}")
    suffix = source.suffix.lower()
    if suffix not in SUPPORTED_SUFFIXES:
        raise StageError("source", f"unsupported format {suffix or '(none)'}; "
                                   f"supported: {', '.join(SUPPORTED_SUFFIXES)}")

    checksum = _run("checksum", lambda: compute_sha256(source))
    extraction = _run("extraction", lambda: capture_extraction(cruncher, source))
    facts = _run("extraction", lambda: map_facts(cruncher, source, extraction))
    return {
        "schema_version": SCHEMA_VERSION,
        "status": "ok",
        "source": source_record(source, checksum),
        "extraction": extraction,
        "map": facts,
    }


def error_document(source: Path, error: StageError) -> dict:
    """The `error` document: the stage, the message, and what was asked about."""
    return {
        "schema_version": SCHEMA_VERSION,
        "status": "error",
        "stage": error.stage,
        "error": error.message,
        "source": source_record(source),
    }


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        description="Extraction contract service (task 00244, Phase 1): one document per invocation")
    parser.add_argument("source", help="document to extract (PDF, EPUB, DOCX, TXT, HTML)")
    parser.add_argument("--out", help="write the document here instead of stdout")
    parser.add_argument("--project-dir",
                        help="the tree root relative sources and the archive resolve against "
                             "(also DATA_CRUNCHER_PROJECT_DIR; walked up from this file by default)")
    args = parser.parse_args(argv)

    root = project_root(args.project_dir)

    source = Path(args.source)
    if not source.is_absolute():
        source = root / source

    cruncher = DataCruncher(str(root))
    try:
        document = build_document(source, cruncher)
    except StageError as exc:
        document = error_document(source, exc)
        payload = json.dumps(document, ensure_ascii=False)
        (Path(args.out).write_text(payload + "\n", encoding="utf-8") if args.out
         else print(payload))
        print(f"  [{exc.stage}] {exc.message}", file=sys.stderr)
        return 1

    payload = json.dumps(document, ensure_ascii=False)
    if args.out:
        Path(args.out).write_text(payload + "\n", encoding="utf-8")
    else:
        print(payload)
    extraction = document["extraction"]
    print(f"  [{document['source']['name']}] pages={extraction['page_count']} "
          f"outline={len(extraction['outline'])} sections={len(extraction['sections'])}",
          file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())