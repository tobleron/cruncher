#!/usr/bin/env python3
"""
CRUNCHER — Main document processing pipeline.

Processes PDF/DOCX/TXT documents: extracts text, builds TOC map,
chunks by chapter/section, generates summaries, and archives results.

Usage:
    python crunch.py <input_file> [--no-summarize] [--force]
    python crunch.py --list-archives
    python crunch.py --verify-archive <doc_name>
    python crunch.py --chat <doc_name> "<question>"
    python crunch.py --process-dir <input_directory>
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import textwrap
import zipfile
import re
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from datetime import datetime
from pathlib import Path
from typing import Optional

# Add portable_tools venv to path for imports (fix #1: single source of truth)
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from utils import (
    add_venv_to_path, check, safe_read_text, safe_write_text,
    normalize_title, safe_filename_component, compute_sha256, estimate_docx_pages,
    make_progress_bar, build_bm25_index, BM25_INDEX_FORMAT,
    NON_LIVE_ARCHIVE_DIRS
)
# The archive lifecycle lives in `_python_scripts/archive/` (task 00212) and is split by
# concern there (task 00248): `compressed_store` owns the payload format and the
# member list that feeds it, `supersession` owns the `_superseded` rollback
# store, `archive_store` owns cksum, integrity, verification, lookup and
# reporting. DataCruncher delegates to all three below, and the module-level
# names are re-exported here so existing callers
# (`from processing.crunch import parse_cksum`, ...) hold.
from archive.compressed_store import (  # noqa: F401
    ArchiveError, collect_archive_members, is_compressed, remove_loose_archive_files,
    resolve_archive,
)
from archive.archive_store import (  # noqa: F401
    REBUILDABLE_ARCHIVE_FILES, _bare_digest, archive_core_files, archive_entry_valid,
    build_archive_search_index, compress_archive, find_archive_entry, inspect_archive,
    integrity_manifest_errors, is_live_archive_dir, is_superseded_path, list_archives,
    migrate_archive_to_compressed, migrate_cksum, parse_cksum, verify_archive,
    verify_archive_contents, verify_checksum, write_integrity_manifest,
)
from archive.supersession import (  # noqa: F401
    cleanup_superseded, prune_superseded, supersede_archive,
)

# A page carrying fewer than this many characters is blank enough to end the fallback group before
# it (task 00278). Same value and same meaning as `crates/chunk`'s `BLANK_PAGE_CHARS`.
BLANK_PAGE_CHARS = 40

# Add venv site-packages
add_venv_to_path()

# Try importing from venv
try:
    import fitz  # pymupdf
    HAS_PYMUPDF = True
except ImportError:
    HAS_PYMUPDF = False

try:
    import yaml
    HAS_YAML = True
except ImportError:
    HAS_YAML = False

try:
    import docx
    HAS_DOCX = True
except ImportError:
    HAS_DOCX = False


# Entries under ``_superseded`` are historical versions, not part of the live
# library. Keeping them outside the top level makes every existing listing loop
# naturally skip them, but the helper also guards nested/path-based callers.
# The set itself lives in ``utils`` (task 00210) and is shared with the checker.
# The cksum regexes, REBUILDABLE_ARCHIVE_FILES and the archive helpers that
# used to sit here moved to ``_python_scripts/archive/archive_store.py`` (task 00212).


class DataCruncher:
    """Main document processing pipeline."""

    def __init__(self, project_dir: str = None):
        # The tree sits at `_python_scripts/<package>/<module>.py`, so the project root is
        # three levels out from this file (task 00395 moved it out from under `legacy/`, and
        # the count followed the move — four parents reached the Desktop, not the project).
        self.project_dir = Path(project_dir) if project_dir else Path(__file__).parent.parent.parent
        self.input_dir = self.project_dir / "data" / "input"
        self.output_dir = self.project_dir / "data" / "output"
        self.archive_dir = self.project_dir / "data" / "archive"
        self._text_sections = {}
        self.ocr_enabled = False
        self._ocr_policy = None  # True=force | False=disable | None=auto (default: OCR only when needed)
        self._ocr_pages = set()
        self._ocr_cache = {}  # task 094 per-page OCR cache (task 0103: keyed per document)
        self._document_key_cache = {}  # path -> checksum, so OCR keys stay per document
        self._tesseract_warned = False
        self._restored_drop_caps = {}
        self._layout_pdf_candidates = []
        self._outline_supplemented = []
        self._outline_rejected = []
        self._outline_unverified = []
        self._has_embedded_outline = False
        self._page_group_fallback = False
        # `_outline_supplemented` and `_has_embedded_outline` were assigned a second time here
        # with the same values (recurring 00006, step 4 — duplicated code); one assignment each.
        self.progress_callback = None

        # Ensure directories exist
        for d in [self.input_dir, self.output_dir, self.archive_dir]:
            d.mkdir(parents=True, exist_ok=True)

    def compute_checksum(self, filepath: Path) -> str:
        """Compute SHA-256 checksum of a file (fix #12: use utils version)."""
        return compute_sha256(filepath)

    def build_archive_search_index(self, archive_path, dry_run: bool = False) -> dict:
        return build_archive_search_index(archive_path, dry_run=dry_run)

    def build_search_index(self, chunks: list) -> dict:
        """Build the precomputed BM25 search index for a set of chunks (task 057).

        Index is stored per archive so retrieval does not re-tokenize/re-score chunks
        on every question; ``find_relevant_chunks`` loads it and falls back to
        on-the-fly scoring when it is missing (legacy archives).
        """
        documents = []
        for i, chunk in enumerate(chunks, 1):
            doc_id = str(chunk.get("name") or f"chunk_{i:03d}_untitled.md")
            documents.append((doc_id, str(chunk.get("content") or "")))
        return build_bm25_index(documents)

    def validate_pdf_chunks(self, chunks: list, total_pages: int) -> list:
        """Return integrity errors that must block publishing generated PDF chunks."""
        errors = []
        if not chunks:
            return ["No chunks were generated"]
        ordered = sorted(chunks, key=lambda c: (int(c.get("start_page", 0)), int(c.get("end_page", 0))))
        if int(ordered[0].get("start_page", 0)) != 1:
            errors.append("Chunk coverage does not begin at physical page 1")
        previous_end = 0
        for chunk in ordered:
            start, end = int(chunk.get("start_page", 0)), int(chunk.get("end_page", 0))
            if start < 1 or end < start or end > total_pages:
                errors.append(f"Invalid page range {start}-{end} for {chunk.get('title', 'untitled')}")
            if start != previous_end + 1:
                errors.append(f"Page coverage gap/overlap before {chunk.get('title', 'untitled')}: expected {previous_end + 1}, got {start}")
            if not chunk.get("content", "").strip():
                errors.append(f"Empty extracted chunk: {chunk.get('title', 'untitled')}")
            previous_end = end
        if previous_end != total_pages:
            errors.append(f"Chunk coverage ends at page {previous_end}, expected {total_pages}")
        return errors

    def find_archive_entry(self, checksum: str) -> Optional[Path]:
        return find_archive_entry(self.archive_dir, checksum)

    def _archive_entry_valid(self, archive_path: Path, expected_checksum: str = None) -> bool:
        return archive_entry_valid(archive_path, expected_checksum)

    def _verify_archive_contents(self, contents_dir: Path, stored_checksum: str,
                                 recorded_name: str = None) -> bool:
        return verify_archive_contents(contents_dir, stored_checksum, recorded_name)

    def _archive_core_files(self, archive_path: Path) -> list:
        return archive_core_files(archive_path)

    def _write_integrity_manifest(self, archive_path: Path) -> Path:
        return write_integrity_manifest(archive_path)

    def _integrity_manifest_errors(self, archive_path: Path) -> list:
        return integrity_manifest_errors(archive_path)

    def _collect_archive_members(self, archive_path: Path) -> tuple:
        return collect_archive_members(archive_path)

    def _remove_loose_archive_files(self, archive_path: Path) -> None:
        return remove_loose_archive_files(archive_path)

    def _compress_archive(self, archive_path: Path) -> None:
        return compress_archive(archive_path)

    def migrate_archive_to_compressed(self, archive_path: Path, dry_run: bool = False) -> dict:
        return migrate_archive_to_compressed(archive_path, dry_run=dry_run)

    def extract_pdf_outline(self, filepath: Path) -> list:
        """Extract table of contents from PDF outline/TOC."""
        if not HAS_PYMUPDF:
            return []
        self._outline_supplemented = []
        self._outline_rejected = []
        self._outline_unverified = []
        self._has_embedded_outline = False
        try:
            doc = fitz.open(str(filepath))
            # PyMuPDF releases expose either get_toc() or legacy get_outlines().
            if hasattr(doc, "get_toc"):
                toc = doc.get_toc()
                page_count = doc.page_count
                raw_result = [(row[0], str(row[1]), int(row[2]) - 1)
                              for row in toc if len(row) >= 3 and isinstance(row[2], (int, float))
                              and 1 <= int(row[2]) <= page_count]
                result = self._validate_outline_destinations(doc, raw_result)
            else:
                outline = doc.get_outlines()
                result = [item for _, item in self._parse_outline(outline, 0)]
            doc.close()
            self._has_embedded_outline = bool(result)
            # Embedded outlines can be incomplete (for example, two bookmarks
            # for a 476-page book). Supplement missing structural starts using
            # page text and layout evidence; preserve outline entries as primary.
            detected = self._detect_major_pdf_sections(filepath)
            if not result:
                result = detected
            else:
                existing_pages = {item[2] for item in result if isinstance(item[2], int) and item[2] >= 0}
                existing_ids = {self._section_identity(item[1]) for item in result}
                existing_ids.discard(None)
                for candidate in detected:
                    page_no, title = candidate[2], str(candidate[1])
                    identity = self._section_identity(title)
                    if page_no in existing_pages or (identity and identity in existing_ids):
                        continue
                    result.append(candidate)
                    existing_pages.add(page_no)
                    if identity:
                        existing_ids.add(identity)
                    self._outline_supplemented.append({
                        "physical_page": page_no + 1,
                        "title": title,
                        "confidence": "text/layout candidate; review against source",
                    })
            return result
        except Exception as e:
            print(f"  Warning: Could not extract PDF outline: {e}")
            # A broken/missing outline should not suppress text-based detection.
            return self._detect_major_pdf_sections(filepath)

    @staticmethod
    def _section_identity(title: str):
        """Identify numbered major sections so duplicate evidence is not merged twice."""
        import re
        match = re.match(r"^\s*(chapter|appendix)\s+(\d{1,3})(?![\d.])(?=$|(?:\.(?!\d)|[:\s-]))", title, re.I)
        return f"{match.group(1).lower()}:{match.group(2)}" if match else None

    def _validate_outline_destinations(self, doc, entries: list) -> list:
        """Reject dense-page outline bookmarks whose title has no nearby text evidence."""
        import re
        stop = {"chapter", "appendix", "section", "part", "the", "and", "for", "of", "to", "a", "an"}
        metadata_labels = {"front cover", "back cover", "cover", "contents", "table of contents",
                           "picture section", "index", "bibliography", "references", "works cited"}
        accepted = []
        for level, title, page_index in entries:
            title = str(title)
            page = doc[page_index]
            page_text = page.get_text("text")
            terms = [term for term in re.findall(r"[a-z0-9]+", title.casefold())
                     if term not in stop and not term.isdigit()]
            if not terms or title.strip().casefold() in metadata_labels:
                accepted.append((level, title, page_index))
                continue
            nearby = range(max(0, page_index - 1), min(len(doc), page_index + 2))
            evidence = [term for term in terms if any(
                term in set(re.findall(r"[a-z0-9]+", doc[i].get_text("text").casefold())) for i in nearby
            )]
            if not evidence and len(page_text.strip()) > 100:
                self._outline_rejected.append({
                    "title": title, "physical_page": page_index + 1,
                    "reason": "title terms absent from the destination and adjacent pages; dense text page",
                    "action": "boundary omitted; its source text remains in neighboring chunks",
                })
                continue
            if len(evidence) < len(terms):
                self._outline_unverified.append({
                    "title": title, "physical_page": page_index + 1,
                    "matched_terms": evidence,
                    "expected_terms": terms,
                })
            accepted.append((level, title, page_index))
        return accepted

    def _fallback_pdf_page_groups(self, filepath: Path, target_chars: int = None) -> list:
        """Partition unstructured PDFs on physical page boundaries for traceable retrieval.

        Two signals close a group, strongest first: a blank page, which ends the group before it is
        added, and the character target, which ends it when the next page would carry it past. The
        blank page opens the next group rather than joining this one, so it is never absorbed into a
        group that then has to be named after pages it barely holds (task 00278). Measured over the
        stress library it is 2 of 121 pages, so the target remains the definition on every book.
        """
        if not HAS_PYMUPDF:
            return []
        target_chars = target_chars or max(1000, int(os.environ.get("DATA_CRUNCHER_PDF_FALLBACK_CHARS", "2000")))
        doc = fitz.open(str(filepath))
        doc_key = self._document_cache_key(filepath)   # task 0103
        entries, group_start, group_end, group_text, group_size = [], 1, 0, [], 0

        def flush():
            if group_end < group_start:
                return
            entries.append({
                "title": f"Unstructured pages {group_start}-{group_end}", "level": 0,
                "start_page": group_start, "end_page": group_end,
                "page_range": f"{group_start}-{group_end}", "content": "\n\n".join(group_text).strip(),
                # The name is the pipeline's, not the ebook's, so it says so (task 00278).
                "generated": True,
            })

        for page_no, page in enumerate(doc, 1):
            text = self._read_pdf_page_text(page, page_no, doc_key).strip()
            if group_text and len(text) < BLANK_PAGE_CHARS:
                flush()
                group_start, group_text, group_size = page_no, [], 0
            if group_text and group_size + len(text) > target_chars:
                flush()
                group_start, group_text, group_size = page_no, [], 0
            group_end = page_no
            group_text.append(text)
            group_size += len(text)
        flush()
        doc.close()
        return entries

    def _detect_major_pdf_sections(self, filepath: Path) -> list:
        """Detect high-confidence chapter/back-matter starts using page text."""
        if not HAS_PYMUPDF:
            return []
        import re
        self._layout_pdf_candidates = []
        doc = fitz.open(str(filepath))
        doc_key = self._document_cache_key(filepath)   # task 0103
        total_pages = doc.page_count
        found = []
        toc_titles = {}
        for toc_page in doc[:min(20, doc.page_count)]:
            toc_text = toc_page.get_text("text")
            if not re.search(r"^\s*(?:table of )?contents\b", toc_text, re.I | re.M):
                continue
            toc_lines = [" ".join(x.split()) for x in toc_text.splitlines() if x.strip()]
            toc_pattern = re.compile(r"^(Chapter\s+\d+(?![\d.])(?=$|(?:\.(?!\d)|[:\s-]))|Appendix\s+[IVX]+|Picture section|Bibliography|References|Works cited|Index)\b", re.I)
            for line_no, line in enumerate(toc_lines[:-1]):
                match = toc_pattern.match(line)
                if match and toc_lines[line_no + 1].isdigit():
                    key = re.sub(r"\s+", " ", match.group(1).lower())
                    toc_titles[key] = re.sub(r"[.\s]+$", "", line)
            break
        first_major_page = None
        chapter_re = re.compile(r"^\s*CHAPTER\s+(\d{1,3})(?![\d.])(?=$|(?:\.(?!\d)|[:\s-]))[\s:.-]*(.*)$", re.I)
        appendix_re = re.compile(r"^\s*APPENDIX\s+([IVX]+|\d+)\b[\s:.-]*(.*)$", re.I)
        protocol_re = re.compile(r"^\s*PROTOCOL\s+NO\.?\s*(\d{1,3})\b(?:\s*[:.-]\s*(.*))?$", re.I)
        for page_no, page in enumerate(doc):
            page_text = self._read_pdf_page_text(page, page_no + 1, doc_key)
            self._report_progress(0.04 + 0.28 * ((page_no + 1) / max(1, total_pages)),
                                 "Reading document structure", f"Page {page_no + 1} of {total_pages}",
                                 item=page_no + 1, total=total_pages)
            lines = [" ".join(line.split()) for line in page_text.splitlines() if line.strip()]
            # Contents lists contain many chapter markers; exclude these pages.
            if any(re.match(r"^(contents|table of contents)\b", line, re.I) for line in lines[:5]):
                continue
            for line_no, line in enumerate(lines):
                match = chapter_re.match(line)
                kind = "chapter"
                if not match:
                    match = appendix_re.match(line)
                    kind = "appendix"
                if not match:
                    match = protocol_re.match(line)
                    kind = "protocol"
                if match:
                    if first_major_page is None:
                        first_major_page = page_no
                    title = line
                    # Retain a title printed on the following line when the
                    # heading marker and heading text were laid out separately.
                    if not (match.group(2) or "").strip() and line_no + 1 < len(lines):
                        title = f"{line} {lines[line_no + 1]}"
                    key_match = re.match(r"^(CHAPTER\s+\d+|APPENDIX\s+[IVX]+|PROTOCOL\s+NO\.?\s*\d+)", line, re.I)
                    if key_match:
                        key = re.sub(r"\s+", " ", key_match.group(1).lower())
                        title = toc_titles.get(key, title)
                    found.append((0, title, page_no))
                    break
            else:
                # Bibliography/index are recognized only as isolated heading
                # lines on a page, never from incidental body/contents mentions.
                for line in lines[:4]:
                    if re.fullmatch(r"picture section|plates", line, re.I):
                        if not any(item[1].lower() == "picture section" for item in found):
                            found.append((0, toc_titles.get("picture section", line), page_no))
                        break
                    if re.fullmatch(r"bibliography|references|works cited", line, re.I):
                        if not any(re.match(r"^(bibliography|references|works cited)\b", item[1], re.I)
                                   for item in found):
                            found.append((0, toc_titles.get(line.lower(), line), page_no))
                        break
                    if re.fullmatch(r"index", line, re.I):
                        if not any(re.match(r"^index\b", item[1], re.I) for item in found):
                            found.append((0, toc_titles.get("index", line), page_no))
                        break
        if found and found[0][2] > 0:
            found.append((0, "Front matter", 0))
        layout_sections = self._detect_layout_pdf_sections(doc)
        existing_pages = {item[2] for item in found}
        for section in layout_sections:
            # Explicit headings already detected from page text take priority;
            # one chunk per physical start page avoids redundant boundaries.
            if section[2] not in existing_pages:
                found.append(section)
                existing_pages.add(section[2])
        if found and found[0][2] > 0 and not any(item[1] == "Front matter" for item in found):
            found.append((0, "Front matter", 0))
        doc.close()
        found.sort(key=lambda item: item[2])
        return found

    def _detect_layout_pdf_sections(self, doc) -> list:
        """Use prominent, short page headings when bookmarks/numbered chapters are absent."""
        heading_keyword = re.compile(
            r"^(introduction|preface|foreword|prologue|chapter|part|section|conclusion|"
            r"epilogue|afterword|appendix|bibliography|references|works cited|index|"
            r"acknowledg(?:e)?ments|notes)\b", re.I
        )
        numbered_heading = re.compile(r"^(\d{1,3})(?:\.\d+)*[.)]?\s+[A-Z][^.!?]{1,100}$")
        pages = []
        body_sizes = []
        for page_no, page in enumerate(doc):
            data = page.get_text("dict")
            lines = []
            page_text_lines = [line.strip() for line in page.get_text("text").splitlines() if line.strip()]
            is_contents = any(re.match(r"^(contents|table of contents)\b", line, re.I)
                              for line in page_text_lines[:5])
            for block in data.get("blocks", []):
                for line in block.get("lines", []):
                    spans = [span for span in line.get("spans", []) if span.get("text", "").strip()]
                    if not spans:
                        continue
                    text = " ".join(" ".join(span["text"].split()) for span in spans).strip()
                    if not text:
                        continue
                    size = max(float(span.get("size", 0)) for span in spans)
                    bold = any((int(span.get("flags", 0)) & 16) or
                               re.search(r"bold|black|heavy|semibold", span.get("font", ""), re.I)
                               for span in spans)
                    lines.append({"text": text, "size": size, "bold": bool(bold),
                                  "y": float(line["bbox"][1]), "block": block.get("number")})
                    if len(text) > 35 and size > 0:
                        body_sizes.append(size)
            pages.append((page_no, page.rect.height, is_contents, lines))

        if not body_sizes:
            return []
        body_size = sorted(body_sizes)[len(body_sizes) // 2]
        candidates = []
        seen_titles = set()
        for page_no, page_height, is_contents, lines in pages:
            if is_contents:
                continue
            choices = []
            for line in lines:
                title = " ".join(line["text"].split())
                if len(title) < 3 or len(title) > 110 or not any(ch.isalpha() for ch in title):
                    continue
                if line["y"] > page_height * 0.42:
                    continue
                title_key = re.sub(r"\W+", " ", title.casefold()).strip()
                if title_key in seen_titles:
                    continue
                ratio = line["size"] / body_size if body_size else 0
                is_keyword = bool(heading_keyword.match(title))
                numbered_match = numbered_heading.match(title)
                # Bold footnote and bibliography entries often begin with a
                # number. Accept only short, strongly styled low-number headings;
                # long or high-numbered lines are usually citations/body text.
                is_numbered = bool(numbered_match and int(numbered_match.group(1)) <= 30
                                   and len(title) <= 32 and line["bold"] and ratio >= 1.4)
                chapter_line = re.match(r"^chapter\s+\d{1,3}\b", title, re.I)
                if chapter_line and (len(title) > 75 or int(re.search(r"\d+", title).group()) > 40):
                    is_keyword = False
                is_uppercase_marker = bool(re.fullmatch(
                    r"(?:chapter|appendix|part)\s+(?:\d+|[ivxlcdm]+|one|two|three|four|five|six|seven|eight|nine|ten)",
                    title, re.I,
                )) and title.isupper()
                styled_heading = line["bold"] or ratio >= 1.18 or is_uppercase_marker
                is_keyword = is_keyword and styled_heading
                # Keyword headings are useful at normal size when placed near
                # the top. Other prose titles need clear font prominence.
                accepted = (is_keyword or (is_numbered and styled_heading) or
                            (page_no >= 2 and ratio >= 1.45 and line["bold"]))
                if accepted:
                    score = (4 if is_keyword else 3 if is_numbered else 2) + min(ratio, 2.0)
                    choices.append((score, line, title_key))
            if choices:
                _, chosen, title_key = max(choices, key=lambda item: item[0])
                seen_titles.add(title_key)
                candidates.append({"physical_page": page_no + 1, "title": chosen["text"],
                                   "font_size": chosen["size"], "bold": chosen["bold"],
                                   "confidence": "low; typography fallback, review recommended"})

        self._layout_pdf_candidates = candidates
        return [(0, item["title"], item["physical_page"] - 1) for item in candidates]

    def _parse_outline(self, outline, level):
        """Recursively parse PDF outline."""
        result = []
        for item in outline:
            # item is a tuple: [level, title, dest, ...]
            if isinstance(item, (list, tuple)):
                lvl = item[0] if len(item) > 0 else level
                title = item[1] if len(item) > 1 else ""
                dest = item[2] if len(item) > 2 else None
                result.append((lvl, str(title) if title else "", dest))
                if len(item) > 6 and isinstance(item[6], list):
                    result.extend(self._parse_outline(item[6], lvl + 1))
        return result

    def extract_pdf_pages_from_outline(self, filepath: Path, outline: list) -> list:
        """Map outline entries to page numbers in the PDF."""
        if not HAS_PYMUPDF:
            return []
        doc = fitz.open(str(filepath))
        result = []
        total_pages = doc.page_count

        for level, title, dest in outline:
            page_num = 0
            if dest:
                if isinstance(dest, int):
                    page_num = dest
                elif isinstance(dest, str):
                    try:
                        page_num = int(dest)
                    except ValueError:
                        pass
                else:
                    try:
                        page_num = doc.resolve_dest(dest)[0]
                    except Exception:
                        page_num = 0  # unresolvable destination: fall back to the first page (task 00113; was a bare except)
            result.append({
                "title": title,
                "level": level,
                "page": page_num + 1,  # 1-indexed
                "page_range": None  # Will be filled in
            })
        doc.close()

        # Several outline destinations can land on one physical page. Page
        # extraction cannot split those headings' text without layout-level
        # segmentation, so group them into one traceable chunk and say so.
        result.sort(key=lambda item: item["page"])
        grouped = []
        for entry in result:
            if grouped and grouped[-1]["page"] == entry["page"]:
                grouped[-1].setdefault("outline_headings", [grouped[-1]["title"]]).append(entry["title"])
                grouped[-1]["level"] = min(grouped[-1]["level"], entry["level"])
            else:
                entry["outline_headings"] = [entry["title"]]
                grouped.append(entry)
        result = grouped

        if result and result[0]["page"] > 1:
            result.insert(0, {"title": "Front matter", "level": 0, "page": 1,
                              "outline_headings": []})

        # Fill page ranges using the next distinct physical page.
        for i, entry in enumerate(result):
            start_page = entry["page"]
            if i + 1 < len(result):
                end_page = result[i + 1]["page"] - 1
            else:
                end_page = total_pages
            entry["page_range"] = f"{start_page}-{end_page}"
            entry["start_page"] = start_page
            entry["end_page"] = end_page

        return result

    @staticmethod
    def _printed_page_label(page_labels: list, pdf_page: int):
        if 1 <= pdf_page <= len(page_labels):
            label = page_labels[pdf_page - 1]
            return label if label not in (None, "") else None
        return None

    @classmethod
    def _first_chapter_entry(cls, toc_entries: list):
        """Find Chapter 1 only when a title explicitly supports it; never guess."""
        for entry in toc_entries:
            title = normalize_title(str(entry.get("title") or "")).strip()
            lower = title.casefold()
            if re.match(r"^(chapter|chap\.?)\s+(1|one|i)\b", lower) or re.match(r"^1[.\s]+", lower):
                return entry
        return None

    @staticmethod
    def _is_back_matter_title(title: str) -> bool:
        """Explicit back-matter headings only; do not infer printed page numbering."""
        text = re.sub(r"[\s\.:;_-]+", " ", str(title or "")).strip().casefold()
        if not text:
            return False
        patterns = (
            r"^index(?:\b|$)", r"^(?:bibliography|bibliographical references)(?:\b|$)",
            r"^(?:references|reference list|works cited)(?:\b|$)",
            r"^(?:endnotes|end notes|footnotes)(?:\b|$)", r"^notes(?:\b|$)",
            r"^(?:appendix|appendices)(?:\b|$)", r"^glossary(?:\b|$)",
            r"^(?:acknowledgments|acknowledgements)(?:\b|$)", r"^(?:back matter|colophon)(?:\b|$)",
            r"^(?:copyright|legal notice|credits|permissions)(?:\b|$)",
            r"^about (?:the )?author(?:\b|$)", r"^author(?:s| information)(?:\b|$)",
            r"^contributors(?:\b|$)", r"^(?:further|suggested|recommended) reading(?:\b|$)",
        )
        return any(re.search(pattern, text) for pattern in patterns)

    @classmethod
    def _page_back_matter_title(cls, page_text: str):
        lines = [re.sub(r"\s+", " ", line).strip(" .:;_-\t\r\n") for line in page_text.splitlines()]
        lines = [line for line in lines if line]
        # Headings can be on the first line; scan only a small leading block.
        for line in lines[:6]:
            if cls._is_back_matter_title(line):
                return line
        return None

    def _pdf_page_metadata(self, filepath: Path, toc_entries: list, total_pages: int) -> dict:
        """Collect original PDF and optional printed-page metadata without inferring pagination."""
        page_labels = [""] * total_pages
        labels_embedded = False
        if HAS_PYMUPDF:
            try:
                doc = fitz.open(str(filepath))
                page_labels = [doc[i].get_label() or "" for i in range(doc.page_count)]
                labels_embedded = bool(doc.get_page_labels()) or any(page_labels)
                doc.close()
            except Exception:
                page_labels = [""] * total_pages
                labels_embedded = False
        first_chapter = self._first_chapter_entry(toc_entries)
        first_start = int(first_chapter["start_page"]) if first_chapter and first_chapter.get("start_page") else None
        first_title_page = first_start
        content_start = first_start
        printed_map = [
            {"pdf_page": index + 1, "printed_page": label}
            for index, label in enumerate(page_labels)
            if label not in (None, "")
        ]
        unnumbered = [index + 1 for index, label in enumerate(page_labels) if label in (None, "")]
        front_matter = list(range(1, content_start)) if content_start else []

        # Back matter is identified by explicit PDF outline titles and/or
        # explicit page-leading headings. Printed pagination is never inferred.
        back_matter_candidates = []
        if content_start:
            for entry in toc_entries:
                title = entry.get("title") or ""
                start = entry.get("start_page")
                if isinstance(start, int) and start >= content_start and self._is_back_matter_title(title):
                    back_matter_candidates.append({"pdf_page": start, "title": title, "source": "PDF outline"})
            if HAS_PYMUPDF:
                try:
                    source_doc = fitz.open(str(filepath))
                    scan_start = max(0, content_start - 1)
                    for page_index in range(scan_start, source_doc.page_count):
                        title = self._page_back_matter_title(source_doc[page_index].get_text("text") or "")
                        if title:
                            back_matter_candidates.append({"pdf_page": page_index + 1, "title": title, "source": "page heading"})
                    source_doc.close()
                except Exception:
                    pass

        back_matter_candidates.sort(key=lambda item: item["pdf_page"])
        # Deduplicate pages retained from both outline and page-heading scans.
        unique_back_matter = {}
        for item in back_matter_candidates:
            unique_back_matter.setdefault(item["pdf_page"], item)
        back_matter_candidates = list(unique_back_matter.values())
        back_matter_start = back_matter_candidates[0]["pdf_page"] if back_matter_candidates else None
        back_matter_pages = list(range(back_matter_start, total_pages + 1)) if back_matter_start else []
        if content_start:
            content_end = back_matter_start - 1 if back_matter_start else total_pages
            content_page_count = max(0, content_end - content_start + 1)
        else:
            content_end = None
            content_page_count = None
        return {
            "total_pdf_pages": total_pages,
            "original_pdf_page_count": total_pages,
            "pdf_page_index_base": 1,
            # Physical PDF boundaries only; printed pagination is never inferred.
            "content_start_pdf_page": content_start,
            "content_end_pdf_page": content_end,
            "content_page_count": content_page_count,
            "main_content_page_count": content_page_count,
            "content_end_verified": bool(content_start and content_end is not None),
            "content_end_source": "last main-content page before explicit back matter" if back_matter_start else "last physical PDF page; no explicit back matter detected" if content_start else None,
            "back_matter_start_pdf_page": back_matter_start,
            "back_matter_pdf_pages": back_matter_pages,
            "back_matter_page_count": len(back_matter_pages),
            "back_matter_titles": back_matter_candidates,
            "back_matter_detection": "explicit PDF outline titles + page-leading headings; no printed-page inference",
            "front_matter_pdf_pages": front_matter,
            "front_matter_page_count": len(front_matter) if content_start else None,
            "first_chapter_title": first_chapter.get("title") if first_chapter else None,
            "first_chapter_start_pdf_page": first_start,
            "first_chapter_title_pdf_page": first_title_page,
            "first_chapter_start_printed_page": self._printed_page_label(page_labels, first_start) if first_start else None,
            "first_chapter_title_printed_page": self._printed_page_label(page_labels, first_title_page) if first_title_page else None,
            # Printed numbering is used only when explicitly present in PDF labels.
            "printed_page_labels_embedded": labels_embedded,
            "printed_page_map": printed_map,
            "printed_page_offset": None,
            "printed_numbering_restarts": None,
            "printed_page_count": None,
            "unnumbered_pdf_pages": unnumbered if labels_embedded else None,
            "page_labels_embedded": labels_embedded,
        }

    def create_map_yaml(self, toc_entries: list, filepath: Path) -> dict:
        """Create map.yaml with chapter/section to page range mapping."""
        total_pages = self._get_page_count(filepath)
        is_pdf = filepath.suffix.lower() == ".pdf"
        pdf_metadata = self._pdf_page_metadata(filepath, toc_entries, total_pages) if is_pdf else {}
        printed_lookup = {item["pdf_page"]: item["printed_page"] for item in pdf_metadata.get("printed_page_map", [])}
        map_data = {
            "document": filepath.name,
            "processed_at": datetime.now().isoformat(),
            "total_pages": total_pages,
            "total_pdf_pages": total_pages if is_pdf else None,
            "page_numbering": {
                "start_page_end_page_semantics": "1-based physical page positions in the source PDF" if is_pdf else None,
                "start_page_end_page_aliases": "start_page/end_page are retained; start_pdf_page/end_pdf_page are authoritative for PDFs" if is_pdf else None,
                "printed_page_labels": "explicit PDF page labels are preserved; printed numbering is not inferred" if is_pdf else None,
                "non_pdf_locations": "logical section order; page numbers are unavailable" if not is_pdf else None,
                **pdf_metadata,
            },
            "entries": [],
            "warnings": []
        }
        if not is_pdf and getattr(self, "_epub_page_groups", False):
            map_data["structure_detection"] = {"method": "epub_source_page_groups", "confidence": "source pages preserved; semantic chapter boundaries unavailable", "target_characters": max(1000, int(os.environ.get("DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS", "8000")))}
            map_data["warnings"].append("This scan-style EPUB has one XHTML file per source page and no reliable article-level structure; chunks group consecutive EPUB source pages and must not be treated as chapters.")
        if is_pdf and self._page_group_fallback:
            map_data["structure_detection"] = {
                "method": "physical_page_groups",
                "confidence": "low; pages were grouped for retrieval because no reliable chapter boundaries were found",
                "target_characters": max(1000, int(os.environ.get("DATA_CRUNCHER_PDF_FALLBACK_CHARS", "2000"))),
            }
            map_data["warnings"].append(
                "No reliable chapter/section starts were detected. Chunks follow physical page groups for retrieval and must not be treated as semantic chapters; use OCR if pages contain scanned text."
            )
        if is_pdf and (self._outline_rejected or self._outline_unverified):
            map_data["outline_destination_checks"] = {
                "rejected_candidates": self._outline_rejected,
                "unverified_candidates": self._outline_unverified,
            }
            if self._outline_rejected:
                map_data["warnings"].append(
                    "Some embedded outline bookmarks had no text support at dense destination pages and were omitted as likely false chapter boundaries; review outline_destination_checks."
                )
            if self._outline_unverified:
                map_data["warnings"].append(
                    "Some embedded outline titles were only partially supported by nearby extracted text; review outline_destination_checks."
                )
        if is_pdf and self._has_embedded_outline and self._outline_supplemented:
            map_data["structure_detection"] = {
                "method": "embedded_outline_supplemented_with_text_and_layout",
                "confidence": "outline is primary; supplemental starts need source review",
                "supplemental_candidates": self._outline_supplemented,
            }
            map_data["warnings"].append(
                "The embedded PDF outline was supplemented with text/layout heading candidates because it may omit sections; review supplemental starts against the source."
            )
        elif is_pdf and self._layout_pdf_candidates and not self._has_embedded_outline:
            map_data["structure_detection"] = {
                "method": "typography_fallback",
                "confidence": "low; manually review candidate boundaries",
                "candidates": self._layout_pdf_candidates,
            }
            map_data["warnings"].append(
                "PDF sections were inferred from typography because no usable embedded outline or numbered chapter headings were found; review the proposed boundaries."
            )
        elif is_pdf and self._has_embedded_outline:
            # The clean case: the outline leg ran, nothing was rejected, nothing was unverified and nothing
            # was supplemented. It used to write no block at all, so the reader had no record of which leg
            # produced the structure on the best-behaved books (00276).
            map_data["structure_detection"] = {
                "method": "embedded_outline_as_written",
                "confidence": "the document's own outline; every destination resolved against the pages it names",
            }
        elif is_pdf and not self._has_embedded_outline and not self._page_group_fallback:
            # The other hole (00277): no embedded bookmark survived, so the starts came off the page text
            # and the typography leg proposed nothing. `_page_group_fallback` already wrote its own method
            # above, so it is excluded here rather than overwritten.
            map_data["structure_detection"] = {
                "method": "detected_text_starts",
                "confidence": "no embedded outline; the starts were read off the page text",
            }

        if is_pdf and HAS_PYMUPDF:
            try:
                source_doc = fitz.open(str(filepath))
                contents_text = "\n".join(page.get_text("text") for page in source_doc[:min(20, source_doc.page_count)])
                source_doc.close()
                contents_lists_index = re.search(r"^\s*Index\s*[.\s]*\n\s*\d+\s*$", contents_text, re.I | re.M)
                has_index_section = any(re.fullmatch(r"\s*Index\s*", str(entry.get("title", "")), re.I) for entry in toc_entries)
                if contents_lists_index and not has_index_section:
                    map_data["warnings"].append("Printed contents lists an index, but no index section was detected in source text; verify source completeness.")
            except Exception as exc:
                map_data["warnings"].append(f"Could not cross-check printed contents: {exc}")

            quality = self.analyze_pdf_text_quality(filepath)
            if self._ocr_pages:
                ocr_done = set(self._ocr_pages)
                quality["ocr_pages"] = sorted(ocr_done)
                quality["image_only_pages"] = [page for page in quality["image_only_pages"] if page not in ocr_done]
            map_data["extraction_quality"] = quality
            if quality["image_only_pages"]:
                # Task 039: auto-enable OCR when images have no text equivalent,
                # unless the user explicitly disabled it via --no-ocr / ocr=False.
                if self._ocr_policy is not False:
                    self.ocr_enabled = True
                map_data["warnings"].append(
                    "Pages with images but little/no extractable text may need OCR: "
                    + ", ".join(map(str, quality["image_only_pages"][:30]))
                )
            if quality["garbled_pages"]:
                map_data["warnings"].append(
                    "Pages with suspicious replacement-character rates need review: "
                    + ", ".join(map(str, quality["garbled_pages"][:30]))
                )

        for entry in toc_entries:
            map_data["entries"].append({
                "title": normalize_title(entry["title"]),  # fix #11: normalize whitespace
                "level": entry["level"],
                "start_page": entry["start_page"],
                "end_page": entry["end_page"],
                "page_range": entry["page_range"],
                "start_pdf_page": entry["start_page"],
                "end_pdf_page": entry["end_page"],
                "title_pdf_page": entry["start_page"] if is_pdf else None,
                "title_printed_page": printed_lookup.get(entry["start_page"]) if is_pdf else None,
                "start_printed_page": printed_lookup.get(entry["start_page"]) if is_pdf else None,
                "end_printed_page": printed_lookup.get(entry["end_page"]) if is_pdf else None,
                "actual_page_count": entry["end_page"] - entry["start_page"] + 1 if is_pdf else None,
                "summary_available": False,
                "summary_scope": None,
                "summary_page_range_pdf": None,
                "summary_page_range_printed": None,
                "raw_text_available": bool(entry.get("source_range")) or is_pdf,
                **({"source_range": entry["source_range"]} if entry.get("source_range") else {}),
                **({"source_locations": entry["source_locations"]} if entry.get("source_locations") else {}),
                **({"outline_headings": [normalize_title(t) for t in entry["outline_headings"]]}
                   if len(entry.get("outline_headings", [])) > 1 else {}),
                # Task 00278: emitted only when true, so an outline book's entries block stays
                # byte-identical and the two legs are told apart without a key on every entry.
                **({"title_generated": True} if entry.get("generated") else {}),
            })
            if len(entry.get("outline_headings", [])) > 1:
                map_data["warnings"].append(
                    f"Multiple outline headings start on physical page {entry['start_page']}; "
                    "their text is grouped because page-level extraction cannot separate them."
                )

        return map_data

    def analyze_pdf_text_quality(self, filepath: Path) -> dict:
        """Flag likely text extraction gaps without silently rewriting source text."""
        if not HAS_PYMUPDF:
            return {"checked_pages": 0, "low_text_pages": [], "image_only_pages": [], "garbled_pages": []}
        doc = fitz.open(str(filepath))
        total_pages = doc.page_count
        low_text, image_only, garbled = [], [], []
        for page_no, page in enumerate(doc, 1):
            text = page.get_text("text")
            visible = [char for char in text if not char.isspace()]
            if len(visible) < 20:
                low_text.append(page_no)
                if page.get_images(full=True):
                    image_only.append(page_no)
            if visible:
                replacement_ratio = text.count("\ufffd") / len(visible)
                if text.count("\ufffd") >= 3 and replacement_ratio > 0.01:
                    garbled.append(page_no)
        doc.close()
        return {"checked_pages": total_pages, "low_text_pages": low_text,
                "image_only_pages": image_only, "garbled_pages": garbled}

    def _finalize_ocr_quality(self, map_data: dict) -> None:
        """Record pages that actually received OCR-derived text, after chunking.

        The auto-OCR decision is made during map creation (quality analysis), but
        OCR is applied while chunks are extracted, so the final map must reflect
        which pages were actually OCR-processed and which still need it.
        """
        if not self._ocr_pages:
            return
        ocr_done = sorted(self._ocr_pages)
        map_data["ocr_pages"] = ocr_done
        map_data["warnings"].append(
            "OCR-derived text was used on physical pages: " + ", ".join(map(str, ocr_done)))
        quality = map_data.get("extraction_quality")
        remaining = []
        if isinstance(quality, dict):
            remaining = [page for page in quality.get("image_only_pages", []) if page not in self._ocr_pages]
            quality["ocr_pages"] = ocr_done
            quality["image_only_pages"] = remaining
            quality["remaining_image_only_pages"] = remaining  # task 094: inspect reads this key
        if remaining:
            map_data["warnings"] = [
                ("Pages with images but little/no extractable text may need OCR: "
                 + ", ".join(map(str, remaining[:30])))
                if w.startswith("Pages with images but little/no extractable text may need OCR: ")
                else w
                for w in map_data["warnings"]
            ]
        else:
            map_data["warnings"] = [
                w for w in map_data["warnings"]
                if not w.startswith("Pages with images but little/no extractable text may need OCR: ")
            ]

    def _restore_pdf_drop_caps(self, page, text: str, physical_page: int) -> str:
        """Restore a missing paragraph initial only when PDF geometry proves it."""
        import statistics
        words = page.get_text("words")
        body_heights = [w[3] - w[1] for w in words
                        if len(w[4]) > 2 and any(ch.isalpha() for ch in w[4])]
        if not body_heights:
            return text
        median_height = statistics.median(body_heights)
        caps = [w for w in words if len(w[4]) == 1 and w[4].isupper()
                and (w[3] - w[1]) >= median_height * 1.5]
        for cap in caps:
            candidates = [w for w in words if w[4]
                          and abs(w[0] - cap[2]) <= 3
                          and min(w[3], cap[3]) - max(w[1], cap[1]) >= 2]
            if not candidates:
                continue
            vertical_distance = min(abs(w[1] - cap[1]) for w in candidates)
            nearest = [w for w in candidates if abs(w[1] - cap[1]) == vertical_distance]
            if len(nearest) != 1:
                continue
            following = nearest[0]
            if not following[4][0].islower():
                continue
            # Require the extracted word to begin a source line. This avoids
            # changing normal single-letter initials elsewhere in the prose.
            pattern = re.compile(r"(?m)^([ \t]*)" + re.escape(following[4]) + r"(?!\w)")
            matches = list(pattern.finditer(text))
            if len(matches) != 1:
                continue
            match = matches[0]
            text = text[:match.start()] + match.group(1) + cap[4] + text[match.end(1):]
            self._restored_drop_caps[physical_page] = {
                "letter": cap[4], "following_text": following[4],
                "reason": "isolated large capital overlaps the line-start lowercase word"
            }
        return text

    def _get_page_count(self, filepath: Path) -> int:
        """Get page count of a document (fix #9: better DOCX estimation)."""
        if filepath.suffix.lower() in (".pdf",):
            if HAS_PYMUPDF:
                try:
                    doc = fitz.open(str(filepath))
                    count = doc.page_count
                    doc.close()
                    return count
                except Exception:
                    pass  # unreadable PDF: fall through to the 0 below (task 00113; was a bare except)
        elif filepath.suffix.lower() in (".docx",):
            if HAS_DOCX:
                return estimate_docx_pages(filepath)
        return 0

    def extract_pdf_text(self, filepath: Path, start_page: int = 0, end_page: int = None) -> str:
        """Extract text from PDF pages."""
        if not HAS_PYMUPDF:
            return ""
        try:
            doc = fitz.open(str(filepath))
            doc_key = self._document_cache_key(filepath)   # task 0103
            pages = doc[min(start_page, doc.page_count):min(end_page or doc.page_count, doc.page_count)]
            text = ""
            for page_index, page in enumerate(pages, start=min(start_page, doc.page_count)):
                page_text = self._read_pdf_page_text(page, page_index + 1, doc_key)
                text += page_text + "\n--- PAGE BREAK ---\n"
            doc.close()
            return text
        except Exception as e:
            print(f"  Error extracting PDF text: {e}")
            return ""

    def _document_cache_key(self, filepath) -> str:
        """Per-document identity for caches (task 0103).

        The OCR cache used to key on `getattr(self, "_current_checksum", "")`, an
        attribute nothing ever assigned, so every document shared one key and a
        later book could be served an earlier book's page text. The checksum is
        the archive's own key; it is memoised per path so the repeated
        per-chunk extractions of one document do not re-hash the file.
        """
        path = str(Path(filepath))
        key = self._document_key_cache.get(path)
        if key is None:
            try:
                key = self.compute_checksum(Path(filepath))
            except Exception:
                key = path
            self._document_key_cache[path] = key
        return key

    def _read_pdf_page_text(self, page, physical_page: int, doc_key: str = "") -> str:
        """Use native text first; optionally OCR low-text pages with local Tesseract."""
        text = self._restore_pdf_drop_caps(page, page.get_text("text"), physical_page)
        if not self.ocr_enabled or len("".join(text.split())) >= 40:
            return text
        import shutil as sh
        executable = sh.which("tesseract")
        if not executable:
            if self._ocr_policy is None:
                # warn ONCE per document, not once per page
                if not getattr(self, "_tesseract_warned", False):
                    print("  Warning: OCR auto-enabled but tesseract is unavailable; keeping native text")
                    self._tesseract_warned = True
                return text
            raise RuntimeError("--ocr was requested but the tesseract executable is unavailable")
        lang = os.environ.get("DATA_CRUNCHER_OCR_LANGUAGE", "eng")
        dpi = int(os.environ.get("DATA_CRUNCHER_OCR_DPI", "2"))
        image = page.get_pixmap(matrix=fitz.Matrix(dpi, dpi), alpha=False).tobytes("png")
        # per-page cache keyed by (source document, page, lang, dpi)
        cache_key = (doc_key, physical_page, lang, dpi)
        cached = self._ocr_cache.get(cache_key)
        if cached is not None:
            self._ocr_pages.add(physical_page); return cached
        try:
            result = subprocess.run([executable, "stdin", "stdout", "-l", lang],
                                    input=image, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    check=False, timeout=int(os.environ.get("DATA_CRUNCHER_OCR_TIMEOUT", "120")))
        except subprocess.TimeoutExpired as exc:
            print(f"  Warning: OCR timed out on page {physical_page}; keeping native text")
            return text
        if result.returncode:
            raise RuntimeError(f"Tesseract failed on PDF page {physical_page}: {result.stderr.decode(errors='replace')}")
        ocr_text = result.stdout.decode("utf-8", errors="replace").strip()
        if len("".join(ocr_text.split())) > len("".join(text.split())):
            self._ocr_pages.add(physical_page)
            out = f"[OCR-derived text; physical page {physical_page}]\n{ocr_text}"
            self._ocr_cache[cache_key] = out
            return out
        return text

    def extract_docx_text(self, filepath: Path) -> str:
        """Extract text from DOCX file."""
        if not HAS_DOCX:
            return ""
        try:
            document = docx.Document(str(filepath))
            return "\n".join(para.text for para in document.paragraphs)
        except Exception as e:
            print(f"  Error extracting DOCX text: {e}")
            return ""

    @staticmethod
    def _html_records(markup: str) -> list:
        """Extract block text and heading boundaries without third-party HTML deps."""
        class Blocks(HTMLParser):
            HEADINGS = {"h1", "h2", "h3"}
            BLOCKS = {"h1", "h2", "h3", "p", "li", "div", "section"}
            def __init__(self):
                super().__init__(convert_charrefs=True)
                self.blocks=[]; self.stack=[]; self.buf=[]; self.capture=None
            def _flush(self, tag):
                value=" ".join("".join(self.buf).split())
                if value: self.blocks.append((value, tag in self.HEADINGS))
                self.buf=[]; self.capture=None
            def handle_starttag(self, tag, attrs):
                if tag in self.BLOCKS:
                    # flush any in-progress capture instead of losing text
                    if self.capture is not None: self._flush(self.capture)
                    self.capture=tag; self.buf=[]; self.stack.append(tag)
            def handle_data(self, data):
                if self.capture is not None or (self.stack and self.stack[-1] in self.HEADINGS):
                    self.buf.append(data)
            def handle_endtag(self, tag):
                if self.stack and self.stack[-1]==tag: self.stack.pop()
                if self.capture==tag:
                    self._flush(tag)
            def close(self):
                super().close()
                if self.capture is not None: self._flush(self.capture)
        parser=Blocks(); parser.feed(markup); parser.close(); return parser.blocks

    def extract_text_sections(self, filepath: Path) -> list:
        """Extract logical sections from DOCX, TXT, HTML, or EPUB sources."""
        ext = filepath.suffix.lower()
        self._epub_page_groups = False
        self._epub_page_section_records = []
        records = []
        if ext == ".docx":
            # Walk body children in order; emit tables as markdown; detect heading
            # via style name OR w:outlineLvl; preserve table cell text. (task 093)
            W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
            try:
                with zipfile.ZipFile(filepath) as archive:
                    root = ET.fromstring(archive.read("word/document.xml"))
            except (KeyError, ET.ParseError, zipfile.BadZipFile) as exc:
                raise ValueError(f"malformed DOCX: missing or invalid word/document.xml: {exc}") from exc
            body = root.find(W + "body")
            children = list(body) if body is not None else list(root.iter(W + "p")) + list(root.iter(W + "tbl"))

            def _para_text(el):
                return "".join(node.text or "" for node in el.iter(W + "t")).strip()

            def _is_heading(el):
                ppr = el.find(W + "pPr")
                if ppr is None: return False
                style_node = ppr.find(W + "pStyle")
                if style_node is not None and style_node.attrib.get(W + "val", "").lower().startswith("heading"):
                    return True
                outline = ppr.find(W + "outlineLvl")
                return outline is not None

            for child in children:
                tag = child.tag.rsplit("}", 1)[-1]
                if tag == "p":
                    value = _para_text(child)
                    if value: records.append((value, _is_heading(child)))
                elif tag == "tbl":
                    rows = []
                    for tr in child.iter(W + "tr"):
                        cells = [" ".join(_para_text(tc).split()).replace("|", "\\|") for tc in tr.findall(W + "tc")]
                        if any(cells): rows.append(cells)
                    if rows:
                        width = max(len(r) for r in rows)
                        rows = [r + [""] * (width - len(r)) for r in rows]
                        md = ["| " + " | ".join(rows[0]) + " |", "|" + "---|" * width]
                        for r in rows[1:]: md.append("| " + " | ".join(r) + " |")
                        records.append(("\n".join(md), False))
        else:
            if ext == ".txt":
                raw = filepath.read_text(encoding="utf-8", errors="replace")
            elif ext == ".html":
                records = self._html_records(filepath.read_text(encoding="utf-8", errors="replace"))
                raw = None
            elif ext == ".epub":
                try:
                    book = zipfile.ZipFile(filepath)
                except zipfile.BadZipFile as exc:
                    raise ValueError(f"malformed EPUB (not a zip): {exc}") from exc
                with book:
                    try:
                        container = ET.fromstring(book.read("META-INF/container.xml"))
                    except KeyError as exc:
                        raise ValueError("malformed EPUB: missing META-INF/container.xml") from exc
                    except ET.ParseError as exc:
                        raise ValueError(f"malformed EPUB container.xml: {exc}") from exc
                    rootfile = next((x for x in container.iter() if x.tag.endswith("rootfile")), None)
                    if rootfile is None or not rootfile.attrib.get("full-path"):
                        raise ValueError("malformed EPUB: no rootfile full-path in container.xml")
                    from urllib.parse import unquote as _unquote
                    opf_path = _unquote(rootfile.attrib["full-path"].split("#", 1)[0])
                    try:
                        opf = ET.fromstring(book.read(opf_path))
                    except KeyError as exc:
                        raise ValueError(f"malformed EPUB: OPF package not found at {opf_path}") from exc
                    except ET.ParseError as exc:
                        raise ValueError(f"malformed EPUB OPF: {exc}") from exc
                    base = Path(opf_path).parent
                    from urllib.parse import unquote as _unquote
                    manifest = {x.attrib["id"]: _unquote((x.attrib.get("href") or "").split("#", 1)[0])
                                for x in opf.iter()
                                if x.tag.endswith("item") and x.attrib.get("id") and x.attrib.get("href") and
                                ("xhtml" in x.attrib.get("media-type", "").lower() or
                                 x.attrib.get("media-type", "").lower().endswith("html"))}
                    spine = [x.attrib["idref"] for x in opf.iter() if x.tag.endswith("itemref") and x.attrib.get("idref")]
                    raw_parts = []
                    spine_parts = []
                    for ref in spine:
                        href = manifest.get(ref)
                        if href:
                            item = (base / href).as_posix()
                            try:
                                try:
                                    markup = book.read(item).decode("utf-8", errors="replace")
                                except KeyError:
                                    markup = book.read(href).decode("utf-8", errors="replace")
                            except (KeyError, UnicodeDecodeError) as exc:
                                print(f"  Warning: skipping unreadable EPUB spine item {item}: {exc}")
                                continue
                            raw_parts.append(markup)
                            spine_parts.append((item, markup))
                    page_parts = []
                    for item, markup in spine_parts:
                        match = re.search(r"(?:^|/)page_(\d+)\.(?:x?html?)$", item, re.I)
                        if match:
                            page_parts.append((int(match.group(1)), item, self._html_records(markup)))
                    if len(page_parts) >= 10 and len(page_parts) >= 0.75 * len(spine_parts):
                        page_parts.sort(key=lambda part: part[0])
                        groups, group_pages, group_chars = [], [], 0
                        target = max(1000, int(os.environ.get("DATA_CRUNCHER_EPUB_PAGE_GROUP_CHARS", "8000")))
                        def flush_epub_pages():
                            if not group_pages:
                                return
                            first, last = group_pages[0][0], group_pages[-1][0]
                            body = "\n\n".join(
                                f"[EPUB source page {number}; {Path(href).name}]\n{text}"
                                for number, href, text in group_pages if text
                            )
                            groups.append({"title": f"EPUB source pages {first}-{last}", "content": body,
                                           "start_page": None, "end_page": None, "level": 0,
                                           "source_range": f"{first}-{last}",
                                           "source_locations": [Path(href).name for number, href, text in group_pages]})
                        for number, href, blocks in page_parts:
                            text = "\n\n".join(value for value, is_heading in blocks)
                            if group_pages and group_chars + len(text) > target:
                                flush_epub_pages(); group_pages, group_chars = [], 0
                            group_pages.append((number, href, text)); group_chars += len(text)
                        flush_epub_pages()
                        self._epub_page_groups = True
                        self._epub_page_section_records = groups
                        records, raw = [], None
                    else:
                        records = []
                        for markup in raw_parts: records.extend(self._html_records(markup))
                        raw = None
            else:
                raise ValueError(f"Unsupported text format: {ext}")
            if ext == ".txt":
                for line in raw.splitlines():
                    value = line.strip()
                    if value:
                        is_markdown_heading = bool(re.match(r"^#{1,3}\s+", value))
                        is_numbered_heading = bool(re.match(
                            r"^(chapter\s+(?:\d+|[ivxlcdm]+|one|two|three|four|five|six|seven|eight|nine|ten|"
                            r"eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty)|"
                            r"appendix\s+(?:[ivxlcdm]+|\d+))\b", value, re.I
                        ))
                        records.append((value.lstrip("# "), is_markdown_heading or is_numbered_heading))

        if ext == ".epub" and getattr(self, "_epub_page_groups", False):
            self._text_sections[str(filepath)] = self._epub_page_section_records
            return self._epub_page_section_records
        sections = []
        current_title = "Document text"
        body = []
        for value, is_heading in records:
            if is_heading and body:
                sections.append((current_title, "\n\n".join(body)))
                body = []
            if is_heading:
                current_title = value
            else:
                body.append(value)
        if body or not sections:
            sections.append((current_title, "\n\n".join(body)))
        # Bound pathological single sections without splitting words.
        result = []
        for title, content in sections:
            paragraphs = content.split("\n\n")
            part, size, part_no = [], 0, 1
            for paragraph in paragraphs:
                if size and size + len(paragraph) > 8000:
                    result.append({"title": f"{title} (part {part_no})", "content": "\n\n".join(part), "start_page": None, "end_page": None, "level": 0})
                    part_no += 1; part = []; size = 0
                part.append(paragraph); size += len(paragraph)
            if part:
                result.append({"title": title if part_no == 1 else f"{title} (part {part_no})", "content": "\n\n".join(part), "start_page": None, "end_page": None, "level": 0})
        self._text_sections[str(filepath)] = result
        return result

    def _report_progress(self, fraction: float, stage: str, detail: str = "",
                         item: Optional[int] = None, total: Optional[int] = None):
        """Report pipeline progress.

        Calls the in-process callback when one is supplied, and — when
        `DATA_CRUNCHER_PROGRESS_FILE` names a writable path — mirrors the same
        numbers to that file so an outside runner (the web UI's job board) can
        poll progress without parsing stdout. `item`/`total` carry item-level
        counts (a page, a chapter) for a granular bar; writes go through a
        `.tmp` sibling so a reader never sees a half-written payload.
        """
        if self.progress_callback:
            try:
                self.progress_callback(max(0.0, min(1.0, fraction)), stage, detail)
            except Exception:
                pass
        out = os.environ.get("DATA_CRUNCHER_PROGRESS_FILE")
        if not out:
            return
        try:
            payload = {
                "fraction": max(0.0, min(1.0, fraction)),
                "stage": stage,
                "detail": detail,
                "item": item,
                "total": total,
            }
            tmp = out + ".tmp"
            with open(tmp, "w") as fh:
                json.dump(payload, fh)
            os.replace(tmp, out)
        except OSError:
            pass

    def process_document(self, filepath: Path, summarize: bool = False, force: bool = False,
                         ocr: Optional[bool] = None, compress: bool = False, progress_callback=None,
                         summarize_timeout=None) -> dict:
        """Process a single document through the full pipeline.

        Uses a temp directory for rollback safety (fix #12) and progress
        bars (fix #5). The archive entry is the working copy — there is
        no separate documents/ tree (task 00208).

        OCR policy: True=force, False=disable, None=auto (default) — OCR is enabled
        only when image-only pages (images with no text equivalent) are detected.
        """
        print(f"\n{'='*60}")
        print(f"Processing: {filepath.name}")
        print(f"{'='*60}")
        if ocr is True:
            self.ocr_enabled = True
        elif ocr is False:
            self.ocr_enabled = False
        else:
            self.ocr_enabled = False  # auto-resolved during map/quality analysis when image-only pages exist
        self._ocr_policy = ocr
        self._ocr_pages = set()
        self._ocr_cache = {}   # task 0103: a sequential run must not carry page text between documents
        self._document_key_cache = {}
        self._tesseract_warned = False  # the warning is documented as per-document
        self._restored_drop_caps = {}
        self._layout_pdf_candidates = []
        self._outline_supplemented = []
        self._has_embedded_outline = False
        self._page_group_fallback = False
        self.progress_callback = progress_callback
        self._report_progress(0.01, "Checking source", filepath.name)

        # Step 1: Compute checksum
        checksum = self.compute_checksum(filepath)
        print(f"  SHA-256: {checksum[:16]}...")
        self._report_progress(0.03, "Extracting structure", filepath.name)

        # Step 2: Check archive
        if not force:
            archive_entry = self.find_archive_entry(checksum)
            if archive_entry:
                print(f"  ✓ Document already archived at: {archive_entry}")
                print(f"  Skipping processing. Use --force to re-process.")
                return {"status": "cached", "archive": str(archive_entry)}

        # Step 3: Determine file type (fix #2: proper error handling)
        ext = filepath.suffix.lower()
        if ext not in (".pdf", ".docx", ".txt", ".html", ".epub"):
            print(f"  ✗ Unsupported file type: {ext}")
            print(f"  Supported: .pdf, .docx, .txt, .html, .epub")
            return {"status": "error", "message": f"Unsupported file type: {ext}"}

        # Step 4: Extract TOC
        print("  Extracting table of contents...")
        if ext == ".pdf" and HAS_PYMUPDF:
            toc_entries = self.extract_pdf_outline(filepath)
            if toc_entries:
                toc_entries = self.extract_pdf_pages_from_outline(filepath, toc_entries)
                # fix #11: normalize whitespace in all titles
                for entry in toc_entries:
                    entry["title"] = normalize_title(entry["title"])
                print(f"  Found {len(toc_entries)} TOC entries")
            else:
                print("  No TOC found in PDF")
                toc_entries = []
                toc_entries = self._fallback_pdf_page_groups(filepath)
                if toc_entries:
                    self._page_group_fallback = True
                    print(f"  No reliable chapter starts; using {len(toc_entries)} low-confidence physical-page groups")
        else:
            try:
                self._text_sections[str(filepath)] = self.extract_text_sections(filepath)
                toc_entries = [{"title": section["title"], "level": section.get("level", 0),
                                "start_page": None, "end_page": None, "page_range": None,
                                **({"source_range": section["source_range"]} if section.get("source_range") else {}),
                                **({"source_locations": section["source_locations"]} if section.get("source_locations") else {})}
                               for section in self._text_sections[str(filepath)]]
                print(f"  Extracted {len(toc_entries)} logical text section(s)")
            except Exception as e:
                print(f"  ✗ Text extraction failed: {e}")
                return {"status": "error", "message": str(e)}

        # Step 5: Create map.yaml
        print("  Creating map.yaml...")
        map_data = self.create_map_yaml(toc_entries, filepath)
        self._report_progress(0.36, "Preparing chapter chunks", f"{len(toc_entries)} sections detected")

        # Step 6: Chunk document
        print("  Chunking document...")
        chunks = self.chunk_document(toc_entries, filepath)
        print(f"  Created {len(chunks)} chunks")
        self._finalize_ocr_quality(map_data)
        if self._restored_drop_caps:
            map_data.setdefault("extraction_quality", {})["restored_drop_caps"] = [
                {"physical_page": page, **detail}
                for page, detail in sorted(self._restored_drop_caps.items())
            ]
        if ext == ".pdf":
            errors = self.validate_pdf_chunks(chunks, self._get_page_count(filepath))
            if errors:
                for error in errors:
                    print(f"  ✗ Integrity check: {error}")
                return {"status": "error", "message": "PDF chunk integrity validation failed", "errors": errors}

        # Step 7: Create archive entry (using temp dir for rollback safety - fix #12)
        self._report_progress(0.82, "Writing verified archive", f"{len(chunks)} chunks")
        doc_name = filepath.stem
        archive_name = f"{normalize_title(doc_name).replace(' ', '_')}_{checksum[:16]}"
        import tempfile
        import shutil as sh

        temp_root = self.project_dir / ".tmp"
        temp_root.mkdir(parents=True, exist_ok=True)
        temp_archive = Path(tempfile.mkdtemp(dir=temp_root))
        try:
            archive_path = temp_archive / archive_name
            archive_path.mkdir(parents=True, exist_ok=True)

            # Copy original file first so the manifest can name the archived
            # copy: `sha256sum -c cksum` must work from inside the archive.
            original_name = f"original{filepath.suffix}"
            sh.copy2(filepath, archive_path / original_name)
            if self.compute_checksum(archive_path / original_name) != checksum:
                raise IOError("Copied source checksum does not match input checksum")

            # Write checksum manifest naming the archived original.
            (archive_path / "cksum").write_text(f"{checksum}  {original_name}\n", encoding="utf-8")

            # Write map.yaml
            if HAS_YAML:
                with open(archive_path / "map.yaml", "w") as f:
                    yaml.dump(map_data, f, default_flow_style=False, allow_unicode=True)
            else:
                # Fallback: write as JSON
                with open(archive_path / "map.yaml", "w") as f:
                    json.dump(map_data, f, indent=2)

            # Create chunks directory and write chunks
            chunks_dir = archive_path / "chunks_adoc"
            chunks_dir.mkdir(parents=True, exist_ok=True)

            for chunk in chunks:
                chunk_path = chunks_dir / chunk["name"]
                chunk_path.write_text(chunk["content"], encoding="utf-8")

            # Task 057: precomputed BM25 search index (term -> doc/tf/DF/IDF) so chat
            # retrieval can score from the index instead of re-reading every chunk.
            search_index = self.build_search_index(chunks)
            safe_write_text(archive_path / "search_index.json", json.dumps(search_index, indent=2))

            # --summarize must actually invoke the LLM summarizer. Generate
            # inside the temporary archive so a failed model call cannot leave
            # a published entry that appears fully processed.
            summary_failed = False
            summary_outcome = None
            if summarize:
                self._report_progress(0.84, "Generating LLM summaries", filepath.name)
                summarizer_dir = Path(__file__).resolve().parent.parent / "summarizing"
                if str(summarizer_dir) not in sys.path:
                    sys.path.insert(0, str(summarizer_dir))
                from summarize import DocumentSummarizer
                printed_lookup = {
                    item["pdf_page"]: item["printed_page"]
                    for item in (map_data.get("page_numbering", {}) or {}).get("printed_page_map", [])
                }
                summary_inputs = [{
                    "name": c["name"], "title": c["title"], "content": c["content"],
                    "start_pdf_page": c.get("start_pdf_page", c.get("start_page")),
                    "end_pdf_page": c.get("end_pdf_page", c.get("end_page")),
                    "title_pdf_page": c.get("start_pdf_page", c.get("start_page")),
                    "title_printed_page": printed_lookup.get(c.get("start_pdf_page", c.get("start_page"))),
                    "start_printed_page": printed_lookup.get(c.get("start_pdf_page", c.get("start_page"))),
                    "end_printed_page": printed_lookup.get(c.get("end_pdf_page", c.get("end_page"))),
                    "page_range": (f"{c.get('start_pdf_page', c.get('start_page', '?'))}-{c.get('end_pdf_page', c.get('end_page', '?'))}"
                                   if c.get("start_pdf_page", c.get("start_page")) else c.get("source_range", "not available")),
                    "page_range_printed": c.get("page_range_printed"),
                    "summary_scope": "generated summary of this chunk/section; not raw full text",
                    "raw_text_available": True,
                } for c in chunks]
                total_sections = max(1, len(summary_inputs))

                def _summary_progress(sub_fraction, sub_stage=""):
                    # The summariser reports 0…0.9 across its per-chunk passes.
                    # Mirror that into the pipeline's 0.84…0.98 window and expose
                    # the chunk count, so the job board's granular bar tracks the
                    # individual instruction chunks rather than the whole run.
                    done = max(0.0, min(1.0, (sub_fraction or 0.0) / 0.9))
                    done_chunks = round(done * total_sections)
                    self._report_progress(
                        0.84 + 0.14 * done,
                        "Generating LLM summaries",
                        f"Chunk {done_chunks} of {total_sections}",
                        item=done_chunks,
                        total=total_sections,
                    )

                summarizer = DocumentSummarizer(timeout_seconds=summarize_timeout)
                summary_data = summarizer.generate_document_summary(
                    summary_inputs, map_data, progress_callback=_summary_progress
                )
                # Task 00217: a run that completed zero sections must not
                # publish an empty summary pair or read as success. Publish
                # nothing, say so plainly, and let the archive commit with
                # usable chunks — the status below carries the failure.
                # A partial run (≥1 section) publishes as before: its pair
                # records complete:false, summary_available per section,
                # and every failure.
                summary_outcome = {
                    "completed": summary_data.get("completed_sections", 0),
                    "total": summary_data.get("total_sections", 0),
                    "failed": summary_data.get("failed_sections", []),
                    "complete": bool(summary_data.get("complete")),
                }
                if summary_data.get("completed_sections", 0) == 0 and summary_data.get("total_sections", 0) > 0:
                    summary_failed = True
                    print(f"  ✗ Summarization failed for all {summary_data['total_sections']} section(s); "
                          "no summaries published.")
                    for failure in summary_data.get("failed_sections", []):
                        print(f"    - {failure.get('title')}: {failure.get('error')}")
                    print("  Chunks are archived and usable; fix the endpoint and re-run to summarize.")
                else:
                    summarizer.save_summaries(summary_data, archive_path / "summaries")
                    if summary_data.get("failed_sections"):
                        print(f"  ⚠ Summaries incomplete: {len(summary_data['failed_sections'])} of "
                              f"{summary_data['total_sections']} section(s) failed "
                              f"({summary_data.get('completed_sections')} summarized). "
                              "See summaries/summary.json failed_sections.")

            # Cover immutable source, map, and chunk artifacts with hashes so
            # later verification detects accidental edits/corruption. Summary
            # files are excluded because a model retry may refresh them.
            if compress:
                self._compress_archive(archive_path)
            else:
                self._write_integrity_manifest(archive_path)

            # Commit: move from temp to real location (fix #12: atomic commit)
            # task 0105: `mkdir` returns None, so the old `exists() or mkdir(...)`
            # condition was falsy exactly when the directory was missing — the body
            # was skipped and `dest` was undefined. Create it unconditionally.
            self.archive_dir.mkdir(parents=True, exist_ok=True)
            dest = self.archive_dir / archive_name
            if dest.exists():
                # Supersede the previous version out of the live library
                # before publishing the replacement at the canonical name.
                # This keeps one live entry per document checksum and
                # avoids `_forced_*` duplicates skewing retrieval.
                previous = dest
                moved = self.supersede_archive(
                    previous, checksum, archive_name,
                    "forced reprocess" if force else "repair rebuild")
                print(f"  Previous archive superseded: {previous.name} -> {moved}")
            sh.move(str(archive_path), str(dest))
            archive_path = dest
            sh.rmtree(temp_archive, ignore_errors=True)
            self._report_progress(0.98 if summarize else 0.82,
                                 "Finalizing archive", dest.name)

            # Keep exports independent from the canonical archive and avoid
            # collisions between historical versions of the same filename.
            output_index = {
                "document": filepath.name,
                "checksum": checksum,
                "processed_at": datetime.now().isoformat(),
                "total_chunks": len(chunks),
                "search_index": search_index,
                "chunks": [
                    {
                        "name": c["name"],
                        "title": c["title"],
                        "start_page": c.get("start_page"),
                        "end_page": c.get("end_page"),
                        "source_range": c.get("source_range"),
                        "source_locations": c.get("source_locations"),
                        "level": c.get("level", 0)
                    }
                    for c in chunks
                ]
            }
            output_path = self.output_dir / f"{archive_name}_index.json"
            safe_write_text(output_path, json.dumps(output_index, indent=2))

            if summary_failed:
                print(f"\n  ⚠ Processing complete with failed summaries — "
                      f"0 of {summary_outcome['total']} section(s) summarized; no summary files published.")
            else:
                print(f"\n  ✓ Processing complete!")
            self._report_progress(1.0 if summarize else 0.82,
                                 "Complete" if summarize else "Archive ready", dest.name,
                                 item=len(chunks), total=len(chunks))
            print(f"  Archive: {archive_path}")
            print(f"  Chunks: {len(chunks)} files in {archive_path / 'chunks'}")
            print(f"  Output index: {output_path}")
            print("  Archive versions are immutable and keyed by source checksum.")

            return {
                "status": "summarize_failed" if summary_failed else "processed",
                "message": (f"summarization failed for all {summary_outcome['total']} section(s); "
                            "archive committed without summaries" if summary_failed else None),
                "summaries": summary_outcome,
                "archive": str(archive_path),
                "checksum": checksum,
                "chunks": len(chunks),
                "map": str(archive_path / "map.yaml")
            }

        except Exception as e:
            # Rollback on failure (fix #12)
            if temp_archive.exists():
                sh.rmtree(temp_archive, ignore_errors=True)
            print(f"  ✗ ERROR: {e}")
            return {"status": "error", "message": str(e)}

    def chunk_document(self, toc_entries: list, filepath: Path) -> list:
        """Chunk a document into chapter/section markdown files."""
        chunks = []

        if filepath.suffix.lower() != ".pdf":
            sections = self._text_sections.get(str(filepath)) or self.extract_text_sections(filepath)
            for i, section in enumerate(sections, 1):
                safe_title = safe_filename_component(section["title"])
                name = f"chunk_{i:03d}_{safe_title}.md"
                # Task 00206 step 3: the semantic fallback carries its ordinal,
                # stated as such — not one identical line on every chunk.
                location = f"; EPUB source pages {section['source_range']}" if section.get("source_range") else f"; logical section {i} (no PDF page numbers)"
                content = f"# {section['title']}\n\n*Source: {filepath.name}{location}*\n\n{section['content']}"
                chunks.append({**section, "name": name, "content": content})
            return chunks

        if not toc_entries:
            print("  No reliable section starts detected; refusing arbitrary page-group chunks.")
            return chunks

        # Use TOC entries for chunking
        for i, entry in enumerate(toc_entries):
            start = entry.get("start_page", 1) - 1  # Convert to 0-indexed
            end = entry.get("end_page", 1)  # Already 1-indexed, use as-is
            chunk_text = self.extract_pdf_text(filepath, start, end)

            # Sanitize filename (fix #11: use normalized title)
            safe_title = safe_filename_component(entry["title"])
            chunk_name = f"chunk_{i+1:03d}_{safe_title}.md"

            # Add header metadata (fix #11: normalized title)
            markdown_content = f"# {normalize_title(entry['title'])}\n\n"
            markdown_content += f"*Source: {filepath.name}, pages {entry.get('start_page', '?')}-{entry.get('end_page', '?')}*\n\n"
            if entry.get("generated"):
                # Task 00278: the reader's rule that an addition says it is one. Same position on both
                # sides — after the source line, before the grouped-headings line.
                markdown_content += "*Title added by the pipeline — not in the original ebook.*\n\n"
            if len(entry.get("outline_headings", [])) > 1:
                headings = "; ".join(normalize_title(t) for t in entry["outline_headings"])
                markdown_content += f"*Multiple outline headings on this page: {headings}; text grouped at page resolution.*\n\n"
            markdown_content += chunk_text

            chunks.append({
                "name": chunk_name,
                "title": normalize_title(entry["title"]),  # fix #11
                "start_page": entry.get("start_page", "?"),
                "end_page": entry.get("end_page", "?"),
                "content": markdown_content,
                "level": entry.get("level", 0)
            })
            self._report_progress(0.38 + 0.40 * ((i + 1) / max(1, len(toc_entries))),
                                 "Extracting chapter text", f"{i + 1} of {len(toc_entries)}: {entry['title']}",
                                 item=i + 1, total=len(toc_entries))

        return chunks

    def compute_content_fingerprint(self, archive_path: Path) -> Optional[str]:
        """Compute a content fingerprint (SHA-256 of normalized document text) for an archive.

        Used to detect near-duplicate archives (same book, different source files).
        Reads all chunk contents, normalizes (strip markdown headings and the
        ``*Source: ...*`` metadata line, lowercase, collapse whitespace) and hashes.
        Handles both compressed and uncompressed archives via resolve_archive.
        Returns None if the archive has no chunks.
        """
        import hashlib
        contents_dir = resolve_archive(archive_path)
        chunks_dir = contents_dir / "chunks_adoc"
        if not chunks_dir.is_dir():
            return None
        hasher = hashlib.sha256()
        for chunk in sorted(chunks_dir.glob("*.md")):
            content = chunk.read_text(encoding="utf-8", errors="ignore")
            normalized = self._normalize_chunk_text(content)
            hasher.update(normalized.encode("utf-8"))
        return hasher.hexdigest()

    @staticmethod
    def _normalize_chunk_text(text: str) -> str:
        """Normalize chunk text for content fingerprinting.

        Strips markdown heading markers and the ``*Source: ...*`` metadata line
        (which embeds the source filename), lowercases, and collapses whitespace.
        """
        lines = []
        for line in text.lower().split("\n"):
            line = line.strip()
            line = re.sub(r"^#+\s*", "", line)
            if re.match(r"^\*source:.*\*$", line):
                continue
            lines.append(line)
        return re.sub(r"\s+", " ", " ".join(lines)).strip()

    def list_archives(self):
        return list_archives(self.archive_dir)

    def verify_archive(self, doc_name: str):
        return verify_archive(self.archive_dir, doc_name)

    def verify_checksum(self, doc_name: str) -> bool:
        return verify_checksum(self.archive_dir, doc_name)

    def supersede_archive(self, entry: Path, checksum: str, replaced_by: str,
                          reason: str = "forced reprocess") -> Path:
        return supersede_archive(self.archive_dir, entry, checksum, replaced_by, reason)

    def cleanup_superseded(self, dry_run: bool = True) -> dict:
        return cleanup_superseded(self.archive_dir, dry_run=dry_run)

    def prune_superseded(self, dry_run: bool = True) -> dict:
        return prune_superseded(self.archive_dir, dry_run=dry_run)

    def migrate_cksum(self, doc_name: str, dry_run: bool = False) -> dict:
        return migrate_cksum(self.archive_dir, doc_name, dry_run=dry_run)

    def inspect_archive(self, doc_name: str) -> bool:
        return inspect_archive(self.archive_dir, doc_name)

    def quality_report(self) -> dict:
        """Check all archive entries and print an aggregate quality report."""
        total = 0
        valid_count = 0
        invalid = []
        manifest_count = 0
        empty_chunks = 0
        warning_archives = 0
        total_chunks = 0

        if self.archive_dir.exists():
            for entry in sorted(self.archive_dir.iterdir()):
                if not is_live_archive_dir(entry):
                    continue
                total += 1
                is_valid = self._archive_entry_valid(entry)
                if is_valid:
                    valid_count += 1
                else:
                    invalid.append(entry.name)
                if (entry / "integrity.json").is_file():
                    manifest_count += 1
                chunks_dir = entry / "chunks_adoc"
                if chunks_dir.is_dir():
                    for cf in chunks_dir.glob("*.md"):
                        total_chunks += 1
                        if not cf.read_text(encoding="utf-8").strip():
                            empty_chunks += 1
                map_path = entry / "map.yaml"
                if map_path.is_file():
                    try:
                        m = yaml.safe_load(map_path.read_text(encoding="utf-8")) or {}
                        if m.get("warnings"):
                            warning_archives += 1
                    except Exception:
                        pass

        print(f"\n{'='*60}")
        print("Archive Quality Report")
        print(f"{'='*60}")
        print(f"  Total archives: {total}")
        print(f"  Valid archives: {valid_count}")
        print(f"  Invalid/incomplete: {len(invalid)}")
        if invalid:
            for name in invalid:
                print(f"    - {name}")
        print(f"  With integrity.json: {manifest_count}/{total}")
        print(f"  Total chunks: {total_chunks} (empty: {empty_chunks})")
        print(f"  Archives with structure/OCR warnings: {warning_archives}")
        return {
            "total": total,
            "valid": valid_count,
            "invalid": invalid,
            "manifest_count": manifest_count,
            "total_chunks": total_chunks,
            "empty_chunks": empty_chunks,
            "warning_archives": warning_archives,
        }

    def chat_query(self, doc_name: str, question: str, top_n: int = 3):
        """Find relevant chunks and display them, sharing DocumentChat retrieval (task 068).

        Delegates to ``DocumentChat.find_relevant_chunks`` (real BM25 + precomputed
        index fallback) instead of naive substring counting, and prints chapter +
        page-range citations.
        """
        archive_path = resolve_archive(self.archive_dir / doc_name)
        chunks_dir = archive_path / "chunks_adoc"
        if not chunks_dir.exists():
            print(f"  ✗ No chunks found for: {doc_name}")
            return

        from chat.chat import DocumentChat
        chat = DocumentChat(self.archive_dir)
        hits = chat.find_relevant_chunks(doc_name, question, top_n=top_n)

        if not hits:
            print(f"  No relevant chunks found for: {question}")
            return

        print(f"\n{'='*60}")
        print(f"Query: {question}")
        print(f"{'='*60}\n")

        for i, hit in enumerate(hits[:top_n], 1):
            chapter = hit.get("chapter") or hit.get("title") or "Untitled"
            pages = hit.get("page_range")
            page_label = f"pages {pages[0]}-{pages[1]}" if pages else (hit.get("source_range") or "no page range")
            file_name = hit["file"].name if hit.get("file") else ""
            print(f"--- Chunk {i} (relevance: {hit.get('score', 0):.3f}) ---")
            print(f"File: {file_name}")
            print(f"Citation: {chapter}; {page_label}")
            print(f"\n{hit.get('content', '')[:500]}...")
            print(f"\n{'─'*40}\n")


def _run_editorial_pass(archive_path: Path) -> Path:
    """Pass 1: editorial-format chunks_adoc/*.md into data/archive/_Polished.md via local LLM."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from editorial import EditorialPolisher
    chunks_dir = archive_path / "chunks_adoc"
    chunks = []
    for f in sorted(chunks_dir.glob("*.md")):
        content = f.read_text(encoding="utf-8")
        title = next((ln[2:].strip() for ln in content.splitlines() if ln.startswith("# ")), f.stem)
        chunk = {"name": f.name, "title": title, "content": content}
        # Preserve original page range from the generated `*Source: ..., pages X-Y*` header (task 026).
        m = re.search(r"\*Source:[^*]*?pages\s+(\d+)\s*-\s*(\d+)\*", content)
        if m:
            chunk["start_page"] = chunk["start_pdf_page"] = int(m.group(1))
            chunk["end_page"] = chunk["end_pdf_page"] = int(m.group(2))
        chunks.append(chunk)
    md = EditorialPolisher().polish_document(
        chunks, doc_title=archive_path.name, checkpoint_dir=archive_path / ".polished-checkpoints",
        chapters_out=archive_path / "polished_chapters")
    out = archive_path / "_Polished.md"
    tmp = out.with_suffix(".md.tmp")
    tmp.write_text(md, encoding="utf-8")
    tmp.replace(out)
    print(f"  ✓ Pass 1 editorial: wrote {out}")
    return out


def _batch_job_count(cli_value: Optional[int]) -> int:
    """Worker count for a `--process-dir` batch (task 0100).

    Precedence: `--jobs N` > `DATA_CRUNCHER_JOBS` > the cpu-derived default
    `min(4, os.cpu_count())`. Values below 1 mean "one document at a time";
    the caller additionally caps the pool at the number of files.
    """
    value = cli_value
    if value is None:
        raw = (os.environ.get("DATA_CRUNCHER_JOBS") or "").strip()
        if raw:
            try:
                value = int(raw)
            except ValueError:
                print(f"  ! Ignoring DATA_CRUNCHER_JOBS={raw!r} (not an integer)")
    if value is None:
        value = min(4, os.cpu_count() or 1)
    return value if value >= 1 else 1


def _batch_document(payload: dict) -> dict:
    """Process one file of a `--process-dir` batch (task 0100).

    Module level on purpose: `ProcessPoolExecutor` pickles the callable and sends
    it to a worker process, and a nested function is not picklable — that was the
    `PicklingError` that made every multi-file batch fail. A fresh `DataCruncher`
    is built per call (not per process), so per-document state such as the OCR
    cache cannot leak from one file into the next within a reused worker.
    """
    try:
        worker = DataCruncher(payload["project_dir"])
        return worker.process_document(
            Path(payload["path"]),
            payload["summarize"],
            payload["force"],
            payload["ocr"],
            compress=payload["compress"],
            summarize_timeout=payload.get("summarize_timeout"),
        )
    except Exception as exc:  # one bad file must not kill the batch
        return {"status": "error", "message": str(exc)}


def _report_batch(files, results) -> int:
    """Print one line per file, in input order, and return the exit code."""
    failed = 0
    for idx, filepath in enumerate(files):
        result = results[idx] if idx < len(results) else None
        if not isinstance(result, dict):
            result = {"status": "error", "message": "no result returned"}
        line = f"  {filepath.name}: {result.get('status', 'error')}"
        if result.get("message"):
            line += f" — {result['message']}"
        print(line)
        if result.get("status") in ("error", "summarize_failed"):
            failed += 1
    return failed


def main():
    parser = argparse.ArgumentParser(
        description="CRUNCHER: Document processing pipeline",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=textwrap.dedent("""\
            Examples:
              %(prog)s data/input/document.pdf                    # Process a PDF (summaries on by default)
              %(prog)s data/input/document.pdf --no-summarize     # Skip LLM summaries
              %(prog)s data/input/document.pdf --force            # Force re-process
              %(prog)s --list-archives                        # List all archives
              %(prog)s --verify-archive document_name        # Verify archive integrity
              %(prog)s --verify-checksum document_name       # sha256sum -c cksum, incl. compressed entries
              %(prog)s --migrate-cksum all --dry-run          # Preview legacy manifest fixes
              %(prog)s --chat document_name "your question"  # Chat with document
              %(prog)s --process-dir data/input/                  # Process all files in directory
              %(prog)s --process-dir data/input/ --jobs 2         # Same, two workers at a time
              %(prog)s --process-dir data/input/ --dry-run        # Preview, write nothing
        """)
    )

    parser.add_argument("input_file", nargs="?", help="Input document file path")
    parser.add_argument("--summarize", action=argparse.BooleanOptionalAction, default=True,
                        help="Generate LLM summaries (default: on; use --no-summarize to disable)")
    parser.add_argument("--summarize-timeout", type=int, default=None, metavar="SECONDS",
                        help="Per-request LLM timeout for summarization (default: DATA_CRUNCHER_LLM_TIMEOUT_SECONDS or 300; timed-out requests are not retried)")
    parser.add_argument("--force", action="store_true", help="Force re-processing")
    parser.add_argument("--ocr", action="store_true", default=None,
                        help="Force OCR low-text PDF pages with local Tesseract (default: auto — OCR only when image-only pages are detected)")
    parser.add_argument("--compress", action="store_true", default=False,
                        help="Store archive artifacts in a compressed LZMA payload (default: uncompressed layout)")
    parser.add_argument("--no-ocr", action="store_false", dest="ocr", default=None, help="Disable OCR even when image-only pages are detected")
    parser.add_argument("--polished", action="store_true",
                        help="Pass 1: editorial-format chunks into _Polished.md via local LLM (opt-in; requires endpoint)")
    parser.add_argument("--list-archives", action="store_true", help="List all archived documents")
    parser.add_argument("--verify-archive", metavar="DOC_NAME", help="Verify archive integrity")
    parser.add_argument("--verify-checksum", metavar="DOC_NAME",
                        help="Check the cksum digest against the archived original (resolves compressed entries; unlike 'cd <entry> && sha256sum -c cksum', which only works uncompressed)")
    parser.add_argument("--migrate-cksum", metavar="NAME",
                        help="Rewrite legacy cksum manifests to name the archived original (NAME or 'all'). Combine with --dry-run to preview.")
    parser.add_argument("--inspect-archive", metavar="DOC_NAME", help="Inspect archive map, quality, and sections")
    parser.add_argument("--compress-archive", metavar="NAME",
                        help="Migrate archive <NAME> to the compressed format (NAME or 'all'). Combine with --dry-run to preview.")
    parser.add_argument("--dry-run", action="store_true", default=False,
                        help="Preview the archive migration without modifying files")
    parser.add_argument("--cleanup-superseded", action="store_true",
                        help="Report duplicate live archives and move non-canonical copies under data/archive/_superseded (combine with --dry-run to preview)")
    parser.add_argument("--prune-superseded", action="store_true",
                        help="Remove data/archive/_superseded/<checksum> buckets whose checksum still has a live entry, reporting sizes first; buckets with no live counterpart are reported and kept (combine with --dry-run to preview)")
    parser.add_argument("--build-index", metavar="DOC",
                        help="Build/rebuild precomputed BM25 search_index.json for archive <DOC> or 'all'. Combine with --dry-run.")
    parser.add_argument("--quality-report", action="store_true", help="Print aggregate archive quality report")
    parser.add_argument("--chat", nargs=2, metavar=("DOC_NAME", "QUESTION"), help="Chat with archived document")
    parser.add_argument("--process-dir", metavar="DIR",
                        help="Process all documents in directory (parallel unless --jobs 1)")
    parser.add_argument("--jobs", metavar="N", type=int, default=None,
                        help="Workers for a --process-dir batch (default: min(4, CPU count); "
                             "DATA_CRUNCHER_JOBS is read when the flag is omitted; 1 = sequential)")
    parser.add_argument("--project-dir", metavar="DIR", help="Project directory (default: script's parent)")

    args = parser.parse_args()

    # Initialize
    project_dir = args.project_dir or str(Path(__file__).parent.parent.parent)
    dc = DataCruncher(project_dir)

    # Handle actions
    if args.list_archives:
        dc.list_archives()
        return

    if args.verify_archive:
        success = dc.verify_archive(args.verify_archive)
        sys.exit(0 if success else 1)

    if args.verify_checksum:
        success = dc.verify_checksum(args.verify_checksum)
        sys.exit(0 if success else 1)

    if args.inspect_archive:
        success = dc.inspect_archive(args.inspect_archive)
        sys.exit(0 if success else 1)

    if args.build_index:
        name = args.build_index
        if name == "all":
            archives = [p for p in sorted(dc.archive_dir.iterdir()) if is_live_archive_dir(p)]
        else:
            archives = [dc.archive_dir / name]
        counts = {}
        for archive in archives:
            result = dc.build_archive_search_index(archive, dry_run=args.dry_run)
            counts[result["status"]] = counts.get(result["status"], 0) + 1
            print(f"  [{archive.name}] {result['status']}: {result.get('message', '')}"
                  + (f" ({result['num_docs']} chunks)" if result.get("num_docs") else ""))
        print("  Summary: " + ", ".join(f"{v} {k}" for k, v in sorted(counts.items())))
        sys.exit(0 if not counts.get("error") else 1)

    if args.cleanup_superseded:
        # `--dry-run` means preview; it used to pass the negation, so the
        # "preview" flag actually performed the move.
        result = dc.cleanup_superseded(dry_run=args.dry_run)
        print(f"Checksum groups: {result['groups']} "
              f"(duplicate: {result['duplicate_groups']})")
        for line in result["planned"]:
            print(f"  [{'preview' if result['dry_run'] else 'moved'}] {line}")
        for error in result["errors"]:
            print(f"  [error] {error}")
        print(f"  Summary: {len(result['planned'])} planned, {len(result['moved'])} moved, "
              f"{len(result['errors'])} error(s)")
        sys.exit(0 if not result["errors"] else 1)

    if args.prune_superseded:
        # Same --dry-run convention as --cleanup-superseded above: preview
        # unless the caller says otherwise (task 00114).
        result = dc.prune_superseded(dry_run=args.dry_run)
        for row in result["checksums"]:
            state = ("kept (no live counterpart)" if not row["has_live"]
                     else "preview" if result["dry_run"]
                     else "pruned" if row["pruned"] else "error")
            print(f"  [{state}] {row['checksum'][:12]}… "
                  f"{len(row['entries'])} entr(ies), {row['bytes']} bytes"
                  + (f": {', '.join(row['entries'])}" if row["entries"] else ""))
        for error in result["errors"]:
            print(f"  [error] {error}")
        print(f"  Summary: {len(result['checksums'])} checksum bucket(s), "
              f"{result['total_bytes']} bytes total; "
              f"{len(result['pruned'])} bucket(s) {'would be ' if result['dry_run'] else ''}pruned "
              f"({result['pruned_bytes']} bytes), {len(result['kept_no_live'])} kept (no live counterpart), "
              f"{len(result['errors'])} error(s)")
        sys.exit(0 if not result["errors"] else 1)

    if args.migrate_cksum:
        name = args.migrate_cksum
        names = ([p.name for p in sorted(dc.archive_dir.iterdir()) if is_live_archive_dir(p)]
                 if name == "all" else [name])
        if not names:
            print("  No archives found to migrate")
            sys.exit(0)
        counts = {}
        for entry_name in names:
            result = dc.migrate_cksum(entry_name, dry_run=args.dry_run)
            status = result["status"]
            counts[status] = counts.get(status, 0) + 1
            print(f"  [{entry_name}] {status}: {result.get('message', '')}")
        print("  Summary: " + ", ".join(f"{value} {key}" for key, value in sorted(counts.items())))
        sys.exit(0 if not counts.get("error") else 1)

    if args.compress_archive:
        name = args.compress_archive
        if name == "all":
            archives = [p for p in dc.archive_dir.iterdir() if is_live_archive_dir(p)]
            if not archives:
                print("  No archives found to migrate")
                sys.exit(0)
            print(f"Migrating {len(archives)} archive(s) to compressed format" + (" (dry-run)" if args.dry_run else ""))
            migrated = failed = skipped = 0
            for archive in sorted(archives):
                result = dc.migrate_archive_to_compressed(archive, dry_run=args.dry_run)
                status = result["status"]
                if status == "ok":
                    migrated += 1
                elif status == "error":
                    failed += 1
                else:
                    skipped += 1
                print(f"  [{archive.name}] {status}: {result.get('message', '')}")
            print(f"\n  Summary: {migrated} migrated, {failed} failed, {skipped} skipped")
            sys.exit(0 if failed == 0 else 1)
        else:
            archive = dc.archive_dir / name
            result = dc.migrate_archive_to_compressed(archive, dry_run=args.dry_run)
            print(f"[{name}] {result['status']}: {result.get('message', '')}")
            sys.exit(0 if result["status"] != "error" else 1)

    if args.quality_report:
        report = dc.quality_report()
        sys.exit(0 if not report["invalid"] and report["empty_chunks"] == 0 else 1)

    if args.chat:
        dc.chat_query(args.chat[0], args.chat[1])
        return

    if args.process_dir:
        dir_path = Path(args.process_dir)
        if not dir_path.exists():
            print(f"  ✗ Directory not found: {args.process_dir}")
            sys.exit(1)

        supported = {".pdf", ".docx", ".txt", ".html", ".epub"}
        # Sorted by name: directory iteration order is arbitrary, so a batch
        # would otherwise report results in a different order on every run.
        files = sorted(
            (f for f in dir_path.iterdir() if f.suffix.lower() in supported),
            key=lambda path: path.name.lower(),
        )

        if not files:
            print(f"  No supported files found in: {args.process_dir}")
            print(f"  Supported: .pdf, .docx, .txt, .html, .epub")
            sys.exit(1)

        jobs = _batch_job_count(args.jobs)
        print(f"\nFound {len(files)} document(s) to process")

        if args.dry_run:
            # Preview: report what each file would do, write nothing.
            print("  Dry run — nothing written")
            for filepath in files:
                checksum = dc.compute_checksum(filepath)
                cached = None if args.force else dc.find_archive_entry(checksum)
                state = "cached — already archived" if cached else "would process"
                print(f"  {filepath.name}: {state} [{checksum[:16]}…]")
            return

        # fix #10 / task 0100: parallel processing across a real batch
        if jobs > 1 and len(files) > 1:
            from concurrent.futures import ProcessPoolExecutor, as_completed

            shared = {
                "project_dir": str(dc.project_dir),
                "summarize": args.summarize,
                "force": args.force,
                "ocr": args.ocr,
                "compress": args.compress,
                "summarize_timeout": args.summarize_timeout,
            }
            results = [None] * len(files)
            completed = 0
            progress = make_progress_bar(len(files), "Processing directory")
            progress.start()
            try:
                with ProcessPoolExecutor(max_workers=min(jobs, len(files))) as executor:
                    future_to_idx = {
                        executor.submit(_batch_document, {**shared, "path": str(path)}): idx
                        for idx, path in enumerate(files)
                    }
                    for future in as_completed(future_to_idx):
                        idx = future_to_idx[future]
                        try:
                            results[idx] = future.result()
                        except Exception as exc:
                            results[idx] = {"status": "error", "message": str(exc)}
                        completed += 1
                        progress.update(1)
            finally:
                progress.stop()

            failed = _report_batch(files, results)
            print(f"\n  {len(files) - failed}/{len(files)} document(s) ok "
                  f"({min(jobs, len(files))} workers)")
            sys.exit(1 if failed else 0)
        else:
            # Sequential: a single file, or --jobs 1
            results = [None] * len(files)
            for idx, filepath in enumerate(files):
                try:
                    results[idx] = dc.process_document(
                        filepath, args.summarize, args.force, args.ocr, compress=args.compress,
                        summarize_timeout=args.summarize_timeout,
                    )
                except Exception as exc:  # same isolation as the parallel worker
                    results[idx] = {"status": "error", "message": str(exc)}
            failed = _report_batch(files, results)
            sys.exit(1 if failed else 0)

    if args.input_file:
        filepath = Path(args.input_file)
        if not filepath.exists():
            print(f"  ✗ File not found: {args.input_file}")
            sys.exit(1)

        polished_mode = getattr(args, "polished", False)
        # In polished mode, defer summarization until AFTER Pass 1 editorial formatting (Pass 2 reads polished chapters).
        result = dc.process_document(filepath, args.summarize and not polished_mode, args.force, args.ocr, compress=args.compress, summarize_timeout=args.summarize_timeout)
        print(f"\nStatus: {result['status']}")
        if result.get("archive"):
            print(f"Archive location: {result['archive']}")
        if polished_mode and result.get("archive"):
            try:
                archive_path = Path(result["archive"])
                _run_editorial_pass(archive_path)                       # Pass 1 -> _Polished.md + polished_chapters/
                if args.summarize:                                       # Pass 2 -> _Summary.md + summary.json (from polished)
                    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "summarizing"))
                    from summarize_polished import summarize_polished
                    summarize_polished(archive_path)
                    print("  ✓ Pass 2 summaries: wrote _Summary.md + summary.json (from polished chapters)")
            except Exception as exc:
                print(f"  ✗ Polished pipeline failed: {exc}")
                sys.exit(1)
        sys.exit(0 if result["status"] in ("processed", "cached") else 1)
    else:
        parser.print_help()
        sys.exit(1)


if __name__ == "__main__":
    main()
