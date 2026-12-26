"""Task 016 E2E harness: full 3-pass pipeline on a medium PDF AND medium EPUB vs live local LLM."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_helpers import (live_llm_enabled,  # noqa: E402
    TempProject, llm_reachable, n_ctx, make_medium_pdf, make_medium_epub,
    run_crunch, single_archive, MEDIUM_PDF_NAME, MEDIUM_EPUB_NAME,
)

ARTIFACTS = ["cksum", "map.yaml", "chunks_adoc", "_Polished.md", "polished_chapters",
             "_Summary.md", "summaries", "integrity.json"]


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable at DATA_CRUNCHER_LLM_BASE_URL")
class E2EHarnessTests(unittest.TestCase):
    def test_live_llm_and_context(self):
        self.assertTrue(llm_reachable())
        self.assertIsNotNone(n_ctx(), "n_ctx not discoverable from /props")

    def _run_full(self, make_sample, name):
        proj = TempProject()
        try:
            sample = make_sample(proj.dir / "data" / "input" / name)
            res = run_crunch(proj, sample, "--force", "--polished")
            self.assertEqual(res.returncode, 0, f"crunch failed:\nSTDOUT{res.stdout[-1500:]}\nSTDERR{res.stderr[-1500:]}")
            a = single_archive(proj)
            for art in ARTIFACTS:
                self.assertTrue((a / art).exists(), f"missing artifact {art} in {a}")
            self.assertTrue(list((a / "chunks_adoc").glob("*.md")), "no chunks")
            self.assertTrue(list((a / "polished_chapters").glob("*.md")), "no polished chapters")
            self.assertTrue((a / "summaries" / "summary.json").is_file(), "no summary.json")
            self.assertTrue((a / "summaries" / "summary.md").is_file(), "no summary.md")
            # original preserved
            self.assertTrue(any((a).glob("original.*")), "no original copy")
            return a
        finally:
            proj.cleanup()

    def test_medium_pdf_full_pipeline_live(self):
        a = self._run_full(lambda d: make_medium_pdf(d, 8), MEDIUM_PDF_NAME)
        self.assertTrue(a.name)

    def test_medium_epub_full_pipeline_live(self):
        a = self._run_full(lambda d: make_medium_epub(d, 6, 400), MEDIUM_EPUB_NAME)
        self.assertTrue(a.name)


if __name__ == "__main__":
    unittest.main()
