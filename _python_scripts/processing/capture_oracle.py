#!/usr/bin/env python3
"""Phase 0 of the Rust migration: freeze current behaviour as data (task 00244).

The Rust port is accepted against this capture, not against a re-run of the Python
pipeline — so the artefacts are written once and kept. For every book the script
stores, under ``<out>/<slug>/``:

- ``map.yaml``, ``integrity.json``, ``cksum`` — copied byte for byte, so a Rust
  writer is diffed against the real bytes and not against a rendering of them;
- ``chunks_adoc/`` — the chunk markdown, same files, same names;
- ``search_index.json`` — the BM25 index, built if the entry has none;
- ``extraction.json`` — what the extraction contract has to reproduce: per-page
  text and the outline for paged sources, the section records for the rest;
- ``hits.json`` — the top-N retrieval for every question in ``QUESTIONS``, with
  the citation and a hash of the content rather than the content itself;
- ``manifest.json`` — the source, its checksum, every artefact's sha256 (one per
  chunk file), plus the question list, so the parity job reads the same set back.

**What is tracked and what is not.** ``map.yaml``, ``integrity.json``, ``cksum``,
``hits.json`` and ``manifest.json`` are committed (2.8 MB for 13 books). ``chunks_adoc/``,
``extraction.json`` and ``search_index.json`` are gitignored — 286 MB across the set,
of which the indexes are 204 MB — because all three are derived from the source by
the code being frozen, and the manifest carries every file's sha256. A clone without
them rebuilds by re-running this script; the hashes are the frozen reference, the
files are the working copy.

Retrieval goes through ``DocumentChat.find_relevant_chunks``, the same call
``crunch.py --chat`` makes (task 068), with no language model on the path:
``sentence-transformers`` is not installed, so the semantic lane is off and the
result is deterministic. Summarising is off (``summarize=False``) for the same
reason — a summary is written by the endpoint, and an oracle that depends on the
endpoint is not frozen.

Run it from the project root with the portable interpreter:

    portable_tools/venv_data_cruncher/bin/python -I _python_scripts/processing/capture_oracle.py \\
        --books "data/input/some book.pdf" --out tests/fixtures/oracle
"""

import argparse
import hashlib
import json
import shutil
import sys
from pathlib import Path

# (the tree sits at `_python_scripts/<package>/<module>.py`, so the project root is three levels out from this file — task 00395 moved it out from under `legacy/`)
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from processing.crunch import DataCruncher  # noqa: E402

# The fixed question set (task 00244, Phase 0: "20 questions per book"). It is the
# same list for every book, which is what makes it fixed: a question that misses on
# a book is a valid oracle result, and Phase 4 compares against the miss. The first
# twelve are the corpus's own subjects; the rest are structural, so an encyclopaedia
# volume answers something.
QUESTIONS = [
    "What is the table of contents of this book?",
    "How many chapters does this book have and what are their page ranges?",
    "Who or what rules the world?",
    "What are the bloodlines and how do they pass on?",
    "What is the dream world we believe to be real?",
    "What happens in the time loop?",
    "What is the biggest secret?",
    "Who are the reptilians?",
    "What is the planetary dark box?",
    "What did Alice in Wonderland have to do with the World Trade Center?",
    "What is the secret ritual of the O.T.O.?",
    "How does mind control work?",
    "What is infinite love?",
    "What is the protocol of the learned elders of Zion?",
    "What is the robots' rebellion about?",
    "What does this book say about the Moon?",
    "What is the Second Coming?",
    "What does the author conclude?",
    "What does the first chapter or first article of this book cover?",
    "Summarise this book in one paragraph.",
]

ARTIFACT_FILES = ("map.yaml", "integrity.json", "cksum", "search_index.json")


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def capture_extraction(cruncher: DataCruncher, source: Path) -> dict:
    """What Phase 1 must reproduce: page text and outline for paged sources,
    section records for the rest. Nothing here is derived — it is the same call the
    pipeline makes.

    **Schema 2 (task 00244, Phase 3): the page text is the pipeline's own.** The
    first capture recorded `page.get_text("text")`, which is *not* what the chunker
    consumes: `DataCruncher.extract_pdf_text` runs every page through
    `_read_pdf_page_text`, which restores drop caps from the page's word geometry and
    substitutes OCR text where the quality pass found images with no text. Measured
    over the library that is a real difference — 22 changed pages in *…And The Truth
    Shall Set You Free*, 24 in *Children of the Matrix*, 12 in *Exposing the Dream
    World*, 2 in *Alice in Wonderland and The World Trade Center*, and OCR text on 7,
    2 and 2 pages of three more. A chunker diffed against the raw text would fail on
    those books for a reason that is not its own, so the capture now records the text
    the chunks are built from, and `ocr` says which pages came from tesseract.
    """
    ext = source.suffix.lower()
    if ext == ".pdf":
        import pymupdf

        # The same rule the map builder applies: OCR is auto-enabled when the quality
        # pass finds image-only pages, unless the caller pinned it off.
        quality = cruncher.analyze_pdf_text_quality(source)
        if quality["image_only_pages"] and cruncher._ocr_policy is not False:
            cruncher.ocr_enabled = True
        doc_key = cruncher._document_cache_key(source)
        pages = []
        with pymupdf.open(source) as doc:
            for index, page in enumerate(doc):
                number = index + 1
                text = cruncher._read_pdf_page_text(page, number, doc_key)
                pages.append({"n": number, "text": text, "ocr": number in cruncher._ocr_pages})
            outline = cruncher.extract_pdf_outline(source)
        return {"format": ext, "paged": True, "page_count": len(pages), "pages": pages,
                "outline": outline, "sections": []}

    # Section records are dicts, not pairs — `{"title", "content", "start_page",
    # "end_page", "level"}`, and an EPUB split into source-page groups carries two
    # more (`source_range`, `source_locations`). Capture them as they come back: the
    # contract Phase 1 reproduces is this shape, and a re-shaped copy would prove
    # nothing about it.
    sections = cruncher.extract_text_sections(source)
    return {"format": ext, "paged": False, "page_count": 0, "pages": [], "outline": [],
            "sections": sections}


def capture_hits(cruncher: DataCruncher, doc_name: str, top_n: int) -> list:
    from chat.chat import DocumentChat

    chat = DocumentChat(cruncher.archive_dir)
    hits = []
    for question in QUESTIONS:
        found = chat.find_relevant_chunks(doc_name, question, top_n=top_n)
        hits.append({
            "question": question,
            "results": [
                {
                    "file": hit["file"].name if hit.get("file") else None,
                    "chapter": hit.get("chapter") or hit.get("title"),
                    "page_range": hit.get("page_range"),
                    "score": hit.get("score"),
                    "content_sha256": hashlib.sha256((hit.get("content") or "").encode("utf-8")).hexdigest(),
                }
                for hit in found[:top_n]
            ],
        })
    return hits


def capture_book(cruncher: DataCruncher, source: Path, out_root: Path, top_n: int) -> dict:
    checksum = cruncher.compute_checksum(source)
    entry = cruncher.find_archive_entry(checksum)
    if entry is None:
        cruncher.process_document(source, summarize=False)
        entry = cruncher.find_archive_entry(checksum)
    if entry is None:
        raise RuntimeError(f"no archive entry for {source.name} after processing")

    doc_name = entry.name
    target = out_root / doc_name
    target.mkdir(parents=True, exist_ok=True)

    copied = {}
    for name in ARTIFACT_FILES:
        src = entry / name
        if src.exists():
            shutil.copyfile(src, target / name)
            copied[name] = sha256_of(target / name)

    chunks_src = entry / "chunks_adoc"
    chunk_files = []
    if chunks_src.is_dir():
        shutil.copytree(chunks_src, target / "chunks_adoc", dirs_exist_ok=True)
        # One hash per chunk file, not a count: the bulky artefacts are gitignored
        # (see .gitignore), so the manifest's hashes are what makes them checkable
        # byte for byte without committing them.
        chunk_files = [{"file": p.name, "sha256": sha256_of(p)} for p in sorted((target / "chunks_adoc").iterdir())]

    if not (entry / "search_index.json").exists():
        cruncher.build_archive_search_index(entry)
        if (entry / "search_index.json").exists():
            shutil.copyfile(entry / "search_index.json", target / "search_index.json")
            copied["search_index.json"] = sha256_of(target / "search_index.json")

    extraction = capture_extraction(cruncher, source)
    (target / "extraction.json").write_text(json.dumps(extraction, ensure_ascii=False), encoding="utf-8")
    copied["extraction.json"] = sha256_of(target / "extraction.json")

    hits = capture_hits(cruncher, doc_name, top_n)
    (target / "hits.json").write_text(json.dumps(hits, ensure_ascii=False, indent=1), encoding="utf-8")
    copied["hits.json"] = sha256_of(target / "hits.json")

    manifest = {
        "source": str(source),
        "source_sha256": checksum,
        "archive_entry": doc_name,
        "artifacts": copied,
        "chunks": chunk_files,
        "chunk_count": len(chunk_files),
        "top_n": top_n,
        "questions": QUESTIONS,
        "summarize": False,
        "captured_by": "_python_scripts/processing/capture_oracle.py",
    }
    manifest["page_count"] = extraction["page_count"]
    manifest["section_count"] = len(extraction["sections"])
    (target / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=1), encoding="utf-8")
    return manifest


def main() -> int:
    parser = argparse.ArgumentParser(description="Capture the Phase 0 oracle (task 00244)")
    parser.add_argument("--books", action="append", default=[], help="input file (repeatable)")
    parser.add_argument("--out", default="tests/fixtures/oracle", help="oracle root (default: tests/fixtures/oracle)")
    parser.add_argument("--top", type=int, default=5, help="hits per question (default: 5)")
    args = parser.parse_args()

    out_root = Path(args.out)
    if not out_root.is_absolute():
        out_root = ROOT / out_root
    out_root.mkdir(parents=True, exist_ok=True)

    books = [Path(b) for b in args.books]
    if not books:
        books = sorted(p for p in (ROOT / "data" / "input").iterdir() if p.suffix.lower() in (".pdf", ".epub", ".docx", ".txt", ".html"))

    cruncher = DataCruncher(str(ROOT))
    manifests = []
    for source in books:
        if not source.is_absolute():
            source = ROOT / source
        manifest = capture_book(cruncher, source, out_root, args.top)
        manifests.append(manifest)
        print(f"  ✓ {manifest['archive_entry']}  chunks={manifest['chunk_count']}  "
              f"pages={manifest['page_count']}  sections={manifest['section_count']}")

    # `_oracle.json` carries a leading underscore so the capture's own index is tracked:
    # every `tests/fixtures/oracle/*/…` bulk directory is gitignored (task 00251, Fix 2),
    # and the manifest is the record of what the untracked bytes were.
    summary = {"books": len(manifests), "top_n": args.top, "questions": QUESTIONS,
               "entries": [m["archive_entry"] for m in manifests]}
    (out_root / "_oracle.json").write_text(json.dumps(summary, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"\nOracle written to {out_root} — {len(manifests)} books, {len(QUESTIONS)} questions each, top {args.top}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())