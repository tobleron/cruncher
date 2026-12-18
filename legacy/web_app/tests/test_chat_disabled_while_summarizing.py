import json
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "legacy" / "web_app"))
import webserver


class ChatDisabledWhileSummarizingTests(unittest.TestCase):
    def setUp(self):
        self.old_jobs = dict(webserver.JOBS)
        webserver.JOBS.clear()

    def tearDown(self):
        webserver.JOBS.clear()
        webserver.JOBS.update(self.old_jobs)

    def test_active_upload_or_summary_blocks_chat(self):
        for kind in ("upload", "summarize"):
            webserver.JOBS.clear()
            webserver.JOBS["job"] = {"status": "processing", "kind": kind, "stage": "Generating LLM summaries"}
            self.assertTrue(webserver.summarization_active(), kind)
            handler = type("Handler", (), {"read_json": lambda self: {"doc_names": ["book"], "question": "hello"}})()
            with self.assertRaisesRegex(ValueError, "Chat is disabled while a PDF is still being summarized or processed"):
                webserver.Handler._validated_chat_request(handler)

    def test_summary_stage_blocks_even_without_kind(self):
        webserver.JOBS["job"] = {"status": "processing", "stage": "Generating LLM summaries"}
        self.assertTrue(webserver.summarization_active())

    def test_terminal_jobs_do_not_block_chat(self):
        for status in ("completed", "completed_with_warnings", "failed"):
            webserver.JOBS.clear()
            webserver.JOBS["job"] = {"status": status, "kind": "summarize", "stage": "Summary ready"}
            self.assertFalse(webserver.summarization_active(), status)

    def test_ui_disables_chat_and_informs_user(self):
        page = webserver.PAGE
        self.assertIn("activeSummarizationJobs", page)
        self.assertIn("CHAT_DISABLED_WHILE_WORKING", page)
        self.assertIn("question.disabled=blocked", page)
        self.assertIn("send.disabled=blocked||chatStreaming", page)
        self.assertIn("PDF is still being summarized or processed", page)


class DurableJobTests(unittest.TestCase):
    def test_jobs_are_atomically_persisted_and_interrupted_summary_job_is_requeued(self):
        with tempfile.TemporaryDirectory(prefix="durable-jobs-") as tmp:
            old_path = webserver.JOBS_PATH
            old_jobs = dict(webserver.JOBS)
            webserver.JOBS_PATH = Path(tmp) / "output" / "jobs.json"
            webserver.JOBS.clear()
            webserver.JOBS["job"] = {
                "job_id": "job", "status": "processing", "kind": "summarize",
                "names": ["book"], "files": ["book"], "stage": "Generating LLM summaries",
            }
            try:
                webserver._save_jobs()
                persisted = json.loads(webserver.JOBS_PATH.read_text(encoding="utf-8"))
                self.assertEqual(persisted[0]["names"], ["book"])
                self.assertEqual(persisted[0]["status"], "processing")

                # Task 036: summarize jobs are NOT auto-retried by default.
                with patch.object(webserver.PROCESS_POOL, "submit") as submit, patch.object(webserver, "_save_jobs"):
                    webserver._recover_jobs()
                self.assertFalse(submit.called, "summarize job should not auto-resume by default")
                self.assertEqual(webserver.JOBS["job"]["status"], "interrupted")
                self.assertFalse(webserver.JOBS["job"].get("recovered"))

                # Opt-in: resume_on_restart=True requeues the job after restart.
                webserver.JOBS["job"] = {
                    "job_id": "job", "status": "processing", "kind": "summarize",
                    "names": ["book"], "files": ["book"], "stage": "Generating LLM summaries",
                    "resume_on_restart": True,
                }
                with patch.object(webserver.PROCESS_POOL, "submit") as submit, patch.object(webserver, "_save_jobs"):
                    webserver._recover_jobs()
                submit.assert_called_once()
                self.assertEqual(webserver.JOBS["job"]["status"], "queued")
                self.assertEqual(webserver.JOBS["job"]["stage"], "Recovered after restart")
                self.assertTrue(webserver.JOBS["job"]["recovered"])
                args = submit.call_args.args
                self.assertEqual(args[0], webserver.run_summary_job)
                # Task 037: recovery passes the job's stored time budget (None here,
                # since the test job does not set one) as the third argument.
                self.assertEqual(args[1:], ("job", ["book"], None))
            finally:
                webserver.JOBS_PATH = old_path
                webserver.JOBS.clear();webserver.JOBS.update(old_jobs)

    def test_run_summary_job_marks_partial_summaries_as_warnings(self):
        with tempfile.TemporaryDirectory(prefix="partial-summary-") as tmp:
            old_root = webserver.ROOT
            webserver.ROOT = Path(tmp)
            old_jobs = dict(webserver.JOBS)
            webserver.JOBS.clear()
            try:
                job_id = "job"
                webserver.JOBS[job_id] = {
                    "job_id": job_id, "status": "queued", "progress": 0,
                    "stage": "Queued", "detail": "Summaries", "files": ["book"],
                    "names": ["book"], "errors": [], "kind": "summarize",
                }

                def fake_summarize(archive_path, settings, progress_callback=None,
                                   time_budget_seconds=None):
                    return {"partial": True, "failed_sections": [],
                            "completed_sections": 2, "total_sections": 5,
                            "stopped_reason": "time budget of 30s exceeded at section 3 of 5"}

                with patch.object(webserver, "summarize_archive", side_effect=fake_summarize), \
                     patch.object(webserver.DataCruncher, "_archive_entry_valid", return_value=True), \
                     patch.object(webserver, "_save_jobs"):
                    webserver.run_summary_job(job_id, ["book"], time_budget_seconds=30)
                job = webserver.JOBS[job_id]
                self.assertEqual(job["status"], "completed_with_warnings")
                self.assertEqual(job.get("partial_summaries"), [
                    {"file": "book", "completed_sections": 2, "total_sections": 5,
                     "failed_sections": 0,
                     "stopped_reason": "time budget of 30s exceeded at section 3 of 5"}
                ])
            finally:
                webserver.ROOT = old_root
                webserver.JOBS.clear(); webserver.JOBS.update(old_jobs)


if __name__ == "__main__":
    unittest.main()


class ScopedGatingTests(unittest.TestCase):
    def setUp(self):
        import webserver
        with webserver.JOBS_LOCK:
            webserver.JOBS.clear()
    def tearDown(self):
        import webserver
        with webserver.JOBS_LOCK:
            webserver.JOBS.clear()

    def test_job_on_unselected_document_does_not_block_chat(self):
        import webserver
        with webserver.JOBS_LOCK:
            webserver.JOBS["j1"] = {"job_id": "j1", "kind": "summarize", "status": "processing", "names": ["other_book"]}
        self.assertTrue(webserver.summarization_active(["other_book"]))
        self.assertFalse(webserver.summarization_active(["selected_book"]))
        self.assertTrue(webserver.summarization_active())  # unscoped still true

    def test_cancelled_job_does_not_block(self):
        import webserver
        with webserver.JOBS_LOCK:
            webserver.JOBS["j1"] = {"job_id": "j1", "kind": "summarize", "status": "processing", "names": ["book"]}
        webserver.CANCELLED_JOBS.add("j1")
        try:
            self.assertFalse(webserver.summarization_active(["book"]))
        finally:
            webserver.CANCELLED_JOBS.discard("j1")
