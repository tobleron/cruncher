#!/usr/bin/env bash
# The reader's replies, every line of each (task `00339`).
#
# `_python_scripts/notify_telegram.py` is the way out; this is the way in. The bot holds the reader's messages as updates
# and nothing reads them until something does, so a run that wants an answer polls: **one line per line of every
# reply** on stdout, which is what turns it into an event in the session rather than a file nobody opens. The
# first version carried the first line only and cut it at 200 characters, which is how a message that opened
# "Listen here is the sequence:" arrived without its sequence.
#
# **The token is read and never printed**, and the chat id is a constant — Telegram reveals it only after the
# reader has messaged the bot, and a watch must not depend on that happening again.
#
# **The offset is a file, and that is measured rather than tidiness** (task `00339`). A watch runs as a monitor
# and a monitor is killed on a schedule, so an offset held only in the process dies with it — and the next watch
# starts at zero, re-reading every message Telegram still holds. That is what made the reader's questions come
# back twice and then never come back at all: the second watch answered on the first message and re-delivered
# the rest. The position survives the run, so a restart picks up where the last one stopped.
#
# Usage:
#
#   `bash _python_scripts/watch_telegram.sh`        poll until stopped (the monitor's shape)
#   `bash _python_scripts/watch_telegram.sh --once` one poll, then exit (the scheduled shape)
#
# Both print `REPLY <text>` per message, so both can be read as events.
#
# **`--once` matters more than it looks**: a monitor expires at 30 minutes and nothing re-arms it from inside, so
# a long-polling watch stops answering silently. A sweep that runs on a timer instead only fires while the
# session is idle, which is exactly when an answer can be written.

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TOKEN_FILE="${DATA_CRUNCHER_TELEGRAM_TOKEN_FILE:-$ROOT/.telegram_token}"
CHAT_ID="${DATA_CRUNCHER_TELEGRAM_CHAT_ID:-6331617916}"
POLL_SECONDS="${DATA_CRUNCHER_TELEGRAM_POLL_SECONDS:-25}"
OFFSET_FILE="${DATA_CRUNCHER_TELEGRAM_OFFSET_FILE:-/tmp/cruncher-telegram-offset}"
ONCE="${1:-}"

TOKEN="$(tr -d ' \t\n\r' < "$TOKEN_FILE")"
# **The file is tested before it is redirected into**, because a missing `<` is the shell's own error and not
# `tr`'s, so redirecting `tr` cannot silence it — measured as `line 38: /tmp/…: No such file or directory` on the
# first run of a clean machine.
OFFSET="$( [ -f "$OFFSET_FILE" ] && tr -d ' \t\n\r' < "$OFFSET_FILE" || true)"
OFFSET="${OFFSET:-0}"
BODY="$(mktemp)"
trap 'rm -f "$BODY"' EXIT

while true; do
    # **`offset` is the next update id, and asking for one past it loses a message**: Telegram deletes every
    # update below the offset it is given, so `OFFSET + 1` skipped the update right after the last one read —
    # measured, where every question the reader sent after the first was marked delivered and never printed.
    # **`--connect-timeout` so a stalled connect costs one second and not thirty**, and the error line goes to
    # `/dev/null` because this script's stdout *is* the event stream: measured over one afternoon the watcher's
    # output was **58** `curl: (28)` lines and every message the reader had sent sat between them. The poll loop
    # already recovers on its own — a failed poll leaves the offset where it was and the next one reads on — so
    # what was wrong was the noise, not the reading.
    curl --silent --connect-timeout 5 --max-time $((POLL_SECONDS + 5)) \
        "https://api.telegram.org/bot${TOKEN}/getUpdates?offset=${OFFSET}&timeout=${POLL_SECONDS}" \
        --output "$BODY" 2>/dev/null || true

    # **The replies and the new offset come back together**, so the parse prints both and the loop takes the last
    # line as the position and the rest as the messages.
    REPORT="$(BODY="$BODY" OFFSET="$OFFSET" CHAT_ID="$CHAT_ID" python3 -I -c '
import json, os

try:
    with open(os.environ["BODY"], encoding="utf-8") as handle:
        data = json.load(handle)
except (OSError, json.JSONDecodeError):
    data = {}

offset, chat = int(os.environ["OFFSET"]), os.environ["CHAT_ID"]

for update in data.get("result", []):
    offset = max(offset, int(update.get("update_id", 0)) + 1)

    message = update.get("message") or update.get("edited_message") or {}
    if str(message.get("chat", {}).get("id")) != chat:
        continue

    # **Every line of the message, and none of it cut** (task 00339, round 12). The first version printed
    # lines[0][:200] - the first line only, and the first 200 characters of it - so a message opening
    # "Listen here is the sequence:" arrived as that line and the sequence after it never did. The reader asked
    # whether the parser had a problem with colons; it did not. No apostrophe or single quote belongs in this
    # block either: it sits inside a single-quoted shell string, so either one closes the string early.
    # Each line carries its own REPLY prefix so the shell filter below keeps all of them, and the monitor batches
    # consecutive lines into one event, so a multi-part message arrives as one answer.
    lines = (message.get("text") or "").strip().splitlines()
    for line in lines:
        print(f"REPLY {line}")

    # **A picture carries no text** (task `00339`, the reader, 2026-12-18: *"use vision to see the screenshot i
    # just sent you"*). The reader sent one and nothing arrived, because this block read `message["text"]` and a
    # photo has none — so the update was acknowledged and its `file_id` was lost with it, and Telegram keeps an
    # update only until the offset moves past it. The largest size is the one worth reading, so it is the one
    # named, and `_python_scripts/telegram_media.py` fetches it below.
    for photo in message.get("photo") or []:
        print(
            "PHOTO {} {} {} {}".format(
                update.get("update_id", 0), photo.get("file_id", ""), photo.get("width", 0), photo.get("height", 0)
            )
        )

    document = message.get("document") or {}
    if document:
        print("PHOTO {} {} {} {}".format(update.get("update_id", 0), document.get("file_id", ""), 0, 0))

print(f"OFFSET {offset}")
' 2>/dev/null)"

    printf '%s\n' "$REPORT" | grep '^REPLY ' || true

    # **One file per update, one directory per file**, so two arrivals cannot be told apart by name.
    printf '%s\n' "$REPORT" | sed -n 's/^PHOTO //p' | while read -r UPDATE FILE_ID WIDTH HEIGHT; do
        [ -n "$FILE_ID" ] || continue
        PATH_TO_FILE="$(python3 -I "$ROOT/scripts/telegram_media.py" --file-id "$FILE_ID" --update "$UPDATE")"

        if [ -n "$PATH_TO_FILE" ]; then
            printf 'REPLY [file %sx%s] %s\n' "$WIDTH" "$HEIGHT" "$PATH_TO_FILE"
        fi
    done

    OFFSET="$(printf '%s\n' "$REPORT" | sed -n 's/^OFFSET //p')"
    OFFSET="${OFFSET:-0}"
    printf '%s' "$OFFSET" > "$OFFSET_FILE"

    if [ "$ONCE" = "--once" ]; then
        break
    fi

    sleep 2
done