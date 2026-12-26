#!/usr/bin/env python3
"""
chat.py — Interactive chat interface for processed documents.

Queries archived documents by finding relevant chunks and displaying them
with context for AI-assisted answering.

Supports keyword-based search (default) and semantic/vector search (optional,
requires sentence-transformers). Falls back gracefully if the optional
dependency is not installed.

What stays here is the orchestration: loading and scoring the archive, the
greeting and persona handling, the post-summary modes, and the CLI. The
retrieval mathematics lives in `retrieval.py`, the payload shaping in
`evidence.py`, the archive-to-citation metadata in `citation.py`, and the shared
completion transport in `llm.py` (task 00247, filed by recurring `00001` — this
file carried 1 634 lines with a 1 259-line `DocumentChat` and 14 free functions
beside it).

`DocumentChat` is the collaborator the moved modules are handed: they read the
archive through `_archive_path` and take metadata through `citation.book_metadata`,
so the dependency runs one way and no module here imports one of them circularly.

Usage:
    python chat.py <doc_name> "<question>"
    python chat.py --interactive <doc_name>
    python chat.py --list
"""

import json
import logging
import os
import re
import sys
import time
from collections import OrderedDict
from pathlib import Path
from typing import Optional

# Add portable_tools venv to path for imports (fix #1: single source of truth)
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from utils import add_venv_to_path, build_bm25_index, BM25_INDEX_FORMAT
from archive.compressed_store import resolve_archive

# Add venv site-packages
add_venv_to_path()

# Chat-local modules. Relative first, because every importer reaches this file
# through a package (`chat.chat` in the tests, `chat.chat` from the CLI
# and the web layer); the bare fallback covers a sibling loaded by `_chat_local`.
try:
    from .citation import book_metadata, is_page_count_question, page_count_payload
    from .evidence import (CHAT_HISTORY_LIMIT, OUTPUT_CONTRACT, prepare_question_payload,
                           prepare_summary_payload)
    from .llm import complete_with_retry
    from .retrieval import (DEFAULT_TRIM_CHARS as _TRIM_CHARS, DEFAULT_TRIM_PARAGRAPHS as _TRIM_PARAGRAPHS,
                            QUESTION_STOPWORDS as _QUESTION_STOPWORDS, ScoringPlan,
                            is_ambiguous_followup, minmax, parse_chapter_token, question_signals,
                            score_chunk, split_chunk_paragraphs, trim_chunk_content)
except ImportError:
    _here = str(Path(__file__).resolve().parent)
    if _here not in sys.path:
        sys.path.insert(0, _here)
    from citation import book_metadata, is_page_count_question, page_count_payload
    from evidence import (CHAT_HISTORY_LIMIT, OUTPUT_CONTRACT, prepare_question_payload,
                          prepare_summary_payload)
    from llm import complete_with_retry
    from retrieval import (DEFAULT_TRIM_CHARS as _TRIM_CHARS, DEFAULT_TRIM_PARAGRAPHS as _TRIM_PARAGRAPHS,
                           QUESTION_STOPWORDS as _QUESTION_STOPWORDS, ScoringPlan,
                           is_ambiguous_followup, minmax, parse_chapter_token, question_signals,
                           score_chunk, split_chunk_paragraphs, trim_chunk_content)

# Re-exported public names: `modes.py`, the retired web app and the tests import
# these from `chat.chat`, so the definitions live in the modules that use them.
QUESTION_STOPWORDS = _QUESTION_STOPWORDS
__all__ = ["DocumentChat", "CHAT_HISTORY_LIMIT", "OUTPUT_CONTRACT", "QUESTION_STOPWORDS",
           "complete_with_retry"]

# Try importing optional semantic search (fix #3)
_MODEL_NAME = "sentence-transformers/all-MiniLM-L6-v2"
try:
    from sentence_transformers import SentenceTransformer
    HAS_SEMANTIC = True
except ImportError:
    HAS_SEMANTIC = False

try:
    import numpy as np  # needed for cosine similarity in semantic search
    HAS_NUMPY = True
except ImportError:
    HAS_NUMPY = False


class _BoundedLRU(OrderedDict):
    """OrderedDict LRU with a hard size cap (task 074)."""
    def __init__(self, maxsize: int = 64):
        super().__init__(); self.maxsize = maxsize
    def __setitem__(self, key, value):
        if key in self: self.move_to_end(key)
        super().__setitem__(key, value)
        while len(self) > self.maxsize: self.popitem(last=False)
    def get(self, key, default=None):
        if key in self: self.move_to_end(key); return super().get(key)
        return default


def _chat_local(module: str):
    """Import a module that lives next to this file, whatever sys.path looks like.

    task 0101: the entry point puts `_python_scripts/` on sys.path but not
    `_python_scripts/chat/`, so a bare `from modes import …` inside a method only
    worked once some earlier call (e.g. `modes_available`) had inserted the
    directory. Every chat-local module now goes through this helper, so a cold
    process reaches the same code.
    """
    here = str(Path(__file__).resolve().parent)
    if here not in sys.path:
        sys.path.insert(0, here)
    import importlib
    return importlib.import_module(module)


class DocumentChat:
    """Interactive chat with processed documents."""

    def __init__(self, archive_dir: Path):
        self.archive_dir = archive_dir
        self.search_index_cache = _BoundedLRU(maxsize=128)
        self._search_index_negative = {}
        self.chunk_cache = {}
        self.base_url = os.environ.get("DATA_CRUNCHER_LLM_BASE_URL", "http://localhost:8080/v1").rstrip("/")
        self.model = os.environ.get("DATA_CRUNCHER_LLM_MODEL", "granite")
        self.api_key = os.environ.get("DATA_CRUNCHER_LLM_API_KEY", "local")
        # Embedding models may download weights from the internet. Keep the
        # default retrieval path fully offline; callers may opt in explicitly.
        # (task 058: hybrid retrieval — opt-in semantic + keyword weighted sum)
        self.use_semantic = os.environ.get("DATA_CRUNCHER_SEMANTIC_SEARCH", "").strip().lower() in {"1", "true", "yes", "on"}
        self.semantic_weight = max(0.0, min(1.0, float(os.environ.get("DATA_CRUNCHER_SEMANTIC_WEIGHT", "0.3"))))
        self._semantic_model = None
        self._semantic_warned = False
        self._persona_warned = False
        self.last_persona_warning = None

    def _archive_path(self, doc_name: str) -> Path:
        """Return the directory to read this document's contents from.

        For compressed archives this lazily unpacks the payload (cached for the
        session); for uncompressed (legacy) archives it returns the archive dir.
        """
        return resolve_archive(self.archive_dir / doc_name)

    def _chunks_dir(self, archive_path: Path) -> Path:
        """**The copy the chat reads** (task 00336).

        The canonical edition is AsciiDoc, so `chunks_adoc/*.md` finds nothing on an entry the migration
        produced and retrieval returned no chunks at all. `archive::chunk_dir` is the same rule on the
        Rust side: prefer `chunks_md/`, fall back to `chunks_adoc/` on an entry carried before the migration.
        """
        derived = archive_path / "chunks_md"
        return derived if derived.is_dir() else archive_path / "chunks_adoc"

    # Short greetings/acknowledgements are not document questions: answer briefly
    # without retrieving source chunks, applying grounding rules, or calling the LLM.
    GREETING_ANSWER = "Hello! Ask me anything about your selected document(s)."
    GREETINGS = {
        "hi", "hii", "hello", "hey", "hiya", "heya", "howdy", "yo", "sup",
        "greetings", "good morning", "good afternoon", "good evening",
        "good day", "morning", "afternoon", "evening",
        "thanks", "thank you", "thanks you", "thx", "ty", "cheers",
        "ok", "okay", "k", "kk", "cool", "nice", "great",
        "bye", "goodbye", "see you", "see ya",
    }
    # Stopwords for question-term extraction (task 056), defined in
    # `retrieval.py` because the follow-up resolution needs the same set and may
    # not import this module. Kept as the public class name (task 00247).
    QUESTION_STOPWORDS = _QUESTION_STOPWORDS
    # Retrieval-budget defaults, defined in `retrieval.py` beside the trim they
    # bound (task 00207's measurement is documented there). Kept as class
    # attributes because callers read them off the class.
    DEFAULT_TRIM_PARAGRAPHS = _TRIM_PARAGRAPHS
    DEFAULT_TRIM_CHARS = _TRIM_CHARS

    @classmethod
    def _split_chunk_paragraphs(cls, content: str) -> list:
        """Split chunk markdown into paragraphs (`retrieval.split_chunk_paragraphs`)."""
        return split_chunk_paragraphs(content)

    @classmethod
    def _trim_chunk_content(cls, content: str, question_words: set, max_paragraphs: int = None, max_chars: int = None) -> str:
        """Trim a chunk's body to the paragraphs relevant to the question (task 056,
        `retrieval.trim_chunk_content`)."""
        return trim_chunk_content(content, question_words, max_paragraphs=max_paragraphs, max_chars=max_chars)

    def is_greeting(self, question: str) -> bool:
        """True if the message is only a short greeting/acknowledgement, not a question."""
        if not question:
            return False
        q = re.sub(r"[^a-z0-9\s']", "", question.lower()).strip()
        q = re.sub(r"\s+", " ", q)
        if not q:
            return False
        if q in self.GREETINGS:
            return True
        parts = q.split()
        if len(parts) == 2 and parts[1] == "there" and parts[0] in {"hi", "hello", "hey", "hiya", "heya"}:
            return True
        return False

    def load_search_index(self, doc_name: str) -> Optional[dict]:
        """Load the precomputed BM25 search index for a document (task 057).

        The index lives inside the archive entry as ``search_index.json``
        (task 108), so both paths resolve the entry — the first through
        ``_archive_path`` (compressed entries unpack on demand), the second as a
        plain directory. Returns None when the index is missing or unreadable so
        callers fall back to on-the-fly scoring.

        A third candidate used to point at ``data/output/<doc>_search_index.json``.
        That file has never existed: the ingest writes ``data/output/<entry>_index.json``,
        which is a chunk/page listing (document, checksum, chunks), not a BM25
        index, so the lookup could only ever miss. Dropped (task 108).
        """
        index = None; index_sig = None
        candidates = [
            self._archive_path(doc_name) / "search_index.json",
            self.archive_dir / doc_name / "search_index.json",
        ]
        for candidate in candidates:
            if not candidate.exists(): continue
            try:
                data = json.loads(candidate.read_text(encoding="utf-8")); st = candidate.stat()
                sig = (str(candidate), st.st_mtime_ns, st.st_size)
            except (OSError, ValueError): continue
            if isinstance(data, dict) and data.get("format_version") == BM25_INDEX_FORMAT:
                index = data; index_sig = sig; break
        cache_key = (doc_name, index_sig) if index_sig else (doc_name, None)
        if index is not None and not self._index_matches_chunks(doc_name, index):
            index = None; cache_key = (doc_name, None)
        if index is None and cache_key not in self.search_index_cache and time.time() >= self._search_index_negative.get(cache_key, 0.0):
            index = self._lazy_build_search_index(doc_name)
            if index is None: self._search_index_negative[cache_key] = time.time() + 30.0
        if index is not None:
            self.search_index_cache[cache_key] = index
        return index

    def _index_matches_chunks(self, doc_name: str, index: dict) -> bool:
        try:
            chunks_dir = self._chunks_dir(self._archive_path(doc_name))
            if not chunks_dir.is_dir(): return False
            current = sorted(c.name for c in chunks_dir.glob("*.md"))
            if int(index.get("num_docs") or 0) != len(current): return False
            length_names = set((index.get("doc_lengths") or {}).keys())
            return set(current).issubset(length_names) and not (length_names - set(current))
        except (OSError, ValueError, TypeError):
            return False

    def _lazy_build_search_index(self, doc_name: str) -> Optional[dict]:
        try:
            contents_dir = self._archive_path(doc_name); chunks_dir = self._chunks_dir(contents_dir)
            if not chunks_dir.is_dir(): return None
            is_epub = any(contents_dir.glob("original.epub"))
            documents = []
            for chunk_file in sorted(chunks_dir.glob("*.md")):
                entry = self._cached_chunk(doc_name, chunk_file, is_epub)
                if entry is not None: documents.append((entry["file"].name, entry["content"]))
            if not documents: return None
            index = build_bm25_index(documents)
            import sys as _sys
            print(f"  [telemetry] built search index for {doc_name}: {index['num_docs']} chunks", file=_sys.stderr)
            return index
        except (OSError, ValueError):
            return None

    def _cached_chunk(self, doc_name: str, chunk_file: Path, is_epub: bool) -> Optional[dict]:
        """Return a chunk scoring entry, reading through the per-session chunk cache (task 062).

        Entries are cached per (doc_name, chunk file name) keyed by the chunk file's
        mtime, so reprocessing a document (new mtime) transparently invalidates the cache.
        Falls back to a fresh read when there is no cache entry for the current mtime.
        """
        try:
            stat = chunk_file.stat(); sig = (stat.st_mtime_ns, stat.st_size)
        except OSError:
            return None
        doc_cache = self.chunk_cache.setdefault(doc_name, {})
        cached = doc_cache.get(chunk_file.name)
        if cached is not None and cached[0] == sig:
            return cached[1]
        content = chunk_file.read_text(encoding="utf-8")
        chunk_title = content.splitlines()[0].lstrip("# ").strip() if content else chunk_file.stem
        metadata = re.search(r"pages?\s+(\d+)\s*[-–]\s*(\d+)", content[:500], re.I) if not is_epub else None
        source_range = re.search(r"EPUB source pages\s+(\d+\s*[-–]\s*\d+)", content[:200], re.I) if is_epub else None
        entry = {
            "file": chunk_file,
            "content": content,
            "title": chunk_title,
            "content_lower": content.lower(),
            "tokens": re.findall(r"[\w'-]+", content.lower()),
            "page_range": (int(metadata.group(1)), int(metadata.group(2))) if metadata else None,
            "source_range": source_range.group(1) if source_range else None,
            "chapter_number": self._chapter_number(chunk_title, content),
            "chapter_label": (f"Chapter {self._chapter_title_number(chunk_title)}" if self._chapter_title_number(chunk_title) else None),
        }
        doc_cache[chunk_file.name] = (sig, entry)
        while len(doc_cache) > 512:
            doc_cache.pop(next(iter(doc_cache)))
        return entry

    def _semantic_scores(self, question, chunk_data):
        """Cosine similarity of the question against each chunk, scaled into 0..1 (task 058)."""
        if not HAS_SEMANTIC:
            if not self._semantic_warned:
                logging.getLogger("data_cruncher").warning("use_semantic requested but semantic search unavailable; keyword-only")
                self._semantic_warned = True
            return {}
        try:
            if self._semantic_model is None:
                self._semantic_model = SentenceTransformer(_MODEL_NAME)
            model = self._semantic_model
            texts = [question] + [cd["content"][:2000] for cd in chunk_data]
            vectors = model.encode(texts)
            question_embedding = vectors[0]
            from numpy.linalg import norm
            q_norm = norm(question_embedding); raw = {}
            for cd, chunk_embedding in zip(chunk_data, vectors[1:]):
                c_norm = norm(chunk_embedding)
                cosine = float((float(np.dot(question_embedding, chunk_embedding)) / (q_norm * c_norm)) if q_norm > 0 and c_norm > 0 else 0.0)
                raw[cd["file"].name] = max(0.0, cosine)
            normalized = minmax(raw); weight = self.semantic_weight
            return {k: weight * v for k, v in normalized.items()}
        except Exception as exc:
            if not self._semantic_warned:
                logging.getLogger("data_cruncher").warning("semantic search unavailable: %s", exc)
                self._semantic_warned = True
            return {}

    @staticmethod
    def _chapter_title_number(value: str) -> Optional[int]:
        """Numeric chapter number encoded directly in a chunk title."""
        chapter_words = {"one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7,
                         "eight": 8, "nine": 9, "ten": 10, "eleven": 11, "twelve": 12, "thirteen": 13,
                         "fourteen": 14, "fifteen": 15, "sixteen": 16, "seventeen": 17, "eighteen": 18,
                         "nineteen": 19, "twenty": 20}
        match = re.match(r"\s*chapter\s+(\d{1,3}|[a-z]+(?:-[a-z]+)?)\b", value, re.I)
        if not match:
            return None
        return parse_chapter_token(match.group(1))

    @classmethod
    def _chapter_number(cls, chunk_title: str, content: str = "") -> Optional[int]:
        """Chapter number from the title, falling back to a CHAPTER N line in the body."""
        title_number = cls._chapter_title_number(chunk_title)
        if title_number is not None:
            return title_number
        return next(
            (cls._chapter_title_number("chapter " + match.group(1)) for match in re.finditer(
                r"^\s*chapter\s+(\d{1,3}|[a-z]+(?:-[a-z]+)?)\b\s*:?\s*$",
                (content or "")[:1500], re.I | re.M)), None)

    def find_relevant_chunks(self, doc_name: str, question: str, top_n: int = 3,
                             inherited_terms=None) -> list:
        """
        Find the most relevant chunks for a given question.

        Uses keyword matching (always), title matching, page-range heuristics,
        and optionally semantic/vector search if sentence-transformers is installed.
        (fix #3: semantic search support)

        The sequence lives here — resolve the archive, load and cache the chunks,
        choose the scoring index, apply the relevance floor and the no-signal
        fallback. The arithmetic per candidate is `retrieval.score_chunk`.
        """
        archive_path = self._archive_path(doc_name)
        chunks_dir = self._chunks_dir(archive_path)

        if not chunks_dir.exists():
            print(f"  ✗ No chunks found for: {doc_name}")
            return []

        signals = question_signals(question)
        trim_paragraphs = int(os.environ.get("DATA_CRUNCHER_CHUNK_TRIM_PARAS", str(self.DEFAULT_TRIM_PARAGRAPHS)))
        trim_chars = int(os.environ.get("DATA_CRUNCHER_CHUNK_TRIM_CHARS", str(self.DEFAULT_TRIM_CHARS)))
        is_epub = any(archive_path.glob("original.epub"))

        # Precomputed BM25 index (task 057); falls back to on-the-fly scoring when absent.
        precomputed_index = self.load_search_index(doc_name)

        # Pre-load all chunk data (task 062: cached per document + chunk mtime).
        chunk_data = []
        for chunk_file in chunks_dir.glob("*.md"):
            entry = self._cached_chunk(doc_name, chunk_file, is_epub)
            if entry is not None:
                chunk_data.append(entry)

        scoring_index = precomputed_index if precomputed_index is not None else build_bm25_index(
            [(cd["file"].name, cd["content"]) for cd in chunk_data])

        # Semantic search (task 075): one model, batched, cosine-normalized, 0..1 weight, logging.
        semantic_scores = self._semantic_scores(question, chunk_data) if self.use_semantic else {}
        plan = ScoringPlan(
            document=doc_name,
            scoring_index=scoring_index,
            query_list=sorted(signals.words),
            inherited_list=sorted({t for t in (inherited_terms or []) if t not in signals.words}),
            semantic_scores=semantic_scores,
            max_chapter_number=max((item["chapter_number"] for item in chunk_data
                                    if item["chapter_number"] is not None), default=0),
            trim_paragraphs=trim_paragraphs,
            trim_chars=trim_chars,
        )

        results = [hit for hit in (score_chunk(plan, cd, signals) for cd in chunk_data) if hit is not None]

        # Sort by score descending
        results.sort(key=lambda x: x["score"], reverse=True)
        if results:
            relevance_floor = max(1.0, results[0]["score"] * 0.5)
            results = [item for item in results if item["score"] >= relevance_floor]
        # Nothing scored AND the query carries no searchable signal at all
        # (e.g. 'hi', 'what is it about?', 'hello'): fall back to the document's
        # opening/first chunks instead of failing with 'no relevant source chunks'.
        no_searchable_terms = not signals.searchable and not self.is_greeting(question)
        if not results and chunk_data and no_searchable_terms:
            return self._fallback_chunks([doc_name], top_n)
        return results[:top_n]

    def _fallback_chunks(self, doc_names: list, top_n: int = 5) -> list:
        """Return opening/first chunks when no chunk scored against the query.

        Keeps meta questions (e.g. 'what is it about?') and short greetings
        grounded in source instead of failing with 'no relevant source chunks'.
        """
        fallback = []
        for doc_name in doc_names:
            archive_path = self._archive_path(doc_name)
            chunks_dir = self._chunks_dir(archive_path)
            if not chunks_dir.exists():
                continue
            is_epub = any(archive_path.glob("original.epub"))
            for chunk_file in sorted(chunks_dir.glob("*.md")):
                entry = self._cached_chunk(doc_name, chunk_file, is_epub)
                if entry is None:
                    continue
                fallback.append({
                    "score": 0.0,
                    "file": entry["file"],
                    "content": entry["content"],
                    "full_content": entry["content"],
                    "title": entry["title"],
                    "document": doc_name,
                    "page_range": entry["page_range"],
                    "source_range": entry["source_range"],
                    "match": "fallback",
                })
        fallback.sort(key=lambda item: (item["document"], item["file"].name))
        return fallback[:top_n]

    def _persona_note(self, persona):
        key = (persona or "default").lower()
        if key in self.PERSONA_PROMPTS:
            return self.PERSONA_PROMPTS[key]
        if not getattr(self, "_persona_warned", False):
            logging.getLogger("data_cruncher").warning("unknown persona %r; falling back to 'default'", persona)
            self._persona_warned = True
            self.last_persona_warning = f"unknown persona {persona!r}; using 'default'"
        return self.PERSONA_PROMPTS.get("default", "")

    PERSONA_PROMPTS = {
        "default": "",
        "concise": "Style: Be concise and direct. Use short paragraphs or bullet points and avoid filler.",
        "analytical": "Style: Be analytical and structured. Break down key claims, supporting evidence, and nuances systematically.",
        "argumentative": "Style: Adopt a critical, devil's-advocate lens. Cross-examine the author's claims, highlight unsupported assertions or counter-evidence, and challenge weak reasoning strictly using the excerpts.",
        "socratic": "Style: Use a Socratic style. Guide the reader step by step through the evidence and pose clarifying follow-up questions grounded in the text.",
        "academic": "Style: Use a formal academic tone with precise attribution, careful hedging, and explicit methodological caveats.",
    }

    # --- the moved concerns, under their public names (task 00247) ---
    # The bodies live in `citation.py` and `evidence.py`; these are the names the
    # web layer and the tests reach through, so the class keeps answering them.

    def _book_metadata(self, doc_name: str) -> dict:
        """Authoritative PDF/printed/summary/chapter metadata (`citation.book_metadata`)."""
        return book_metadata(self, doc_name)

    @staticmethod
    def _is_page_count_question(question: str) -> bool:
        """True for a total-page question (`citation.is_page_count_question`)."""
        return is_page_count_question(question)

    def _page_count_payload(self, doc_names: list, question: str) -> dict:
        """Deterministic page-count answer (`citation.page_count_payload`)."""
        return page_count_payload(self, doc_names, question)

    def _prepare_summary_payload(self, doc_names: list, question: str, history: list = None,
                                 persona: str = "default") -> Optional[dict]:
        """Complete generated-summary context (`evidence.prepare_summary_payload`)."""
        return prepare_summary_payload(self, doc_names, question, history=history, persona=persona)

    def prepare_question_payload(self, doc_names: list, question: str, history: list = None,
                                 top_n: int = 5, persona: str = "default") -> dict:
        """Prefer complete generated summaries; retrieve ranked raw chunks as fallback
        (`evidence.prepare_question_payload`)."""
        return prepare_question_payload(self, doc_names, question, history=history,
                                        top_n=top_n, persona=persona)

    def complete(self, messages: list, temperature: float = 0.1) -> str:
        """One local chat completion with shared retry/validation (task 083)."""
        result = complete_with_retry(messages, model=self.model, base_url=self.base_url,
                                     api_key=self.api_key, temperature=temperature)
        if not result.get("ok"):
            raise ValueError(result.get("error") or "LLM returned no response")
        return result["content"]

    # --- post-summary modes (tasks 007-010) ---
    def _summary_md(self, doc_name: str) -> str:
        p = self._archive_path(doc_name) / "_Summary.md"
        if p.is_file():
            return p.read_text(encoding="utf-8")
        p2 = self._archive_path(doc_name) / "summaries" / "summary.md"
        return p2.read_text(encoding="utf-8") if p2.is_file() else ""

    def _polished_md(self, doc_name: str) -> str:
        p = self._archive_path(doc_name) / "_Polished.md"
        return p.read_text(encoding="utf-8") if p.is_file() else ""

    def modes_available(self, doc_names: list, n_ctx: int = None) -> dict:
        """Which post-summary modes are allowed for the current context window (tasks 007/011/012)."""
        budget = _chat_local("budget")
        deep_dive_allowed, chat_disabled = budget.deep_dive_allowed, budget.chat_disabled
        summary_text = "\n\n".join(self._summary_md(d) for d in doc_names)
        polished_text = "\n\n".join(self._polished_md(d) for d in doc_names)
        sys_min = "Answer only from supplied document. Cite original page ranges."
        summary_ready = bool(summary_text.strip())
        chat_off = chat_disabled(summary_text or polished_text, sys_min, self.base_url, self.api_key, n_ctx=n_ctx)
        dd = deep_dive_allowed(polished_text, sys_min, self.base_url, self.api_key, n_ctx=n_ctx)
        return {
            "summary_ready": summary_ready,
            "keypoints": summary_ready and chat_off.fits,
            "concise": summary_ready and chat_off.fits,
            "deep_dive": summary_ready and bool(polished_text.strip()) and dd.fits,
            "chat_disabled": (not chat_off.fits),
            "deep_dive_allowed": dd.fits,
            "summary_too_big": (not chat_off.fits),
            "n_ctx": chat_off.n_ctx, "exact": chat_off.exact and dd.exact,
            "deep_dive_breakdown": dd.breakdown, "chat_breakdown": chat_off.breakdown,
        }

    def keypoints_index(self, doc_names: list, nn: int = 50, history: list = None):
        # task 0101: the web server always posts `history` (page.html sends it on
        # every /api/chat-mode call), so the wrapper has to accept and forward it —
        # modes.keypoints_index already filters it into the topic-extraction prompt.
        summary = "\n\n".join(self._summary_md(d) for d in doc_names)
        return _chat_local("modes").keypoints_index(summary, nn=nn, complete=lambda m: self.complete(m),
                                        history=history)

    def concise_summary(self, doc_names: list):
        summary = "\n\n".join(self._summary_md(d) for d in doc_names)
        return _chat_local("modes").concise_summary(summary, complete=lambda m: self.complete(m))

    def deep_dive(self, doc_names: list, question: str, history: list = None, n_ctx: int = None) -> dict:
        """Deep dive: inject whole `_Polished.md`; hard-gated (tasks 010/011/012)."""
        modes = _chat_local("modes")
        deep_dive_allowed = _chat_local("budget").deep_dive_allowed
        deep_dive_payload, DEEP_DIVE_SYSTEM = modes.deep_dive_payload, modes.DEEP_DIVE_SYSTEM
        polished = "\n\n".join(self._polished_md(d) for d in doc_names)
        gate = deep_dive_allowed(polished, DEEP_DIVE_SYSTEM, self.base_url, self.api_key,
                                 history_text=" ".join(str(m.get("content", "")) for m in (history or [])), n_ctx=n_ctx)
        if not gate.fits:
            return {"answer": None, "allowed": False, "gating": gate.breakdown,
                    "reason": "deep dive not allowed: polished document exceeds available context window; use summary mode"}
        payload = deep_dive_payload(polished, question, history=history)
        answer = self.complete(payload["messages"])
        return {"answer": answer, "allowed": True, "context_mode": "deep-dive", "gating": gate.breakdown}

    def answer_question(self, doc_names: list, question: str, history: list = None,
                        top_n: int = 5, persona: str = "default") -> dict:
        """Answer from one or more archived documents and return traceable sources."""
        if self.is_greeting(question):
            return {"answer": self.GREETING_ANSWER, "sources": []}
        if len(doc_names) > 1 and is_ambiguous_followup(question, history):
            return {"answer": "Which document do you mean? Please name the document or repeat your reference.",
                    "sources": [], "needs_clarification": True, "context_mode": "clarification"}
        if is_page_count_question(question):
            prepared = page_count_payload(self, doc_names, question)
            return {"answer": prepared["answer"], "sources": prepared["sources"]}
        prepared = self.prepare_question_payload(doc_names, question, history=history, top_n=top_n, persona=persona)
        if not prepared["messages"]:
            return {"answer": "No relevant source chunks were found. Try different terms or select another document.",
                    "sources": []}
        result = complete_with_retry(prepared["messages"], model=self.model, base_url=self.base_url,
                                     api_key=self.api_key, temperature=0.1)
        if not result.get("ok"):
            raise RuntimeError(f"Local LLM request failed at {self.base_url}: {result.get('error')}")
        return {"answer": result["content"], "sources": prepared["sources"],
                "context_mode": prepared.get("context_mode")}



def main():
    """Run the command line (`cli.main`); `_python_scripts/crunche.sh chat` invokes this file."""
    _chat_local("cli").main(DocumentChat)


if __name__ == "__main__":
    main()
