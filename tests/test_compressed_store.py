"""Task 030: unit tests for the LZMA compressed-archive store helpers."""

import json
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from archive.compressed_store import (  # noqa: E402
    ArchiveError,
    is_compressed,
    open_archive,
    pack,
    unpack,
)


class CompressedStoreTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-store-")
        self.root = Path(self.temp.name)

    def tearDown(self):
        self.temp.cleanup()

    def make_members(self):
        return {
            "map.yaml": b"entries: []\n",
            "chunks_adoc/chunk_001.md": b"# Chapter 1\n\nBody text.\n",
            "summaries/summary.json": b'{"summary": "test"}\n',
        }

    def test_round_trip(self):
        members = self.make_members()
        original = ("original.pdf", b"%PDF-1.4 fake original bytes")
        pack(self.root, members, original=original)

        self.assertTrue(is_compressed(self.root))
        self.assertTrue((self.root / "payload.lzma").is_file())
        self.assertTrue((self.root / "manifest.json").is_file())

        with open_archive(self.root) as extracted:
            self.assertEqual((extracted / "map.yaml").read_bytes(), members["map.yaml"])
            self.assertEqual((extracted / "chunks_adoc/chunk_001.md").read_bytes(), members["chunks_adoc/chunk_001.md"])
            self.assertEqual((extracted / "summaries/summary.json").read_bytes(), members["summaries/summary.json"])
            self.assertEqual((extracted / "original.pdf").read_bytes(), original[1])
        # temp dir cleaned up
        self.assertFalse(extracted.exists())

    def test_manifest_lists_members_and_original(self):
        members = self.make_members()
        original = ("original.pdf", b"original-bytes")
        pack(self.root, members, original=original)

        manifest = json.loads((self.root / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["version"], 1)
        self.assertEqual(manifest["compression"]["format"], "lzma")
        self.assertEqual(manifest["original"]["name"], "original.pdf")
        self.assertEqual(manifest["original"]["size"], len(original[1]))
        member_paths = {m["path"] for m in manifest["members"]}
        self.assertIn("original.pdf", member_paths)
        self.assertIn("map.yaml", member_paths)
        self.assertIn("chunks_adoc/chunk_001.md", member_paths)
        # every member has sha256 + size
        for m in manifest["members"]:
            self.assertEqual(len(m["sha256"]), 64)
            self.assertGreaterEqual(m["size"], 0)

    def test_corruption_raises_no_silent_fallback(self):
        members = self.make_members()
        pack(self.root, members)
        # Corrupt the payload bytes.
        payload = self.root / "payload.lzma"
        data = payload.read_bytes()
        payload.write_bytes(data[:10] + b"\xff\xff\xff" + data[13:])

        with self.assertRaises(ArchiveError):
            unpack(self.root)

    def test_truncated_payload_raises(self):
        members = self.make_members()
        pack(self.root, members)
        payload = self.root / "payload.lzma"
        payload.write_bytes(payload.read_bytes()[:5])
        with self.assertRaises(ArchiveError):
            unpack(self.root)

    def test_missing_member_raises(self):
        members = self.make_members()
        pack(self.root, members)
        # Remove one member from the payload by re-packing a subset, then
        # assert the missing one raises.
        subset = {"map.yaml": members["map.yaml"]}
        # Rebuild payload with only subset but keep the full manifest.
        import lzma
        import io
        import tarfile
        buf = io.BytesIO()
        with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tar:
            for rel, data in subset.items():
                info = tarfile.TarInfo(rel)
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))
        (self.root / "payload.lzma").write_bytes(lzma.compress(buf.getvalue()))
        with self.assertRaises(ArchiveError):
            unpack(self.root)

    def test_member_checksum_mismatch_raises(self):
        members = self.make_members()
        pack(self.root, members)
        # Corrupt one member's bytes inside the payload by rewriting the payload
        # with a modified member.
        import lzma
        import io
        import tarfile
        buf = io.BytesIO()
        with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tar:
            for rel, data in members.items():
                if rel == "map.yaml":
                    data = b"CHANGED\n"
                info = tarfile.TarInfo(rel)
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))
        (self.root / "payload.lzma").write_bytes(lzma.compress(buf.getvalue()))
        with self.assertRaises(ArchiveError):
            unpack(self.root)

    def test_missing_manifest_raises(self):
        pack(self.root, self.make_members())
        (self.root / "manifest.json").unlink()
        with self.assertRaises(ArchiveError):
            unpack(self.root)

    def test_missing_payload_raises(self):
        pack(self.root, self.make_members())
        (self.root / "payload.lzma").unlink()
        with self.assertRaises(ArchiveError):
            unpack(self.root)

    def test_is_compressed_false_for_plain_archive(self):
        plain = self.root / "plain"
        plain.mkdir()
        (plain / "cksum").write_text("abc  x.pdf\n")
        self.assertFalse(is_compressed(plain))

    def test_open_archive_cleans_up(self):
        members = self.make_members()
        pack(self.root, members)
        with open_archive(self.root) as extracted:
            self.assertTrue(extracted.is_dir())
            self.assertTrue((extracted / "map.yaml").is_file())
        self.assertFalse(extracted.exists(), "temp dir should be removed after context exit")

    def test_pack_without_original(self):
        members = self.make_members()
        pack(self.root, members)
        manifest = json.loads((self.root / "manifest.json").read_text(encoding="utf-8"))
        self.assertIsNone(manifest["original"])
        with open_archive(self.root) as extracted:
            self.assertFalse((extracted / "original.pdf").exists())

    def test_pack_empty_members_with_original(self):
        original = ("original.pdf", b"only-original")
        pack(self.root, {}, original=original)
        with open_archive(self.root) as extracted:
            self.assertEqual((extracted / "original.pdf").read_bytes(), original[1])

    def test_pack_replaces_existing_payload_atomically(self):
        members = self.make_members()
        pack(self.root, members)
        first = (self.root / "payload.lzma").read_bytes()
        pack(self.root, {"map.yaml": b"changed\n"})
        second = (self.root / "payload.lzma").read_bytes()
        self.assertNotEqual(first, second)
        with open_archive(self.root) as extracted:
            self.assertEqual((extracted / "map.yaml").read_bytes(), b"changed\n")


if __name__ == "__main__":
    unittest.main()
