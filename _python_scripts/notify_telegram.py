#!/usr/bin/env python3
"""Push one line of progress to the reader's Telegram (task `00339`).

The reader, 2026-12-18: *"can we make it so that after every period of progress you send me a telegram message
to inform me of the progress or you will forget?"* So the push is a script and not a habit — one concern, one call,
and a session that has not seen it before can run it without knowing the API.

**The token is read, never printed**, and it lives beside the code that reads it: `DATA_CRUNCHER_TELEGRAM_TOKEN_FILE`
names the file, defaulting to the repository's own `.telegram_token` (gitignored, `0600`). The chat id comes from
`DATA_CRUNCHER_TELEGRAM_CHAT_ID`; nothing discovers it at run time, because Telegram only reveals it after the
reader has messaged the bot, and a run must not depend on that.

Usage: `python3 _python_scripts/notify_telegram.py "one line of progress"` — or the same on stdin, piped.
`python3 _python_scripts/notify_telegram.py --file <path>` sends the file itself (`sendDocument`).

**A progress notice goes as a message, and not as a file.** The reader, 2026-12-19: *"You are sending me the
notices on telegram as attached text files you can send me as a message."* So the text path is the default for a
notice and `--file` is for a document the reader asked to receive as one. The reason the file path exists at all is
the reader's earlier request of 2026-12-18: *"you can't send the whole file as attachment?"* — a page carried as
text is re-wrapped by the phone and the reader loses the line the mark sits on, which is why a long document goes as
a document. A notice is short enough that the re-wrapping does not cost it.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import time
from pathlib import Path

API = "https://api.telegram.org/bot{token}/sendMessage"
API_DOCUMENT = "https://api.telegram.org/bot{token}/sendDocument"
DEFAULT_TOKEN_FILE = str(Path(__file__).resolve().parent.parent / ".telegram_token")
TIMEOUT = 20
# **The send is retried, and the measurement is why** (task `00374`). This machine's route to
# `api.telegram.org` stalls roughly every other call — measured over one afternoon: **191** notices sent and
# **58** of them timing out at **20 s** with `curl: (28) Connection timed out`, each one landing on the next
# try. A notice that is lost is a period of progress the reader never hears about, so the loss is paid for with a
# retry rather than reported. `DATA_CRUNCHER_TELEGRAM_ATTEMPTS` sets the count; **1** is the old behaviour.
ATTEMPTS = int(os.environ.get("DATA_CRUNCHER_TELEGRAM_ATTEMPTS", "3"))
PAUSE_SECONDS = 1.0


def token(token_file: str) -> str:
    """The bot token, stripped of the line break a text file carries."""
    with open(os.path.expanduser(token_file), encoding="utf-8") as handle:
        return handle.read().strip()


def stalled(said: str) -> bool:
    """Whether a failure is the network and not the API, and so worth sending again.

    A rejected message — a bad token, a chat the bot has never seen — comes back as an answer, and sending it
    three times buys three rejections. A stalled connection comes back as `curl`'s own line, and the next try
    lands it, which is the measured behaviour of this machine.
    """
    return said.startswith("curl")


def retry(function, arguments: tuple) -> tuple[bool, str]:
    """One call, sent again while the network stalls (`ATTEMPTS` tries, `PAUSE_SECONDS` between them)."""
    tries = max(1, ATTEMPTS)
    said = ""

    for number in range(1, tries + 1):
        ok, said = function(*arguments)
        if ok:
            return ok, said if number == 1 else f"{said}, on try {number} of {tries}"
        if number == tries or not stalled(said):
            return ok, said if number == 1 else f"{said} after {number} tries"
        time.sleep(PAUSE_SECONDS)

    return False, said


def send(chat_id: str, token: str, text: str) -> tuple[bool, str]:
    """One message, one call. `(ok, what the API said)`."""
    # **`curl` and not `urllib`**, measured: this machine's Python has no route to the network — `urlopen` on
    # `api.telegram.org` times out at 20 s while `curl` on the same host answers. `--data-urlencode` also keeps the
    # message out of the argument list, so a line carrying a colon or a quote is sent as itself.
    answer = subprocess.run(
        [
            "curl", "--silent", "--show-error", "--max-time", str(TIMEOUT),
            "--data-urlencode", f"chat_id={chat_id}",
            "--data-urlencode", f"text={text}",
            API.format(token=token),
        ],
        capture_output=True,
        text=True,
    )

    if answer.returncode != 0:
        return False, answer.stderr.strip() or f"curl exited {answer.returncode}"

    try:
        parsed: dict = json.loads(answer.stdout)
    except json.JSONDecodeError:
        return False, answer.stdout.strip()[:200]

    said = parsed.get("description") or str(parsed.get("result", {}).get("message_id", ""))

    return bool(parsed.get("ok")), str(said)


def send_file(chat_id: str, token: str, path: str) -> tuple[bool, str]:
    """One file, one call. `(ok, what the API said)`.

    **`--form` for the document and `--form-string` for the chat id**, because the `@` upload syntax only works
    through `--form`, and the id is a value the script was handed rather than one this code wrote.
    """
    answer = subprocess.run(
        [
            "curl", "--silent", "--show-error", "--max-time", str(TIMEOUT),
            "--form-string", f"chat_id={chat_id}",
            "--form", f"document=@{path}",
            API_DOCUMENT.format(token=token),
        ],
        capture_output=True,
        text=True,
    )

    if answer.returncode != 0:
        return False, answer.stderr.strip() or f"curl exited {answer.returncode}"

    try:
        parsed: dict = json.loads(answer.stdout)
    except json.JSONDecodeError:
        return False, answer.stdout.strip()[:200]

    said = parsed.get("description") or str(parsed.get("result", {}).get("message_id", ""))

    return bool(parsed.get("ok")), str(said)


def main(argv: list[str]) -> int:
    """Read the message from the arguments or stdin and push it, or send a file when asked to."""
    if argv[:1] == ["--file"]:
        path = argv[1] if len(argv) > 1 else ""
        chat_id = os.environ.get("DATA_CRUNCHER_TELEGRAM_CHAT_ID", "6331617916")
        token_file = os.environ.get("DATA_CRUNCHER_TELEGRAM_TOKEN_FILE", DEFAULT_TOKEN_FILE)

        if not path or not Path(path).is_file():
            print(f"no such file: {path or '(none given)'}", file=sys.stderr)
            return 2

        ok, said = retry(send_file, (chat_id, token(token_file), path))
        print(f"{'sent' if ok else 'not sent'}: {said}")

        return 0 if ok else 1

    text = " ".join(argv).strip() or sys.stdin.read().strip()

    if not text:
        print("nothing to send", file=sys.stderr)
        return 2

    chat_id = os.environ.get("DATA_CRUNCHER_TELEGRAM_CHAT_ID", "6331617916")
    token_file = os.environ.get("DATA_CRUNCHER_TELEGRAM_TOKEN_FILE", DEFAULT_TOKEN_FILE)

    ok, said = retry(send, (chat_id, token(token_file), text))
    print(f"{'sent' if ok else 'not sent'}: {said}")

    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))