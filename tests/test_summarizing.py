"""Regression checks for bounded, local-LLM-only summarization."""

import json
import sys
import tempfile
import unittest
import urllib.error
from pathlib import Path
from unittest.mock import patch
import os

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts" / "summarizing"))
sys.path.insert(0, str(ROOT / "_python_scripts" / "processing"))

from summarize import DocumentSummarizer
# (task 00113: detailed_summarizer.py deleted — a compat CLI wrapping
# DocumentSummarizer with no caller anywhere in _python_scripts/ or the docs;
# its one legacy-chunk test went with it.)


class SummarizerRegressionTests(unittest.TestCase):
    def test_large_source_is_split_losslessly_then_synthesized_by_llm(self):
        summarizer = DocumentSummarizer()
        summarizer.max_source_chars = 12
        source = "Alpha section.\n\nBeta evidence.\n\nGamma conclusion."
        pieces = summarizer._split_preserving_text(source, summarizer.max_source_chars)
        self.assertEqual("".join(pieces), source)
        self.assertTrue(all(len(piece) <= 12 for piece in pieces))

        calls = []
        def fake_complete(prompt, context=None):
            calls.append(prompt)
            return "section summary" if "Sequential source-part summary" not in prompt else "synthesized summary"
        summarizer._complete = fake_complete
        result = summarizer.summarize_chunk(source, "Fixture", max_words=50)

        self.assertEqual(result, "synthesized summary")
        self.assertEqual(len(calls), len(pieces) + 1)
        self.assertTrue(all("SOURCE:" in prompt for prompt in calls[:-1]))
        self.assertIn("Sequential source-part summary", calls[-1])

    def test_transient_local_endpoint_failures_retry_then_succeed(self):
        summarizer = DocumentSummarizer()

        class Reply:
            def __enter__(self): return self
            def __exit__(self, *args): return False
            def read(self):
                return json.dumps({"choices": [{"message": {"content": "grounded summary"}}]}).encode()

        attempts = []
        def fake_open(request, timeout):
            attempts.append(request)
            if len(attempts) < 3:
                raise urllib.error.URLError("temporary local server overload")
            return Reply()

        with patch("summarize.urllib.request.urlopen", side_effect=fake_open), patch("summarize.time.sleep"):
            answer = summarizer._complete("test prompt")
        self.assertEqual(answer, "grounded summary")
        self.assertEqual(len(attempts), 3)

    def test_timeout_is_not_retried_and_uses_configured_seconds(self):
        # Task 00217: a timed-out request fails fast (no 3x retry), and the
        # configured timeout reaches urlopen and the error message.
        import socket
        summarizer = DocumentSummarizer(timeout_seconds=7)
        attempts = []
        timeouts = []
        def fake_open(request, timeout):
            attempts.append(request)
            timeouts.append(timeout)
            raise socket.timeout("timed out")
        with patch("summarize.urllib.request.urlopen", side_effect=fake_open), patch("summarize.time.sleep"):
            with self.assertRaises(RuntimeError) as ctx:
                summarizer._complete("test prompt", context="chapter 'One'")
        self.assertEqual(len(attempts), 1, "timeouts must not be retried")
        self.assertEqual(timeouts, [7])
        self.assertIn("timed out after 7 s", str(ctx.exception))
        self.assertIn("chapter 'One'", str(ctx.exception))

    def test_timeout_default_comes_from_env(self):
        with patch.dict("os.environ", {"DATA_CRUNCHER_LLM_TIMEOUT_SECONDS": "42"}):
            self.assertEqual(DocumentSummarizer().timeout_seconds, 42)
        self.assertEqual(DocumentSummarizer(timeout_seconds=9).timeout_seconds, 9)

    def test_all_sections_failed_skips_synthesis_and_reports_zero_completed(self):
        # Task 00217: with nothing summarized there is nothing to synthesize;
        # the run records every failure instead of dying on the overview call.
        summarizer = DocumentSummarizer()
        calls = []
        def failing(prompt, context=None):
            calls.append(prompt)
            raise RuntimeError("request timed out after 7 s")
        summarizer._complete = failing
        result = summarizer.generate_document_summary(
            [{"name": "a.md", "title": "One", "content": "alpha source", "page_range": "1-2"},
             {"name": "b.md", "title": "Two", "content": "beta source", "page_range": "3-4"}],
            {"document": "Fixture", "total_pages": 4},
        )
        self.assertEqual(result["completed_sections"], 0)
        self.assertEqual(result["total_sections"], 2)
        self.assertFalse(result["complete"])
        self.assertEqual([f["title"] for f in result["failed_sections"]], ["One", "Two"])
        # Task 00234 step 5: the overview is honestly empty with the reason
        # recorded, not a sentence that reads like a summary.
        self.assertEqual(result["overall_summary"], "")
        self.assertEqual(result["overall_summary_status"], "no section summaries available")
        self.assertEqual(len(calls), 2, "no synthesis call when zero sections completed")
        for item in result["chapter_summaries"]:
            self.assertEqual(item["summary"], "")
            self.assertFalse(item["summary_available"])
        self.assertEqual(result["llm"]["timeout_seconds"], summarizer.timeout_seconds)

    def test_process_document_all_summaries_failed_publishes_nothing_and_reports(self):
        # Task 00217 at pipeline level: 0 completed sections -> no summary
        # pair is published, the archive (chunks) still commits, and the
        # returned status is summarize_failed (CLI exits non-zero).
        sys.path.insert(0, str(ROOT / "_python_scripts"))
        from processing.crunch import DataCruncher

        saved = []
        class FakeSummarizer:
            def __init__(self, timeout_seconds=None):
                self.timeout_seconds = timeout_seconds
            def generate_document_summary(self, chunks, map_data, progress_callback=None):
                return {
                    "completed_sections": 0, "total_sections": len(chunks),
                    "complete": False, "partial": False,
                    "failed_sections": [{"title": c["title"], "error": "request timed out after 7 s"} for c in chunks],
                    "chapter_summaries": [],
                }
            def save_summaries(self, summary_data, path):
                saved.append(path)

        with tempfile.TemporaryDirectory(prefix="summary-allfail-") as tmp:
            root = Path(tmp)
            book = root / "book.txt"
            book.write_text("Chapter One\nalpha body about the river charter.\n\nChapter Two\nbeta body about the abbey.\n", encoding="utf-8")
            cruncher = DataCruncher(str(root))
            with patch("summarize.DocumentSummarizer", FakeSummarizer):
                result = cruncher.process_document(book, summarize=True)
            self.assertEqual(result["status"], "summarize_failed", result)
            self.assertEqual(result["summaries"]["completed"], 0)
            self.assertEqual(saved, [], "no summary pair may be published when nothing was summarized")
            archive = Path(result["archive"])
            self.assertTrue(archive.is_dir())
            self.assertTrue(list((archive / "chunks_adoc").glob("*.md")), "chunks must remain usable")
            self.assertFalse((archive / "summaries" / "summary.json").exists())

    def test_partial_failure_synthesizes_only_completed_sections(self):
        # Task 00217: the overview synthesis must not be fed the empty
        # summaries of failed sections as if they were content.
        summarizer = DocumentSummarizer()
        prompts = []
        def fake_complete(prompt, context=None):
            prompts.append(prompt)
            if "Document-wide overview" in prompt:
                return "overview"
            if context and "'Two'" in context:
                raise RuntimeError("request timed out after 7 s")
            return "summary-of-One" if context and "'One'" in context else "summary-of-Two"
        summarizer._complete = fake_complete
        result = summarizer.generate_document_summary(
            [{"name": "a.md", "title": "One", "content": "alpha source", "page_range": "1-2"},
             {"name": "b.md", "title": "Two", "content": "beta source", "page_range": "3-4"}],
            {"document": "Fixture", "total_pages": 4},
        )
        self.assertEqual(result["completed_sections"], 1)
        self.assertEqual([f["title"] for f in result["failed_sections"]], ["Two"])
        self.assertFalse(result["complete"])
        self.assertEqual(result["overall_summary"], "overview")
        overview_prompt = prompts[-1]
        self.assertIn("summary-of-One", overview_prompt)
        self.assertNotIn("summary-of-Two", overview_prompt)

    def test_summary_metadata_records_model_and_prompt_version(self):
        summarizer = DocumentSummarizer()
        summarizer.model = "granite-test"
        summarizer.summarize_chunk = lambda content, title, max_words=200: f"Summary for {title}"
        result = summarizer.generate_document_summary(
            [{"name": "chunk.md", "title": "Chapter One", "content": "source", "page_range": "1-3"}],
            {"document": "Fixture", "total_pages": 3},
        )
        self.assertEqual(result["llm"]["model"], "granite-test")
        self.assertEqual(result["llm"]["prompt_version"], "grounded-summary-v2")
        self.assertEqual(result["chapter_summaries"][0]["page_range"], "1-3")

    def test_section_checkpoints_restore_completed_work_and_invalidate_changed_source(self):
        with tempfile.TemporaryDirectory(prefix="summary-resume-") as tmp:
            checkpoints = Path(tmp) / ".summary-checkpoints"
            chunks = [
                {"name": "one.md", "title": "One", "content": "First source.", "page_range": "1-2"},
                {"name": "two.md", "title": "Two", "content": "Second source.", "page_range": "3-4"},
            ]
            first = DocumentSummarizer()
            first.model = "local-test"
            calls = []
            def summarize(content, title, max_words=200):
                calls.append(title)
                if title == "Two":
                    raise RuntimeError("interrupted before section two finished")
                return "Summary of first section."
            first.summarize_chunk = summarize
            # Task 037: continue-on-error — a failed section is recorded and the
            # job continues instead of raising.
            result = first.generate_document_summary(chunks, {"document": "Book", "total_pages": 4}, checkpoint_dir=checkpoints)
            self.assertEqual(calls, ["One", "Two", "Document-wide overview"])
            self.assertEqual(len(list(checkpoints.glob("section-*.json"))), 1)
            self.assertEqual(result["failed_sections"], [{"title": "Two", "error": "interrupted before section two finished"}])
            self.assertFalse(result["complete"])
            self.assertFalse(result["partial"])
            self.assertEqual(result["completed_sections"], 1)
            self.assertEqual(result["total_sections"], 2)

            resumed = DocumentSummarizer()
            resumed.model = "local-test"
            resumed_calls = []
            def resume_summarize(content, title, max_words=200):
                resumed_calls.append(title)
                return f"Summary of {title}."
            resumed.summarize_chunk = resume_summarize
            resumed._complete = lambda prompt: "Document overview."
            result = resumed.generate_document_summary(chunks, {"document": "Book", "total_pages": 4}, checkpoint_dir=checkpoints)
            self.assertIn("Two", resumed_calls)
            self.assertNotIn("One", resumed_calls)
            self.assertEqual(result["chapter_summaries"][0]["summary"], "Summary of first section.")
            self.assertEqual(result["chapter_summaries"][1]["summary"], "Summary of Two.")
            self.assertEqual(len(list(checkpoints.glob("section-*.json"))), 2)

            # Same filename is not enough: changed source must invalidate its checkpoint.
            changed = [dict(chunks[0], content="Changed first source."), chunks[1]]
            again = DocumentSummarizer()
            again.model = "local-test"
            again_calls = []
            again.summarize_chunk = lambda content, title, max_words=200: again_calls.append(title) or "Changed summary."
            again._complete = lambda prompt: "Overview."
            again.generate_document_summary(changed, {"document": "Book", "total_pages": 4}, checkpoint_dir=checkpoints)
            self.assertIn("One", again_calls)
            self.assertNotIn("Two", again_calls)

    def test_time_budget_stops_before_new_section_and_reports_partial_state(self):
        summarizer = DocumentSummarizer()
        summarizer.model = "local-test"
        calls = []
        clock = {"t": 0.0}

        def fake_time():
            return clock["t"]

        def summarize(content, title, max_words=200):
            calls.append(title)
            clock["t"] += 1.0  # simulate 1s of LLM work per section
            return f"Summary of {title}."

        summarizer.summarize_chunk = summarize
        chunks = [
            {"name": "one.md", "title": "One", "content": "First source.", "page_range": "1-2"},
            {"name": "two.md", "title": "Two", "content": "Second source.", "page_range": "3-4"},
            {"name": "three.md", "title": "Three", "content": "Third source.", "page_range": "5-6"},
        ]
        with patch("summarize.time.time", side_effect=fake_time):
            result = summarizer.generate_document_summary(
                chunks, {"document": "Book", "total_pages": 6},
                time_budget_seconds=1.5,
            )
        # Section 1 completes at t=1.0 (under budget); section 2 completes at t=2.0
        # which is >= the 1.5s budget, so the budget is exceeded before section 3.
        self.assertEqual(calls, ["One", "Two", "Document-wide overview"])
        self.assertEqual(result["completed_sections"], 2)
        self.assertEqual(result["total_sections"], 3)
        self.assertTrue(result["partial"])
        self.assertFalse(result["complete"])
        self.assertIsNotNone(result["stopped_reason"])
        self.assertEqual(result["failed_sections"], [])

    def test_time_budget_not_set_summarizes_all_sections_and_marks_complete(self):
        summarizer = DocumentSummarizer()
        summarizer.model = "local-test"
        summarizer.summarize_chunk = lambda content, title, max_words=200: f"Summary of {title}."
        chunks = [
            {"name": "one.md", "title": "One", "content": "First source.", "page_range": "1-2"},
            {"name": "two.md", "title": "Two", "content": "Second source.", "page_range": "3-4"},
        ]
        result = summarizer.generate_document_summary(
            chunks, {"document": "Book", "total_pages": 4},
        )
        self.assertEqual(result["completed_sections"], 2)
        self.assertEqual(result["total_sections"], 2)
        self.assertFalse(result["partial"])
        self.assertTrue(result["complete"])
        self.assertEqual(result["stopped_reason"], None)
        self.assertEqual(result["failed_sections"], [])

    def test_summary_markdown_marks_partial_summary_explicitly(self):
        summarizer = DocumentSummarizer()
        data = {
            "document": "Book",
            "processed_at": "2026-12-01T00:00:00",
            "total_pages": 6,
            "total_chapters": 5,
            "complete": False,
            "partial": True,
            "failed_sections": [],
            "stopped_reason": "time budget of 10s exceeded at section 3 of 5",
            "chapter_summaries": [
                {"title": "One", "summary": "s1", "page_range": "1-2"},
                {"title": "Two", "summary": "s2", "page_range": "3-4"},
            ],
        }
        md = summarizer._format_summary_markdown(data)
        self.assertIn("**Status:** Partial", md)
        self.assertIn("**Stopped reason:** time budget of 10s exceeded at section 3 of 5", md)

    def test_summary_markdown_marks_complete_summary(self):
        summarizer = DocumentSummarizer()
        data = {
            "document": "Book",
            "processed_at": "2026-12-01T00:00:00",
            "total_pages": 4,
            "total_chapters": 2,
            "complete": True,
            "partial": False,
            "failed_sections": [],
            "stopped_reason": None,
            "chapter_summaries": [],
        }
        md = summarizer._format_summary_markdown(data)
        self.assertIn("**Status:** Complete", md)
        self.assertNotIn("**Stopped reason:**", md)
        self.assertNotIn("**Failed sections:**", md)

    def test_summary_pair_rolls_back_if_publication_of_second_file_fails(self):
        summarizer = DocumentSummarizer()
        with tempfile.TemporaryDirectory(prefix="summary-atomic-") as tmp:
            directory = Path(tmp) / "summaries"
            directory.mkdir()
            (directory / "summary.json").write_text("old json", encoding="utf-8")
            (directory / "summary.md").write_text("old markdown", encoding="utf-8")
            original_replace = os.replace
            failed = {"once": False}

            def fail_markdown_once(source, destination):
                if (Path(source).parent.name.startswith(".summary-publish-") and
                        Path(source).name == "summary.md" and not failed["once"]):
                    failed["once"] = True
                    raise OSError("simulated publish failure")
                return original_replace(source, destination)

            with patch("os.replace", side_effect=fail_markdown_once):
                with self.assertRaises(OSError):
                    summarizer._publish_summary_pair(directory, "new json", "new markdown")
            self.assertEqual((directory / "summary.json").read_text(encoding="utf-8"), "old json")
            self.assertEqual((directory / "summary.md").read_text(encoding="utf-8"), "old markdown")

if __name__ == "__main__":
    unittest.main()
