"""Task 039: automatic OCR, only when needed (image-only pages)."""

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))
sys.path.insert(0, str(ROOT / "_python_scripts" / "quality"))

import fitz  # noqa: E402
import yaml  # noqa: E402
from processing.crunch import DataCruncher  # noqa: E402


def make_image_only_pdf(dest: Path) -> Path:
    """Single-page PDF whose text exists only as pixels (rasterized)."""
    src = fitz.open()
    page = src.new_page()
    page.insert_text((72, 100), "SCANNED HEADING: THE OMEGA CHAPTER", fontsize=22)
    page.insert_text((72, 160), "This line exists only as pixels and must be recovered by OCR.",
                     fontsize=12)
    pix = page.get_pixmap(dpi=200)
    out = fitz.open()
    op = out.new_page(width=page.rect.width, height=page.rect.height)
    op.insert_image(op.rect, pixmap=pix)
    out.save(str(dest))
    out.close()
    src.close()
    return dest


def make_text_rich_pdf(dest: Path, pages: int = 3) -> Path:
    doc = fitz.open()
    for i in range(pages):
        page = doc.new_page()
        page.insert_text((72, 72), f"CHAPTER {i + 1}", fontsize=18)
        page.insert_text((72, 120),
                         "This page contains a long paragraph of native text that is "
                         "fully extractable without OCR, so the auto-OCR policy must "
                         "leave it untouched by tesseract.\n" * 3, fontsize=11)
    doc.save(str(dest))
    doc.close()
    return dest


class AutoOCRTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not shutil.which("tesseract"):
            raise unittest.SkipTest("tesseract executable not found")

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-ocr-auto-")
        self.root = Path(self.temp.name)
        self.cruncher = DataCruncher(str(self.root))

    def tearDown(self):
        self.temp.cleanup()

    def process(self, path, **kwargs):
        return self.cruncher.process_document(path, summarize=False, **kwargs)

    def find_archive(self):
        entries = [p for p in self.cruncher.archive_dir.iterdir()
                   if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(entries), 1, f"expected one archive, found {entries}")
        return entries[0]

    def read_chunks(self, archive):
        return "\n".join(p.read_text(encoding="utf-8") for p in (archive / "chunks_adoc").glob("*.md"))

    def read_map(self, archive):
        return yaml.safe_load((archive / "map.yaml").read_text(encoding="utf-8"))

    def test_auto_ocr_recovers_image_only_pdf_without_flag(self):
        path = make_image_only_pdf(self.root / "scan.pdf")
        result = self.process(path)
        self.assertEqual(result["status"], "processed", result)
        archive = self.find_archive()
        chunks = self.read_chunks(archive)
        self.assertIn("[OCR-derived text; physical page 1]", chunks,
                      "auto-OCR did not recover scanned page")
        self.assertTrue(any(w in chunks.upper() for w in ("OMEGA", "SCANNED", "PIXELS")),
                        "OCR did not recover scanned text")
        map_data = self.read_map(archive)
        self.assertEqual(map_data.get("ocr_pages"), [1])
        self.assertEqual(map_data["extraction_quality"]["ocr_pages"], [1])
        self.assertEqual(map_data["extraction_quality"]["image_only_pages"], [])
        self.assertFalse(any(w.startswith("Pages with images but little/no extractable text may need OCR")
                             for w in map_data["warnings"]))

    def test_auto_ocr_skips_text_rich_pdf(self):
        path = make_text_rich_pdf(self.root / "text.pdf")
        result = self.process(path)
        self.assertEqual(result["status"], "processed", result)
        archive = self.find_archive()
        chunks = self.read_chunks(archive)
        self.assertNotIn("OCR-derived", chunks, "text-rich PDF should not use OCR")
        map_data = self.read_map(archive)
        self.assertNotIn("ocr_pages", map_data, "no OCR pages should be recorded")
        self.assertEqual(map_data["extraction_quality"]["image_only_pages"], [])

    def test_no_ocr_disables_auto_ocr(self):
        path = make_image_only_pdf(self.root / "scan.pdf")
        result = self.process(path, ocr=False)
        self.assertEqual(result["status"], "processed", result)
        archive = self.find_archive()
        chunks = self.read_chunks(archive)
        self.assertNotIn("OCR-derived", chunks, "--no-ocr must disable auto-OCR")
        map_data = self.read_map(archive)
        self.assertNotIn("ocr_pages", map_data)
        self.assertEqual(map_data["extraction_quality"]["image_only_pages"], [1])
        self.assertTrue(any(w.startswith("Pages with images but little/no extractable text may need OCR")
                            for w in map_data["warnings"]))

    def test_ocr_force_enables_ocr(self):
        path = make_image_only_pdf(self.root / "scan.pdf")
        result = self.process(path, ocr=True)
        self.assertEqual(result["status"], "processed", result)
        archive = self.find_archive()
        chunks = self.read_chunks(archive)
        self.assertIn("[OCR-derived text; physical page 1]", chunks,
                      "--ocr must force OCR")
        map_data = self.read_map(archive)
        self.assertEqual(map_data.get("ocr_pages"), [1])
        self.assertEqual(map_data["extraction_quality"]["ocr_pages"], [1])


if __name__ == "__main__":
    unittest.main()
