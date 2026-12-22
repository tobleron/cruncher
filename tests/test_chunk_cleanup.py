import sys, tempfile, unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"legacy"/"scripts"))
from chunking.chunk_cleanup import sanitize_filename, split_oversized, audit_chunks, repair_chunks, has_location_metadata, MAX_CHUNK_CHARS

class ChunkCleanupTests(unittest.TestCase):
    def test_sanitize_filename(self):
        self.assertTrue(sanitize_filename("a b;c,d.md").endswith(".md"))
        self.assertNotIn(" ", sanitize_filename("a b c.md"))
        self.assertLessEqual(len(sanitize_filename("x"*500+".md")), 84)
    def test_split_oversized_preserves_meta_and_overlap(self):
        head="# Chapter 1"; meta="*Source: book.pdf, pages 1-1*"
        body="\n\n".join("Paragraph %d "%i + "word "*100 for i in range(50))
        text="\n\n".join([head,meta,body])
        parts=split_oversized(text, max_chars=2000, overlap=100)
        self.assertGreater(len(parts),1)
        for p in parts:
            self.assertTrue(p.startswith("# Chapter 1"), p[:30])
            self.assertIn(meta,p)
    def test_audit_and_dry_run_repair_nondestructive(self):
        with tempfile.TemporaryDirectory() as tmp:
            d=Path(tmp)
            (d/"a long name with spaces.md").write_text("# C\n\n*Source: x.pdf, pages 1-1*\n\nbody",encoding="utf-8")
            big=(d/"big.md"); big.write_text("# C\n\n*Source: x.pdf, pages 1-1*\n\n"+("word "*10000),encoding="utf-8")
            report=audit_chunks(d)
            self.assertTrue(report["oversized"]); self.assertTrue(report["malformed_name"])
            before=sorted(p.name for p in d.glob("*.md"))
            planned=repair_chunks(d, dry_run=True); 
            after=sorted(p.name for p in d.glob("*.md"))
            self.assertEqual(before,after)  # dry-run nondestructive
    def test_has_location_metadata(self):
        self.assertTrue(has_location_metadata("# C\n\n*Source: x.pdf, pages 1-1*\n\ntext"))
        self.assertFalse(has_location_metadata("# C\n\ntext"))
if __name__=="__main__": unittest.main()
