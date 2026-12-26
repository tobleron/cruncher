"""Batch ingest regressions for `--process-dir` (task 0100).

The parallel path used to hand a *local* function to `ProcessPoolExecutor`, so
every batch of two or more files failed with `PicklingError`. These tests keep
the worker module-level, keep per-file failures isolated, and pin the worker-count
precedence (`--jobs` > `DATA_CRUNCHER_JOBS` > cpu-derived default).
"""

import concurrent.futures
import os
import pickle
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts"))

from processing.crunch import _batch_document, _batch_job_count, _report_batch


class BatchWorkerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="data-cruncher-batch-")
        self.root = Path(self.temp.name)
        self.inbox = self.root / "data" / "input"
        # The inbox is no longer the project's own top-level folder, so the folder above
        # it does not exist in a fresh temporary project and has to be made with it.
        self.inbox.mkdir(parents=True)

    def tearDown(self):
        self.temp.cleanup()

    def _write(self, name, text):
        path = self.inbox / name
        path.write_text(text, encoding="utf-8")
        return path

    def _payload(self, path):
        return {
            "project_dir": str(self.root),
            "path": str(path),
            "summarize": False,
            "force": False,
            "ocr": None,
            "compress": False,
        }

    def test_worker_is_picklable(self):
        """A module-level callable survives the trip to a worker process."""
        self.assertIs(pickle.loads(pickle.dumps(_batch_document)), _batch_document)

    def test_parallel_batch_processes_every_file(self):
        alpha = self._write("alpha.txt", "Alpha body text for the batch test.\n")
        beta = self._write("beta.txt", "Beta body text for the batch test.\n")
        payloads = [self._payload(path) for path in (alpha, beta)]

        with concurrent.futures.ProcessPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(_batch_document, payloads))

        self.assertEqual([row["status"] for row in results], ["processed", "processed"])
        archive = self.root / "data" / "archive"
        self.assertEqual(len([p for p in archive.iterdir() if p.is_dir()]), 2)
        for payload in payloads:
            entry = archive / Path(payload["path"]).stem
            self.assertTrue(any(p.name.startswith(entry.name) for p in archive.iterdir()))

    def test_one_bad_file_does_not_kill_the_batch(self):
        good = self._write("good.txt", "Well-formed text document.\n")
        broken = self.inbox / "broken.pdf"
        broken.write_bytes(b"%PDF-1.4 not really a pdf")

        rows = [_batch_document(self._payload(good)), _batch_document(self._payload(broken))]

        self.assertEqual([row["status"] for row in rows], ["processed", "error"])
        self.assertIn("broken.pdf", rows[1]["message"])

        # The reporter counts failures and prints one line per file.
        self.assertEqual(_report_batch([good, broken], rows), 1)

    def test_fresh_state_per_call(self):
        """Two files in one process must not share per-document state."""
        first = self._write("first.txt", "First document.\n")
        second = self._write("second.txt", "Second document.\n")
        a = _batch_document(self._payload(first))
        b = _batch_document(self._payload(second))
        self.assertEqual(a["status"], "processed")
        self.assertEqual(b["status"], "processed")
        self.assertNotEqual(a.get("archive"), b.get("archive"))


class JobCountTests(unittest.TestCase):
    def setUp(self):
        self._saved = os.environ.get("DATA_CRUNCHER_JOBS")

    def tearDown(self):
        if self._saved is None:
            os.environ.pop("DATA_CRUNCHER_JOBS", None)
        else:
            os.environ["DATA_CRUNCHER_JOBS"] = self._saved

    def test_cli_flag_wins(self):
        os.environ["DATA_CRUNCHER_JOBS"] = "2"
        self.assertEqual(_batch_job_count(5), 5)

    def test_env_var_is_read_when_no_flag(self):
        os.environ["DATA_CRUNCHER_JOBS"] = "3"
        self.assertEqual(_batch_job_count(None), 3)

    def test_unparsable_env_falls_back_to_default(self):
        os.environ["DATA_CRUNCHER_JOBS"] = "many"
        default = _batch_job_count(None)
        self.assertGreaterEqual(default, 1)
        self.assertLessEqual(default, 4)

    def test_default_is_bounded(self):
        os.environ.pop("DATA_CRUNCHER_JOBS", None)
        default = _batch_job_count(None)
        self.assertEqual(default, min(4, os.cpu_count() or 1))

    def test_values_below_one_mean_sequential(self):
        self.assertEqual(_batch_job_count(1), 1)
        self.assertEqual(_batch_job_count(0), 1)
        self.assertEqual(_batch_job_count(-2), 1)


if __name__ == "__main__":
    unittest.main()