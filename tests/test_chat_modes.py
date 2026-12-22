import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "legacy" / "scripts"))

from chat.modes import (  # noqa: E402
    KEYPOINTS_NN_DEFAULT, KEYPOINTS_NN_MIN, KEYPOINTS_NN_MAX,
    clamp_nn, concise_summary, deep_dive_payload, keypoints_index, parse_numbered, chat_on_topic,
)
from chat.budget import count_tokens, evaluate, deep_dive_allowed, chat_disabled, output_reserve  # noqa: E402

SUMMARY = "# Summary\n\n## Overview\nX.\n\n## Chapter Summaries\n### Ch1 (pp. 1-5)\nA.\n### Ch2 (pp. 6-9)\nB.\n"
POLISHED = "# Book\n\n# Ch1\n<!-- SOURCE PAGE RANGE (original): PDF physical pp. 1-5; printed pp. 1-5 -->\nText alpha.\n\n# Ch2\n<!-- SOURCE PAGE RANGE (original): PDF physical pp. 6-9 -->\nNeedle OMEGA here.\n"


class NNTests(unittest.TestCase):
    def test_default_and_bounds(self):
        self.assertEqual(KEYPOINTS_NN_DEFAULT, 50)
        self.assertEqual(KEYPOINTS_NN_MIN, 10)
        self.assertEqual(KEYPOINTS_NN_MAX, 100)
        self.assertEqual(clamp_nn(None), 50)
        self.assertEqual(clamp_nn("abc"), 50)
        self.assertEqual(clamp_nn(1), 10)
        self.assertEqual(clamp_nn(5), 10)
        self.assertEqual(clamp_nn(9), 10)
        self.assertEqual(clamp_nn(10), 10)
        self.assertEqual(clamp_nn(50), 50)
        self.assertEqual(clamp_nn(100), 100)
        self.assertEqual(clamp_nn(101), 100)
        self.assertEqual(clamp_nn(9999), 100)


class KeypointsTests(unittest.TestCase):
    def test_numbered_topics_extracted_from_summary(self):
        seen = {}

        def complete(messages):
            seen["system"] = messages[0]["content"]
            seen["user"] = messages[1]["content"]
            return "1. Topic A\n2. Topic B\n3) Topic C\nnoise line\n4. Topic D"

        res = keypoints_index(SUMMARY, nn=3, complete=complete)
        self.assertEqual(res["nn"], 10)  # nn=3 -> clamped to min 10
        self.assertEqual(res["topics"], ["Topic A", "Topic B", "Topic C", "Topic D"])
        self.assertIn("10", seen["system"])  # NN injected
        self.assertIn(SUMMARY.strip()[:10], seen["user"])  # reads summary

    def test_nn_default_50_in_prompt(self):
        def complete(messages):
            self.assertIn("50", messages[0]["content"])
            return "1. x"
        keypoints_index(SUMMARY, complete=complete)

    def test_parse_numbered(self):
        self.assertEqual(parse_numbered("1. a\n2) b\n x\n3. c"), ["a", "b", "c"])


class ConciseTests(unittest.TestCase):
    def test_concise_reads_summary_no_new_facts_instruction(self):
        def complete(messages):
            self.assertIn("No new facts", messages[0]["content"] + messages[1]["content"])
            self.assertIn(SUMMARY.strip()[:5], messages[1]["content"])
            return "Short overview."
        self.assertEqual(concise_summary(SUMMARY, complete=complete), "Short overview.")


class DeepDiveTests(unittest.TestCase):
    def test_whole_polished_injected_with_page_citations(self):
        p = deep_dive_payload(POLISHED, "where is OMEGA?", doc_title="Book")
        user = p["messages"][-1]["content"]
        self.assertEqual(p["context_mode"], "deep-dive")
        self.assertIn("Needle OMEGA here.", user)            # needle in haystack present
        self.assertIn("PDF physical pp. 1-5", user)          # original page ranges inside chapters
        self.assertIn("[COMPLETE POLISHED DOCUMENT", user)
        self.assertIn("EXACT original page range", p["messages"][0]["content"])
        self.assertNotIn("[... excerpt truncated", user)     # no silent truncation

    def test_history_separate_not_evidence(self):
        p = deep_dive_payload(POLISHED, "q", history=[{"role": "user", "content": "earlier"}])
        roles = [m["role"] for m in p["messages"]]
        self.assertEqual(roles.count("user"), 2)
        self.assertIn("Conversation history is not evidence", p["messages"][0]["content"])

    def test_chat_on_topic(self):
        out = chat_on_topic("Topic A", ["doc"], retrieve=lambda d, q: "evidence pp. 3", complete=lambda m: "answer")
        self.assertEqual(out["answer"], "answer")
        self.assertIn("evidence", out["evidence"])


class BudgetTests(unittest.TestCase):
    def tok(self, text):
        return len(text.split())  # deterministic test tokenizer

    def test_exact_vs_estimate_labelling(self):
        n, exact = count_tokens("hello world", "http://127.0.0.1:9/v1", tokenizer=self.tok)
        self.assertTrue(exact)
        self.assertEqual(n, 2)
        # unreachable server -> labelled estimate
        n2, exact2 = count_tokens("abcd", "http://127.0.0.1:9/v1")
        self.assertFalse(exact2)
        self.assertEqual(n2, 1)  # (4+3)//4

    def test_output_reserve(self):
        self.assertEqual(output_reserve(None), 256)
        self.assertEqual(output_reserve(100000), 4096)
        self.assertEqual(output_reserve(10000), 500)
        self.assertEqual(output_reserve(1000000), 4096)
        self.assertEqual(output_reserve(100, requested=999), 999)

    def test_fits_and_required_breakdown(self):
        g = evaluate("one two three", "sys", history_text="h", mode_text="m",
                     n_ctx=10000, tokenizer=self.tok, discover=False)
        self.assertTrue(g.fits)
        self.assertTrue(g.exact)
        self.assertEqual(g.breakdown["document"], 3)
        self.assertEqual(g.breakdown["system"], 1)
        self.assertEqual(g.required, 1 + 3 + 1 + 1 + g.output_reserve)
        self.assertEqual(g.available, int(10000 * 0.9))

    def test_unknown_context_disallows(self):
        g = evaluate("x", "sys", n_ctx=None, tokenizer=self.tok, discover=False)
        self.assertTrue(g.unknown_context)
        self.assertIsNone(g.available)
        self.assertFalse(g.fits)

    def test_too_big_does_not_fit(self):
        big = "word " * 100000
        g = evaluate(big, "sys", n_ctx=1000, tokenizer=self.tok, discover=False)
        self.assertFalse(g.fits)

    def test_deep_dive_requires_whole_doc_fit(self):
        ok = deep_dive_allowed(POLISHED, "sys", n_ctx=100000, tokenizer=self.tok, discover=False)
        self.assertTrue(ok.fits)
        no = deep_dive_allowed("x " * 100000, "sys", n_ctx=1000, tokenizer=self.tok, discover=False)
        self.assertFalse(no.fits)

    def test_chat_disabled_when_summary_too_big(self):
        no = chat_disabled("x " * 100000, "sys", n_ctx=1000, tokenizer=self.tok, discover=False)
        self.assertFalse(no.fits)
        ok = chat_disabled(SUMMARY, "sys", n_ctx=100000, tokenizer=self.tok, discover=False)
        self.assertTrue(ok.fits)

    def test_margin_and_reserve_counted(self):
        # exactly at boundary minus reserve fits; adding reserve breaks
        g = evaluate("a b", "c", n_ctx=100, output_tokens=1, tokenizer=self.tok, discover=False, margin=1.0)
        self.assertEqual(g.required, 2 + 1 + 1)  # doc + system + reserve
        self.assertTrue(g.fits)


if __name__ == "__main__":
    unittest.main()
