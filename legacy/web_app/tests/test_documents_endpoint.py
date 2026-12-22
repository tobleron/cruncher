"""The legacy /api/documents endpoint skips on-disk superseded copies (moved with the app).

Split out of tests/test_supersession.py when the Python web app was retired
(task 00234); the live supersession tests stayed in tests/.
"""

import hashlib
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))

import webserver  # noqa: E402

CONTENT = b"Chapter One\nThe river charter mentions the abbey and its lands.\n"


def make_entry(archive_dir: Path, name: str, chunks: dict = None, content: bytes = None) -> Path:
    entry = archive_dir / name
    (entry / "chunks").mkdir(parents=True, exist_ok=True)
    payload = CONTENT if content is None else content
    (entry / "original.txt").write_bytes(payload)
    digest = hashlib.sha256(payload).hexdigest()
    (entry / "cksum").write_text(f"{digest}  original.txt\n", encoding="utf-8")
    chunks = chunks or {"chapter_001.md": "# Chapter One\n\n*Source: pages 1-1*\n\nThe river charter.\n"}
    for filename, text in chunks.items():
        (entry / "chunks" / filename).write_text(text, encoding="utf-8")
    entries = "".join(f"  - title: Chapter {i}\n    start_page: {i}\n    end_page: {i}\n"
                      for i in range(1, len(chunks) + 1))
    (entry / "map.yaml").write_text("document: Book\nentries:\n" + entries, encoding="utf-8")
    return entry


class DocumentsEndpointTests(unittest.TestCase):
    def setUp(self):
        webserver._clear_cached_documents()

    def test_documents_skips_on_disk_superseded_directory(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_entry(root / "archive", "book_a")
            # An on-disk historical copy under _superseded is never listed.
            make_entry(root / "archive" / "_superseded" / "x" / "t", "book_a_old")
            make_entry(root / "archive", "book_b",
                       {"c1.md": "# C\n\nx\n", "c2.md": "# C2\n\ny\n"},
                       content=b"Different document content entirely.\n")
            real_root = webserver.ROOT
            webserver.ROOT = root
            try:
                from webserver import Handler
                captured = {}

                class Harness(Handler):
                    def __init__(self):
                        pass

                    def send_json(self, code, payload):
                        captured["code"] = code
                        captured["payload"] = payload

                    def read_json(self):
                        return {}

                handler = Harness()
                handler.path = "/api/documents"
                handler.do_GET()
                names = [d["name"] for d in captured["payload"]["documents"]]
                self.assertIn("book_b", names)
                self.assertIn("book_a", names)
                self.assertNotIn("book_a_old", names)
                captured.clear()
                handler.path = "/api/documents?show_all=1"
                handler.do_GET()
                names = [d["name"] for d in captured["payload"]["documents"]]
                self.assertIn("book_b", names)
                self.assertIn("book_a", names)
                self.assertNotIn("book_a_old", names)
            finally:
                webserver.ROOT = real_root


if __name__ == "__main__":
    unittest.main()
