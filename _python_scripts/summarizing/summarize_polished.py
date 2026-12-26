#!/usr/bin/env python3
"""
summarize_polished.py — Pass 2: summarize each chapter FROM polished chapters.

Reads `data/archive/<doc>/polished_chapters/*.md` (Pass 1 output; `_Polished.md` aggregate
is also present) and produces per-chapter summaries separately, then an overall
synthesis. Writes `_Summary.md` + `summaries/summary.json` + `summaries/summary.md`
in the checksum-versioned archive. Summaries are derived ONLY from polished text;
page provenance is preserved; nothing is invented. Fails explicitly if LLM down.
"""

from __future__ import annotations

import json
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from summarize import DocumentSummarizer  # noqa: E402

PDF_RANGE_RE = re.compile(r"PDF physical pp\.\s*(\d+)(?:-(\d+))?", re.I)
PRINTED_RANGE_RE = re.compile(r"printed pp\.\s*(\d+)(?:-(\d+))?", re.I)
TITLE_PAGE_RE = re.compile(r"title_page=(\d+|unknown)", re.I)
CHUNK_RE = re.compile(r"chunk=([^\s;]+)", re.I)

UNKNOWN = {"not inferred/unknown", "unknown", "not available", "not inferred", ""}


def _title(md: str, fallback: str) -> str:
    for line in md.splitlines():
        if line.startswith("# "):
            return line[2:].strip()
    return fallback


def _range(rx: re.Pattern, md: str):
    m = rx.search(md)
    if not m:
        return None, None
    start = int(m.group(1))
    end = int(m.group(2)) if m.group(2) else start
    return start, end


def _printed_or_none(rx: re.Pattern, md: str):
    m = rx.search(md)
    if not m:
        return None, None
    return int(m.group(1)), int(m.group(2)) if m.group(2) else int(m.group(1))


def _page_range_str(start, end, unknown="not available") -> str:
    if start is None:
        return unknown
    return f"{start}-{end}" if end is not None else str(start)


def polished_chapters_to_summary_inputs(archive_path: Path) -> list[dict]:
    """Build DocumentSummarizer inputs from POLISHED chapters (not raw chunks)."""
    chapters_dir = archive_path / "polished_chapters"
    files = sorted(chapters_dir.glob("*.md")) if chapters_dir.is_dir() else []
    inputs: list[dict] = []
    for f in files:
        md = f.read_text(encoding="utf-8")
        title = _title(md, f.stem)
        start_pdf, end_pdf = _range(PDF_RANGE_RE, md)
        start_pr, end_pr = _printed_or_none(PRINTED_RANGE_RE, md)
        m_tp = TITLE_PAGE_RE.search(md)
        title_pdf = int(m_tp.group(1)) if (m_tp and m_tp.group(1).isdigit()) else start_pdf
        m_ch = CHUNK_RE.search(md)
        chunk_file = m_ch.group(1) if m_ch else f.name
        # Strip our provenance/title header from the text sent for summarization? Keep provenance line; summarize body.
        body = "\n".join(ln for ln in md.splitlines() if not ln.startswith("<!-- SOURCE PAGE RANGE")).strip()
        inputs.append({
            "name": chunk_file,
            "title": title,
            "content": body,                      # POLISHED, not raw
            "start_pdf_page": start_pdf,
            "end_pdf_page": end_pdf,
            "title_pdf_page": title_pdf,
            "title_printed_page": start_pr,
            "start_printed_page": start_pr,
            "end_printed_page": end_pr,
            "page_range": _page_range_str(start_pdf, end_pdf),
            "page_range_printed": _page_range_str(start_pr, end_pr, "not inferred"),
            "source_range": None,
            "summary_scope": "generated summary of polished chapter; not raw full text",
            "raw_text_available": True,
            "polished": True,
            "chunk_file": chunk_file,
        })
    return inputs


def _load_map(archive_path: Path) -> dict:
    try:
        import yaml
        mp = archive_path / "map.yaml"
        if mp.is_file():
            return yaml.safe_load(mp.read_text(encoding="utf-8")) or {}
    except Exception:
        pass
    return {}


def _inputs_fingerprint(summary_inputs: list[dict], model: str, prompt_version: str) -> str:
    import hashlib
    h = hashlib.sha256()
    for item in sorted(summary_inputs, key=lambda x: str(x.get("name", ""))):
        h.update(str(item.get("name", "")).encode("utf-8")); h.update(b"\0")
        h.update(str(item.get("content", "")).encode("utf-8")); h.update(b"\0")
        h.update(str(item.get("page_range", "")).encode("utf-8")); h.update(b"\0")
    h.update(model.encode("utf-8")); h.update(b"\0"); h.update(prompt_version.encode("utf-8"))
    return h.hexdigest()


def summarize_polished(archive_path: Path, summarizer: DocumentSummarizer | None = None, reuse: bool = True) -> dict:
    """Pass 2 on polished chapters -> `_Summary.md` + summary.json. Returns summary data.

    Task 019/006: same polished inputs + same model/prompt -> reuse saved `_Summary.md` + summary.json; NO new LLM calls.
    """
    archive_path = Path(archive_path)
    summary_inputs = polished_chapters_to_summary_inputs(archive_path)
    if not summary_inputs:
        raise RuntimeError(f"No polished chapters found in {archive_path / 'polished_chapters'}; run Pass 1 first")
    summarizer = summarizer or DocumentSummarizer()
    summaries_dir = archive_path / "summaries"
    summaries_dir.mkdir(parents=True, exist_ok=True)
    summary_json_path = summaries_dir / "summary.json"
    _summary_path = archive_path / "_Summary.md"
    prompt_version = getattr(summarizer, "prompt_version", "grounded-summary-v2")
    fp = _inputs_fingerprint(summary_inputs, summarizer.model, prompt_version)
    fp_path = summaries_dir / ".polished_summary_fingerprint"
    if reuse and _summary_path.is_file() and summary_json_path.is_file() and fp_path.is_file():
        try:
            if fp_path.read_text(encoding="utf-8").strip() == fp:
                return json.loads(summary_json_path.read_text(encoding="utf-8"))   # cached; no LLM
        except (OSError, json.JSONDecodeError):
            pass
    map_data = _load_map(archive_path)
    data = summarizer.generate_document_summary(
        summary_inputs, map_data, checkpoint_dir=summaries_dir / ".summary-checkpoints")
    summarizer.save_summaries(data, summaries_dir, archive_dir=archive_path)
    # `_Summary.md` (user-named aggregated summary artifact) alongside summary.md; keep both, drop nothing.
    summary_md = summaries_dir / "summary.md"
    if summary_md.is_file():
        shutil.copyfile(summary_md, _summary_path)
    fp_path.write_text(fp, encoding="utf-8")
    return data


def main(argv=None):
    import argparse
    parser = argparse.ArgumentParser(description="Pass 2 summaries from polished chapters -> _Summary.md")
    parser.add_argument("archive_dir")
    args = parser.parse_args(argv)
    data = summarize_polished(Path(args.archive_dir))
    print(f"Wrote {Path(args.archive_dir) / '_Summary.md'} ({data.get('total_chapters', 0)} chapters)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
