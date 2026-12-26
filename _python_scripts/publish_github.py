#!/usr/bin/env python3
"""Publish a slim snapshot of the committed HEAD tree to the public GitHub mirror.

Why a snapshot and not the local history (task `00221`, measured 2026-12-13): the local
`.git` pack is 252 MB and carries the reader's chat history and the deleted library's
book texts, so publishing it would put both on a public repo. The mirror instead gets
the committed tree minus runtime data and book chunks, as **one** snapshot commit,
force-pushed over `main`. The local history is never touched — it stays the rollback
source, and `feature/ui-chrome-and-figures` keeps its full history on this machine.

The procedure was written by hand once (in `00221`'s completion note) and had no script
and no standing instruction, which is how the mirror went stale: the reader noticed on
2026-12-14 that GitHub still showed a day-old tree while 104 local commits sat here.
This file is that procedure; `README.md` → *Publishing to GitHub* is the instruction
that points at it, and `tasks/04_Recurring/00009` runs it at a round close.

Usage:
    python3 _python_scripts/publish_github.py --dry-run     # build and report, push nothing
    python3 _python_scripts/publish_github.py               # build, commit, force-push `main`
"""

from __future__ import annotations

import argparse
import base64
import io
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

REPO = "tobleron/cruncher"
BRANCH = "main"
# The mirror's own identity: the local repo authors as the reader's GitHub account, but
# a snapshot commit is a fresh root, so it carries this one (task 00221, measured).
AUTHOR_NAME = "tobleron"
AUTHOR_EMAIL = "24490704+tobleron@users.noreply.github.com"

#: Paths removed from the snapshot before it is committed. Book texts are the bulk:
#: measured 2026-12-14, `data/archive/*/chunks_adoc/` is 4 166 tracked files and 50 MB of the
#: 64 MB the tree carries. Everything else excluded is *untracked* already
#: (`ui/data/*.json`, derived `data/output/` reports — `.gitignore`), so `git archive`
#: cannot pick them up; they are listed here so a future re-tracking is caught rather
#: than published.
EXCLUDED = (
    "data/archive/*/chunks",
    "ui/data",
    "data/output/quality",
)


def run(args: list[str], cwd: Path | None = None) -> subprocess.CompletedProcess:
    """Run a command, failing loudly with its output when it does not succeed."""
    result = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if result.returncode != 0:
        raise SystemExit(
            f"{args[0]} … failed ({result.returncode})\n{result.stdout}{result.stderr}"
        )
    return result


def head_commit() -> tuple[str, str]:
    """The commit the snapshot is built from: short sha and subject line."""
    sha = run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT).stdout.strip()
    subject = run(["git", "log", "-1", "--pretty=%s", "HEAD"], cwd=ROOT).stdout.strip()
    return sha, subject


def dirty_files() -> list[str]:
    """Uncommitted paths, so a snapshot does not silently omit work in progress."""
    out = run(["git", "status", "--porcelain"], cwd=ROOT).stdout
    return [line for line in out.splitlines() if line.strip()]


def unpack_archive(dest: Path) -> None:
    """Materialise the committed HEAD tree into `dest` (no history, no index).

    `filter="data"` keeps the extraction inside `dest` — the tree is the repository's
    own, but a tar with a stray `../` member should not write outside the temp dir.
    """
    archive = subprocess.run(
        ["git", "archive", "--format=tar", "HEAD"], cwd=ROOT, capture_output=True
    )
    if archive.returncode != 0:
        raise SystemExit(f"git archive failed\n{archive.stderr.decode(errors='replace')}")
    with tarfile.open(fileobj=io.BytesIO(archive.stdout)) as tf:
        tf.extractall(dest, filter="data")


def apply_exclusions(dest: Path) -> list[str]:
    """Remove the excluded paths, returning the patterns that actually matched."""
    matched = set()
    for pattern in EXCLUDED:
        for path in sorted(dest.glob(pattern)):
            (shutil.rmtree if path.is_dir() else path.unlink)(path)
            matched.add(pattern)
    return sorted(matched)


def ensure_license(dest: Path) -> bool:
    """Keep the mirror's LICENSE: the local tree has none, and a force-push would drop it.

    The public repo opened as a LICENSE-only commit (task `00221`), and that file is the
    only thing the local repository never carried. Fetched over `gh` when `gh` is
    authenticated; a missing `gh` is reported rather than fatal, because the snapshot is
    still worth building.
    """
    if (dest / "LICENSE").exists():
        return False
    result = subprocess.run(
        ["gh", "api", f"repos/{REPO}/contents/LICENSE", "--jq", ".content"],
        cwd=ROOT, capture_output=True, text=True,
    )
    if result.returncode != 0:
        print("  ! LICENSE not in the local tree and `gh` could not fetch it — "
              "the mirror would lose it")
        return False
    (dest / "LICENSE").write_bytes(base64.b64decode(result.stdout.strip()))
    return True


def measure(dest: Path) -> tuple[int, int]:
    """Count files and bytes in the built snapshot."""
    files = [p for p in dest.rglob("*") if p.is_file()]
    return len(files), sum(p.stat().st_size for p in files)


def commit_snapshot(dest: Path, message: str) -> str:
    """Commit the snapshot as its own root, returning the new commit sha."""
    ident = ["-c", f"user.name={AUTHOR_NAME}", "-c", f"user.email={AUTHOR_EMAIL}"]
    run(["git", "init", "-q", "-b", BRANCH], cwd=dest)
    run(["git", *ident, "add", "-A"], cwd=dest)
    run(["git", *ident, "commit", "-q", "-m", message], cwd=dest)
    return run(["git", "rev-parse", "--short", "HEAD"], cwd=dest).stdout.strip()


def push(dest: Path) -> None:
    """Force-push the snapshot over the mirror's `main`."""
    run(["git", "remote", "add", "origin", f"https://github.com/{REPO}.git"], cwd=dest)
    run(["git", "push", "--force", "origin", BRANCH], cwd=dest)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dry-run", action="store_true",
                        help="build the snapshot and report it; push nothing")
    parser.add_argument("--message", default=None,
                        help="the snapshot commit's message (default names the HEAD commit)")
    args = parser.parse_args()

    sha, subject = head_commit()
    dirty = dirty_files()
    if dirty:
        print(f"  ! {len(dirty)} uncommitted path(s) — the snapshot is built from HEAD and "
              f"omits them:\n      " + "\n      ".join(dirty[:5]))

    workdir = Path(tempfile.mkdtemp(prefix="cruncher-snapshot-"))
    try:
        unpack_archive(workdir)
        removed = apply_exclusions(workdir)
        licence = ensure_license(workdir)
        count, size = measure(workdir)

        print(f"  HEAD {sha} — {subject}")
        print(f"  snapshot: {count} files, {size / 1_000_000:.1f} MB "
              f"(excluded: {', '.join(removed) or 'nothing'})")
        if licence:
            print("  LICENSE carried over from the mirror (the local tree has none)")

        if args.dry_run:
            print("  --dry-run: nothing committed, nothing pushed")
            return 0

        message = args.message or (
            f"CRUNCHER — public snapshot of {sha}\n\n"
            f"Built from committed HEAD `{sha}` ({subject}). Slim snapshot: runtime user "
            f"data and the archive's book texts are excluded; the local history stays "
            f"on this machine as the rollback source.\n\n"
            f"Co-Authored-By: Claude Code <noreply@anthropic.com>"
        )
        new_sha = commit_snapshot(workdir, message)
        push(workdir)
        print(f"  pushed {REPO} {BRANCH} → {new_sha} ({count} files, {size / 1_000_000:.1f} MB)")
        return 0
    finally:
        shutil.rmtree(workdir, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())