"""Task 022 E2E: deep dive injects ENTIRE polished doc; needle-in-haystack; original-page citations, live."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "_python_scripts"))
from e2e_helpers import (live_llm_enabled,TempProject, llm_reachable, make_medium_epub, make_medium_pdf, run_crunch,
                         single_archive, LLM_BASE_URL, LLM_MODEL, LLM_API_KEY, n_ctx)  # noqa: E402

from chat.chat import DocumentChat  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class DeepDiveTests(unittest.TestCase):
    def test_medium_epub_needle_live(self):
        proj = TempProject()
        try:
            sample = make_medium_epub(proj.dir / "data" / "input" / "m.epub", 4, 300)
            r = run_crunch(proj, sample, "--force", "--polished")
            self.assertEqual(r.returncode, 0, r.stderr[-1000:] + r.stdout[-1000:])
            a = single_archive(proj)
            polished = (a / "_Polished.md").read_text(encoding="utf-8")
            self.assertRegex(polished, r"(?i)\*?schadenfreude\*?")  # needle planted in the medium EPUB (case/emphasis-tolerant)
            c = DocumentChat(a.parent); c.base_url = LLM_BASE_URL; c.model = LLM_MODEL; c.api_key = LLM_API_KEY
            res = c.deep_dive([a.name], "Which intentional non-English terms are preserved in Chapter 1? Cite the original page range.", n_ctx=n_ctx())
            self.assertTrue(res["allowed"], f"deep dive blocked: {res.get('reason')}")
            self.assertEqual(res["context_mode"], "deep-dive")
            answer = res["answer"] or ""
            self.assertTrue(answer.strip())
            self.assertRegex(answer, r"(?i)schadenfreude")
            self.assertRegex(answer, r"(?i)umwelt")
            # citation of original page range (not just 'summary')
            self.assertTrue(("page" in answer.lower()) and ("-" in answer or "–" in answer), f"no page-range citation: {answer[:400]}")
        finally:
            proj.cleanup()

    def test_medium_pdf_deep_dive_allowed_live(self):
        proj = TempProject()
        try:
            sample = make_medium_pdf(proj.dir / "data" / "input" / "m.pdf", 6)
            r = run_crunch(proj, sample, "--force", "--polished")
            self.assertEqual(r.returncode, 0, r.stderr[-1000:] + r.stdout[-1000:])
            a = single_archive(proj)
            c = DocumentChat(a.parent); c.base_url = LLM_BASE_URL; c.model = LLM_MODEL; c.api_key = LLM_API_KEY
            res = c.deep_dive([a.name], "Give a short overview of the chapters and cite their original page ranges.", n_ctx=n_ctx())
            self.assertTrue(res["allowed"], f"deep dive blocked: {res.get('reason')}")
            self.assertTrue((res["answer"] or "").strip())
        finally:
            proj.cleanup()


if __name__ == "__main__":
    unittest.main()
