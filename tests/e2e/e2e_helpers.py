"""Shared helpers for E2E tests (live local LLM + medium samples in isolated temp dirs)."""
from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VENV_PYTHON = ROOT / "portable_tools" / "venv_data_cruncher" / "bin" / "python"
if not VENV_PYTHON.exists():
    # Fresh clone / CI runner: no portable venv — run e2e subprocesses with
    # the current interpreter (built from requirements.txt) instead (task 00222).
    VENV_PYTHON = Path(sys.executable)

LLM_BASE_URL = os.environ.get("DATA_CRUNCHER_LLM_BASE_URL", "http://localhost:8080/v1")
LLM_MODEL = os.environ.get("DATA_CRUNCHER_LLM_MODEL", "granite")
LLM_API_KEY = os.environ.get("DATA_CRUNCHER_LLM_API_KEY", "local")

# Task 090: live-LLM e2e is explicit opt-in, not implicit reachability.
LIVE_LLM = os.environ.get("DC_LIVE_LLM", "").strip().lower() in {"1", "true", "yes"}


def live_llm_enabled(timeout: int = 4) -> bool:
    """Live tests run only when explicitly opted in AND the endpoint is reachable."""
    return LIVE_LLM and llm_reachable(timeout)


def synthesize_sample_fixtures(out_dir) -> dict:
    """Create small deterministic offline PDF/EPUB fixtures; returns paths."""
    out_dir = Path(out_dir); out_dir.mkdir(parents=True, exist_ok=True)
    pdf_path = out_dir / MEDIUM_PDF_NAME
    try:
        import fitz
        doc = fitz.open()
        page = doc.new_page()
        page.insert_text((72, 72), "Chapter 1\nThe river charter is here.")
        doc.save(pdf_path); doc.close()
    except Exception:
        pdf_path.write_bytes(b"%PDF-1.1\n%%EOF\n")
    epub_path = out_dir / MEDIUM_EPUB_NAME
    try:
        import zipfile
        with zipfile.ZipFile(epub_path, "w") as z:
            z.writestr("mimetype", "application/epub+zip")
            z.writestr("META-INF/container.xml",
                       '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
            z.writestr("OEBPS/content.opf",
                       '<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata><dc:identifier xmlns:dc="http://purl.org/dc/elements/1.1/" id="id">fixture</dc:identifier><dc:title xmlns:dc="http://purl.org/dc/elements/1.1/">Fixture</dc:title><dc:language xmlns:dc="http://purl.org/dc/elements/1.1/">en</dc:language></metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>')
            z.writestr("OEBPS/c1.xhtml", '<html xmlns="http://www.w3.org/1999/xhtml"><body><h1>Chapter 1</h1><p>The river charter is here.</p></body></html>')
    except Exception:
        epub_path.write_bytes(b"")
    return {"pdf": pdf_path, "epub": epub_path}

SAMPLE_PDF = ROOT / "data" / "input" / "David Icke - The Secret Rituals of the O.T.O..pdf"
SAMPLE_EPUB = ROOT / "data" / "input" / "Encyclopedia Britannica, Volume 29.epub"

MEDIUM_PDF_PAGES = int(os.environ.get("E2E_MEDIUM_PDF_PAGES", "24"))   # medium excerpt for sane runtime
MEDIUM_PDF_NAME = "medium_sample.pdf"
MEDIUM_EPUB_NAME = "medium_sample.epub"


def llm_reachable(timeout: int = 4) -> bool:
    try:
        with urllib.request.urlopen(LLM_BASE_URL.rstrip("/") + "/models", timeout=timeout) as r:
            r.read()
        return True
    except Exception:
        return False


def n_ctx(timeout: int = 4):
    root = LLM_BASE_URL.rstrip("/")[:-3] if LLM_BASE_URL.rstrip("/").endswith("/v1") else LLM_BASE_URL.rstrip("/")
    try:
        with urllib.request.urlopen(root + "/props", timeout=timeout) as r:
            d = json.loads(r.read().decode())
        return d.get("n_ctx") or (d.get("default_generation_settings", {}) or {}).get("n_ctx")
    except Exception:
        return None


def make_medium_pdf(dest: Path, pages: int = MEDIUM_PDF_PAGES) -> Path:
    """Extract a MEDIUM-sized excerpt (first `pages` pages) from the repo sample PDF.

    Task 00222: the sample PDF is gitignored user input — absent from a
    fresh clone / CI runner. Fall back to a synthesized PDF (fixed
    metadata dates where the saver allows) instead of erroring in setUp.
    The dedup/cache e2e classes build their own text fixtures and do not
    depend on this file's bytes.
    """
    import pymupdf
    if not SAMPLE_PDF.exists():
        doc = pymupdf.open()
        for i in range(1, pages + 1):
            page = doc.new_page()
            page.insert_text((72, 72), f"Chapter {i}", fontsize=16)
            page.insert_text((72, 110),
                             (f"This is page {i} of the synthesized medium fixture. "
                              "The river charter grants the market rights to the abbey, "
                              "and the town council records the damask seal in its minutes.\n") * 6,
                             fontsize=11)
        doc.set_metadata({"title": "Medium E2E Fixture", "creator": "cruncher e2e",
                          "producer": "cruncher e2e",
                          "creationDate": "D:20260101000000Z", "modDate": "D:20260101000000Z"})
        doc.save(str(dest), deflate=True)
        doc.close()
        return dest
    src = pymupdf.open(str(SAMPLE_PDF))
    out = pymupdf.open()
    n = min(pages, src.page_count)
    out.insert_pdf(src, from_page=0, to_page=n - 1)
    out.save(str(dest))
    out.close(); src.close()
    return dest


def make_medium_epub(dest: Path, chapters: int = 6, words_per_chapter: int = 400) -> Path:
    """Build a MEDIUM-sized minimal EPUB (no external deps) for E2E; falls back to repo EPUB if zip fails."""
    import zipfile
    body = ("This is medium test content for end to end verification. " * (words_per_chapter // 8 + 1))
    chs = []
    for i in range(1, chapters + 1):
        chs.append((f"ch{i}.xhtml", f"""<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html><html xmlns="http://www.w3.org/1999/xhtml"><head><title>Chapter {i}</title></head>
<body><h1>Chapter {i}: Section title {i}</h1><p>{body} It also mentions schadenfreude and umwelt intentionally.</p></body></html>"""))
    container = """<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"""
    manifest = "\n".join(f'<item id="c{i}" href="ch{i}.xhtml" media-type="application/xhtml+xml"/>' for i in range(1, chapters + 1))
    spine = "\n".join(f'<itemref idref="c{i}"/>' for i in range(1, chapters + 1))
    opf = f"""<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">medium-e2e</dc:identifier><dc:title>Medium E2E EPUB</dc:title><dc:language>en</dc:language></metadata>
<manifest>{manifest}</manifest><spine>{spine}</spine></package>"""
    with zipfile.ZipFile(dest, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("mimetype", "application/epub+zip", compress_type=zipfile.ZIP_STORED)
        z.writestr("META-INF/container.xml", container)
        z.writestr("OEBPS/content.opf", opf)
        for name, html in chs:
            z.writestr("OEBPS/" + name, html)
    return dest


class TempProject:
    """Isolated temp project root so real data/archive/ is untouched."""
    def __init__(self):
        self.dir = Path(tempfile.mkdtemp(prefix="e2e-dc-"))
        (self.dir / "data" / "input").mkdir(parents=True, exist_ok=True)
        (self.dir / "data" / "archive").mkdir(parents=True, exist_ok=True)
        (self.dir / "data" / "output").mkdir(parents=True, exist_ok=True)
        (self.dir / "documents").mkdir(parents=True, exist_ok=True)

    def env(self):
        e = os.environ.copy()
        e.update({"DATA_CRUNCHER_LLM_BASE_URL": LLM_BASE_URL, "DATA_CRUNCHER_LLM_MODEL": LLM_MODEL,
                  "DATA_CRUNCHER_LLM_API_KEY": LLM_API_KEY})
        return e

    def cleanup(self):
        shutil.rmtree(self.dir, ignore_errors=True)


def resolve_crunch() -> Path:
    """The pipeline binary, resolved the way `_python_scripts/crunche.sh` resolves it (task 00244).

    The e2e suite used to run the Python pipeline under the venv interpreter; the
    pipeline is Rust now, so the tests drive `crunch`. The venv is still needed beside it — the
    fixtures are built with pymupdf, and the run itself reaches the extraction service — but the
    driver is the binary.
    """
    override = os.environ.get("DATA_CRUNCHER_BIN", "").strip()
    if override:
        candidate = Path(override)
        if candidate.is_file():
            return candidate
        raise AssertionError(f"DATA_CRUNCHER_BIN is not a file: {override}")
    for profile in ("release", "debug"):
        candidate = ROOT / "target" / profile / "crunch"
        if candidate.is_file():
            return candidate
    raise AssertionError("no crunch binary built — run: cargo build --release")


def run_crunch(project: TempProject, sample: Path, *flags: str, timeout: int = 1200, extra_env: dict | None = None) -> subprocess.CompletedProcess:
    cmd = [str(resolve_crunch()), str(sample), "--project-dir", str(project.dir), *flags]
    env = project.env()
    if extra_env:
        env.update(extra_env)
    # A stage that fails reports its cause on stderr (`crates/cli/src/main.rs`), but `anyhow`'s
    # default Display prints only the outermost context — `Pass 1 editorial` — and drops the
    # chapter, the model and the endpoint underneath it. The backtrace keeps the chain, so a
    # failing test names what went wrong instead of asserting `1 != 0` (measured 2026-12-14).
    env.setdefault("RUST_BACKTRACE", "1")
    return subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=timeout)


def single_archive(project: TempProject) -> Path:
    entries = [p for p in (project.dir / "data" / "archive").iterdir() if p.is_dir() and p.name != "_templates"]
    assert len(entries) >= 1, f"no archive produced in {project.dir}"
    return entries[0]
