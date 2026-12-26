"""The `02_Done/` repack writes rows the index already has a house style for (recurring 00005).

`_python_scripts/maintenance/repack_done.py` derives one row per newly archived task from the task file's own
`# <title>` line and its `**Status:**` value. The 198 rows already in `_index.md` read `Title (DONE)`
— no markdown asterisks, no date — and the first run of this script published `(** DONE (2026-12-13))`
into the table, so the normalisation is a rule with a test rather than a one-off cleanup.
"""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "_python_scripts"))

from maintenance.repack_done import status_label  # noqa: E402


class StatusLabel(unittest.TestCase):
    def test_the_date_parenthetical_is_stripped(self):
        self.assertEqual(status_label("**Status:** DONE (2026-12-13)"), "DONE")
        self.assertEqual(status_label("**Status:** CANCELLED (2026-12-13)"), "CANCELLED")

    def test_the_reason_after_an_em_dash_is_kept(self):
        # `CANCELLED — moot: the Python web app retired` — the reason is the finding.
        self.assertEqual(
            status_label("**Status:** CANCELLED (2026-12-13) — moot: the Python web app retired"),
            "CANCELLED — moot: the Python web app retired",
        )

    def test_a_status_without_a_date_is_left_alone(self):
        self.assertEqual(status_label("**Status:** DONE"), "DONE")
        self.assertEqual(status_label("**Status:** POSTPONED"), "POSTPONED")

    def test_no_status_line_reads_as_no_label(self):
        self.assertEqual(status_label("# A task\n\nNo status field.\n"), "")

    def test_an_unrelated_status_word_is_not_rewritten(self):
        self.assertEqual(status_label("**Status:** Blocked on the reader"), "Blocked on the reader")


if __name__ == "__main__":
    unittest.main()