#!/usr/bin/env python3
"""
pdf_to_markdown.py — Convert PDF documents to clean Markdown.

Uses pymupdf4llm for high-quality PDF-to-markdown conversion.
Handles text-based PDFs, tables, and basic layout.

Usage:
    python pdf_to_markdown.py <input.pdf> [--output <output.md>]
    python pdf_to_markdown.py --batch <directory>/
    python pdf_to_markdown.py --check <input.pdf>
"""

import argparse
import os
import sys
import textwrap
from pathlib import Path

# Add venv to path via the shared helper (task 00113 — this was a private
# copy that raised FileNotFoundError when the venv lib/ was absent).
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from utils import add_venv_to_path  # noqa: E402

add_venv_to_path()

try:
    import fitz
    HAS_FITZ = True
except ImportError:
    HAS_FITZ = False

try:
    import pymupdf4llm
    HAS_4LLM = True
except ImportError:
    HAS_4LLM = False
    print("Note: pymupdf4llm not available. Using basic text extraction.")


class PDFToMarkdown:
    """Convert PDF documents to Markdown format."""

    def __init__(self):
        self.conversion_stats = {}

    def convert(self, pdf_path: Path, output_path: Path = None) -> str:
        """
        Convert a PDF to Markdown.

        Tries pymupdf4llm first (high quality), falls back to fitz text extraction.
        """
        print(f"\n{'='*60}")
        print(f"PDF to Markdown Converter")
        print(f"{'='*60}")
        print(f"  Input: {pdf_path.name}")

        # Get page count
        doc = fitz.open(str(pdf_path))
        total_pages = doc.page_count
        doc.close()
        print(f"  Pages: {total_pages}")

        # Try pymupdf4llm first
        if HAS_4LLM:
            try:
                md_text = self._convert_with_4llm(pdf_path)
                print(f"  Method: pymupdf4llm (high quality)")
            except Exception as e:
                print(f"  pymupdf4llm failed: {e}")
                md_text = self._convert_basic(pdf_path)
                print(f"  Method: basic extraction (fallback)")
        else:
            md_text = self._convert_basic(pdf_path)
            print(f"  Method: basic extraction (pymupdf4llm not installed)")

        # Save output
        if output_path:
            output_path.parent.mkdir(parents=True, exist_ok=True)
            output_path.write_text(md_text, encoding="utf-8")
            print(f"  ✓ Saved to: {output_path}")

        # Return stats
        lines = md_text.count("\n") + 1
        words = len(md_text.split())
        self.conversion_stats = {
            "input": str(pdf_path),
            "pages": total_pages,
            "lines": lines,
            "words": words,
            "method": "pymupdf4llm" if HAS_4LLM else "basic"
        }

        return md_text

    def _convert_with_4llm(self, pdf_path: Path) -> str:
        """Convert using pymupdf4llm (high quality)."""
        doc = fitz.open(str(pdf_path))
        md_text = pymupdf4llm.doc_to_markdown(doc)
        doc.close()
        return md_text

    def _convert_basic(self, pdf_path: Path) -> str:
        """Convert using basic fitz text extraction."""
        doc = fitz.open(str(pdf_path))
        md_text = ""

        for page_num in range(doc.page_count):
            page = doc[page_num]
            text = page.get_text("text")

            # Basic markdown formatting
            # Split into lines and format
            lines = text.strip().split("\n")
            md_lines = []

            for line in lines:
                stripped = line.strip()
                if not stripped:
                    md_lines.append("")
                    continue

                # Detect headings (short, uppercase lines)
                if len(stripped) < 60 and stripped == stripped.upper() and len(stripped) > 2:
                    md_lines.append(f"## {stripped}")
                elif stripped.startswith(("1.", "2.", "3.", "4.", "5.", "6.", "7.", "8.", "9.")):
                    md_lines.append(f"## {stripped}")
                else:
                    md_lines.append(stripped)

            md_text += "\n".join(md_lines) + "\n\n--- PAGE BREAK ---\n\n"

        doc.close()
        return md_text

    def get_stats(self) -> dict:
        """Return conversion statistics."""
        return self.conversion_stats

    def check_compatibility(self, pdf_path: Path) -> dict:
        """Check if a PDF is compatible with text extraction."""
        doc = fitz.open(str(pdf_path))
        total_pages = doc.page_count
        text_pages = 0
        scanned_pages = 0

        for page_num in range(min(total_pages, 10)):  # Check first 10 pages
            page = doc[page_num]
            text = page.get_text("text").strip()
            if text:
                text_pages += 1
            else:
                scanned_pages += 1

        doc.close()

        compatibility = {
            "file": str(pdf_path),
            "total_pages": total_pages,
            "text_pages_sample": text_pages,
            "scanned_pages_sample": scanned_pages,
            "is_text_based": text_pages > scanned_pages,
            "recommendation": "text_extraction" if text_pages > scanned_pages else "OCR_recommended"
        }

        return compatibility


def main():
    parser = argparse.ArgumentParser(
        description="PDF to Markdown converter",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=textwrap.dedent("""\
            Examples:
              %(prog)s document.pdf
              %(prog)s document.pdf --output document.md
              %(prog)s --check document.pdf
              %(prog)s --batch input_dir/
        """)
    )
    parser.add_argument("pdf_file", nargs="?", help="PDF file to convert")
    parser.add_argument("--output", "-o", help="Output Markdown file path")
    parser.add_argument("--batch", "-b", help="Directory of PDFs to convert")
    parser.add_argument("--check", "-c", help="Check PDF compatibility")

    args = parser.parse_args()

    converter = PDFToMarkdown()

    if args.check:
        compat = converter.check_compatibility(Path(args.check))
        print(f"\nCompatibility check for: {args.check}")
        print(f"  Total pages: {compat['total_pages']}")
        print(f"  Text pages (sample): {compat['text_pages_sample']}")
        print(f"  Scanned pages (sample): {compat['scanned_pages_sample']}")
        print(f"  Is text-based: {compat['is_text_based']}")
        print(f"  Recommendation: {compat['recommendation']}")
        return

    if args.batch:
        batch_dir = Path(args.batch)
        if not batch_dir.exists():
            print(f"  ✗ Directory not found: {batch_dir}")
            return

        pdf_files = list(batch_dir.glob("*.pdf"))
        print(f"\nFound {len(pdf_files)} PDF(s) in {batch_dir}")

        for pdf_file in pdf_files:
            output_file = batch_dir / f"{pdf_file.stem}.md"
            converter.convert(pdf_file, output_file)
        return

    if args.pdf_file:
        pdf_path = Path(args.pdf_file)
        if not pdf_path.exists():
            print(f"  ✗ File not found: {args.pdf_file}")
            return

        output = None
        if args.output:
            output = Path(args.output)
        elif pdf_path.suffix.lower() == ".pdf":
            output = pdf_path.with_suffix(".md")

        md_text = converter.convert(pdf_path, output)

        if output:
            stats = converter.get_stats()
            print(f"\n{'='*60}")
            print(f"Conversion Stats")
            print(f"{'='*60}")
            print(f"  Pages: {stats['pages']}")
            print(f"  Lines: {stats['lines']}")
            print(f"  Words: {stats['words']}")
            print(f"  Method: {stats['method']}")
        return

    parser.print_help()


if __name__ == "__main__":
    main()
