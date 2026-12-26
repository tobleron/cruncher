"""Task 019 E2E: same medium document + same SHA-256 checksum => reuse, no re-work, NO new LLM calls."""
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_helpers import live_llm_enabled, TempProject, llm_reachable, make_medium_pdf, make_medium_epub, run_crunch, single_archive  # noqa: E402

KEYS = ["_Polished.md", "_Summary.md"]


def snapshot(a: Path) -> dict:
    snap = {}
    for k in KEYS:
        snap[k] = (a / k).read_text(encoding="utf-8")
    snap["summary.json"] = (a / "summaries" / "summary.json").read_text(encoding="utf-8")
    snap["cksum"] = (a / "cksum").read_text(encoding="utf-8")
    snap["chunks"] = sorted(p.name for p in (a / "chunks_adoc").glob("*.md"))
    return snap


@unittest.skipUnless(live_llm_enabled(), "live local LLM not reachable")
class ChecksumCacheTests(unittest.TestCase):
    def _check_reuse(self, proj, sample, force_first=("--force", "--polished")):
        # first run: live
        r1 = run_crunch(proj, sample, *force_first)
        self.assertEqual(r1.returncode, 0, r1.stderr[-1000:] + r1.stdout[-1000:])
        a = single_archive(proj)
        before = snapshot(a)
        # second identical run, NO --force, AND LLM made UNREACHABLE: must reuse caches; no LLM calls; still succeed
        r2 = run_crunch(proj, sample, "--polished",
                        extra_env={"DATA_CRUNCHER_LLM_BASE_URL": "http://127.0.0.1:9/v1"})  # nothing listening
        self.assertEqual(r2.returncode, 0, f"cached reuse failed (would mean LLM call): {r2.stderr[-1000:]}{r2.stdout[-1000:]}")
        self.assertIn("cached", (r2.stdout + r2.stderr).lower())  # not re-processed raw
        after = snapshot(a)
        self.assertEqual(before, after, "artifacts not byte-identical on reuse")
        # same checksum keyed
        self.assertEqual(before["cksum"], after["cksum"])

    def test_medium_pdf_checksum_reuse_live(self):
        proj = TempProject()
        try:
            s = make_medium_pdf(proj.dir / "data" / "input" / "m.pdf", 6)
            self._check_reuse(proj, s)
        finally:
            proj.cleanup()

    def test_medium_epub_checksum_reuse_live(self):
        proj = TempProject()
        try:
            s = make_medium_epub(proj.dir / "data" / "input" / "m.epub", 4, 300)
            self._check_reuse(proj, s)
        finally:
            proj.cleanup()


if __name__ == "__main__":
    unittest.main()
