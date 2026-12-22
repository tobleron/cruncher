#!/usr/bin/env python3
"""Local upload, processing progress, and document chat web app."""

import argparse
import json
import os
import secrets
import re
import shutil
import threading
import time
import urllib.error
import urllib.request
import uuid
from concurrent.futures import ThreadPoolExecutor
from email import policy
from email.parser import BytesParser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlparse, parse_qs

# Retired to legacy/web_app/ (task 00234): the project root is two levels up
# from here, and the page template sits beside this file.
ROOT = Path(__file__).resolve().parents[2]
import sys
sys.path.insert(0, str(ROOT / "scripts"))
from processing.crunch import DataCruncher
from chat.chat import DocumentChat, CHAT_HISTORY_LIMIT


SUPPORTED = {".pdf", ".docx", ".txt", ".html", ".epub"}
MAX_UPLOAD_BYTES = int(os.environ.get("DATA_CRUNCHER_MAX_UPLOAD_BYTES", str(200 * 1024 * 1024)))
_UPLOAD_SEMAPHORE = __import__("threading").BoundedSemaphore(int(os.environ.get("DATA_CRUNCHER_MAX_CONCURRENT_UPLOADS", "4")))
JOBS = {}
JOBS_LOCK = threading.RLock()
JOBS_SAVE_LOCK = threading.RLock()
SESSIONS = {}          # {session_id: {id, name, created_at, messages, selected_docs, persona}}
SESSIONS_LOCK = threading.RLock()
SESSIONS_PATH = ROOT / "output" / "sessions.json"
JOBS_PATH = ROOT / "output" / "jobs.json"
PROCESS_POOL = ThreadPoolExecutor(max_workers=1, thread_name_prefix="document-processor")
CANCELLED_JOBS = set()  # job ids requested to stop; workers check at stage boundaries
SETTINGS_PATH = ROOT / "output" / "web_settings.json"


PERSONAS = [
    ("default",       "Default (Grounded)"),
    ("concise",       "Concise"),
    ("analytical",    "Analytical"),
    ("argumentative", "Argumentative"),
    ("socratic",      "Socratic"),
    ("academic",      "Academic"),
]


# ---------------------------------------------------------------------------
# Durable job persistence / restart recovery
# ---------------------------------------------------------------------------

# surfaced via /api/settings; mirrors SESSIONS_WARNING so job-persist failures
# are visible instead of silently swallowed (task 0110)
JOBS_WARNING = None


def _save_jobs():
    """Atomically persist non-secret job state; retain chat sessions separately."""
    global JOBS_WARNING
    temporary = None
    try:
        JOBS_PATH.parent.mkdir(parents=True, exist_ok=True)
        with JOBS_SAVE_LOCK:
            with JOBS_LOCK:
                data = list(JOBS.values())
            payload = json.dumps(data, ensure_ascii=False, indent=2)
            # Per-process temp name: concurrent writers cannot clobber each other
            # (task 0110); os.replace is atomic within the filesystem.
            temporary = JOBS_PATH.with_suffix(JOBS_PATH.suffix + f".{os.getpid()}.tmp")
            with open(temporary, "w", encoding="utf-8") as fh:
                fh.write(payload)
                fh.flush()
                os.fsync(fh.fileno())
        os.replace(temporary, JOBS_PATH)
    except Exception as exc:  # noqa: BLE001
        JOBS_WARNING = f"job persist failed: {exc}"
    finally:
        if temporary is not None:
            try:
                temporary.unlink()
            except OSError:
                pass


def _load_jobs():
    try:
        raw = json.loads(JOBS_PATH.read_text(encoding="utf-8"))
        with JOBS_LOCK:
            for job in raw:
                if isinstance(job, dict) and job.get("job_id"):
                    JOBS[job["job_id"]] = job
    except (OSError, ValueError, json.JSONDecodeError):
        pass


def _recover_jobs():
    """Requeue interrupted jobs after process restart; completed jobs are untouched.

    Task 036: summarize jobs are NOT auto-retried by default (``resume_on_restart``
    opt-in, default OFF) so interrupted jobs stay marked ``interrupted``. Upload
    jobs keep their previous behavior (auto-requeue while their files are on disk).
    """
    recoverable = []
    with JOBS_LOCK:
        for job in JOBS.values():
            if job.get("status") not in {"queued", "processing"}:
                continue
            kind = job.get("kind")
            if kind == "summarize":
                names = job.get("names") or job.get("files") or []
                if not names:
                    job["status"] = "interrupted"
                    job["stage"] = "Cannot recover: no document names saved"
                    continue
                if not job.get("resume_on_restart"):
                    job["status"] = "interrupted"
                    job["stage"] = "Interrupted; set resume_on_restart to auto-resume"
                    continue
                job["recovered"] = True
                job["status"] = "queued"
                job["stage"] = "Recovered after restart"
                recoverable.append((run_summary_job, (job["job_id"], names, job.get("time_budget_seconds"))))
            elif kind == "upload":
                paths = [Path(p) for p in job.get("paths", [])]
                if not paths or not all(path.is_file() for path in paths):
                    job["status"] = "interrupted"
                    job["stage"] = "Cannot recover: original upload files are no longer available"
                    continue
                job["recovered"] = True
                job["status"] = "queued"
                job["stage"] = "Recovered after restart"
                recoverable.append((run_job, (job["job_id"], paths, job.get("options", {}))))
            else:
                job["status"] = "interrupted"
                job["stage"] = "Interrupted by app restart"
    _save_jobs()
    for target, args in recoverable:
        PROCESS_POOL.submit(target, *args)


# ---------------------------------------------------------------------------
# Sessions persistence
# ---------------------------------------------------------------------------

SESSION_MESSAGE_CAP = int(os.environ.get("DATA_CRUNCHER_SESSION_MESSAGE_CAP", "200"))
COMPACTION_ARCHIVE_CAP = int(os.environ.get("DATA_CRUNCHER_COMPACTION_ARCHIVE_CAP", "50"))

# surfaced via /api/settings; never silently swallowed
SESSIONS_WARNING = None


def _cap_session(session):
    """Bound stored history: last N messages + compaction summary; cap archive."""
    if not isinstance(session, dict):
        return session
    messages = session.get("messages")
    if isinstance(messages, list) and len(messages) > SESSION_MESSAGE_CAP:
        session["messages"] = messages[-SESSION_MESSAGE_CAP:]
    archive = session.get("compaction_archive")
    if isinstance(archive, list) and len(archive) > COMPACTION_ARCHIVE_CAP:
        session["compaction_archive"] = archive[-COMPACTION_ARCHIVE_CAP:]
    return session


def _save_sessions():
    """Atomically persist sessions under the lock (unique temp + fsync + os.replace); not silent."""
    global SESSIONS_WARNING
    tmp = None
    try:
        SESSIONS_PATH.parent.mkdir(parents=True, exist_ok=True)
        with SESSIONS_LOCK:
            for session in SESSIONS.values():
                _cap_session(session)
            data = list(SESSIONS.values())
            payload = json.dumps(data, ensure_ascii=False, indent=2)
            # Per-process temp name so concurrent writers (threads or processes)
            # cannot clobber each other's staging file (task 0110); the snapshot
            # above is taken under SESSIONS_LOCK, and os.replace is atomic.
            tmp = SESSIONS_PATH.with_suffix(SESSIONS_PATH.suffix + f".{os.getpid()}.tmp")
            with open(tmp, "w", encoding="utf-8") as fh:
                fh.write(payload)
                fh.flush()
                os.fsync(fh.fileno())
        os.replace(tmp, SESSIONS_PATH)
    except Exception as exc:  # noqa: BLE001
        SESSIONS_WARNING = f"session persist failed: {exc}"
    finally:
        if tmp is not None:
            try:
                tmp.unlink()
            except OSError:
                pass


def _load_sessions():
    """Load sessions; back up and report a corrupt file instead of dropping it."""
    global SESSIONS_WARNING
    try:
        raw_text = SESSIONS_PATH.read_text(encoding="utf-8")
    except FileNotFoundError:
        return
    except OSError as exc:
        SESSIONS_WARNING = f"session load failed: {exc}"
        return
    try:
        raw = json.loads(raw_text)
    except (ValueError, UnicodeDecodeError) as exc:
        # Preserve the corrupt file for recovery; do not silently start empty.
        try:
            backup = SESSIONS_PATH.with_suffix(SESSIONS_PATH.suffix + ".bak")
            backup.write_text(raw_text, encoding="utf-8")
        except OSError:
            pass
        SESSIONS_WARNING = f"session file corrupt; backed up; starting empty: {exc}"
        return
    if not isinstance(raw, list):
        SESSIONS_WARNING = "session file corrupt (not a list); starting empty"
        return
    with SESSIONS_LOCK:
        for session in raw:
            if isinstance(session, dict) and session.get("id"):
                SESSIONS[session["id"]] = _cap_session(session)


# ---------------------------------------------------------------------------
# LLM endpoint helpers
# ---------------------------------------------------------------------------

# ---------------------------------------------------------------------------
# Context accounting + local completion helpers
# ---------------------------------------------------------------------------

def count_llm_tokens(text: str, base_url: str, api_key: str = "local") -> tuple[int, bool]:
    """Use llama.cpp's tokenizer when available; otherwise return a labelled estimate."""
    root_url, _ = normalize_endpoint(base_url)
    try:
        request = urllib.request.Request(
            root_url + "/tokenize",
            data=json.dumps({"content": text}).encode("utf-8"),
            headers={"Content-Type": "application/json", "Authorization": f"Bearer {api_key}"},
        )
        with urllib.request.urlopen(request, timeout=5) as response:
            data = json.loads(response.read().decode("utf-8"))
        tokens = data.get("tokens")
        if isinstance(tokens, list):
            return len(tokens), True
        if isinstance(tokens, int):
            return tokens, True
    except Exception:
        pass
    return max(0, (len(text) + 3) // 4), False


def local_completion(messages: list, base_url: str, model: str, api_key: str,
                     temperature: float = 0.1, max_tokens: int | None = None) -> str:
    """Make one non-streaming OpenAI-compatible local chat completion."""
    _, api_url = normalize_endpoint(base_url)
    body = {"model": model, "messages": messages, "temperature": temperature}
    if max_tokens is not None:
        body["max_tokens"] = max_tokens
    request = urllib.request.Request(
        api_url + "/chat/completions",
        data=json.dumps(body, ensure_ascii=False).encode("utf-8"),
        headers={"Content-Type": "application/json", "Authorization": f"Bearer {api_key}"},
    )
    with urllib.request.urlopen(request, timeout=300) as response:
        data = json.loads(response.read().decode("utf-8"))
    answer = data["choices"][0]["message"]["content"].strip()
    if not answer:
        raise ValueError("LLM returned an empty answer")
    return answer


def history_to_text(messages: list) -> str:
    """Serialize conversation content without counting appended source metadata."""
    lines = []
    for message in messages:
        if not isinstance(message, dict):
            continue
        role = str(message.get("role") or "unknown")
        content = str(message.get("content") or "").strip()
        if content:
            lines.append(f"{role}: {content}")
    return "\n\n".join(lines)


def normalize_endpoint(base_url: str) -> tuple[str, str]:
    """Return (server_root_url, openai_v1_base_url) from user-supplied llama.cpp URL."""
    cleaned = base_url.strip().rstrip("/")
    if cleaned.endswith("/v1"):
        return cleaned[:-3], cleaned
    return cleaned, f"{cleaned}/v1"


_DISCOVER_LLM_CACHE = {}  # (base_url, api_key) -> (timestamp, info)
_DISCOVER_LLM_TTL = float(os.environ.get("DATA_CRUNCHER_DISCOVER_TTL", "5"))


_CSRF_TOKEN = secrets.token_urlsafe(32)

def _catch_rejected(fn):
    def wrapper(self, *a, **k):
        try:
            return fn(self, *a, **k)
        except _RequestRejected as exc:
            self.send_json(exc.code, {"error": exc.message, "code": exc.code})
            return None
    wrapper.__name__ = fn.__name__
    return wrapper


class _RequestRejected(Exception):
    def __init__(self, code=403, message="request rejected"):
        self.code = code
        self.message = message
        super().__init__(message)


_HTTP_STATUS = {400: "bad request", 403: "forbidden", 404: "not found", 405: "method not allowed",
                413: "payload too large", 415: "unsupported media type", 500: "internal error", 502: "bad gateway"}

_ALLOWED_METHODS = {}

_SECURITY_HEADERS = {
    "X-Content-Type-Options": "nosniff",
    "Referrer-Policy": "no-referrer",
    "Content-Security-Policy": "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'",
}

# strict archive document-name validation (no path traversal)
_DOC_NAME_RE = re.compile(r"^[^/\\\x00]+$")


def _validate_doc_name(name) -> str:
    if not isinstance(name, str) or not name or name in (".", ".."):
        raise ValueError("Invalid archive selection")
    if not _DOC_NAME_RE.match(name) or name.startswith("."):
        raise ValueError("Invalid archive selection")
    # reject any traversal in any path component
    if any(part in ("..",) for part in re.split(r"[/\\]+", name)):
        raise ValueError("Invalid archive selection")
    return name


def _token_injection() -> str:
    """Inject CSRF token + a fetch wrapper that attaches X-DC-Token (task 077)."""
    token_json = json.dumps(_CSRF_TOKEN)
    return (
        "<script>(function(){"
        "var T=" + token_json + ";window.DC_TOKEN=T;"
        "var _fetch=window.fetch.bind(window);"
        "window.fetch=function(url,opts){opts=opts||{};"
        "var m=(opts.method||'GET').toUpperCase();"
        "if(m!=='GET'&&m!=='HEAD'&&m!=='OPTIONS'){"
        "opts.headers=new Headers(opts.headers||{});opts.headers.set('X-DC-Token',T);}"
        "return _fetch(url,opts);};})();</script>"
    )


def _is_loopback_origin(origin: str, host: str) -> bool:
    """Accept same-origin loopback; reject any foreign Origin."""
    if not origin:
        return True
    from urllib.parse import urlparse as _urlparse
    parsed = _urlparse(origin)
    if parsed.scheme not in ("http", "https"):
        return False
    origin_host = (parsed.hostname or "").lower()
    if origin_host in ("localhost", "127.0.0.1", "::1"):
        return True
    # same host as the request
    return bool(host) and origin_host == (host.split(":")[0].lower())


def discover_llm_info(base_url: str, api_key: str = "local", ttl: float = None, force: bool = False) -> dict:
    """Query llama.cpp /props and /v1/models to auto-discover model and sampling metadata.

    Task 076: short TTL cache keyed by (base_url, api_key) so a single UI
    refresh doesn't trigger redundant synchronous discovery calls.
    """
    ttl = _DISCOVER_LLM_TTL if ttl is None else ttl
    cache_key = (base_url or "", api_key or "")
    if not force:
        cached = _DISCOVER_LLM_CACHE.get(cache_key)
        if cached and (time.time() - cached[0]) < ttl:
            return dict(cached[1])
    info = _discover_llm_info_uncached(base_url, api_key)
    _DISCOVER_LLM_CACHE[cache_key] = (time.time(), dict(info))
    return info


def _discover_llm_info_uncached(base_url: str, api_key: str = "local") -> dict:
    root_url, api_url = normalize_endpoint(base_url)
    info = {
        "reachable": False,
        "base_url": api_url,
        "server_url": root_url,
        "model": None,
        "n_ctx": None,
        "temperature": None,
        "top_k": None,
        "top_p": None,
        "min_p": None,
        "repeat_penalty": None,
        "ftype": None,
        "n_params": None,
        "total_slots": None,
    }
    headers = {"Authorization": f"Bearer {api_key}"} if api_key else {}

    def _get_json(url: str):
        req = urllib.request.Request(url, headers=headers)
        with urllib.request.urlopen(req, timeout=3) as resp:
            return json.loads(resp.read().decode("utf-8"))

    try:
        props = _get_json(f"{root_url}/props")
        info["reachable"] = True
        info["model"] = props.get("model_alias") or info["model"]
        info["ftype"] = props.get("model_ftype")
        info["total_slots"] = props.get("total_slots")
        dgs = props.get("default_generation_settings") or {}
        info["n_ctx"] = dgs.get("n_ctx")
        params = dgs.get("params") or {}
        for key in ("temperature", "top_k", "top_p", "min_p", "repeat_penalty"):
            if key in params:
                info[key] = params[key]
    except Exception:
        pass

    try:
        models = _get_json(f"{api_url}/models")
        info["reachable"] = True
        data = models.get("data") or []
        if data:
            first = data[0]
            info["model"] = info["model"] or first.get("id")
            meta = first.get("meta") or {}
            info["n_ctx"] = info["n_ctx"] or meta.get("n_ctx")
            info["ftype"] = info["ftype"] or meta.get("ftype")
            info["n_params"] = meta.get("n_params")
    except Exception:
        pass

    return info


def load_settings():
    settings = {
        "base_url": normalize_endpoint(os.environ.get("DATA_CRUNCHER_LLM_BASE_URL", "http://localhost:8080/v1"))[1],
        "model": os.environ.get("DATA_CRUNCHER_LLM_MODEL", "granite"),
        "persona": "default",
        "api_key": os.environ.get("DATA_CRUNCHER_LLM_API_KEY", "local"),
    }
    try:
        stored = json.loads(SETTINGS_PATH.read_text(encoding="utf-8"))
        for key in ("base_url", "model", "persona"):
            if key in stored and stored[key]:
                settings[key] = stored[key]
        settings["base_url"] = normalize_endpoint(settings["base_url"])[1]
    except (OSError, json.JSONDecodeError):
        pass
    return settings


SETTINGS = load_settings()


# ---------------------------------------------------------------------------
# Job helpers
# ---------------------------------------------------------------------------

CHAT_DISABLED_WHILE_WORKING = (
    "Chat is disabled while a PDF is still being summarized or processed. "
    "Please wait for document processing and LLM summarization to finish."
)

CHAT_DISABLED_SUMMARY_TOO_BIG = (
    "Chat is disabled: the document summary is too large for the available context window. "
    "No useful chat is possible with this model's context size."
)


def summary_too_big_for_chat(safe_docs: list, chat) -> bool:
    """task 012: `_Summary.md` + system + reserve exceeds available context => chat disabled."""
    try:
        from chat.budget import chat_disabled
        # task 0104: read through the same resolver chat uses, so a compressed
        # entry (payload.lzma + manifest.json) is gated on the text chat actually
        # answers from instead of an empty plain-directory read.
        summ = [chat._summary_md(name) for name in safe_docs]
        summary_text = "\n\n".join(summ)
        if not summary_text.strip():
            return False
        n_ctx = discover_llm_info(SETTINGS["base_url"], SETTINGS["api_key"]).get("n_ctx")
        return not chat_disabled(summary_text, "Answer only from supplied document.", chat.base_url, chat.api_key, n_ctx=n_ctx).fits
    except Exception:
        return False


def _job_affected_docs(job) -> set:
    names = set()
    for key in ("names", "files", "doc_names"):
        val = job.get(key)
        if isinstance(val, list):
            names.update(str(v) for v in val)
    if job.get("name"):
        names.add(str(job["name"]))
    return names


def summarization_active(doc_names=None) -> bool:
    """True while relevant upload/processing/summary work can still change chat evidence.

    Task 079: when `doc_names` is provided, scope gating to those documents (or
    to jobs that may write any archive, e.g. an upload not yet published) so an
    unrelated job on another document does not disable chat.
    """
    terminal = {"completed", "completed_with_warnings", "failed", "interrupted", "cancelled"}
    selected = {str(d) for d in doc_names} if doc_names else None
    with JOBS_LOCK:
        jobs = list(JOBS.values())
    for job in jobs:
        if job.get("status", "queued") in terminal:
            continue
        if job.get("job_id") in CANCELLED_JOBS:
            continue
        kind = job.get("kind", "")
        stage = str(job.get("stage") or "").casefold()
        affects = kind in {"summarize", "upload"} or "summar" in stage or job.get("summarize")
        if not affects:
            continue
        if selected is not None:
            affected = _job_affected_docs(job)
            # A summarize job on a known other document doesn't block; an
            # upload not yet published may create any archive, so be safe.
            if kind == "summarize" and affected and not (affected & selected):
                continue
        return True
    return False


def update_job(job_id, **changes):
    with JOBS_LOCK:
        if job_id in JOBS:
            JOBS[job_id].update(changes)
    _save_jobs()


def summarize_archive(archive_path: Path, settings: dict, progress_callback=None,
                      time_budget_seconds: float | None = None):
    import yaml
    summarize_dir = ROOT / "scripts" / "summarizing"
    if str(summarize_dir) not in sys.path:
        sys.path.insert(0, str(summarize_dir))
    from summarize import DocumentSummarizer

    map_data = yaml.safe_load((archive_path / "map.yaml").read_text(encoding="utf-8")) or {}
    chunks = []
    for chunk_path in sorted((archive_path / "chunks").glob("*.md")):
        content = chunk_path.read_text(encoding="utf-8")
        title = content.splitlines()[0].lstrip("# ").strip() if content else chunk_path.stem
        page_match = re.search(r"pages\s+(\d+)\s*[-–]\s*(\d+)", content[:500], re.I)
        start_pdf = int(page_match.group(1)) if page_match else None
        end_pdf = int(page_match.group(2)) if page_match else None
        printed_lookup = {
            item["pdf_page"]: item["printed_page"]
            for item in (map_data.get("page_numbering", {}) or {}).get("printed_page_map", [])
        }
        chunks.append({
            "name": chunk_path.name, "title": title, "content": content,
            "start_pdf_page": start_pdf, "end_pdf_page": end_pdf,
            "title_pdf_page": start_pdf,
            "title_printed_page": printed_lookup.get(start_pdf),
            "start_printed_page": printed_lookup.get(start_pdf), "end_printed_page": printed_lookup.get(end_pdf),
            "page_range": f"{start_pdf}-{end_pdf}" if start_pdf is not None and end_pdf is not None else "not available",
            "page_range_printed": None,
            "summary_scope": "generated summary of this chunk/section; not raw full text",
            "raw_text_available": True,
        })
    summarizer = DocumentSummarizer()
    summarizer.base_url = settings["base_url"].rstrip("/")
    summarizer.model = settings["model"]
    summarizer.api_key = settings["api_key"]
    checkpoint_dir = archive_path / ".summary-checkpoints"
    data = summarizer.generate_document_summary(
        chunks, map_data, progress_callback=progress_callback, checkpoint_dir=checkpoint_dir,
    )
    data["llm"].update({"provider": "OpenAI-compatible endpoint",
                        "base_url": summarizer.base_url, "model": summarizer.model})

    temporary = archive_path / f".summaries-{uuid.uuid4().hex}"
    try:
        summarizer.save_summaries(data, temporary)
        destination = archive_path / "summaries"
        previous = archive_path / f".summaries-old-{uuid.uuid4().hex}"
        if destination.exists():
            os.replace(destination, previous)
        try:
            os.replace(temporary, destination)
        except Exception:
            if previous.exists():
                os.replace(previous, destination)
            raise
        if previous.exists():
            shutil.rmtree(previous, ignore_errors=True)
    finally:
        if temporary.exists():
            shutil.rmtree(temporary, ignore_errors=True)
    return data


def run_job(job_id, paths, options):
    """Process documents: check duplicate SHA-256, archive, optionally summarize, then clean upload."""
    count = len(paths)
    errors = []
    file_failures = 0
    update_job(job_id, status="processing", progress=1, stage="Starting",
               detail=paths[0].name if paths else "")
    upload_dir = paths[0].parent if paths else None   # all files share the same upload_dir

    for index, path in enumerate(paths):
        update_job(job_id, status="processing", current_file=path.name, file_index=index + 1)

        def report(fraction, stage, detail=""):
            overall = (index + max(0.0, min(1.0, fraction))) / count
            update_job(job_id, progress=round(overall * 100, 1), stage=stage,
                       detail=detail, current_file=path.name)

        try:
            update_job(job_id, stage="Starting", detail=path.name)
            cruncher = DataCruncher(str(ROOT))

            # --- Duplicate detection before heavy processing ---
            try:
                checksum = cruncher.compute_checksum(path)
                existing = cruncher.find_archive_entry(checksum)
                if existing and cruncher._archive_entry_valid(existing):
                    update_job(job_id,
                               stage="Already in archive",
                               detail=f"Skipped (already archived as '{existing.name}')",
                               current_archive=existing.name,
                               already_archived=True,
                               progress=round(((index + 1) / count) * 100, 1),
                               completed_files=index + 1)
                    continue
            except Exception:
                pass   # if checksum fails, fall through to normal process

            result = cruncher.process_document(
                path, summarize=False, ocr=options.get("ocr"), progress_callback=report,
            )
            if result.get("status") not in {"processed", "cached"}:
                raise RuntimeError(result.get("message", "Document processing failed"))
            archive_path = Path(result["archive"])
            update_job(job_id, stage="Chunks ready", detail=archive_path.name,
                       current_archive=archive_path.name)
            if options.get("summarize", True) and not (archive_path / "summaries" / "summary.json").is_file():
                report(0.84, "Generating LLM summaries", path.name)
                try:
                    summarize_archive(archive_path, SETTINGS.copy(),
                                      progress_callback=lambda fraction, detail: report(
                                          0.84 + fraction * 0.14, "Generating LLM summaries", detail),
                                      time_budget_seconds=options.get("time_budget_seconds"))
                except Exception as exc:
                    errors.append({"file": path.name, "step": "summary",
                                   "message": f"Document is archived and chat-ready, but summaries failed: {exc}"})
                    update_job(job_id, errors=errors, stage="Summary unavailable",
                               detail=f"{path.name} is archived; LLM summary could not be completed")
            update_job(job_id, progress=round(((index + 1) / count) * 100, 1),
                       stage="Document ready", detail=archive_path.name,
                       completed_files=index + 1)
        except Exception as exc:
            file_failures += 1
            errors.append({"file": path.name, "message": str(exc)})
            update_job(job_id, stage="File failed", detail=f"{path.name}: {exc}",
                       errors=errors, completed_files=index + 1)

    status = "completed_with_warnings" if errors else "completed"
    update_job(job_id, status=status, progress=100,
               stage="Finished with warnings" if errors else "Finished",
               detail=f"{count - file_failures} of {count} documents archived and chat-ready",
               errors=errors)

    # Clean up upload dir after all files in this job are done
    if upload_dir and upload_dir.exists():
        try:
            shutil.rmtree(upload_dir, ignore_errors=True)
        except Exception:
            pass


def run_summary_job(job_id, archive_names, time_budget_seconds=None):
    if isinstance(archive_names, str):
        archive_names = [archive_names]
    count = max(1, len(archive_names))
    errors = []
    partial_summaries = []
    progress = 2  # percent; overall job progress while generating summaries

    def _chapter_fields(detail: str) -> dict:
        m = re.match(r"Summarized (?:Restored )?section (\d+) of (\d+): (.+)", detail or "")
        if not m:
            return {}
        return {"chapter_index": int(m.group(1)), "chapter_total": int(m.group(2)),
                "chapter_title": m.group(3).strip()}

    update_job(job_id, status="processing", progress=progress, stage="Preparing LLM summaries",
               detail=archive_names[0] if archive_names else "")

    for index, archive_name in enumerate(archive_names):
        base_progress = index / count
        span = 1.0 / count
        # Task 079: honor cancellation requested at a stage boundary.
        if job_id in CANCELLED_JOBS:
            update_job(job_id, status="cancelled", stage="Cancelled", detail="cancellation requested")
            CANCELLED_JOBS.discard(job_id)
            return
        try:
            archive_path = ROOT / "archive" / archive_name
            if not DataCruncher(str(ROOT))._archive_entry_valid(archive_path):
                raise ValueError("Archive failed its integrity check")
            update_job(job_id, status="processing",
                       progress=round((base_progress + 0.05 * span) * 100, 1),
                       stage="Generating LLM summaries", detail=archive_name)

            def on_progress(fraction, detail, b=base_progress, s=span):
                nonlocal progress
                progress = (b + (0.05 + fraction * 0.90) * s) * 100
                update_job(job_id,
                           status="processing",
                           progress=round(progress, 1),
                           stage="Generating LLM summaries",
                           detail=detail,
                           **_chapter_fields(detail))

            summary_data = summarize_archive(archive_path, SETTINGS.copy(), progress_callback=on_progress,
                                             time_budget_seconds=time_budget_seconds)
            partial = bool(summary_data.get("partial"))
            failed_sections = summary_data.get("failed_sections") or []
            completed_sections = summary_data.get("completed_sections", 0)
            total_sections = summary_data.get("total_sections", 0)
            stopped_reason = summary_data.get("stopped_reason")
            if partial or failed_sections:
                partial_summaries.append({
                    "file": archive_name,
                    "completed_sections": completed_sections,
                    "total_sections": total_sections,
                    "failed_sections": len(failed_sections),
                    "stopped_reason": stopped_reason,
                })
                detail = (f"{archive_name}: partial summary "
                          f"({completed_sections} of {total_sections} sections completed)")
                if stopped_reason:
                    detail += f" ({stopped_reason})"
                if failed_sections:
                    detail += f", {len(failed_sections)} failed section(s)"
                update_job(job_id, status="processing",
                           progress=round((base_progress + 0.95) * 100, 1),
                           stage="Summaries partial", detail=detail)
            else:
                update_job(job_id, status="processing",
                           progress=round((base_progress + 0.95) * 100, 1),
                           stage="Summaries ready", detail=archive_name)
        except Exception as exc:
            errors.append({"file": archive_name, "step": "summary", "message": f"Summaries failed: {exc}"})
            update_job(job_id, stage="Summaries unavailable", detail=f"{archive_name}: {exc}")

    partial_count = len(partial_summaries)
    status = "completed_with_warnings" if (errors or partial_count) else "completed"
    if errors or partial_count:
        parts = []
        if errors:
            parts.append(f"Summaries failed for {len(errors)} of {count} document(s)")
        if partial_count:
            parts.append(f"{partial_count} document(s) partial")
        update_job(job_id,
                   status=status,
                   progress=round(progress, 1),
                   stage="Summaries finished with warnings",
                   detail="; ".join(parts),
                   errors=errors,
                   partial_summaries=partial_summaries)
    else:
        update_job(job_id, status=status, progress=100,
                   stage="Summaries ready", detail=f"Summaries ready for all {count} document(s)")


# ---------------------------------------------------------------------------
# HTML / JS page (single-file SPA)
# ---------------------------------------------------------------------------

PAGE = (Path(__file__).resolve().parent / "templates" / "page.html").read_text(encoding="utf-8")

# Task 061: the browser's history window is driven by the same constant as the
# LLM payload truncation, so the UI and the model always see the same messages.
PAGE = PAGE.replace("__CHAT_HISTORY_LIMIT__", str(CHAT_HISTORY_LIMIT))


# ---------------------------------------------------------------------------
# ── Focused document helpers (task 060; implementations in web_docs.py) ────
# Thin wrappers keep the historical webserver-level API used by tests.
from web_docs import (
    DOCS_CACHE_TTL,
    DocumentsCache,
    archive_dir_fingerprint as _archive_dir_fingerprint,
    apply_content_dedup as _apply_content_dedup,
    canonical_archive_name as _canonical_archive_name,
    cross_document_search as _search_documents,
)
from processing.crunch import is_live_archive_dir as _is_live_archive_dir, parse_cksum as _parse_cksum

_docs_cache = DocumentsCache()


def _get_cached_documents(fingerprint: str):
    return _docs_cache.get(fingerprint)


def _set_cached_documents(data, fingerprint: str):
    _docs_cache.set(data, fingerprint)


def _canonical_doc_names(names, archive_dir=None):
    """Map every selected name to its canonical live archive, de-duplicated."""
    archive_dir = archive_dir or (ROOT / "archive")
    result = []
    for name in names:
        _validate_doc_name(name)
        canonical = _canonical_archive_name(archive_dir, name)
        if canonical not in result:
            result.append(canonical)
    return result


def _validated_docs(raw_docs, empty_message: str = "Select at least one document",
                    allow_empty: bool = False):
    """Canonical archive selections that pass integrity checks (task 0104).

    Four handlers repeated this block verbatim. Sharing it means the summarise,
    context-estimate, chat and chat-mode endpoints validate selections
    identically — one place to change when the archive layout moves.

    `allow_empty` keeps task 076's behaviour on `/api/context-estimate`, where an
    empty selection is a well-formed zeroed response rather than a 400.
    """
    if not isinstance(raw_docs, list):
        raise ValueError(empty_message)
    if not raw_docs and not allow_empty:
        raise ValueError(empty_message)
    dc = DataCruncher(str(ROOT))
    safe_docs = []
    for name in _canonical_doc_names(raw_docs, dc.archive_dir):
        if not isinstance(name, str) or Path(name).name != name:
            raise ValueError("Invalid archive selection")
        if not dc._archive_entry_valid(dc.archive_dir / name):
            raise ValueError(f"Archive is missing or failed integrity checks: {name}")
        safe_docs.append(name)
    return dc, safe_docs


def _clear_cached_documents():
    _docs_cache.clear()


def cross_document_search(query: str, top_n: int = 10) -> dict:
    """Task 055: full-text search across all archived documents."""
    return _search_documents(query, top_n=top_n, archive_dir=ROOT / "archive")

# ---------------------------------------------------------------------------

class Handler(BaseHTTPRequestHandler):
    rbufsize = -1
    timeout = 30
    """HTTP entry-point handler.

    Task 060: handlers are grouped into clearly-sectioned blocks — GET routing,
    POST/PATCH/DELETE routing, upload/summarization, context estimation, and chat.
    Cross-cutting document helpers live in ``web_docs.py`` and the page template
    in ``templates/page.html``.
    """

    server_version = "DataCruncherLocal/1.0"
    # Task 0110: HTTP/1.1 keeps connections alive. Every non-SSE response here
    # carries Content-Length (send_json/send_error/page/HEAD), and SSE responses
    # close the connection explicitly, so framing stays correct.
    protocol_version = "HTTP/1.1"

    def handle(self):
        """Keep-alive request loop; idle/stalled connections close quietly.

        With protocol_version HTTP/1.1 an idle connection hits the 30 s socket
        timeout inside ``readline``; without this override that surfaces as a
        thread traceback per idle client (task 080 + 0110).
        """
        self.close_connection = True
        try:
            self.handle_one_request()
            while not self.close_connection:
                self.handle_one_request()
        except OSError:  # includes TimeoutError (socket.timeout), broken/reset pipes
            self.close_connection = True

    def log_message(self, fmt, *args):
        message = fmt % args
        if os.environ.get("DATA_CRUNCHER_WEB_VERBOSE", "").lower() in {"1", "true", "yes"}:
            print(f"[web] {self.address_string()} {message}")
            return
        # Minimal mode: hide routine 2xx/3xx traffic; retain actual HTTP errors.
        try:
            status = int(args[-1]) if args else 200
        except (TypeError, ValueError):
            status = 200
        if status >= 400:
            request = args[0] if args else message
            print(f"[web] {request} {status}")

    def send_json(self, status, value):
        body = json.dumps(value, ensure_ascii=False).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        for header, val in _SECURITY_HEADERS.items():
            self.send_header(header, val)
        self.end_headers()
        self.wfile.write(body)

    def send_error(self, code, message=None, explain=None):  # noqa: A003
        """Uniform JSON error shape + security headers; 405 gets an Allow hint."""
        payload = {"error": message or _HTTP_STATUS.get(code, "error"), "code": code}
        body = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        allow = _ALLOWED_METHODS.get(urlparse(getattr(self, "path", "") or "").path)
        if code == 405:
            self.send_header("Allow", ", ".join(sorted(allow or {"GET"})))
        for header, val in _SECURITY_HEADERS.items():
            self.send_header(header, val)
        self.end_headers()
        try:
            self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError):
            pass

    def _require_safe_request(self):
        """CSRF token + Origin check for every state-changing endpoint (task 077)."""
        method = (getattr(self, "command", "") or "").upper()
        if method in ("GET", "HEAD", "OPTIONS"):
            return
        headers = self.headers or {}
        origin = headers.get("Origin", "") if hasattr(headers, "get") else ""
        host = headers.get("Host", "") if hasattr(headers, "get") else ""
        if not _is_loopback_origin(origin, host):
            raise _RequestRejected(403, "foreign origin rejected")
        token = headers.get("X-DC-Token", "") if hasattr(headers, "get") else ""
        if token != _CSRF_TOKEN:
            raise _RequestRejected(403, "missing or invalid X-DC-Token")

    def read_json(self):
        # Defensive Content-Length parsing: reject negative / non-numeric / >1MB.
        raw_length = self.headers.get("Content-Length", "0")
        try:
            length = int(raw_length)
        except (TypeError, ValueError):
            raise _RequestRejected(400, "invalid Content-Length") from None
        if length < 0:
            raise _RequestRejected(400, "negative Content-Length")
        if length > 1024 * 1024:
            raise _RequestRejected(413, "request body too large")
        content_type = (self.headers.get("Content-Type", "") or "").split(";")[0].strip().lower()
        if content_type != "application/json":
            raise _RequestRejected(415, "Content-Type must be application/json")
        try:
            return json.loads(self.rfile.read(length).decode("utf-8"))
        except (ValueError, UnicodeDecodeError) as exc:
            raise ValueError(f"invalid JSON body: {exc}") from exc

    # ── GET routing: page, documents/search/settings/jobs/sessions (task 060) ──
    def do_GET(self):
        parsed = urlparse(self.path)
        path = parsed.path
        query = parsed.query

        if path == "/":
            import time as _t
            injected = _token_injection()
            body = (PAGE + "\n<!-- v=" + str(int(_t.time())) + " -->" + injected).encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-cache, no-store, must-revalidate")
            self.send_header("Pragma", "no-cache")
            self.end_headers()
            self.wfile.write(body)

        elif path == "/api/documents":
            # Task 035: serve the cached listing when the archive directory is
            # unchanged (fingerprint match). `?refresh=1` forces a recompute.
            fingerprint = _archive_dir_fingerprint(ROOT / "archive")
            refresh = "refresh=1" in query
            cached = None if refresh else _get_cached_documents(fingerprint)
            if cached is not None:
                # Task 034: filtering applied per-request over the cached full listing.
                # Superseded versions are hidden by default; an explicit
                # `?show_all=1` opt-in is required to see historical copies.
                hide_superseded = "hide_superseded=1" in query or "show_all=0" in query
                shown = [d for d in cached if not d.get("superseded")] if hide_superseded else cached
                shown = sorted(shown, key=lambda item: item["document"].casefold())
                self.send_json(200, {"documents": shown, "count": len(shown)})
                return
            start = time.time()
            dc = DataCruncher(str(ROOT))
            by_checksum = {}
            for entry in (sorted(dc.archive_dir.iterdir()) if dc.archive_dir.exists() else []):
                if _is_live_archive_dir(entry):
                    try:
                        import re
                        map_text = (entry / "map.yaml").read_text(encoding="utf-8")
                        doc_match = re.match(r"^\s*document:\s*(.+)", map_text, re.MULTILINE)
                        doc_name = doc_match.group(1).strip() if doc_match else entry.name
                        parsed_cksum = _parse_cksum(entry / "cksum")
                        if not parsed_cksum:
                            continue
                        checksum, recorded_name = parsed_cksum
                        item = {
                            "name": entry.name,
                            "document": doc_name,
                            "chunks": len(list((entry / "chunks").glob("*.md"))),
                            "has_summary": (entry / "summaries" / "summary.json").is_file(),
                            "_version": (entry.name.rsplit("_forced_", 1)[1] if "_forced_" in entry.name else ""),
                            "legacy_cksum": not recorded_name.startswith("original."),
                        }
                        rank = (item["has_summary"], item["_version"])
                        prev = by_checksum.get(checksum)
                        if prev is None or rank > (prev["has_summary"], prev["_version"]):
                            by_checksum[checksum] = item
                    except Exception:
                        continue
            docs = sorted(by_checksum.values(), key=lambda item: item["document"].casefold())
            for item in docs:
                item.pop("_version", None)
            # Task 034: content-level dedup — group by content fingerprint and mark
            # the canonical (most complete) version plus superseded/alias versions.
            for item in docs:
                try:
                    item["content_fingerprint"] = dc.compute_content_fingerprint(
                        dc.archive_dir / item["name"])
                except Exception:
                    item["content_fingerprint"] = None
            _apply_content_dedup(docs)
            elapsed = time.time() - start
            # Cache stores the full (unfiltered) listing; filtering is per-request.
            _set_cached_documents(docs, fingerprint)
            hide_superseded = "hide_superseded=1" in query or "show_all=0" in query
            shown = [d for d in docs if not d.get("superseded")] if hide_superseded else docs
            shown = sorted(shown, key=lambda item: item["document"].casefold())
            result = {"documents": shown, "count": len(shown), "elapsed_seconds": round(elapsed, 2)}
            self.send_json(200, result)

        elif path == "/api/search":
            # Task 055: cross-document full-text search across all archived chunks.
            params = parse_qs(query)
            raw_q = (params.get("q") or [""])[0].strip()
            if not raw_q:
                self.send_json(400, {"error": "Missing q parameter"})
                return
            try:
                top_n = int((params.get("top") or ["10"])[0])
            except ValueError:
                top_n = 10
            top_n = max(1, min(20, top_n))
            result = cross_document_search(raw_q, top_n=top_n)
            self.send_json(200, result)

        elif path == "/api/upload-check":
            # Quick SHA-256 duplicate detection before the client uploads
            sha = ""
            for part in query.split("&"):
                if part.startswith("sha256="):
                    sha = part[7:].strip().lower()
            if not sha or len(sha) != 64 or not all(c in "0123456789abcdef" for c in sha):
                self.send_json(400, {"error": "Invalid sha256 parameter"})
                return
            dc = DataCruncher(str(ROOT))
            existing = dc.find_archive_entry(sha)
            if existing and dc._archive_entry_valid(existing):
                self.send_json(200, {"exists": True, "archive_name": existing.name})
            else:
                self.send_json(200, {"exists": False})

        elif path == "/api/settings":
            # Task 077: read-only; never overwrite stored model on a GET.
            info = discover_llm_info(SETTINGS["base_url"], SETTINGS["api_key"])
            self.send_json(200, {
                "base_url": SETTINGS["base_url"],
                "model": SETTINGS["model"],
                "suggested_model": info.get("model"),
                "persona": SETTINGS.get("persona", "default"),
                "personas": [{"id": pid, "label": label} for pid, label in PERSONAS],
                "api_key_set": bool(SETTINGS["api_key"]),
                "llm_info": info,
                "sessions_warning": SESSIONS_WARNING,
                "jobs_warning": JOBS_WARNING,
            })

        elif path == "/api/llm-info":
            # Task 077: read-only.
            info = discover_llm_info(SETTINGS["base_url"], SETTINGS["api_key"])
            info = dict(info)
            info["suggested_model"] = info.get("model")
            self.send_json(200, info)

        elif path == "/api/jobs":
            with JOBS_LOCK:
                jobs = list(JOBS.values())
            self.send_json(200, {"jobs": jobs})

        elif path.startswith("/api/jobs/"):
            job_id = path.rsplit("/", 1)[-1]
            with JOBS_LOCK:
                job = JOBS.get(job_id)
            self.send_json(200, job) if job else self.send_json(404, {"error": "Job not found"})

        elif path == "/api/sessions":
            with SESSIONS_LOCK:
                sess_list = list(SESSIONS.values())
            self.send_json(200, {"sessions": sess_list})

        elif path.startswith("/api/sessions/") and path.endswith("/export"):
            sid = path.split("/api/sessions/", 1)[1].rsplit("/export", 1)[0].strip("/")
            with SESSIONS_LOCK:
                sess = SESSIONS.get(sid)
            if not sess:
                self.send_json(404, {"error": "Session not found"}); return
            self.send_json(200, {"session": sess}); return
        elif path.startswith("/api/sessions/") and not path.endswith("/messages"):
            sid = path.split("/api/sessions/", 1)[1].strip("/")
            with SESSIONS_LOCK:
                sess = SESSIONS.get(sid)
            if sess:
                self.send_json(200, sess)
            else:
                self.send_json(404, {"error": "Session not found"})

        else:
            self.send_json(404, {"error": "Not found"})

    # ── POST routing: settings/upload/summarize/jobs/chat/sessions (task 060) ──
    @_catch_rejected
    def do_POST(self):
        self._require_safe_request()
        path = urlparse(self.path).path

        if path == "/api/sessions/import":
            try:
                data = self.read_json()
                session = data.get("session") if isinstance(data, dict) else None
                if not isinstance(session, dict) or not session.get("id"):
                    raise ValueError("session with id required")
                if not isinstance(session.get("messages", []), list):
                    raise ValueError("session.messages must be a list")
                with SESSIONS_LOCK:
                    sid = str(session["id"])
                    session["id"] = sid
                    SESSIONS[sid] = session
                _save_sessions()
                self.send_json(200, {"imported": True, "session": session}); return
            except (ValueError, json.JSONDecodeError) as exc:
                self.send_json(400, {"error": str(exc)}); return

        if path == "/api/settings":
            try:
                values = self.read_json()
                raw_url = str(values.get("base_url", "")).strip()
                if not raw_url.startswith(("http://", "https://")):
                    raise ValueError("Enter a valid HTTP(S) llama.cpp endpoint URL")
                _, base_url = normalize_endpoint(raw_url)
                persona = str(values.get("persona", SETTINGS.get("persona", "default"))).strip().lower()
                if persona not in {pid for pid, _ in PERSONAS}:
                    persona = "default"
                info = discover_llm_info(base_url, SETTINGS.get("api_key", "local"))
                model = str(values.get("model") or info.get("model") or SETTINGS.get("model") or "granite").strip()
                SETTINGS["base_url"] = base_url
                SETTINGS["model"] = model
                SETTINGS["persona"] = persona
                if "api_key" in values:
                    SETTINGS["api_key"] = str(values["api_key"])
                SETTINGS_PATH.parent.mkdir(parents=True, exist_ok=True)
                SETTINGS_PATH.write_text(
                    json.dumps({"base_url": base_url, "model": model, "persona": persona}, indent=2),
                    encoding="utf-8",
                )
                self.send_json(200, {"saved": True, "base_url": base_url, "model": model,
                                     "persona": persona, "llm_info": info})
            except (ValueError, json.JSONDecodeError) as exc:
                self.send_json(400, {"error": str(exc)})

        elif path == "/api/upload":
            self.handle_upload()

        elif path == "/api/summarize":
            self.handle_summarize()

        elif path == "/api/jobs/clear":
            self.handle_clear_jobs()

        elif path == "/api/chat":
            self.handle_chat()

        elif path == "/api/chat-mode":
            self.handle_chat_mode()

        elif path == "/api/context-estimate":
            self.handle_context_estimate()

        elif path == "/api/chat/compact":
            self.handle_chat_compact()

        elif path == "/api/chat/stream":
            self.handle_chat_stream()

        elif path == "/api/sessions":
            try:
                data = self.read_json()
                sid = uuid.uuid4().hex
                sess = {
                    "id": sid,
                    "name": str(data.get("name", "New chat"))[:100],
                    "created_at": time.time(),
                    "messages": [],
                    "selected_docs": list(data.get("selected_docs") or []),
                    "persona": str(data.get("persona") or "default"),
                    "pinned": False,
                }
                with SESSIONS_LOCK:
                    SESSIONS[sid] = sess
                _save_sessions()
                self.send_json(201, sess)
            except (ValueError, json.JSONDecodeError) as exc:
                self.send_json(400, {"error": str(exc)})

        elif path.startswith("/api/sessions/") and path.endswith("/messages"):
            # Append a user+assistant message pair to a session
            sid = path.split("/api/sessions/", 1)[1].split("/messages")[0].strip("/")
            try:
                data = self.read_json()
                user_text = str(data.get("user", "")).strip()
                assistant_text = str(data.get("assistant", "")).strip()
                sources = data.get("sources") or []
                with SESSIONS_LOCK:
                    if sid not in SESSIONS:
                        raise ValueError("Session not found")
                    sess = SESSIONS[sid]
                    if user_text:
                        sess["messages"].append({"role": "user", "content": user_text})
                    if assistant_text:
                        sess["messages"].append({"role": "assistant", "content": assistant_text, "sources": sources})
                _save_sessions()
                self.send_json(200, {"ok": True})
            except (ValueError, json.JSONDecodeError) as exc:
                self.send_json(400, {"error": str(exc)})

        else:
            self.send_json(404, {"error": "Not found"})

    # ── PATCH/DELETE routing: session updates and deletion (task 060) ──
    @_catch_rejected
    def do_PATCH(self):
        self._require_safe_request()
        path = urlparse(self.path).path
        if path.startswith("/api/sessions/"):
            sid = path.split("/api/sessions/", 1)[1].strip("/")
            try:
                data = self.read_json()
                with SESSIONS_LOCK:
                    if sid not in SESSIONS:
                        self.send_json(404, {"error": "Session not found"})
                        return
                    sess = SESSIONS[sid]
                    if "name" in data:
                        sess["name"] = str(data["name"])[:100]
                    if "selected_docs" in data:
                        sess["selected_docs"] = list(data["selected_docs"])
                    if "persona" in data:
                        sess["persona"] = str(data["persona"])
                    if "pinned" in data:
                        sess["pinned"] = bool(data["pinned"])
                _save_sessions()
                self.send_json(200, sess)
            except (ValueError, json.JSONDecodeError) as exc:
                self.send_json(400, {"error": str(exc)})
        else:
            self.send_json(404, {"error": "Not found"})

    def do_PUT(self):
        self.send_error(405, "Method Not Allowed")

    def do_HEAD(self):
        self.send_response(200)
        self.send_header("Content-Length", "0")
        self.end_headers()

    @_catch_rejected
    def do_DELETE(self):
        self._require_safe_request()
        path = urlparse(self.path).path
        if path == "/api/sessions":
            with SESSIONS_LOCK:
                SESSIONS.clear()
            _save_sessions()
            self.send_json(200, {"deleted": True})
        elif path.startswith("/api/sessions/"):
            sid = path.split("/api/sessions/", 1)[1].strip("/")
            with SESSIONS_LOCK:
                removed = SESSIONS.pop(sid, None)
            _save_sessions()
            if removed:
                self.send_json(200, {"deleted": True})
            else:
                self.send_json(404, {"error": "Session not found"})
        else:
            self.send_json(404, {"error": "Not found"})

    # ── Upload + summarization handlers (task 060) ──
    def _stream_to_temp(self, length: int, header: bytes = b"") -> str:
        """Stream `length` body bytes to a temp file in bounded chunks; returns path."""
        import tempfile
        fd, tmp_name = tempfile.mkstemp(prefix=".upload-", suffix=".tmp")
        remaining = length
        try:
            with __import__("os").fdopen(fd, "wb") as out:
                if header:
                    out.write(header)
                while remaining > 0:
                    block = self.rfile.read(min(1024 * 1024, remaining))
                    if not block:
                        break
                    out.write(block)
                    remaining -= len(block)
        except Exception:
            try:
                __import__("os").unlink(tmp_name)
            except OSError:
                pass
            raise
        return tmp_name

    def handle_upload(self):
        try:
            raw_length = self.headers.get("Content-Length", "0")
            try:
                length = int(raw_length)
            except (TypeError, ValueError):
                raise ValueError("invalid Content-Length") from None
            if length <= 0 or length > MAX_UPLOAD_BYTES:
                raise ValueError(f"Upload must be non-empty and no larger than {MAX_UPLOAD_BYTES} bytes")
            content_type = self.headers.get("Content-Type", "")
            if "multipart/form-data" not in content_type:
                raise ValueError("Expected a multi-file upload")
            # Task 080: stream the request body to a temp file in bounded chunks
            # (never buffer the whole upload in memory), then parse from disk.
            if not _UPLOAD_SEMAPHORE.acquire(blocking=False):
                self.send_json(503, {"error": "too many concurrent uploads", "code": 503})
                return
            try:
                header = f"Content-Type: {content_type}\r\nMIME-Version: 1.0\r\n\r\n".encode()
                body_tmp = self._stream_to_temp(length, header)
                with open(body_tmp, "rb") as stream:
                    message = BytesParser(policy=policy.default).parse(stream)
                try:
                    Path(body_tmp).unlink(missing_ok=True)
                except OSError:
                    pass
            finally:
                _UPLOAD_SEMAPHORE.release()
            files, options = [], {"summarize": True, "ocr": None}
            for part in message.iter_parts():
                name = part.get_param("name", header="content-disposition")
                if name in {"summarize", "ocr"}:
                    value = part.get_content().strip().lower()
                    if name == "summarize":
                        options[name] = value in {"true", "1", "on", "yes"}
                    else:
                        # None (absent/empty) = auto; true = force; false = disable.
                        options[name] = value in {"true", "1", "on", "yes"} if value else None
                elif name == "time_budget_seconds":
                    value = part.get_content().strip()
                    try:
                        options[name] = float(value) if value else None
                    except ValueError:
                        options[name] = None
                elif name == "files" and part.get_filename():
                    filename = Path(part.get_filename().replace("\\", "/")).name
                    suffix = Path(filename).suffix.lower()
                    payload = part.get_payload(decode=True) or b""
                    if suffix not in SUPPORTED:
                        raise ValueError(f"Unsupported file type: {filename}")
                    if not payload:
                        raise ValueError(f"Empty file: {filename}")
                    files.append((filename, payload))
            if not files:
                raise ValueError("Choose one or more documents to upload")
            job_id = uuid.uuid4().hex
            upload_dir = ROOT / "input" / "uploads" / job_id
            upload_dir.mkdir(parents=True, exist_ok=False)
            paths, used = [], set()
            for filename, payload in files:
                candidate = filename
                stem, suffix = Path(filename).stem, Path(filename).suffix
                serial = 2
                while candidate.casefold() in used or (upload_dir / candidate).exists():
                    candidate = f"{stem} ({serial}){suffix}"
                    serial += 1
                used.add(candidate.casefold())
                target = upload_dir / candidate
                target.write_bytes(payload)
                paths.append(target)
            with JOBS_LOCK:
                JOBS[job_id] = {"job_id": job_id, "status": "queued", "progress": 0,
                                "stage": "Queued", "detail": f"{len(paths)} documents queued",
                                "files": [p.name for p in paths], "errors": [], "completed_files": 0,
                                "kind": "upload", "summarize": options.get("summarize", True),
                                "paths": [str(p) for p in paths], "options": options}
            _save_jobs()
            PROCESS_POOL.submit(run_job, job_id, paths, options)
            self.send_json(202, {"job_id": job_id, "files": [p.name for p in paths]})
            # Task 035: invalidate documents cache after upload
            _clear_cached_documents()
        except (ValueError, OSError) as exc:
            self.send_json(400, {"error": str(exc)})

    def handle_summarize(self):
        try:
            data = self.read_json()
            raw_names = data.get("doc_names")
            if raw_names is None and data.get("doc_name"):
                raw_names = [data["doc_name"]]
            if not isinstance(raw_names, list) or not raw_names:
                raise ValueError("Select at least one document to summarize")
            names = []
            dc = DataCruncher(str(ROOT))
            for name in _canonical_doc_names(raw_names, dc.archive_dir):
                if not isinstance(name, str) or Path(name).name != name:
                    raise ValueError("Invalid archive selection")
                archive_path = ROOT / "archive" / name
                if not dc._archive_entry_valid(archive_path):
                    raise ValueError(f"Archive is missing or failed integrity checks: {name}")
                names.append(name)
            # Avoid duplicate summarize jobs for the same archive while one is still running.
            with JOBS_LOCK:
                existing_job = None
                for job in JOBS.values():
                    if job.get("kind") != "summarize":
                        continue
                    if job.get("status") not in {"queued", "processing"}:
                        continue
                    if set(job.get("files") or []) & set(names):
                        existing_job = job
                        break
            if existing_job:
                self.send_json(202, {"job_id": existing_job["job_id"], "already_running": True})
                return
            raw_budget = data.get("time_budget_seconds")
            try:
                time_budget_seconds = float(raw_budget) if raw_budget is not None else None
            except (TypeError, ValueError):
                time_budget_seconds = None
            job_id = uuid.uuid4().hex
            with JOBS_LOCK:
                JOBS[job_id] = {"job_id": job_id, "status": "queued", "progress": 0,
                                "stage": "Queued", "detail": f"Summaries for {len(names)} document(s)",
                                "files": names, "names": names, "errors": [], "kind": "summarize",
                                "resume_on_restart": bool(data.get("resume_on_restart", False)),
                                "time_budget_seconds": time_budget_seconds}
            _save_jobs()
            PROCESS_POOL.submit(run_summary_job, job_id, names, time_budget_seconds)
            self.send_json(202, {"job_id": job_id})
            # Task 035: invalidate documents cache after summarization
            _clear_cached_documents()
        except (ValueError, json.JSONDecodeError) as exc:
            self.send_json(400, {"error": str(exc)})

    def handle_clear_jobs(self):
        """Task 036: clear jobs.

        ``?scope=finished`` (default) removes completed/errored jobs;
        ``?scope=all`` removes every job.
        """
        try:
            query = urlparse(self.path).query
            scope = "finished"
            for part in query.split("&"):
                if part.startswith("scope="):
                    scope = part.split("=", 1)[1]
                    break
            if scope not in {"finished", "all"}:
                self.send_json(400, {"error": "scope must be 'finished' or 'all'"})
                return
            finished_statuses = {"completed", "completed_with_warnings", "failed", "interrupted"}
            with JOBS_LOCK:
                if scope == "finished":
                    cleared = [jid for jid, job in JOBS.items()
                               if job.get("status") in finished_statuses]
                else:
                    # Task 079: refuse scope=all while jobs are still active;
                    # don't clear state while workers may still be writing.
                    active = [jid for jid, job in JOBS.items()
                              if job.get("status", "queued") not in finished_statuses]
                    if active:
                        self.send_json(409, {"error": "active jobs exist", "active": active, "code": 409})
                        return
                    cleared = list(JOBS.keys())
                for jid in cleared:
                    del JOBS[jid]
        except (ValueError, OSError) as exc:
            self.send_json(400, {"error": str(exc)})
            return
        _save_jobs()
        self.send_json(200, {"cleared": len(cleared)})

    # ── Context estimation handler (task 060) ──
    def handle_context_estimate(self):
        """Estimate selected-document + current-request context against a 90% safe budget."""
        try:
            data = self.read_json()
            raw_docs = data.get("doc_names") or []
            if not isinstance(raw_docs, list):
                raise ValueError("doc_names must be a list")
            dc, safe_docs = _validated_docs(raw_docs, allow_empty=True)

            base_url = SETTINGS["base_url"]
            api_key = SETTINGS["api_key"]
            info = discover_llm_info(base_url, api_key)
            n_ctx_raw = info.get("n_ctx")
            try:
                n_ctx = int(n_ctx_raw) if n_ctx_raw is not None else None
            except (TypeError, ValueError):
                n_ctx = None

            evidence = ""
            payload_tokens = 0
            selection_tokens = 0
            exact_selection_tokens = True
            context_mode = "none"
            messages = []
            # Task 076: construct `chat` unconditionally; an empty selection is
            # a well-formed zeroed response, not a 502.
            chat = DocumentChat(dc.archive_dir)
            chat.base_url = base_url
            chat.model = SETTINGS["model"]
            chat.api_key = api_key
            if safe_docs:
                prepared = chat.prepare_question_payload(safe_docs, "", history=[])
                messages = prepared.get("messages") or []
                evidence = prepared.get("context_evidence") or ""
                context_mode = prepared.get("context_mode", "raw-chunk-fallback")
                selection_tokens, exact_selection_tokens = count_llm_tokens(evidence, base_url, api_key)
                payload_tokens, _ = count_llm_tokens(json.dumps(messages, ensure_ascii=False), base_url, api_key)

            safe_total = int(n_ctx * 0.9) if n_ctx else None
            output_reserve = max(256, min(4096, n_ctx // 20)) if n_ctx else 256
            over_budget = bool(safe_total is not None and selection_tokens > safe_total)
            projected_over_budget = bool(safe_total is not None and payload_tokens + output_reserve > safe_total)
            # Compute once and reuse (task 076).
            modes_available = chat.modes_available(safe_docs, n_ctx=n_ctx)
            summary_too_big = summary_too_big_for_chat(safe_docs, chat)
            self.send_json(200, {
                "doc_names": safe_docs,
                "context_mode": context_mode,
                "selection_tokens": selection_tokens,
                "payload_tokens": payload_tokens,
                "n_ctx": n_ctx,
                "safe_total": safe_total,
                "selection_budget": safe_total,
                "available_for_chat": max(0, safe_total - selection_tokens) if safe_total is not None else None,
                "output_reserve": output_reserve,
                "over_budget": over_budget,
                "projected_over_budget": projected_over_budget,
                "over": over_budget or projected_over_budget,
                "selection_percent": round(selection_tokens / safe_total * 100, 2) if safe_total else 0,
                "n_ctx_known": n_ctx is not None,
                "approximate": not exact_selection_tokens,
                # tasks 007/011/012/013: mode gating
                "summary_too_big": summary_too_big,
                "chat_disabled": summary_too_big,
                "deep_dive_allowed": modes_available.get("deep_dive", False),
                "modes": modes_available,
            })
        except (ValueError, json.JSONDecodeError) as exc:
            self.send_json(400, {"error": str(exc)})
        except Exception as exc:
            self.send_json(502, {"error": f"Context estimate failed: {exc}"})

    # ── Conversation compaction handler (task 060) ──
    def handle_chat_compact(self):
        """Compact only conversation history; retain the original transcript."""
        try:
            if summarization_active():
                raise ValueError(CHAT_DISABLED_WHILE_WORKING)
            data = self.read_json()
            session_id = str(data.get("session_id") or "")
            with SESSIONS_LOCK:
                session = SESSIONS.get(session_id)
                original = list((session or {}).get("messages") or [])
                base_session = dict(session or {})
            if not session or len(original) < 2:
                raise ValueError("Nothing to compact yet")

            transcript = history_to_text(original)
            before_tokens, _ = count_llm_tokens(transcript, SETTINGS["base_url"], SETTINGS["api_key"])
            target = max(256, min(2000, max(1, before_tokens // 4)))
            system_prompt = (
                "Compact the supplied conversation into a faithful working memory for a future assistant. "
                "Preserve user goals, constraints, corrections, decisions, unresolved questions, exact page references, "
                "and which claims are supported by document excerpts versus merely prior model statements. "
                "Do not add facts, do not turn conversation claims into verified book evidence, and do not invent citations. "
                "Omit greetings, repetition, UI noise, and source lists. Keep the result concise. "
                f"Target no more than {target} tokens. Output only the compacted memory."
            )
            try:
                summary = local_completion(
                    [{"role": "system", "content": system_prompt}, {"role": "user", "content": transcript}],
                    SETTINGS["base_url"], SETTINGS["model"], SETTINGS["api_key"],
                    temperature=0.1, max_tokens=target,
                )
            except Exception:
                self.send_json(200, {
                    "ok": True, "compacted": False, "messages": original,
                    "before_tokens": before_tokens, "after_tokens": before_tokens,
                    "saved_tokens": 0, "original_message_count": len(original),
                    "original_transcript_preserved": True, "progress": 100,
                    "reason": "Compaction model returned no usable output; original history retained.",
                })
                return
            after_tokens, _ = count_llm_tokens(summary, SETTINGS["base_url"], SETTINGS["api_key"])
            if after_tokens >= before_tokens:
                self.send_json(200, {
                    "ok": True, "compacted": False, "messages": original,
                    "before_tokens": before_tokens, "after_tokens": after_tokens,
                    "saved_tokens": 0, "original_message_count": len(original),
                    "original_transcript_preserved": True, "progress": 100,
                    "reason": "Compaction would not reduce context; original history retained.",
                })
                return
            compacted_message = {
                "role": "assistant",
                "content": "[Compacted conversation memory; not document evidence]\n" + summary,
                "sources": [],
                "compaction": True,
            }
            with SESSIONS_LOCK:
                session = SESSIONS.get(session_id)
                if not session:
                    raise ValueError("Session no longer exists")
                archive = list(session.get("compaction_archive") or [])
                archive.append({
                    "created_at": time.time(),
                    "original_message_count": len(original),
                    "before_tokens": before_tokens,
                    "after_tokens": after_tokens,
                    "original_messages": original,
                })
                session["compaction_archive"] = archive
                session["messages"] = [compacted_message]
                session["last_compaction"] = {
                    "created_at": time.time(), "before_tokens": before_tokens,
                    "after_tokens": after_tokens, "saved_tokens": max(0, before_tokens - after_tokens),
                }
            _save_sessions()
            self.send_json(200, {
                "ok": True, "compacted": True,
                "messages": [compacted_message],
                "before_tokens": before_tokens,
                "after_tokens": after_tokens,
                "saved_tokens": max(0, before_tokens - after_tokens),
                "original_message_count": len(original),
                "original_transcript_preserved": True,
                "progress": 100,
            })
        except ValueError as exc:
            self.send_json(400, {"error": str(exc)})
        except (KeyError, IndexError, json.JSONDecodeError) as exc:
            self.send_json(502, {"error": f"Compaction failed: {exc}"})
        except Exception as exc:
            self.send_json(502, {"error": f"Compaction failed: {exc}"})

    # ── Chat handlers: validation, modes, answers, SSE streaming (task 060) ──
    def _validated_chat_request(self):
        data = self.read_json()
        docs = data.get("doc_names") or []
        if summarization_active(docs):
            raise ValueError(CHAT_DISABLED_WHILE_WORKING)
        question = str(data.get("question", "")).strip()
        if not isinstance(docs, list) or not docs or not question:
            raise ValueError("Select at least one document and enter a question")
        dc, safe_docs = _validated_docs(docs)
        chat = DocumentChat(dc.archive_dir)
        chat.base_url = SETTINGS["base_url"]
        chat.model = SETTINGS["model"]
        chat.api_key = SETTINGS["api_key"]
        persona = str(data.get("persona") or SETTINGS.get("persona") or "default").lower()
        if summary_too_big_for_chat(safe_docs, chat):
            raise ValueError(CHAT_DISABLED_SUMMARY_TOO_BIG)
        return chat, safe_docs, question, data.get("history", []), persona

    def handle_chat_mode(self):
        """tasks 007-012: post-summary modes keypoints / concise / deep-dive with gating."""
        try:
            data = self.read_json()
            mode = str(data.get("mode") or "keypoints").lower()
            nn = data.get("nn", 50)
            docs = data.get("docs", data.get("doc_names", []))
            question = str(data.get("question", "") or "")
            history = data.get("history", [])
            if summarization_active(docs):
                raise ValueError(CHAT_DISABLED_WHILE_WORKING)
            dc, safe_docs = _validated_docs(docs)
            chat = DocumentChat(dc.archive_dir)
            chat.base_url = SETTINGS["base_url"]; chat.model = SETTINGS["model"]; chat.api_key = SETTINGS["api_key"]
            if summary_too_big_for_chat(safe_docs, chat):
                raise ValueError(CHAT_DISABLED_SUMMARY_TOO_BIG)
        except (ValueError, json.JSONDecodeError) as exc:
            self.send_json(400, {"error": str(exc)}); return
        except RuntimeError as exc:
            self.send_json(502, {"error": str(exc)}); return
        try:
            if mode == "keypoints":
                self.send_json(200, {"mode": "keypoints", **chat.keypoints_index(safe_docs, nn=nn, history=history)})
            elif mode == "concise":
                self.send_json(200, {"mode": "concise", "answer": chat.concise_summary(safe_docs)})
            elif mode in {"deep-dive", "deep_dive", "deepdive"}:
                self.send_json(200, {"mode": "deep-dive", **chat.deep_dive(safe_docs, question, history=history)})
            else:
                self.send_json(400, {"error": f"Unknown mode: {mode}"})
        except (ValueError, json.JSONDecodeError) as exc:
            self.send_json(400, {"error": str(exc)})
        except RuntimeError as exc:
            self.send_json(502, {"error": str(exc)})

    def handle_chat(self):
        try:
            chat, safe_docs, question, history, persona = self._validated_chat_request()
            response = chat.answer_question(safe_docs, question, history, persona=persona)
            self.send_json(200, response)
        except (ValueError, json.JSONDecodeError) as exc:
            self.send_json(400, {"error": str(exc)})
        except RuntimeError as exc:
            self.send_json(502, {"error": str(exc)})

    def _send_sse(self, event: str, data: dict):
        """Robust SSE write (task 081): retry hint, broken-pipe tolerant."""
        try:
            payload = f"event: {event}\ndata: {json.dumps(data, ensure_ascii=False)}\n\n".encode("utf-8")
            self.wfile.write(payload)
            self.wfile.flush()
        except (BrokenPipeError, ConnectionResetError):
            self._client_disconnected = True

    def _send_sse_retry(self):
        try:
            self.wfile.write(b"retry: 3000\n: keepalive\n\n")
            self.wfile.flush()
        except (BrokenPipeError, ConnectionResetError):
            self._client_disconnected = True

    def handle_chat_stream(self):
        # Task 0110: set by _send_sse/_send_sse_retry on a broken pipe; the
        # generation loop reads it to stop work after a client abort.
        self._client_disconnected = False
        try:
            chat, safe_docs, question, history, persona = self._validated_chat_request()
            if chat.is_greeting(question):
                self.send_response(200)
                self.send_header("Content-Type", "text/event-stream; charset=utf-8")
                self.send_header("Cache-Control", "no-store")
                self.send_header("Connection", "close")
                self.close_connection = True  # SSE has no length framing; end the connection
                self.end_headers()
                self._send_sse("done", {
                    "answer": chat.GREETING_ANSWER,
                    "sources": [],
                    "timings": {},
                    "usage": {},
                    "model": chat.model,
                    "elapsed_ms": 0,
                })
                return
            prepared = chat.prepare_question_payload(safe_docs, question, history, persona=persona)
        except (ValueError, json.JSONDecodeError) as exc:
            self.send_json(400, {"error": str(exc)})
            return

        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream; charset=utf-8")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Connection", "close")
        self.close_connection = True  # SSE has no length framing; end the connection
        self.end_headers()
        self._send_sse_retry()

        if prepared.get("answer"):
            self._send_sse("done", {
                "answer": prepared["answer"],
                "sources": prepared.get("sources", []),
                "timings": {}, "usage": {}, "model": chat.model, "elapsed_ms": 0,
                "context_mode": prepared.get("context_mode", "deterministic"),
            })
            return

        if not prepared["messages"]:
            self._send_sse("done", {
                "answer": "No relevant source chunks were found. Try different terms or select another document.",
                "sources": [],
                "timings": {},
                "usage": {},
                "model": chat.model,
                "elapsed_ms": 0,
            })
            return

        req_body = json.dumps({
            "model": chat.model,
            "messages": prepared["messages"],
            "temperature": 0.1,
            "stream": True,
            "stream_options": {"include_usage": True},
        }).encode("utf-8")
        # The exact prompt-token count arrives from llama.cpp; until then use a
        # clearly-labelled approximation for the live context meter.
        estimated_prompt_tokens = max(1, len(req_body) // 4)
        self._send_sse("sources", {
            "sources": prepared["sources"],
            "context_estimate": estimated_prompt_tokens,
            "context_mode": prepared.get("context_mode", "raw-chunk-fallback"),
        })
        req = urllib.request.Request(
            f"{chat.base_url}/chat/completions",
            data=req_body,
            headers={"Content-Type": "application/json", "Authorization": f"Bearer {chat.api_key}"},
        )
        started = time.monotonic()
        gen_started = None
        predicted_tokens = 0
        answer_parts = []
        timings = {}
        usage = {}
        model_name = chat.model

        try:
            with urllib.request.urlopen(req, timeout=300) as resp:
                for raw_line in resp:
                    if self._client_disconnected:
                        # Task 0110: client aborted (AbortController); break out
                        # so the upstream response closes and llama.cpp stops
                        # generating instead of burning tokens into a dead socket.
                        break
                    line = raw_line.decode("utf-8", errors="replace").strip()
                    if not line.startswith("data:"):
                        continue
                    data_str = line[5:].strip()
                    if data_str == "[DONE]":
                        break
                    try:
                        chunk = json.loads(data_str)
                    except (ValueError, TypeError):
                        continue  # task 081: skip malformed frames, keep streaming
                    model_name = chunk.get("model") or model_name
                    if chunk.get("timings"):
                        timings = chunk["timings"]
                    if chunk.get("usage"):
                        usage = chunk["usage"]
                    choices = chunk.get("choices") or []
                    if choices:
                        delta = choices[0].get("delta") or {}
                        content = delta.get("content")
                        if content:
                            if gen_started is None:
                                gen_started = time.monotonic()
                            predicted_tokens += 1
                            answer_parts.append(content)
                            now = time.monotonic()
                            gen_elapsed = max(0.001, now - gen_started)
                            prompt_tokens = timings.get("prompt_n") or usage.get("prompt_tokens")
                            context_used = (prompt_tokens or estimated_prompt_tokens) + predicted_tokens
                            self._send_sse("token", {
                                "content": content,
                                "predicted_tokens": predicted_tokens,
                                "elapsed_ms": round((now - started) * 1000, 1),
                                "live_tps": round(predicted_tokens / gen_elapsed, 2),
                                "context_used": context_used,
                                "context_estimated": not bool(prompt_tokens),
                            })
            total_ms = round((time.monotonic() - started) * 1000, 1)
            gen_elapsed = max(0.001, time.monotonic() - (gen_started or started))
            self._send_sse("done", {
                "answer": "".join(answer_parts).strip(),
                "sources": prepared["sources"],
                "timings": timings,
                "usage": usage,
                "model": model_name,
                "elapsed_ms": total_ms,
                "live_tps": round(predicted_tokens / gen_elapsed, 2) if predicted_tokens else 0.0,
            })
        except urllib.error.HTTPError as exc:
            self._send_sse("error", {"error": f"Local LLM request failed at {chat.base_url}: HTTP {exc.code}"})
        except urllib.error.URLError as exc:
            self._send_sse("error", {"error": f"Local LLM request failed at {chat.base_url}: {exc}"})
        except Exception as exc:
            self._send_sse("error", {"error": f"Streaming failed: {exc}"})


# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------

def main():
    _load_sessions()  # task 078: no import-time disk side effects
    # Recover durable jobs only for a real app process, never merely when imported.
    _load_jobs()
    _recover_jobs()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="127.0.0.1", help="Bind address (default: localhost only)")
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    server = ThreadingHTTPServer((args.host, args.port), Handler)
    server.timeout = 30  # task 080: socket timeout so a stalled client can't hold a thread forever
    server.daemon_threads = True
    print(f"CRUNCHER is ready at http://{args.host}:{args.port}")
    print("Uploads and LLM requests stay on this machine unless you change the endpoint settings.")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping CRUNCHER web server…")
    finally:
        server.shutdown()
        server.server_close()


if __name__ == "__main__":
    main()
