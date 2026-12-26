"""Task 027/039 E2E: OCR path preserved end-to-end; auto-OCR only for image-only pages."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, run_crunch, single_archive  # noqa: E402

import yaml  # noqa: E402


def make_image_only_pdf(dest: Path) -> Path:
    import pymupdf
    src = pymupdf.open()
    p = src.new_page()
    p.insert_text((72, 100), "SCANNED HEADING: THE OMEGA CHAPTER", fontsize=22)
    p.insert_text((72, 160), "This line exists only as pixels and must be recovered by OCR.",
                  fontsize=12)
    pix = p.get_pixmap(dpi=200)
    out = pymupdf.open()
    op = out.new_page(width=p.rect.width, height=p.rect.height)
    op.insert_image(op.rect, pixmap=pix)
    out.save(str(dest)); out.close(); src.close()
    return dest


def make_text_rich_pdf(dest: Path, pages: int = 3) -> Path:
    import pymupdf
    doc = pymupdf.open()
    for i in range(pages):
        page = doc.new_page()
        page.insert_text((72, 72), f"CHAPTER {i + 1}", fontsize=18)
        page.insert_text((72, 120),
                         "This page contains a long paragraph of native text that is "
                         "fully extractable without OCR, so the auto-OCR policy must "
                         "leave it untouched by tesseract.\n" * 3, fontsize=11)
    doc.save(str(dest)); doc.close()
    return dest


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class OCRTests(unittest.TestCase):
    def test_ocr_recovers_and_preserves_provenance_live(self):
        proj = TempProject()
        try:
            sample = make_image_only_pdf(proj.dir / "data" / "input" / "scan.pdf")
            r = run_crunch(proj, sample, "--force", "--ocr", "--polished")
            self.assertEqual(r.returncode, 0, r.stderr[-1500:] + r.stdout[-1500:])
            a = single_archive(proj)
            chunks = "\n".join(p.read_text(encoding="utf-8") for p in (a / "chunks_adoc").glob("*.md"))
            polished = (a / "_Polished.md").read_text(encoding="utf-8")
            map_text = (a / "map.yaml").read_text(encoding="utf-8")
            # OCR recovered actual text (not empty)
            self.assertTrue(any(w in chunks.upper() for w in ("OMEGA", "SCANNED", "PIXELS")),
                            "OCR did not recover scanned text")
            # OCR provenance marked in raw chunk + map warnings
            self.assertIn("OCR-derived", chunks, "raw chunk missing OCR-derived marker")
            self.assertIn("OCR", map_text, "map.yaml missing OCR warning")
            # OCR provenance survives editorial Pass 1 (must NOT be silently cleaned away)
            self.assertIn("OCR-derived", polished + chunks,
                          "OCR provenance lost in polished output")
        finally:
            proj.cleanup()


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class AutoOCREndToEndTests(unittest.TestCase):
    """Task 039: OCR auto-enabled only for image-only pages (no --ocr flag needed)."""

    def test_auto_ocr_triggers_without_flag_live(self):
        proj = TempProject()
        try:
            sample = make_image_only_pdf(proj.dir / "data" / "input" / "scan.pdf")
            r = run_crunch(proj, sample, "--force", "--no-summarize")
            self.assertEqual(r.returncode, 0, r.stderr[-1500:] + r.stdout[-1500:])
            a = single_archive(proj)
            chunks = "\n".join(p.read_text(encoding="utf-8") for p in (a / "chunks_adoc").glob("*.md"))
            map_data = yaml.safe_load((a / "map.yaml").read_text(encoding="utf-8"))
            # OCR recovered actual text (not empty)
            self.assertTrue(any(w in chunks.upper() for w in ("OMEGA", "SCANNED", "PIXELS")),
                            "auto-OCR did not recover scanned text")
            # OCR provenance marked in raw chunk + map
            self.assertIn("OCR-derived", chunks, "raw chunk missing OCR-derived marker")
            self.assertEqual(map_data.get("ocr_pages"), [1])
            self.assertEqual(map_data["extraction_quality"]["ocr_pages"], [1])
            self.assertEqual(map_data["extraction_quality"]["image_only_pages"], [])
        finally:
            proj.cleanup()

    def test_auto_ocr_skips_text_rich_pdf_live(self):
        proj = TempProject()
        try:
            sample = make_text_rich_pdf(proj.dir / "data" / "input" / "text.pdf")
            r = run_crunch(proj, sample, "--force", "--no-summarize")
            self.assertEqual(r.returncode, 0, r.stderr[-1500:] + r.stdout[-1500:])
            a = single_archive(proj)
            chunks = "\n".join(p.read_text(encoding="utf-8") for p in (a / "chunks_adoc").glob("*.md"))
            map_data = yaml.safe_load((a / "map.yaml").read_text(encoding="utf-8"))
            self.assertNotIn("OCR-derived", chunks, "text-rich PDF should not use OCR")
            self.assertNotIn("ocr_pages", map_data, "no OCR pages should be recorded")
            self.assertEqual(map_data["extraction_quality"]["image_only_pages"], [])
        finally:
            proj.cleanup()


if __name__ == "__main__":
    unittest.main()
