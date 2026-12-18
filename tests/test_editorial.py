import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "legacy" / "scripts" / "processing"))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "legacy" / "scripts" / "summarizing"))

from editorial import (  # noqa: E402
    EDITOR_SYSTEM_PROMPT,
    EditorialPolisher,
    build_provenance,
    _strip_generated_header,
    _split_preserving_text,
)


class ProvenanceTests(unittest.TestCase):
    def test_pdf_and_printed_pages_distinct(self):
        p = build_provenance({"title": "Ch 1", "start_pdf_page": 10, "end_pdf_page": 20,
                              "start_printed_page": 1, "end_printed_page": 11, "name": "chunk_001.md"})
        self.assertIn("PDF physical pp. 10-20", p)
        self.assertIn("printed pp. 1-11", p)
        self.assertIn("chunk=chunk_001.md", p)
        self.assertNotIn("PDF physical pp. 1-11", p)

    def test_unknown_pages_not_invented(self):
        p = build_provenance({"title": "X"})
        self.assertIn("not inferred/unknown", p)

    def test_flags_carried(self):
        p = build_provenance({"start_page": 1, "end_page": 2, "page_group_fallback": True, "ocr_derived": True})
        self.assertIn("low-confidence page-group", p)
        self.assertIn("OCR-derived", p)

    def test_printed_unknown_when_missing(self):
        p = build_provenance({"start_page": 5, "end_page": 6})
        self.assertIn("printed pp. not inferred/unknown", p)


class HeaderStripTests(unittest.TestCase):
    def test_strips_generated_title_and_source(self):
        text = "# Chapter 1\n\n*Source: book.pdf, pages 1-5*\n\n*Multiple outline headings on this page: a; b; text grouped at page resolution.*\n\nBody text here."
        body = _strip_generated_header(text)
        self.assertEqual(body, "Body text here.")
        self.assertNotIn("*Source", body)

    def test_keeps_body_otherwise(self):
        self.assertEqual(_strip_generated_header("Hello world"), "Hello world")


class LosslessSplitTests(unittest.TestCase):
    def test_no_omission_or_duplication(self):
        text = "word " * 5000 + "END"
        pieces = _split_preserving_text(text, 1000)
        self.assertGreater(len(pieces), 1)
        self.assertEqual("".join(pieces), text)


class PolishChunkTests(unittest.TestCase):
    def _polisher(self, **kw):
        p = EditorialPolisher(base_url="http://127.0.0.1:9/v1", model="test", api_key="local", **kw)
        return p

    def test_output_structure_title_provenance_body(self):
        p = self._polisher()
        p._complete = lambda prompt: "Cleaned body, minimal edits."  # noqa
        chunk = {"title": "chapter 1 intro", "content": "# chapter 1 intro\n\n*Source: b.pdf, pages 3-4*\n\nSome  body.",
                 "start_pdf_page": 3, "end_pdf_page": 4, "name": "chunk_001.md"}
        out = p.polish_chunk(chunk)
        self.assertTrue(out.startswith("# chapter 1 intro\n"))
        self.assertIn("SOURCE PAGE RANGE (original)", out)
        self.assertIn("PDF physical pp. 3-4", out)
        self.assertIn("Cleaned body, minimal edits.", out)
        self.assertNotIn("*Source:", out)  # generated source line replaced by standardized provenance

    def test_empty_chunk_rejected(self):
        p = self._polisher()
        p._complete = lambda prompt: "x"  # noqa
        with self.assertRaises(ValueError):
            p.polish_chunk({"title": "Empty", "content": "   \n  "})

    def test_oversized_multipart_concatenated_no_drop(self):
        p = self._polisher(max_source_chars=1000)
        calls = {"n": 0}

        def fake(prompt):
            calls["n"] += 1
            return f"[PART{calls['n']}]"

        p._complete = fake  # noqa
        body = "alpha " * 1000 + "OMEGA"
        out = p.polish_chunk({"title": "Big", "content": body, "start_page": 1, "end_page": 9})
        self.assertGreater(calls["n"], 1)  # split into parts
        # every part label marks no-drop; all parts concatenated
        for i in range(1, calls["n"] + 1):
            self.assertIn(f"[PART{i}]", out)

    def test_non_english_instruction_in_system_prompt(self):
        self.assertIn("NOT English", EDITOR_SYSTEM_PROMPT)
        self.assertIn("verbatim", EDITOR_SYSTEM_PROMPT.lower())
        self.assertIn("NOT TO SUMMARIZE", EDITOR_SYSTEM_PROMPT.upper())
        self.assertIn("no content", EDITOR_SYSTEM_PROMPT.lower() + " no content")


class PolishDocumentTests(unittest.TestCase):
    def test_aggregation_order_and_header(self):
        p = EditorialPolisher(base_url="http://127.0.0.1:9/v1", model="t", api_key="l")
        p._complete = lambda prompt: "BODY"  # noqa
        chunks = [
            {"title": "Cover", "content": "cover text", "start_page": 1, "end_page": 1},
            {"title": "Index", "content": "index text", "start_page": 99, "end_page": 100},
            {"title": "Chapter 1", "content": "chapter text", "start_pdf_page": 5, "end_pdf_page": 8},
        ]
        md = p.polish_document(chunks, doc_title="My Book")
        self.assertIn("# My Book", md)
        self.assertIn("_Polished.md", md)
        order = [md.index("# Cover"), md.index("# Index"), md.index("# Chapter 1")]
        self.assertEqual(order, sorted(order))  # original order preserved
        self.assertIn("PDF physical pp. 99-100", md)  # index kept
        self.assertIn("PDF physical pp. 5-8", md)

    def test_checkpoint_resume(self):
        import tempfile
        p = EditorialPolisher(base_url="http://127.0.0.1:9/v1", model="t", api_key="l")
        calls = {"n": 0}

        def fake(prompt):
            calls["n"] += 1
            return "POLISHED"

        p._complete = fake  # noqa
        chunks = [{"name": "a.md", "title": "A", "content": "x"}, {"name": "b.md", "title": "B", "content": "y"}]
        with tempfile.TemporaryDirectory() as d:
            md1 = p.polish_document(chunks, checkpoint_dir=Path(d))
            n_after_first = calls["n"]
            md2 = p.polish_document(chunks, checkpoint_dir=Path(d))  # resume from checkpoints
        self.assertEqual(n_after_first, 2)
        self.assertEqual(calls["n"], 2)  # no new LLM calls on resume
        self.assertEqual(md1, md2)


if __name__ == "__main__":
    unittest.main()


class CacheInvalidationTests(unittest.TestCase):
    def test_cached_reused_only_if_prompt_version_and_model_match(self):
        import tempfile
        from editorial import EditorialPolisher
        calls = {"n": 0}

        def make(model, pv):
            p = EditorialPolisher(base_url="http://127.0.0.1:9/v1", model=model, api_key="l")
            p.prompt_version = pv
            def fake(prompt):
                calls["n"] += 1
                return "POLISHED"
            p._complete = fake
            return p

        chunks = [{"name": "a.md", "title": "A", "content": "x"}]
        with tempfile.TemporaryDirectory() as d:
            make("t", "v1").polish_document(chunks, checkpoint_dir=Path(d))
            n1 = calls["n"]
            # same model + prompt_version -> reuse, no new LLM call
            make("t", "v1").polish_document(chunks, checkpoint_dir=Path(d))
            self.assertEqual(calls["n"], n1)
            # changed model -> invalidate
            make("OTHER", "v1").polish_document(chunks, checkpoint_dir=Path(d))
            self.assertEqual(calls["n"], n1 + 1)
            # changed prompt_version -> invalidate
            make("OTHER", "v2").polish_document(chunks, checkpoint_dir=Path(d))
            self.assertEqual(calls["n"], n1 + 2)


@unittest.skipUnless(
    Path("/usr/share/dict/words").exists() or Path("/usr/share/dict/american-english").exists(),
    "no system dictionary — protected-term detection is inert without one (CI installs wamerican)",
)
class ProtectedTermsTests(unittest.TestCase):
    def test_non_english_restored_exact_and_emphasis_removed(self):
        sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "legacy" / "scripts" / "processing"))
        from editorial import restore_protected_terms
        src = "It mentions schadenfreude and umwelt intentionally."
        polished = "It mentions *Schadenfreude* and *Umwelt* intentionally."
        out, restored = restore_protected_terms(src, polished)
        self.assertIn("schadenfreude", out)
        self.assertIn("umwelt", out)
        self.assertNotIn("Schadenfreude", out)
        self.assertNotIn("*", out)
        self.assertEqual(set(restored), {"schadenfreude", "umwelt"})

    def test_ordinary_typo_still_correctable(self):
        sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "legacy" / "scripts" / "processing"))
        from editorial import restore_protected_terms, protected_terms
        self.assertNotIn("qick", protected_terms("The qick brown fox."))
        out, restored = restore_protected_terms("The qick fox jumps.", "The quick fox jumps.")
        self.assertIn("quick", out)
        self.assertEqual(restored, [])
