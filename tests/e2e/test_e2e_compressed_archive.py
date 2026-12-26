"""Task 032: E2E verify compressed archive lifecycle.

Process once live, compress, match checksum, reuse with no LLM calls, chat from
decompressed-on-demand payload, corrupt .lzma -> explicit failure, verify the
original cksum is intact.

The LLM-independent lifecycle is always exercised; the LLM-dependent chat modes
are skipped when the local LLM is unreachable.
"""

import re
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
    llm_reachable,
)
from archive.compressed_store import is_compressed, resolve_archive  # noqa: E402
from chat.chat import DocumentChat  # noqa: E402
from processing.crunch import DataCruncher  # noqa: E402


class E2ECompressedArchiveLifecycleTests(unittest.TestCase):
    def setUp(self):
        self.project = TempProject()
        self.pdf = make_medium_pdf(self.project.dir / "data" / "input" / "medium_sample.pdf")

    def tearDown(self):
        self.project.cleanup()

    def process(self, *extra_flags):
        return run_crunch(self.project, self.pdf, "--no-summarize", "--compress", *extra_flags)

    def _valid(self, archive: Path) -> bool:
        dc = DataCruncher(str(self.project.dir))
        return dc._archive_entry_valid(archive)

    def test_process_compresses_archive(self):
        result = self.process()
        self.assertIn("processed", result.stdout, result.stdout)
        archive = single_archive(self.project)
        self.assertTrue(is_compressed(archive), "archive should be compressed")
        self.assertTrue((archive / "manifest.json").is_file())
        self.assertTrue((archive / "payload.lzma").is_file())
        self.assertTrue((archive / "cksum").is_file())
        # Loose artifacts are packed away.
        self.assertFalse((archive / "map.yaml").is_file())
        self.assertFalse((archive / "chunks_adoc").is_dir())
        self.assertFalse(list(archive.glob("original.*")))

    def test_second_identical_run_is_cached_no_rework(self):
        self.process()
        result = self.process()
        self.assertIn("cached", result.stdout, result.stdout)
        self.assertIn("Skipping processing", result.stdout, result.stdout)
        self.assertNotIn("Processing complete!", result.stdout, result.stdout)

    def test_corrupt_lzma_is_explicit_failure_no_silent_fallback(self):
        self.process()
        archive = single_archive(self.project)
        payload = archive / "payload.lzma"
        data = payload.read_bytes()
        mid = len(data) // 2
        # Flip 16 bytes in the middle of the LZMA stream.
        payload.write_bytes(data[:mid] + bytes([data[mid] ^ 0xFF]) * 16 + data[mid + 16:])
        # Re-run: the corrupt payload must be detected invalid, so the document is
        # re-processed (a distinct repair archive) rather than silently reused.
        result = self.process()
        self.assertIn("processed", result.stdout, result.stdout)
        # Task 066: the corrupt original is superseded out of the live library
        # and a fresh verified replacement is published; nothing silently reuses it.
        superseded = list((archive.parent / "_superseded").rglob("payload.lzma"))
        self.assertTrue(superseded or self._valid(archive),
                        "corrupt payload must not silently fall back")

    def test_original_cksum_intact(self):
        self.process()
        archive = single_archive(self.project)
        cksum = (archive / "cksum").read_text().strip().split()
        self.assertEqual(len(cksum), 2, f"cksum format unexpected: {cksum}")
        stored_hash, stored_name = cksum
        self.assertTrue(is_compressed(archive))
        contents = resolve_archive(archive)
        originals = list(contents.glob("original.*"))
        self.assertTrue(originals, "original should be extractable from payload")
        import hashlib
        digest = hashlib.sha256(originals[0].read_bytes()).hexdigest()
        self.assertEqual(digest, stored_hash, "original checksum must be intact in compressed archive")

    def test_chat_reads_from_compressed_payload(self):
        self.process()
        archive = single_archive(self.project)
        doc_name = archive.name
        chat = DocumentChat(self.project.dir / "data" / "archive")
        resolved = resolve_archive(archive)
        # **The derived copy, and not the canonical one** (task 00336). The canonical edition is AsciiDoc, so a
        # glob for `*.md` inside `chunks_adoc/` finds nothing and this read `[] is not true` — measured 2026-12-18.
        # `archive::chunk_dir` is the same rule in Rust: prefer `chunks_md/`, fall back to `chunks_adoc/` on an entry carried
        # before the migration.
        chunks_dir = resolved / "chunks_md"
        if not chunks_dir.is_dir():
            chunks_dir = resolved / "chunks_adoc"
        self.assertTrue(chunks_dir.exists() and list(chunks_dir.glob("*.md")),
                        f"markdown chunks should be present in resolved (compressed) archive: {chunks_dir}")
        # Pick a content word from a real chunk so the query is guaranteed to match.
        query_word = None
        for cf in sorted(chunks_dir.glob("*.md")):
            words = [w for w in re.findall(r"[\w']+", cf.read_text(encoding="utf-8").lower())
                     if len(w) > 3]
            if words:
                query_word = words[0]
                break
        self.assertTrue(query_word, "expected queryable chunk content")
        chunks = chat.find_relevant_chunks(doc_name, query_word)
        self.assertTrue(chunks, "expected relevant chunks from compressed payload")
        self.assertTrue(any(c.get("content") for c in chunks), "chunks should carry content")

    @unittest.skipIf(not llm_reachable(), "local LLM unreachable")
    def test_llm_chat_modes_against_compressed_archive(self):
        # Process WITH summaries (needs the LLM) so chat modes have material.
        project = TempProject()
        pdf = make_medium_pdf(project.dir / "data" / "input" / "medium_sample.pdf")
        # Measured 2026-12-14: the medium fixture is 24 pages → **24 chunks**, and the
        # summariser makes one request per chapter at 67–77 s each (task `00215`), so the
        # ingest alone is ~28 min. The default 1200 s budget is shorter than that, and the
        # run timed out rather than failing — a budget, not a defect, so it is raised here
        # rather than across every e2e call.
        result = run_crunch(project, pdf, "--summarize", "--compress", timeout=3600)
        self.assertIn("processed", result.stdout, result.stdout)
        archive = single_archive(project)
        doc_name = archive.name
        chat = DocumentChat(project.dir / "data" / "archive")
        # Concise summary is an LLM call against the compressed archive.
        concise = chat.concise_summary([doc_name])
        self.assertIsNotNone(concise, "concise_summary should produce output")
        self.assertTrue(isinstance(concise, str) and concise.strip(), "concise summary should be non-empty")
        project.cleanup()


if __name__ == "__main__":
    unittest.main()
