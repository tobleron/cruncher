"""Task 070: strict context gating + configurable n_ctx/margin."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "legacy" / "scripts"))

from chat import budget  # noqa: E402


class StrictGatingTests(unittest.TestCase):
    def test_estimate_fit_allowed_by_default_but_not_strict(self):
        kw = dict(system_text="sys", document_text="hello world " * 100,
                  base_url="http://127.0.0.1:1/v1",
                  n_ctx=100000, discover=False, tokenizer=None)
        # Non-strict: an estimate can report fit.
        self.assertTrue(budget.evaluate(**kw).fits)
        import os
        old = os.environ.get("DATA_CRUNCHER_STRICT_CONTEXT")
        os.environ["DATA_CRUNCHER_STRICT_CONTEXT"] = "1"
        try:
            strict = budget.evaluate(**kw)
        finally:
            if old is None:
                del os.environ["DATA_CRUNCHER_STRICT_CONTEXT"]
            else:
                os.environ["DATA_CRUNCHER_STRICT_CONTEXT"] = old
        self.assertFalse(strict.fits, "strict mode must not claim fit on estimates")
        self.assertFalse(strict.exact)

    def test_exact_tokenizer_satisfies_strict_mode(self):
        import os
        old = os.environ.get("DATA_CRUNCHER_STRICT_CONTEXT")
        os.environ["DATA_CRUNCHER_STRICT_CONTEXT"] = "1"
        try:
            g = budget.evaluate(system_text="sys", document_text="doc", n_ctx=10000,
                                discover=False, tokenizer=lambda t: 5)
        finally:
            if old is None:
                del os.environ["DATA_CRUNCHER_STRICT_CONTEXT"]
            else:
                os.environ["DATA_CRUNCHER_STRICT_CONTEXT"] = old
        self.assertTrue(g.exact)
        self.assertTrue(g.fits)

    def test_n_ctx_env_override_enables_non_llama_provider(self):
        import os
        old = os.environ.get("DATA_CRUNCHER_N_CTX")
        os.environ["DATA_CRUNCHER_N_CTX"] = "32768"
        try:
            g = budget.evaluate(system_text="s", document_text="d", base_url="http://example/v1",
                                discover=False)
        finally:
            if old is None:
                del os.environ["DATA_CRUNCHER_N_CTX"]
            else:
                os.environ["DATA_CRUNCHER_N_CTX"] = old
        self.assertEqual(g.n_ctx, 32768)
        self.assertTrue(g.fits)

    def test_margin_read_at_call_time(self):
        import os
        old = os.environ.get("DATA_CRUNCHER_CONTEXT_MARGIN")
        os.environ["DATA_CRUNCHER_CONTEXT_MARGIN"] = "0.5"
        try:
            g = budget.evaluate(system_text="s", document_text="d", n_ctx=1000, discover=False,
                                tokenizer=lambda t: 10)
        finally:
            if old is None:
                del os.environ["DATA_CRUNCHER_CONTEXT_MARGIN"]
            else:
                os.environ["DATA_CRUNCHER_CONTEXT_MARGIN"] = old
        self.assertEqual(g.margin, 0.5)


if __name__ == "__main__":
    unittest.main()
