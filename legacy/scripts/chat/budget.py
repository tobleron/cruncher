#!/usr/bin/env python3
"""
budget.py — exact context-window token accounting + hard gating (tasks 011/012).

Token count uses llama.cpp `/tokenize` (EXACT) when reachable; otherwise a clearly
labelled estimate `(len(text)+3)//4`. Context window `n_ctx` from llama.cpp `/props`
(+ `/v1/models`); unknown `n_ctx` => cannot prove fit. Never silently truncates.

Required = system + document + mode + history(post-compaction) + output_reserve + margin.
Available = n_ctx (per-slot if known) * safety_margin.
"""

from __future__ import annotations

import json
import os
import urllib.request
from dataclasses import dataclass

def _default_margin() -> float:
    """Confidence margin read at call time (task 070), not frozen at import."""
    try:
        return float(os.environ.get("DATA_CRUNCHER_CONTEXT_MARGIN", "0.9"))
    except ValueError:
        return 0.9


def _n_ctx_override() -> int | None:
    """DATA_CRUNCHER_N_CTX / per-model config makes any provider configurable."""
    raw = os.environ.get("DATA_CRUNCHER_N_CTX")
    if raw:
        try:
            return int(raw)
        except ValueError:
            return None
    return None


def _strict_context() -> bool:
    """Strict mode refuses to claim a fit when token counts are estimates."""
    return os.environ.get("DATA_CRUNCHER_STRICT_CONTEXT", "").strip().lower() in {"1", "true", "yes"}


DEFAULT_MARGIN = _default_margin()  # backwards-compatible snapshot; call sites use _default_margin()


def _root(base_url: str) -> str:
    cleaned = (base_url or "").strip().rstrip("/")
    return cleaned[:-3] if cleaned.endswith("/v1") else cleaned


def count_tokens(text: str, base_url: str, api_key: str = "local",
                 tokenizer=None, timeout: int = 5) -> tuple[int, bool]:
    """(n_tokens, exact). `tokenizer`, if given, is called as tokenizer(text)->int for tests/overrides."""
    if tokenizer is not None:
        return int(tokenizer(text)), True
    root = _root(base_url)
    try:
        req = urllib.request.Request(
            root + "/tokenize", data=json.dumps({"content": text}).encode("utf-8"),
            headers={"Content-Type": "application/json", "Authorization": f"Bearer {api_key}"})
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        tokens = data.get("tokens")
        if isinstance(tokens, list):
            return len(tokens), True
        if isinstance(tokens, int):
            return tokens, True
    except Exception:
        pass
    return max(0, (len(text) + 3) // 4), False  # labelled estimate


def discover_n_ctx(base_url: str, api_key: str = "local", timeout: int = 5,
                   info_provider=None) -> int | None:
    """n_ctx from llama.cpp `/props` then `/v1/models`; None if unknown. `info_provider` for tests."""
    override = _n_ctx_override()
    if override is not None:
        return override
    if info_provider is not None:
        info = info_provider() or {}
        n = info.get("n_ctx") or (info.get("default_generation_settings", {}) or {}).get("n_ctx")
        try:
            return int(n) if n is not None else None
        except (TypeError, ValueError):
            return None
    root = _root(base_url)
    try:
        req = urllib.request.Request(root + "/props", headers={"Authorization": f"Bearer {api_key}"})
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        n = data.get("n_ctx") or (data.get("default_generation_settings", {}) or {}).get("n_ctx")
        if n is not None:
            return int(n)
    except Exception:
        pass
    try:
        req = urllib.request.Request(root + "/v1/models", headers={"Authorization": f"Bearer {api_key}"})
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        for model in (data.get("data") or data.get("models") or []):
            meta = model.get("meta") or {}
            n = meta.get("n_ctx") or model.get("n_ctx")
            if n is not None:
                return int(n)
    except Exception:
        pass
    return None


def output_reserve(n_ctx: int | None, requested: int | None = None) -> int:
    if requested is not None:
        return max(0, int(requested))
    if not n_ctx:
        return 256
    return max(256, min(4096, n_ctx // 20))


@dataclass
class Gating:
    required: int
    available: int | None
    fits: bool
    n_ctx: int | None
    exact: bool
    system_tokens: int
    document_tokens: int
    history_tokens: int
    mode_tokens: int
    output_reserve: int
    margin: float
    unknown_context: bool
    breakdown: dict


def evaluate(document_text: str, system_text: str, base_url: str = "http://localhost:8080/v1",
             api_key: str = "local", history_text: str = "", mode_text: str = "",
             n_ctx: int | None = None, output_tokens: int | None = None, margin: float | None = None,
             tokenizer=None, info_provider=None, discover: bool = True) -> Gating:
    """Compute required vs available and whether it fits. Unknown n_ctx => fits=False."""
    margin = _default_margin() if margin is None else margin
    if n_ctx is None:
        n_ctx = _n_ctx_override()
    if n_ctx is None and discover:
        n_ctx = discover_n_ctx(base_url, api_key, info_provider=info_provider)
    sys_t, ex1 = count_tokens(system_text, base_url, api_key, tokenizer=tokenizer)
    doc_t, ex2 = count_tokens(document_text, base_url, api_key, tokenizer=tokenizer)
    hist_t, ex3 = count_tokens(history_text, base_url, api_key, tokenizer=tokenizer)
    mode_t, ex4 = count_tokens(mode_text, base_url, api_key, tokenizer=tokenizer)
    exact = ex1 and ex2 and ex3 and ex4
    reserve = output_reserve(n_ctx, output_tokens)
    required = sys_t + doc_t + hist_t + mode_t + reserve
    available = int(n_ctx * margin) if n_ctx else None
    unknown = n_ctx is None
    fits = (available is not None) and (required <= available)
    if _strict_context() and not exact:
        # Strict mode: a labelled estimate is not proof of fit.
        fits = False
    return Gating(
        required=required, available=available, fits=fits, n_ctx=n_ctx, exact=exact,
        system_tokens=sys_t, document_tokens=doc_t, history_tokens=hist_t, mode_tokens=mode_t,
        output_reserve=reserve, margin=margin, unknown_context=unknown,
        breakdown={"system": sys_t, "document": doc_t, "history": hist_t, "mode": mode_t,
                   "output_reserve": reserve, "required": required, "available": available},
    )


def deep_dive_allowed(polished_md: str, system_text: str, base_url: str = "http://localhost:8080/v1",
                      api_key: str = "local", history_text: str = "", n_ctx: int | None = None,
                      tokenizer=None, info_provider=None, **kw) -> Gating:
    """Deep dive allowed ONLY if ENTIRE polished doc fits; unknown n_ctx => not allowed."""
    return evaluate(polished_md, system_text, base_url, api_key, history_text=history_text,
                    n_ctx=n_ctx, tokenizer=tokenizer, info_provider=info_provider, **kw)


def chat_disabled(summary_md: str, system_text: str, base_url: str = "http://localhost:8080/v1",
                  api_key: str = "local", history_text: str = "", n_ctx: int | None = None,
                  tokenizer=None, info_provider=None, **kw) -> Gating:
    """Chat disabled if `_Summary.md` won't fit (+system+history+reserve) in context."""
    return evaluate(summary_md, system_text, base_url, api_key, history_text=history_text,
                    n_ctx=n_ctx, tokenizer=tokenizer, info_provider=info_provider, **kw)
