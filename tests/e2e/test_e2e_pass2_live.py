"""Task 018 E2E: Pass-2 summaries FROM polished chapters, live LLM, medium PDF + EPUB."""
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, make_medium_epub, run_crunch, single_archive  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class Pass2LiveTests(unittest.TestCase):
    def _check(self, proj):
        a = single_archive(proj)
        self.assertTrue((a / "_Polished.md").is_file())
        self.assertTrue((a / "_Summary.md").is_file())
        data = json.loads((a / "summaries" / "summary.json").read_text(encoding="utf-8"))
        chapters = data.get("chapter_summaries", [])
        self.assertGreaterEqual(len(chapters), 1)
        # per-chapter separate summaries + overall synthesis + key topics
        for c in chapters:
            self.assertTrue(str(c.get("summary", "")).strip(), "empty chapter summary")
            self.assertIn("polished", c.get("summary_scope", ""), "scope not 'polished not raw'")
            self.assertIn("page_range", c)
        self.assertTrue(str(data.get("overall_summary", "")).strip(), "no overall synthesis")
        self.assertIn("summary_method", data)
        self.assertTrue((a / "summaries" / "summary.md").is_file())  # not dropped
        # summaries derive from POLISHED, and are shorter than polished source
        polished = (a / "_Polished.md").read_text(encoding="utf-8")
        self.assertLess(len(data["overall_summary"]), len(polished))
        return data

    def test_medium_pdf_pass2_live(self):
        proj = TempProject()
        try:
            s = make_medium_pdf(proj.dir / "data" / "input" / "m.pdf", 6)
            r = run_crunch(proj, s, "--force", "--polished")
            self.assertEqual(r.returncode, 0, r.stderr[-1200:] + r.stdout[-1200:])
            self._check(proj)
        finally:
            proj.cleanup()

    def test_medium_epub_pass2_live(self):
        proj = TempProject()
        try:
            s = make_medium_epub(proj.dir / "data" / "input" / "m.epub", 4, 300)
            r = run_crunch(proj, s, "--force", "--polished")
            self.assertEqual(r.returncode, 0, r.stderr[-1200:] + r.stdout[-1200:])
            self._check(proj)
        finally:
            proj.cleanup()


if __name__ == "__main__":
    unittest.main()
