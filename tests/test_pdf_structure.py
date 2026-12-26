"""Regression checks for PDF outline, front-matter, and index boundaries."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))
sys.path.insert(0, str(ROOT / "_python_scripts" / "quality"))

import fitz
import yaml
import evaluate_pdf_structure
from processing.crunch import DataCruncher
from utils import safe_filename_component


class PdfStructureRegressionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-pdf-")
        self.root = Path(self.temp.name)
        self.cruncher = DataCruncher(str(self.root))

    def tearDown(self):
        self.temp.cleanup()

    def make_pdf(self, pages, outline=None, name="fixture.pdf"):
        path = self.root / name
        document = fitz.open()
        for text in pages:
            page = document.new_page()
            page.insert_text((72, 72), text)
        if outline:
            document.set_toc(outline)
        document.save(path)
        document.close()
        return path

    def get_chunks(self, path):
        outline = self.cruncher.extract_pdf_outline(path)
        entries = self.cruncher.extract_pdf_pages_from_outline(path, outline)
        chunks = self.cruncher.chunk_document(entries, path)
        return entries, chunks

    def test_same_page_outline_entries_are_grouped_without_empty_ranges(self):
        path = self.make_pdf(
            ["Chapter 1\nSection 1.1", "Chapter 2"],
            [[1, "Chapter 1", 1], [2, "Section 1.1", 1], [1, "Chapter 2", 2]],
        )
        entries, chunks = self.get_chunks(path)

        self.assertEqual([(e["start_page"], e["end_page"]) for e in entries], [(1, 1), (2, 2)])
        self.assertEqual(entries[0]["outline_headings"], ["Chapter 1", "Section 1.1"])
        self.assertEqual(self.cruncher.validate_pdf_chunks(chunks, 2), [])
        map_data = self.cruncher.create_map_yaml(entries, path)
        self.assertTrue(any("Multiple outline headings" in warning for warning in map_data["warnings"]))
        self.assertIn("text grouped at page resolution", chunks[0]["content"])

    def test_outline_starting_after_page_one_gets_front_matter(self):
        path = self.make_pdf(
            ["Cover", "Chapter 1", "Chapter 2"],
            [[1, "Chapter 1", 2], [1, "Chapter 2", 3]],
        )
        entries, chunks = self.get_chunks(path)

        self.assertEqual(entries[0]["title"], "Front matter")
        self.assertEqual((entries[0]["start_page"], entries[0]["end_page"]), (1, 1))
        self.assertEqual(self.cruncher.validate_pdf_chunks(chunks, 3), [])

    def test_repeated_index_and_bibliography_headers_form_single_sections(self):
        path = self.make_pdf([
            "Contents\nChapter 1 ........\n1\nIndex ........\n20",
            "CHAPTER 1\nBody begins",
            "Index\nAardvark ........ 20",
            "Index\nZebra ........ 21",
            "Bibliography\nSource One",
            "Bibliography\nSource Two",
        ])
        entries, chunks = self.get_chunks(path)
        indexes = [entry for entry in entries if entry["title"].lower().startswith("index")]
        bibliographies = [entry for entry in entries if entry["title"].lower().startswith("bibliography")]

        self.assertEqual(len(indexes), 1)
        self.assertEqual((indexes[0]["start_page"], indexes[0]["end_page"]), (3, 4))
        self.assertEqual(len(bibliographies), 1)
        self.assertEqual((bibliographies[0]["start_page"], bibliographies[0]["end_page"]), (5, 6))
        self.assertEqual(self.cruncher.validate_pdf_chunks(chunks, 6), [])
        self.assertFalse(any("lists an index" in warning
                             for warning in self.cruncher.create_map_yaml(entries, path)["warnings"]))

    def test_contents_index_missing_from_source_is_reported(self):
        path = self.make_pdf([
            "Contents\nChapter 1 ........\n1\nIndex ........\n20",
            "CHAPTER 1\nBody begins",
        ])
        entries, _ = self.get_chunks(path)
        warnings = self.cruncher.create_map_yaml(entries, path)["warnings"]

        self.assertTrue(any("Printed contents lists an index" in warning for warning in warnings))

    def test_typography_fallback_finds_major_un_numbered_headings(self):
        path = self.root / "typography.pdf"
        document = fitz.open()
        content = [
            ("A book title", 24, "hebo"),
            ("Contents", 14, "hebo"),
            ("Introduction", 20, "hebo"),
            ("1 The First Theme", 18, "hebo"),
            ("2 Another Theme", 18, "hebo"),
            ("Conclusion", 20, "hebo"),
        ]
        for heading, size, font in content:
            page = document.new_page()
            page.insert_text((72, 80), heading, fontsize=size, fontname=font)
            page.insert_text((72, 140), "This is a longer paragraph of body text for measuring the normal font size.", fontsize=11)
        document.save(path)
        document.close()

        entries, chunks = self.get_chunks(path)
        titles = [entry["title"] for entry in entries]

        self.assertEqual(titles[0], "Front matter")
        self.assertEqual(titles[1:], ["Introduction", "1 The First Theme", "2 Another Theme", "Conclusion"])
        self.assertEqual(self.cruncher.validate_pdf_chunks(chunks, 6), [])
        self.cruncher.create_map_yaml(entries, path)
        self.assertEqual(self.cruncher._layout_pdf_candidates[0]["confidence"],
                         "low; typography fallback, review recommended")

    def test_typography_fallback_accepts_standalone_uppercase_chapter_marker(self):
        path = self.root / "uppercase_chapter.pdf"
        document = fitz.open()
        page = document.new_page()
        page.insert_text((72, 65), "CHAPTER ONE", fontsize=13, fontname="helv")
        page.insert_text((72, 100), "A Prominent Chapter Title", fontsize=24, fontname="helv")
        page.insert_text((72, 170), "This body paragraph is long enough to define the normal body font size.", fontsize=12)
        document.save(path)
        document.close()
        doc = fitz.open(path)
        candidates = self.cruncher._detect_layout_pdf_sections(doc)
        doc.close()
        self.assertEqual(candidates[0][1], "CHAPTER ONE")

    def test_structure_evaluator_checks_map_coverage_and_boundary_agreement(self):
        path = self.make_pdf(["Cover", "CHAPTER 1 First", "CHAPTER 2 Second"])
        entries, _ = self.get_chunks(path)
        map_path = self.root / "map.yaml"
        map_path.write_text(yaml.safe_dump({"entries": entries}), encoding="utf-8")

        report = evaluate_pdf_structure.candidates(path)
        evaluate_pdf_structure.compare_map(report, path, map_path)

        review = report["map_review"]
        self.assertEqual(review["boundary_comparison"]["matched_count"], 2)
        self.assertEqual(review["boundary_comparison"]["mapped_start_count"], 2)
        self.assertEqual(review["issues"], [])
        self.assertTrue(all(item["title_text_evidence"]["term_coverage"] == 1.0
                            for item in review["mapped_sections"]))
        self.assertIn("not independent accuracy evidence", review["evaluation_basis"])

    def test_structure_evaluator_includes_embedded_outline_entries(self):
        path = self.make_pdf(
            ["Chapter 1 Start", "Section 1.1 Details", "Chapter 2 Start"],
            [[1, "Chapter 1 Start", 1], [2, "Section 1.1 Details", 2], [1, "Chapter 2 Start", 3]],
        )
        entries, _ = self.get_chunks(path)
        map_path = self.root / "outline-map.yaml"
        map_path.write_text(yaml.safe_dump({"entries": entries}), encoding="utf-8")
        report = evaluate_pdf_structure.candidates(path)
        evaluate_pdf_structure.compare_map(report, path, map_path)

        self.assertEqual(len(report["outline_candidates"]), 3)
        comparison = report["map_review"]["boundary_comparison"]
        self.assertEqual(comparison["candidate_source"], "embedded PDF outline and text heading pages")
        self.assertEqual(comparison["matched_count"], 3)

    def test_archive_integrity_manifest_detects_modified_chunk(self):
        archive = self.root / "archive-entry"
        chunks_dir = archive / "chunks_adoc"
        chunks_dir.mkdir(parents=True)
        original = archive / "original.txt"
        original.write_text("source", encoding="utf-8")
        checksum = self.cruncher.compute_checksum(original)
        (archive / "cksum").write_text(f"{checksum}  source.txt\n", encoding="utf-8")
        (archive / "map.yaml").write_text(yaml.safe_dump({
            "entries": [{"title": "Section 1", "start_page": 1, "end_page": 1}]
        }), encoding="utf-8")
        chunk = chunks_dir / "chunk_001.md"
        chunk.write_text("# Section 1\n\nSource evidence", encoding="utf-8")
        self.cruncher._write_integrity_manifest(archive)

        self.assertTrue(self.cruncher._archive_entry_valid(archive, checksum))
        chunk.write_text("# Section 1\n\nCorrupted evidence", encoding="utf-8")
        self.assertFalse(self.cruncher._archive_entry_valid(archive, checksum))

    def test_filename_component_is_bounded_in_utf8_bytes(self):
        name = safe_filename_component("sulphur " + "é" * 300)
        self.assertLessEqual(len(name.encode("utf-8")), 100)
        self.assertNotIn("/", name)

    def test_invalid_external_outline_destinations_are_ignored(self):
        class FakeDocument:
            page_count = 2
            pages = ["Valid chapter", "Second chapter"]
            def get_toc(self):
                return [[1, "Valid chapter", 1], [1, "External link", -1], [1, "Second chapter", 2]]
            def __getitem__(self, index):
                return FakePage(self.pages[index])
            def __len__(self): return self.page_count
            def close(self):
                pass
        class FakePage:
            def __init__(self, text): self.text = text
            def get_text(self, mode): return self.text

        with patch("processing.crunch.fitz.open", return_value=FakeDocument()), \
                patch.object(self.cruncher, "_detect_major_pdf_sections", return_value=[]):
            result = self.cruncher.extract_pdf_outline(self.root / "mock.pdf")
        self.assertEqual([item[1] for item in result], ["Valid chapter", "Second chapter"])

    def test_unstructured_pdf_uses_page_groups_and_reports_low_confidence(self):
        path = self.make_pdf(["First page has searchable words.", "Second page has more words.", "Third page ends the text."])
        entries = self.cruncher._fallback_pdf_page_groups(path, target_chars=8)
        chunks = self.cruncher.chunk_document(entries, path)
        self.assertEqual([(e["start_page"], e["end_page"]) for e in entries], [(1, 1), (2, 2), (3, 3)])
        self.assertEqual(self.cruncher.validate_pdf_chunks(chunks, 3), [])
        self.cruncher._page_group_fallback = True
        map_data = self.cruncher.create_map_yaml(entries, path)
        self.assertEqual(map_data["structure_detection"]["method"], "physical_page_groups")
        self.assertTrue(any("must not be treated as semantic chapters" in w for w in map_data["warnings"]))

    def test_chapter_number_prefix_does_not_match_decimal_body_reference(self):
        path = self.make_pdf(["CHAPTER 1 First", "Chapter 2.11 gives a list within the paragraph."])
        entries = self.cruncher.extract_pdf_outline(path)
        titles = [entry[1] for entry in entries]
        self.assertFalse(any("2.11" in title for title in titles))

    def test_dense_page_with_unmatched_outline_title_is_omitted_as_false_boundary(self):
        path = self.make_pdf(
            ["CHAPTER 1 First", "This is a dense body page with enough extracted text to distinguish it from a blank image page. " * 4,
             "CHAPTER 2 Second"],
            [[1, "Chapter 1 First", 1], [1, "Princess", 2], [1, "Chapter 2 Second", 3]],
        )
        entries = self.cruncher.extract_pdf_outline(path)
        titles = [entry[1] for entry in entries]
        self.assertNotIn("Princess", titles)
        self.assertEqual(self.cruncher._outline_rejected[0]["physical_page"], 2)
        map_data = self.cruncher.create_map_yaml(
            self.cruncher.extract_pdf_pages_from_outline(path, entries), path)
        self.assertTrue(any("omitted as likely false chapter boundaries" in warning
                            for warning in map_data["warnings"]))

    def test_interrupted_processing_does_not_publish_partial_archive_or_hit_cache(self):
        with tempfile.TemporaryDirectory(prefix="archive-recovery-") as tmp:
            root = Path(tmp)
            dc = DataCruncher(str(root))
            src = root / "sample.txt"
            src.write_text("Chapter 1\nStart\n\nBody text.\n", encoding="utf-8")

            # Simulate an interrupted/corrupt archive already in data/archive/
            checksum = dc.compute_checksum(src)
            corrupt = dc.archive_dir / f"sample_{checksum[:16]}"
            (corrupt / "chunks_adoc").mkdir(parents=True)
            (corrupt / "cksum").write_text(f"{checksum}  sample.txt\n", encoding="utf-8")
            # Missing map.yaml and original -> must NOT be treated as a cache hit
            self.assertFalse(dc._archive_entry_valid(corrupt))
            self.assertIsNone(dc.find_archive_entry(checksum))

            # Simulate an error mid-processing before final publication
            with patch.object(dc, "chunk_document", side_effect=RuntimeError("simulated crash")):
                with self.assertRaises(RuntimeError):
                    dc.process_document(src)

            # No partial staging directory should remain published as a valid archive
            valid_entries = [p for p in dc.archive_dir.iterdir()
                             if p.is_dir() and p.name != "_templates" and dc._archive_entry_valid(p)]
            self.assertEqual(valid_entries, [])


if __name__ == "__main__":
    unittest.main()
