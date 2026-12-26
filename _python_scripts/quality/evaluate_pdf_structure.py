#!/usr/bin/env python3
"""Read-only PDF structure diagnostic; reports candidate boundaries, never splits."""
import argparse
import json
import re
import sys
from pathlib import Path
import yaml

ROOT = Path(__file__).resolve().parents[2]
VENV = ROOT / "portable_tools" / "venv_data_cruncher"
for lib in (VENV / "lib").glob("python*/site-packages"):
    sys.path.insert(0, str(lib))
try:
    import pymupdf
except ImportError:
    import fitz as pymupdf


PATTERNS = [
    ("chapter", re.compile(r"^chapter\s+(?:\d{1,3}(?![\d.])(?=$|(?:\.(?!\d)|[:\s-]))|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty)(?:\b|(?=\s|[:.-]))[\s:.-]*(.*)$", re.I)),
    ("protocol", re.compile(r"^protocol\s+no\.?\s*\d{1,3}\b", re.I)),
    ("appendix", re.compile(r"^appendix\s+[ivx\d]+\b[\s:.-]*(.*)$", re.I)),
    ("picture_section", re.compile(r"^(picture section|plates)\s*$", re.I)),
    ("warning", re.compile(r"^warning\s*$", re.I)),
    ("revelations", re.compile(r"^revelations\s*$", re.I)),
    ("bibliography", re.compile(r"^(bibliography|references|works cited)\s*$", re.I)),
    ("index", re.compile(r"^index\s*$", re.I)),
]


def candidates(pdf_path: Path):
    doc = pymupdf.open(pdf_path)
    found = []
    outline_candidates = []
    for row in doc.get_toc():
        if len(row) < 3:
            continue
        level, title, page_number = row[0], str(row[1]), int(row[2] or 0)
        if not 1 <= page_number <= len(doc):
            continue
        page = doc[page_number - 1]
        outline_candidates.append({
            "physical_page": page_number,
            "printed_page_label": page.get_label() or None,
            "level": level,
            "heading": title,
            "confidence": "embedded PDF outline; verify against page text",
        })
    singleton_kinds = {"picture_section", "bibliography", "index"}
    seen_singletons = set()
    for index, page in enumerate(doc):
        text = page.get_text("text")
        lines = [" ".join(line.split()) for line in text.splitlines() if line.strip()]
        # Contents pages list headings but do not mark actual section starts.
        contents_page = any(re.match(r"^(contents|table of contents)\b", line, re.I) for line in lines[:5])
        # PDF text extraction may put a heading and its title on separate lines.
        for line_no, line in enumerate(lines):
            for kind, pattern in PATTERNS:
                if contents_page:
                    break
                match = pattern.match(line)
                if not match:
                    continue
                if kind in singleton_kinds and kind in seen_singletons:
                    continue
                title = line
                if kind in {"chapter", "appendix"} and not match.group(1).strip() and line_no + 1 < len(lines):
                    title = f"{line} {lines[line_no + 1]}"
                found.append({"physical_page": index + 1, "printed_page_label": page.get_label() or None,
                              "kind": kind, "heading": title, "line": line_no + 1,
                              "confidence": "candidate; manual/source review required"})
                if kind in singleton_kinds:
                    seen_singletons.add(kind)
    return {"source": pdf_path.name, "physical_pages": len(doc),
            "embedded_outline_entries": len(doc.get_toc()),
            "outline_candidates": outline_candidates,
            "candidates": found}


def compare_map(report, pdf_path: Path, map_path: Path):
    """Check map coverage and compare its starts to independently scanned heading candidates.

    A map produced by this pipeline is not independent ground truth. The report
    makes that limitation explicit so agreement is not mistaken for accuracy.
    """
    mapped = yaml.safe_load(map_path.read_text(encoding="utf-8")) or {}
    entries = mapped.get("entries", [])
    starts = []
    coverage = []
    issues = []
    doc = pymupdf.open(pdf_path)
    for entry in entries:
        title = " ".join(str(entry.get("title", "")).split())
        start, end = entry.get("start_page"), entry.get("end_page")
        if not isinstance(start, int) or not isinstance(end, int):
            issues.append({"type": "invalid_page_range", "title": title,
                           "start_page": start, "end_page": end})
            continue
        if start < 1 or end < start or end > len(doc):
            issues.append({"type": "out_of_bounds_page_range", "title": title,
                           "start_page": start, "end_page": end})
            continue
        coverage.append((start, end, title))
        if title.casefold() != "front matter":
            page = doc[start - 1]
            page_text = page.get_text("text")
            page_terms = set(re.findall(r"[a-z0-9]+", page_text.casefold()))
            title_terms = [term for term in re.findall(r"[a-z0-9]+", title.casefold())
                           if term not in {"chapter", "appendix", "section", "part", "the", "and", "for", "of", "to", "a", "an"}
                           and not term.isdigit()]
            matched_terms = [term for term in title_terms if term in page_terms]
            starts.append({"title": title, "physical_page": start,
                           "printed_page_label": page.get_label() or None,
                           "page_has_text": bool(page_text.strip()),
                           "title_text_evidence": {
                               "matched_terms": matched_terms,
                               "unmatched_terms": [term for term in title_terms if term not in page_terms],
                               "term_coverage": round(len(matched_terms) / len(title_terms), 4) if title_terms else None,
                           }})
    doc.close()

    coverage.sort()
    previous_end = 0
    for start, end, title in coverage:
        if start > previous_end + 1:
            issues.append({"type": "page_coverage_gap", "from_page": previous_end + 1,
                           "to_page": start - 1})
        elif start <= previous_end:
            issues.append({"type": "page_range_overlap", "title": title,
                           "start_page": start, "previous_end_page": previous_end})
        previous_end = max(previous_end, end)
    if previous_end < report["physical_pages"]:
        issues.append({"type": "page_coverage_gap", "from_page": previous_end + 1,
                       "to_page": report["physical_pages"]})

    outline_pages = {item["physical_page"] for item in report["outline_candidates"]}
    text_pages = {item["physical_page"] for item in report["candidates"]}
    candidate_pages = outline_pages | text_pages
    if outline_pages and text_pages:
        candidate_source = "embedded PDF outline and text heading pages"
    elif outline_pages:
        candidate_source = "embedded PDF outline pages"
    else:
        candidate_source = "text heading candidates"
    mapped_pages = {item["physical_page"] for item in starts}
    matched_pages = candidate_pages & mapped_pages
    report["map_review"] = {
        "reference_map": str(map_path),
        "evaluation_basis": (
            "Map-to-text agreement is a consistency check, not independent accuracy evidence "
            "when the map was generated by this pipeline. Review source pages or compare with "
            "an independently transcribed table of contents to establish boundary accuracy."
        ),
        "mapped_sections": starts,
        "boundary_comparison": {
            "candidate_pages": sorted(candidate_pages),
            "outline_candidate_pages": sorted(outline_pages),
            "text_candidate_pages": sorted(text_pages),
            "candidate_source": candidate_source,
            "mapped_non_front_matter_start_pages": sorted(mapped_pages),
            "matched_start_pages": sorted(matched_pages),
            "candidate_count": len(candidate_pages),
            "mapped_start_count": len(mapped_pages),
            "matched_count": len(matched_pages),
            "candidate_page_precision_against_map": round(len(matched_pages) / len(candidate_pages), 4) if candidate_pages else None,
            "mapped_start_recall_against_candidates": round(len(matched_pages) / len(mapped_pages), 4) if mapped_pages else None,
        },
        "issues": issues,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdf", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--map", type=Path, help="Optional archive map.yaml to check expected sections")
    args = parser.parse_args()
    report = candidates(args.pdf)
    if args.map:
        compare_map(report, args.pdf, args.map)
    output = args.output or args.pdf.with_suffix(".structure.json")
    output.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Physical pages: {report['physical_pages']}")
    print(f"Embedded outline entries: {report['embedded_outline_entries']}")
    print(f"Text heading candidates: {len(report['candidates'])}")
    print(f"Embedded outline candidates: {len(report['outline_candidates'])}")
    for item in report["outline_candidates"]:
        print(f"p.{item['physical_page']:>4} [outline L{item['level']}] {item['heading']}")
    for item in report["candidates"]:
        print(f"p.{item['physical_page']:>4} [{item['kind']}] {item['heading']}")
    if "map_review" in report:
        comparison = report["map_review"]["boundary_comparison"]
        print(f"Map boundary page agreement: {comparison['matched_count']}/{comparison['mapped_start_count']} mapped starts")
        for issue in report["map_review"]["issues"]:
            print(f"MAP ISSUE: {issue}")
    print(f"Report: {output}")


if __name__ == "__main__":
    main()
