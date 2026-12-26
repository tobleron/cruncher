"""Task 033: E2E verify the --compress-archive CLI (dry-run, single migration)."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(ROOT / "_python_scripts"))

from e2e_helpers import (live_llm_enabled, # noqa: E402
    TempProject,
    run_crunch,
    single_archive,
    make_medium_pdf,
)
from archive.compressed_store import is_compressed, resolve_archive  # noqa: E402


class E2EArchiveMigrationTests(unittest.TestCase):
    def setUp(self):
        self.project = TempProject()
        self.pdf = make_medium_pdf(self.project.dir / "data" / "input" / "medium_sample.pdf")

    def tearDown(self):
        self.project.cleanup()

    def _process_uncompressed(self):
        result = run_crunch(self.project, self.pdf, "--no-summarize")
        self.assertIn("processed", result.stdout, result.stdout)
        return single_archive(self.project)

    def test_cli_dry_run_then_migrate(self):
        archive = self._process_uncompressed()
        name = archive.name
        self.assertFalse(is_compressed(archive))

        # Dry-run: archive stays uncompressed.
        result = run_crunch(self.project, self.pdf, "--no-summarize",
                            "--compress-archive", name, "--dry-run")
        self.assertIn("dry-run", result.stdout, result.stdout)
        self.assertFalse(is_compressed(archive), "dry-run must not compress")
        self.assertTrue((archive / "chunks_adoc").is_dir(), "loose files must remain after dry-run")

        # Real migration: archive becomes compressed.
        result = run_crunch(self.project, self.pdf, "--no-summarize",
                            "--compress-archive", name)
        self.assertIn("ok", result.stdout.lower(), result.stdout)
        self.assertTrue(is_compressed(archive), "archive should be compressed after migration")
        self.assertTrue((archive / "payload.lzma").is_file())
        self.assertTrue((archive / "manifest.json").is_file())
        self.assertFalse((archive / "chunks_adoc").is_dir(), "chunks must be packed away")

        # Original checksum intact after migration.
        import hashlib
        cksum = (archive / "cksum").read_text().strip().split()
        contents = resolve_archive(archive)
        originals = list(contents.glob("original.*"))
        self.assertTrue(originals, "original should be extractable")
        self.assertEqual(hashlib.sha256(originals[0].read_bytes()).hexdigest(), cksum[0],
                         "original checksum must be intact after migration")

    def test_cli_batch_migrate_reports_each_archive(self):
        # Process two distinct documents (uncompressed).
        self.pdf = make_medium_pdf(self.project.dir / "data" / "input" / "medium_sample.pdf")
        run_crunch(self.project, self.pdf, "--no-summarize")
        # A second, distinct document.
        book2 = self.project.dir / "data" / "input" / "book2.txt"
        book2.write_text(
            "Chapter One\nbook two section body about gamma.\n\nChapter Two\nbook two more content about delta.\n",
            encoding="utf-8",
        )
        run_crunch(self.project, book2, "--no-summarize")

        archives = [p for p in (self.project.dir / "data" / "archive").iterdir() if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(archives), 2, f"expected two archives, found {archives}")
        for a in archives:
            self.assertFalse(is_compressed(a), "archives should start uncompressed")

        # Batch migrate all: must report each archive and compress both.
        result = run_crunch(self.project, self.pdf, "--no-summarize", "--compress-archive", "all")
        self.assertIn("Summary:", result.stdout, result.stdout)
        for a in archives:
            self.assertTrue(is_compressed(a), f"archive {a.name} should be compressed")
        # The report states the count of migrated archives.
        self.assertIn("2 migrated", result.stdout, result.stdout)


if __name__ == "__main__":
    unittest.main()
