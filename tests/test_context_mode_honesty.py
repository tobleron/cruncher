"""The reported `context_mode` must describe what was actually injected (task 0102).

`raw-chunk-hybrid` used to be reported whenever a question asked for page-level
evidence, while `_hybrid_raw_with_summary_orientation` returned `None` — so the UI
was told about summary framing that was never built.
"""

import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from chat.chat import DocumentChat  # noqa: E402

RAW_QUESTION = "What exact words does the book use about the river on page 2?"
UNIQUE = "UNIQUE_PHRASE_RIVER_CHARTER_ABEY_12345"


class ContextModeHonestyTests(unittest.TestCase):
    def _build(self, with_summary: bool, docs=("book",), summary_len: int = 400):
        tmp = tempfile.TemporaryDirectory(prefix="data-cruncher-mode-")
        self.addCleanup(tmp.cleanup)
        archive = Path(tmp.name)
        for name in docs:
            entry = archive / name
            (entry / "chunks_adoc").mkdir(parents=True)
            (entry / "chunks_adoc" / "chapter_001.md").write_text(
                f"# Chapter One\n\n*Source: {name}.pdf, pages 2-2*\n\nThe river {UNIQUE}.",
                encoding="utf-8",
            )
            (entry / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            if with_summary:
                (entry / "_Summary.md").write_text(
                    "# Summary\n\n## Overview\n" + ("framing sentence. " * max(1, summary_len // 19)),
                    encoding="utf-8",
                )
                (entry / "summaries").mkdir(exist_ok=True)
                (entry / "summaries" / "summary.json").write_text(
                    json.dumps(
                        {"document": name.title(), "total_pages": 2,
                         "overall_summary": "Generated overview of the book.",
                         "chapter_summaries": [{"title": "Chapter One", "page_range": "1-2",
                                               "summary": "A river is discussed.", "chunk_file": "chapter_001.md"}]},
                        ensure_ascii=False),
                    encoding="utf-8",
                )
        return DocumentChat(archive), list(docs)

    def test_hybrid_when_summaries_frame_raw_evidence(self):
        chat, docs = self._build(with_summary=True)
        result = chat.prepare_question_payload(docs, RAW_QUESTION)
        evidence = result["context_evidence"]
        self.assertEqual(result["context_mode"], "raw-chunk-hybrid")
        self.assertIn("[SUMMARY ORIENTATION", evidence)      # framing is really injected
        self.assertIn("[SUMMARY: document=book]", evidence)
        self.assertIn(UNIQUE, evidence)                      # and so is the page-level evidence
        self.assertIn(UNIQUE, result["messages"][-1]["content"])

    def test_fallback_when_no_summary_exists(self):
        chat, docs = self._build(with_summary=False)
        result = chat.prepare_question_payload(docs, RAW_QUESTION)
        self.assertEqual(result["context_mode"], "raw-chunk-fallback")
        self.assertNotIn("[SUMMARY ORIENTATION", result["context_evidence"])
        self.assertIn(UNIQUE, result["context_evidence"])

    def test_fallback_when_budget_cannot_frame_every_document(self):
        """All-or-nothing: partial framing would misdescribe the uncovered documents."""
        chat, docs = self._build(with_summary=True, docs=("book", "second"), summary_len=3000)
        # A 4000-character chat budget leaves ~1000 for framing, so the first
        # document consumes it and the second cannot be framed.
        with mock.patch.dict(os.environ, {"DATA_CRUNCHER_LLM_MAX_CHAT_CHARS": "4000"}):
            result = chat.prepare_question_payload(docs, RAW_QUESTION)
        self.assertEqual(result["context_mode"], "raw-chunk-fallback")
        self.assertNotIn("[SUMMARY ORIENTATION", result["context_evidence"])

    def test_coverage_note_matches_the_label(self):
        hybrid = self._build(with_summary=True)[0].prepare_question_payload(["book"], RAW_QUESTION)
        plain = self._build(with_summary=False)[0].prepare_question_payload(["book"], RAW_QUESTION)
        self.assertIn("Complete generated summaries frame the answer", hybrid["context_evidence"])
        self.assertIn("Summary is unavailable for at least one selected document",
                      plain["context_evidence"])

    def test_summary_mode_is_unchanged(self):
        chat, docs = self._build(with_summary=True)
        overview = chat.prepare_question_payload(docs, "Give me an overview of this book")
        self.assertEqual(overview["context_mode"], "ingestion-summary")


if __name__ == "__main__":
    unittest.main()