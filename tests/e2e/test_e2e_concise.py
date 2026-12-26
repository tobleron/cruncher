"""Task 021 E2E: concise summary reads `_Summary.md`, condenses further, no new facts, live LLM."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "_python_scripts"))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, make_medium_epub, run_crunch, single_archive, LLM_BASE_URL, LLM_MODEL, LLM_API_KEY  # noqa: E402

from chat.chat import DocumentChat  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class ConciseTests(unittest.TestCase):
    def _concise(self, proj, sample):
        r = run_crunch(proj, sample, "--force", "--polished")
        self.assertEqual(r.returncode, 0, r.stderr[-800:] + r.stdout[-800:])
        a = single_archive(proj)
        summary_md = (a / "_Summary.md").read_text(encoding="utf-8")
        c = DocumentChat(a.parent); c.base_url = LLM_BASE_URL; c.model = LLM_MODEL; c.api_key = LLM_API_KEY
        out = c.concise_summary([a.name])
        self.assertTrue(out.strip(), "empty concise output")
        self.assertLess(len(out), len(summary_md), "concise not shorter than _Summary.md")
        return out

    def test_medium_pdf_concise_live(self):
        proj = TempProject()
        try:
            self._concise(proj, make_medium_pdf(proj.dir / "data" / "input" / "m.pdf", 6))
        finally:
            proj.cleanup()

    def test_medium_epub_concise_live(self):
        proj = TempProject()
        try:
            self._concise(proj, make_medium_epub(proj.dir / "data" / "input" / "m.epub", 4, 300))
        finally:
            proj.cleanup()


if __name__ == "__main__":
    unittest.main()
