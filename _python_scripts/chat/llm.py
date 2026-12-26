#!/usr/bin/env python3
"""
llm.py — the shared OpenAI-compatible completion transport (task 00247).

One helper the chat pipeline calls, split out of `chat.py` by recurring
`00001`, which measured three LLM transports in the repo: `complete_with_retry`
here, `DocumentSummarizer._complete` and `DocumentEditorial._complete`. Task
`00246` step 3 lands the other two on this one, with the no-retry rule (`00217`)
as a parameter — whichever task lands first owns it, so this module is where the
shared one lives now.

Provider-agnostic and non-raising: a malformed or empty response comes back as
``{"ok": False, "error": …}`` rather than an exception, so a caller decides what
an unusable answer means.
"""

from __future__ import annotations

import json
import os
import urllib.error
import urllib.request


def complete_with_retry(messages, *, model, base_url, api_key="local", temperature=0.1,
                        max_tokens=None, timeout=None, max_retries=3, stream_callback=None):
    """Shared LLM completion helper (task 083).

    Retries only transient 429/5xx (and connection errors); never retries 4xx.
    Validates `choices[0].message.content` is a non-empty string. Timeout and
    max_tokens configurable (env `DATA_CRUNCHER_LLM_TIMEOUT` / `..._MAX_TOKENS`).
    Returns a structured result; never raises for provider/malformed responses.
    """
    import time as _time

    timeout = int(os.environ.get("DATA_CRUNCHER_LLM_TIMEOUT", str(timeout or 300)))
    if max_tokens is None:
        _mt = os.environ.get("DATA_CRUNCHER_LLM_MAX_TOKENS")
        max_tokens = int(_mt) if _mt else None
    url = base_url.rstrip("/") + "/chat/completions"
    payload_dict = {"model": model, "messages": messages, "temperature": temperature}
    if max_tokens is not None:
        payload_dict["max_tokens"] = max_tokens
    body = json.dumps(payload_dict).encode("utf-8")
    last_error = "no response"
    for attempt in range(max(1, max_retries)):
        request = urllib.request.Request(url, data=body,
                                         headers={"Content-Type": "application/json",
                                                  "Authorization": f"Bearer {api_key}"})
        try:
            started = _time.monotonic()
            with urllib.request.urlopen(request, timeout=timeout) as response:
                raw = json.loads(response.read().decode("utf-8"))
            elapsed_ms = round((_time.monotonic() - started) * 1000, 1)
            try:
                choices = raw.get("choices") or []
                content = choices[0]["message"]["content"]
            except (IndexError, KeyError, TypeError, AttributeError):
                return {"ok": False, "error": "malformed response: missing choices/message/content",
                        "usage": raw.get("usage") or {}, "timings": raw.get("timings") or {}, "raw": raw}
            if not isinstance(content, str) or not content.strip():
                return {"ok": False, "error": "empty response content", "usage": raw.get("usage") or {},
                        "timings": raw.get("timings") or {}, "raw": raw}
            return {"ok": True, "content": content.strip(), "usage": raw.get("usage") or {},
                    "timings": raw.get("timings") or {}, "elapsed_ms": elapsed_ms}
        except urllib.error.HTTPError as exc:
            code = exc.code
            try:
                exc.read()
            except Exception:
                pass
            last_error = f"HTTP {code}"
            if code == 429 or 500 <= code < 600:
                _time.sleep(min(2 ** attempt * 0.5, 8))
                continue
            return {"ok": False, "error": last_error, "code": code}  # non-transient, don't retry
        except (urllib.error.URLError, TimeoutError, ConnectionError, ValueError) as exc:
            last_error = f"connection error: {exc}"
            _time.sleep(min(2 ** attempt * 0.5, 8))
    return {"ok": False, "error": last_error}