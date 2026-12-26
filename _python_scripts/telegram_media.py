#!/usr/bin/env python3
"""One Telegram file, downloaded to its own directory (task `00339`).

The reader, 2026-12-18: *"use vision to see the screenshot i just sent you"* — and the screenshot never arrived.
`_python_scripts/watch_telegram.sh` prints `message["text"]`, and a photo carries no text, so the update was acknowledged
and its `file_id` was lost with it: Telegram keeps an update only until the offset moves past it, so a picture
that arrived cannot be fetched afterwards.

**Every file goes into its own new directory**, named by the update id, because a downloaded file is untrusted
data and two arrivals in one folder cannot be told apart by name.

**`curl` and not `urllib`**, for the reason `notify_telegram.py` gives: this machine's Python has no route to the
network. **`--form-string` for the file id**, because it is a value the API handed back rather than one this code
wrote.

Usage: `python3 _python_scripts/telegram_media.py --file-id <id> [--update <n>] [--out-dir <dir>]` — the local path on
stdout, nothing else, so a caller can take it as one value.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

API = "https://api.telegram.org/bot{token}/{method}"
DEFAULT_TOKEN_FILE = str(Path(__file__).resolve().parent.parent / ".telegram_token")
DEFAULT_OUT_DIR = "/tmp/cruncher-telegram"
TIMEOUT = 30


def token(token_file: str) -> str:
    """The bot token, stripped of the line break a text file carries."""
    with open(os.path.expanduser(token_file), encoding="utf-8") as handle:
        return handle.read().strip()


def call(token: str, method: str, fields: list[tuple[str, str]]) -> dict:
    """One API call. The answer parsed, or `{}` when it was not JSON."""
    command = ["curl", "--silent", "--show-error", "--max-time", str(TIMEOUT)]

    for name, value in fields:
        command += ["--form-string", f"{name}={value}"]

    answer = subprocess.run(command + [API.format(token=token, method=method)], capture_output=True, text=True)

    if answer.returncode != 0:
        print(f"curl failed: {answer.stderr.strip()}", file=sys.stderr)
        return {}

    try:
        parsed: dict = json.loads(answer.stdout)
    except json.JSONDecodeError:
        print(f"the API did not answer JSON: {answer.stdout.strip()[:200]}", file=sys.stderr)
        return {}

    if not parsed.get("ok"):
        print(f"the API refused: {parsed.get('description')}", file=sys.stderr)
        return {}

    return parsed.get("result", {})


def download(token: str, file_id: str, out_dir: str, update: str) -> str:
    """Fetch one file and return where it landed. Empty when it did not."""
    described = call(token, "getFile", [("file_id", file_id)])
    remote = described.get("file_path")

    if not remote:
        return ""

    directory = Path(out_dir) / f"update-{update or 'unknown'}"
    directory.mkdir(parents=True, exist_ok=True)

    target = directory / Path(remote).name

    answer = subprocess.run(
        [
            "curl", "--silent", "--show-error", "--location",
            "--max-time", str(TIMEOUT),
            "--output", str(target),
            f"https://api.telegram.org/file/bot{token}/{remote}",
        ],
        capture_output=True,
        text=True,
    )

    if answer.returncode != 0 or not target.is_file():
        print(f"the download failed: {answer.stderr.strip()}", file=sys.stderr)
        return ""

    return str(target)


def main(argv: list[str]) -> int:
    """Read the arguments and print one local path, or say why there is none."""
    file_id = ""
    update = ""
    out_dir = DEFAULT_OUT_DIR

    position = 0
    while position < len(argv):
        argument = argv[position]

        if argument == "--file-id" and position + 1 < len(argv):
            file_id = argv[position + 1]
            position += 2
        elif argument == "--update" and position + 1 < len(argv):
            update = argv[position + 1]
            position += 2
        elif argument == "--out-dir" and position + 1 < len(argv):
            out_dir = argv[position + 1]
            position += 2
        else:
            position += 1

    if not file_id:
        print("no file id given", file=sys.stderr)
        return 2

    token_file = os.environ.get("DATA_CRUNCHER_TELEGRAM_TOKEN_FILE", DEFAULT_TOKEN_FILE)
    landed = download(token(token_file), file_id, out_dir, update)

    if not landed:
        return 1

    print(landed)

    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))