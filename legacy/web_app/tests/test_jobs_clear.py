"""Task 036: clear stale summarize jobs + resume_on_restart flag."""

import json
import sys
import tempfile
import threading
import unittest
import urllib.error
import urllib.request
from http.server import ThreadingHTTPServer
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))
sys.path.insert(0, str(ROOT / "tests" / "e2e"))

import webserver  # noqa: E402
from e2e_helpers import TempProject  # noqa: E402


class RecoverJobsTests(unittest.TestCase):
    def setUp(self):
        with webserver.JOBS_LOCK:
            webserver.JOBS.clear()
        self._tmpdir = tempfile.TemporaryDirectory()
        self._patch_path = mock.patch.object(
            webserver, "JOBS_PATH", Path(self._tmpdir.name) / "jobs.json")
        self._patch_path.start()
        self._patch_submit = mock.patch.object(webserver.PROCESS_POOL, "submit")
        self._patch_submit.start()

    def tearDown(self):
        self._patch_submit.stop()
        self._patch_path.stop()
        self._tmpdir.cleanup()
        with webserver.JOBS_LOCK:
            webserver.JOBS.clear()

    def _add_job(self, job_id, kind, status, **extra):
        job = {"job_id": job_id, "status": status, "kind": kind}
        job.update(extra)
        with webserver.JOBS_LOCK:
            webserver.JOBS[job_id] = job

    def test_summarize_job_not_resumed_by_default(self):
        self._add_job("s1", "summarize", "processing", names=["book_abc"])
        webserver._recover_jobs()
        self.assertEqual(webserver.JOBS["s1"]["status"], "interrupted")
        self.assertFalse(webserver.JOBS["s1"].get("recovered"))

    def test_summarize_job_resumed_when_flag_set(self):
        self._add_job("s2", "summarize", "processing", names=["book_abc"],
                      resume_on_restart=True)
        webserver._recover_jobs()
        self.assertEqual(webserver.JOBS["s2"]["status"], "queued")
        self.assertTrue(webserver.JOBS["s2"].get("recovered"))
        self.assertTrue(webserver.PROCESS_POOL.submit.called)

    def test_summarize_job_without_names_interrupted(self):
        self._add_job("s3", "summarize", "processing")
        webserver._recover_jobs()
        self.assertEqual(webserver.JOBS["s3"]["status"], "interrupted")

    def test_upload_job_auto_requeued(self):
        with tempfile.TemporaryDirectory() as tmp:
            f = Path(tmp) / "book.pdf"
            f.write_bytes(b"pdf")
            self._add_job("u1", "upload", "processing", paths=[str(f)])
            webserver._recover_jobs()
            self.assertEqual(webserver.JOBS["u1"]["status"], "queued")
            self.assertTrue(webserver.JOBS["u1"].get("recovered"))

    def test_upload_job_interrupted_when_files_missing(self):
        self._add_job("u2", "upload", "processing", paths=["/no/such/file.pdf"])
        webserver._recover_jobs()
        self.assertEqual(webserver.JOBS["u2"]["status"], "interrupted")


class ClearJobsHTTPTests(unittest.TestCase):
    def setUp(self):
        self.project = TempProject()
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), webserver.Handler)
        self.port = self.server.server_address[1]
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.base = f"http://127.0.0.1:{self.port}"
        self._patches = [
            mock.patch.object(webserver, "ROOT", self.project.dir),
            mock.patch.object(webserver, "SETTINGS_PATH", self.project.dir / "output" / "web_settings.json"),
            mock.patch.object(webserver, "JOBS_PATH", self.project.dir / "output" / "jobs.json"),
        ]
        for p in self._patches:
            p.start()
        with webserver.JOBS_LOCK:
            webserver.JOBS.clear()
            webserver.JOBS["completed1"] = {"job_id": "completed1", "status": "completed", "kind": "summarize"}
            webserver.JOBS["failed1"] = {"job_id": "failed1", "status": "failed", "kind": "summarize"}
            webserver.JOBS["processing1"] = {"job_id": "processing1", "status": "processing", "kind": "summarize"}
            webserver.JOBS["queued1"] = {"job_id": "queued1", "status": "queued", "kind": "upload"}
        webserver._save_jobs()

    def tearDown(self):
        for p in self._patches:
            p.stop()
        self.server.shutdown()
        self.server.server_close()
        with webserver.JOBS_LOCK:
            webserver.JOBS.clear()
        self.project.cleanup()

    def _post(self, path):
        req = urllib.request.Request(f"{self.base}{path}", method="POST",
                                     headers={"X-DC-Token": webserver._CSRF_TOKEN})
        try:
            with urllib.request.urlopen(req, timeout=10) as resp:
                return resp.status, json.loads(resp.read().decode())
        except urllib.error.HTTPError as e:
            return e.code, json.loads(e.read().decode())

    def test_clear_finished_keeps_active(self):
        status, result = self._post("/api/jobs/clear?scope=finished")
        self.assertEqual(status, 200)
        self.assertEqual(result["cleared"], 2, "should clear completed + failed")
        with webserver.JOBS_LOCK:
            remaining = list(webserver.JOBS.keys())
        self.assertEqual(set(remaining), {"processing1", "queued1"}, "active jobs must remain")

    def test_clear_all(self):
        # Task 079: scope=all is refused (409) while active jobs remain...
        status, result = self._post("/api/jobs/clear?scope=all")
        self.assertEqual(status, 409)
        with webserver.JOBS_LOCK:
            self.assertEqual(len(webserver.JOBS), 4, "active jobs must remain intact")
        # ...and clears everything once no active jobs remain.
        with webserver.JOBS_LOCK:
            for job in webserver.JOBS.values():
                job["status"] = "completed"
        webserver._save_jobs()
        status, result = self._post("/api/jobs/clear?scope=all")
        self.assertEqual(status, 200)
        self.assertEqual(result["cleared"], 4, "should clear all four jobs")
        with webserver.JOBS_LOCK:
            remaining = list(webserver.JOBS.keys())
        self.assertEqual(remaining, [], "no jobs should remain")

    def test_clear_bad_scope(self):
        status, result = self._post("/api/jobs/clear?scope=bogus")
        self.assertEqual(status, 400)
        self.assertIn("error", result)


if __name__ == "__main__":
    unittest.main()
