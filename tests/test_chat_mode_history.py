"""Post-summary mode wrapper regressions (task 0101).

The (retired) Python web server used to call `chat.keypoints_index(safe_docs, nn=nn, history=history)` and
the frontend posts `history` on every `/api/chat-mode` request, but the wrapper
used to take no `history` parameter — so every key-points request raised
`TypeError` before reaching the LLM.
"""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "legacy" / "scripts"))

from chat.chat import DocumentChat  # noqa: E402

SUMMARY = (
    "# Summary\n\n## Overview\nA book about networks.\n\n"
    "## Chapter Summaries\n### Ch1 (pp. 1-5)\nNetworks spread.\n"
)


class KeypointsHistoryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-modes-")
        self.archive_dir = Path(self.temp.name)
        self.entry = self.archive_dir / "doc_abc123"
        self.entry.mkdir()
        (self.entry / "_Summary.md").write_text(SUMMARY, encoding="utf-8")
        self.chat = DocumentChat(self.archive_dir)
        self.seen = []

        def complete(messages, temperature: float = 0.1):
            self.seen.append(messages)
            return "1. Networks\n2. Hubs\n3. Failure"

        self.chat.complete = complete

    def tearDown(self):
        self.temp.cleanup()

    def test_history_keyword_is_accepted(self):
        """The exact call the web server makes must not raise."""
        result = self.chat.keypoints_index(["doc_abc123"], nn=12, history=[])
        self.assertEqual(result["nn"], 12)
        self.assertEqual(result["count"], 3)

    def test_history_reaches_the_prompt(self):
        history = [{"role": "user", "content": "earlier: what about hubs?"}]
        self.chat.keypoints_index(["doc_abc123"], nn=10, history=history)
        roles = [m["role"] for m in self.seen[0]]
        self.assertIn("user", roles)
        joined = " ".join(str(m.get("content", "")) for m in self.seen[0])
        self.assertIn("what about hubs?", joined)   # history is not dropped
        self.assertIn(SUMMARY.strip()[:12], joined)  # summary still injected

    def test_history_is_not_evidence_and_junk_is_skipped(self):
        history = [
            {"role": "user", "content": "keep me"},
            {"role": "system", "content": "drop me"},
            {"role": "assistant", "content": "   "},
            "not a dict",
        ]
        self.chat.keypoints_index(["doc_abc123"], nn=10, history=history)
        contents = [str(m.get("content", "")) for m in self.seen[0]]
        self.assertIn("keep me", " ".join(contents))
        self.assertNotIn("drop me", " ".join(contents))

    def test_history_defaults_to_empty(self):
        self.chat.keypoints_index(["doc_abc123"])
        self.assertEqual([m["role"] for m in self.seen[0]].count("user"), 1)


if __name__ == "__main__":
    unittest.main()