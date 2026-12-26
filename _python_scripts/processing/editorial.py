#!/usr/bin/env python3
"""
editorial.py — Pass 1 editorial formatting for CRUNCHER.

A faithful COPY-EDIT (NOT summarization) of each chunk by a local LLM acting as
an English editor professor. Output is polished Markdown with minimal changes,
NO content loss, intentional non-English words/terms preserved verbatim, a
proper chapter title, and an explicit ORIGINAL page-range provenance block.

Reuses the project's local OpenAI-compatible `/v1/chat/completions` endpoint
(`DATA_CRUNCHER_LLM_BASE_URL`, `DATA_CRUNCHER_LLM_MODEL`, `DATA_CRUNCHER_LLM_API_KEY`,
`DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS`). Fails explicitly if the LLM is unavailable;
never substitutes programmatic cleanup as "polished" output.

This module is additive and does not alter existing chunking/summarization.
"""

from __future__ import annotations

import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, field
from pathlib import Path

# Reuse the existing lossless splitter + title normalization when available.
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "summarizing"))
try:
    from summarize import DocumentSummarizer  # type: ignore
except Exception:  # pragma: no cover - summarize is expected in this project
    DocumentSummarizer = None  # type: ignore

# Title normalization lives in utils (task 00113): editorial used to import
# it from crunch — dragging the whole pipeline module in — with a private
# fallback copy. utils.normalize_title is the function crunch itself uses;
# both call sites here pass a guaranteed string.
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from utils import normalize_title  # noqa: E402

PROMPT_VERSION = "editorial-polish-v1"

EDITOR_SYSTEM_PROMPT = """You are a senior English editor professor performing a careful COPY-EDIT of a single document chunk extracted from a PDF/HTML/ebook.

YOUR JOB IS NOT TO SUMMARIZE. You must NOT shorten, condense, paraphrase-away, add, or remove any content. Preserve every sentence, fact, name, number, quotation, footnote marker, heading, list item, table cell, and ordering. The output must say exactly what the source says, only cleanly formatted.

Make MINIMAL changes:
- Repair garbled characters, broken encoding, OCR noise/artifacts, mojibake, stray symbols, and extraction junk.
- Fix spelling, grammar, punctuation, capitalization, and obvious typos in ENGLISH prose.
- Repair broken line breaks, hyphenation across line breaks, and words split across lines; rejoin wrapped lines into proper paragraphs.
- Normalize whitespace; produce clean, valid Markdown (headings, paragraphs, lists, tables, blockquotes, emphasis) matching the original structure.
- Give the section a PROPER chapter/section title (clean spelling/casing; do not invent a title not supported by the source).
- Preserve original ordering and structure.

DO NOT translate. Words that are intentionally NOT English, foreign terms, proper names, technical/neologistic terms, Latin, transliterations, and deliberately odd spellings must be left EXACTLY AS IS (verbatim). Do not "correct" intentional non-English. Do not anglicize. When unsure whether something is a garble or an intentional term, preserve it.

DO NOT invent or alter page numbers, citations, quotations, or provenance. DO NOT add commentary, prefaces, or notes. Output ONLY the polished Markdown body (no title header, no provenance block, no code fences, no explanation)."""

PROVENANCE_BLOCK = """<!-- SOURCE PAGE RANGE (original): PDF physical pp. {pdf}; printed pp. {printed}; {extra} -->
**Source page range (original document):** PDF physical pages {pdf}; printed pages {printed}{extra_human}."""


def _norm_pages(start, end, unknown="not inferred/unknown") -> str:
    if start in (None, "", "?", "not available") and end in (None, "", "?", "not available"):
        return unknown
    if end in (None, "", "?", "not available"):
        return f"{start}"
    return f"{start}-{end}"


def build_provenance(chunk: dict) -> str:
    """Standardized, honest provenance; never invents pages."""
    pdf = _norm_pages(chunk.get("start_pdf_page", chunk.get("start_page")),
                      chunk.get("end_pdf_page", chunk.get("end_page")))
    printed = _norm_pages(chunk.get("start_printed_page"), chunk.get("end_printed_page"))
    extra_bits = []
    if chunk.get("source_range"):
        extra_bits.append(f"source range={chunk['source_range']}")
    if chunk.get("chunk_file") or chunk.get("name"):
        _chunk_label = re.sub(r"[^A-Za-z0-9_.-]+", "_", str(chunk.get("chunk_file") or chunk.get("name") or ""))
        if _chunk_label.lower().endswith(".md"):
            _chunk_label = _chunk_label[:-3] + ".md"
        extra_bits.append(f"chunk={_chunk_label}")
    flags = []
    for key, label in (("page_group_fallback", "low-confidence page-group"),
                       ("_page_group_fallback", "low-confidence page-group"),
                       ("non_semantic", "non-semantic boundary"),
                       ("ocr_derived", "OCR-derived"),
                       ("structure_uncertain", "structure-uncertain")):
        if chunk.get(key):
            flags.append(label)
    if flags:
        extra_bits.append("flags=" + ",".join(flags))
    title_pdf = chunk.get("title_pdf_page", chunk.get("start_pdf_page", chunk.get("start_page")))
    extra_bits.append(f"title_page={title_pdf if title_pdf not in (None, '', '?') else 'unknown'}")
    extra = "; ".join(extra_bits)
    extra_human = ("; " + extra) if extra else ""
    return PROVENANCE_BLOCK.format(pdf=pdf, printed=printed, extra=extra, extra_human=extra_human)


def _strip_generated_header(text: str) -> str:
    """Remove pipeline-generated `# title` + `*Source...*` + multiple-headings lines; keep body."""
    lines = text.splitlines()
    out = list(lines)
    # drop leading `# ...` title
    if out and out[0].startswith("# "):
        out = out[1:]
    cleaned = []
    for ln in out:
        s = ln.strip()
        if s.startswith("*Source:") and s.endswith("*"):
            continue
        if s.startswith("*Multiple outline headings on this page") and s.endswith("*"):
            continue
        cleaned.append(ln)
    # drop leading blank lines
    while cleaned and not cleaned[0].strip():
        cleaned.pop(0)
    return "\n".join(cleaned).strip()




# --- conservative non-English term protection (task 028) ---
from functools import lru_cache

@lru_cache(maxsize=1)
def _english_words() -> frozenset:
    """System word list (macOS/Linux); empty if unavailable -> protect nothing automatically."""
    for path in ("/usr/share/dict/words", "/usr/share/dict/american-english"):
        try:
            words = {w.strip().casefold() for w in Path(path).read_text(encoding="utf-8", errors="ignore").splitlines() if w.strip().isalpha()}
            if words:
                return frozenset(words)
        except OSError:
            continue
    return frozenset()


def protected_terms(body: str) -> set:
    """Source tokens that look intentionally non-English: alphabetic len>=4, not in English dictionary,
    and not a near-miss typo of a dictionary word (so ordinary spelling errors stay correctable)."""
    import difflib
    words = _english_words()
    if not words:
        return set()
    out = set()
    for tok in re.findall(r"[A-Za-z]{4,}", body):
        low = tok.casefold()
        if low in words:
            continue
        if difflib.get_close_matches(low, words, n=1, cutoff=0.82):
            continue  # likely typo/garble, let the editor fix it
        out.add(tok)
    return out


@lru_cache(maxsize=1)
def load_glossary(path: str = "") -> tuple:
    """User-maintained list of intentional non-English/odd terms (one per line, '#' comments)."""
    import os
    p = Path(path or os.environ.get("DATA_CRUNCHER_PRESERVE_TERMS", ""))
    if not p.is_file():
        return ()
    terms = []
    for line in p.read_text(encoding="utf-8", errors="ignore").splitlines():
        t = line.strip()
        if t and not t.startswith("#"):
            terms.append(t)
    return tuple(terms)


def restore_protected_terms(source_body: str, polished_body: str, extra_terms=None) -> tuple[str, list]:
    """Deterministically restore exact source spelling/case for protected non-English tokens.
    Never relies on the model; strips added emphasis around them."""
    terms = protected_terms(source_body) | set(extra_terms or [])
    restored = []
    for tok in sorted(terms, key=len, reverse=True):
        pattern = re.compile(r"(?<![A-Za-z])([*_]*)" + re.escape(tok) + r"([*_]*)(?![A-Za-z])", re.I)
        matches = list(pattern.finditer(polished_body))
        if not matches:
            continue
        def repl(m):
            return tok  # exact source token, no added emphasis
        polished_body = pattern.sub(repl, polished_body)
        restored.append(tok)
    return polished_body, restored


def _split_preserving_text(text: str, max_chars: int) -> list[str]:
    if DocumentSummarizer is not None:
        try:
            return DocumentSummarizer()._split_preserving_text(text, max_chars)  # type: ignore
        except Exception:
            pass
    if len(text) <= max_chars:
        return [text]
    parts, i = [], 0
    while i < len(text):
        parts.append(text[i:i + max_chars])
        i += max_chars
    return parts


@dataclass
class EditorialPolisher:
    """Local-LLM editorial copy-editor for chunks."""

    base_url: str = field(default_factory=lambda: os.environ.get("DATA_CRUNCHER_LLM_BASE_URL", "http://localhost:8080/v1").rstrip("/"))
    model: str = field(default_factory=lambda: os.environ.get("DATA_CRUNCHER_LLM_MODEL", "granite"))
    api_key: str = field(default_factory=lambda: os.environ.get("DATA_CRUNCHER_LLM_API_KEY", "local"))
    max_source_chars: int = field(default_factory=lambda: max(1000, int(os.environ.get("DATA_CRUNCHER_LLM_MAX_SOURCE_CHARS", "900000"))))
    temperature: float = 0.1
    prompt_version: str = PROMPT_VERSION
    system_prompt: str = EDITOR_SYSTEM_PROMPT
    preserve_terms_exact: list = field(default_factory=lambda: list(load_glossary()))

    # --- LLM transport (mirrors DocumentSummarizer._complete) ---
    def _complete(self, prompt: str) -> str:
        body = {
            "model": self.model,
            "messages": [
                {"role": "system", "content": self.system_prompt},
                {"role": "user", "content": prompt},
            ],
            "temperature": self.temperature,
        }
        last_exc: Exception | None = None
        for attempt in range(3):
            request = urllib.request.Request(
                self.base_url + "/chat/completions",
                data=json.dumps(body, ensure_ascii=False).encode("utf-8"),
                headers={"Content-Type": "application/json", "Authorization": f"Bearer {self.api_key}"},
            )
            try:
                with urllib.request.urlopen(request, timeout=300) as response:
                    data = json.loads(response.read().decode("utf-8"))
                out = data["choices"][0]["message"]["content"].strip()
                if not out:
                    raise ValueError("LLM returned an empty editorial result")
                return out
            except urllib.error.HTTPError as exc:
                last_exc = exc
                # retry only transient 429/5xx; never 4xx like 400/401
                if exc.code in {429, 500, 502, 503, 504} and attempt < 2:
                    time.sleep(2 ** attempt); continue
            except (urllib.error.URLError, TimeoutError, KeyError, IndexError, json.JSONDecodeError, ValueError) as exc:
                last_exc = exc
                if attempt < 2:
                    time.sleep(2 ** attempt); continue
        raise RuntimeError(f"Editorial LLM failed at {self.base_url}: {last_exc}") from last_exc

    def _user_prompt(self, body: str, title: str, provenance: str = "", part_label: str = "") -> str:
        # NOTE: page provenance is deliberately NOT sent to the model (user requirement):
        # small LMs must not copy/invent page numbers; the provenance block is appended
        # programmatically by build_provenance() after the editorial result returns.
        return (
            f"Section title (proper, clean it but do not invent): {title!r}{part_label}\n\n"
            f"Source body to copy-edit (preserve ALL content; minimal changes; no summary; keep non-English verbatim):\n\n{body}\n\n"
            "Return ONLY the polished Markdown body. No title header, no page numbers, no provenance, no code fences, no commentary."
        )

    # --- public API ---
    def polish_chunk(self, chunk: dict) -> str:
        """Return polished Markdown: `# title` + standardized provenance + polished body. Never summarizes."""
        title = normalize_title(chunk.get("title") or "Untitled section")
        raw = chunk.get("content") or chunk.get("text") or ""
        if not raw.strip():
            raise ValueError(f"Cannot polish empty chunk: {title}")
        provenance = build_provenance(chunk)
        body = _strip_generated_header(raw)

        pieces = _split_preserving_text(body, self.max_source_chars)
        polished_parts: list[str] = []
        for index, piece in enumerate(pieces, 1):
            part_label = f" (part {index} of {len(pieces)}; do not drop any content; do not add a summary)" if len(pieces) > 1 else ""
            polished_parts.append(self._complete(self._user_prompt(piece, title, provenance, part_label)))

        if len(polished_parts) == 1:
            polished_body = polished_parts[0]
        else:
            # Lossless multipart: concatenate; do not ask the model to drop anything.
            polished_body = "\n\n".join(polished_parts)

        # Strip any stray fences + a leading title header the model may have added (we control the title).
        polished_body = re.sub(r"^```(?:markdown|md)?\s*|\s*```$", "", polished_body.strip())
        polished_body = re.sub(r"^#\s+.*\n+", "", polished_body, count=1).lstrip()
        _bl = polished_body.splitlines()
        while _bl and not _bl[0].strip():
            _bl.pop(0)
        if _bl and _bl[0].strip().lstrip("#").strip().lower() == title.lower():
            _bl.pop(0)
        polished_body = "\n".join(_bl).lstrip()
        # task 028: restore exact source spelling/case for intentional non-English terms (no model judgment)
        polished_body, restored = restore_protected_terms(body, polished_body,
                                                          extra_terms=self.preserve_terms_exact)
        self.last_restored_terms = restored
        # audit trail: which exact source terms were programmatically preserved
        audit = f"<!-- PRESERVED NON-ENGLISH TERMS: {', '.join(restored) if restored else 'none'} -->\n" if restored else ""
        return f"# {title}\n\n{provenance}\n{audit}\n{polished_body}\n"

    def polish_chapters(self, chunks: list[dict], checkpoint_dir: Path | None = None) -> list[dict]:
        """Polish every chunk in order; return list of {name,title,polished,provenance,...}. Checkpoint/resume."""
        results: list[dict] = []
        for index, chunk in enumerate(chunks, 1):
            key = chunk.get("name") or chunk.get("title") or f"section-{index}"
            safe = re.sub(r"[^A-Za-z0-9_.-]+", "_", str(key))
            import hashlib as _hashlib
            content_hash = _hashlib.sha256(str(chunk.get("content", "")).encode("utf-8")).hexdigest()
            if safe.lower().endswith(".md"):
                safe = safe[:-3]
            cached = None
            cp = None
            meta_cp = None
            if checkpoint_dir is not None:
                cp = checkpoint_dir / (safe + ".md")
                meta_cp = checkpoint_dir / (safe + ".meta.json")
                # task 006: reuse cached artifact ONLY if complete + matching prompt_version + model
                if cp.is_file() and cp.read_text(encoding="utf-8").strip():
                    try:
                        meta = json.loads(meta_cp.read_text(encoding="utf-8")) if meta_cp.is_file() else {}
                    except (OSError, json.JSONDecodeError):
                        meta = {}
                    if (meta.get("prompt_version") == self.prompt_version and meta.get("model") == self.model
                            and meta.get("base_url") == self.base_url and meta.get("content_hash") == content_hash):
                        cached = cp.read_text(encoding="utf-8")
            if cached is not None:
                polished = cached
            else:
                polished = self.polish_chunk(chunk)
                if checkpoint_dir is not None:
                    checkpoint_dir.mkdir(parents=True, exist_ok=True)
                    tmp = checkpoint_dir / (safe + ".md.tmp")
                    tmp.write_text(polished, encoding="utf-8")
                    tmp.replace(cp)
                    meta_tmp = checkpoint_dir / (safe + ".meta.json.tmp")
                    meta_tmp.write_text(json.dumps({
                        "prompt_version": self.prompt_version, "model": self.model,
                        "base_url": self.base_url, "content_hash": content_hash, "provenance": build_provenance(chunk),
                    }, ensure_ascii=False), encoding="utf-8")
                    meta_tmp.replace(meta_cp)
            results.append({
                **{k: v for k, v in chunk.items() if k != "content"},
                "name": key, "title": chunk.get("title") or key,
                "polished": polished, "provenance": build_provenance(chunk), "safe_name": safe,
            })
        return results

    def polish_document(self, chunks: list[dict], doc_title: str = "", checkpoint_dir: Path | None = None,
                        chapters_out: Path | None = None) -> str:
        """Polish every chunk in order and aggregate into one `_Polished.md`. Returns markdown string.

        If `chapters_out` is given, also write each polished chapter to `<chapters_out>/<name>.md` (Pass 2 input).
        """
        polished_chapters = self.polish_chapters(chunks, checkpoint_dir=checkpoint_dir)
        sections = [p["polished"] for p in polished_chapters]
        if chapters_out is not None:
            chapters_out.mkdir(parents=True, exist_ok=True)
            for p in polished_chapters:
                tmp = chapters_out / (p["safe_name"] + ".md.tmp")
                tmp.write_text(p["polished"], encoding="utf-8")
                tmp.replace(chapters_out / (p["safe_name"] + ".md"))
        header = ""
        if doc_title:
            header = f"<!-- _Polished.md: faithful editorial Markdown; original page ranges per chapter; no content removed. -->\n# {normalize_title(doc_title)}\n\n"
        return header + "\n\n".join(sections)


def main(argv=None):
    import argparse
    parser = argparse.ArgumentParser(description="Pass 1 editorial formatting -> _Polished.md")
    parser.add_argument("archive_dir", help="data/archive/<doc> with chunks_adoc/ + map.yaml")
    parser.add_argument("--output", default=None, help="Output path (default <archive>/_Polished.md)")
    args = parser.parse_args(argv)
    archive = Path(args.archive_dir)
    chunks_dir = archive / "chunks_adoc"
    chunks = []
    for f in sorted(chunks_dir.glob("*.md")):
        chunks.append({"name": f.name, "title": f.stem, "content": f.read_text(encoding="utf-8")})
    polisher = EditorialPolisher()
    md = polisher.polish_document(chunks, doc_title=archive.name, checkpoint_dir=archive / ".polished-checkpoints")
    out = Path(args.output) if args.output else archive / "_Polished.md"
    tmp = out.with_suffix(out.suffix + ".tmp")
    tmp.write_text(md, encoding="utf-8")
    tmp.replace(out)
    print(f"Wrote {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
