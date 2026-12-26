#!/usr/bin/env python3
"""
split_pdf.py — Split a PDF into separate files based on map.yaml page ranges.

Reads map.yaml from an archive entry and creates individual PDF files
for each chapter/section in a pdf_chunks folder.

Usage:
    python split_pdf.py <archive_dir>
    python split_pdf.py --map <map.yaml> <pdf_file>
"""
import argparse
import os
import sys
import yaml
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from utils import add_venv_to_path, safe_filename_component  # noqa: E402

# Add portable_tools venv to path via the shared helper (task 00113 — was
# a private copy that raised FileNotFoundError when the venv lib/ absent).
add_venv_to_path()

try:
    import fitz
    HAS_FITZ = True
except ImportError:
    HAS_FITZ = False
    print("ERROR: pymupdf not found. Activate the portable venv first.")
    sys.exit(1)


def split_pdf_by_map(map_path: Path, pdf_path: Path) -> dict:
    """
    Split a PDF into separate files based on map.yaml page ranges.
    
    Returns dict with split results.
    """
    # Load map.yaml
    with open(map_path, "r") as f:
        map_data = yaml.safe_load(f)
    
    entries = map_data.get("entries", [])
    if not entries:
        print("  No entries in map.yaml")
        return {"status": "error", "message": "No entries in map.yaml"}
    
    # Open source PDF
    src = fitz.open(str(pdf_path))
    total_pages = src.page_count
    
    # Create output directory
    output_dir = pdf_path.parent / "pdf_chunks"
    output_dir.mkdir(parents=True, exist_ok=True)
    
    results = []
    
    for idx, entry in enumerate(entries):
        start_page = entry.get("start_page")
        end_page = entry.get("end_page")
        
        if start_page is None or end_page is None:
            print(f"  Skipping entry without page range: {entry.get('title', '?')}")
            continue
        
        # Convert to 0-indexed
        start_0 = start_page - 1
        end_0 = end_page  # exclusive
        
        # Validate page range
        if start_0 < 0 or end_0 > total_pages or start_0 >= end_0:
            print(f"  Invalid page range for '{entry['title']}': {start_page}-{end_page}")
            continue
        
        # Create new PDF with the page range
        new_doc = fitz.open()
        for page_num in range(start_0, min(end_0, total_pages)):
            new_doc.insert_pdf(src, from_page=page_num, to_page=page_num)
        
        # Sanitize filename
        title = entry.get("title", f"chunk_{idx+1}")
        safe_title = safe_filename_component(title)
        filename = f"chunk_{idx+1:03d}_{safe_title}.pdf"
        
        out_path = output_dir / filename
        new_doc.save(str(out_path))
        new_doc.close()
        
        file_size = out_path.stat().st_size
        results.append({
            "title": entry.get("title", "?"),
            "page_range": entry.get("page_range", "?"),
            "filename": filename,
            "size": file_size,
            "pages": end_0 - start_0
        })
    
    src.close()
    
    return {
        "status": "success",
        "output_dir": str(output_dir),
        "total_entries": len(entries),
        "split_count": len(results),
        "results": results
    }


def _report_split(result) -> None:
    """Print the split summary (task 00113: was duplicated in both main branches)."""
    print(f"\n  Split complete:")
    print(f"  Output: {result['output_dir']}")
    print(f"  Files: {result['split_count']}")
    for r in result["results"]:
        print(f"    {r['filename']}  (pp.{r['page_range']})  {r['size']:,} bytes")


def main():
    parser = argparse.ArgumentParser(
        description="Split PDF into chapter/section files",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  %(prog)s data/archive/document_name/          # Split using archive's map.yaml
  %(prog)s --map map.yaml document.pdf     # Split using specified map
        """
    )
    parser.add_argument("archive_or_dir", nargs="?", help="Archive directory or document directory")
    parser.add_argument("--map", "-m", help="Path to map.yaml file")
    parser.add_argument("--pdf", "-p", help="Path to the PDF file (required with --map)")
    
    args = parser.parse_args()
    
    if args.map:
        map_path = Path(args.map)
        
        # Find PDF file: from --pdf flag, or search in nearby dirs
        pdf_file = None
        if args.pdf:
            pdf_file = Path(args.pdf)
        else:
            # Search near map.yaml
            pdf_dir = map_path.parent
            for ext in [".pdf", ".docx"]:
                candidate = pdf_dir / f"original{ext}"
                if candidate.exists():
                    pdf_file = candidate
                    break
            # Also search parent directory
            if not pdf_file:
                parent = map_path.parent.parent
                for ext in [".pdf", ".docx"]:
                    for child in parent.iterdir():
                        if child.suffix.lower() == ext and child.is_file():
                            pdf_file = child
                            break
                    if pdf_file:
                        break
        
        if not pdf_file:
            print(f"  ✗ No PDF file found. Use --pdf to specify.")
            sys.exit(1)
        
        print(f"  Map: {map_path}")
        print(f"  PDF: {pdf_file.name}")
        
        result = split_pdf_by_map(map_path, pdf_file)
        
        _report_split(result)
    
    elif args.archive_or_dir:
        base = Path(args.archive_or_dir)
        
        # Look for map.yaml
        map_path = base / "map.yaml"
        if not map_path.exists():
            print(f"  ✗ No map.yaml found in {base}")
            sys.exit(1)
        
        # Find original file
        pdf_file = None
        for ext in [".pdf", ".docx"]:
            candidate = base / f"original{ext}"
            if candidate.exists():
                pdf_file = candidate
                break
        
        if not pdf_file:
            print(f"  ✗ No original file found")
            sys.exit(1)
        
        result = split_pdf_by_map(map_path, pdf_file)
        
        _report_split(result)
    
    else:
        parser.print_help()
        sys.exit(1)


if __name__ == "__main__":
    main()
