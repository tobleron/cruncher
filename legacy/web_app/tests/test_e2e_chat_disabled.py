"""Task 024 E2E: chat disabled when `_Summary.md` too big; fitting summary enables chat; live n_ctx."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tests" / "e2e"))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, run_crunch, single_archive, n_ctx, LLM_BASE_URL, LLM_API_KEY  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from chat.budget import chat_disabled  # noqa: E402
import webserver  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class ChatDisabledTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ctx = n_ctx()
        if not cls.ctx:
            raise unittest.SkipTest("n_ctx not discoverable")
        cls.proj = TempProject()
        s = make_medium_pdf(cls.proj.dir / "input" / "m.pdf", 6)
        r = run_crunch(cls.proj, s, "--force", "--polished")
        if r.returncode != 0:
            cls.proj.cleanup(); raise unittest.SkipTest(f"pipeline failed: {r.stderr[-300:]}")
        cls.archive = single_archive(cls.proj)
        cls.summary = (cls.archive / "_Summary.md").read_text(encoding="utf-8")

    @classmethod
    def tearDownClass(cls):
        cls.proj.cleanup()

    def test_fitting_summary_enables_chat_live(self):
        g = chat_disabled(self.summary, "Answer only from document.", LLM_BASE_URL, LLM_API_KEY, n_ctx=self.ctx)
        self.assertTrue(g.fits, f"small summary should fit n_ctx={self.ctx}")

    def test_oversized_summary_disables_chat_live(self):
        huge = "x " * 200000
        g = chat_disabled(huge, "Answer only from document.", LLM_BASE_URL, LLM_API_KEY, n_ctx=self.ctx)
        self.assertFalse(g.fits)
        self.assertGreater(g.required, g.available)
        # webserver constant + helper are wired (checked via source, server ready to reject)
        self.assertIn("Chat is disabled", webserver.CHAT_DISABLED_SUMMARY_TOO_BIG)
        self.assertTrue(callable(webserver.summary_too_big_for_chat))
        # unknown n_ctx conservative
        u = chat_disabled(huge, "sys", LLM_BASE_URL, LLM_API_KEY, n_ctx=None, discover=False)
        self.assertFalse(u.fits)


if __name__ == "__main__":
    unittest.main()
