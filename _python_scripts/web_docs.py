#!/usr/bin/env python3
"""Document helpers: archive fingerprint, listing cache, dedup, cross-document search.

Extracted from the old webserver monolith (task 060) and kept as a library
after that server retired (task 00234) and its copy was removed on 2026-12-23
(task 00395): the helpers are
plain module functions with their own tests (``tests/test_content_dedup.py``,
``tests/test_documents_cache.py``, ``tests/test_page_marker.py``), independent
of any HTTP entry point.
"""

import copy
import threading
import time
from pathlib import Path

from processing.crunch import DataCruncher, parse_cksum, is_live_archive_dir
from chat.chat import DocumentChat

DOCS_CACHE_TTL = 30  # seconds (backstop; the fingerprint is the primary key)

# Project root derived from this file, so helpers behave the same no matter which
# directory the process was started from (task 0104).
# (task 00244 moved this tree under `legacy/`, so the project root is one level further out than the file sits — `_python_scripts/<package>/<module>.py`.)
PROJECT_ROOT = Path(__file__).resolve().parents[2]


# ── Archive fingerprint + listing cache (task 035) ─────────────────────────

def archive_dir_fingerprint(archive_dir: Path) -> str:
    """Aggregate fingerprint of the archive directory for cache invalidation.

    Uses mtime + size of each archive entry's key files. Any change to those
    files changes the fingerprint, invalidating the cached listing.
    """
    parts = []
    archive_dir = Path(archive_dir)
    if not archive_dir.exists():
        return ""
    # Cheap root precheck: catches added/removed/moved top-level entries before
    # the full scan. st_mtime_ns avoids same-second misses.
    live_entries = [entry for entry in sorted(archive_dir.iterdir())
                    if entry.is_dir() and entry.name not in ("_templates", "_superseded", "_ui_legacy")]
    if not live_entries:
        return ""
    root_st = archive_dir.stat()
    parts.append(f"root:{root_st.st_mtime_ns}:{root_st.st_size}")
    for entry in live_entries:
        if not entry.is_dir() or entry.name in ("_templates", "_superseded", "_ui_legacy"):
            continue
        for rel in ("index.json", "cksum", "map.yaml", "integrity.json", "payload.lzma",
                    "manifest.json", "search_index.json", "_Summary.md", "_Polished.md"):
            path = entry / rel
            if path.is_file():
                st = path.stat()
                parts.append(f"{entry.name}:{rel}:{st.st_mtime_ns}:{st.st_size}")
        for rel in ("summaries", "polished_chapters"):
            folder = entry / rel
            if folder.is_dir():
                for item in sorted(folder.glob("*")):
                    if item.is_file():
                        st = item.stat()
                        parts.append(f"{entry.name}:{rel}/{item.name}:{st.st_mtime_ns}:{st.st_size}")
        chunks_dir = entry / "chunks_adoc"
        if chunks_dir.is_dir():
            for chunk in sorted(chunks_dir.glob("*.md")):
                st = chunk.stat()
                parts.append(f"{entry.name}:chunks_adoc/{chunk.name}:{st.st_mtime_ns}:{st.st_size}")
    return "\x00".join(parts)


class DocumentsCache:
    """Thread-safe fingerprint-keyed cache for the document listing."""

    def __init__(self):
        self._lock = threading.Lock()
        self._data = None
        self._fingerprint = ""
        self._ts = 0.0

    def get(self, fingerprint: str):
        with self._lock:
            if (self._data is not None and self._fingerprint == fingerprint
                    and (time.time() - self._ts) < DOCS_CACHE_TTL):
                # Return an immutable snapshot so a caller cannot mutate the
                # cached listing for every subsequent request.
                return copy.deepcopy(self._data)
        return None

    def set(self, data, fingerprint: str):
        with self._lock:
            self._data = data
            self._fingerprint = fingerprint
            self._ts = time.time()

    def clear(self):
        with self._lock:
            self._data = None
            self._fingerprint = ""
            self._ts = 0.0


# ── Content-level dedup (task 034) ─────────────────────────────────────────

def apply_content_dedup(docs):
    """Group documents by content fingerprint and annotate canonical/superseded copies."""
    groups = {}
    for doc in docs:
        fp = doc.get("content_fingerprint")
        if not fp:
            doc["canonical"] = True
            doc["superseded"] = False
            doc["aliases"] = []
            doc["superseded_reason"] = None
            continue
        groups.setdefault(fp, []).append(doc)
    for fp, group in groups.items():
        if len(group) < 2:
            for doc in group:
                doc["canonical"] = True
                doc["superseded"] = False
                doc["aliases"] = []
                doc["superseded_reason"] = None
            continue
        # Deterministic: most chunks, then most complete summary, then name.
        canonical = min(group, key=lambda d: (-int(d.get("chunks_adoc", 0)),
                                              not d.get("has_summary", False),
                                              d["name"]))
        for doc in group:
            if doc is canonical:
                doc["canonical"] = True
                doc["superseded"] = False
                doc["aliases"] = [d["name"] for d in group if d is not canonical]
                doc["superseded_reason"] = None
            else:
                doc["canonical"] = False
                doc["superseded"] = True
                doc["aliases"] = []
                doc["superseded_reason"] = f"same content fingerprint as {canonical['name']}"


def canonical_archive_name(archive_dir, name: str) -> str:
    """Resolve an alias/duplicate archive name to the canonical live entry.

    Canonical tie-breaking is deterministic: most chunks, then most complete
    summary, then name. Unknown or unusable inputs are returned unchanged so
    existing validation still reports a clear error.
    """
    archive_dir = Path(archive_dir)
    requested = archive_dir / name
    parsed = parse_cksum(requested / "cksum") if requested.is_dir() else None
    if not parsed:
        return name
    checksum = parsed[0]
    candidates = []
    for entry in archive_dir.iterdir():
        if not is_live_archive_dir(entry):
            continue
        candidate = parse_cksum(entry / "cksum")
        if candidate and candidate[0] == checksum:
            candidates.append(entry)
    if not candidates:
        return name
    canonical = min(candidates, key=lambda entry: (
        -len(list((entry / "chunks_adoc").glob("*.md"))),
        not (entry / "summaries" / "summary.json").is_file(),
        entry.name,
    ))
    return canonical.name


# ── Cross-document full-text search (task 055) ─────────────────────────────

# The pipeline's own page separator (task 00186). It is written into the chunk markdown by
# `chunking/toc_chunker.py:532`, `processing/crunch.py:1350` and `processing/pdf_to_markdown.py:138`,
# and the archive keeps it — **1 890** of them across the 13 live entries (measured 2026-12-13 by
# `00215`; the 4 317 across 45 entries was the pre-cleanup library) — and a reader of the markdown
# needs to know where one source page ended. What it does not belong in is anything the reader reads
# in the **chat**: `marked` takes `--- PAGE BREAK ---` as a paragraph, not a thematic break, so the
# dashes and the words both reached the screen.
#
# Mirrored in `ui/src/library.rs` (`strip_page_markers`, covered by `cargo test`) so the two paths
# that serve chunk text take the same decision: the library open, and the Search card's snippet.
# Task `00233` moved it out of `main.rs`; `tests/test_page_marker.py` reads the whole `ui/src` tree so
# the next split does not break the check (task `00245`).
PAGE_MARKER = "--- PAGE BREAK ---"


def strip_page_markers(text: str) -> str:
    """Take the page separator out of text on its way to the reader.

    A run of blank lines the removal leaves is collapsed to the single break markdown already
    reads as a paragraph seam. Indentation is preserved — leading whitespace is content inside a
    list or a fenced block.
    """
    out: list[str] = []
    blanks = 0
    for line in (text or "").splitlines():
        stripped = line.strip()
        if stripped == PAGE_MARKER:
            continue
        if not stripped:
            blanks += 1
            if blanks > 1:
                continue
        else:
            blanks = 0
        out.append(line.rstrip())
    return "\n".join(out) + ("\n" if out else "")


def cross_document_search(query: str, top_n: int = 10, archive_dir: Path = None) -> dict:
    """Full-text search across all archived documents' chunks.

    Reuses DocumentChat's grounded ranking backend (precomputed BM25 index with
    on-the-fly fallback) and returns the most relevant chunks across documents.
    """
    query = (query or "").strip()
    results = []
    if not query:
        return {"query": query, "results": [], "count": 0}
    try:
        # task 0104: resolve against the project root, never the CWD — a bare
        # Path("archive") depends on where the process was started.
        archive_dir = Path(archive_dir) if archive_dir is not None else PROJECT_ROOT / "data" / "archive"
        dc = DataCruncher(str(archive_dir.parent))
        chat = DocumentChat(archive_dir)
        entries = []
        if archive_dir.exists():
            entries = sorted((entry for entry in archive_dir.iterdir()
                              if is_live_archive_dir(entry)), key=lambda entry: entry.name)
        for entry in entries:
            try:
                if not dc._archive_entry_valid(entry):
                    continue
                fingerprint = dc.compute_content_fingerprint(entry)
            except Exception:
                continue
            for hit in chat.find_relevant_chunks(entry.name, query, top_n=top_n):
                content = str(hit.get("content") or "")
                results.append({
                    "name": canonical_archive_name(archive_dir, entry.name),
                    "content_fingerprint": fingerprint,
                    "document": hit.get("document") or entry.name,
                    "chunk": str(hit.get("file").name) if hit.get("file") else "",
                    "title": hit.get("title") or "",
                    "page_range": list(hit.get("page_range")) if hit.get("page_range") else None,
                    "source_range": hit.get("source_range"),
                    "score": float(hit.get("score") or 0.0),
                    # Task 00186: the snippet is shown as the row's tooltip, so the page
                    # separator leaves with it — the same decision the library open takes.
                    "snippet": " ".join(strip_page_markers(content).split())[:240],
                    "content": content[:500],
                })
    except Exception as exc:
        return {"query": query, "results": [], "count": 0, "error": str(exc)}
    # Merge duplicates by content fingerprint (canonical copy wins) so a
    # duplicated book cannot inflate rankings or repeat the same evidence.
    seen = set()
    unique = []
    for item in sorted(results, key=lambda r: (r["score"], r["name"]), reverse=True):
        key = (item.get("content_fingerprint") or f"name:{item['name']}", item["chunk"])
        if key in seen:
            continue
        seen.add(key)
        unique.append(item)
    return {"query": query, "results": unique[:top_n], "count": len(unique)}
