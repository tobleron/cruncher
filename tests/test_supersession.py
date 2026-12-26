"""Task 066: one live archive per checksum, with explicit supersession."""

import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from processing.crunch import DataCruncher, is_live_archive_dir  # noqa: E402
from web_docs import canonical_archive_name, cross_document_search  # noqa: E402


CONTENT = b"Chapter One\nThe river charter mentions the abbey and its lands.\n"


def make_entry(archive_dir: Path, name: str, chunks: dict = None, content: bytes = None) -> Path:
    entry = archive_dir / name
    (entry / "chunks_adoc").mkdir(parents=True, exist_ok=True)
    payload = CONTENT if content is None else content
    (entry / "original.txt").write_bytes(payload)
    digest = hashlib.sha256(payload).hexdigest()
    (entry / "cksum").write_text(f"{digest}  original.txt\n", encoding="utf-8")
    chunks = chunks or {"chapter_001.md": "# Chapter One\n\n*Source: pages 1-1*\n\nThe river charter.\n"}
    for filename, text in chunks.items():
        (entry / "chunks_adoc" / filename).write_text(text, encoding="utf-8")
    entries = "".join(f"  - title: Chapter {i}\n    start_page: {i}\n    end_page: {i}\n"
                      for i in range(1, len(chunks) + 1))
    (entry / "map.yaml").write_text("document: Book\nentries:\n" + entries, encoding="utf-8")
    return entry


class SupersessionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="dc-supersede-")
        self.root = Path(self.temp.name)
        self.dc = DataCruncher(str(self.root))

    def tearDown(self):
        self.temp.cleanup()

    def live_entries(self):
        return [p for p in self.dc.archive_dir.iterdir() if is_live_archive_dir(p)]

    def test_force_reprocess_supersedes_previous_entry(self):
        source = self.root / "book.txt"
        source.write_bytes(CONTENT)
        digest = self.dc.compute_checksum(source)
        first = self.dc.process_document(source, summarize=False, force=True)
        self.assertEqual(first["status"], "processed", first)
        self.assertEqual(len(self.live_entries()), 1)
        first_name = self.live_entries()[0].name
        # A --force reprocess must replace the live entry, not create a
        # `_forced_<stamp>` sibling.
        second = self.dc.process_document(source, summarize=False, force=True)
        self.assertEqual(second["status"], "processed", second)
        live = self.live_entries()
        self.assertEqual(len(live), 1, live)
        self.assertEqual(live[0].name, first_name)
        superseded = list((self.dc.archive_dir / "_superseded" / digest).rglob("supersession.json"))
        self.assertEqual(len(superseded), 1)
        metadata = json.loads(superseded[0].read_text())
        self.assertEqual(metadata["superseded_by"], first_name)
        self.assertEqual(self.dc.find_archive_entry(digest), live[0])

    def test_superseded_entries_fail_integrity_and_are_not_found(self):
        entry = make_entry(self.dc.archive_dir, "book_a")
        checksum = self.dc.compute_checksum(entry / "original.txt")
        self.assertEqual(self.dc.find_archive_entry(checksum), entry)
        moved = self.dc.supersede_archive(entry, checksum, "book_b")
        self.assertTrue((moved / "supersession.json").is_file())
        self.assertFalse(self.dc._archive_entry_valid(moved))
        self.assertIsNone(self.dc.find_archive_entry(checksum))
        self.assertEqual(self.live_entries(), [])

    def test_cleanup_superseded_dry_run_then_apply(self):
        make_entry(self.dc.archive_dir, "book_a")
        make_entry(self.dc.archive_dir, "book_b",
                   {"chapter_001.md": "# C\n\n*Source: pages 1-1*\n\ntext\n",
                    "chapter_002.md": "# C2\n\n*Source: pages 2-2*\n\ntext\n"})
        report = self.dc.cleanup_superseded(dry_run=True)
        self.assertEqual(len(report["planned"]), 1)
        self.assertEqual(len(self.live_entries()), 2)
        applied = self.dc.cleanup_superseded(dry_run=False)
        self.assertEqual(applied["moved"], ["book_a"])
        self.assertEqual([p.name for p in self.live_entries()], ["book_b"])

    def test_canonical_name_prefers_most_chunks_then_name(self):
        # (`_canonical_doc_names`' de-dup assertion moved to the legacy app's
        # tests with webserver.py; the library helper is covered here.)
        make_entry(self.dc.archive_dir, "zeta", {"chapter_001.md": "# Z\n\nx\n"})
        make_entry(self.dc.archive_dir, "alpha", {"chapter_001.md": "# A\n\nx\n"})
        self.assertEqual(canonical_archive_name(self.dc.archive_dir, "zeta"), "alpha")

    def test_cross_document_search_merges_duplicate_fingerprints(self):
        chunks = {"chapter_001.md": "# Chapter One\n\n*Source: pages 1-1*\n\nThe river charter.\n"}
        make_entry(self.dc.archive_dir, "copy_a", chunks)
        make_entry(self.dc.archive_dir, "copy_b", chunks)
        result = cross_document_search("river charter", archive_dir=self.dc.archive_dir)
        self.assertEqual(result["error"] if "error" in result else "", "")
        names = [r["name"] for r in result["results"]]
        self.assertEqual(len(names), len(set(names)), result)
        self.assertTrue(all(name == "copy_a" for name in names), result)


class CleanupSupersededCliTests(unittest.TestCase):
    """The flag wiring, not just the method: `--dry-run` must not move anything."""

    def test_cli_dry_run_previews_without_touching_the_library(self):
        with tempfile.TemporaryDirectory(prefix="dc-cleanup-cli-") as tmp:
            root = Path(tmp)
            make_entry(root / "data" / "archive", "book_a")
            make_entry(root / "data" / "archive", "book_b",
                       {"c1.md": "# C\n\nx\n", "c2.md": "# C2\n\ny\n"})
            script = ROOT / "_python_scripts" / "processing" / "crunch.py"
            run = subprocess.run(
                [sys.executable, "-I", str(script), "--project-dir", str(root),
                 "--cleanup-superseded", "--dry-run"],
                capture_output=True, text=True, timeout=180)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            self.assertIn("preview", run.stdout, run.stdout)
            self.assertNotIn("[moved]", run.stdout, run.stdout)
            self.assertIn("duplicate: 1", run.stdout, run.stdout)
            # The preview must leave both entries live.
            live = sorted(p.name for p in (root / "data" / "archive").iterdir() if p.is_dir())
            self.assertEqual(live, ["book_a", "book_b"], live)

    def test_cli_without_dry_run_applies_the_move(self):
        with tempfile.TemporaryDirectory(prefix="dc-cleanup-cli-") as tmp:
            root = Path(tmp)
            make_entry(root / "data" / "archive", "book_a")
            make_entry(root / "data" / "archive", "book_b",
                       {"c1.md": "# C\n\nx\n", "c2.md": "# C2\n\ny\n"})
            script = ROOT / "_python_scripts" / "processing" / "crunch.py"
            run = subprocess.run(
                [sys.executable, "-I", str(script), "--project-dir", str(root),
                 "--cleanup-superseded"],
                capture_output=True, text=True, timeout=180)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            self.assertIn("[moved]", run.stdout, run.stdout)
            live = sorted(p.name for p in (root / "data" / "archive").iterdir()
                          if p.is_dir() and p.name != "_superseded")
            self.assertEqual(live, ["book_b"], live)


class PruneSupersededTests(unittest.TestCase):
    """Task 00114: --prune-superseded removes live-backed buckets, keeps orphans."""

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="dc-prune-")
        self.root = Path(self.temp.name)
        self.dc = DataCruncher(str(self.root))
        # One live entry and its superseded bucket, plus an orphan bucket
        # whose checksum has no live counterpart.
        self.live = make_entry(self.dc.archive_dir, "book_a")
        self.live_digest = self.dc.compute_checksum(self.live / "original.txt")
        self.orphan_digest = hashlib.sha256(b"orphaned original").hexdigest()
        for digest, name in ((self.live_digest, "book_a_old"), (self.orphan_digest, "book_gone")):
            moved = self.dc.archive_dir / "_superseded" / digest / "20260101000000000000" / name
            (moved / "chunks_adoc").mkdir(parents=True)
            (moved / "original.txt").write_bytes(b"x" * 100)
            (moved / "supersession.json").write_text("{}", encoding="utf-8")

    def tearDown(self):
        self.temp.cleanup()

    def buckets(self):
        store = self.dc.archive_dir / "_superseded"
        return sorted(p.name for p in store.iterdir()) if store.is_dir() else []

    def test_dry_run_reports_sizes_and_touches_nothing(self):
        report = self.dc.prune_superseded(dry_run=True)
        self.assertEqual(report["pruned"], [self.live_digest])
        self.assertEqual(report["kept_no_live"], [self.orphan_digest])
        self.assertEqual(report["errors"], [])
        self.assertGreater(report["total_bytes"], 0)
        self.assertEqual(self.buckets(), sorted([self.live_digest, self.orphan_digest]))
        rows = {r["checksum"]: r for r in report["checksums"]}
        self.assertTrue(rows[self.live_digest]["has_live"])
        self.assertFalse(rows[self.orphan_digest]["has_live"])
        self.assertEqual(rows[self.live_digest]["entries"], ["book_a_old"])

    def test_apply_prunes_live_backed_and_keeps_orphan(self):
        report = self.dc.prune_superseded(dry_run=False)
        self.assertEqual(report["errors"], [])
        self.assertEqual(self.buckets(), [self.orphan_digest])
        self.assertTrue(self.live.is_dir())  # the live entry itself is untouched


class PruneSupersededCliTests(unittest.TestCase):
    """The flag wiring: --dry-run previews, the bare flag applies (00114)."""

    def _library(self, root: Path) -> str:
        live = make_entry(root / "data" / "archive", "book_a")
        digest = hashlib.sha256((live / "original.txt").read_bytes()).hexdigest()
        moved = root / "data" / "archive" / "_superseded" / digest / "20260101000000000000" / "book_a_old"
        moved.mkdir(parents=True)
        (moved / "original.txt").write_bytes(b"y" * 50)
        return digest

    def _run(self, root: Path, *extra: str):
        script = ROOT / "_python_scripts" / "processing" / "crunch.py"
        return subprocess.run(
            [sys.executable, "-I", str(script), "--project-dir", str(root),
             "--prune-superseded", *extra],
            capture_output=True, text=True, timeout=180)

    def test_cli_dry_run_previews_without_touching_the_store(self):
        with tempfile.TemporaryDirectory(prefix="dc-prune-cli-") as tmp:
            root = Path(tmp)
            digest = self._library(root)
            run = self._run(root, "--dry-run")
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            self.assertIn("[preview]", run.stdout, run.stdout)
            self.assertTrue((root / "data" / "archive" / "_superseded" / digest).is_dir())

    def test_cli_without_dry_run_applies_the_prune(self):
        with tempfile.TemporaryDirectory(prefix="dc-prune-cli-") as tmp:
            root = Path(tmp)
            digest = self._library(root)
            run = self._run(root)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            self.assertIn("[pruned]", run.stdout, run.stdout)
            self.assertFalse((root / "data" / "archive" / "_superseded" / digest).exists())
            self.assertTrue((root / "data" / "archive" / "book_a").is_dir())


if __name__ == "__main__":
    unittest.main()
