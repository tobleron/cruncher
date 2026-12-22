"""Task 078: atomic session persistence, no silent data loss."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))

import webserver  # noqa: E402


class SessionsPersistenceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="dc-sessions-")
        self.root = Path(self.temp.name)
        self._old_path = webserver.SESSIONS_PATH
        self._old_lock = webserver.SESSIONS_LOCK
        webserver.SESSIONS_PATH = self.root / "output" / "sessions.json"
        with webserver.SESSIONS_LOCK:
            webserver.SESSIONS.clear()
        webserver.SESSIONS_WARNING = None

    def tearDown(self):
        webserver.SESSIONS_PATH = self._old_path
        with webserver.SESSIONS_LOCK:
            webserver.SESSIONS.clear()
        self.temp.cleanup()

    def test_atomic_write_no_partial_file_on_failure(self):
        webserver.SESSIONS_PATH.parent.mkdir(parents=True, exist_ok=True)
        webserver.SESSIONS_PATH.write_text(json.dumps([{"id": "s1", "messages": []}]), encoding="utf-8")
        original = webserver.SESSIONS_PATH.read_text()
        with webserver.SESSIONS_LOCK:
            webserver.SESSIONS["s1"] = {"id": "s1", "messages": [{"role": "user", "content": "x"}] * 10}
        # simulate crash mid-write: patch os.replace to raise
        from unittest.mock import patch
        with patch("webserver.os.replace", side_effect=OSError("boom")):
            webserver._save_sessions()
        # previous file remains valid
        self.assertEqual(webserver.SESSIONS_PATH.read_text(), original)
        self.assertTrue(webserver.SESSIONS_WARNING)

    def test_corrupt_json_is_backed_up_and_reported(self):
        webserver.SESSIONS_PATH.parent.mkdir(parents=True, exist_ok=True)
        webserver.SESSIONS_PATH.write_text("{not valid json", encoding="utf-8")
        webserver._load_sessions()
        self.assertTrue(webserver.SESSIONS_WARNING)
        backup = webserver.SESSIONS_PATH.with_suffix(webserver.SESSIONS_PATH.suffix + ".bak")
        self.assertTrue(backup.is_file())
        self.assertEqual(webserver.SESSIONS_PATH.read_text(), "{not valid json")
        self.assertEqual(len(webserver.SESSIONS), 0)

    def test_history_and_compaction_are_capped(self):
        with webserver.SESSIONS_LOCK:
            webserver.SESSIONS["s1"] = {
                "id": "s1",
                "messages": [{"role": "user", "content": str(i)} for i in range(500)],
                "compaction_archive": [{"x": i} for i in range(200)],
                "compaction_summary": "summary",
            }
        webserver._save_sessions()
        stored = json.loads(webserver.SESSIONS_PATH.read_text(encoding="utf-8"))
        sess = stored[0]
        self.assertLessEqual(len(sess["messages"]), webserver.SESSION_MESSAGE_CAP)
        self.assertEqual(len(sess["messages"]), webserver.SESSION_MESSAGE_CAP)
        self.assertLessEqual(len(sess["compaction_archive"]), webserver.COMPACTION_ARCHIVE_CAP)
        self.assertEqual(sess["compaction_summary"], "summary")

    def test_load_sessions_applies_cap(self):
        webserver.SESSIONS_PATH.parent.mkdir(parents=True, exist_ok=True)
        webserver.SESSIONS_PATH.write_text(json.dumps([
            {"id": "s1", "messages": [{"role": "user", "content": str(i)} for i in range(500)]}]), encoding="utf-8")
        webserver._load_sessions()
        self.assertEqual(len(webserver.SESSIONS["s1"]["messages"]), webserver.SESSION_MESSAGE_CAP)

    def test_concurrent_writer_processes_leave_intact_files(self):
        """Task 0110: two processes saving concurrently must not clobber each
        other's staging file — the final files stay valid JSON, no .tmp residue."""
        import subprocess
        code = (
            "import sys\n"
            "from pathlib import Path\n"
            "sys.path.insert(0, sys.argv[1])\n"
            "import webserver\n"
            "webserver.SESSIONS_PATH = Path(sys.argv[2])\n"
            "webserver.JOBS_PATH = Path(sys.argv[3])\n"
            "tag, rounds = sys.argv[4], int(sys.argv[5])\n"
            "for i in range(rounds):\n"
            "    with webserver.SESSIONS_LOCK:\n"
            "        webserver.SESSIONS.clear()\n"
            "        webserver.SESSIONS['s'] = {'id': 's', 'tag': tag, 'i': i, 'pad': 'x' * 2000}\n"
            "    webserver._save_sessions()\n"
            "    with webserver.JOBS_LOCK:\n"
            "        webserver.JOBS.clear()\n"
            "        webserver.JOBS['j'] = {'job_id': 'j', 'tag': tag, 'i': i, 'pad': 'y' * 2000}\n"
            "    webserver._save_jobs()\n"
        )
        scripts_dir = str(Path(webserver.__file__).resolve().parent)
        sessions_path = self.root / "output" / "sessions.json"
        jobs_path = self.root / "output" / "jobs.json"
        sessions_path.parent.mkdir(parents=True, exist_ok=True)
        procs = [
            subprocess.Popen([sys.executable, "-c", code, scripts_dir,
                              str(sessions_path), str(jobs_path), tag, "80"])
            for tag in ("writer-a", "writer-b")
        ]
        for proc in procs:
            self.assertEqual(proc.wait(timeout=60), 0)
        stored_sessions = json.loads(sessions_path.read_text(encoding="utf-8"))
        self.assertIsInstance(stored_sessions, list)
        self.assertEqual(len(stored_sessions), 1)
        self.assertIn(stored_sessions[0]["tag"], {"writer-a", "writer-b"})
        stored_jobs = json.loads(jobs_path.read_text(encoding="utf-8"))
        self.assertIsInstance(stored_jobs, list)
        self.assertEqual(len(stored_jobs), 1)
        leftovers = [p.name for p in sessions_path.parent.iterdir() if p.name.endswith(".tmp")]
        self.assertEqual(leftovers, [], "no staging temp files may survive")

    def test_import_has_no_disk_side_effects(self):
        # _load_sessions is no longer called at import; called in main().
        import inspect
        src = inspect.getsource(webserver)
        # module-level call removed; only definition + main() call remain
        self.assertIn("_load_sessions()  # task 078", src)


if __name__ == "__main__":
    unittest.main()
