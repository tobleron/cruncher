#!/usr/bin/env python3
"""
citation.py — turning an archive entry into a citation (task 00247).

The metadata and page-range code that answers "how many pages?" deterministically
and labels where an answer came from. Split out of `chat.py` by recurring
`00001`; it was `_book_metadata` (101 lines), the page-range helpers and the
page-count question detector inside a 37-method `DocumentChat`.

Nothing here imports `chat`: the archive-reading functions take a resolved
archive path, and the ones that need the entry resolve it through the caller's
``chat._archive_path`` (a compressed entry unpacks on demand). That keeps the
dependency one-way — `chat` imports this module, never the reverse — which is
what the sibling modules under `_python_scripts/chat/` do too (`modes.py`, `budget.py`).

Page kinds stay distinct throughout: PDF_PHYSICAL_PAGE, PRINTED_PAGE,
CONTENT_PAGE, ACTUAL_PAGE_RANGE, SUMMARY_PAGE_RANGE and CHUNK_PAGE_RANGE are six
different numbers, and no function here invents one from another.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

PAGE_KIND_NOTE = (
    "PDF_PHYSICAL_PAGE, PRINTED_PAGE, CONTENT_PAGE, ACTUAL_PAGE_RANGE, "
    "SUMMARY_PAGE_RANGE, CHUNK_PAGE_RANGE are distinct."
)


def read_map(archive_path: Path) -> dict:
    """The entry's `map.yaml`, or {} when it is absent or unreadable."""
    try:
        import yaml

        return yaml.safe_load((archive_path / "map.yaml").read_text(encoding="utf-8")) or {}
    except (OSError, ValueError, ImportError):
        return {}


def read_summary(archive_path: Path) -> dict:
    """The entry's generated `summaries/summary.json`, or {} when it is absent."""
    try:
        data = json.loads((archive_path / "summaries" / "summary.json").read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except (OSError, ValueError, json.JSONDecodeError):
        return {}


def is_page_count_question(question: str) -> bool:
    """True for a total-page question; chapter/section counts are answered from the chapter map."""
    q = question.casefold().strip()
    if not q:
        return False
    if re.search(r"\b(chapter|section)\b", q) and not re.search(r"\b(total|book|pdf|document)\b", q):
        return False
    return bool(re.search(
        r"(\bhow many pages\b|\bnumber of pages\b|\btotal pages\b|\bpage count\b|"
        r"\bhow long.*\bpages?\b|\blast page\b|\bwhat.*\blast page\b|"
        r"\btotal number of pages\b|\bpages in (the |this )?(book|pdf|document)\b)",
        q,
    ))


def book_metadata(chat, doc_name: str) -> dict:
    """Authoritative PDF/printed/summary/chapter metadata; never silently repair mismatches."""
    archive_path = chat._archive_path(doc_name)
    map_data = read_map(archive_path)
    summary_data = read_summary(archive_path)
    page_numbering = map_data.get("page_numbering", {}) or {}
    summary_metadata = summary_data.get("document_metadata", {}) or {}

    original_pdf_page_count = None
    original = next(iter(archive_path.glob("original.pdf")), None)
    if original is not None:
        try:
            import fitz

            document = fitz.open(str(original))
            original_pdf_page_count = int(document.page_count)
            document.close()
        except Exception:
            original_pdf_page_count = None

    map_total = map_data.get("total_pdf_pages", map_data.get("total_pages"))
    summary_total = summary_data.get("total_pdf_pages", summary_data.get("total_pages"))
    total_pdf_pages = original_pdf_page_count if original_pdf_page_count is not None else map_total
    if total_pdf_pages is None:
        total_pdf_pages = summary_total
    mismatches = []
    if original_pdf_page_count is not None and map_total is not None and int(map_total) != original_pdf_page_count:
        mismatches.append(f"map total={map_total}, original.pdf={original_pdf_page_count}")
    if original_pdf_page_count is not None and summary_total is not None and int(summary_total) != original_pdf_page_count:
        mismatches.append(f"summary total={summary_total}, original.pdf={original_pdf_page_count}")
    if map_total is not None and summary_total is not None and int(map_total) != int(summary_total):
        mismatches.append(f"map total={map_total}, summary total={summary_total}")

    chapter_map = map_data.get("entries") or summary_data.get("chapter_map") or []
    summary_units = [c for c in summary_data.get("chapter_summaries", []) if isinstance(c, dict)]
    enriched_chapter_map = []
    for entry in chapter_map:
        if not isinstance(entry, dict):
            continue
        item = dict(entry)
        title = str(item.get("title") or "").casefold()
        matching_summary = next((c for c in summary_units if str(c.get("title") or "").casefold() == title), None)
        if matching_summary:
            item["summary_available"] = True
            item["summary_scope"] = (matching_summary or {}).get("summary_scope", "generated summary; not raw full text")
            item["summary_page_range_pdf"] = (matching_summary or {}).get("page_range_pdf", (matching_summary or {}).get("page_range"))
            item["summary_page_range_printed"] = (matching_summary or {}).get("page_range_printed")
            item["raw_text_available"] = (matching_summary or {}).get("raw_text_available", True)
        enriched_chapter_map.append(item)
    chapter_map = enriched_chapter_map or chapter_map
    content_start = page_numbering.get("content_start_pdf_page", summary_metadata.get("content_start_pdf_page"))
    content_end = page_numbering.get("content_end_pdf_page", summary_metadata.get("content_end_pdf_page"))
    return {
        "document": doc_name,
        "document_title": summary_data.get("document") or map_data.get("document") or doc_name,
        "original_pdf_page_count": original_pdf_page_count,
        "total_pdf_pages": total_pdf_pages,
        "map_total_pages": map_total,
        "summary_total_pages": summary_total,
        "page_count_source": "original.pdf" if original_pdf_page_count is not None else (
            "map.yaml" if map_total is not None else "summary.json" if summary_total is not None else "unknown"),
        "page_count_mismatch": mismatches,
        "page_count_verified": original_pdf_page_count is not None and not mismatches,
        "pdf_page_index_base": page_numbering.get("pdf_page_index_base", summary_metadata.get("pdf_page_index_base", 1)),
        "content_start_pdf_page": content_start,
        "content_end_pdf_page": content_end,
        "content_page_count": (content_end - content_start + 1
                               if isinstance(content_start, int) and isinstance(content_end, int)
                               else page_numbering.get("content_page_count")),
        "main_content_page_count": page_numbering.get("main_content_page_count"),
        "front_matter_page_count": page_numbering.get("front_matter_page_count"),
        "back_matter_page_count": page_numbering.get("back_matter_page_count"),
        "first_chapter_title": page_numbering.get("first_chapter_title"),
        "first_chapter_start_pdf_page": page_numbering.get("first_chapter_start_pdf_page"),
        "first_chapter_title_pdf_page": page_numbering.get("first_chapter_title_pdf_page"),
        "first_chapter_start_printed_page": page_numbering.get("first_chapter_start_printed_page"),
        "first_chapter_title_printed_page": page_numbering.get("first_chapter_title_printed_page"),
        "printed_page_labels_embedded": page_numbering.get("printed_page_labels_embedded",
                                                            page_numbering.get("page_labels_embedded")),
        "printed_page_offset": page_numbering.get("printed_page_offset"),
        "printed_numbering_restarts": page_numbering.get("printed_numbering_restarts"),
        "printed_page_count": page_numbering.get("printed_page_count"),
        "printed_page_map": page_numbering.get("printed_page_map", []),
        "unnumbered_pdf_pages": page_numbering.get("unnumbered_pdf_pages"),
        "page_numbering": page_numbering,
        "page_numbering_note": PAGE_KIND_NOTE,
        "summary_available": bool(summary_data),
        "summary_scope": "complete generated chapter-summary ledger; lossy; not raw full text",
        "raw_text_available": (archive_path / "chunks_adoc").is_dir(),
        "chapter_map": chapter_map,
        "summary_map": [
            {
                "title": c.get("title"), "start_pdf_page": c.get("start_pdf_page"),
                "end_pdf_page": c.get("end_pdf_page"), "title_pdf_page": c.get("title_pdf_page"),
                "title_printed_page": c.get("title_printed_page"),
                "start_printed_page": c.get("start_printed_page"), "end_printed_page": c.get("end_printed_page"),
                "summary_page_range_pdf": c.get("page_range_pdf", c.get("page_range")),
                "summary_page_range_printed": c.get("page_range_printed"),
                "summary_available": c.get("summary_available", True),
                "summary_scope": c.get("summary_scope"),
                "raw_text_available": c.get("raw_text_available", True),
            }
            for c in summary_data.get("chapter_summaries", []) if isinstance(c, dict)
        ],
        "page_numbering_source": "PDF labels only if embedded; printed numbering is not inferred",
    }


def page_count_payload(chat, doc_names: list, question: str) -> dict:
    """A deterministic page-count answer, without retrieving or asking the LLM."""
    answers, sources = [], []
    for doc_name in doc_names:
        metadata = book_metadata(chat, doc_name)
        total = metadata["total_pdf_pages"]
        printed_total = metadata.get("printed_page_count")
        content_count = metadata.get("content_page_count") or metadata.get("main_content_page_count")
        if total is None:
            answer = (f"{metadata['document_title']}: could not verify total PDF pages from "
                      "original.pdf, map.yaml, or summary.json.")
        else:
            answer = (f"{metadata['document_title']}: {total} physical PDF pages; "
                      f"last physical PDF page is {total}.")
            if content_count is not None:
                answer += f" Main-content count (separate from total PDF pages): {content_count}."
            answer += f" Printed-page total: {printed_total if printed_total is not None else 'not inferred/unknown'}."
            if printed_total is not None or metadata.get("printed_page_labels_embedded"):
                answer += " Printed numbering is separate from PDF physical pagination."
            if metadata["page_count_mismatch"]:
                answer += " METADATA MISMATCH: " + "; ".join(metadata["page_count_mismatch"]) + "."
        answers.append(answer)
        sources.append({
            "document": doc_name, "document_title": metadata["document_title"],
            "chunk": "original.pdf + map.yaml", "pages": [1, total] if total else None,
            "source_range": None, "title": metadata["document_title"], "excerpt": answer,
            "match": "deterministic-page-count", "page_range": f"1-{total}" if total else "not available",
        })
    return {
        "answer": "\n".join(answers), "messages": None, "sources": sources,
        "context_mode": "deterministic-page-count", "context_evidence": "\n".join(answers),
    }


def summary_page_range(value) -> str:
    """Normalize a summary's in-book page range without inventing page data."""
    if value is None:
        return "not available"
    if isinstance(value, (list, tuple)) and len(value) >= 2:
        a, b = value[0], value[1]
        if isinstance(a, int) and isinstance(b, int):
            return f"{a}-{b}"
        return str(value)
    text = str(value).strip()
    return text or "not available"


def summary_pages(value):
    """Return [start, end] physical pages for citation when a range is numeric."""
    if isinstance(value, (list, tuple)) and len(value) >= 2:
        try:
            return [int(value[0]), int(value[1])]
        except (TypeError, ValueError):
            return None
    text = str(value or "").strip()
    match = re.match(r"^(\d+)\s*(?:[-–—]|to)\s*(\d+)$", text, re.IGNORECASE)
    if match:
        return [int(match.group(1)), int(match.group(2))]
    if re.match(r"^\d+$", text):
        page = int(text)
        return [page, page]
    return None