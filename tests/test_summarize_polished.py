import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "_python_scripts" / "summarizing"))

from summarize import DocumentSummarizer  # noqa: E402
from summarize_polished import polished_chapters_to_summary_inputs, summarize_polished  # noqa: E402

CHAPTER = """# Chapter 1: The Start

<!-- SOURCE PAGE RANGE (original): PDF physical pp. 3-8; printed pp. 1-6; title_page=3; chunk=chunk_001.md -->
**Source page range (original document):** PDF physical pages 3-8; printed pages 1-6; title_page=3; chunk=chunk_001.md.

Polished body sentence one. Polished body sentence two with a fact.
"""

INDEX = """# Index

<!-- SOURCE PAGE RANGE (original): PDF physical pp. 99-100; printed pp. not inferred/unknown -->
**Source page range (original document):** PDF physical pages 99-100; printed pages not inferred/unknown.

A; B; C.
"""


def make_archive(root: Path) -> Path:
    a = root / "data" / "archive" / "book_abc"
    ch = a / "polished_chapters"
    ch.mkdir(parents=True)
    (ch / "chunk_001.md").write_text(CHAPTER, encoding="utf-8")
    (ch / "chunk_002.md").write_text(INDEX, encoding="utf-8")
    (a / "map.yaml").write_text("document: book\ntotal_pdf_pages: 100\nentries: []\n", encoding="utf-8")
    return a


class InputsTests(unittest.TestCase):
    def test_inputs_from_polished_not_raw(self):
        with tempfile.TemporaryDirectory() as d:
            a = make_archive(Path(d))
            inputs = polished_chapters_to_summary_inputs(a)
        self.assertEqual(len(inputs), 2)
        first = inputs[0]
        self.assertEqual(first["title"], "Chapter 1: The Start")
        self.assertEqual(first["start_pdf_page"], 3)
        self.assertEqual(first["end_pdf_page"], 8)
        self.assertEqual(first["start_printed_page"], 1)
        self.assertEqual(first["end_printed_page"], 6)
        self.assertTrue(first["polished"])
        self.assertIn("Polished body sentence one", first["content"])  # polished text
        self.assertNotIn("*Source:", first["content"])
        self.assertNotIn("SOURCE PAGE RANGE (original)", first["content"])  # provenance comment stripped
        self.assertEqual(first["chunk_file"], "chunk_001.md")
        self.assertEqual(first["page_range"], "3-8")
        # index kept; printed unknown not invented
        idx = inputs[1]
        self.assertEqual(idx["page_range"], "99-100")
        self.assertIsNone(idx["start_printed_page"])


class SummarizePolishedTests(unittest.TestCase):
    def test_summary_from_polished_emits_summary_md_and_json(self):
        with tempfile.TemporaryDirectory() as d:
            a = make_archive(Path(d))
            summarizer = DocumentSummarizer()
            summarizer._complete = lambda prompt, context=None: "Faithful polished-chapter summary."  # noqa
            data = summarize_polished(a, summarizer=summarizer)
            self.assertEqual(data["total_chapters"], 2)
            self.assertTrue((a / "_Summary.md").is_file())
            self.assertTrue((a / "summaries" / "summary.json").is_file())
            self.assertTrue((a / "summaries" / "summary.md").is_file())  # not dropped
            # overall synthesized; scope says polished not raw
            self.assertIn("Faithful polished-chapter summary.", data["overall_summary"])
            self.assertTrue(all("polished" in c.get("summary_scope", "") for c in data["chapter_summaries"]))

    def test_no_polished_chapters_raises(self):
        with tempfile.TemporaryDirectory() as d:
            a = Path(d) / "data" / "archive" / "x"
            a.mkdir(parents=True)
            with self.assertRaises(RuntimeError):
                summarize_polished(a, summarizer=DocumentSummarizer())


if __name__ == "__main__":
    unittest.main()
