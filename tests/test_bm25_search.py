"""Precomputed BM25 search index: build, score, and chat retrieval integration (task 057)."""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# Task 00244: the Python implementation is the reference under `legacy/`; that
# directory on the path keeps the `…` spelling intact.
sys.path.insert(0, str(ROOT / "_python_scripts"))

from chat.chat import DocumentChat  # noqa: E402
from processing.crunch import DataCruncher  # noqa: E402
from utils import build_bm25_index, bm25_score, tokenize_search  # noqa: E402


class Bm25IndexTests(unittest.TestCase):
    def test_build_bm25_index_computes_term_stats(self):
        index = build_bm25_index([
            ("chunk_001_Chapter_1.md", "# Chapter One\n\nThe town charter grants the river to the abbey."),
            ("chunk_002_Chapter_2.md", "# Chapter Two\n\nThe town charter grants the river to the abbey. Potatoes grow nearby."),
        ])

        self.assertEqual(index["format_version"], 1)
        self.assertEqual(index["algorithm"], "bm25")
        self.assertEqual(index["num_docs"], 2)
        self.assertEqual(index["term_freqs"]["river"], {"chunk_001_Chapter_1.md": 1, "chunk_002_Chapter_2.md": 1})
        self.assertEqual(index["term_freqs"]["potatoes"], {"chunk_002_Chapter_2.md": 1})
        self.assertEqual(index["doc_freqs"]["river"], 2)
        self.assertEqual(index["doc_lengths"]["chunk_001_Chapter_1.md"], 10)
        self.assertGreater(index["avgdl"], 0)
        self.assertEqual(index["idf"]["river"], 1 + (2 / (1 + 2)))

    def test_bm25_score_is_zero_for_unknown_term_and_positive_for_match(self):
        index = build_bm25_index([("chunk_001_Chapter_1.md", "The town charter grants the river to the abbey.")])
        self.assertEqual(bm25_score(index, "chunk_001_Chapter_1.md", ["unrelatedtermxyz"]), 0.0)
        self.assertGreater(bm25_score(index, "chunk_001_Chapter_1.md", ["river"]), 0.0)
        self.assertEqual(bm25_score(None, "chunk_001_Chapter_1.md", ["river"]), 0.0)

    def test_tokenize_search_filters_short_tokens_and_lowercases(self):
        self.assertEqual(tokenize_search("A River It"), ["river"])

    def test_chat_retrieval_matches_between_precomputed_index_and_fallback(self):
        full = (
            "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\n"
            "The town charter grants the river to the abbey.\n\n"
            "Unrelated filler about potatoes and harvest festivals fills the margin."
        )
        question = "What does the town charter say about the river?"
        results = {}
        with tempfile.TemporaryDirectory(prefix="bm25-chat-") as tmp:
            for label, with_index in (("precomputed", True), ("fallback", False)):
                root = Path(tmp) / label
                archive = root / "book"
                chunks_dir = archive / "chunks_adoc"
                chunks_dir.mkdir(parents=True)
                (chunks_dir / "chunk_001_Chapter_1.md").write_text(full, encoding="utf-8")
                (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
                if with_index:
                    index = DataCruncher(str(root)).build_search_index([
                        {"name": "chunk_001_Chapter_1.md", "content": full},
                    ])
                    (archive / "search_index.json").write_text(json.dumps(index), encoding="utf-8")
                hits = DocumentChat(root).find_relevant_chunks("book", question, top_n=1)
                self.assertEqual(len(hits), 1, f"{label}: expected a retrieval hit")
                results[label] = hits[0]

            self.assertEqual(results["precomputed"]["content"], results["fallback"]["content"])
            self.assertEqual(results["precomputed"]["title"], results["fallback"]["title"])
            self.assertEqual(results["precomputed"]["score"], results["fallback"]["score"])

    def test_chat_ignores_search_index_with_wrong_format_version(self):
        full = "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\nThe town charter grants the river to the abbey."
        with tempfile.TemporaryDirectory(prefix="bm25-chat-bad-") as tmp:
            archive = Path(tmp) / "book"
            chunks_dir = archive / "chunks_adoc"
            chunks_dir.mkdir(parents=True)
            (chunks_dir / "chunk_001_Chapter_1.md").write_text(full, encoding="utf-8")
            (archive / "search_index.json").write_text(json.dumps({"format_version": 999, "num_docs": 1}), encoding="utf-8")
            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "What does the town charter say about the river?", top_n=1)
            self.assertEqual(len(hits), 1)



class Bm25CorrectnessTests(unittest.TestCase):
    def _make_doc(self, root: Path, name: str, chunks: dict, with_index: bool = False):
        import json as _json
        archive = root / name
        (archive / "chunks_adoc").mkdir(parents=True)
        (archive / "original.pdf").write_bytes(b"x")
        for fn, text in chunks.items():
            (archive / "chunks_adoc" / fn).write_text(text, encoding="utf-8")
        (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
        if with_index:
            import sys as _sys
            _sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "_python_scripts"))
            from utils import build_bm25_index
            docs = [(fn, text) for fn, text in chunks.items()]
            (archive / "search_index.json").write_text(_json.dumps(build_bm25_index(docs)), encoding="utf-8")
        return archive

    def test_short_relevant_chunk_outranks_long_keyword_stuffed_chunk(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            short = "# A\n\n*Source: x.pdf, pages 1-1*\n\nThe abbey owned the river charter."
            long = "# B\n\n*Source: x.pdf, pages 2-2*\n\nriver " + ("filler padding words unrelated content " * 400)
            self._make_doc(root, "book", {"c1.md": short, "c2.md": long})
            hits = DocumentChat(root).find_relevant_chunks("book", "river", top_n=2)
            self.assertEqual(hits[0]["file"].name, "c1.md")

    def test_precomputed_and_fallback_paths_match(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            chunks = {"c1.md": "# A\n\n*Source: x.pdf, pages 1-1*\n\napple banana cherry",
                      "c2.md": "# B\n\n*Source: x.pdf, pages 2-2*\n\napple apple date"}
            self._make_doc(root, "fallback", chunks, with_index=False)
            self._make_doc(root, "precomputed", chunks, with_index=True)
            a = [h["file"].name for h in DocumentChat(root).find_relevant_chunks("fallback", "apple", top_n=2)]
            b = [h["file"].name for h in DocumentChat(root).find_relevant_chunks("precomputed", "apple", top_n=2)]
            self.assertEqual(a, b)

    def test_multi_document_comparison_includes_every_document(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            docs = []
            for i in range(6):
                name = f"book{i}"
                self._make_doc(root, name, {"c1.md": f"# {name}\n\n*Source: x.pdf, pages 1-1*\n\ncommon term apple {name}"})
                docs.append(name)
            chat = DocumentChat(root)
            result = chat.prepare_question_payload(docs, "apple", top_n=10)
            evidence_docs = {s["document"] for s in result["sources"]}
            self.assertEqual(evidence_docs, set(docs))

    def test_chat_query_prints_chapter_and_page_range(self):
        import contextlib, io
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._make_doc(root / "data" / "archive", "book", {"c1.md": "# Chapter One\n\n*Source: x.pdf, pages 3-5*\n\nThe river charter."})
            sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "_python_scripts"))
            from processing.crunch import DataCruncher
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                DataCruncher(str(root)).chat_query("book", "river")
            out = buf.getvalue()
            self.assertIn("Citation:", out)
            self.assertIn("pages 3-5", out)
            self.assertIn("Chapter One", out)
            # Task 00218: results are numbered from 1, not 2.
            self.assertIn("--- Chunk 1 ", out)
            self.assertNotIn("--- Chunk 2 ", out)


class BackfillIndexTests(unittest.TestCase):
    def _make_archive(self, root, name="book", chunks=None):
        archive = root / name
        (archive / "chunks_adoc").mkdir(parents=True)
        (archive / "original.pdf").write_bytes(b"x")
        for fn, text in (chunks or {"c1.md": "# A\n\n*Source: x.pdf, pages 1-1*\n\napple banana"}).items():
            (archive / "chunks_adoc" / fn).write_text(text, encoding="utf-8")
        (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
        return archive

    def test_build_index_cli_is_idempotent_and_deterministic(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive_root = root / "data" / "archive"
            self._make_archive(archive_root, "book",
                               {"c1.md": "# A\n\n*Source: x.pdf, pages 1-1*\n\napple", "c2.md": "# B\n\n*Source: x.pdf, pages 2-2*\n\nbanana"})
            sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "_python_scripts"))
            from processing.crunch import DataCruncher
            dc = DataCruncher(str(root))
            first = dc.build_archive_search_index(archive_root / "book")
            self.assertEqual(first["status"], "built", first)
            index_file = archive_root / "book" / "search_index.json"
            self.assertTrue(index_file.is_file())
            content = index_file.read_text()
            second = dc.build_archive_search_index(archive_root / "book")
            self.assertEqual(second["status"], "unchanged", second)
            self.assertEqual(index_file.read_text(), content)
            # Chat reports an index hit (loads precomputed) after backfill.
            hits = DocumentChat(archive_root).find_relevant_chunks("book", "apple", top_n=1)
            self.assertTrue(hits)

    def test_legacy_output_index_is_not_mistaken_for_a_bm25_index(self):
        """Task 108: the index lives in the entry; `data/output/<name>_index.json` is a different artefact."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._make_archive(root / "data" / "archive", "book", {"c1.md": "# A\n\n*Source: x.pdf, pages 1-1*\n\napple"})
            output_dir = root / "data" / "output"
            output_dir.mkdir()
            (output_dir / "book_index.json").write_text(json.dumps(
                {"document": "book", "checksum": "x", "processed_at": "now",
                 "total_chunks": 1, "chunks": [{"title": "A", "start_page": 1}]}), encoding="utf-8")
            chat = DocumentChat(root / "data" / "archive")
            chat._lazy_build_search_index = lambda name: None   # isolate the lookup
            self.assertIsNone(chat.load_search_index("book"))
            # ... and once the entry carries one, it is found in place.
            DataCruncher(str(root)).build_archive_search_index(root / "data" / "archive" / "book")
            self.assertIsNotNone(chat.load_search_index("book"))

    def test_index_write_requires_a_manifest_refresh(self):
        """Task 108: integrity.json is checked against the entry's file list, so the
        index and the manifest have to be written in the same pass."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "data" / "archive" / "book"
            self._make_archive(root / "data" / "archive", "book",
                               {"c1.md": "# A\n\n*Source: x.pdf, pages 1-1*\n\napple"})
            source = archive / "original.pdf"
            digest = hashlib.sha256(source.read_bytes()).hexdigest()
            (archive / "cksum").write_text(f"{digest}  original.pdf\n", encoding="utf-8")
            (archive / "map.yaml").write_text(
                "entries:\n  - title: A\n    start_page: 1\n    end_page: 1\n", encoding="utf-8")
            dc = DataCruncher(str(root))
            dc._write_integrity_manifest(archive)
            self.assertTrue(dc._archive_entry_valid(archive))
            # A hand-written index, with no manifest refresh, breaks the file-list check.
            (archive / "search_index.json").write_text(json.dumps(build_bm25_index(
                [("c1.md", "apple")], ), indent=2), encoding="utf-8")
            self.assertFalse(dc._archive_entry_valid(archive))
            self.assertIn("Integrity manifest file list does not match archive source/map/chunk files",
                          dc._integrity_manifest_errors(archive))
            # --build-index writes both in one pass, so the entry is valid again.
            self.assertEqual(dc.build_archive_search_index(archive)["status"], "built")
            self.assertTrue(dc._archive_entry_valid(archive))

    def test_absent_rebuildable_index_is_not_an_error(self):
        """Task 108: search_index.json is gitignored, so a fresh clone has none."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "data" / "archive" / "book"
            self._make_archive(root / "data" / "archive", "book",
                               {"c1.md": "# A\n\n*Source: x.pdf, pages 1-1*\n\napple"})
            source = archive / "original.pdf"
            (archive / "cksum").write_text(
                f"{hashlib.sha256(source.read_bytes()).hexdigest()}  original.pdf\n", encoding="utf-8")
            (archive / "map.yaml").write_text(
                "entries:\n  - title: A\n    start_page: 1\n    end_page: 1\n", encoding="utf-8")
            dc = DataCruncher(str(root))
            # --build-index only refreshes a manifest that already exists, so start
            # from one the way a real entry does.
            dc._write_integrity_manifest(archive)
            dc.build_archive_search_index(archive)          # ... and it now records the index
            self.assertIn("search_index.json",
                          json.loads((archive / "integrity.json").read_text())["files"])
            self.assertTrue(dc._archive_entry_valid(archive))
            (archive / "search_index.json").unlink()        # ... and the file goes away
            self.assertEqual(dc._integrity_manifest_errors(archive), [])
            self.assertTrue(dc._archive_entry_valid(archive))
            # A non-rebuildable file going missing is still reported, not tolerated.
            (archive / "original.pdf").unlink()
            self.assertTrue(dc._integrity_manifest_errors(archive))
            self.assertFalse(dc._archive_entry_valid(archive))

    def test_lazy_first_query_builds_index_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._make_archive(root, "book", {"c1.md": "# A\n\n*Source: x.pdf, pages 1-1*\n\napple banana"})
            chat = DocumentChat(root)
            self.assertIsNotNone(chat.load_search_index("book"))
            self.assertTrue(any(k[0] == "book" for k in chat.search_index_cache if isinstance(k, tuple)),
                            chat.search_index_cache)
            # short negative cache populated, not repeated every query
            n = len(chat.search_index_cache)
            chat.load_search_index("book")
            self.assertEqual(len(chat.search_index_cache), n)

if __name__ == "__main__":
    unittest.main()
