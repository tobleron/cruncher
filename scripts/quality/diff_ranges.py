#!/usr/bin/env python3
"""00276 — a chapter's range starts where the chapter starts.

Audits the page ranges `crunch --chunk` produced, from the `map.yaml` it writes:
coverage (every page in exactly one entry), overlap (a page in two), and spill
(`actual_page_count` against the range an entry claims) — then names the disagreements
the map already records, in `outline_destination_checks`, `structure_detection` and
`warnings`. One directory per book, passed as an argument. Run with `-I`.

    python3 -I diff_ranges.py <output-dir>...
"""

from __future__ import annotations

import json
import sys
from pathlib import Path


def blocks(text: str) -> dict[str, list[str]]:
    """Split the map into its top-level blocks. Each holds the key's own line first,
    then every line under it. A column-0 line is a key only when it is `name:` — the
    `entries:` list sits at column 0 too, and a warnings item is a plain string."""
    out: dict[str, list[str]] = {}
    key: str | None = None
    current: list[str] = []
    for raw in text.splitlines():
        is_key = bool(raw) and not raw[0].isspace() and not raw.startswith("- ") and ":" in raw
        if is_key:
            if key is not None:
                out[key] = current
            key, current = raw.partition(":")[0].strip(), [raw]
            continue
        if key is not None:
            current.append(raw)
    if key is not None:
        out[key] = current
    return out


def scalar(blocks_: dict[str, list[str]], key: str) -> str:
    lines = blocks_.get(key, [])
    return lines[0].partition(":")[2].strip() if lines else ""


def parse_entries(lines: list[str]) -> list[dict]:
    """Read the flat list-of-maps under `entries:`. An entry marker is `- ` at column 0;
    an entry may also carry a nested list (`outline_headings:`), whose items are indented
    and belong to the entry above them, not to a new one."""
    entries: list[dict] = []
    current: dict | None = None
    for raw in lines:
        if raw.startswith("- "):
            current = {}
            entries.append(current)
            raw = raw[2:]
        stripped = raw.strip()
        if current is None or stripped.startswith("- ") or ":" not in stripped:
            continue
        key, _, value = stripped.partition(":")
        value = value.strip()
        current[key.strip()] = None if value == "null" else value
    return entries


def audit(total: int, entries: list[dict]) -> dict:
    """Coverage, overlap and spill over one book's entries."""
    rows = sorted((int(e["start_page"]), int(e["end_page"])) for e in entries)
    gaps: list[str] = []
    overlaps: list[str] = []
    cursor = 1
    for start, end in rows:
        if start > cursor:
            gaps.append(f"{cursor}-{start - 1}")
        elif start < cursor:
            overlaps.append(f"{start}-{min(end, cursor - 1)}")
        cursor = max(cursor, end + 1)
    if cursor - 1 < total:
        gaps.append(f"{cursor}-{total}")

    spills = [
        f"{int(e['start_page'])}-{int(e['end_page'])} claims {int(e['actual_page_count'])}"
        for e in entries
        if int(e["actual_page_count"]) != int(e["end_page"]) - int(e["start_page"]) + 1
    ]
    spans = [end - start + 1 for start, end in rows]
    return {"gaps": gaps, "overlaps": overlaps, "spills": spills,
            "largest": max(spans) if spans else 0}


def collisions(lines: list[str]) -> int:
    """How many entries carry **more than one** outline heading on their first page. The
    headings sit in a nested `outline_headings:` list, which `parse_entries` skips, so the
    raw lines are read instead — one heading is the normal case, two is the collision."""
    seen, multi, run = False, 0, 0
    for raw in lines:
        stripped = raw.strip()
        if stripped.startswith("outline_headings:"):
            seen, run = True, 0
            continue
        if not seen:
            continue
        if stripped.startswith("- "):
            run += 1
            continue
        if stripped and not stripped.startswith(" "):
            if run > 1:
                multi += 1
            seen, run = False, 0
    if run > 1:
        multi += 1
    return multi


def count_under(lines: list[str], parent: str, item: str) -> int:
    """How many `- <item>:` entries sit under `parent:` inside one block."""
    seen, total = False, 0
    for raw in lines:
        stripped = raw.strip()
        if stripped.startswith(parent):
            seen = True
            continue
        if seen and stripped.startswith(f"- {item}"):
            total += 1
    return total


def count_items(lines: list[str]) -> int:
    return sum(1 for raw in lines if raw.strip().startswith("- "))


def span(values: list[str], limit: int = 4) -> str:
    if not values:
        return "none"
    head = ", ".join(values[:limit])
    return f"{head} (+{len(values) - limit})" if len(values) > limit else head


def report(directory: Path) -> None:
    path = directory / "map.yaml"
    if not path.exists():
        print(f"| `{directory.name}` | — | map.yaml not written | | | | | | |")
        return

    blocks_ = blocks(path.read_text())
    entries = parse_entries(blocks_.get("entries", []))
    total = int(scalar(blocks_, "total_pages") or 0)
    result = audit(total, entries)

    rejected = count_under(blocks_.get("outline_destination_checks", []), "rejected_candidates:", "action")
    supplemental = count_under(blocks_.get("structure_detection", []), "supplemental_candidates:", "confidence")
    warnings = count_items(blocks_.get("warnings", []))
    grouped = collisions(blocks_.get("entries", []))
    recorded = "yes" if blocks_.get("structure_detection") else "**no**"

    print(
        f"| `{directory.name}` | {total} | {len(entries)} | "
        f"{span(result['gaps'])} | {span(result['overlaps'])} | {span(result['spills'])} | "
        f"{result['largest']} | {grouped} | {rejected} | {supplemental} | {warnings} | {recorded} |"
    )


def is_sibling(raw: str) -> bool:
    """A key at the same indent as `parent:` — the line that ends its list."""
    stripped = raw.strip()
    return raw.startswith("  ") and not raw.startswith("  - ") and stripped.endswith(":")


def items_under(lines: list[str], parent: str) -> list[dict]:
    """The flat list-of-maps under `parent:` inside one block, stopping at the next key."""
    seen, out, current = False, [], None
    for raw in lines:
        stripped = raw.strip()
        if stripped.startswith(parent):
            seen = True
            continue
        if not seen:
            continue
        if is_sibling(raw):
            break
        if stripped.startswith("- "):
            current = {}
            out.append(current)
            stripped = stripped[2:]
        if current is None or ":" not in stripped:
            continue
        key, _, value = stripped.partition(":")
        current[key.strip()] = value.strip()
    return out


def list_under(lines: list[str], key: str) -> list[str]:
    """The scalar list under `key:` — the page numbers `extraction_quality` carries."""
    seen, out = False, []
    for raw in lines:
        stripped = raw.strip()
        if stripped.startswith(key):
            seen = True
            continue
        if not seen:
            continue
        if is_sibling(raw):
            break
        if stripped.startswith("- "):
            out.append(stripped[2:])
    return out


def scalar_in(lines: list[str], key: str) -> str:
    """A scalar value inside one block, not at the top level."""
    for raw in lines:
        stripped = raw.strip()
        if stripped.startswith(key) and ":" in stripped:
            return stripped.partition(":")[2].strip()
    return ""


def detail(directory: Path) -> None:
    """Every disagreement the map names, for one book."""
    path = directory / "map.yaml"
    if not path.exists():
        print(f"## {directory.name} — map.yaml not written")
        return
    blocks_ = blocks(path.read_text())
    entries = parse_entries(blocks_.get("entries", []))
    structure = blocks_.get("structure_detection", [])

    print(f"## {directory.name}")
    print(f"   pages {scalar(blocks_, 'total_pages')} / pdf {scalar(blocks_, 'total_pdf_pages')}")
    printed = sum(1 for e in entries if e.get("start_printed_page"))
    print(f"   entries {len(entries)}, carrying a printed page {printed}")
    print(f"   structure: {scalar_in(structure, 'method') or '—'}")
    print(f"   confidence: {scalar_in(structure, 'confidence') or '—'}")

    quality = blocks_.get("extraction_quality", [])
    for key in ("checked_pages", "garbled_pages", "image_only_pages", "low_text_pages",
                "remaining_image_only_pages"):
        lines = [line for line in quality if line.strip().startswith(key)]
        if not lines:
            continue
        value = lines[0].partition(":")[2].strip()
        if value and value != "[]":
            print(f"   {key}: {value}")
        elif value == "[]":
            print(f"   {key}: none")
        else:
            print(f"   {key}: {len(list_under(quality, key))}")

    for raw in blocks_.get("warnings", []):
        stripped = raw.strip()
        if stripped.startswith("- "):
            print(f"   warning: {stripped[2:]}")

    for item in items_under(blocks_.get("outline_destination_checks", []), "rejected_candidates:"):
        print(f"   rejected boundary  p.{item.get('physical_page')}  {item.get('title')}")
        print(f"       reason: {item.get('reason')}")
        print(f"       action: {item.get('action')}")

    for item in items_under(blocks_.get("structure_detection", []), "supplemental_candidates:"):
        print(f"   supplemental start p.{item.get('physical_page')}  {item.get('title')}")
        print(f"       {item.get('confidence')}")


def outline_diff(directory: Path) -> None:
    """The outline's own pages against the chunks' ranges — the diff `00276` step 1 asks for."""
    analysis_path = directory / "analysis.json"
    map_path = directory / "map.yaml"
    if not analysis_path.exists() or not map_path.exists():
        print(f"## {directory.name} — not chunked")
        return

    analysis = json.loads(analysis_path.read_text())
    outline = analysis.get("outline") or []
    entries = parse_entries(blocks(map_path.read_text()).get("entries", []))

    # The outline row is `[level, title, zero-based page]`, so the page the map names is +1.
    starts = {int(entry["start_page"]) for entry in entries}
    named = sorted({int(row[2]) + 1 for row in outline if len(row) == 3})
    orphans = [page for page in named if page not in starts]

    print(f"## {directory.name}")
    print(f"   pages {analysis.get('total_pages')}")
    print(f"   outline entries {len(outline)}, on {len(named)} distinct pages")
    print(f"   chunk ranges start on {len(starts)} pages")
    print(f"   outline pages with no chunk starting there: {len(orphans)}"
          + (f" — {', '.join(map(str, orphans[:12]))}" + (" …" if len(orphans) > 12 else "") if orphans else ""))
    for row in outline[:4]:
        print(f"   outline: p.{row[2] + 1} level {row[0]}  {row[1]}")


def main(argv: list[str]) -> int:
    if argv and argv[0] == "--detail":
        for path in argv[1:]:
            detail(Path(path))
        return 0
    if argv and argv[0] == "--outline":
        for path in argv[1:]:
            outline_diff(Path(path))
        return 0
    if not argv:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    print("| Book | Pages | Entries | Gaps | Overlaps | Spill | Largest range | Pages with several headings | Rejected boundaries | Supplemental starts | Warnings | Leg recorded |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for path in argv:
        report(Path(path))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))