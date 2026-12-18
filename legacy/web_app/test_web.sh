#!/bin/bash
# CRUNCHER local web app: start / stop / search / menu.
# Usage:
#   bash scripts/test_web.sh [start] [PORT]
#   bash scripts/test_web.sh stop [PORT]
#   bash scripts/test_web.sh search QUERY [PORT] [--titles]
#   bash scripts/test_web.sh menu [PORT]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# Retired to legacy/web_app/ (task 00234): the project root is two levels up.
PROJECT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
COMMAND="${1:-start}"
PORT="${2:-8765}"
# `search` takes QUERY [PORT] [--titles] in any order after the command
# (task 00111): the old positional reading made `--titles` unreachable and
# parsed it as the port when it followed the query.
SEARCH_QUERY=""
SEARCH_TITLES=""
if [[ "$COMMAND" == "search" ]]; then
    PORT="8765"
    shift
    while [ $# -gt 0 ]; do
        case "$1" in
            --titles) SEARCH_TITLES="--titles" ;;
            *)
                if [[ -z "$SEARCH_QUERY" ]]; then
                    SEARCH_QUERY="$1"
                elif [[ "$1" =~ ^[0-9]+$ ]]; then
                    PORT="$1"
                else
                    SEARCH_QUERY+=" $1"
                fi
                ;;
        esac
        shift
    done
fi
# Backwards compatibility: bash scripts/test_web.sh 8765
if [[ "$COMMAND" =~ ^[0-9]+$ ]]; then
    PORT="$COMMAND"
    COMMAND="start"
fi
URL="http://127.0.0.1:${PORT}"
PID_FILE="${PROJECT_DIR}/output/webserver-${PORT}.pid"
LOG_FILE="${PROJECT_DIR}/output/webserver-${PORT}.log"
mkdir -p "${PROJECT_DIR}/output"

stop_server() {
    local pid=""
    if [[ -f "$PID_FILE" ]]; then
        pid="$(cat "$PID_FILE" 2>/dev/null || true)"
    fi
    if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
        kill "$pid" 2>/dev/null || true
        for _ in $(seq 1 30); do
            kill -0 "$pid" 2>/dev/null || break
            sleep 0.1
        done
        if kill -0 "$pid" 2>/dev/null; then
            kill -9 "$pid" 2>/dev/null || true
        fi
    fi
    rm -f "$PID_FILE"
    echo "CRUNCHER stopped on ${URL}"
}

search_library() {
    local query="${1:-}"
    if ! command -v curl >/dev/null 2>&1; then
        echo "curl is required" >&2; return 1
    fi
    # task 098: full-text search via /api/search; `--titles` for old name matching
    local titles=0
    if [ "${2:-}" = "--titles" ]; then titles=1; fi
    if [ "$titles" = "1" ]; then
        local documents
        documents="$(curl -sf -m 20 "${URL}/api/documents")" || { echo "Could not reach ${URL}; start the app first." >&2; return 1; }
        QUERY="$query" python3 - "$documents" <<'INNER'
import json, os, sys
query=os.environ.get('QUERY','').casefold()
for item in json.loads(sys.argv[1]).get('documents',[]):
    hay=(str(item.get('document',''))+' '+str(item.get('name',''))).casefold()
    if query in hay: print(item.get('document',item.get('name','')))
INNER
        return
    fi
    curl -sf -m 20 -G "${URL}/api/search" --data-urlencode "q=$query" | python3 -c 'import json,sys
d=json.load(sys.stdin)
for r in d.get("results",[]): print((r.get("document") or r.get("name") or "")+": "+(r.get("title") or "")+" · "+(r.get("snippet") or ""))'

}

case "$COMMAND" in
    stop)
        stop_server
        exit 0
        ;;
    search)
        search_library "$SEARCH_QUERY" "$SEARCH_TITLES"
        exit 0
        ;;
    menu)
        while true; do
            printf '\nCRUNCHER [%s]\n  1) Start\n  2) Stop\n  3) Search\n  4) Quit\n' "$URL"
            read -r -p 'Choose: ' choice || break
            case "$choice" in
                1) "$0" start "$PORT" ;;
                2) "$0" stop "$PORT" ;;
                3) read -r -p 'Search library: ' query || query=''; "$0" search "$query" "$PORT" ;;
                4|q|Q) break ;;
            esac
        done
        exit 0
        ;;
    start) ;;
    *)
        echo "Unknown command: $COMMAND" >&2
        echo "Usage: $0 [start|stop|search QUERY [PORT] [--titles]|menu] [PORT]" >&2
        exit 2
        ;;
esac

if command -v curl >/dev/null 2>&1 && curl -sf -m 1 "${URL}/api/settings" >/dev/null 2>&1; then
    echo "CRUNCHER already running at ${URL}; stop it first for a fresh start." >&2
    exit 1
fi

if command -v curl >/dev/null 2>&1; then
    if curl -sf -m 2 "http://localhost:8080/v1/models" >/dev/null 2>&1; then
        echo "✓ Local LLM detected"
    else
        echo "! Local LLM not ready; upload/chunking still works"
    fi
fi

echo "Starting CRUNCHER at ${URL} …"
echo "Logs: ${LOG_FILE}"
# Keep application diagnostics in the log, not a noisy terminal.
# No `crunche.sh web` any more (the command retired with the app): run the
# legacy server directly with the portable venv.
"${PROJECT_DIR}/portable_tools/venv_data_cruncher/bin/python" "${SCRIPT_DIR}/webserver.py" \
    --port "${PORT}" >>"${LOG_FILE}" 2>&1 &
SERVER_PID=""
SERVER_PID=$!
echo "$SERVER_PID" > "$PID_FILE"

cleanup() {
    if [[ -n "${SERVER_PID:-}" ]] && kill -0 "${SERVER_PID}" 2>/dev/null; then
        kill "${SERVER_PID}" 2>/dev/null || true
    fi
    rm -f "$PID_FILE"
}
trap cleanup EXIT INT TERM

for _ in $(seq 1 30); do
    if command -v curl >/dev/null 2>&1 && curl -sf -m 1 "${URL}/api/settings" >/dev/null 2>&1; then
        break
    fi
    sleep 0.2
done

if command -v open >/dev/null 2>&1; then
    open "${URL}" >/dev/null 2>&1 || true
fi

echo "Web app ready at ${URL} · stop: $0 stop ${PORT}"
wait "${SERVER_PID}"
