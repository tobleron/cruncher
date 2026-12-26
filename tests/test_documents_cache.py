"""Task 035: /api/documents listing cache (fingerprint-based invalidation).

Reworked in task 00234 when the Python web app retired: the cache and
fingerprint live in web_docs now, so this tests the library directly instead
of going through webserver's module-level aliases.
"""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from web_docs import DocumentsCache, archive_dir_fingerprint  # noqa: E402


class DocumentsListingCacheTests(unittest.TestCase):
    def setUp(self):
        self.cache = DocumentsCache()

    def _make_archive(self, root: Path, name: str = "book_abc") -> Path:
        entry = root / "data" / "archive" / name
        (entry / "chunks_adoc").mkdir(parents=True)
        (entry / "cksum").write_text("abc123  book.txt\n", encoding="utf-8")
        (entry / "map.yaml").write_text("document: Book\nentries: []\n", encoding="utf-8")
        (entry / "chunks_adoc" / "chunk_001.md").write_text("# Chapter\ncontent\n", encoding="utf-8")
        return entry

    def test_fingerprint_changes_on_file_change(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._make_archive(root)
            fp1 = archive_dir_fingerprint(root / "data" / "archive")
            self.assertNotEqual(fp1, "", "fingerprint should not be empty for a non-empty archive")
            # Modify a file -> fingerprint must change.
            (root / "data" / "archive" / "book_abc" / "map.yaml").write_text(
                "document: Book\nentries: []\nextra\n", encoding="utf-8")
            fp2 = archive_dir_fingerprint(root / "data" / "archive")
            self.assertNotEqual(fp1, fp2, "fingerprint must change when a file changes")

    def test_fingerprint_empty_for_missing_dir(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(archive_dir_fingerprint(Path(tmp)), "")

    def test_cache_hit_and_miss(self):
        data = {"documents": [], "count": 0}
        self.cache.set(data, "fp1")
        self.assertEqual(self.cache.get("fp1"), data,
                         "same fingerprint must hit the cache")
        self.assertIsNone(self.cache.get("fp2"),
                          "different fingerprint must miss")

    def test_cache_invalidated_on_fingerprint_change(self):
        self.cache.set({"documents": [1]}, "old")
        # New fingerprint (files changed) -> miss.
        self.assertIsNone(self.cache.get("new"))
        # Overwrite with the same fingerprint.
        self.cache.set({"documents": [2]}, "old")
        self.assertEqual(self.cache.get("old")["documents"], [2])

    def test_cache_returns_immutable_snapshot(self):
        data = {"documents": [{"name": "book", "chunks": 3}], "count": 1}
        self.cache.set(data, "fp-snapshot")
        first = self.cache.get("fp-snapshot")
        first["documents"][0]["name"] = "mutated"
        first["documents"].clear()
        second = self.cache.get("fp-snapshot")
        self.assertEqual(second["documents"], [{"name": "book", "chunks": 3}])

    def test_fingerprint_tracks_index_and_summary_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            entry = self._make_archive(root)
            fp1 = archive_dir_fingerprint(root / "data" / "archive")
            (entry / "search_index.json").write_text("{}", encoding="utf-8")
            fp2 = archive_dir_fingerprint(root / "data" / "archive")
            self.assertNotEqual(fp1, fp2)
            (entry / "_Summary.md").write_text("summary", encoding="utf-8")
            fp3 = archive_dir_fingerprint(root / "data" / "archive")
            self.assertNotEqual(fp2, fp3)

    def test_clear_cached_documents(self):
        self.cache.set({"documents": [1]}, "old")
        self.cache = DocumentsCache()
        self.assertIsNone(self.cache.get("old"))


if __name__ == "__main__":
    unittest.main()
