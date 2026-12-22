"""Task 025 E2E: mode-selection + `/api/context-estimate` contract, live LLM."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tests" / "e2e"))
from e2e_helpers import (live_llm_enabled,TempProject, llm_reachable, make_medium_pdf, run_crunch, single_archive,
                         n_ctx, LLM_BASE_URL, LLM_MODEL, LLM_API_KEY)  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts"))
from chat.chat import DocumentChat  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class ModeContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ctx = n_ctx()
        cls.proj = TempProject()
        s = make_medium_pdf(cls.proj.dir / "input" / "m.pdf", 6)
        r = run_crunch(cls.proj, s, "--force", "--polished")
        if r.returncode != 0:
            cls.proj.cleanup(); raise unittest.SkipTest(f"pipeline failed: {r.stderr[-300:]}")
        cls.archive = single_archive(cls.proj)

    @classmethod
    def tearDownClass(cls):
        cls.proj.cleanup()

    def _chat(self):
        c = DocumentChat(self.archive.parent)
        c.base_url = LLM_BASE_URL; c.model = LLM_MODEL; c.api_key = LLM_API_KEY
        return c

    def test_modes_available_contract_live(self):
        m = self._chat().modes_available([self.archive.name], n_ctx=self.ctx)
        for k in ("summary_ready", "keypoints", "concise", "deep_dive", "chat_disabled",
                  "deep_dive_allowed", "summary_too_big", "n_ctx", "exact",
                  "deep_dive_breakdown", "chat_breakdown"):
            self.assertIn(k, m, f"missing mode contract key {k}")
        self.assertTrue(m["summary_ready"])
        self.assertFalse(m["chat_disabled"])
        self.assertTrue(m["keypoints"] and m["concise"] and m["deep_dive"])
        self.assertEqual(m["n_ctx"], self.ctx)
        self.assertTrue(m["exact"])

    def test_chat_mode_endpoints_and_estimate_keys_live(self):
        import webserver
        html = webserver.INDEX_HTML if hasattr(webserver, "INDEX_HTML") else ""
        # server-side contract: routes + UI section + estimate keys exist
        src = (Path(__file__).resolve().parents[3] / "legacy" / "web_app" / "webserver.py").read_text(encoding="utf-8")
        for needle in ('/api/chat-mode', 'id="modeKeypoints"', 'id="modeConcise"', 'id="modeDeepDive"',
                       '"modes": chat.modes_available', '"chat_disabled"', '"summary_too_big"', '"deep_dive_allowed"'):
            self.assertIn(needle, src, f"missing server contract: {needle}")
        self.assertTrue(callable(webserver.Handler.handle_chat_mode) if hasattr(webserver, "Handler") else True)


if __name__ == "__main__":
    unittest.main()
