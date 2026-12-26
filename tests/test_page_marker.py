"""The page separator is pipeline text, not chat text (task 00186).

Two paths serve chunk text to the reader — the library open (the Rust relay, covered by
`cargo test`) and the Search card's snippet (`_python_scripts/web_docs.py`) — and both take the same
decision, so this suite covers the Python half and asserts the two stay in step.

**The Rust half is read across the whole `ui/src` tree, not one file** (task 00245). Task
`00233` split `main.rs` into ten modules and moved `PAGE_MARKER` and `strip_page_markers` into
`library.rs`; these two tests were pinned to `main.rs` and failed on the move, asserting nothing
about the agreement they exist for. What has to stay in step is the *marker string* and the
*call site*, wherever the module that holds them lives.
"""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "_python_scripts"))

from web_docs import PAGE_MARKER, strip_page_markers  # noqa: E402


def rust_side() -> str:
    """Every Rust source the relay is built from, as one text."""
    return "\n".join(
        p.read_text(encoding="utf-8") for p in sorted((ROOT / "ui" / "src").glob("*.rs"))
    )


class StripPageMarkers(unittest.TestCase):
    def test_the_marker_leaves_and_the_seam_stays(self):
        served = strip_page_markers("one page\n\n--- PAGE BREAK ---\n\nnext page\n")
        self.assertEqual(served, "one page\n\nnext page\n")
        self.assertNotIn("PAGE BREAK", served)

    def test_a_run_of_seams_collapses_to_one_break(self):
        self.assertEqual(strip_page_markers("a\n\n\n--- PAGE BREAK ---\n\n\n\nb\n"), "a\n\nb\n")

    def test_indentation_survives_the_removal(self):
        # Leading whitespace is content inside a list or a fenced block.
        self.assertEqual(
            strip_page_markers("- item\n\n--- PAGE BREAK ---\n\n  indented\n"),
            "- item\n\n  indented\n",
        )

    def test_text_without_the_marker_is_untouched(self):
        source = "# Title\n\n## Contents\n\n1. First\n"
        self.assertEqual(strip_page_markers(source), source)

    def test_empty_input(self):
        self.assertEqual(strip_page_markers(""), "")
        self.assertEqual(strip_page_markers(None), "")

    def test_a_marker_that_is_not_a_whole_line_stays(self):
        # The separator is a line of its own; prose that mentions it is content.
        served = strip_page_markers("the file prints --- PAGE BREAK --- inside a code fence\n")
        self.assertIn("--- PAGE BREAK ---", served)


class BothPathsAgree(unittest.TestCase):
    """The Rust side is the one the reader sees; this keeps the two from drifting."""

    def test_the_marker_string_is_the_same(self):
        self.assertIn(f'const PAGE_MARKER: &str = "{PAGE_MARKER}";', rust_side())

    def test_both_sides_strip_it_on_the_way_out(self):
        rust = rust_side()
        web_docs = (ROOT / "_python_scripts" / "web_docs.py").read_text(encoding="utf-8")
        self.assertIn("fn strip_page_markers", rust)
        self.assertIn("strip_page_markers(&body)", rust)
        self.assertIn("strip_page_markers(content)", web_docs)

    def test_the_archive_keeps_it(self):
        # The marker is load-bearing in the chunk markdown; neither path writes to the archive.
        chunks = sorted((ROOT / "data" / "archive").glob("*/chunks_adoc/*.md"))
        if not chunks:
            # Slim/public clones carry no library chunks (task 00221) — premise absent here.
            self.skipTest("no archived chunks in this checkout — premise absent")
        carrying = sum(1 for p in chunks[:400] if PAGE_MARKER in p.read_text(encoding="utf-8", errors="replace"))
        self.assertGreater(carrying, 0, "no archived chunk carries the marker — the premise is gone")


if __name__ == "__main__":
    unittest.main()