import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "legacy" / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "scripts" / "processing"))
sys.path.insert(0, str(ROOT / "legacy" / "scripts" / "summarizing"))

from scripts.chat.chat import DocumentChat
from summarize import DocumentSummarizer


class PageMetadataTests(unittest.TestCase):
    def test_page_count_questions_are_deterministic_and_chapter_safe(self):
        self.assertTrue(DocumentChat._is_page_count_question("How many pages does this book have?"))
        self.assertTrue(DocumentChat._is_page_count_question("What is the page count?"))
        self.assertTrue(DocumentChat._is_page_count_question("What is the last page?"))
        self.assertFalse(DocumentChat._is_page_count_question("Where does chapter 3 start?"))
        self.assertFalse(DocumentChat._is_page_count_question("How many pages are in chapter 3?"))

    def test_chat_sends_document_chapter_and_summary_maps_with_separate_page_kinds(self):
        with tempfile.TemporaryDirectory(prefix="page-metadata-") as tmp:
            book = Path(tmp) / "book"
            (book / "chunks").mkdir(parents=True)
            (book / "summaries").mkdir()
            (book / "chunks" / "chapter_003.md").write_text("# Chapter 3\n\nRaw source.\n", encoding="utf-8")
            (book / "map.yaml").write_text(json.dumps({
                "document": "Fixture Book", "total_pdf_pages": 206, "total_pages": 206,
                "page_numbering": {
                    "pdf_page_index_base": 1, "content_start_pdf_page": 5, "content_end_pdf_page": 194,
                    "content_page_count": 190, "front_matter_page_count": 4, "back_matter_page_count": 12,
                    "first_chapter_title": "Chapter 1", "first_chapter_start_pdf_page": 5,
                    "first_chapter_title_pdf_page": 5, "printed_page_offset": None,
                    "printed_page_labels_embedded": False, "printed_page_map": [],
                },
                "entries": [{
                    "title": "Chapter 3", "start_page": 42, "end_page": 67,
                    "start_pdf_page": 42, "end_pdf_page": 67, "page_range": "42-67",
                    "title_pdf_page": 42, "title_printed_page": None,
                    "start_printed_page": None, "end_printed_page": None,
                    "actual_page_count": 26, "summary_available": False, "raw_text_available": True,
                }],
            }), encoding="utf-8")
            (book / "summaries" / "summary.json").write_text(json.dumps({
                "document": "Fixture Book", "total_pages": 147, "total_pdf_pages": 147,
                "overall_summary": "Overview.",
                "chapter_summaries": [{
                    "title": "Chapter 3", "page_range": "42-67", "page_range_pdf": [42, 67],
                    "start_pdf_page": 42, "end_pdf_page": 67, "title_pdf_page": 42,
                    "summary": "Chapter summary.", "summary_scope": "generated summary of chapter; not raw full text",
                    "summary_available": True, "raw_text_available": True,
                }],
            }), encoding="utf-8")

            chat = DocumentChat(Path(tmp))
            metadata = chat._book_metadata("book")
            self.assertEqual(metadata["total_pdf_pages"], 206)
            self.assertEqual(metadata["content_page_count"], 190)
            self.assertEqual(metadata["first_chapter_start_pdf_page"], 5)
            self.assertEqual(metadata["chapter_map"][0]["title_pdf_page"], 42)
            self.assertIn("map total=206, summary total=147", metadata["page_count_mismatch"])

            prepared = chat._prepare_summary_payload(["book"], "What happens in chapter 3?")
            prompt = prepared["messages"][-1]["content"]
            self.assertIn("DOCUMENT METADATA", prompt)
            self.assertIn("CHAPTER MAP", prompt)
            self.assertIn("SUMMARY MAP", prompt)
            self.assertIn("PDF_PHYSICAL_PAGE, PRINTED_PAGE, CONTENT_PAGE", prompt)
            self.assertIn("PAGE RANGE IN BOOK (PDF physical pages): 42-67", prompt)
            self.assertIn("CHAPTER TITLE PDF PAGE: 42", prompt)
            self.assertIn("SUMMARY SCOPE: generated summary of chapter; not raw full text", prompt)
            self.assertIn("SUMMARY PAGE RANGE PDF: 42-67", prompt)
            self.assertIn("summary total=147", prompt)

            page_count = chat._page_count_payload(["book"], "How many pages?")
            self.assertIn("206 physical PDF pages", page_count["answer"])
            self.assertIn("Main-content count (separate from total PDF pages): 190", page_count["answer"])
            self.assertIn("METADATA MISMATCH", page_count["answer"])

    def test_summary_generation_preserves_physical_and_printed_ranges(self):
        summarizer = DocumentSummarizer()
        summarizer.summarize_chunk = lambda content, title, max_words=200: "Generated section summary."
        summarizer._complete = lambda prompt: "Generated overview."
        result = summarizer.generate_document_summary(
            [{
                "name": "chapter_003.md", "title": "Chapter 3", "content": "Source.",
                "start_pdf_page": 42, "end_pdf_page": 67, "start_page": 42, "end_page": 67,
                "title_pdf_page": 42, "title_printed_page": 38, "start_printed_page": 38,
                "end_printed_page": 63, "page_range": "42-67", "page_range_printed": [38, 63],
                "raw_text_available": True,
            }],
            {
                "document": "Fixture Book", "total_pages": 206, "total_pdf_pages": 206,
                "page_numbering": {"printed_page_labels_embedded": True, "printed_page_offset": -4},
                "entries": [{"title": "Chapter 3", "start_pdf_page": 42, "end_pdf_page": 67}],
            },
        )
        chapter = result["chapter_summaries"][0]
        self.assertEqual(chapter["page_range_pdf"], [42, 67])
        self.assertEqual(chapter["page_range_printed"], [38, 63])
        self.assertEqual(chapter["start_pdf_page"], 42)
        self.assertEqual(chapter["end_pdf_page"], 67)
        self.assertEqual(chapter["title_pdf_page"], 42)
        self.assertEqual(chapter["title_printed_page"], 38)
        self.assertEqual(chapter["actual_page_count"], 26)
        self.assertTrue(chapter["summary_available"])
        self.assertEqual(result["document_metadata"]["total_pdf_pages"], 206)
        self.assertEqual(result["document_metadata"]["printed_page_offset"], -4)
        self.assertEqual(result["chapter_map"][0]["title"], "Chapter 3")

    def test_ingestion_map_records_physical_total_front_matter_and_chapter_one(self):
        import fitz
        from crunch import DataCruncher

        with tempfile.TemporaryDirectory(prefix="pdf-page-map-") as tmp:
            root = Path(tmp)
            pdf = root / "book.pdf"
            doc = fitz.open()
            for index in range(10):
                page = doc.new_page()
                page.insert_text((72, 72), f"Page {index + 1}")
            doc.save(str(pdf))
            doc.close()
            cruncher = DataCruncher(str(root))
            toc = [
                {"title": "Front matter", "level": 0, "start_page": 1, "end_page": 4, "page_range": "1-4"},
                {"title": "Chapter 1", "level": 1, "start_page": 5, "end_page": 7, "page_range": "5-7"},
                {"title": "Chapter 3", "level": 1, "start_page": 8, "end_page": 10, "page_range": "8-10"},
            ]
            result = cruncher.create_map_yaml(toc, pdf)
            numbering = result["page_numbering"]
            self.assertEqual(result["total_pdf_pages"], 10)
            self.assertEqual(numbering["original_pdf_page_count"], 10)
            self.assertEqual(numbering["pdf_page_index_base"], 1)
            self.assertEqual(numbering["content_start_pdf_page"], 5)
            self.assertEqual(numbering["first_chapter_start_pdf_page"], 5)
            self.assertEqual(numbering["first_chapter_title_pdf_page"], 5)
            self.assertEqual(numbering["front_matter_page_count"], 4)
            self.assertEqual(result["entries"][1]["start_pdf_page"], 5)
            self.assertEqual(result["entries"][1]["end_pdf_page"], 7)
            self.assertEqual(result["entries"][2]["title_pdf_page"], 8)
            self.assertEqual(result["entries"][2]["actual_page_count"], 3)
            self.assertFalse(result["entries"][2]["summary_available"])
            self.assertEqual(numbering["content_end_pdf_page"], 10)
            self.assertEqual(numbering["content_page_count"], 6)
            self.assertEqual(numbering["main_content_page_count"], 6)
            self.assertEqual(numbering["back_matter_pdf_pages"], [])
            self.assertEqual(numbering["back_matter_page_count"], 0)
            self.assertTrue(numbering["content_end_verified"])

    def test_pdf_back_matter_boundary_populates_verified_content_end(self):
        import fitz
        from crunch import DataCruncher

        with tempfile.TemporaryDirectory(prefix="pdf-back-matter-") as tmp:
            root = Path(tmp)
            pdf = root / "book.pdf"
            doc = fitz.open()
            for index, text in enumerate(["Front", "Chapter 1", "Body", "More body", "Index", "Index entries"]):
                page = doc.new_page()
                page.insert_text((72, 72), text)
            # Keep physical page count at 10 for a clear front/main/back split.
            while doc.page_count < 10:
                doc.new_page()
            doc.save(str(pdf))
            doc.close()
            cruncher = DataCruncher(str(root))
            toc = [
                {"title": "Front matter", "level": 0, "start_page": 1, "end_page": 1, "page_range": "1-1"},
                {"title": "Chapter 1", "level": 1, "start_page": 2, "end_page": 4, "page_range": "2-4"},
                {"title": "Index", "level": 1, "start_page": 5, "end_page": 10, "page_range": "5-10"},
            ]
            result = cruncher.create_map_yaml(toc, pdf)
            numbering = result["page_numbering"]
            self.assertEqual(numbering["content_start_pdf_page"], 2)
            self.assertEqual(numbering["content_end_pdf_page"], 4)
            self.assertEqual(numbering["content_page_count"], 3)
            self.assertEqual(numbering["main_content_page_count"], 3)
            self.assertEqual(numbering["back_matter_start_pdf_page"], 5)
            self.assertEqual(numbering["back_matter_pdf_pages"], [5, 6, 7, 8, 9, 10])
            self.assertEqual(numbering["back_matter_page_count"], 6)
            self.assertEqual(numbering["front_matter_page_count"], 1)
            self.assertTrue(numbering["content_end_verified"])
            self.assertEqual(numbering["back_matter_titles"][0]["title"], "Index")
            self.assertEqual(numbering["printed_page_offset"], None)
            self.assertEqual(numbering["printed_page_count"], None)


if __name__ == "__main__":
    unittest.main()
