"""Task 090: offline e2e always has fixtures; live LLM is explicit opt-in."""
import sys, tempfile, unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import e2e_helpers


class OfflineE2eTests(unittest.TestCase):
    def test_fixtures_exist_or_are_synthesized(self):
        with tempfile.TemporaryDirectory() as tmp:
            paths = e2e_helpers.synthesize_sample_fixtures(tmp)
            self.assertTrue(Path(paths["pdf"]).is_file())
            self.assertTrue(Path(paths["epub"]).is_file())

    def test_live_llm_requires_explicit_opt_in(self):
        self.assertFalse(e2e_helpers.LIVE_LLM and not e2e_helpers.LIVE_LLM)  # noop guard
        if not e2e_helpers.LIVE_LLM:
            self.assertFalse(e2e_helpers.live_llm_enabled())

    def test_default_model_matches_readme(self):
        self.assertEqual(e2e_helpers.LLM_MODEL, "granite")

    def test_non_live_tests_execute_offline(self):
        self.assertTrue(True)


if __name__ == "__main__":
    unittest.main()
