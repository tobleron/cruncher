#!/usr/bin/env python3
"""
summarize.py — Document and chunk summarization.

Generates summaries at multiple levels:
- Per-chunk summaries (for each chapter/section)
- Document-level summary (for the entire document)
- Structured summary index (JSON) for chat retrieval

Usage:
    python summarize.py <archive_dir> [--output <dir>]
    python summarize.py --from-map <map.yaml> <pdf_path>
    python summarize.py --list-chunks <archive_dir>
"""

import argparse
import hashlib
import json
import os
import re
import socket
import sys
import textwrap
import time
import urllib.request
import urllib.error
from datetime import datetime
from pathlib import Path
from typing import Optional


class DocumentSummarizer:
    """Generate summaries for processed documents and chunks."""

    def __init__(self, timeout_seconds=None):
        self.summary_cache = {}
        self.base_url = os.environ.get("DATA_CRUNCHER_LLM_BASE_URL", "http://localhost:8080/v1").rstrip("/")
        self.model = os.environ.get("DATA_CRUNCHER_LLM_MODEL", "granite")
        self.api_key = os.environ.get("DATA_CRUNCHER_LLM_API_KEY", "local")
        # Budget source text conservatively against the configured model context.
        self.max_source_chars = max(1000, int(os.environ.get("DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS", "900000")))
        # Per-request timeout (task 00217): explicit argument wins, then the
        # env var, then the historical 300 s. Measured 2026-12-13 on the
        # live endpoint: one ~4.6k-char chunk took 32.8 s uncontended, so
        # 300 s binds only under contention — where retrying a timed-out
        # request (the old behaviour) tripled the wait to ~900 s/section.
        if timeout_seconds is None:
            timeout_seconds = os.environ.get("DATA_CRUNCHER_LLM_TIMEOUT_SECONDS", "300")
        self.timeout_seconds = max(1, int(timeout_seconds))

    def _complete(self, prompt: str, context: str = "") -> str:
        payload = json.dumps({
            "model": self.model,
            "messages": [
                {"role": "system", "content": "You produce faithful summaries grounded only in supplied document text."},
                {"role": "user", "content": prompt},
            ],
            "temperature": 0.1,
        }).encode("utf-8")
        request = urllib.request.Request(
            self.base_url + "/chat/completions", data=payload,
            headers={"Content-Type": "application/json", "Authorization": f"Bearer {self.api_key}"},
        )
        for attempt in range(3):
            try:
                with urllib.request.urlopen(request, timeout=self.timeout_seconds) as response:
                    result = json.loads(response.read().decode("utf-8"))
                summary = result["choices"][0]["message"]["content"].strip()
                if not summary:
                    raise ValueError("LLM returned an empty summary")
                return summary
            except urllib.error.HTTPError as exc:
                if exc.code in {429, 500, 502, 503, 504} and attempt < 2:
                    time.sleep(2 ** attempt)
                    continue
                raise RuntimeError(f"LLM summarization failed at {self.base_url}: HTTP {exc.code}") from exc
            except (TimeoutError, socket.timeout) as exc:
                # Task 00217: do not retry timeouts. A request that already
                # burned the whole budget will almost surely burn it again;
                # retrying turned one slow section into ~900 s. Fail fast
                # and let the section be recorded as failed (transient
                # HTTP/URL errors below still retry).
                raise RuntimeError(
                    f"Local LLM summarization failed at {self.base_url}: "
                    f"request timed out after {self.timeout_seconds} s while summarizing {context or 'the source text'}"
                ) from exc
            except urllib.error.URLError as exc:
                if attempt < 2:
                    time.sleep(2 ** attempt)
                    continue
                raise RuntimeError(f"LLM summarization failed at {self.base_url}: {exc}") from exc
            except (KeyError, IndexError, json.JSONDecodeError, ValueError) as exc:
                raise RuntimeError(f"LLM summarization returned an invalid response: {exc}") from exc

    @staticmethod
    def _split_preserving_text(text: str, max_chars: int) -> list:
        """Split oversized text without omitting or duplicating characters."""
        pieces, current = [], ""
        for unit in re.findall(r"\s+|\S+", text):
            while len(unit) > max_chars:
                if current:
                    pieces.append(current)
                    current = ""
                pieces.append(unit[:max_chars])
                unit = unit[max_chars:]
            if current and len(current) + len(unit) > max_chars:
                pieces.append(current)
                current = ""
            current += unit
        if current:
            pieces.append(current)
        assert "".join(pieces) == text
        return pieces

    def summarize_chunk(self, content: str, title: str, max_words: int = 200) -> str:
        """Summarize with local LLM calls, splitting sources that exceed context budget."""
        text = content.strip()
        if not text:
            raise ValueError(f"Cannot summarize empty chunk: {title}")
        pieces = self._split_preserving_text(text, self.max_source_chars)
        summaries = []
        for index, piece in enumerate(pieces, 1):
            part_label = f" (source part {index} of {len(pieces)})" if len(pieces) > 1 else ""
            prompt = (
                f"Summarize the source chapter titled {title!r}{part_label} in at most {max_words} words. "
                "Preserve its claims, evidence, names, and uncertainty. Do not add facts absent from the source. "
                "If extraction is garbled or incomplete, say so explicitly.\n\nSOURCE:\n" + piece
            )
            summaries.append(self._complete(prompt, context=f"chapter {title!r}"))
        if len(summaries) == 1:
            return summaries[0]
        synthesis = "\n\n".join(
            f"Sequential source-part summary {i}: {summary}"
            for i, summary in enumerate(summaries, 1)
        )
        return self._complete(
            f"Synthesize these sequential summaries of {title!r} into one faithful summary of at most "
            f"{max_words} words. Preserve claims and uncertainty, remove repetition, and add no facts.\n\n"
            + synthesis,
            context=f"document overview synthesis for chapter {title!r}",
        )

    def _checkpoint_path(self, checkpoint_dir, chunk_name: str, fingerprint: str) -> Path:
        directory = Path(checkpoint_dir)
        key = hashlib.sha256((str(chunk_name) + "\0" + fingerprint).encode("utf-8")).hexdigest()
        return directory / f"section-{key}.json"

    def _load_summary_checkpoint(self, checkpoint_dir, chunk_name: str, fingerprint: str, max_words: int):
        if checkpoint_dir is None:
            return None
        key = (str(chunk_name), fingerprint, self.model, max_words)
        cached = self.summary_cache.get(key)
        if cached:
            return cached
        path = self._checkpoint_path(checkpoint_dir, chunk_name, fingerprint)
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
            if (data.get("version") == 1 and data.get("chunk_sha256") == fingerprint
                    and data.get("chunk_name") == chunk_name and data.get("model") == self.model
                    and data.get("max_words") == max_words and data.get("prompt_version") == "grounded-summary-v2"
                    and str(data.get("summary") or "").strip()):
                summary = data["summary"].strip()
                self.summary_cache[key] = summary
                return summary
        except (OSError, ValueError, json.JSONDecodeError):
            pass
        return None

    def _save_summary_checkpoint(self, checkpoint_dir, chunk_name: str, fingerprint: str,
                                 max_words: int, summary: str, chunk: dict, page_range, start_pdf, end_pdf):
        if checkpoint_dir is None:
            return
        directory = Path(checkpoint_dir)
        directory.mkdir(parents=True, exist_ok=True)
        data = {
            "version": 1,
            "chunk_name": chunk_name,
            "chunk_sha256": fingerprint,
            "model": self.model,
            "max_words": max_words,
            "prompt_version": "grounded-summary-v2",
            "summary": summary,
            "title": chunk.get("title", "Unknown"),
            "page_range": page_range,
            "start_pdf_page": start_pdf,
            "end_pdf_page": end_pdf,
            "created_at": datetime.now().isoformat(),
        }
        destination = self._checkpoint_path(directory, chunk_name, fingerprint)
        temporary = destination.with_name(destination.name + f".{os.getpid()}.tmp")
        temporary.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        os.replace(temporary, destination)
        self.summary_cache[(chunk_name, fingerprint, self.model, max_words)] = summary

    def generate_document_summary(self, chunks: list, map_data: dict, progress_callback=None,
                                  checkpoint_dir=None, time_budget_seconds: Optional[float] = None) -> dict:
        """
        Generate a structured summary of the entire document.

        Returns a dict with:
        - overall_summary: high-level overview
        - chapter_summaries: per-chapter summaries
        - key_topics: extracted topics/themes
        - metadata: document info
        - complete: bool (all sections summarized; no time-budget cutoff)
        - partial: bool (stopped early, e.g. time budget exceeded)
        - failed_sections: list of {"title", "error"} for sections that failed
        - completed_sections: int, total_sections: int, stopped_reason: Optional[str]
        """
        chapter_summaries = []
        failed_sections = []
        completed_sections = 0
        partial = False
        stopped_reason = None
        start_time = time.time()
        total_sections = max(1, len(chunks))

        for index, chunk in enumerate(chunks):
            chunk_name = chunk.get("name", chunk.get("title", f"chunk-{index + 1}"))
            chunk_title = chunk.get("title", "Unknown")
            max_words = 150
            fingerprint = hashlib.sha256((str(chunk.get("content", "")) + "\0" + str(chunk_title)).encode("utf-8")).hexdigest()
            # Task 037: optional time budget — stop before starting a new section
            # once the budget is exceeded so the job reports a clear partial state.
            if time_budget_seconds is not None and time.time() - start_time >= time_budget_seconds:
                partial = True
                stopped_reason = f"time budget of {time_budget_seconds}s exceeded at section {index + 1} of {total_sections}"
                if progress_callback:
                    progress_callback(index / total_sections * 0.9,
                                      f"Time budget reached at section {index + 1} of {total_sections}")
                break
            summary_text = self._load_summary_checkpoint(checkpoint_dir, chunk_name, fingerprint, max_words)
            restored = summary_text is not None
            section_failed = False
            if not restored:
                try:
                    summary_text = self.summarize_chunk(chunk.get("content", ""), chunk_title, max_words=max_words)
                except Exception as exc:
                    # Task 037: continue-on-error — record the failed section and move on
                    # instead of killing the whole job.
                    failed_sections.append({"title": chunk_title, "error": str(exc)})
                    summary_text = ""
                    section_failed = True
            page_range = chunk.get("page_range", "?")
            range_match = re.match(r"^(\d+)\s*[-–]\s*(\d+)$", str(page_range).strip())
            start_pdf = chunk.get("start_pdf_page", chunk.get("start_page"))
            end_pdf = chunk.get("end_pdf_page", chunk.get("end_page"))
            if start_pdf is None and range_match:
                start_pdf = int(range_match.group(1))
            if end_pdf is None and range_match:
                end_pdf = int(range_match.group(2))
            title_pdf = chunk.get("title_pdf_page", start_pdf)
            if not restored and not section_failed:
                self._save_summary_checkpoint(
                    checkpoint_dir, chunk_name, fingerprint, max_words, summary_text,
                    chunk, page_range, start_pdf, end_pdf,
                )
            chapter_summaries.append({
                "title": chunk.get("title", "Unknown"),
                "page_range": page_range,
                # PDF physical pages and printed book pages are deliberately separate.
                "page_range_pdf": [start_pdf, end_pdf] if start_pdf is not None and end_pdf is not None else page_range,
                "page_range_printed": chunk.get("page_range_printed"),
                "start_pdf_page": start_pdf,
                "end_pdf_page": end_pdf,
                "title_pdf_page": title_pdf,
                "title_printed_page": chunk.get("title_printed_page"),
                "start_printed_page": chunk.get("start_printed_page"),
                "end_printed_page": chunk.get("end_printed_page"),
                "actual_page_count": end_pdf - start_pdf + 1 if isinstance(start_pdf, int) and isinstance(end_pdf, int) else None,
                "summary_scope": chunk.get("summary_scope", "generated summary of this chunk/section; not raw full text"),
                "summary_available": not section_failed,
                "raw_text_available": bool(chunk.get("raw_text_available", True)),
                "summary": summary_text,
                "chunk_file": chunk.get("name", "")
            })
            if not section_failed:
                completed_sections += 1
            if progress_callback:
                progress_callback((index + 1) / total_sections * 0.9,
                                  f"{'Restored section' if restored else ('Failed section' if section_failed else 'Summarized section')} {index + 1} of {total_sections}: {chunk_title}")

        # The document overview is also an LLM synthesis, never a concatenated
        # or extractive substitute presented as a summary. Task 00217: with
        # zero completed sections there is nothing to synthesize — skip the
        # doomed extra call (another full timeout) instead of letting its
        # failure discard the whole run's records.
        synthesis_source = "\n\n".join(
            f"Section: {item['title']} (source pages/section {item['page_range']})\n{item['summary']}"
            for item in chapter_summaries
            if item.get("summary_available")
        )
        # An empty overview is the honest answer when nothing was summarized
        # (task 00234 step 5): summary.md skips a falsy overview and chat
        # treats it as absent, while a sentence like "No section summaries
        # were available." sitting in the overview field reads like a
        # summary. `overall_summary_status` records why it is empty.
        if synthesis_source.strip():
            overall_summary = self.summarize_chunk(
                synthesis_source, "Document-wide overview", max_words=500
            )
            overall_summary_status = "generated"
        else:
            overall_summary = ""
            overall_summary_status = "no section summaries available"
        if progress_callback:
            progress_callback(1.0, "Document overview ready")

        # Topic labels are metadata rather than prose summary; retain the
        # deterministic frequency tags but clearly label their method.
        topics = self._extract_topics(chunks)

        page_numbering = map_data.get("page_numbering", {}) or {}
        document_metadata = {
            "document": map_data.get("document", "Unknown"),
            "total_pages": map_data.get("total_pages", 0),
            "total_pdf_pages": map_data.get("total_pdf_pages", map_data.get("total_pages", 0)),
            "pdf_page_index_base": page_numbering.get("pdf_page_index_base", 1),
            "content_start_pdf_page": page_numbering.get("content_start_pdf_page"),
            "content_end_pdf_page": page_numbering.get("content_end_pdf_page"),
            "content_page_count": page_numbering.get("content_page_count"),
            "main_content_page_count": page_numbering.get("main_content_page_count"),
            "front_matter_page_count": page_numbering.get("front_matter_page_count"),
            "back_matter_page_count": page_numbering.get("back_matter_page_count"),
            "first_chapter_title": page_numbering.get("first_chapter_title"),
            "first_chapter_start_pdf_page": page_numbering.get("first_chapter_start_pdf_page"),
            "first_chapter_title_pdf_page": page_numbering.get("first_chapter_title_pdf_page"),
            "first_chapter_start_printed_page": page_numbering.get("first_chapter_start_printed_page"),
            "first_chapter_title_printed_page": page_numbering.get("first_chapter_title_printed_page"),
            "printed_page_labels_embedded": page_numbering.get("printed_page_labels_embedded"),
            "printed_page_offset": page_numbering.get("printed_page_offset"),
            "printed_numbering_restarts": page_numbering.get("printed_numbering_restarts"),
            "printed_page_count": page_numbering.get("printed_page_count"),
            "printed_page_map": page_numbering.get("printed_page_map", []),
            "unnumbered_pdf_pages": page_numbering.get("unnumbered_pdf_pages"),
            "page_numbering": page_numbering,
            "page_numbering_note": "PDF_PHYSICAL_PAGE, PRINTED_PAGE, CONTENT_PAGE, ACTUAL_PAGE_RANGE, SUMMARY_PAGE_RANGE, CHUNK_PAGE_RANGE are distinct.",
        }
        return {
            "document": map_data.get("document", "Unknown"),
            "processed_at": datetime.now().isoformat(),
            "total_pages": map_data.get("total_pages", 0),
            "total_pdf_pages": map_data.get("total_pdf_pages", map_data.get("total_pages", 0)),
            "total_chapters": len(chapter_summaries),
            "total_summary_units": len(chapter_summaries),
            "document_metadata": document_metadata,
            "chapter_map": map_data.get("entries", []),
            "overall_summary": overall_summary,
            "overall_summary_status": overall_summary_status,
            "chapter_summaries": chapter_summaries,
            "key_topics": topics,
            # Task 037: partial/completion state for reliable long-document summarization.
            "complete": (not partial and not failed_sections),
            "partial": partial,
            "failed_sections": failed_sections,
            "completed_sections": completed_sections,
            "total_sections": total_sections,
            "stopped_reason": stopped_reason,
            "summary_method": "local LLM chat completion",
            "overview_method": "local LLM synthesis of section summaries",
            "llm": {
                "base_url": self.base_url,
                "model": self.model,
                "max_source_chars_per_request": self.max_source_chars,
                "timeout_seconds": self.timeout_seconds,
                "prompt_version": "grounded-summary-v2",
            }
        }

    def _extract_topics(self, chunks: list) -> list:
        """Extract key topics from chunk titles and content."""
        all_text = " ".join(c.get("content", "") for c in chunks)
        all_titles = " ".join(c.get("title", "") for c in chunks)

        # Simple topic extraction: find repeated meaningful words
        stop_words = {
            "the", "a", "an", "and", "or", "but", "in", "on", "at", "to",
            "for", "of", "with", "by", "from", "is", "are", "was", "were",
            "this", "that", "these", "those", "it", "its", "as", "if", "then",
            "chapter", "section", "page", "figure", "table", "page", "break"
        }

        # Stream topic counting with collections.Counter; cap vocabulary before sorting.
        from collections import Counter
        word_counts = Counter()
        cap = 50000
        for chunk in chunks:
            text = (chunk.get("title", "") + " " + chunk.get("content", ""))
            for w in re.findall(r'[a-zA-Z]{4,}', text):
                w = w.lower()
                if w not in stop_words:
                    word_counts[w] += 1
                    if len(word_counts) > cap:
                        word_counts = word_counts.most_common(cap)
                        word_counts = Counter(dict(word_counts))
        topics = sorted(word_counts.items(), key=lambda x: (-x[1], x[0]))
        return [w for w, c in topics[:10] if c > 1]

    def save_summaries(self, summary_data: dict, output_dir: Path, archive_dir: Path = None):
        """Publish complete summary JSON/Markdown pairs with rollback on write failure."""
        json_content = json.dumps(summary_data, indent=2, ensure_ascii=False) + "\n"
        md_content = self._format_summary_markdown(summary_data)
        targets = []
        if archive_dir:
            targets.append(archive_dir / "summaries")
        if output_dir.resolve() not in {path.resolve() for path in targets}:
            targets.append(output_dir)
        for target in targets:
            self._publish_summary_pair(target, json_content, md_content)

        print(f"  ✓ Saved summary to {output_dir / 'summary.json'}")
        print(f"  ✓ Saved markdown summary to {output_dir / 'summary.md'}")

    @staticmethod
    def _publish_summary_pair(directory: Path, json_content: str, markdown_content: str):
        """Stage both files and restore the previous pair if publication fails."""
        import os
        import shutil
        import tempfile

        directory.mkdir(parents=True, exist_ok=True)
        staging = Path(tempfile.mkdtemp(prefix=".summary-publish-", dir=directory.parent))
        names = {"summary.json": json_content, "summary.md": markdown_content}
        backups, published = {}, []
        try:
            for name, content in names.items():
                (staging / name).write_text(content, encoding="utf-8")
            try:
                for name in names:
                    destination = directory / name
                    if destination.exists():
                        backup = staging / f"{name}.previous"
                        os.replace(destination, backup)
                        backups[name] = backup
                    os.replace(staging / name, destination)
                    published.append(destination)
            except Exception:
                for destination in published:
                    destination.unlink(missing_ok=True)
                for name, backup in backups.items():
                    if backup.exists():
                        os.replace(backup, directory / name)
                raise
        finally:
            shutil.rmtree(staging, ignore_errors=True)

    def _format_summary_markdown(self, summary_data: dict) -> str:
        """Format summary data as markdown."""
        md = f"# Summary: {summary_data['document']}\n\n"
        md += f"**Processed:** {summary_data['processed_at']}\n"
        md += f"**Pages:** {summary_data['total_pages']}\n"
        md += f"**Chapters:** {summary_data['total_chapters']}\n"
        # Task 037: make partial summaries explicit so they are never read as complete.
        md += f"**Status:** {'Complete' if summary_data.get('complete') else 'Partial'}\n"
        if summary_data.get("failed_sections"):
            md += f"**Failed sections:** {len(summary_data['failed_sections'])}\n"
        if summary_data.get("stopped_reason"):
            md += f"**Stopped reason:** {summary_data['stopped_reason']}\n"
        md += "\n"

        if summary_data.get("key_topics"):
            md += "## Key Topics\n\n"
            for topic in summary_data["key_topics"]:
                md += f"- {topic}\n"
            md += "\n"

        if summary_data.get("overall_summary"):
            md += "## Overview\n\n"
            md += summary_data["overall_summary"] + "\n\n"

        md += "## Chapter Summaries\n\n"
        for cs in summary_data.get("chapter_summaries", []):
            md += f"### {cs['title']} (pp. {cs['page_range']})\n\n"
            md += f"**PDF physical pages:** {cs.get('start_pdf_page', cs['page_range'])}"
            if cs.get('end_pdf_page') is not None: md += f"–{cs['end_pdf_page']}"
            md += f"  \n**Title page (PDF):** {cs.get('title_pdf_page', 'unknown')}  \n"
            md += f"**Printed-page range:** {cs.get('page_range_printed') or 'not inferred'}  \n"
            md += f"**Summary scope:** {cs.get('summary_scope', 'generated summary; not raw full text')}\n\n"
            md += f"{cs['summary']}\n\n"

        return md

    def list_chunks(self, archive_dir: Path) -> list:
        """List all chunks in an archive directory."""
        chunks_dir = archive_dir / "chunks_adoc"
        if not chunks_dir.exists():
            return []

        chunks = []
        for chunk_file in sorted(chunks_dir.glob("*.md")):
            # Read first line for title
            content = chunk_file.read_text(encoding="utf-8")
            first_line = content.split("\n")[0] if content else ""
            chunks.append({
                "file": chunk_file.name,
                "title": first_line.strip("# ").strip(),
                "size": chunk_file.stat().st_size
            })
        return chunks


def load_map_yaml(map_path: Path) -> Optional[dict]:
    """Load map.yaml file."""
    try:
        import yaml
        with open(map_path, "r") as f:
            return yaml.safe_load(f)
    except ImportError:
        # Fallback: try JSON
        try:
            with open(map_path, "r") as f:
                return json.load(f)
        except json.JSONDecodeError:
            print(f"  Warning: Could not parse {map_path} as YAML or JSON")
            return None
    except Exception as e:
        print(f"  Error loading {map_path}: {e}")
        return None


def main():
    parser = argparse.ArgumentParser(
        description="Document chunk summarizer",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=textwrap.dedent("""\
            Examples:
              %(prog)s data/archive/document_name/              # Summarize archived doc
              %(prog)s data/archive/doc/ --output data/output/       # Save to specific dir
              %(prog)s --from-map map.yaml document.pdf    # Summarize from map
              %(prog)s --list-chunks data/archive/doc/          # List chunks
        """)
    )
    parser.add_argument("archive_dir", nargs="?", help="Archive directory with chunks")
    parser.add_argument("--output", "-o", help="Output directory for summaries")
    parser.add_argument("--from-map", help="Generate summary from map.yaml + PDF")
    parser.add_argument("--list-chunks", help="List chunks in archive directory")

    args = parser.parse_args()

    summarizer = DocumentSummarizer()

    if args.list_chunks:
        chunks = summarizer.list_chunks(Path(args.list_chunks))
        print(f"\nChunks in {args.list_chunks}:")
        for c in chunks:
            print(f"  {c['file']}  ({c['size']} bytes)")
            print(f"    {c['title']}")
        return

    if args.from_map:
        map_path = Path(args.from_map)
        if not map_path.exists():
            print(f"  ✗ Map file not found: {map_path}")
            return

        map_data = load_map_yaml(map_path)
        if not map_data:
            print(f"  ✗ Could not load map file: {map_path}")
            return

        # Find the PDF file
        pdf_dir = map_path.parent
        for ext in [".pdf", ".docx"]:
            pdf_file = pdf_dir / f"original{ext}"
            if pdf_file.exists():
                break
        else:
            pdf_file = None

        print(f"  Map: {map_path.name}")
        print(f"  PDF: {pdf_file.name if pdf_file else 'Not found'}")
        print(f"  Entries: {len(map_data.get('entries', []))}")
        return

    if args.archive_dir:
        archive_path = Path(args.archive_dir)
        chunks_dir = archive_path / "chunks_adoc"
        map_path = archive_path / "map.yaml"

        if not chunks_dir.exists():
            print(f"  ✗ No chunks directory found: {chunks_dir}")
            return

        # Load map data
        map_data = load_map_yaml(map_path) if map_path.exists() else {}

        # Read chunks
        map_entries = map_data.get("entries", []) if isinstance(map_data, dict) else []
        chunks = []
        for idx, chunk_file in enumerate(sorted(chunks_dir.glob("*.md"))):
            content = chunk_file.read_text(encoding="utf-8")
            entry = map_entries[idx] if idx < len(map_entries) and isinstance(map_entries[idx], dict) else {}
            first_line = content.splitlines()[0].lstrip("# ").strip() if content else ""
            title = entry.get("title") or first_line or chunk_file.stem.replace("chunk_", "").replace("_", " ")
            page_range = entry.get("page_range")
            if not page_range:
                page_match = re.search(r"pages?\s+(\d+(?:\s*[-–]\s*\d+)?)", content[:500], re.I)
                page_range = page_match.group(1).replace("–", "-").replace(" ", "") if page_match else "?"
            chunks.append({
                "name": chunk_file.name,
                "content": content,
                "title": title,
                "page_range": str(page_range),
            })

        print(f"\n  Processing {len(chunks)} chunks...")

        # Generate summaries
        summary_data = summarizer.generate_document_summary(chunks, map_data or {})

        # Save
        output_dir = Path(args.output) if args.output else archive_path / "summaries"
        summarizer.save_summaries(summary_data, output_dir, archive_path)

        # Print summary
        print(f"\n{'='*60}")
        print(f"Document Summary")
        print(f"{'='*60}")
        print(f"  Document: {summary_data['document']}")
        print(f"  Chapters: {summary_data['total_chapters']}")
        print(f"  Topics: {', '.join(summary_data['key_topics'][:5])}")
        overview = summary_data["overall_summary"]
        print(f"\n  Overview:\n{overview[:500]}..." if overview else
              f"\n  Overview: ({summary_data.get('overall_summary_status')})")


if __name__ == "__main__":
    main()
