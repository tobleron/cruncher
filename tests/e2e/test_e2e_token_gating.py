"""Task 023 E2E: exact token count + hard gating vs REAL live n_ctx (/props, /tokenize)."""
import json
import sys
import unittest
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, run_crunch, single_archive, n_ctx, LLM_BASE_URL, LLM_API_KEY  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "_python_scripts" / "chat"))
from budget import count_tokens, evaluate, deep_dive_allowed, output_reserve  # noqa: E402


def server_token_len(text):
    root = LLM_BASE_URL.rstrip("/")[:-3] if LLM_BASE_URL.rstrip("/").endswith("/v1") else LLM_BASE_URL.rstrip("/")
    req = urllib.request.Request(root + "/tokenize", data=json.dumps({"content": text}).encode(),
                                 headers={"Content-Type": "application/json", "Authorization": f"Bearer {LLM_API_KEY}"})
    with urllib.request.urlopen(req, timeout=10) as r:
        d = json.loads(r.read().decode())
    return len(d["tokens"])


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class TokenGatingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ctx = n_ctx()
        if not cls.ctx:
            raise unittest.SkipTest("n_ctx not discoverable")
        cls.proj = TempProject()
        sample = make_medium_pdf(cls.proj.dir / "data" / "input" / "m.pdf", 6)
        r = run_crunch(cls.proj, sample, "--force", "--polished")
        if r.returncode != 0:
            cls.proj.cleanup(); raise unittest.SkipTest(f"pipeline failed: {r.stderr[-300:]}")
        cls.archive = single_archive(cls.proj)
        cls.polished = (cls.archive / "_Polished.md").read_text(encoding="utf-8")

    @classmethod
    def tearDownClass(cls):
        cls.proj.cleanup()

    def test_real_n_ctx_and_exact_tokenize(self):
        self.assertGreater(self.ctx, 0)
        text = "The quick brown fox jumps over the lazy dog. This is real E2E text. " * 20
        n, exact = count_tokens(text, LLM_BASE_URL, LLM_API_KEY)
        self.assertTrue(exact, "should use live /tokenize exact")
        self.assertEqual(n, server_token_len(text), "count differs from server tokenization")
        # unreachable fallback labelled estimate
        n2, exact2 = count_tokens("abcd", "http://127.0.0.1:9/v1")
        self.assertFalse(exact2)

    def test_deep_dive_fits_real_polished_and_reserve(self):
        g = deep_dive_allowed(self.polished, "Answer only from document. Cite original page ranges.",
                              LLM_BASE_URL, LLM_API_KEY, n_ctx=self.ctx)
        self.assertTrue(g.exact)
        self.assertEqual(g.n_ctx, self.ctx)
        self.assertEqual(g.output_reserve, output_reserve(self.ctx))
        self.assertTrue(g.fits, f"small polished doc should fit n_ctx={self.ctx}: {g.breakdown}")
        self.assertEqual(g.required, g.system_tokens + g.document_tokens + g.history_tokens + g.mode_tokens + g.output_reserve)

    def test_too_big_and_unknown_block_live(self):
        huge = "needle " * 200000
        g = evaluate(huge, "sys", LLM_BASE_URL, LLM_API_KEY, n_ctx=self.ctx)
        self.assertFalse(g.fits, "oversized doc must be blocked")
        u = evaluate(self.polished, "sys", LLM_BASE_URL, LLM_API_KEY, n_ctx=None, discover=False)
        self.assertTrue(u.unknown_context); self.assertIsNone(u.available); self.assertFalse(u.fits)


if __name__ == "__main__":
    unittest.main()
