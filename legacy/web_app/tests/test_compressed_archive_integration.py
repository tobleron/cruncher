"""Task 031: integration tests for compressed-archive reuse in processing and chat."""

import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))

from processing.crunch import DataCruncher  # noqa: E402
from archive.compressed_store import is_compressed, ArchiveError  # noqa: E402
from chat.chat import DocumentChat  # noqa: E402
from webserver import summary_too_big_for_chat  # noqa: E402


def make_book(path: Path, content: str = None) -> Path:
    if content is None:
        content = (
            "Chapter One\nfirst section body with searchable terms about the alpha theory.\n\n"
            "Chapter Two\nsecond section body with different searchable content about the beta model.\n"
        )
    path.write_text(content, encoding="utf-8")
    return path


class CompressedArchiveIntegrationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-compressed-")
        self.root = Path(self.temp.name)
        self.cruncher = DataCruncher(str(self.root))
        self.book = make_book(self.root / "book.txt")

    def tearDown(self):
        self.temp.cleanup()

    def process(self, **kwargs):
        return self.cruncher.process_document(self.book, summarize=False, **kwargs)

    def find_archive(self):
        entries = [p for p in self.cruncher.archive_dir.iterdir()
                   if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(entries), 1, f"expected one archive, found {entries}")
        return entries[0]

    def test_compressed_archive_layout(self):
        result = self.process(compress=True)
        self.assertEqual(result["status"], "processed", result)
        archive = self.find_archive()
        self.assertTrue(is_compressed(archive))
        self.assertTrue((archive / "cksum").is_file(), "cksum must stay plain")
        self.assertTrue((archive / "manifest.json").is_file())
        self.assertTrue((archive / "payload.lzma").is_file())
        # Loose files should be packed away.
        self.assertFalse((archive / "map.yaml").is_file())
        self.assertFalse((archive / "chunks").is_dir())
        self.assertFalse(list(archive.glob("original.*")))

    def test_compressed_archive_cache_detection(self):
        self.process(compress=True)
        result = self.process(compress=True)
        self.assertEqual(result["status"], "cached", result)

    def test_chat_reads_from_compressed_payload(self):
        self.process(compress=True)
        archive = self.find_archive()
        doc_name = archive.name
        chat = DocumentChat(self.cruncher.archive_dir)
        chunks = chat.find_relevant_chunks(doc_name, "alpha theory")
        self.assertTrue(chunks, "expected relevant chunks from compressed payload")
        # Chunks should be readable content.
        self.assertTrue(any(c.get("content") for c in chunks), "chunks should have content")

    def test_compressed_archive_integrity_failure_explicit(self):
        self.process(compress=True)
        archive = self.find_archive()
        # Corrupt the payload.
        payload = archive / "payload.lzma"
        data = payload.read_bytes()
        payload.write_bytes(data[:10] + b"\xff\xff\xff" + data[13:])
        self.assertFalse(self.cruncher._archive_entry_valid(archive),
                         "corrupt compressed archive must be invalid")

    def test_compressed_archive_checksum_match_is_cached(self):
        self.process(compress=True)
        archive = self.find_archive()
        checksum = self.cruncher.compute_checksum(self.book)
        entry = self.cruncher.find_archive_entry(checksum)
        self.assertEqual(entry, archive, "same checksum must resolve to the existing archive")

    def test_legacy_and_compressed_coexist(self):
        self.process(compress=False)
        legacy = self.find_archive()
        self.assertFalse(is_compressed(legacy))

        # A second, distinct document, compressed.
        self.book2 = make_book(self.root / "book2.txt",
                               "Chapter One\nbook two section body about gamma.\n\nChapter Two\nbook two more content about delta.\n")
        self.cruncher.process_document(self.book2, summarize=False, compress=True)
        entries = [p for p in self.cruncher.archive_dir.iterdir()
                   if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(entries), 2)
        self.assertTrue(any(is_compressed(e) for e in entries))
        self.assertTrue(any(not is_compressed(e) for e in entries))

    def test_compressed_archive_missing_payload_is_invalid(self):
        self.process(compress=True)
        archive = self.find_archive()
        (archive / "payload.lzma").unlink()
        self.assertFalse(self.cruncher._archive_entry_valid(archive))

    def test_summary_gate_reads_what_chat_resolves(self):
        """task 0104: the size gate must see the summary chat answers from."""
        self.process(compress=False)
        archive = self.find_archive()
        (archive / "_Summary.md").write_text(
            "# Summary\n\nSUMMARY_MARKER complete generated overview.\n", encoding="utf-8"
        )
        migrated = self.cruncher.migrate_archive_to_compressed(archive)
        self.assertEqual(migrated["status"], "ok", migrated)
        self.assertTrue(is_compressed(archive))

        chat = DocumentChat(self.cruncher.archive_dir)
        resolved = chat._summary_md(archive.name)
        self.assertIn("SUMMARY_MARKER", resolved, "chat must read the packed summary")

        captured = {}

        def fake_chat_disabled(summary_text, system_prompt, base_url, api_key, n_ctx=None):
            captured["summary"] = summary_text
            return SimpleNamespace(fits=True, exact=True, breakdown={})

        with mock.patch("chat.budget.chat_disabled", fake_chat_disabled), \
             mock.patch("webserver.discover_llm_info", lambda *a, **k: {"n_ctx": 200000}):
            too_big = summary_too_big_for_chat([archive.name], chat)

        self.assertFalse(too_big)
        self.assertIn("SUMMARY_MARKER", captured.get("summary", ""),
                      "the gate must consult the resolved summary, not an empty plain-directory read")
        self.assertEqual(captured["summary"], resolved)

    def test_verify_checksum_on_compressed_entry(self):
        # Task 00205: `sha256sum -c cksum` inside a compressed entry names a
        # file that lives in payload.lzma; --verify-checksum resolves first.
        import contextlib, io
        self.process(compress=True)
        archive = self.find_archive()
        self.assertTrue(is_compressed(archive))
        self.assertFalse((archive / "original.txt").exists())
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            ok = self.cruncher.verify_checksum(archive.name)
        self.assertTrue(ok, buf.getvalue())
        self.assertIn("OK", buf.getvalue())
        self.assertIn("payload.lzma", buf.getvalue())

    def test_verify_checksum_on_uncompressed_entry_and_tampered_cksum(self):
        import contextlib, io
        self.process(compress=False)
        archive = self.find_archive()
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            self.assertTrue(self.cruncher.verify_checksum(archive.name))
        self.assertIn("OK", buf.getvalue())
        # A wrong digest in cksum must fail, in sha256sum -c shape.
        (archive / "cksum").write_text("0" * 64 + "  original.txt\n", encoding="utf-8")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            ok = self.cruncher.verify_checksum(archive.name)
        self.assertFalse(ok)
        self.assertIn("FAILED", buf.getvalue())

    def test_verify_archive_names_compressed_not_legacy(self):
        # Task 00205: a compressed entry has no integrity.json by design;
        # verify_archive must not call it legacy.
        import contextlib, io
        self.process(compress=True)
        archive = self.find_archive()
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            ok = self.cruncher.verify_archive(archive.name)
        out = buf.getvalue()
        self.assertTrue(ok, out)
        self.assertIn("Compressed entry", out)
        self.assertNotIn("legacy archive", out)


if __name__ == "__main__":
    unittest.main()
