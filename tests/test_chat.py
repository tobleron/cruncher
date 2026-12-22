"""Regression checks for grounded local chat and transient retries."""

import json
import os
import sys
import tempfile
import unittest
import urllib.error
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
# Task 00244: the Python pipeline is the reference implementation and lives under
# `legacy/`, so the path root for it is `legacy/` — which keeps the
# `scripts.chat.chat` spelling working, and the `patch("scripts.chat.…")` targets.
sys.path.insert(0, str(ROOT / "legacy"))

from scripts.chat.chat import DocumentChat  # noqa: E402


class DocumentChatRegressionTests(unittest.TestCase):
    def test_ingestion_summaries_send_entire_book_with_page_ranges_without_truncation(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-summary-") as tmp:
            archive = Path(tmp) / "book"
            (archive / "summaries").mkdir(parents=True)
            (archive / "chunks").mkdir()
            summary = {
                "document": "Fixture Book",
                "total_pages": 26,
                "overall_summary": "Whole-book overview.",
                "chapter_summaries": [
                    {"title": "One", "page_range": "1-6", "summary": "First summary. " + ("x" * 6000), "chunk_file": "chunk_001.md"},
                    {"title": "Two", "page_range": "7-8", "summary": "Second summary.", "chunk_file": "chunk_002.md"},
                    {"title": "Three", "page_range": "9-22", "summary": "Third summary.", "chunk_file": "chunk_003.md"},
                    {"title": "Four", "page_range": "23-26", "summary": "Fourth summary. END_OF_BOOK_SUMMARY", "chunk_file": "chunk_004.md"},
                ],
            }
            (archive / "summaries" / "summary.json").write_text(json.dumps(summary), encoding="utf-8")
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")

            with patch.dict("os.environ", {"DATA_CRUNCHER_LLM_MAX_CHAT_CHARS": "120000"}):
                result = DocumentChat(Path(tmp)).prepare_question_payload(["book"], "What topic titles can I ask about?")

            self.assertEqual(result["context_mode"], "ingestion-summary")
            self.assertEqual(len(result["sources"]), 4)
            prompt = result["messages"][-1]["content"]
            self.assertIn("Whole-book overview.", prompt)
            self.assertIn("END_OF_BOOK_SUMMARY", prompt)
            self.assertEqual([s["pages"] for s in result["sources"]], [[1, 6], [7, 8], [9, 22], [23, 26]])
            for section in ("One", "Two", "Three", "Four"):
                self.assertIn(section, prompt)
            for page_range in ("1-6", "7-8", "9-22", "23-26"):
                self.assertIn(f"PAGE RANGE IN BOOK: {page_range}", prompt)

    def test_explicit_chapter_question_uses_relevant_source_and_retries(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            chunk = chunks / "chunk_001_Chapter_1.md"
            chunk.write_text("# Chapter 1\n\n*Source: book.pdf, pages 1-3*\n\nThe opening chapter discusses the town.", encoding="utf-8")
            (archive / "map.yaml").write_text(
                "entries:\n  - title: Chapter 1\n    start_page: 1\n    end_page: 3\n", encoding="utf-8"
            )
            chat = DocumentChat(Path(tmp))

            class Reply:
                def __enter__(self): return self
                def __exit__(self, *args): return False
                def read(self):
                    return json.dumps({"choices": [{"message": {"content": "It discusses the town."}}]}).encode()

            attempts = []
            def fake_open(request, timeout):
                attempts.append(request)
                if len(attempts) == 1:
                    raise urllib.error.URLError("temporarily unavailable")
                return Reply()

            with patch("scripts.chat.llm.urllib.request.urlopen", side_effect=fake_open), \
                    patch("scripts.chat.chat.time.sleep"):
                result = chat.answer_question(["book"], "What happens in chapter 1?")

            self.assertEqual(len(attempts), 2)
            self.assertEqual(result["answer"], "It discusses the town.")
            self.assertEqual(len(result["sources"]), 1)
            self.assertEqual(result["sources"][0]["pages"], (1, 3))
            self.assertEqual(result["sources"][0]["title"], "Chapter 1")
            self.assertEqual(result["sources"][0]["chapter"], "Chapter 1")

    def test_sources_carry_chapter_and_page_range_for_citations(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-citation-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Chapter_1.md").write_text(
                "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\nThe opening chapter discusses the town.",
                encoding="utf-8",
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")

            class Reply:
                def __enter__(self): return self
                def __exit__(self, *args): return False
                def read(self):
                    return json.dumps({"choices": [{"message": {"content": "It discusses the town."}}]}).encode()

            captured = []
            def fake_open(request, timeout):
                captured.append(json.loads(request.data.decode()))
                return Reply()

            with patch("scripts.chat.llm.urllib.request.urlopen", side_effect=fake_open):
                result = DocumentChat(Path(tmp)).answer_question(["book"], "What happens in chapter 1?")

            source = result["sources"][0]
            self.assertEqual(source["pages"], (1, 3))
            self.assertEqual(source["chapter"], "Chapter 1")
            prompt = captured[0]["messages"][-1]["content"]
            self.assertIn("physical PDF pages=(1, 3)", prompt)

    def test_spelled_out_chapter_question_matches_heading_in_chunk_body(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-word-chapter-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_other.md").write_text(
                "# An earlier section\n\n*Source: book.pdf, pages 1-4*\n\nA different section.", encoding="utf-8"
            )
            (chunks / "chunk_020_Casting_the_spell.md").write_text(
                "# Casting the spell\n\n*Source: book.pdf, pages 40-45*\n\nCHAPTER TWENTY\nBreaking the spell begins here.", encoding="utf-8"
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "What happens in chapter twenty?", top_n=1)
            self.assertEqual(hits[0]["title"], "Casting the spell")

    def test_epub_source_page_is_not_reported_as_physical_pdf_page(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-epub-") as tmp:
            archive = Path(tmp) / "scan_book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (archive / "original.epub").write_bytes(b"fixture")
            (chunks / "chunk_001_source_pages.md").write_text(
                "# EPUB source pages 12-13\n\n*Source: scan_book.epub; EPUB source pages 12-13*\n\nA unique topic appears here.", encoding="utf-8"
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            chat = DocumentChat(Path(tmp))

            class Reply:
                def __enter__(self): return self
                def __exit__(self, *args): return False
                def read(self): return json.dumps({"choices": [{"message": {"content": "Answer."}}]}).encode()

            captured = []
            def fake_open(request, timeout):
                captured.append(json.loads(request.data.decode()))
                return Reply()

            with patch("scripts.chat.llm.urllib.request.urlopen", side_effect=fake_open):
                result = chat.answer_question(["scan_book"], "What unique topic appears?")

            self.assertEqual(result["sources"][0]["pages"], None)
            self.assertEqual(result["sources"][0]["source_range"], "12-13")
            prompt = captured[0]["messages"][-1]["content"]
            self.assertIn("EPUB source pages=12-13", prompt)
            self.assertNotIn("physical PDF pages=(12, 13)", prompt)

    def test_index_question_prioritizes_index_back_matter(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-index-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (archive / "original.pdf").write_bytes(b"fixture")
            (chunks / "chunk_001_Chapter.md").write_text(
                "# Chapter One\n\n*Source: book.pdf, pages 1-10*\n\nThe chapter mentions the index of topics.", encoding="utf-8"
            )
            (chunks / "chunk_002_Index.md").write_text(
                "# Index\n\n*Source: book.pdf, pages 200-205*\n\nApples 12; books 18; cities 33.", encoding="utf-8"
            )
            (chunks / "chunk_003_Index_of_illustrations.md").write_text(
                "# Index of illustrations\n\n*Source: book.pdf, pages 206-208*\n\nFigure 1: a map.", encoding="utf-8"
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "What topics are listed in the index?", top_n=3)
            self.assertEqual({hit["title"] for hit in hits}, {"Index of illustrations", "Index"})

    def test_missing_printed_index_surfaces_map_warning_without_chapter_evidence(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-missing-index-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Chapter.md").write_text(
                "# Chapter One\n\n*Source: book.pdf, pages 1-10*\n\nThe word index appears in this chapter.", encoding="utf-8"
            )
            (archive / "map.yaml").write_text(
                "warnings:\n  - Printed contents lists an index, but no index section was detected in source text; verify source completeness.\nentries: []\n", encoding="utf-8"
            )

            class Reply:
                def __enter__(self): return self
                def __exit__(self, *args): return False
                def read(self): return json.dumps({"choices": [{"message": {"content": "The map reports that no index section was detected."}}]}).encode()

            captured = []
            def fake_open(request, timeout):
                captured.append(json.loads(request.data.decode()))
                return Reply()

            with patch("scripts.chat.llm.urllib.request.urlopen", side_effect=fake_open):
                result = DocumentChat(Path(tmp)).answer_question(["book"], "Can you find a topic in the index?")

            self.assertIn("no index section was detected", captured[0]["messages"][-1]["content"])
            self.assertNotIn("The word index appears in this chapter", captured[0]["messages"][-1]["content"])
            self.assertEqual(result["sources"][0]["chunk"], "map.yaml")

    def test_bibliography_question_prioritizes_bibliography_and_respects_budget(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-bib-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (archive / "original.pdf").write_bytes(b"fixture")
            (chunks / "chunk_001_Chapter.md").write_text(
                "# Chapter One\n\n*Source: book.pdf, pages 1-10*\n\nSee the bibliography and references.", encoding="utf-8"
            )
            (chunks / "chunk_002_Bibliography.md").write_text(
                "# Bibliography\n\n*Source: book.pdf, pages 200-202*\n\n" + ("Author, A. (2000). Book Title.\n" * 300),
                encoding="utf-8",
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "What sources are in the bibliography?", top_n=3)
            self.assertEqual([hit["title"] for hit in hits], ["Bibliography"])

            class Reply:
                def __enter__(self): return self
                def __exit__(self, *args): return False
                def read(self): return json.dumps({"choices": [{"message": {"content": "Author, A. (2000)."}}]}).encode()

            captured = []
            def fake_open(request, timeout):
                captured.append(json.loads(request.data.decode()))
                return Reply()

            with patch.dict("os.environ", {"DATA_CRUNCHER_LLM_MAX_CHAT_CHARS": "4000"}), \
                 patch("scripts.chat.llm.urllib.request.urlopen", side_effect=fake_open):
                result = DocumentChat(Path(tmp)).answer_question(["book"], "What sources are in the bibliography?")

            self.assertEqual(result["answer"], "Author, A. (2000).")
            self.assertIn("excerpt truncated to fit chat context budget", captured[0]["messages"][-1]["content"])

    def test_meta_question_falls_back_to_opening_chunks(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-meta-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Front_matter.md").write_text(
                "# Front matter\n\n*Source: book.pdf, pages 1-2*\n\nA book about bloodlines and shapeshifters.", encoding="utf-8"
            )
            (chunks / "chunk_002_Chapter_1.md").write_text(
                "# Chapter 1\n\n*Source: book.pdf, pages 3-9*\n\nThe opening chapter.", encoding="utf-8"
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")

            class Reply:
                def __enter__(self): return self
                def __exit__(self, *args): return False
                def read(self): return json.dumps({"choices": [{"message": {"content": "Answer."}}]}).encode()

            captured = []
            def fake_open(request, timeout):
                captured.append(json.loads(request.data.decode()))
                return Reply()

            with patch("scripts.chat.llm.urllib.request.urlopen", side_effect=fake_open):
                result = DocumentChat(Path(tmp)).answer_question(["book"], "what is it about?")

            self.assertEqual(result["answer"], "Answer.")
            self.assertNotEqual(result["answer"], "No relevant source chunks were found. Try different terms or select another document.")
            self.assertTrue(result["sources"])
            self.assertEqual(result["sources"][0]["chunk"], "chunk_001_Front_matter.md")
            self.assertIn("no excerpt directly matched the query terms", captured[0]["messages"][-1]["content"])
            self.assertIn("A book about bloodlines", captured[0]["messages"][-1]["content"])

    def test_short_greeting_short_circuits_without_retrieval_or_llm(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-hi-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Front_matter.md").write_text(
                "# Front matter\n\n*Source: book.pdf, pages 1-2*\n\nOpening material.", encoding="utf-8"
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")

            with patch("scripts.chat.llm.urllib.request.urlopen") as mock_open:
                result = DocumentChat(Path(tmp)).answer_question(["book"], "hi")

            self.assertEqual(result["answer"], DocumentChat.GREETING_ANSWER)
            self.assertEqual(result["sources"], [])
            mock_open.assert_not_called()

    def test_unmatched_keywords_still_report_no_source_chunks(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-nomatch-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Front_matter.md").write_text(
                "# Front matter\n\n*Source: book.pdf, pages 1-2*\n\nOpening material.", encoding="utf-8"
            )
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")

            with patch("scripts.chat.llm.urllib.request.urlopen") as mock_open:
                result = DocumentChat(Path(tmp)).answer_question(["book"], "zxqwv blorf")

            self.assertEqual(result["answer"], "No relevant source chunks were found. Try different terms or select another document.")
            self.assertEqual(result["sources"], [])
            mock_open.assert_not_called()

    def test_document_without_chunks_still_reports_no_source_chunks(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-empty-") as tmp:
            archive = Path(tmp) / "book"
            archive.mkdir(parents=True)
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")

            with patch("scripts.chat.llm.urllib.request.urlopen") as mock_open:
                result = DocumentChat(Path(tmp)).answer_question(["book"], "zxqwv blorf")

            self.assertEqual(result["answer"], "No relevant source chunks were found. Try different terms or select another document.")
            self.assertEqual(result["sources"], [])
            mock_open.assert_not_called()

    def test_specific_question_trims_to_relevant_paragraphs_and_keeps_citation(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-trim-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Chapter_1.md").write_text(
                "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\n"
                "The town charter grants the river to the abbey.\n\n"
                "Unrelated filler about potatoes and harvest festivals fills the margin.",
                encoding="utf-8",
            )
            hits = DocumentChat(Path(tmp)).find_relevant_chunks(
                "book", "What does the town charter say about the river?", top_n=1
            )
            self.assertEqual(len(hits), 1)
            content = hits[0]["content"]
            self.assertIn("The town charter grants the river to the abbey.", content)
            self.assertIn("*Source: book.pdf, pages 1-3*", content)
            self.assertIn("# Chapter One", content)
            self.assertNotIn("potatoes", content)
            self.assertEqual(len([p for p in content.split("\n\n") if p.strip()]), 3)

    def test_broad_question_keeps_full_chunk_content(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-broad-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            full = (
                "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\n"
                "The town charter grants the river to the abbey.\n\n"
                "Unrelated filler about potatoes and harvest festivals fills the margin."
            )
            (chunks / "chunk_001_Chapter_1.md").write_text(full, encoding="utf-8")

            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "what is it about", top_n=1)
            self.assertTrue(hits)
            self.assertEqual(hits[0]["content"], full)

    def test_trim_token_budget_keeps_most_relevant_paragraphs(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-trimbudget-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            long_para = "River " + "alpha beta gamma delta epsilon zeta eta theta " * 40
            (chunks / "chunk_001_Chapter_1.md").write_text(
                "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\n" + long_para,
                encoding="utf-8",
            )
            trimmed = DocumentChat._trim_chunk_content(
                "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\n" + long_para,
                {"river"},
                max_paragraphs=1,
                max_chars=60,
            )
            self.assertIn("# Chapter One", trimmed)
            self.assertIn("*Source: book.pdf, pages 1-3*", trimmed)
            self.assertIn("River", trimmed)
            self.assertLessEqual(len(trimmed), 60)

    def test_trim_keeps_best_paragraph_truncated_not_dropped(self):
        # Task 00218: a chunk whose only matching paragraph exceeds the budget
        # must return body text (truncated, marked), not heading+source only.
        long_para = (
            "The Romans in Britain built roads and forts. "
            + "Legions marched, engineers surveyed, and settlements grew along the frontier. " * 40
        )
        self.assertGreater(len(long_para), 2000)
        content = (
            "# Chapter Four\n\n*Source: book.pdf, pages 59-80*\n\n"
            "An unrelated opening about harvests and weather.\n\n" + long_para
        )
        trimmed = DocumentChat._trim_chunk_content(
            content, {"romans", "britain"}, max_paragraphs=3, max_chars=2000,
        )
        self.assertIn("# Chapter Four", trimmed)
        self.assertIn("*Source: book.pdf, pages 59-80*", trimmed)
        body = trimmed.split("*Source: book.pdf, pages 59-80*", 1)[1]
        self.assertGreater(len(body.strip()), 200)
        self.assertIn("Romans", body)
        self.assertIn("[… excerpt truncated …]", trimmed)
        self.assertLessEqual(len(trimmed), 2000)

    def test_default_trim_budget_keeps_a_long_paragraph_whole(self):
        # Task 00207: the retrieval budget is 8,000 chars by default, so a
        # multi-thousand-char best-matching paragraph is returned whole
        # (no truncation marker) instead of being cut at 2,000.
        self.assertEqual(DocumentChat.DEFAULT_TRIM_CHARS, 8000)
        para = "The Romans in Britain " + ("legions roads forts bridges markets " * 80)
        # matching term sits past the old 2,000-char budget
        para += " aqueducts-endmarker"
        self.assertGreater(para.index("aqueducts-endmarker"), 2500)
        content = "# Chapter\n\n*Source: book.pdf, pages 1-3*\n\nShort intro.\n\n" + para
        trimmed = DocumentChat._trim_chunk_content(content, {"romans", "aqueducts-endmarker"})
        self.assertIn("aqueducts-endmarker", trimmed)
        self.assertNotIn("[… excerpt truncated …]", trimmed)
        self.assertLessEqual(len(trimmed), 8000)

    def test_semantic_flag_is_env_configurable(self):
        with patch.dict("os.environ", {"DATA_CRUNCHER_SEMANTIC_SEARCH": "1"}):
            self.assertTrue(DocumentChat(Path(tempfile.mkdtemp())).use_semantic)
        with patch.dict("os.environ", {"DATA_CRUNCHER_SEMANTIC_SEARCH": "0"}):
            self.assertFalse(DocumentChat(Path(tempfile.mkdtemp())).use_semantic)
        with patch.dict("os.environ", {}, clear=False):
            os.environ.pop("DATA_CRUNCHER_SEMANTIC_SEARCH", None)
            self.assertFalse(DocumentChat(Path(tempfile.mkdtemp())).use_semantic)

    def test_hybrid_semantic_one_batched_encode_and_warn_once(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-hybrid-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Alpha.md").write_text(
                "# Alpha\n\n*Source: book.pdf, pages 1-2*\n\nalpha beta alpha zeta", encoding="utf-8")
            (chunks / "chunk_002_Beta.md").write_text(
                "# Beta\n\n*Source: book.pdf, pages 3-4*\n\nalpha beta", encoding="utf-8")

            calls = {"n": 0, "batched": []}

            class FakeSentenceTransformer:
                VECTORS = {
                    "alpha beta": [0.0, 1.0, 0.0, 0.0],
                    "# Alpha\n\n*Source: book.pdf, pages 1-2*\n\nalpha beta alpha zeta": [1.0, 0.0, 0.0, 0.0],
                    "# Beta\n\n*Source: book.pdf, pages 3-4*\n\nalpha beta": [0.0, 1.0, 0.0, 0.0],
                }
                def __init__(self, model_name):
                    self.model_name = model_name
                def encode(self, texts, **kwargs):
                    calls["n"] += 1
                    calls["batched"].append(list(texts))
                    return [self.VECTORS.get(t, [0.0] * 4) for t in texts]

            chat = DocumentChat(Path(tmp))
            chat.use_semantic = True
            with patch("scripts.chat.chat.SentenceTransformer", FakeSentenceTransformer, create=True), \
                 patch("scripts.chat.chat.HAS_SEMANTIC", True):
                first = chat.find_relevant_chunks("book", "alpha beta", top_n=2)
                second = chat.find_relevant_chunks("book", "alpha beta", top_n=2)

            # model constructed once per instance; ONE batched encode per query
            self.assertIsNotNone(chat._semantic_model)
            self.assertEqual(calls["n"], 2, calls)  # one encode per query, batched
            self.assertEqual(len(calls["batched"][0]), 3, calls)  # question + 2 chunks in one call
            # weight 0 reproduces keyword ordering exactly
            chat0 = DocumentChat(Path(tmp))
            chat0.use_semantic = False
            kw = [h["title"] for h in chat0.find_relevant_chunks("book", "alpha beta", top_n=2)]
            chatw0 = DocumentChat(Path(tmp))
            chatw0.use_semantic = True
            chatw0.semantic_weight = 0.0
            with patch("scripts.chat.chat.SentenceTransformer", FakeSentenceTransformer, create=True), \
                 patch("scripts.chat.chat.HAS_SEMANTIC", True):
                w0 = [h["title"] for h in chatw0.find_relevant_chunks("book", "alpha beta", top_n=2)]
            self.assertEqual(w0, kw)
            self.assertEqual(kw, ["Alpha", "Beta"])

    def test_semantic_warns_once_when_unavailable(self):
        with tempfile.TemporaryDirectory() as tmp:
            chat = DocumentChat(Path(tmp))
            chat.use_semantic = True
            with patch("scripts.chat.chat.HAS_SEMANTIC", False), \
                 self.assertLogs("data_cruncher", level="WARNING") as logs:
                chat._semantic_scores("q", [{"file": Path("x.md"), "content": "c"}])
            self.assertTrue(any("semantic" in m.lower() or "keyword" in m.lower() for m in logs.output))

    def test_chunk_contents_are_cached_between_questions_and_invalidated_on_mtime_change(self):
        with tempfile.TemporaryDirectory(prefix="document-chat-cache-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            chunk = chunks / "chunk_001_Chapter_1.md"
            chunk.write_text("# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\nThe river charter is here.", encoding="utf-8")
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            chat = DocumentChat(Path(tmp))
            real_read = Path.read_text
            reads = []

            def tracked_read(self, *args, **kwargs):
                if self.name == "chunk_001_Chapter_1.md":
                    reads.append(self)
                return real_read(self, *args, **kwargs)

            with patch.object(Path, "read_text", tracked_read):
                first = chat.find_relevant_chunks("book", "river charter", top_n=1)
                self.assertEqual(len(reads), 1)
                second = chat.find_relevant_chunks("book", "river charter", top_n=1)
                # Fallback path also uses the cached chunk contents.
                fallback = chat.find_relevant_chunks("book", "what is it about", top_n=1)
                self.assertEqual(len(reads), 1, "cached chunk must not be re-read on later questions")
            self.assertEqual(first[0]["content"], second[0]["content"])
            self.assertEqual(fallback[0]["content"], first[0]["content"])

            stat = chunk.stat()
            os.utime(chunk, (stat.st_mtime + 100, stat.st_mtime + 100))
            with patch.object(Path, "read_text", tracked_read):
                third = chat.find_relevant_chunks("book", "river charter", top_n=1)
            self.assertEqual(len(reads), 2, "mtime change must invalidate the cached chunk")
            self.assertEqual(third[0]["content"], first[0]["content"])

    def test_llm_payload_uses_unified_history_limit(self):
        from scripts.chat.chat import CHAT_HISTORY_LIMIT
        with tempfile.TemporaryDirectory(prefix="document-chat-history-") as tmp:
            archive = Path(tmp) / "book"
            chunks = archive / "chunks"
            chunks.mkdir(parents=True)
            (chunks / "chunk_001_Chapter_1.md").write_text(
                "# Chapter One\n\n*Source: book.pdf, pages 1-3*\n\nThe river charter is here.", encoding="utf-8")
            history = [{"role": "user", "content": f"history-{i}"} for i in range(CHAT_HISTORY_LIMIT + 4)]
            payload = DocumentChat(Path(tmp)).prepare_question_payload(["book"], "river", history=history)
            included = [m for m in payload["messages"] if m["content"].startswith("history-")]
            self.assertEqual(len(included), CHAT_HISTORY_LIMIT)
            self.assertEqual(included[0]["content"], f"history-{4}")
            self.assertEqual(included[-1]["content"], f"history-{CHAT_HISTORY_LIMIT + 3}")


if __name__ == "__main__":
    unittest.main()


class SummaryBudgetTests(unittest.TestCase):
    def test_summary_context_budget_never_oversized_and_marks_status(self):
        import json, tempfile
        from pathlib import Path
        from unittest.mock import patch
        from scripts.chat.chat import DocumentChat
        with tempfile.TemporaryDirectory() as tmp:
            archive = Path(tmp) / "book"
            (archive / "summaries").mkdir(parents=True)
            (archive / "chunks").mkdir()
            summary = {"document": "Big", "total_pages": 1000, "overall_summary": "Overview.",
                       "chapter_summaries": [{"title": f"Sec {i}", "page_range": f"{i}-{i+1}",
                                              "summary": "x" * 3000, "chunk_file": f"c{i}.md"} for i in range(50)]}
            (archive / "summaries" / "summary.json").write_text(json.dumps(summary), encoding="utf-8")
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            with patch.dict("os.environ", {"DATA_CRUNCHER_LLM_MAX_CHAT_CHARS": "8000"}):
                result = DocumentChat(Path(tmp)).prepare_question_payload(["book"], "tell me everything")
            evidence = result["messages"][-1]["content"]
            assert len(evidence) <= 8000 + 2000, len(evidence)  # evidence bounded + prompt scaffolding
            assert result.get("context_status") in {"reduced", "truncated"}, result.get("context_status")

class RawEvidenceBudgetTests(unittest.TestCase):
    def test_assembled_evidence_includes_metadata_in_the_budget(self):
        # Task 00238: the metadata blocks used to be appended after the excerpt
        # loop had spent the whole budget (measured 52,826 chars for a 20,000
        # budget). They are now measured first and reserved.
        import json, tempfile
        from pathlib import Path
        from unittest.mock import patch
        with tempfile.TemporaryDirectory(prefix="dc-raw-budget-") as tmp:
            root = Path(tmp)
            book = root / "book"
            (book / "chunks").mkdir(parents=True)
            (book / "chunks" / "c1.md").write_text(
                "# C1\n\n*Source: b.pdf, pages 1-2*\n\nriver text", encoding="utf-8")
            entries = [{"title": f"Chapter {i} A Long Descriptive Title", "start_page": i,
                        "end_page": i + 1, "level": 1} for i in range(1, 80)]
            (book / "map.yaml").write_text("document: B\nentries:\n" + "".join(
                f"  - title: {e['title']}\n    start_page: {e['start_page']}\n"
                f"    end_page: {e['end_page']}\n    level: 1\n" for e in entries), encoding="utf-8")
            (book / "summaries").mkdir()
            (book / "summaries" / "summary.json").write_text(json.dumps({
                "document": "B", "overall_summary": "O",
                "chapter_summaries": [{"title": e["title"], "page_range": f"{e['start_page']}-{e['end_page']}",
                                       "summary": "s", "chunk_file": f"c{i}.md"}
                                      for i, e in enumerate(entries, 1)]}), encoding="utf-8")
            plain = root / "plain"
            (plain / "chunks").mkdir(parents=True)
            (plain / "chunks" / "c1.md").write_text(
                "# P\n\n*Source: p.pdf, pages 1-1*\n\nriver text", encoding="utf-8")
            (plain / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            with patch.dict("os.environ", {"DATA_CRUNCHER_LLM_MAX_CHAT_CHARS": "20000"}):
                result = DocumentChat(root).prepare_question_payload(["book", "plain"], "what does the river say")
            evidence = result["context_evidence"]
            self.assertLessEqual(len(evidence), 20000 + 200, len(evidence))
            self.assertIn("RAW-CHUNK DOCUMENT METADATA", evidence)


class ExactFactRoutingTests(unittest.TestCase):
    def test_exact_fact_question_routes_to_raw_chunks_not_summary(self):
        import json
        import tempfile
        from pathlib import Path
        from scripts.chat.chat import DocumentChat
        from scripts.chat.evidence import requires_raw_evidence  # task 00247

        assert requires_raw_evidence("What exact words does the book use about the river on page 2?")
        assert requires_raw_evidence("Give me a verbatim quotation from page 42")
        assert requires_raw_evidence("Compare chapter 1 and chapter 2")
        assert not requires_raw_evidence("Give me an overview of this book")
        assert not requires_raw_evidence("Summarize the main points")

        with tempfile.TemporaryDirectory() as tmp:
            archive = Path(tmp) / "book"
            (archive / "summaries").mkdir(parents=True)
            (archive / "chunks").mkdir(parents=True)
            (archive / "original.pdf").write_bytes(b"x")
            unique = "UNIQUE_PHRASE_RIVER_CHARTER_ABEY_12345"
            (archive / "summaries" / "summary.json").write_text(json.dumps(
                {"document": "Book", "total_pages": 2, "overall_summary": "A summary that omits the phrase.",
                 "chapter_summaries": [{"title": "C1", "page_range": "1-2", "summary": "Summary.", "chunk_file": "c1.md"}]}),
                encoding="utf-8")
            (archive / "chunks" / "chapter_001.md").write_text(
                f"# Chapter One\n\n*Source: book.pdf, pages 2-2*\n\nThe river {unique}.", encoding="utf-8")
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            chat = DocumentChat(Path(tmp))
            result = chat.prepare_question_payload(["book"], "What exact words does the book use about the river on page 2?")
            assert unique in result["messages"][-1]["content"], "raw chunk must be supplied"
            assert any(unique[:20] in (s.get("excerpt") or "") for s in result["sources"]), result["sources"]
            assert result.get("context_mode", "").startswith("raw-chunk"), result.get("context_mode")
            overview = chat.prepare_question_payload(["book"], "Give me an overview of this book")
            assert overview["context_mode"] == "ingestion-summary", overview.get("context_mode")


class FollowUpResolutionTests(unittest.TestCase):
    def test_followup_with_no_searchable_terms_uses_prior_turn(self):
        from scripts.chat.retrieval import resolve_query  # task 00247
        history = [{"role": "user", "content": "Tell me about the river charter"},
                   {"role": "assistant", "content": "It is a document."}]
        resolved, inherited = resolve_query("what does it say about the abbey?", history)
        self.assertIn("river", inherited)
        self.assertIn("charter", inherited)
        self.assertIn("abbey", resolved)

    def test_history_not_injected_into_evidence(self):
        import json, tempfile
        from pathlib import Path
        from scripts.chat.chat import DocumentChat
        with tempfile.TemporaryDirectory() as tmp:
            archive = Path(tmp) / "book"
            (archive / "chunks").mkdir(parents=True)
            (archive / "original.pdf").write_bytes(b"x")
            (archive / "chunks" / "c1.md").write_text("# C\n\n*Source: x.pdf, pages 1-1*\n\nThe river charter.", encoding="utf-8")
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            chat = DocumentChat(Path(tmp))
            history = [{"role": "user", "content": "SECRET_HISTORY_TOKEN about river"}]
            result = chat.prepare_question_payload(["book"], "what does it say about the abbey?", history=history)
            evidence = result["messages"][-1]["content"]
            self.assertNotIn("SECRET_HISTORY_TOKEN", evidence)
            self.assertNotIn("SECRET_HISTORY_TOKEN", result.get("context_evidence", ""))

    def test_ambiguous_multidoc_followup_requests_clarification(self):
        import tempfile
        from pathlib import Path
        from scripts.chat.chat import DocumentChat
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ("a", "b"):
                (root / name / "chunks").mkdir(parents=True)
                (root / name / "original.pdf").write_bytes(b"x")
                (root / name / "chunks" / "c1.md").write_text("# C\n\n*Source: x.pdf, pages 1-1*\n\ntext", encoding="utf-8")
                (root / name / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            chat = DocumentChat(root)
            result = chat.answer_question(["a", "b"], "what does it say?")
            self.assertTrue(result.get("needs_clarification"))
            self.assertIn("Which document", result["answer"])


class RelevanceFloorTests(unittest.TestCase):
    def _doc(self, root, name="book", extra=None):
        import tempfile
        archive = root / name
        (archive / "chunks").mkdir(parents=True)
        (archive / "original.pdf").write_bytes(b"x")
        (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
        return archive

    def test_chapter_question_returns_all_relevant_chunks_in_chapter(self):
        import tempfile
        from pathlib import Path
        from scripts.chat.chat import DocumentChat
        with tempfile.TemporaryDirectory() as tmp:
            archive = self._doc(Path(tmp))
            body = lambda n: f"# Chapter 2\n\n*Source: x.pdf, pages {n}-{n}*\n\nwitchcraft council details {n}."
            (archive / "chunks" / "a.md").write_text(body(1), encoding="utf-8")
            (archive / "chunks" / "b.md").write_text(body(2), encoding="utf-8")
            (archive / "chunks" / "c.md").write_text(body(3), encoding="utf-8")
            (archive / "chunks" / "d.md").write_text("# Chapter 9\n\n*Source: x.pdf, pages 9-9*\n\nunrelated.", encoding="utf-8")
            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "witchcraft in chapter 2", top_n=5)
            chapters = [h["title"] for h in hits if h["title"] == "Chapter 2"]
            self.assertGreaterEqual(len(chapters), 3, hits)

    def test_title_match_uses_tokens_not_substring(self):
        import tempfile
        from pathlib import Path
        from scripts.chat.chat import DocumentChat
        with tempfile.TemporaryDirectory() as tmp:
            archive = self._doc(Path(tmp))
            (archive / "chunks" / "cat.md").write_text("# Catalog of rates\n\n*Source: x.pdf, pages 1-1*\n\nsome text", encoding="utf-8")
            (archive / "chunks" / "c2.md").write_text("# Cats\n\n*Source: x.pdf, pages 2-2*\n\ncats are animals", encoding="utf-8")
            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "cat", top_n=5)
            titles = {h["title"] for h in hits}
            self.assertNotIn("Catalog of rates", titles)

    def test_page_reference_has_word_boundary(self):
        import tempfile
        from pathlib import Path
        from scripts.chat.chat import DocumentChat
        with tempfile.TemporaryDirectory() as tmp:
            archive = self._doc(Path(tmp))
            (archive / "chunks" / "a.md").write_text("# A\n\n*Source: x.pdf, pages 12-12*\n\ntext", encoding="utf-8")
            (archive / "chunks" / "b.md").write_text("# B\n\n*Source: x.pdf, pages 1-1*\n\nhp12 text", encoding="utf-8")
            hits = DocumentChat(Path(tmp)).find_relevant_chunks("book", "page 12", top_n=5)
            # the chunk whose source span contains page 12 ranks first
            self.assertEqual(list(hits[0]["page_range"]), [12, 12])

    def test_hyphenated_chapter_number_parsed(self):
        from scripts.chat.chat import DocumentChat
        from scripts.chat.retrieval import parse_chapter_token  # task 00247
        self.assertEqual(parse_chapter_token("twenty-one"), 21)
        self.assertEqual(parse_chapter_token("Twenty-One"), 21)
        self.assertEqual(parse_chapter_token("three"), 3)
        self.assertEqual(parse_chapter_token("4"), 4)
        self.assertEqual(DocumentChat._chapter_title_number("Chapter twenty-one"), 21)


class ChapterOrSummaryEvidenceTests(unittest.TestCase):
    """Task 00237: whole chapter when it fits its share, else its summary, else trim."""

    def _book(self, root, name, chunk_text, summary_chapters=None):
        archive = root / name
        chunks = archive / "chunks"
        chunks.mkdir(parents=True)
        (chunks / "chunk_001_Chapter_1.md").write_text(chunk_text, encoding="utf-8")
        (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
        if summary_chapters is not None:
            (archive / "summaries").mkdir()
            (archive / "summaries" / "summary.json").write_text(json.dumps({
                "document": name, "overall_summary": "Overview.",
                "chapter_summaries": summary_chapters,
            }), encoding="utf-8")
        return archive

    def test_whole_chapter_is_sent_when_it_fits_its_share(self):
        with tempfile.TemporaryDirectory(prefix="dc-00237-fit-") as tmp:
            tail = "TAIL-OF-THE-CHAPTER-MARKER"
            body = ("# Chapter One\n\n*Source: book.pdf, pages 1-9*\n\n"
                    + "The river charter grants the abbey its lands. " + ("filler words here " * 600)
                    + tail)
            self.assertGreater(len(body), 8_000)  # beyond the old retrieval trim
            self._book(Path(tmp), "book", body)
            result = DocumentChat(Path(tmp)).prepare_question_payload(["book"], "what does the charter say")
            evidence = result["messages"][-1]["content"]
            self.assertIn(tail, evidence)  # whole chapter, not the 8k trim
            self.assertIn("river charter", evidence)

    def test_oversized_chapter_falls_back_to_its_generated_summary(self):
        with tempfile.TemporaryDirectory(prefix="dc-00237-summary-") as tmp:
            root = Path(tmp)
            huge = ("# Chapter One\n\n*Source: book.pdf, pages 1-400*\n\n"
                    + "ordinary sentence about the topic. " * 12_000 + "RAW-TAIL-MARKER")
            self._book(root, "big", huge, summary_chapters=[{
                "title": "Chapter One", "page_range": "1-400",
                "summary": "GENERATED-SUMMARY-MARKER: the chapter argues X.",
                "chunk_file": "chunk_001_Chapter_1.md",
            }])
            # A second document without summaries keeps the request on the raw path
            # (the complete-summary path needs every selected document to have one).
            self._book(root, "plain", "# Chapter\n\n*Source: other.pdf, pages 1-1*\n\ntopic text")
            result = DocumentChat(root).prepare_question_payload(["big", "plain"], "tell me about the topic")
            evidence = result["messages"][-1]["content"]
            self.assertIn("GENERATED-SUMMARY-MARKER", evidence)
            self.assertNotIn("RAW-TAIL-MARKER", evidence)
            self.assertNotIn("[... excerpt truncated to fit chat context budget ...]", evidence)

    def test_multi_document_fallback_shares_the_budget(self):
        # No searchable terms -> the fallback path; one giant chunk must not
        # starve the second document out of the evidence.
        with tempfile.TemporaryDirectory(prefix="dc-00237-fair-") as tmp:
            root = Path(tmp)
            self._book(root, "aaa_big", "# Big\n\n*Source: a.pdf, pages 1-99*\n\n" + "x" * 300_000)
            self._book(root, "zzz_small", "# Small\n\n*Source: b.pdf, pages 1-1*\n\nsmall opening text")
            with patch.dict("os.environ", {"DATA_CRUNCHER_LLM_MAX_CHAT_CHARS": "20000"}):
                result = DocumentChat(root).prepare_question_payload(["aaa_big", "zzz_small"], "what is it about?")
            evidence = result["messages"][-1]["content"]
            self.assertIn("document=aaa_big", evidence)
            self.assertIn("document=zzz_small", evidence)
            self.assertIn("small opening text", evidence)


class PromptContractTests(unittest.TestCase):
    def test_output_contract_and_unknown_persona_warning(self):
        import json, tempfile, logging
        from pathlib import Path
        from scripts.chat.chat import DocumentChat, OUTPUT_CONTRACT
        with tempfile.TemporaryDirectory() as tmp:
            archive = Path(tmp) / "book"; (archive / "chunks").mkdir(parents=True)
            (archive / "original.pdf").write_bytes(b"x")
            (archive / "chunks" / "c1.md").write_text("# C\n\n*Source: x.pdf, pages 1-1*\n\ntext", encoding="utf-8")
            (archive / "map.yaml").write_text("entries: []\n", encoding="utf-8")
            chat = DocumentChat(Path(tmp))
            result = chat.prepare_question_payload(["book"], "what?", persona="nonsense")
            system = result["messages"][0]["content"]
            self.assertIn("Confidence:", system); self.assertIn("Suggested follow-ups:", system); self.assertIn("insufficient evidence", system.lower())
            self.assertTrue(chat.last_persona_warning)
