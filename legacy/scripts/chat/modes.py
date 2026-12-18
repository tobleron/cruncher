#!/usr/bin/env python3
"""
modes.py — post-summary chat modes (tasks 007-010).

After `_Summary.md` is ready (and chat not disabled), the user chooses:
  1) key-points index: NN most important key points -> NUMBERED topic titles -> chat on a chosen topic.
     NN default = 50; user-selectable range 10..100.
  2) concise summary: read `_Summary.md` -> shorter overall overview; no new facts.
  3) deep dive: inject ENTIRE `_Polished.md`; any/needle question; cite ORIGINAL page ranges.

`complete` is an injected callable (messages -> str) so this is testable + provider-agnostic.
Gating (whether each mode is allowed) lives in `budget.py`.
"""

from __future__ import annotations

import re

KEYPOINTS_NN_DEFAULT = 50
KEYPOINTS_NN_MIN = 10
KEYPOINTS_NN_MAX = 100
# Shared conversation-history window (task 061): imported from chat.py so
# the two cannot drift (task 00113 — this was a duplicated literal with a
# "keep in sync" comment). Import shape follows how this module is reached:
# top-level `modes` via chat._chat_local (scripts/chat on sys.path), or as
# `chat.modes` / `scripts.chat.modes` (namespace package -> relative).
try:
    from chat import CHAT_HISTORY_LIMIT as HISTORY_LIMIT
except ImportError:
    try:  # imported as chat.modes (namespace package)
        from .chat import CHAT_HISTORY_LIMIT as HISTORY_LIMIT
    except ImportError:  # bare top-level `modes` (chat._chat_local) while
        # chat.py itself is loaded under a package name: `chat` resolves to
        # the namespace package and relative imports have no parent, so
        # load the sibling file directly just for the constant.
        import importlib.util as _ilu
        from pathlib import Path as _Path

        _spec = _ilu.spec_from_file_location(
            "_dc_modes_chat", _Path(__file__).resolve().with_name("chat.py"))
        _mod = _ilu.module_from_spec(_spec)
        _spec.loader.exec_module(_mod)
        HISTORY_LIMIT = _mod.CHAT_HISTORY_LIMIT

KEYPOINTS_SYSTEM = (
    "You are a careful reader producing a topic index. From the supplied COMPLETE generated book summary ONLY, "
    "extract the NN most important key points. Output ONLY a numbered list: `1. <short title>`, `2. <short title>`, ... "
    "Each title is a concise topic the reader can chat about. No prose, no preamble, no extra facts, no invention. "
    "If there are genuinely fewer strong key points than NN, output fewer and do not pad. Preserve original terms."
)

CONCISE_SYSTEM = (
    "You produce a concise overall overview. From the supplied complete generated summary ONLY, condense further. "
    "No new facts, no invention, no quotes not present. Keep key points and any page references shown. Be brief."
)

DEEP_DIVE_SYSTEM = (
    "Answer ONLY from the supplied complete polished document. The user may ask anything, including needle-in-haystack. "
    "The document is Markdown; inside EVERY chapter there is a SOURCE PAGE RANGE (original) with PDF physical and printed pages. "
    "Cite factual claims with document, section, and the EXACT original page range shown. Do not claim to have searched raw pages; "
    "this is the full polished document. If the answer is not in the supplied document, say so; do not invent quotations or pages. "
    "Distinguish PDF physical pages vs printed pages vs content pages; unknown pages stay unknown. Conversation history is not evidence."
)


def clamp_nn(nn) -> int:
    """NN default 50; clamp to [10,100]; non-numeric -> default."""
    try:
        n = int(nn)
    except (TypeError, ValueError):
        return KEYPOINTS_NN_DEFAULT
    if n < KEYPOINTS_NN_MIN:
        return KEYPOINTS_NN_MIN
    if n > KEYPOINTS_NN_MAX:
        return KEYPOINTS_NN_MAX
    return n


def keypoints_index(summary_md: str, nn: int = KEYPOINTS_NN_DEFAULT, complete=None,
                    history=None) -> dict:
    """Return numbered-topic index extracted from `_Summary.md`. nn=50 default; 10..100."""
    nn = clamp_nn(nn)
    system = KEYPOINTS_SYSTEM.replace("NN", str(nn))
    user = f"NN={nn}. Extract the {nn} most important key points from this complete generated summary.\n\n{summary_md}"
    if complete is None:
        raise RuntimeError("keypoints_index requires a `complete` callable (local LLM)")
    messages = [{"role": "system", "content": system}]
    if history:
        # Task 072: filtered history influences topic extraction (not evidence).
        for m in history:
            if isinstance(m, dict) and m.get("role") in {"user", "assistant"} and str(m.get("content", "")).strip():
                messages.append({"role": m["role"], "content": str(m["content"])[:4000]})
    messages.append({"role": "user", "content": user})
    raw = complete(messages).strip()
    topics = parse_numbered(raw)
    return {"nn": nn, "raw": raw, "topics": topics, "count": len(topics)}


def parse_numbered(text: str) -> list[str]:
    """Extract `1. title` / `1) title` numbered titles; preserve order."""
    out = []
    for line in text.splitlines():
        m = re.match(r"\s*\d+[.)]\s+(.*\S)", line)
        if m:
            out.append(m.group(1).strip())
    return out


def concise_summary(summary_md: str, complete=None, length_hint: str = "concise") -> str:
    """Read `_Summary.md`, produce shorter overview; no new facts."""
    if complete is None:
        raise RuntimeError("concise_summary requires a `complete` callable (local LLM)")
    user = f"Condense this complete generated summary into a {length_hint} overall overview. No new facts.\n\n{summary_md}"
    return complete([{"role": "system", "content": CONCISE_SYSTEM}, {"role": "user", "content": user}]).strip()


def chat_on_topic(topic: str, doc_names: list, retrieve, complete=None) -> dict:
    """Chat about a chosen numbered topic w.r.t. the document; `retrieve(doc_names, query)->evidence`."""
    if complete is None:
        raise RuntimeError("chat_on_topic requires a `complete` callable (local LLM)")
    evidence = retrieve(doc_names, topic)
    user = f"Topic: {topic}\n\nAnswer from the supplied evidence with original page citations.\n\n{evidence}"
    answer = complete([{"role": "system", "content": DEEP_DIVE_SYSTEM}, {"role": "user", "content": user}]).strip()
    return {"topic": topic, "answer": answer, "evidence": evidence}


def deep_dive_payload(polished_md: str, question: str, history=None, doc_title: str = "",
                      system_extra: str = "") -> dict:
    """Whole `_Polished.md` injected; page-range citations; history separate + not evidence. No truncation."""
    system = DEEP_DIVE_SYSTEM + (("\n" + system_extra) if system_extra else "")
    messages = [{"role": "system", "content": system}]
    for m in (history or [])[-HISTORY_LIMIT:]:
        role, content = m.get("role"), str(m.get("content", ""))
        if role in {"user", "assistant"} and content.strip():
            messages.append({"role": role, "content": content[:4000]})
    head = f"[COMPLETE POLISHED DOCUMENT{(': ' + doc_title) if doc_title else ''}]\n\n"
    messages.append({"role": "user", "content": f"Question: {question}\n\n{head}{polished_md}"})
    return {"messages": messages, "context_mode": "deep-dive", "sources_note": "full polished document; original page ranges per chapter"}
