#!/usr/bin/env python3
"""
toc_chunker.py — TOC-aware document chunking.

Analyzes PDF structure to create semantically meaningful chunks
based on the document's own table of contents and heading hierarchy.

Supports:
  - pymupdf v2 embedded outline (get_outlines/dest)
  - pymupdf v2 text-based TOC (page text scan)
  - PDF2/PyPDF2 outline extraction
  - Heading detection fallback (uppercase, numbered, etc.)

Usage:
    python toc_chunker.py <pdf_file> [--output <dir>] [--verbose]
"""

import argparse
import json
import os
import re
import sys
import textwrap
from datetime import datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from utils import add_venv_to_path, get_venv_dir, safe_filename_component

# Add venv to path via the shared helper (task 00113 — was a private copy
# that raised FileNotFoundError when the venv lib/ was absent).
add_venv_to_path()

try:
    import fitz  # pymupdf
    HAS_FITZ = True
except ImportError:
    # No sys.exit at import (task 00113): tests/tools importing this module
    # must survive a missing dep; main() refuses to run instead.
    HAS_FITZ = False
    print("ERROR: pymupdf not found. Activate the portable venv first:")
    print(f"  source {get_venv_dir()}/bin/activate")


class TOCChunker:
    """Advanced TOC-aware document chunker."""

    def __init__(self, verbose: bool = False):
        self.verbose = verbose
        self._debug_logs = []

    def log(self, msg):
        if self.verbose:
            print(f"  [DEBUG] {msg}")
        self._debug_logs.append(msg)

    def analyze_toc(self, pdf_path: Path) -> dict:
        """
        Deep analysis of PDF TOC structure.

        Returns a dict with:
        - outline: parsed TOC entries with page numbers
        - heading_map: headings detected per page
        - page_text: text content per page (for heading detection)
        """
        doc = fitz.open(str(pdf_path))
        total_pages = doc.page_count

        result = {
            "document": pdf_path.name,
            "total_pages": total_pages,
            "outline": [],
            "page_headings": {},
            "page_texts": {}
        }

        # Step 1: Try text-based TOC (page text scan)
        # This is the most reliable method for PDFs where the TOC is
        # rendered as text on a dedicated page (common in print PDFs).
        outline = self._get_outline_from_text(doc)

        if not outline:
            # Step 1b: Try pymupdf v2 outline API as fallback
            outline = self._get_outline_v2(doc)
            if outline:
                self.log(f"Found {len(outline)} outline entries via v2 API")

        # Step 2b: Calibrate page numbers (fix mismatch between TOC page #s and actual PDF pages)
        if outline:
            outline = self.calibrate_page_numbers(outline, doc)
            # Fill in page ranges (start/end) for all entries
            outline = self._fill_page_ranges(outline, total_pages)

        result["outline"] = outline
        self.log(f"Total outline entries: {len(outline)}")

        # Step 3: Detect headings on each page (fallback for documents without TOC)
        if not outline:
            self.log("No outline found, detecting headings per page...")
            for page_num in range(min(total_pages, 20)):  # Analyze first 20 pages
                page = doc[page_num]
                text = page.get_text("text")
                headings = self._detect_headings_in_text(text)
                if headings:
                    result["page_headings"][page_num + 1] = headings

        # Step 4: Extract page texts for later chunking
        for page_num in range(total_pages):
            page = doc[page_num]
            result["page_texts"][page_num + 1] = page.get_text("text")

        doc.close()
        return result

    def _get_outline_v2(self, doc) -> list:
        """
        Extract outline using pymupdf v2 API.
        
        Returns list of entries with title and page number.
        """
        entries = []

        try:
            # Try get_outlines method
            outlines = doc.get_outlines()
            if outlines:
                entries = self._parse_outlines_list(outlines, 0)
                if entries:
                    return entries
        except Exception as e:
            self.log(f"get_outlines failed: {e}")

        # Try doc.outline linked list
        try:
            ol = doc.outline
            if ol:
                entries = self._parse_outline_list(ol)
                if entries:
                    return entries
        except Exception as e:
            self.log(f"doc.outline failed: {e}")

        return []

    def _parse_outlines_list(self, outlines, level):
        """Parse pymupdf v2 get_outlines() return value."""
        result = []
        if not outlines:
            return result

        for item in outlines:
            if not isinstance(item, (list, tuple)):
                continue

            lvl = item[0] if len(item) > 0 else level
            title = str(item[1]) if len(item) > 1 and item[1] else ""
            dest = item[2] if len(item) > 2 else None

            entry = {
                "title": title.strip(),
                "level": lvl,
                "dest": dest,
                "page": None,
                "page_range": None
            }

            # Recursively parse nested entries
            if len(item) > 6 and isinstance(item[6], list):
                entry["children"] = self._parse_outlines_list(item[6], lvl + 1)

            result.append(entry)

        return result

    def _parse_outline_list(self, ol):
        """
        Parse pymupdf v2 doc.outline linked list.
        
        The outline is a linked structure where:
        - ol.next points to the next sibling
        - ol.down points to the first child
        - ol.page gives the page number (0-indexed)
        - ol.title gives the title (may be None)
        
        Note: In pymupdf v2, direct attribute access (ol.next, ol.down)
        can segfault. We use hasattr() checks and try/except to avoid this.
        """
        entries = []

        def safe_getattr(node, attr, default=None):
            """Safely get an attribute from an Outline node."""
            try:
                return getattr(node, attr, default)
            except:
                return default

        def walk(node, level):
            if node is None:
                return

            # Use safe_getattr to avoid segfaults
            title = safe_getattr(node, 'title', None)
            if title is None:
                title = safe_getattr(node, 'dest', None)
            if title is None:
                title = ""
            title = str(title).strip()

            # Try to get page number
            page = None
            try:
                page_obj = safe_getattr(node, 'page', None)
                if page_obj is not None and hasattr(page_obj, 'number'):
                    page = page_obj.number
            except:
                pass

            if title:
                entry = {
                    "title": title,
                    "level": level,
                    "dest": page,
                    "page": page,
                    "page_range": None
                }
                entries.append(entry)

            # Walk children first
            try:
                down = safe_getattr(node, 'down', None)
                if down is not None:
                    walk(down, level + 1)
            except:
                pass

            # Walk siblings
            try:
                nxt = safe_getattr(node, 'next', None)
                if nxt is not None:
                    walk(nxt, level)
            except:
                pass

        try:
            walk(ol, 0)
        except Exception as e:
            self.log(f"walk failed: {e}")

        return entries

    def _get_outline_from_text(self, doc) -> list:
        """
        Extract TOC from page text when outline is empty.
        
        Scans the first 10 pages for a page containing "Contents" or
        chapter entries, then parses the alternating title/page-number
        pattern.
        """
        total_pages = doc.page_count

        # Scan first 10 pages for TOC
        toc_page = None
        for i in range(min(10, total_pages)):
            page = doc[i]
            text = page.get_text("text")
            if "Contents" in text or "Chapter" in text:
                toc_page = i
                break

        if toc_page is None:
            self.log("No TOC page found in first 10 pages")
            return []

        self.log(f"TOC found on page {toc_page + 1}")
        page = doc[toc_page]
        text = page.get_text("text")
        lines = [l.strip() for l in text.strip().split("\n") if l.strip()]

        entries = []
        i = 0
        while i < len(lines):
            title = lines[i]

            # Skip known non-TOC headers
            if title in ("Contents", "CONTENTS", "Table of Contents"):
                i += 1
                continue

            # Try to find the page number on the next line
            if i + 1 < len(lines):
                page_str = lines[i + 1]
                try:
                    page_num = int(page_str)
                    # Validate: page number should be reasonable
                    if 0 < page_num <= total_pages:
                        # Clean up the title (remove excessive dots)
                        clean_title = re.sub(r'\.{2,}', '', title).strip()
                        if clean_title:
                            entries.append({
                                "title": clean_title,
                                "level": 0,
                                "dest": page_num - 1,  # 0-indexed
                                "page": page_num,  # 1-indexed
                                "page_range": None
                            })
                        i += 2
                        continue
                except ValueError:
                    pass

            i += 1

        self.log(f"Parsed {len(entries)} entries from TOC text")
        return entries

    def calibrate_page_numbers(self, entries: list, doc) -> list:
        """
        Calibrate TOC page numbers by finding the actual page where
        each chapter title first appears in the PDF text.
        
        The TOC often says "Chapter 1 starts on page 1" but the actual
        PDF page 1 might be a cover page. This method scans the PDF
        text around the claimed page number to find the real start page.
        
        Returns entries with calibrated start_page values.
        """
        total_pages = doc.page_count

        for entry in entries:
            claimed = entry.get("page")
            if claimed is None:
                continue

            title = entry.get("title", "")
            # Normalize title for matching
            title_clean = re.sub(r'\s+', ' ', title).strip().lower()

            # Scan from the claimed page ±5 pages to find the title
            best_page = claimed
            best_score = 0

            search_range = range(max(1, claimed - 5), min(total_pages + 1, claimed + 10))

            for test_page in search_range:
                page = doc[test_page - 1]  # 0-indexed
                text = page.get_text("text")
                text_lower = text.lower()

                # Score based on how well the title appears on this page
                # Look for the title (or key words from it) on this page
                words = [w for w in title_clean.split() if len(w) > 3]
                matches = sum(1 for w in words if w in text_lower)
                score = matches / max(len(words), 1)

                # Bonus: if the full title appears on this page
                if title_clean.replace("chapter ", "") in text_lower:
                    score += 1

                if score > best_score:
                    best_score = score
                    best_page = test_page

            # Only update if we found a better match (score > 0.3)
            if best_score > 0.3 and best_page != claimed:
                entry["page"] = best_page
                entry["dest"] = best_page - 1  # 0-indexed
                self.log(f"  Calibrated: '{title[:30]}...' claimed={claimed} -> actual={best_page}")
            elif best_score <= 0.3:
                self.log(f"  Warning: No match found for '{title[:30]}...' near page {claimed}")

        return entries

    def _fill_page_ranges(self, outline, total_pages):
        """Fill in page ranges for outline entries."""
        # Extract all entries with page numbers (flat list)
        entries_with_pages = []

        def flatten(entries):
            for entry in entries:
                if entry.get("page") is not None:
                    entries_with_pages.append(entry)
                if "children" in entry:
                    flatten(entry["children"])

        flatten(outline)

        # Assign page ranges
        for i, entry in enumerate(entries_with_pages):
            start = entry["page"]
            if i + 1 < len(entries_with_pages):
                end = entries_with_pages[i + 1]["page"] - 1
            else:
                end = total_pages

            entry["start_page"] = start
            entry["end_page"] = end
            entry["page_range"] = f"{start}-{end}"

        return outline

    def _detect_headings_in_text(self, text: str) -> list:
        """
        Detect potential headings in page text using heuristics.

        Looks for:
        - Short lines that are UPPERCASE
        - Lines starting with numbers (1., 1.1, etc.)
        - Lines ending with colons
        - Lines with bold formatting (in PDF text, often detected by font size)
        """
        headings = []
        lines = text.split("\n")

        for i, line in enumerate(lines):
            stripped = line.strip()
            if not stripped:
                continue

            is_heading = False
            reason = ""

            # Heuristic 1: Short uppercase line (likely a heading)
            if len(stripped) < 60 and stripped == stripped.upper() and len(stripped) > 1:
                # Exclude common non-heading uppercase (like page numbers, warnings)
                if not re.match(r"^(PAGE|NOTE|WARNING|FIGURE|TABLE|FIG|TAB)\b", stripped):
                    is_heading = True
                    reason = "UPPERCASE_SHORT"

            # Heuristic 2: Numbered section (1., 1.1, 1.1.1, etc.)
            elif re.match(r"^\d+(\.\d+)*\s+", stripped):
                is_heading = True
                reason = "NUMBERED_SECTION"

            # Heuristic 3: Short line ending with colon
            elif len(stripped) < 50 and stripped.endswith(":"):
                is_heading = True
                reason = "ENDS_WITH_COLON"

            # Heuristic 4: Roman numeral section
            elif re.match(r"^(I+|V+|X+)\.\s+", stripped):
                is_heading = True
                reason = "ROMAN_NUMERAL"

            if is_heading:
                headings.append({
                    "text": stripped,
                    "line_number": i + 1,
                    "reason": reason
                })

        return headings

    def build_map_yaml(self, analysis: dict) -> dict:
        """Build map.yaml structure from analysis results."""
        map_data = {
            "document": analysis["document"],
            "processed_at": datetime.now().isoformat(),
            "total_pages": analysis["total_pages"],
            "source_file": analysis["document"],
            "method": "toc_analysis" if analysis["outline"] else "heading_detection",
            "entries": []
        }

        if analysis["outline"]:
            for entry in self._flatten_outline_for_map(analysis["outline"]):
                map_data["entries"].append({
                    "title": entry["title"],
                    "level": entry.get("level", 0),
                    "start_page": entry.get("start_page"),
                    "end_page": entry.get("end_page"),
                    "page_range": entry.get("page_range")
                })
        else:
            # Use heading detection results
            for page_num, headings in analysis["page_headings"].items():
                for heading in headings:
                    map_data["entries"].append({
                        "title": heading["text"],
                        "level": 1,
                        "start_page": page_num,
                        "end_page": page_num,
                        "page_range": f"{page_num}-{page_num}",
                        "detection_reason": heading["reason"]
                    })

        return map_data

    def _flatten_outline_for_map(self, outline, parent_level=0):
        """Flatten nested outline for map.yaml."""
        result = []
        for entry in outline:
            flat = entry.copy()
            flat["level"] = entry.get("level", parent_level)
            result.append(flat)
            if "children" in entry:
                result.extend(self._flatten_outline_for_map(
                    entry["children"], entry.get("level", parent_level) + 1
                ))
        return result

    def extract_chunks_from_map(self, pdf_path: Path, map_data: dict) -> list:
        """Extract chunk content based on map.yaml entries."""
        doc = fitz.open(str(pdf_path))
        chunks = []

        for entry in map_data.get("entries", []):
            start_page = entry.get("start_page")
            end_page = entry.get("end_page")

            if start_page is None or end_page is None:
                continue

            # Extract text from page range
            text = ""
            for page_num in range(start_page - 1, min(end_page, doc.page_count)):
                page = doc[page_num]
                text += page.get_text("text")
                if page_num < end_page - 1:
                    text += "\n--- PAGE BREAK ---\n"

            # Build markdown content
            md = f"# {entry['title']}\n\n"
            md += f"*Source: {map_data['document']}, pages {entry['start_page']}-{entry['end_page']}*\n\n"
            md += text

            # Sanitize filename
            safe_title = safe_filename_component(entry['title']).replace(' ', '_')

            chunk_name = f"chunk_{entry['start_page']:03d}_{safe_title}.md"

            chunks.append({
                "name": chunk_name,
                "title": entry["title"],
                "start_page": entry["start_page"],
                "end_page": entry["end_page"],
                "page_range": entry["page_range"],
                "level": entry.get("level", 0),
                "content": md
            })

        doc.close()
        return chunks

    def process(self, pdf_path: Path, output_dir: Path = None) -> dict:
        """
        Full processing pipeline.

        Returns dict with analysis results, map data, and chunks.
        """
        print(f"\n{'='*60}")
        print(f"TOC-Aware Chunker")
        print(f"{'='*60}")
        print(f"  Document: {pdf_path.name}")

        # Step 1: Analyze structure
        print("  Step 1: Analyzing document structure...")
        analysis = self.analyze_toc(pdf_path)
        print(f"  Total pages: {analysis['total_pages']}")
        print(f"  Outline entries: {len(analysis['outline'])}")

        # Step 2: Build map
        print("  Step 2: Building map.yaml...")
        map_data = self.build_map_yaml(analysis)
        print(f"  Map entries: {len(map_data['entries'])}")

        # Step 3: Extract chunks
        print("  Step 3: Extracting chunks...")
        chunks = self.extract_chunks_from_map(pdf_path, map_data)
        print(f"  Chunks created: {len(chunks)}")

        # Step 4: Save outputs
        if output_dir:
            output_dir.mkdir(parents=True, exist_ok=True)

            # Save map.yaml
            try:
                import yaml
                map_path = output_dir / "map.yaml"
                with open(map_path, "w") as f:
                    yaml.dump(map_data, f, default_flow_style=False, allow_unicode=True)
                print(f"  Saved: {map_path}")
            except ImportError:
                print("  WARNING: pyyaml not installed, skipping map.yaml save")

            # Save chunks
            chunks_dir = output_dir / "chunks_adoc"
            chunks_dir.mkdir(parents=True, exist_ok=True)
            for chunk in chunks:
                chunk_path = chunks_dir / chunk["name"]
                chunk_path.write_text(chunk["content"], encoding="utf-8")
            print(f"  Saved {len(chunks)} chunks to {chunks_dir}")

            # Save analysis as JSON for reference
            analysis_path = output_dir / "analysis.json"
            # Convert page_headings keys to strings for JSON
            analysis_json = analysis.copy()
            analysis_json["page_headings"] = {
                str(k): v for k, v in analysis["page_headings"].items()
            }
            with open(analysis_path, "w") as f:
                json.dump(analysis_json, f, indent=2, default=str)
            print(f"  Saved analysis to {analysis_path}")

        return {
            "analysis": analysis,
            "map": map_data,
            "chunks": chunks
        }


def main():
    parser = argparse.ArgumentParser(
        description="TOC-aware document chunker",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=textwrap.dedent("""\
            Examples:
              %(prog)s document.pdf
              %(prog)s document.pdf --output chunks_adoc/
              %(prog)s document.pdf --verbose
        """)
    )
    parser.add_argument("pdf_file", help="PDF file to process")
    parser.add_argument("--output", "-o", help="Output directory for chunks and map")
    parser.add_argument("--verbose", "-v", action="store_true", help="Verbose output")

    args = parser.parse_args()

    if not HAS_FITZ:
        print("ERROR: pymupdf not found. Activate the portable venv first:")
        print(f"  source {get_venv_dir()}/bin/activate")
        sys.exit(1)

    pdf_path = Path(args.pdf_file)
    if not pdf_path.exists():
        print(f"ERROR: File not found: {pdf_path}")
        sys.exit(1)

    if pdf_path.suffix.lower() != ".pdf":
        print(f"WARNING: File may not be a PDF: {pdf_path.name}")

    output_dir = Path(args.output) if args.output else None

    chunker = TOCChunker(verbose=args.verbose)
    result = chunker.process(pdf_path, output_dir)

    # Print summary
    print(f"\n{'='*60}")
    print(f"Summary")
    print(f"{'='*60}")
    print(f"  Pages: {result['analysis']['total_pages']}")
    print(f"  Outline entries: {len(result['analysis']['outline'])}")
    print(f"  Map entries: {len(result['map']['entries'])}")
    print(f"  Chunks: {len(result['chunks'])}")

    if result["chunks"]:
        print(f"\n  Chunk list:")
        for chunk in result["chunks"]:
            print(f"    {chunk['name']} (pp. {chunk['start_page']}-{chunk['end_page']})")


if __name__ == "__main__":
    main()
