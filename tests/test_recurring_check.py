"""The recurring check — `python3 -I _python_scripts/maintenance/recurring_check.py`.

The check is what tells a session what the recurring folder owes, so a wrong figure here is worse than no check:
it would report a round that is not owed, or gate out a pass that is. These run against the real tree where the
figure can be read from it, and against constructed data where the arithmetic is the thing under test.
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "_python_scripts" / "maintenance"))

from recurring_check import (  # noqa: E402
    LOOSE_DONE_CAP,
    loose_done,
    ROUND_STEP_COMMITS,
    RUN_ORDER,
    SIZE_BOUNDS,
    Recurring,
    Tree,
    graph_age_days,
    measure,
    oversized_files,
    report,
    rounds_owed,
    touches,
    verdict,
)


def tree(**overrides) -> Tree:
    """A `Tree` with every figure given, so a test states the one it is about."""
    defaults = {
        "round_tag": "round-2",
        "round_date": "2026-12-13",
        "commits_since_round": 243,
        "tag_on_line": True,
        "touched": frozenset({"crates/chunk/src/chunk.rs"}),
        "loose_done": 125,
        "oversized": ((2742, "crates/chunk/src/chunk.rs"),),
        "graph_age_days": 2,
    }
    defaults.update(overrides)
    return Tree(**defaults)


def row(**overrides) -> Recurring:
    defaults = {"number": "00001", "name": "architecture audit", "kind": "review",
                "when": "each round", "gate": "paths", "paths": ("crates/",), "why": ""}
    defaults.update(overrides)
    return Recurring(**defaults)


class TheRunOrder(unittest.TestCase):
    """The order is a dependency claim, so it is asserted rather than trusted."""

    def test_the_graph_is_rebuilt_before_the_passes_that_read_it(self):
        # `00001`, `00002` and `00006` read `graphify-out/`, so a graph rebuilt after them is last
        # round's picture read by this round's findings.
        order = [item.number for item in RUN_ORDER]
        self.assertLess(order.index("00010"), order.index("00001"))
        self.assertLess(order.index("00010"), order.index("00002"))
        self.assertLess(order.index("00010"), order.index("00006"))

    def test_the_architecture_pass_precedes_the_seam_pass(self):
        # `00002` audits the seams `00001` proposes, so the reverse order reviews interfaces that
        # have not been split yet.
        order = [item.number for item in RUN_ORDER]
        self.assertLess(order.index("00001"), order.index("00002"))

    def test_the_synthesis_pass_runs_after_the_passes_it_would_re_derive(self):
        order = [item.number for item in RUN_ORDER]
        for predecessor in ("00001", "00002", "00008", "00007", "00003"):
            self.assertLess(order.index(predecessor), order.index("00006"))

    def test_the_repack_precedes_the_publish(self):
        # `00009` builds its snapshot from committed HEAD and `00005` changes the tree, so publishing
        # first would ship a folder the repack is about to move.
        order = [item.number for item in RUN_ORDER]
        self.assertLess(order.index("00005"), order.index("00009"))

    def test_every_file_in_the_folder_is_in_the_order(self):
        # A row missing from the table is a row a session never sees, which is the failure this whole
        # check exists to remove.
        on_disk = sorted(
            path.name.split("_", 1)[0]
            for path in (ROOT / "tasks" / "04_Recurring").glob("[0-9]*.md")
        )
        self.assertEqual(on_disk, sorted(item.number for item in RUN_ORDER))

    def test_the_order_carries_no_duplicate(self):
        numbers = [item.number for item in RUN_ORDER]
        self.assertEqual(len(numbers), len(set(numbers)))


class TheRoundIsACount(unittest.TestCase):
    """The trigger the reader set: every 20 commits, and not an empty queue."""

    def test_the_step_is_the_reader_s_own_figure(self):
        self.assertEqual(ROUND_STEP_COMMITS, 20)

    def test_rounds_owed_is_the_count_over_the_step(self):
        self.assertEqual(rounds_owed(tree(commits_since_round=243)), 12)
        self.assertEqual(rounds_owed(tree(commits_since_round=20)), 1)
        self.assertEqual(rounds_owed(tree(commits_since_round=19)), 0)
        self.assertEqual(rounds_owed(tree(commits_since_round=0)), 0)

    def test_the_report_states_the_step_and_the_owed_count(self):
        printed = report(tree(commits_since_round=243))
        self.assertIn("one round every 20 commits", printed)
        self.assertIn("12 rounds are owed", printed)

    def test_a_single_round_is_not_pluralised(self):
        self.assertIn("1 round is owed", report(tree(commits_since_round=20)))

    def test_an_unrelated_tag_says_the_count_is_not_a_window(self):
        # Measured 2026-12-27: `round-2` sits on `pre-recut-history` with no merge base against `main`,
        # because the re-cut gave the line a fresh root, so `round-2..HEAD` answered 253 — the whole branch.
        printed = report(tree(commits_since_round=253, tag_on_line=False))
        self.assertIn("NOT on this line", printed)
        self.assertIn("not a window", printed)

    def test_a_tag_on_the_line_reads_quietly(self):
        self.assertNotIn("NOT on this line", report(tree(commits_since_round=20)))


class TheGates(unittest.TestCase):
    """A gate decides whether a pass runs, so both outcomes are checked."""

    def test_a_path_gate_opens_on_a_touched_prefix(self):
        self.assertTrue(touches(frozenset({"crates/chunk/src/chunk.rs"}), ("crates/",)))
        self.assertFalse(touches(frozenset({"README.md"}), ("crates/",)))

    def test_a_prefix_is_not_a_substring(self):
        # `ui/src/` must not be opened by a path under `ui/frontend/src/`, and the two are read by
        # different rows.
        self.assertFalse(touches(frozenset({"ui/frontend/src/lib/originals.js"}), ("ui/src/",)))

    def test_crates_is_inside_the_architecture_gate(self):
        # The measured gap: 37 of the 45 files over 600 lines are in `crates/`, and before this the
        # gate named `_python_scripts/`, `ui/src/` and `ui/frontend/src/` only.
        architecture = next(item for item in RUN_ORDER if item.number == "00001")
        self.assertIn("crates/", architecture.paths)

    def test_an_always_row_runs_on_an_untouched_tree(self):
        result = verdict(row(gate="always", paths=()), tree(touched=frozenset({"README.md"})))
        self.assertEqual(result.state, "run")

    def test_a_path_gate_closes_on_an_untouched_tree(self):
        result = verdict(row(gate="paths", paths=("ui/frontend/",)), tree(touched=frozenset({"crates/"})))
        self.assertEqual(result.state, "gated out")

    def test_the_repack_gate_is_its_own_precondition_and_not_the_diff(self):
        repack = next(item for item in RUN_ORDER if item.number == "00005")
        self.assertEqual(repack.gate, "loose_done")
        self.assertEqual(verdict(repack, tree(loose_done=125)).state, "run")
        self.assertEqual(verdict(repack, tree(loose_done=LOOSE_DONE_CAP)).state, "verify-only")

    def test_the_cap_is_the_figure_the_file_states(self):
        self.assertEqual(LOOSE_DONE_CAP, 20)


class TheReport(unittest.TestCase):
    """What a session reads, so the shape of it is asserted and not eyeballed."""

    def test_every_row_appears_with_its_state_and_its_reason(self):
        printed = report(tree())
        for item in RUN_ORDER:
            self.assertIn(item.number, printed)
            self.assertIn(item.name, printed)

    def test_the_size_census_is_counted_by_area(self):
        printed = report(tree(oversized=(
            (2742, "crates/chunk/src/chunk.rs"),
            (900, "ui/frontend/src/components/MenuBar.svelte"),
            (700, "_python_scripts/processing/crunch.py"),
        )))
        self.assertIn("3 source files over 600 lines", printed)
        self.assertIn("  1  crates/", printed)
        self.assertIn("  1  ui/", printed)
        self.assertIn("  1  _python_scripts/", printed)

    def test_an_absent_graph_is_named_as_absent_and_not_as_fresh(self):
        self.assertIn("absent, so a clone has none", report(tree(graph_age_days=None)))
        self.assertIn("2 day(s) behind", report(tree(graph_age_days=2)))

    def test_the_market_search_cadence_is_stated(self):
        self.assertIn("every fourth round", report(tree()))


class TheMeasurementsRunAgainstTheRealTree(unittest.TestCase):
    """The four functions that read the tree, run once each against it."""

    def test_the_census_finds_the_largest_file_in_the_tree(self):
        # Measured 2026-12-27: `crates/chunk/src/chunk.rs` is the largest source file at 2 742 lines.
        largest = oversized_files(ROOT, SIZE_BOUNDS[0])
        self.assertTrue(largest)
        self.assertGreater(largest[0][0], 2000)
        self.assertEqual(largest[0][1], "crates/chunk/src/chunk.rs")

    def test_the_census_is_sorted_largest_first(self):
        rows = oversized_files(ROOT, SIZE_BOUNDS[0])
        self.assertEqual([lines for lines, _ in rows], sorted((lines for lines, _ in rows), reverse=True))

    def test_generated_output_is_not_counted(self):
        # `ui/frontend/node_modules/` is installed dependency and `ui/static/` is the shipped build.
        paths = [path for _, path in oversized_files(ROOT, 1)]
        self.assertFalse([path for path in paths if path.startswith("ui/static/")])
        self.assertFalse([path for path in paths if "node_modules" in path])

    def test_the_tree_measures_without_raising(self):
        measured = measure(ROOT)
        self.assertGreater(measured.commits_since_round, 0)
        self.assertGreater(measured.loose_done, 0)
        self.assertTrue(measured.oversized)

    def test_the_index_is_not_counted_as_a_task_file(self):
        # `00005`: *"`_index.md` is not a task file and is never counted or archived."* A glob that includes it
        # overcounts by one, and the count decides whether a repack is owed at all.
        on_disk = [path.name for path in (ROOT / "tasks" / "02_Done").glob("*.md")]
        self.assertIn("_index.md", on_disk)
        self.assertEqual(loose_done(ROOT), len(on_disk) - 1)
        self.assertNotIn("_index.md", [path.name for path in (ROOT / "tasks" / "02_Done").glob("*.md")
                                      if path.name != "_index.md"])


if __name__ == "__main__":
    unittest.main()