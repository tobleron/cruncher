#!/usr/bin/env python3
"""
docx_to_markdown.py — Convert DOCX documents to Markdown.

Uses python-docx to extract structured content from Word documents.

Usage:
    python docx_to_markdown.py <input.docx> [--output <output.md>]
"""

import argparse
import sys
import textwrap
from pathlib import Path

# Add venv to path via the shared helper (task 00113 — was a private copy
# that raised FileNotFoundError when the venv lib/ was absent).
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from utils import add_venv_to_path  # noqa: E402

add_venv_to_path()

try:
    import docx
    HAS_DOCX = True
except ImportError:
    # No sys.exit at import (task 00113): library importers must survive a
    # missing optional dep; main() refuses to run instead.
    HAS_DOCX = False
    print("ERROR: python-docx not found. Activate the portable venv first.")


class DOCXToMarkdown:
    """Convert DOCX documents to Markdown."""

    def __init__(self):
        self.stats = {}

    def convert(self, docx_path: Path, output_path: Path = None) -> str:
        """Convert a DOCX file to Markdown."""
        print(f"\n{'='*60}")
        print(f"DOCX to Markdown Converter")
        print(f"{'='*60}")
        print(f"  Input: {docx_path.name}")

        doc = docx.Document(str(docx_path))

        md_lines = []
        heading_count = 0

        for para in doc.paragraphs:
            style = para.style.name

            if style.startswith('Heading'):
                level = int(style.replace('Heading ', ''))
                heading_count += 1
                md_lines.append(f"{'#' * level} {para.text}")
                md_lines.append("")
            elif para.text.strip():
                md_lines.append(para.text)
                md_lines.append("")

            # Handle tables
            if para.text.strip() and any(run.bold for run in para.runs):
                # Bold text gets ** wrapping
                pass

        # Also extract tables
        for table in doc.tables:
            md_lines.append("")
            md_lines.append("| " + " | ".join(cell.text for cell in table.rows[0].cells) + " |")
            md_lines.append("|" + "|".join("---" for _ in table.rows[0].cells) + "|")
            for row in table.rows[1:]:
                md_lines.append("| " + " | ".join(cell.text for cell in row.cells) + " |")

        md_text = "\n".join(md_lines).strip()

        # Save if output specified
        if output_path:
            output_path.parent.mkdir(parents=True, exist_ok=True)
            output_path.write_text(md_text, encoding="utf-8")
            print(f"  ✓ Saved to: {output_path}")

        self.stats = {
            "input": str(docx_path),
            "paragraphs": len(doc.paragraphs),
            "tables": len(doc.tables),
            "headings": heading_count,
            "lines": md_text.count("\n") + 1,
            "words": len(md_text.split())
        }

        return md_text

    def get_stats(self) -> dict:
        return self.stats


def main():
    parser = argparse.ArgumentParser(
        description="DOCX to Markdown converter",
        formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("docx_file", help="DOCX file to convert")
    parser.add_argument("--output", "-o", help="Output Markdown file")

    args = parser.parse_args()

    if not HAS_DOCX:
        print("ERROR: python-docx not found. Activate the portable venv first.", file=sys.stderr)
        sys.exit(1)

    docx_path = Path(args.docx_file)
    if not docx_path.exists():
        print(f"  ✗ File not found: {args.docx_file}")
        sys.exit(1)

    converter = DOCXToMarkdown()
    output = Path(args.output) if args.output else docx_path.with_suffix(".md")

    md_text = converter.convert(docx_path, output)
    stats = converter.get_stats()

    print(f"\nConversion Stats:")
    print(f"  Paragraphs: {stats['paragraphs']}")
    print(f"  Tables: {stats['tables']}")
    print(f"  Headings: {stats['headings']}")
    print(f"  Output lines: {stats['lines']}")
    print(f"  Output words: {stats['words']}")


if __name__ == "__main__":
    main()
