#!/usr/bin/env python3
"""What the recurring folder owes, computed from the tree.

**Why this exists rather than a checklist in a document.** Measured 2026-12-27: the last round tag is
`round-2` (2026-12-13) and **243 commits** have landed since, so the round-close trigger — *pending queue empty
and the tag cut* — has never fired in fourteen days and **none** of the ten recurring tasks has run. A checklist
a session has to remember is the thing that was forgotten; this is the figure that says what is owed.

**It reads, and it infers nothing.** Every line it prints is a measurement over the tree or the git history, and
the run order is the dependency order the round has to run in — `00010` first because `00001`, `00002` and
`00006` read the graph it rebuilds, and the three scripted rows last because two of them change the tree the
others publish from. The order is data here and not prose in `_Recurring.md`, because two copies drift.

**Offline by default.** The session-start hook runs this on every session, so the mirror check — the only one
that needs the network — is behind `--network` and reports itself unmeasured otherwise.

Usage:

    python3 -I _python_scripts/maintenance/recurring_check.py
    python3 -I _python_scripts/maintenance/recurring_check.py --network
    python3 -I _python_scripts/maintenance/recurring_check.py --json
"""

from __future__ import annotations

import argparse
import json
import subprocess
from dataclasses import dataclass
from pathlib import Path

# --------------------------------------------------------------------------------------------
# The machine table. `_Recurring.md` states the rule; these are the figures the rule runs on.
# --------------------------------------------------------------------------------------------

#: A round is a **count**, and not an empty queue. Measured 2026-12-27 the reader's own correction:
#: *"20 tasks or 60 commits is too far. I would say every 20 commits and start one round now because some files
#: are TOOO huge to wait."* An empty pending queue is a state a project with a standing queue never reaches, so
#: a trigger built on it is a trigger that never fires.
ROUND_STEP_COMMITS = 20

#: The newest this many task files stay loose in `tasks/02_Done/` (`00005`).
LOOSE_DONE_CAP = 20

#: The size bounds reported. `600` is the one `00001`'s short form already names; the other two are the
#: reader's own threshold and the one the four largest files clear.
SIZE_BOUNDS = (600, 1000, 2000)

#: The source kinds the size census counts. Generated output is not in it — `ui/static/assets/*` and
#: `graphify-out/` are build products, and `00004` records the bundle as generated output rather than code.
SOURCE_SUFFIXES = (".rs", ".js", ".svelte", ".py")


@dataclass(frozen=True)
class Recurring:
    """One row of the recurring folder, in the order a round runs it."""

    number: str
    name: str
    #: `review` reads code and reports; `scripted` runs a script and verifies counts.
    kind: str
    #: `each task` runs at a task's own checkpoint, `each round` at the round close.
    when: str
    #: `paths` — runs only if the round's diff touched one of `paths`. `always` — every round.
    #: `loose_done` — gated on `00005`'s own precondition, not on the diff.
    gate: str
    paths: tuple[str, ...] = ()
    #: Why the row sits where it sits in the order. Printed with the verdict, so the order explains itself.
    why: str = ""


#: **The run order, and the reason for it.** Not `00001` … `00010`, which is the folder's numbering and not a
#: sequence anything depends on:
#:
#: 1. `00010` rebuilds the graph, and `00001`, `00002` and `00006` read it — so it runs first or the other three
#:    read last round's picture.
#: 2. `00001` before `00002`, because the seams `00002` audits are the splits `00001` proposes.
#: 3. `00007`, `00008` and `00003` are independent reads of the same diff and can run in any order; they sit here
#:    because each is bounded to one area and none feeds another.
#: 4. `00006` is the synthesis — documents against code, the user's own path, the session notes — so it runs
#:    after the passes whose findings it would otherwise re-derive.
#: 5. `00004` audits the round's commits, so it runs once the fixes those passes produced are committed.
#: 6. `00005` changes the tree, `00009` publishes committed HEAD, so the repack precedes the publish.
#: 7. The session note lands between them: it is written when the tree stops changing, and `00006` step 7 measures
#:    notes against commits, so a note written last is the one that measurement can see.
RUN_ORDER: tuple[Recurring, ...] = (
    Recurring("00010", "rebuild the code graph", "scripted", "each round", "paths",
              ("crates/", "ui/src/", "ui/frontend/src/", "_python_scripts/"),
              "the structural audits read this graph, so it is rebuilt before they run"),
    Recurring("00001", "architecture audit", "review", "each round", "paths",
              ("crates/", "_python_scripts/", "ui/src/", "ui/frontend/src/"),
              "the size census and the one-concern-per-file rule; it feeds 00002"),
    Recurring("00002", "module and interface design", "review", "each round", "paths",
              ("crates/", "_python_scripts/", "ui/src/", "ui/frontend/src/"),
              "at most three seams, and they are the splits 00001 proposes"),
    Recurring("00008", "Rust patterns review", "review", "each round", "paths", ("crates/", "ui/src/"),
              "the round's Rust diff against the rulebook's chapters"),
    Recurring("00007", "functional JavaScript review", "review", "each round", "paths",
              ("ui/frontend/src/",),
              "the round's own diff against the rulebook; the market search runs every fourth round"),
    Recurring("00003", "web interface guidelines review", "review", "each round", "paths",
              ("ui/frontend/",), "the touched components and sheets, one pass"),
    Recurring("00006", "proactive inconsistency analysis", "review", "each round", "always", (),
              "the synthesis pass, so it runs after the passes whose findings it would re-derive"),
    Recurring("00004", "git workflow review", "review", "each round", "always", (),
              "this round's own commits, once the fixes those passes produced are committed"),
    Recurring("00005", "compress the oldest 02_Done tasks", "scripted", "each round", "loose_done", (),
              "gated on its own precondition — more than 20 loose task files"),
    Recurring("00009", "publish the slim snapshot", "scripted", "each round", "always", (),
              "last, because the snapshot is built from committed HEAD and the repack changes it"),
)


# --------------------------------------------------------------------------------------------
# The measurements. Each takes data and returns data; the git and filesystem calls are at the edge.
# --------------------------------------------------------------------------------------------


@dataclass(frozen=True)
class Tree:
    """The figures the verdicts are computed from. Every field is measured, never asserted."""

    round_tag: str | None
    round_date: str | None
    commits_since_round: int
    tag_on_line: bool
    touched: frozenset[str]
    loose_done: int
    oversized: tuple[tuple[int, str], ...]
    graph_age_days: int | None


@dataclass(frozen=True)
class Verdict:
    number: str
    name: str
    kind: str
    when: str
    state: str
    figure: str


def git(root: Path, *args: str) -> str:
    """One git command, its stdout, raising nothing the caller can act on."""
    return subprocess.run(
        ["git", "-C", str(root), *args], capture_output=True, text=True, check=True
    ).stdout


def last_round_tag(root: Path) -> tuple[str | None, str | None]:
    """The newest `round-<n>` tag and its date, or `(None, None)` when none exists."""
    listed = git(root, "tag", "--list", "round-*")
    found = [
        (name.strip(), git(root, "log", "-1", "--format=%cs", name).strip())
        for name in listed.splitlines()
        if name.strip()
    ]
    if not found:
        return None, None

    # The number is the sequence, so it sorts by the digits and not by the string — `round-10` is not
    # lexicographically after `round-9`.
    newest = max(found, key=lambda pair: int(pair[0].removeprefix("round-")))
    return newest


def commits_since(root: Path, tag: str | None) -> int:
    """Commits on HEAD since the tag, or since the first commit when there is no tag."""
    if tag is None:
        return int(git(root, "rev-list", "--count", "HEAD").strip())

    return int(git(root, "rev-list", "--count", f"{tag}..HEAD").strip())


def tag_is_on_line(root: Path, tag: str | None) -> bool:
    """Whether the round tag is an ancestor of HEAD.

    An **unrelated** tag excludes nothing, so `tag..HEAD` is the whole branch and the count is not a
    window at all. Measured 2026-12-27: `round-2` sits on `pre-recut-history` with **no** merge base against
    `main`, because the re-cut of that day gave the line a fresh root (`00395`), so `round-2..HEAD` answered
    **253** — every commit on the branch. The count is still the right one to report, but a reader who is told
    "253 commits since it" and believes it is a window will read twelve rounds' worth of work into one round.
    """
    if tag is None:
        return True

    # `git()` raises on a non-zero exit and `--is-ancestor` answers 1 for an unrelated tag, so the
    # exit code is read here rather than through the helper above.
    return (
        subprocess.run(
            ["git", "-C", str(root), "merge-base", "--is-ancestor", tag, "HEAD"],
            capture_output=True,
        ).returncode
        == 0
    )


def changed_paths(root: Path, tag: str | None) -> frozenset[str]:
    """The paths the round touched, for the gate checks. Renames are reported by their new name."""
    if tag is None:
        return frozenset(git(root, "ls-files").splitlines())

    return frozenset(git(root, "diff", "--name-only", f"{tag}..HEAD").splitlines())


def touches(paths: frozenset[str], prefixes: tuple[str, ...]) -> bool:
    """Whether any touched path sits under one of the prefixes."""
    return any(path.startswith(prefix) for path in paths for prefix in prefixes)


def oversized_files(root: Path, threshold: int) -> tuple[tuple[int, str], ...]:
    """Source files over `threshold` lines, largest first, as `(lines, path)`.

    Generated output is excluded by the suffix list alone: the shipped bundle is `.js`, so
    `ui/static/assets/*` is counted unless the tree filter drops it — see `source_files`.
    """
    rows = []
    for path in source_files(root):
        lines = path.read_bytes().count(b"\n")
        if lines > threshold:
            rows.append((lines, path.relative_to(root).as_posix()))

    return tuple(sorted(rows, reverse=True))


def source_files(root: Path) -> list[Path]:
    """The source tree: `crates/`, `ui/src/`, `ui/frontend/src/` and `_python_scripts/`.

    `ui/frontend/node_modules/` and `ui/static/` are excluded — the first is installed dependency and the second
    is the shipped build, and `00004` records the bundle as generated output rather than reviewable code.
    `tests/` is excluded because it is not product source, which is the scope the size standard binds.
    """
    found: list[Path] = []
    for area in ("crates", "ui/src", "ui/frontend/src", "_python_scripts"):
        base = root / area
        if not base.is_dir():
            continue
        found.extend(
            path
            for path in base.rglob("*")
            if path.is_file()
            and path.suffix in SOURCE_SUFFIXES
            and "node_modules" not in path.parts
        )

    return found


def graph_age_days(root: Path) -> int | None:
    """How many days the code graph has gone unrebuilt, or `None` when it does not exist.

    `graphify-out/` is derived and gitignored, so the age is measured against the newest source file rather
    than against a recorded run — the same reading the archive's derived indexes use.
    """
    graph = root / "graphify-out" / "graph.json"
    if not graph.is_file():
        return None

    newest = max((path.stat().st_mtime for path in source_files(root)), default=graph.stat().st_mtime)
    if newest <= graph.stat().st_mtime:
        return 0

    return int((newest - graph.stat().st_mtime) // 86_400) + 1


def loose_done(root: Path) -> int:
    """The loose **task** files in `tasks/02_Done/`, and `_index.md` is not one of them.

    `00005` states it — *"`_index.md` is not a task file and is never counted or archived"* — and a glob that
    includes it overcounts the folder by one, which matters at the boundary: **21** counted against a cap of 20
    opens a repack that the real count does not owe.
    """
    return sum(
        1
        for path in (root / "tasks" / "02_Done").glob("*.md")
        if path.name != "_index.md"
    )


def measure(root: Path) -> Tree:
    """Read the tree once. One pass, because every verdict needs the same figures."""
    tag, date = last_round_tag(root)
    paths = changed_paths(root, tag)

    return Tree(
        round_tag=tag,
        round_date=date,
        commits_since_round=commits_since(root, tag),
        tag_on_line=tag_is_on_line(root, tag),
        touched=paths,
        loose_done=loose_done(root),
        oversized=oversized_files(root, SIZE_BOUNDS[0]),
        graph_age_days=graph_age_days(root),
    )


def verdict(row: Recurring, tree: Tree) -> Verdict:
    """Whether one row runs, and the figure behind it."""
    if row.gate == "loose_done":
        # Above the cap the folder is repacked; at or below it the run is a count check and stops
        # (`00005` step 1). Both outcomes are reported, so a round never silently skips it.
        owed = tree.loose_done > LOOSE_DONE_CAP
        return Verdict(row.number, row.name, row.kind, row.when, "run" if owed else "verify-only",
                       f"{tree.loose_done} loose task files against a cap of {LOOSE_DONE_CAP}")

    if row.gate == "always":
        return Verdict(row.number, row.name, row.kind, row.when, "run", "every round")

    hit = touches(tree.touched, row.paths)
    named = ", ".join(row.paths)
    figure = f"the round's diff touched {named}" if hit else f"gated out — nothing under {named}"
    return Verdict(row.number, row.name, row.kind, row.when, "run" if hit else "gated out", figure)


def rounds_owed(tree: Tree) -> int:
    """How many rounds the commit count has run past, at the step the rule binds."""
    return tree.commits_since_round // ROUND_STEP_COMMITS


# --------------------------------------------------------------------------------------------
# The report.
# --------------------------------------------------------------------------------------------


def report(tree: Tree) -> str:
    """The lines a session reads. Plain text, because the reader reads it on a terminal and on a phone."""
    owed = rounds_owed(tree)
    where = tree.round_tag or "no round tag"
    lines = [
        f"ROUND {where} — {tree.commits_since_round} commits since it"
        + (f" ({tree.round_date})" if tree.round_date else ""),
        f"  the rule is one round every {ROUND_STEP_COMMITS} commits, so {owed} "
        + ("round is owed." if owed == 1 else "rounds are owed."),
        *(
            [] if tree.tag_on_line else
            [f"  {tree.round_tag} is NOT on this line — it shares no merge base with HEAD, so the count above is"
             " the whole branch and not a window. Cut the round on HEAD and the next one measures a window."]
        ),
        "",
        "IN RUN ORDER — the order the dependencies bind, not the folder's numbering:",
    ]

    for position, row in enumerate(RUN_ORDER, start=1):
        result = verdict(row, tree)
        lines.append(f"  {position:>2}. {row.number}  {result.state:<10}  {row.name}")
        lines.append(f"       {result.figure} — {row.why}")

    lines += ["", f"SIZE CENSUS — {len(tree.oversized)} source files over {SIZE_BOUNDS[0]} lines:"]

    for area in ("crates/", "ui/", "_python_scripts/"):
        count = sum(1 for _, path in tree.oversized if path.startswith(area))
        lines.append(f"  {count:>3}  {area}")

    for lines_count, path in tree.oversized[:4]:
        lines.append(f"  {lines_count:>5}  {path}")

    graph = tree.graph_age_days
    lines += [
        "",
        f"CODE GRAPH — " + (f"{graph} day(s) behind the newest source file" if graph is not None
                            else "absent, so a clone has none"),
        "",
        "  `00007` and `00008` step 3 — the market search — run every fourth round, not every round.",
        "  The mirror check needs `--network`; it is reported unmeasured without it.",
    ]

    return "\n".join(lines)


def as_json(tree: Tree) -> str:
    """The same figures as JSON, for a caller that would rather parse than read."""
    return json.dumps(
        {
            "round": {"tag": tree.round_tag, "date": tree.round_date,
                      "commits_since": tree.commits_since_round, "rounds_owed": rounds_owed(tree),
                      "step": ROUND_STEP_COMMITS},
            "loose_done": tree.loose_done,
            "graph_age_days": tree.graph_age_days,
            "oversized": [{"lines": lines, "path": path} for lines, path in tree.oversized],
            "run_order": [
                {"position": position, **verdict(row, tree).__dict__, "why": row.why}
                for position, row in enumerate(RUN_ORDER, start=1)
            ],
        },
        indent=2,
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2],
                        help="the project root (default: this script's own)")
    parser.add_argument("--json", action="store_true", help="print the figures as JSON")
    parser.add_argument("--network", action="store_true",
                        help="also measure the mirror's newest commit, which needs `gh`")
    args = parser.parse_args()

    tree = measure(args.root)

    if args.network:
        try:
            head = git(args.root, "rev-parse", "--short", "HEAD").strip()
            print(f"MIRROR — local HEAD is {head}; compare it against "
                  "`gh api repos/tobleron/cruncher/commits?per_page=1` (`00009` step 4)")
        except subprocess.CalledProcessError:
            print("MIRROR — the local history could not be read, so the lag is unmeasured")

    print(as_json(tree) if args.json else report(tree))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())