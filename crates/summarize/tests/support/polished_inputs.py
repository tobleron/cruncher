#!/usr/bin/env python3
"""
polished_inputs.py — the Python half of the Pass 2 parity job (task 00244).

Prints `summarize_polished.polished_chapters_to_summary_inputs` for one archive entry, together
with the reuse fingerprint `_inputs_fingerprint` makes over it, so the Rust
`summarize::polished::inputs` / `summarize::polished::fingerprint` can be compared without
reaching the model. Both halves are pure: neither sends a request, and the fingerprint is the one
the reuse gate compares against, so a drift in it would re-run Pass 2 forever.

Usage (from the repository root):

    portable_tools/venv_data_cruncher/bin/python -I \
        crates/summarize/tests/support/polished_inputs.py \
        <project-root> <archive-entry> <model> <prompt-version>

`-I` is deliberate — the interpreter is isolated, so the only paths this script adds are the ones
below. `_python_scripts/` is the project's own import root; `_python_scripts/summarizing/` is where the Pass 2
module lives, and `summarize_polished.py` imports `summarize` from beside itself.
"""

import json
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
sys.path.insert(0, str(root / "_python_scripts"))
sys.path.insert(0, str(root / "_python_scripts" / "summarizing"))

from summarize_polished import _inputs_fingerprint, polished_chapters_to_summary_inputs  # noqa: E402

entry = Path(sys.argv[2])
model = sys.argv[3]
prompt_version = sys.argv[4]

summary_inputs = polished_chapters_to_summary_inputs(entry)

json.dump(
    {
        "inputs": summary_inputs,
        "fingerprint": _inputs_fingerprint(summary_inputs, model, prompt_version),
    },
    sys.stdout,
)