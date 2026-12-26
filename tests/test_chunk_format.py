"""Task 067: chunk-format validator actually validates real chunks."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from chunking.chunk_format import check_chunk_content, iter_chunks, main  # noqa: E402

CHUNK = """# Chapter One

*Source: book.pdf, pages 1-3*

The body text of the chunk.
"""

LOGICAL_CHUNK = """# Chapter One

*Source: book.epub; logical section (no PDF page numbers)*

The body text of the chunk.
"""

EPUB_CHUNK = """# Chapter One

*Source: book.epub; EPUB source pages 720-720*

The body text of the chunk.
"""


def write_chunk(directory: Path, name: str, text: str) -> Path:
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / name
    path.write_text(text, encoding="utf-8")
    return path


class ChunkContentTests(unittest.TestCase):
    def test_valid_variants_pass(self):
        ordinal_logical = LOGICAL_CHUNK.replace(
            "logical section (no PDF page numbers)", "logical section 3 (no PDF page numbers)")
        for sample in (CHUNK, LOGICAL_CHUNK, EPUB_CHUNK, ordinal_logical):
            self.assertEqual(check_chunk_content(sample), [], sample)

    def test_malformed_chunks_report_actionable_issues(self):
        issues = check_chunk_content("no heading\n*Source: x.pdf, pages 1-1*\nbody")
        self.assertTrue(any("heading" in i for i in issues), issues)
        issues = check_chunk_content("# Title\n\nbody without source")
        self.assertTrue(any("Source" in i for i in issues), issues)
        issues = check_chunk_content("# Title\n\n*Source: x.pdf, pages 1-1*\n")
        self.assertTrue(any("body" in i for i in issues), issues)
        self.assertTrue(check_chunk_content("   \n  "))
        issues = check_chunk_content("# Title\n\n*Source: x.pdf, something*\nbody")
        self.assertTrue(any("page range" in i or "logical-section" in i for i in issues), issues)


class IterChunksTests(unittest.TestCase):
    def test_single_file_directory_of_chunks_and_archive_root(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "data" / "archive"
            # Archive root with two entries.
            write_chunk(archive / "doc_a" / "chunks_adoc", "chunk_001.md", CHUNK)
            write_chunk(archive / "doc_a" / "chunks_adoc", "chunk_002.md", CHUNK)
            write_chunk(archive / "doc_b" / "chunks_adoc", "chunk_001.md", CHUNK)
            chunks_dir = write_chunk(archive / "doc_a" / "chunks_adoc", "chunk_001.md", CHUNK).parent
            # single file
            single = write_chunk(root, "one.md", CHUNK)
            self.assertEqual(list(iter_chunks(single)), [single])
            # directory of *.md
            self.assertEqual(len(list(iter_chunks(chunks_dir))), 2)
            # archive-entry root
            self.assertEqual(len(list(iter_chunks(archive / "doc_a"))), 2)
            # archive collection root
            self.assertEqual(len(list(iter_chunks(archive))), 3)
            # missing directory yields nothing
            self.assertEqual(list(iter_chunks(root / "nope")), [])

    def test_non_live_archive_dirs_are_skipped_in_whole_archive_walk(self):
        # Task 00210: _ui_legacy (and the other non-live dirs) hold READMEs,
        # not chunks; a whole-archive walk must not report them, at any sample size.
        from utils import NON_LIVE_ARCHIVE_DIRS
        from chunking.chunk_format import NON_LIVE_DIRS
        self.assertEqual(NON_LIVE_DIRS, NON_LIVE_ARCHIVE_DIRS)
        self.assertIn("_ui_legacy", NON_LIVE_ARCHIVE_DIRS)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "data" / "archive"
            write_chunk(archive / "doc" / "chunks_adoc", "chunk_001.md", CHUNK)
            write_chunk(archive / "_ui_legacy", "README.md", "# Legacy UI\n\nNo source line here.\n")
            write_chunk(archive / "_templates", "README.md", "template, not a chunk\n")
            self.assertEqual(len(list(iter_chunks(archive))), 1)
            self.assertEqual(main([str(archive)]), 0)

    def test_archive_without_chunks_directory_is_not_a_bogus_issue(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_chunk(root / "data" / "archive" / "legacy", "x.txt", "ignored")
            self.assertEqual(list(iter_chunks(root / "data" / "archive")), [])


class CliTests(unittest.TestCase):
    def test_default_mode_checks_real_chunks_and_skips_missing(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_chunk(root / "data" / "archive" / "doc" / "chunks_adoc", "chunk_001.md", CHUNK)
            # An archive without a chunks_adoc/ directory is skipped, not an issue.
            (root / "data" / "archive" / "empty_entry").mkdir(parents=True)
            with tempfile.TemporaryDirectory() as other:
                pass
            code = main([str(root / "data" / "archive"), str(root / "nope")])
            self.assertEqual(code, 0)
            self.assertEqual(main([str(root / "data" / "archive" / "doc" / "chunks_adoc")]), 0)

    def test_malformed_fixture_is_reported_with_exit_code(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_chunk(root / "data" / "archive" / "doc" / "chunks_adoc", "chunk_001.md",
                        "not a heading\nno source\n\n")
            self.assertEqual(main([str(root / "data" / "archive")]), 1)

    def test_sample_limits_real_chunk_count(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for i in range(5):
                write_chunk(root / "data" / "archive" / "doc" / "chunks_adoc", f"chunk_{i:03d}.md", CHUNK)
            self.assertEqual(main([str(root / "data" / "archive"), "--sample", "2"]), 0)

    def test_cli_on_real_archive_checks_nonzero(self):
        archive = ROOT / "data" / "archive"
        # Slim/public clones carry no library chunks (task 00221) — premise absent here.
        if not archive.is_dir() or len(list(archive.glob("*/chunks_adoc/*.md"))) < 3:
            self.skipTest("no real archive chunks in this checkout")
        venv = ROOT / "portable_tools" / "venv_data_cruncher" / "bin" / "python"
        python = str(venv) if venv.exists() else sys.executable
        result = subprocess.run(
            [python, str(ROOT / "_python_scripts" / "chunking" / "chunk_format.py"),
             str(archive), "--sample", "3"],
            capture_output=True, text=True, timeout=120,
        )
        self.assertIn("checked=3", result.stdout, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
