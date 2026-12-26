"""Small extraction/chunking regressions for supported non-PDF formats."""

import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from processing.crunch import DataCruncher


class LogicalFormatRegressionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-formats-")
        self.root = Path(self.temp.name)
        self.cruncher = DataCruncher(str(self.root))

    def tearDown(self):
        self.temp.cleanup()

    def assert_two_sections(self, path):
        sections = self.cruncher.extract_text_sections(path)
        chunks = self.cruncher.chunk_document([], path)
        self.assertEqual(len(sections), 2)
        self.assertEqual(len(chunks), 2)
        self.assertEqual([chunk["title"] for chunk in chunks], ["Chapter One", "Chapter Two"])
        self.assertIn("first section body", chunks[0]["content"])
        self.assertIn("second section body", chunks[1]["content"])
        # Task 00206 step 3: the semantic fallback carries its ordinal.
        self.assertIn("logical section 1 (no PDF page numbers)", chunks[0]["content"])
        self.assertIn("logical section 2 (no PDF page numbers)", chunks[1]["content"])

    def test_txt_headings(self):
        path = self.root / "book.txt"
        path.write_text("Chapter One\nfirst section body\n\nChapter Two\nsecond section body\n", encoding="utf-8")
        self.assert_two_sections(path)

    def test_html_headings(self):
        path = self.root / "book.html"
        path.write_text("<h1>Chapter One</h1><p>first section body</p><h2>Chapter Two</h2><p>second section body</p>", encoding="utf-8")
        self.assert_two_sections(path)

    def test_docx_heading_styles(self):
        path = self.root / "book.docx"
        document = '''<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>
        <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Chapter One</w:t></w:r></w:p>
        <w:p><w:r><w:t>first section body</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Chapter Two</w:t></w:r></w:p>
        <w:p><w:r><w:t>second section body</w:t></w:r></w:p>
        </w:body></w:document>'''
        with zipfile.ZipFile(path, "w") as package:
            package.writestr("word/document.xml", document)
        self.assert_two_sections(path)

    def test_epub_spine_and_html_headings(self):
        path = self.root / "book.epub"
        container = '''<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/book.opf"/></rootfiles></container>'''
        opf = '''<package xmlns="http://www.idpf.org/2007/opf"><manifest>
        <item id="one" href="one.xhtml" media-type="application/xhtml+xml"/>
        <item id="two" href="two.xhtml" media-type="application/xhtml+xml"/>
        </manifest><spine><itemref idref="one"/><itemref idref="two"/></spine></package>'''
        with zipfile.ZipFile(path, "w") as book:
            book.writestr("META-INF/container.xml", container)
            book.writestr("OPS/book.opf", opf)
            book.writestr("OPS/one.xhtml", "<h1>Chapter One</h1><p>first section body</p>")
            book.writestr("OPS/two.xhtml", "<h1>Chapter Two</h1><p>second section body</p>")
        self.assert_two_sections(path)

    def test_scan_epub_preserves_page_locations(self):
        path = self.root / "scan.epub"
        container = '<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/book.opf"/></rootfiles></container>'
        items = "".join(f'<item id="p{i}" href="page_{i}.html" media-type="application/xhtml+xml"/>' for i in range(1, 13))
        refs = "".join(f'<itemref idref="p{i}"/>' for i in range(1, 13))
        opf = f'<package xmlns="http://www.idpf.org/2007/opf"><manifest>{items}</manifest><spine>{refs}</spine></package>'
        with zipfile.ZipFile(path, "w") as book:
            book.writestr("META-INF/container.xml", container)
            book.writestr("OPS/book.opf", opf)
            for i in range(1, 13):
                book.writestr(f"OPS/page_{i}.html", f"<title>Page {i}</title><p>OCR text from scanned page number {i}. " + ("Repeated encyclopedia text. " * 120) + "</p>")
        sections = self.cruncher.extract_text_sections(path)
        self.assertGreater(len(sections), 1)
        self.assertEqual(sections[0]["source_range"].split("-")[0], "1")
        self.assertEqual(sections[-1]["source_range"].split("-")[-1], "12")
        self.assertIn("EPUB source page 1; page_1.html", sections[0]["content"])
        self.assertNotIn("part 1", sections[0]["title"])
        chunks = self.cruncher.chunk_document([], path)
        self.assertIn("EPUB source pages", chunks[0]["content"])

    def test_scan_epub_archive_locations_resolve_inside_original(self):
        # Task 00206 verification, pipeline level: a fresh run of a
        # scan-style EPUB produces map entries and chunks where every
        # location resolves to a file inside original.epub.
        import yaml
        path = self.root / "scan.epub"
        container = '<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/book.opf"/></rootfiles></container>'
        items = "".join(f'<item id="p{i}" href="page_{i}.html" media-type="application/xhtml+xml"/>' for i in range(1, 13))
        refs = "".join(f'<itemref idref="p{i}"/>' for i in range(1, 13))
        opf = f'<package xmlns="http://www.idpf.org/2007/opf"><manifest>{items}</manifest><spine>{refs}</spine></package>'
        with zipfile.ZipFile(path, "w") as book:
            book.writestr("META-INF/container.xml", container)
            book.writestr("OPS/book.opf", opf)
            for i in range(1, 13):
                book.writestr(f"OPS/page_{i}.html", f"<title>Page {i}</title><p>unique scanned page token{i} about rivercharters. " + ("Repeated encyclopedia text. " * 120) + "</p>")
        result = self.cruncher.process_document(path, summarize=False)
        self.assertEqual(result["status"], "processed", result)
        archive = Path(result["archive"])
        with zipfile.ZipFile(archive / "original.epub") as original:
            members = set(original.namelist())
        map_data = yaml.safe_load((archive / "map.yaml").read_text(encoding="utf-8"))
        entries = map_data["entries"]
        self.assertTrue(entries)
        for entry in entries:
            self.assertTrue(entry.get("source_range"), entry)
            locations = entry.get("source_locations") or []
            self.assertTrue(locations, entry)
            for loc in locations:
                self.assertTrue(any(m.endswith("/" + loc) or m == loc for m in members),
                                f"{loc} does not resolve inside original.epub")
        chunk_files = sorted((archive / "chunks_adoc").glob("*.md"))
        self.assertEqual(len(chunk_files), len(entries))
        for chunk_file in chunk_files:
            self.assertIn("EPUB source pages", chunk_file.read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
