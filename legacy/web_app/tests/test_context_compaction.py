import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import sys
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))

import webserver


class ContextCompactionTests(unittest.TestCase):
    def test_selected_book_context_uses_summary_and_ninety_percent_safe_budget(self):
        with tempfile.TemporaryDirectory(prefix="context-budget-") as tmp:
            root = Path(tmp)
            book = root / "archive" / "book"
            (book / "chunks").mkdir(parents=True)
            (book / "summaries").mkdir()
            original = book / "original.pdf"
            original.write_bytes(b"fixture")
            checksum = hashlib.sha256(original.read_bytes()).hexdigest()
            (book / "cksum").write_text(checksum + " original.pdf\n", encoding="utf-8")
            (book / "map.yaml").write_text(
                "document: Fixture Book\ntotal_pages: 3\nentries:\n  - title: One\n    page_range: 1-3\n", encoding="utf-8"
            )
            (book / "chunks" / "chunk_001.md").write_text("# One\n\n*Source: book.pdf, pages 1-3*\n\nBody.\n", encoding="utf-8")
            (book / "summaries" / "summary.json").write_text(json.dumps({
                "document": "Fixture Book",
                "total_pages": 3,
                "overall_summary": "Whole book.",
                "chapter_summaries": [{"title": "One", "page_range": "1-3", "summary": "Complete section summary."}],
            }), encoding="utf-8")

            responses = []
            handler = type("Handler", (), {
                "read_json": lambda self: {"doc_names": ["book"]},
                "send_json": lambda self, status, data: responses.append((status, data)),
            })()
            settings = {"base_url": "http://localhost:8080/v1", "model": "local", "api_key": "local"}
            with patch.object(webserver, "ROOT", root), patch.dict(webserver.SETTINGS, settings, clear=True), \
                 patch.object(webserver, "discover_llm_info", return_value={"n_ctx": 1000}), \
                 patch.object(webserver, "count_llm_tokens", side_effect=lambda text, base, key: (len(text.split()), True)):
                webserver.Handler.handle_context_estimate(handler)

            status, data = responses[0]
            self.assertEqual(status, 200)
            self.assertEqual(data["context_mode"], "ingestion-summary")
            self.assertEqual(data["n_ctx"], 1000)
            self.assertEqual(data["safe_total"], 900)
            self.assertEqual(data["selection_budget"], 900)
            self.assertGreater(data["selection_tokens"], 0)
            self.assertFalse(data["over_budget"])
            self.assertEqual(data["output_reserve"], 256)

    def test_tokenizer_failure_returns_labelled_estimate(self):
        with patch.object(webserver.urllib.request, "urlopen", side_effect=OSError("no tokenizer")):
            count, exact = webserver.count_llm_tokens("abcd", "http://localhost:8080/v1", "local")
        self.assertEqual(count, 1)
        self.assertFalse(exact)

    def test_compaction_preserves_original_transcript_and_reports_saved_tokens(self):
        original = [
            {"role": "user", "content": "Remember page 6-22.", "sources": []},
            {"role": "assistant", "content": "Page range noted.", "sources": [{"pages": [6, 22]}]},
            {"role": "user", "content": "What did I ask first?"},
        ]
        session = {"id": "s", "name": "Test", "messages": original, "selected_docs": ["book"]}
        responses = []
        handler = type("Handler", (), {
            "read_json": lambda self: {"session_id": "s"},
            "send_json": lambda self, status, data: responses.append((status, data)),
        })()
        settings = {"base_url": "http://localhost:8080/v1", "model": "local", "api_key": "local"}
        with patch.dict(webserver.SESSIONS, {"s": session}, clear=True), patch.dict(webserver.SETTINGS, settings, clear=True), \
             patch.object(webserver, "count_llm_tokens", side_effect=[(100, True), (25, True)]), \
             patch.object(webserver, "local_completion", return_value="User asked about page 6-22; range noted."), \
             patch.object(webserver, "_save_sessions"):
            webserver.Handler.handle_chat_compact(handler)

        status, data = responses[0]
        self.assertEqual(status, 200)
        self.assertEqual(data["before_tokens"], 100)
        self.assertEqual(data["after_tokens"], 25)
        self.assertEqual(data["saved_tokens"], 75)
        self.assertTrue(data["original_transcript_preserved"])
        self.assertEqual(session["messages"][0]["role"], "assistant")
        self.assertIn("not document evidence", session["messages"][0]["content"])
        self.assertEqual(session["compaction_archive"][0]["original_messages"], original)
        self.assertEqual(session["compaction_archive"][0]["before_tokens"], 100)


    def test_compaction_model_failure_is_non_destructive(self):
        original = [{"role": "user", "content": "Keep this."}, {"role": "assistant", "content": "Kept."}]
        session = {"id": "s", "messages": original}
        responses = []
        handler = type("Handler", (), {
            "read_json": lambda self: {"session_id": "s"},
            "send_json": lambda self, status, data: responses.append((status, data)),
        })()
        settings = {"base_url": "http://localhost:8080/v1", "model": "local", "api_key": "local"}
        with patch.dict(webserver.SESSIONS, {"s": session}, clear=True), patch.dict(webserver.SETTINGS, settings, clear=True),              patch.object(webserver, "count_llm_tokens", return_value=(100, True)),              patch.object(webserver, "local_completion", side_effect=ValueError("LLM returned an empty answer")),              patch.object(webserver, "_save_sessions") as save:
            webserver.Handler.handle_chat_compact(handler)
        status, data = responses[0]
        self.assertEqual(status, 200)
        self.assertFalse(data["compacted"])
        self.assertEqual(data["messages"], original)
        self.assertEqual(data["saved_tokens"], 0)
        self.assertEqual(session["messages"], original)
        save.assert_not_called()


if __name__ == "__main__":
    unittest.main()
