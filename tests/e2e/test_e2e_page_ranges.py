"""Task 026 E2E: per-chapter original page ranges match independent ground truth (PDF/EPUB)."""
import json
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, make_medium_epub, run_crunch, single_archive  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class PageRangeAccuracyTests(unittest.TestCase):
    def _check(self, proj, sample, expected):
        r = run_crunch(proj, sample, "--force", "--polished")
        self.assertEqual(r.returncode, 0, r.stderr[-800:] + r.stdout[-800:])
        a = single_archive(proj)
        polished = (a / "_Polished.md").read_text(encoding="utf-8")
        map_data = json.loads((a / "map.yaml").read_text(encoding="utf-8")) if False else None
        # independent ground truth: raw chunks carry source pages from extraction
        raw_headers = []
        for f in sorted((a / "chunks_adoc").glob("*.md")):
            txt = f.read_text(encoding="utf-8")
            m = re.search(r"\*Source:.*?pages (\d+)-(\d+)\*", txt)
            raw_headers.append((int(m.group(1)), int(m.group(2))) if m else None)
        self.assertTrue(raw_headers)
        emitted_all = re.findall(r"PDF physical pp\.\s*([^;]+);", polished)
        self.assertEqual(len(emitted_all), len(raw_headers), "page-range block count != raw chunk count")
        emitted = [m for m in re.findall(r"PDF physical pp\.\s*(\d+)-(\d+)", polished)]
        numeric_want = [w for w in raw_headers if w is not None]
        self.assertEqual(len(emitted), len(numeric_want), "numeric emitted ranges != numeric ground-truth ranges")
        for got, want in zip(emitted, numeric_want):
            self.assertEqual(tuple(map(int, got)), want, "emitted page range differs from extracted ground truth")
        for want in expected:
            self.assertTrue(any(g == want for g in emitted), f"expected ground-truth range {want} missing")
        # no invented numeric pages when source unknown
        for block in polished.split("<!-- SOURCE PAGE RANGE")[1:]:
            head = block.split("-->")[0]
            self.assertTrue("PDF physical pp. not inferred/unknown" in head or re.search(r"PDF physical pp\.\s*\d", head))
        return polished

    def test_medium_pdf_page_ranges_live(self):
        proj = TempProject()
        try:
            s = make_medium_pdf(proj.dir / "data" / "input" / "m.pdf", 4)
            self._check(proj, s, expected=[])
        finally:
            proj.cleanup()

    def test_medium_epub_source_pages_honest_live(self):
        proj = TempProject()
        try:
            s = make_medium_epub(proj.dir / "data" / "input" / "m.epub", 3, 200)
            p = self._check(proj, s, expected=[])
            self.assertIn("not inferred/unknown", p, "EPUB has no PDF physical pages; must stay unknown")
        finally:
            proj.cleanup()


if __name__ == "__main__":
    unittest.main()
