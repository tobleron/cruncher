#!/usr/bin/env python3
"""
answer_payload.py — the Python half of the answer parity job (task 00244, Phase 4).

Builds one question's payload with `chat.evidence.prepare_question_payload` and prints it as
JSON, so the Rust `chat::Engine` can be compared against it without calling the model: the
messages, the sources, the context mode and the evidence text.

Usage (from the repository root):

    portable_tools/venv_data_cruncher/bin/python -I \
        crates/chat/tests/support/answer_payload.py <project-root> <document> <question> [top-n]

`-I` is deliberate — the interpreter is isolated, so the only path this script adds is the one
below, and a stray `chat` module cannot shadow the engine it is meant to load.
"""

import json
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
sys.path.insert(0, str(root / "_python_scripts"))

from chat.chat import DocumentChat  # noqa: E402

document = sys.argv[2]
question = sys.argv[3]
top_n = int(sys.argv[4]) if len(sys.argv) > 4 else 5

chat = DocumentChat(root / "data" / "archive")
prepared = chat.prepare_question_payload([document], question, history=[], top_n=top_n, persona="default")

json.dump(
    {
        "messages": prepared["messages"],
        "context_mode": prepared.get("context_mode"),
        "context_evidence": prepared.get("context_evidence", ""),
        "sources": prepared["sources"],
    },
    sys.stdout,
    ensure_ascii=False,
)