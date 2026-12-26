"""Task 034: content-level dedup of near-duplicate books (unit)."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

import web_docs  # noqa: E402
from processing.crunch import DataCruncher  # noqa: E402


def _make_chunks(root: Path, name: str, chunk_texts):
    entry = root / "data" / "archive" / name
    (entry / "chunks_adoc").mkdir(parents=True)
    for i, text in enumerate(chunk_texts):
        (entry / "chunks_adoc" / f"chunk_{i:03d}.md").write_text(text, encoding="utf-8")
    return entry


class ContentFingerprintTests(unittest.TestCase):
    def setUp(self):
        self.dc = DataCruncher(tempfile.mkdtemp())

    def test_same_content_same_fingerprint(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # Two archives with the same chunk content (different file bytes but
            # identical normalized text) must produce the same fingerprint.
            _make_chunks(root, "book_a", ["Alice lived in a house\n\nThe cat slept.\n"])
            _make_chunks(root, "book_b", ["Alice lived in a house\n\n\nThe cat slept.\n"])
            fp_a = self.dc.compute_content_fingerprint(root / "data" / "archive" / "book_a")
            fp_b = self.dc.compute_content_fingerprint(root / "data" / "archive" / "book_b")
            self.assertIsNotNone(fp_a)
            self.assertEqual(fp_a, fp_b, "same normalized text must yield same fingerprint")

    def test_different_content_different_fingerprint(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _make_chunks(root, "book_a", ["Alice lived in a house\n"])
            _make_chunks(root, "book_b", ["Alice lived in a house, and the dog barked.\n"])
            fp_a = self.dc.compute_content_fingerprint(root / "data" / "archive" / "book_a")
            fp_b = self.dc.compute_content_fingerprint(root / "data" / "archive" / "book_b")
            self.assertNotEqual(fp_a, fp_b, "different text must yield different fingerprint")

    def test_no_chunks_returns_none(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            entry = root / "data" / "archive" / "book_a"
            entry.mkdir(parents=True)
            self.assertIsNone(self.dc.compute_content_fingerprint(root / "data" / "archive" / "book_a"))


class ApplyContentDedupTests(unittest.TestCase):
    def _doc(self, name, chunks=1, has_summary=False, fp="f1"):
        return {
            "name": name,
            "document": "Book",
            "chunks": chunks,
            "has_summary": has_summary,
            "content_fingerprint": fp,
        }

    def test_single_doc_is_canonical(self):
        docs = [self._doc("book_a", fp="f1")]
        web_docs.apply_content_dedup(docs)
        self.assertTrue(docs[0]["canonical"])
        self.assertFalse(docs[0]["superseded"])
        self.assertEqual(docs[0]["aliases"], [])

    def test_two_same_content_grouped(self):
        docs = [self._doc("book_a", chunks=5), self._doc("book_b", chunks=3)]
        web_docs.apply_content_dedup(docs)
        by_name = {d["name"]: d for d in docs}
        # Most complete (most chunks) is canonical.
        self.assertTrue(by_name["book_a"]["canonical"])
        self.assertFalse(by_name["book_a"]["superseded"])
        self.assertTrue(by_name["book_b"]["superseded"])
        self.assertEqual(by_name["book_a"]["aliases"], ["book_b"])
        self.assertEqual(by_name["book_b"]["superseded_reason"], "same content fingerprint as book_a")

    def test_distinct_fingerprints_not_grouped(self):
        docs = [self._doc("book_a", fp="f1"), self._doc("book_b", fp="f2")]
        web_docs.apply_content_dedup(docs)
        self.assertTrue(all(d["canonical"] for d in docs))
        self.assertTrue(all(not d["superseded"] for d in docs))

    def test_none_fingerprint_not_grouped(self):
        docs = [self._doc("book_a", fp=None), self._doc("book_b", fp=None)]
        web_docs.apply_content_dedup(docs)
        self.assertTrue(all(d["canonical"] for d in docs), "None fingerprint must not group")

    def test_canonical_prefers_summary_when_chunks_tied(self):
        docs = [self._doc("book_a", chunks=3, has_summary=False),
                self._doc("book_b", chunks=3, has_summary=True)]
        web_docs.apply_content_dedup(docs)
        by_name = {d["name"]: d for d in docs}
        self.assertTrue(by_name["book_b"]["canonical"], "summary version should be canonical on tie")
        self.assertTrue(by_name["book_a"]["superseded"])


if __name__ == "__main__":
    unittest.main()
