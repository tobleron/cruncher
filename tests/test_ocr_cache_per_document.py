"""OCR cache keying (task 0103).

The cache key read `getattr(self, "_current_checksum", "")` — an attribute nothing
assigned — so every document shared one key and a second book could be served the
first book's page text. Silent, and wrong.
"""

import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "legacy" / "scripts"))

import processing.crunch as crunch  # noqa: E402

HAS_PYMUPDF = crunch.HAS_PYMUPDF


class _Completed:
    def __init__(self, payload: bytes):
        self.returncode = 0
        self.stdout = payload
        self.stderr = b""


def _image_only_pdf(path: Path):
    """A PDF whose pages carry geometry but no extractable text."""
    doc = crunch.fitz.open()
    for _ in range(2):
        page = doc.new_page(width=300, height=200)
        page.draw_rect(crunch.fitz.Rect(10, 10, 290, 190), color=(0, 0, 0), fill=(0.6, 0.6, 0.6))
    doc.save(str(path))
    doc.close()


@unittest.skipUnless(HAS_PYMUPDF, "pymupdf is not installed")
@unittest.skipUnless(shutil.which("tesseract"), "tesseract binary not on PATH (the which() gate precedes the mocked run)")
class OcrCachePerDocumentTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-ocr-")
        self.root = Path(self.temp.name)
        self.cruncher = crunch.DataCruncher(str(self.root))
        self.cruncher.ocr_enabled = True
        self.cruncher._ocr_policy = True
        self.calls = []

        def fake_run(argv, **kwargs):
            # One deterministic answer per call, so a cache hit is observable:
            # a reused key would answer with the *previous* document's text.
            marker = f"MARKER-{len(self.calls) + 1}"
            self.calls.append(marker)
            return _Completed(marker.encode("utf-8"))

        patcher = mock.patch.object(crunch.subprocess, "run", fake_run)
        patcher.start()
        self.addCleanup(patcher.stop)

    def tearDown(self):
        self.temp.cleanup()

    def test_two_documents_do_not_share_page_text(self):
        first = self.root / "book_a.pdf"
        second = self.root / "book_b.pdf"
        _image_only_pdf(first)
        _image_only_pdf(second)

        text_a = self.cruncher.extract_pdf_text(first)
        text_b = self.cruncher.extract_pdf_text(second)

        self.assertIn("MARKER-1", text_a)
        self.assertIn("MARKER-3", text_b)          # pages 3-4 of the second document
        self.assertNotIn("MARKER-1", text_b)       # nothing carried over from book A
        self.assertEqual(len(self.calls), 4)       # every page was OCR'd, not served from cache

    def test_cache_keys_are_per_document(self):
        first = self.root / "book_a.pdf"
        second = self.root / "book_b.pdf"
        _image_only_pdf(first)
        _image_only_pdf(second)

        self.cruncher.extract_pdf_text(first)
        self.cruncher.extract_pdf_text(second)

        keys = list(self.cruncher._ocr_cache)
        self.assertEqual(len(keys), 4)
        documents = {key[0] for key in keys}
        self.assertEqual(len(documents), 2)        # two distinct document identities
        self.assertTrue(all(isinstance(key[0], str) and key[0] for key in keys))

    def test_document_key_is_memoised_per_path(self):
        first = self.root / "book_a.pdf"
        _image_only_pdf(first)
        with mock.patch.object(self.cruncher, "compute_checksum", return_value="checksum-a") as hashed:
            self.assertEqual(self.cruncher._document_cache_key(first), "checksum-a")
            self.assertEqual(self.cruncher._document_cache_key(first), "checksum-a")
            self.assertEqual(hashed.call_count, 1)  # hashed once, then cached

    def test_unreadable_file_falls_back_to_the_path(self):
        missing = self.root / "absent.pdf"
        with mock.patch.object(self.cruncher, "compute_checksum", side_effect=OSError("no such file")):
            self.assertEqual(self.cruncher._document_cache_key(missing), str(missing))

    def test_process_document_resets_the_cache(self):
        source = self.root / "book_a.pdf"
        _image_only_pdf(source)
        self.cruncher._ocr_cache[("stale", 1, "eng", 2)] = "[OCR-derived text]"
        self.cruncher._ocr_pages.add(1)
        self.cruncher._tesseract_warned = True
        self.cruncher.process_document(source, summarize=False)
        self.assertEqual(self.cruncher._ocr_cache, {})
        self.assertEqual(self.cruncher._ocr_pages, set())
        self.assertFalse(self.cruncher._tesseract_warned)


if __name__ == "__main__":
    unittest.main()