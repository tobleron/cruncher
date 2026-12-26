#!/usr/bin/env python3
"""
fake_editorial_server.py — a stand-in endpoint for the editorial parity job (task 00244).

Serves one canned completion for every request, so the two implementations of Pass 1 are given
identical material and their `_Polished.md` can be compared byte for byte. A real local model is
not reproducible run to run, so the parity claim is about what the code does with an answer, not
about the answer.

The reply is deliberately awkward on purpose: a code fence and a leading `# ` title (which both
sides strip), emphasis around a term the source spells differently (which both sides restore), and
an odd spelling the dictionary does not know.

Usage:

    portable_tools/venv_data_cruncher/bin/python -I \
        crates/cli/tests/support/fake_editorial_server.py

It prints the port it bound to, then serves until it is killed.
"""

import json
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

REPLY = "```\n# The Kabbalah\n\nThe *kabbalah* of O.T.O. was discussed at length.\n```"


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):  # noqa: N802 — the http.server spelling
        length = int(self.headers.get("Content-Length", "0"))
        self.rfile.read(length)
        body = json.dumps({"choices": [{"message": {"content": REPLY}}], "usage": {"total_tokens": 3}}).encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):  # quiet: the test reads the artefacts, not the log
        pass


if __name__ == "__main__":
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    print(server.server_address[1], flush=True)
    server.serve_forever()