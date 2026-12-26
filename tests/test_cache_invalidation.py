"""Task 074: caches are keyed on identity, verified, invalidated, and bounded."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from chat.chat import DocumentChat, _BoundedLRU  # noqa: E402
from utils import build_bm25_index  # noqa: E402


def make_doc(root, name="book"):
    archive = root / name
    (archive / "chunks_adoc").mkdir(parents=True)
    (archive / "original.pdf").write_bytes(b"x")
    (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
    (archive / "chunks_adoc" / "c1.md").write_text("# A\n\n*Source: x.pdf, pages 1-1*\n\napple banana", encoding="utf-8")
    (archive / "chunks_adoc" / "c2.md").write_text("# B\n\n*Source: x.pdf, pages 2-2*\n\ncherry apple", encoding="utf-8")
    return archive


class CacheTests(unittest.TestCase):
    def test_bounded_lru_evicts_oldest(self):
        cache = _BoundedLRU(maxsize=2)
        cache["a"] = 1
        cache["b"] = 2
        cache["c"] = 3
        self.assertEqual(len(cache), 2)
        self.assertNotIn("a", cache)
        cache["b"] = 20
        cache["d"] = 4
        self.assertIn("b", cache)
        self.assertNotIn("c", cache)

    def test_rewritten_search_index_changes_results_immediately(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = make_doc(root)
            chat = DocumentChat(root)
            first = chat.load_search_index("book")
            self.assertIsNotNone(first)
            # rewrite search_index.json with swapped doc freqs
            index = build_bm25_index([("c1.md", "zzz"), ("c2.md", "apple")])
            (archive / "search_index.json").write_text(json.dumps(index), encoding="utf-8")
            # bump mtime to ensure signature change
            second = chat.load_search_index("book")
            self.assertIsNotNone(second)
            self.assertNotEqual(first.get("idf"), second.get("idf"))

    def test_removed_chunk_invalidates_index(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = make_doc(root)
            (archive / "search_index.json").write_text(json.dumps(build_bm25_index(
                [("c1.md", "apple"), ("c2.md", "cherry")])), encoding="utf-8")
            chat = DocumentChat(root)
            self.assertIsNotNone(chat.load_search_index("book"))
            (archive / "chunks_adoc" / "c2.md").unlink()
            idx = chat.load_search_index("book")
            self.assertIsNotNone(idx)
            self.assertEqual(idx["num_docs"], 1)

    def test_no_dead_index_cache(self):
        with tempfile.TemporaryDirectory() as tmp:
            chat = DocumentChat(Path(tmp))
            self.assertFalse(hasattr(chat, "index_cache"))
            self.assertFalse(hasattr(chat, "load_index"))


if __name__ == "__main__":
    unittest.main()
