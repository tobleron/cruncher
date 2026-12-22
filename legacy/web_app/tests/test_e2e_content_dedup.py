"""Task 034: E2E verify content-level dedup of near-duplicate books over HTTP."""

import json
import sys
import tempfile
import threading
import unittest
import urllib.request
from http.server import ThreadingHTTPServer
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))

import webserver  # noqa: E402
from e2e_helpers import (live_llm_enabled, # noqa: E402
    TempProject,
    run_crunch,
)


class E2EContentDedupTests(unittest.TestCase):
    def setUp(self):
        self.project = TempProject()
        # Two files with the same normalized text but different bytes (different
        # checksums) -> two archives with the same content fingerprint.
        (self.project.dir / "input" / "alice1.txt").write_text(
            "Alice lived in a house\n\nThe cat slept on the mat.\n", encoding="utf-8")
        (self.project.dir / "input" / "alice2.txt").write_text(
            "Alice lived in a house\n\n\nThe cat slept on the mat.\n", encoding="utf-8")
        run_crunch(self.project, self.project.dir / "input" / "alice1.txt", "--no-summarize")
        run_crunch(self.project, self.project.dir / "input" / "alice2.txt", "--no-summarize")
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), webserver.Handler)
        self.port = self.server.server_address[1]
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.base = f"http://127.0.0.1:{self.port}"
        self._patches = [
            patch.object(webserver, "ROOT", self.project.dir),
            patch.object(webserver, "SETTINGS_PATH", self.project.dir / "output" / "web_settings.json"),
            patch.object(webserver, "JOBS_PATH", self.project.dir / "output" / "jobs.json"),
        ]
        for p in self._patches:
            p.start()

    def tearDown(self):
        for p in self._patches:
            p.stop()
        self.server.shutdown()
        self.server.server_close()
        self.project.cleanup()

    def _get_documents(self, query=""):
        url = f"{self.base}/api/documents" + (f"?{query}" if query else "")
        with urllib.request.urlopen(url, timeout=10) as resp:
            return json.loads(resp.read().decode())

    def test_two_same_content_books_grouped_with_canonical_and_alias(self):
        docs = self._get_documents()
        self.assertEqual(docs["count"], 2, "both archives should be listed")
        by_name = {d["name"]: d for d in docs["documents"]}
        names = list(by_name)
        self.assertEqual(len(names), 2)
        # They must share the same content fingerprint.
        fps = {d["content_fingerprint"] for d in docs["documents"]}
        self.assertEqual(len(fps), 1, "both archives must share the same content fingerprint")
        # Exactly one canonical, one superseded.
        canonicals = [d for d in docs["documents"] if d["canonical"]]
        superseded = [d for d in docs["documents"] if d["superseded"]]
        self.assertEqual(len(canonicals), 1, "exactly one canonical")
        self.assertEqual(len(superseded), 1, "exactly one superseded")
        # The canonical lists the superseded archive as an alias.
        self.assertEqual(canonicals[0]["aliases"], [superseded[0]["name"]])
        # The superseded archive has a reason referencing the canonical.
        self.assertIn(canonicals[0]["name"], superseded[0]["superseded_reason"])

    def test_hide_superseded_filter(self):
        full = self._get_documents()
        hidden = self._get_documents("hide_superseded=1")
        self.assertEqual(full["count"], 2)
        self.assertEqual(hidden["count"], 1, "only the canonical should be shown")
        self.assertTrue(hidden["documents"][0]["canonical"])
        self.assertFalse(hidden["documents"][0]["superseded"])


if __name__ == "__main__":
    unittest.main()
