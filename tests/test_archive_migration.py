"""Task 033: archive migration to the compressed format (dry-run, rollback, batch)."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from processing.crunch import DataCruncher  # noqa: E402
from archive.compressed_store import is_compressed  # noqa: E402


def make_book(path: Path, content: str = None) -> Path:
    if content is None:
        content = (
            "Chapter One\nfirst section body with searchable terms about the alpha theory.\n\n"
            "Chapter Two\nsecond section body with different searchable content about the beta model.\n"
        )
    path.write_text(content, encoding="utf-8")
    return path


class ArchiveMigrationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-migration-")
        self.root = Path(self.temp.name)
        self.dc = DataCruncher(str(self.root))
        self.book = make_book(self.root / "book.txt")
        # Process WITHOUT compression -> legacy (uncompressed) archive.
        self.dc.process_document(self.book, summarize=False)

    def tearDown(self):
        self.temp.cleanup()

    def find_archive(self):
        entries = [p for p in self.dc.archive_dir.iterdir()
                   if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(entries), 1, f"expected one archive, found {entries}")
        return entries[0]

    def test_dry_run_does_not_modify(self):
        archive = self.find_archive()
        self.assertFalse(is_compressed(archive))
        result = self.dc.migrate_archive_to_compressed(archive, dry_run=True)
        self.assertEqual(result["status"], "ok", result)
        self.assertIn("dry-run", result["message"])
        # Still uncompressed: loose files present, no payload.
        self.assertFalse(is_compressed(archive))
        self.assertFalse((archive / "payload.lzma").is_file())
        self.assertFalse((archive / "manifest.json").is_file())
        self.assertTrue((archive / "chunks_adoc").is_dir())
        self.assertTrue(list(archive.glob("original.*")))

    def test_migrate_compresses_and_preserves_original(self):
        archive = self.find_archive()
        self.assertFalse(is_compressed(archive))
        result = self.dc.migrate_archive_to_compressed(archive)
        self.assertEqual(result["status"], "ok", result)
        # Now compressed.
        self.assertTrue(is_compressed(archive))
        self.assertTrue((archive / "payload.lzma").is_file())
        self.assertTrue((archive / "manifest.json").is_file())
        # Loose files removed.
        self.assertFalse((archive / "map.yaml").is_file())
        self.assertFalse((archive / "chunks_adoc").is_dir())
        self.assertFalse(list(archive.glob("original.*")))
        # The migrated archive is valid (original checksum + chunks + map intact).
        self.assertTrue(self.dc._archive_entry_valid(archive), "migrated archive must be valid")

    def test_migrate_already_compressed_is_skipped(self):
        archive = self.find_archive()
        result = self.dc.migrate_archive_to_compressed(archive)
        self.assertEqual(result["status"], "ok")
        # Migrating again should skip (already compressed).
        result2 = self.dc.migrate_archive_to_compressed(archive)
        self.assertEqual(result2["status"], "skipped", result2)

    def test_migrate_rolls_back_on_verification_failure(self):
        archive = self.find_archive()
        # Pre-migration check passes (True), verification after pack fails (False).
        # Task 00212: the archive lifecycle moved to archive_store, so the
        # validity check inside migrate_archive_to_compressed is looked up
        # there now (DataCruncher._archive_entry_valid delegates to it).
        with mock.patch("archive.archive_store.archive_entry_valid", side_effect=[True, False]):
            result = self.dc.migrate_archive_to_compressed(archive)
        self.assertEqual(result["status"], "error", result)
        self.assertIn("verification", result["message"])
        # Payload discarded, loose files preserved (original intact).
        self.assertFalse((archive / "payload.lzma").is_file())
        self.assertFalse((archive / "manifest.json").is_file())
        self.assertTrue((archive / "chunks_adoc").is_dir())
        self.assertTrue(list(archive.glob("original.*")))

    def test_migrate_invalid_archive_is_error(self):
        archive = self.find_archive()
        # Empty out all chunks so the pre-migration validity check fails.
        for chunk in (archive / "chunks_adoc").glob("*.md"):
            chunk.write_text("", encoding="utf-8")
        result = self.dc.migrate_archive_to_compressed(archive)
        self.assertEqual(result["status"], "error", result)
        # Original left intact.
        self.assertTrue(list(archive.glob("original.*")))
        self.assertTrue((archive / "chunks_adoc").is_dir())


if __name__ == "__main__":
    unittest.main()
