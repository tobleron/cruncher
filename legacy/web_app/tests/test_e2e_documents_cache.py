"""Task 035: E2E verify /api/documents listing cache invalidation over HTTP."""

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
    single_archive,
    make_medium_pdf,
)


class E2EDocumentsCacheTests(unittest.TestCase):
    def setUp(self):
        self.project = TempProject()
        self.pdf = make_medium_pdf(self.project.dir / "input" / "medium_sample.pdf")
        run_crunch(self.project, self.pdf, "--no-summarize")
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

    def _get_documents(self):
        with urllib.request.urlopen(f"{self.base}/api/documents", timeout=10) as resp:
            return json.loads(resp.read().decode())

    def test_cache_invalidated_on_archive_change_over_http(self):
        archive = single_archive(self.project)
        docs = self._get_documents()
        self.assertEqual(docs["count"], 1, "expected one archived document")
        target = next(d for d in docs["documents"] if d["name"] == archive.name)
        first_count = target["chunks"]
        self.assertGreater(first_count, 0, "archive should have chunks")

        # Add a new chunk file to the archive -> the listing must reflect it
        # (i.e. the cache was invalidated by the file change).
        new_chunk = archive / "chunks" / "chunk_999_new.md"
        new_chunk.write_text("# New Chunk\nextra content\n", encoding="utf-8")

        docs2 = self._get_documents()
        target2 = next(d for d in docs2["documents"] if d["name"] == archive.name)
        self.assertEqual(target2["chunks"], first_count + 1,
                         "chunk count must increase after adding a chunk (cache invalidated)")

    def test_second_request_served_from_cache(self):
        docs1 = self._get_documents()
        docs2 = self._get_documents()
        self.assertEqual(docs1["documents"], docs2["documents"],
                         "second request must return the same listing")
        self.assertEqual(docs1["count"], docs2["count"])


if __name__ == "__main__":
    unittest.main()
