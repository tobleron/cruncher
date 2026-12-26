#!/usr/bin/env python3
"""
CRUNCHER — Shared utilities for all processing 

Provides:
- Venv path resolution (single source of truth)
- Progress bar helpers using rich (already installed)
- Error handling / exit code management
- Whitespace normalization for map.yaml titles
- DOCX page count estimation
- BM25 full-text search index

(Dead helpers removed in task 00113: cleaning-pattern application,
rollback-safe mkdir/copy/track, parallel_process, and the unused
semantic_search — chat.py carries its own guarded semantic path.)
"""

import glob
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path
from typing import Optional, List, Dict, Any

# Directories under ``data/archive/`` that are not live document entries. One set,
# owned here, so the pipeline's listing loops and the chunk-format validator
# cannot drift apart when a non-entry directory is added (task 00210).
NON_LIVE_ARCHIVE_DIRS = frozenset({"_templates", "_superseded", "_ui_legacy"})

# ─── Project Root Resolution (task 00251, Fix 1) ──────────────────

#: What a directory carries that says it is the tree root. The workspace
#: manifest is the marker, and it is checked before anything else because the
#: pipeline's two Rust roots both declare one.
ROOT_MARKERS = ("Cargo.toml",)


def project_root(explicit: Optional[str] = None, cwd: Optional[Path] = None) -> Path:
    """The tree root — the directory `data/archive/`, `data/input/` and `Cargo.toml` live under.

    Resolution order: a caller's own answer (`explicit`), then
    `DATA_CRUNCHER_PROJECT_DIR`, then a walk up from this file's directory, then
    a walk up from `cwd`. Deriving it from a script's own location is what put
    `legacy/archive/`, `legacy/input/` and `legacy/output/` under `legacy/`: the
    reference moved two directories down, and a relative derivation moves with
    it while the tree it writes into does not.
    """
    for value in (explicit, os.environ.get("DATA_CRUNCHER_PROJECT_DIR")):
        if value and value.strip():
            return Path(value.strip()).expanduser().resolve()

    for start in (Path(__file__).parent, cwd, Path.cwd()):
        found = _walk_up(start)
        if found is not None:
            return found

    return (cwd or Path.cwd()).resolve()


def _walk_up(start: Path) -> Optional[Path]:
    """The nearest ancestor of `start` carrying a root marker, or `None`."""
    directory = start.expanduser().resolve()
    for candidate in (directory, *directory.parents):
        if any((candidate / marker).is_file() for marker in ROOT_MARKERS):
            return candidate
    return None


# ─── Venv Path Resolution (fix #1) ────────────────────────────────

def get_venv_dir() -> Path:
    """Find the portable venv directory from any script's location."""
    return project_root() / "portable_tools" / "venv_data_cruncher"


def _core_deps_importable() -> bool:
    """True when the pipeline's core deps import in the *current* env."""
    try:
        import fitz  # noqa: F401  (PyMuPDF)
        import yaml  # noqa: F401
    except ImportError:
        return False
    return True


def add_venv_to_path(venv_dir: Optional[Path] = None) -> str:
    """Add the venv's site-packages to sys.path and return its path.

    Task 00221: a fresh clone (or CI runner) has no portable venv — it may
    run from a plain `.venv` built from requirements.txt instead. When the
    portable venv is absent but the current interpreter already imports
    the core deps, proceed with the current env (return "") rather than
    exiting; the hard exit is kept for the genuinely-unprovisioned case.
    """
    if venv_dir is None:
        venv_dir = get_venv_dir()
    if not venv_dir.exists():
        if _core_deps_importable():
            return ""
        print(f"ERROR: Virtual environment not found at {venv_dir}", file=sys.stderr)
        print("Run: python3 -m venv {}/venv_data_cruncher".format(venv_dir.parent), file=sys.stderr)
        sys.exit(1)

    venv_sp = None
    if sys.platform == "darwin" or sys.platform.startswith("linux"):
        for d in (venv_dir / "lib").iterdir():
            sp = d / "site-packages"
            if sp.exists():
                venv_sp = str(sp)
                break

    if venv_sp is None:
        print(f"ERROR: site-packages not found in {venv_dir}", file=sys.stderr)
        sys.exit(1)

    if venv_sp not in sys.path:
        sys.path.insert(0, venv_sp)

    return venv_sp


# ─── Progress Bars (fix #5) ──────────────────────────────────────

def make_progress_bar(total: int, description: str = "Processing") -> "ProgressBar":
    """Create a rich progress bar if available, else silent."""
    try:
        from rich.progress import Progress, SpinnerColumn, TextColumn, BarColumn, TimeElapsedColumn
        progress = Progress(
            SpinnerColumn(),
            TextColumn("[bold blue]{task.description}"),
            BarColumn(),
            TimeElapsedColumn(),
            transient=True,
        )
        task = progress.add_task(description, total=total)
        return _RichProgressBar(progress, task)
    except ImportError:
        return _SilentProgressBar()


class _SilentProgressBar:
    """No-op progress bar when rich isn't available."""
    def __init__(self):
        self.current = 0
        self.total = 0

    def update(self, n: int = 1):
        pass

    def start(self):
        pass

    def stop(self):
        pass


class _RichProgressBar:
    """Wrapper around rich.progress.Progress."""
    def __init__(self, progress, task):
        self._progress = progress
        self._task = task

    def update(self, n: int = 1):
        self._progress.advance(self._task, n)

    def start(self):
        self._progress.start()

    def stop(self):
        self._progress.stop()


# ─── Error Handling (fix #2) ──────────────────────────────────────

def check(condition: bool, message: str, exit_code: int = 1):
    """Check a condition and exit with code if false."""
    if not condition:
        print(f"  ERROR: {message}", file=sys.stderr)
        sys.exit(exit_code)


def safe_read_text(path: Path, encoding: str = "utf-8") -> Optional[str]:
    """Read text from a file, return None on failure instead of raising."""
    try:
        return path.read_text(encoding=encoding)
    except Exception as e:
        print(f"  WARNING: Could not read {path}: {e}", file=sys.stderr)
        return None


def safe_write_text(path: Path, content: str, encoding: str = "utf-8") -> bool:
    """Write text to a file, return True on success."""
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding=encoding)
        return True
    except Exception as e:
        print(f"  ERROR: Could not write {path}: {e}", file=sys.stderr)
        return False


# ─── Whitespace Normalization (fix #11) ──────────────────────────

def normalize_title(title: str) -> str:
    """Normalize whitespace in a title extracted from PDF.

    Removes excessive whitespace between words, strips leading/trailing spaces.
    Example: "Chapter 1        To the prison born" -> "Chapter 1 To the prison born"
    """
    # Replace multiple consecutive spaces with single space
    result = re.sub(r'\s+', ' ', title)
    return result.strip()


def safe_filename_component(value: str, max_utf8_bytes: int = 100) -> str:
    """Return a readable filename segment below common filesystem limits."""
    normalized = normalize_title(str(value or ""))
    safe = "".join(char if char.isalnum() or char in " -_" else "_" for char in normalized)
    safe = safe.strip(" _")
    result, size = [], 0
    for char in safe:
        encoded_size = len(char.encode("utf-8"))
        if size + encoded_size > max_utf8_bytes:
            break
        result.append(char)
        size += encoded_size
    return "".join(result).rstrip(" _") or "untitled"


# ─── DOCX Page Count (fix #9) ────────────────────────────────────

def estimate_docx_pages(filepath: Path) -> int:
    """Estimate page count for a DOCX file.

    Uses section count as a better heuristic than paragraph count.
    Each section in Word typically corresponds to a page or page group.
    Falls back to a rough estimate based on character count if sections
    aren't available.
    """
    try:
        import docx
        doc = docx.Document(str(filepath))
        # Count sections (each section often maps to a page boundary)
        section_count = len(doc.sections)

        # Count paragraphs with content
        para_count = sum(1 for p in doc.paragraphs if p.text.strip())

        # Use the larger of the two as a more reliable estimate
        # For typical documents: pages ≈ max(sections, para_count / avg_paras_per_page)
        # Average is ~10-15 paragraphs per page
        if section_count > 0:
            return max(section_count, para_count // 12)
        return max(1, para_count // 12)
    except Exception:
        return 0


# ─── BM25 Full-Text Search Index (task 057) ─────────────────────

BM25_K1 = 1.5
BM25_B = 0.75
BM25_INDEX_FORMAT = 1


def tokenize_search(text: str) -> List[str]:
    """Lowercase word tokens (length > 2) for BM25 indexing and query terms."""
    return [t for t in re.findall(r"[\w'-]+", (text or "").lower()) if len(t) > 2]


def build_bm25_index(documents: list) -> dict:
    """Build a serializable BM25 index from an ordered list of (doc_id, content) pairs.

    Args:
        documents: List of ``(doc_id, content)`` tuples, e.g. chunk file names + text.

    Returns:
        JSON-safe index dict with format version, doc stats, per-term TF/DF/IDF.
    """
    docs = [(str(doc_id), content or "") for doc_id, content in documents]
    n = max(1, len(docs))
    lengths: dict = {}
    term_freqs: dict = {}
    doc_freqs: dict = {}
    tokenized: list = []
    total_len = 0
    for doc_id, content in docs:
        tokens = tokenize_search(content)
        tokenized.append((doc_id, tokens))
        lengths[doc_id] = len(tokens)
        total_len += len(tokens)
        tf: dict = {}
        for token in tokens:
            tf[token] = tf.get(token, 0) + 1
        for term, count in tf.items():
            term_freqs.setdefault(term, {})[doc_id] = count
            doc_freqs[term] = doc_freqs.get(term, 0) + 1
    avgdl = (total_len / n) if n else 0.0
    idf = {term: 1 + (n / (1 + df)) for term, df in doc_freqs.items()}
    return {
        "format_version": BM25_INDEX_FORMAT,
        "algorithm": "bm25",
        "num_docs": n,
        "avgdl": avgdl,
        "doc_lengths": lengths,
        "term_freqs": term_freqs,
        "doc_freqs": doc_freqs,
        "idf": idf,
    }


def bm25_score(index: Optional[dict], doc_id: str, query_tokens: List[str],
              k1: float = BM25_K1, b: float = BM25_B) -> float:
    """Return the BM25 relevance score of one document for a list of query tokens."""
    if not index or not query_tokens:
        return 0.0
    n_docs = index.get("num_docs") or 0
    if not n_docs:
        return 0.0
    avgdl = index.get("avgdl") or 0.0
    tf_map = index.get("term_freqs") or {}
    doc_freqs = index.get("doc_freqs") or {}
    idf_map = index.get("idf") or {}
    length_norm = 1 - b + b * ((index.get("doc_lengths") or {}).get(doc_id, 0) / avgdl if avgdl > 0 else 0)
    score = 0.0
    for term in query_tokens:
        tf = (tf_map.get(term) or {}).get(doc_id, 0)
        if not tf:
            continue
        idf = idf_map.get(term)
        if idf is None:
            idf = 1 + (n_docs / (1 + doc_freqs.get(term, 0)))
        score += (idf * (tf * (k1 + 1))) / (tf + k1 * length_norm)
    return score


# ─── Checksum Computation ────────────────────────────────────────

import hashlib


def compute_sha256(filepath: Path) -> str:
    """Compute SHA-256 hash of a file."""
    sha256 = hashlib.sha256()
    with open(filepath, "rb") as f:
        for chunk in iter(lambda: f.read(8192), b""):
            sha256.update(chunk)
    return sha256.hexdigest()
