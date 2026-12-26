"""Repack `tasks/02_Done/archived_tasks.tar.xz` and rebuild `_index.md` (recurring 00005).

Paths are arguments; nothing is read from the current directory. The archive is untrusted
data on the way in, so it is opened by name and every member is written by its own name.

    python -I _python_scripts/maintenance/repack_done.py \
        --old tasks/02_Done/archived_tasks.tar.xz \
        --new /tmp/new-archived_tasks.tar.xz \
        --index tasks/02_Done/_index.md \
        --done tasks/02_Done --loose tasks/02_Done/<file>.md ...

Only the **archive** goes to a scratch path: `--index` is the live file, read and rewritten in place, and the
script's own assertions are what gate that write — it asserts that the archive it just wrote lists exactly the
members it wrote, that no member name occurs twice, and that every member has a row before it touches the index.
The caller removes the loose files only after the run exits clean. `--loose` takes explicit paths, so the shell
never word-splits a list of them (zsh does not split an unquoted expansion — passing `$OLDER` unquoted arrives as
one argument). The caller picks the newest twenty itself; the script is told which files are newly archived and
does not re-derive the rule.

It lives in the repository rather than in a scratch directory because it recurs: `00_Pending/`
emptying runs it again, and a script in `/tmp` is rewritten every round.
"""

import argparse
import re
import tarfile
from pathlib import Path


def read_members(archive: Path):
    """Every member of an xz archive, in its own order, as (name, bytes)."""
    with tarfile.open(archive, "r:xz") as tf:
        return [(m.name, tf.extractfile(m).read()) for m in tf.getmembers()]


def read_rows(index: Path):
    """The rows already in `_index.md`, keyed by the filename they name."""
    rows = {}
    for line in index.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| `"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 3:
            continue
        name = cells[0].strip("`")
        rows[name] = cells[1]
    return rows


def status_label(text: str) -> str:
    """The `**Status:**` value as the index writes it: the word, and any prose after it.

    The house style in the existing 198 rows is `Title (DONE)` — no asterisks, no date — so the
    markdown markers and the `(2026-12-13)` parenthetical are stripped here rather than left in
    the table. Trailing prose after an em dash (`CANCELLED — moot: …`) is kept: it is the reason.
    """
    raw = next(
        (re.split(r":\s*", ln, maxsplit=1)[1].strip() for ln in text.splitlines() if ln.startswith("**Status:**")),
        "",
    )
    label = raw.replace("*", "").strip()
    return re.sub(r"^\s*(DONE|CANCELLED|POSTPONED|IN_PROGRESS|BLOCKED)\s*\([^)]*\)", r"\1", label)


def title_and_status(path: Path):
    """A row's description comes from the task file's own `# <title>` line and its Status."""
    text = path.read_text(encoding="utf-8", errors="replace")
    title = next((ln[2:].strip() for ln in text.splitlines() if ln.startswith("# ")), path.stem)
    return title, status_label(text)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--old", required=True, type=Path)
    ap.add_argument("--new", required=True, type=Path)
    ap.add_argument("--index", required=True, type=Path)
    ap.add_argument("--done", required=True, type=Path)
    ap.add_argument("--loose", nargs="*", type=Path, default=[])
    args = ap.parse_args()

    old_members = read_members(args.old)
    existing = read_rows(args.index)

    added = sorted(args.loose, key=lambda p: p.name)
    described = {p.name: title_and_status(p) for p in added}

    new_members = old_members + [(p.name, p.read_bytes()) for p in added]
    with tarfile.open(args.new, "w:xz") as tf:
        for name, blob in new_members:
            info = tarfile.TarInfo(name)
            info.size = len(blob)
            tf.addfile(info, __import__("io").BytesIO(blob))

    names = [name for name, _ in new_members]
    with tarfile.open(args.new, "r:xz") as tf:
        listed = [m.name for m in tf.getmembers()]
    assert listed == names, f"the archive lists {len(listed)} members, written {len(names)}"
    assert len(set(names)) == len(names), "a member name occurs twice"

    # One row per archive member, in the archive's own order: the index can only contain what
    # the archive holds, and every member must have a row.
    rows = []
    missing = []
    for name in listed:
        if name in existing:
            rows.append((name, existing[name]))
        elif name in described:
            title, status = described[name]
            rows.append((name, f"{title} ({status})"))
        else:
            missing.append(name)
    assert not missing, f"{len(missing)} members have no description: {missing[:5]}"
    assert len(rows) == len(listed), f"{len(rows)} rows for {len(listed)} members"

    text = args.index.read_text(encoding="utf-8")
    head, _, _ = text.partition("| Filename | Description | Where it lives |")
    table = "\n".join(
        ["| Filename | Description | Where it lives |", "| --- | --- | --- |"]
        + [f"| `{name}` | {desc} | archived_tasks.tar.xz |" for name, desc in rows]
    )
    args.index.write_text(head.rstrip("\n") + "\n\n" + table + "\n", encoding="utf-8")

    print(f"members written: {len(listed)}")
    print(f"index rows: {len(rows)}")
    print(f"rows newly derived: {len(described)}")
    print(f"newly archived: {len(added)} (the caller removes those loose files)")


if __name__ == "__main__":
    main()