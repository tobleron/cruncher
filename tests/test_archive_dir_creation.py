"""Archive commit when `data/archive/` is missing (task 0105).

`if self.archive_dir.exists() or self.archive_dir.mkdir(...)` was falsy in exactly
the case that matters — the directory does not exist — because `mkdir` returns
`None`. The commit body was skipped and `dest` was undefined.
"""

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from processing.crunch import DataCruncher  # noqa: E402


class ArchiveDirCreationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-archivedir-")
        self.root = Path(self.temp.name)

    def tearDown(self):
        self.temp.cleanup()

    def test_processing_creates_a_missing_archive_directory(self):
        cruncher = DataCruncher(str(self.root))
        source = self.root / "book.txt"
        source.write_text(
            "Chapter One\nfirst section body about the alpha theory.\n\n"
            "Chapter Two\nsecond section body about the beta model.\n",
            encoding="utf-8",
        )
        # Simulate a fresh checkout / cleaned workspace: the directory is gone
        # after construction, which is when the bug used to fire.
        shutil.rmtree(cruncher.archive_dir)
        self.assertFalse(cruncher.archive_dir.exists())

        result = cruncher.process_document(source, summarize=False)

        self.assertEqual(result["status"], "processed", result)
        self.assertTrue(cruncher.archive_dir.is_dir())
        entries = [p for p in cruncher.archive_dir.iterdir() if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(entries), 1, entries)
        self.assertEqual(result["archive"], str(entries[0]))

    def test_add_venv_to_path_tolerates_missing_portable_venv_when_deps_import(self):
        # Task 00221: on a fresh clone / CI runner there is no portable venv,
        # but the current env (built from requirements.txt) imports the core
        # deps — add_venv_to_path must proceed instead of sys.exit(1), or
        # importing crunch kills the whole test session.
        from pathlib import Path as _P
        from utils import add_venv_to_path
        self.assertEqual(add_venv_to_path(_P("/nonexistent-venv-00221")), "")

    def test_no_documents_working_copy_tree_is_created(self):
        # Task 00208: documents/ was documented as working copies but no code
        # ever wrote to it (setup_symlinks was imported, never called). The
        # folder left the documented structure; construction must not
        # recreate it, and the pipeline carries no documents_dir.
        cruncher = DataCruncher(str(self.root))
        self.assertFalse(hasattr(cruncher, "documents_dir"))
        self.assertFalse((self.root / "documents").exists())

    def test_repeated_runs_supersede_into_a_recreated_archive_directory(self):
        cruncher = DataCruncher(str(self.root))
        source = self.root / "book.txt"
        source.write_text("Chapter One\nstable content about the alpha theory.\n", encoding="utf-8")
        cruncher.process_document(source, summarize=False)

        shutil.rmtree(cruncher.archive_dir)
        result = cruncher.process_document(source, summarize=False, force=True)

        self.assertIn(result["status"], ("processed", "cached"), result)
        self.assertTrue(cruncher.archive_dir.is_dir())


if __name__ == "__main__":
    unittest.main()