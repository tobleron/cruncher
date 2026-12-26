"""Task 017 E2E: Pass-1 editorial fidelity (no content loss, provenance, non-English, not summary)."""
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, make_medium_epub, run_crunch, single_archive  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class Pass1FidelityTests(unittest.TestCase):
    def _polished_chapters(self, proj):
        a = single_archive(proj)
        raw = sorted((a / "chunks_adoc").glob("*.md"))
        pol = sorted((a / "polished_chapters").glob("*.md"))
        return a, raw, pol

    def _check(self, proj):
        a, raw, pol = self._polished_chapters(proj)
        self.assertTrue(pol, "no polished chapters")
        # order + count preserved vs raw
        self.assertEqual(len(pol), len(raw), "polished chapter count != raw chunk count")
        for pf in pol:
            md = pf.read_text(encoding="utf-8")
            self.assertRegex(md, r"(?m)^#\s+\S", "no proper chapter title")
            self.assertIn("SOURCE PAGE RANGE (original)", md, "no original page-range block")
            self.assertIn("PDF physical", md)
            self.assertIn("printed", md.lower())
            # unknown honesty: never invent numeric pages when unknown
            self.assertTrue(("not inferred/unknown" in md) or re.search(r"pp\.\s*\d", md), "pages neither real nor unknown")
        # aggregated _Polished.md ordered + nothing dropped
        agg = (a / "_Polished.md").read_text(encoding="utf-8")
        self.assertIn("no content removed", agg)
        return agg

    def test_medium_pdf_pass1_fidelity_live(self):
        proj = TempProject()
        try:
            sample = make_medium_pdf(proj.dir / "data" / "input" / "m.pdf", 8)
            r = run_crunch(proj, sample, "--force", "--polished", "--no-summarize")
            self.assertEqual(r.returncode, 0, r.stderr[-1200:] + r.stdout[-1200:])
            agg = self._check(proj)
            self.assertGreater(len(agg), 500, "polished output suspiciously short (summary-shrink?)")
        finally:
            proj.cleanup()

    def test_medium_epub_pass1_fidelity_and_non_english_live(self):
        proj = TempProject()
        try:
            sample = make_medium_epub(proj.dir / "data" / "input" / "m.epub", 6, 400)
            r = run_crunch(proj, sample, "--force", "--polished", "--no-summarize")
            self.assertEqual(r.returncode, 0, r.stderr[-1200:] + r.stdout[-1200:])
            agg = self._check(proj)
            # intentional non-English preserved verbatim (our medium EPUB embeds these terms)
            self.assertIn("schadenfreude", agg)
            self.assertIn("umwelt", agg)
        finally:
            proj.cleanup()


if __name__ == "__main__":
    unittest.main()
