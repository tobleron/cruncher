"""Task 065: verifiable, defensively parsed archive checksum manifests."""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from processing.crunch import DataCruncher, parse_cksum  # noqa: E402
from archive.compressed_store import resolve_archive  # noqa: E402


def make_archive(root: Path, name: str = "doc", *, legacy_name: str = None,
                 integrity: bool = False) -> tuple:
    """Create a minimal, internally consistent archive entry."""
    archive = root / "data" / "archive" / name
    (archive / "chunks_adoc").mkdir(parents=True)
    content = b"Chapter One\nThe quick brown fox jumps over the lazy dog.\n"
    (archive / "original.txt").write_bytes(content)
    digest = hashlib.sha256(content).hexdigest()
    label = legacy_name or "original.txt"
    (archive / "cksum").write_text(f"{digest}  {label}\n", encoding="utf-8")
    (archive / "map.yaml").write_text(
        "document: doc\nentries:\n  - title: Chapter One\n    start_page: 1\n    end_page: 1\n",
        encoding="utf-8",
    )
    (archive / "chunks_adoc" / "chapter_001.md").write_text(
        "# Chapter One\n\n*Source: Chapter One; pages 1-1*\n\nThe quick brown fox.\n", encoding="utf-8"
    )
    if integrity:
        files = {p.relative_to(archive).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                 for p in [archive / "cksum", archive / "original.txt", archive / "map.yaml",
                           archive / "chunks_adoc" / "chapter_001.md"]}
        (archive / "integrity.json").write_text(
            json.dumps({"algorithm": "sha256", "files": files}, indent=2) + "\n", encoding="utf-8"
        )
    return archive, digest


class ChecksumParsingTests(unittest.TestCase):
    def test_parses_modern_and_legacy_lines_with_spaces_in_names(self):
        digest = "a" * 64
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "cksum"
            path.write_text(f"{digest}  original.pdf\n", encoding="utf-8")
            self.assertEqual(parse_cksum(path), (digest, "original.pdf"))
            path.write_text(f"{digest} *David Icke - Book.pdf\n", encoding="utf-8")
            self.assertEqual(parse_cksum(path), (digest, "David Icke - Book.pdf"))
            path.write_text(f"{digest}  legacy name.pdf\n", encoding="utf-8")
            self.assertEqual(parse_cksum(path), (digest, "legacy name.pdf"))

    def test_malformed_manifests_return_none_without_raising(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "cksum"
            for payload in ("", "not a hash at all\n", "abc  original.pdf\n", "\x00\x01\x02"):
                path.write_bytes(payload.encode("utf-8") if isinstance(payload, str) else payload)
                self.assertIsNone(parse_cksum(path), payload)
            self.assertIsNone(parse_cksum(Path(tmp) / "missing"))


class ChecksumVerificationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="dc-checksum-")
        self.root = Path(self.temp.name)
        self.cruncher = DataCruncher(str(self.root))

    def tearDown(self):
        self.temp.cleanup()

    def test_cksum_names_archived_original_and_verifies_locally(self):
        archive, digest = make_archive(self.root, integrity=True)
        recorded, filename = parse_cksum(archive / "cksum")
        self.assertEqual(filename, "original.txt")
        # Reproduce `sha256sum -c cksum` from inside the archive.
        self.assertEqual(hashlib.sha256((archive / filename).read_bytes()).hexdigest(), recorded)
        self.assertTrue(self.cruncher._archive_entry_valid(archive, digest))

    def test_renamed_original_with_identical_bytes_fails_verification(self):
        archive, digest = make_archive(self.root)
        (archive / "original.txt").rename(archive / "original.dat")
        self.assertFalse(self.cruncher._archive_entry_valid(archive, digest))

    def test_legacy_manifest_remains_usable_until_migrated(self):
        archive, digest = make_archive(self.root, legacy_name="Input Document.txt")
        self.assertTrue(self.cruncher._archive_entry_valid(archive, digest))
        self.assertEqual(self.cruncher.find_archive_entry(digest), archive)

    def test_corrupt_cksum_is_skipped_instead_of_crashing_batch_discovery(self):
        good, digest = make_archive(self.root, name="good")
        broken = self.root / "data" / "archive" / "broken"
        broken.mkdir(parents=True)
        (broken / "cksum").write_bytes(b"\x00\x01\x02")
        self.assertEqual(self.cruncher.find_archive_entry(digest), good)

    def test_processed_archive_has_verifiable_manifest(self):
        source = self.root / "book.txt"
        source.write_text("Chapter One\nAlpha beta gamma.\n", encoding="utf-8")
        digest = self.cruncher.compute_checksum(source)
        result = self.cruncher.process_document(source, summarize=False)
        self.assertEqual(result["status"], "processed", result)
        entries = [p for p in self.cruncher.archive_dir.iterdir() if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(entries), 1)
        recorded, filename = parse_cksum(entries[0] / "cksum")
        self.assertEqual(recorded, digest)
        self.assertTrue(filename.startswith("original."))
        self.assertEqual(hashlib.sha256((entries[0] / filename).read_bytes()).hexdigest(), recorded)
        self.assertEqual(self.cruncher.find_archive_entry(digest), entries[0])


class ChecksumMigrationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="dc-checksum-migrate-")
        self.root = Path(self.temp.name)
        self.cruncher = DataCruncher(str(self.root))

    def tearDown(self):
        self.temp.cleanup()

    def test_dry_run_changes_nothing_and_apply_is_atomic(self):
        archive, digest = make_archive(self.root, legacy_name="Input Document.txt", integrity=True)
        before = (archive / "cksum").read_text()
        before_manifest = (archive / "integrity.json").read_text()
        planned = self.cruncher.migrate_cksum(archive.name, dry_run=True)
        self.assertEqual(planned["status"], "planned")
        self.assertEqual(planned["to"], "original.txt")
        self.assertEqual((archive / "cksum").read_text(), before)
        result = self.cruncher.migrate_cksum(archive.name)
        self.assertEqual(result["status"], "ok", result)
        self.assertEqual(parse_cksum(archive / "cksum"), (digest, "original.txt"))
        self.assertEqual(self.cruncher._integrity_manifest_errors(archive), [])
        self.assertNotEqual((archive / "integrity.json").read_text(), before_manifest)
        self.assertEqual(self.cruncher.migrate_cksum(archive.name)["status"], "skipped")

    def test_bare_digest_manifest_is_repairable(self):
        """task 0106: a 64-hex manifest with no filename is not a dead end."""
        archive, digest = make_archive(self.root, legacy_name="original.txt")
        (archive / "cksum").write_text(digest, encoding="utf-8")  # bare, no newline
        self.assertIsNone(parse_cksum(archive / "cksum"))         # untrustworthy as-is

        planned = self.cruncher.migrate_cksum(archive.name, dry_run=True)
        self.assertEqual(planned["status"], "planned", planned)
        self.assertEqual(planned["to"], "original.txt")

        result = self.cruncher.migrate_cksum(archive.name)
        self.assertEqual(result["status"], "ok", result)
        self.assertEqual(parse_cksum(archive / "cksum"), (digest, "original.txt"))
        self.assertEqual((archive / "cksum").read_text(), f"{digest}  original.txt\n")

    def test_bare_digest_that_contradicts_the_original_is_an_error(self):
        archive, _ = make_archive(self.root)
        (archive / "cksum").write_text("a" * 64, encoding="utf-8")
        result = self.cruncher.migrate_cksum(archive.name)
        self.assertEqual(result["status"], "error")
        self.assertEqual((archive / "cksum").read_text(), "a" * 64)

    def test_invalid_manifest_is_reported_not_silently_rewritten(self):
        archive, _ = make_archive(self.root)
        (archive / "cksum").write_bytes(b"\x00\x01")
        result = self.cruncher.migrate_cksum(archive.name)
        self.assertEqual(result["status"], "error")
        self.assertEqual((archive / "cksum").read_bytes(), b"\x00\x01")

    def test_compressed_archive_migration_uses_payload_original(self):
        source = self.root / "book.txt"
        source.write_text("Chapter One\nAlpha beta.\n", encoding="utf-8")
        digest = self.cruncher.compute_checksum(source)
        self.cruncher.process_document(source, summarize=False, compress=True)
        entries = [p for p in self.cruncher.archive_dir.iterdir() if p.is_dir() and p.name != "_templates"]
        self.assertEqual(len(entries), 1)
        archive = entries[0]
        (archive / "cksum").write_text(f"{digest}  book.txt\n", encoding="utf-8")
        result = self.cruncher.migrate_cksum(archive.name)
        self.assertEqual(result["status"], "ok", result)
        self.assertEqual(parse_cksum(archive / "cksum"), (digest, "original.txt"))
        self.assertTrue((resolve_archive(archive) / "original.txt").is_file())


if __name__ == "__main__":
    unittest.main()
