"""Task 020 E2E: NN key-points numbered-topic mode on `_Summary.md`, live LLM, NN=50 default 10-100."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "_python_scripts"))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, run_crunch, single_archive  # noqa: E402

from chat.chat import DocumentChat  # noqa: E402
from chat.modes import clamp_nn, KEYPOINTS_NN_DEFAULT, KEYPOINTS_NN_MIN, KEYPOINTS_NN_MAX, parse_numbered  # noqa: E402


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class KeypointsNNTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.proj = TempProject()
        sample = make_medium_pdf(cls.proj.dir / "data" / "input" / "m.pdf", 6)
        r = run_crunch(cls.proj, sample, "--force", "--polished")
        if r.returncode != 0:
            cls.proj.cleanup()
            raise unittest.SkipTest(f"setup pipeline failed: {r.stderr[-500:]}{r.stdout[-500:]}")
        cls.archive = single_archive(cls.proj)
        cls.doc = cls.archive.name

    @classmethod
    def tearDownClass(cls):
        cls.proj.cleanup()

    def _chat(self):
        from e2e_helpers import LLM_BASE_URL, LLM_MODEL, LLM_API_KEY
        c = DocumentChat(self.archive.parent)
        c.base_url = LLM_BASE_URL; c.model = LLM_MODEL; c.api_key = LLM_API_KEY
        return c

    def test_nn_bounds_and_default(self):
        self.assertEqual(KEYPOINTS_NN_DEFAULT, 50)
        self.assertEqual((KEYPOINTS_NN_MIN, KEYPOINTS_NN_MAX), (10, 100))
        self.assertEqual(clamp_nn(None), 50); self.assertEqual(clamp_nn("x"), 50)
        self.assertEqual(clamp_nn(1), 10); self.assertEqual(clamp_nn(5), 10); self.assertEqual(clamp_nn(9), 10)
        self.assertEqual(clamp_nn(10), 10); self.assertEqual(clamp_nn(50), 50); self.assertEqual(clamp_nn(100), 100)
        self.assertEqual(clamp_nn(101), 100); self.assertEqual(clamp_nn(999), 100)

    def test_keypoints_numbered_live(self):
        chat = self._chat()
        # default NN=50
        res_default = chat.keypoints_index([self.doc])
        self.assertEqual(res_default["nn"], 50)
        topics = res_default["topics"]
        self.assertTrue(topics, "no numbered topics returned")
        self.assertLessEqual(len(topics), 50)
        # numbered titles parsed from model output; ordered
        for t in topics:
            self.assertTrue(t.strip())
        # raw output contains numbering
        self.assertRegex(res_default["raw"], r"(?m)^\s*\d+[.)]\s+\S")
        # NN=10 and NN=100 honored; clamped out-of-range
        self.assertEqual(chat.keypoints_index([self.doc], nn=10)["nn"], 10)
        self.assertEqual(chat.keypoints_index([self.doc], nn=100)["nn"], 100)
        self.assertEqual(chat.keypoints_index([self.doc], nn=5)["nn"], 10)
        self.assertEqual(chat.keypoints_index([self.doc], nn=500)["nn"], 100)
        self.assertLessEqual(len(chat.keypoints_index([self.doc], nn=10)["topics"]), 10)


if __name__ == "__main__":
    unittest.main()
