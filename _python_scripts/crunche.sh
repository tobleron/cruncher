#!/bin/bash
# CRUNCHER — Convenience wrapper script
# Provides quick access to all processing commands
#
# Every command runs the Rust binary (task 00244): `crunch` from the workspace at the repository
# root, which reaches the model endpoint itself. **No command starts an interpreter** — the last one
# was `chunk`, `_python_scripts/chunking/toc_chunker.py`, now `crunch --chunk <file>` (task 00244,
# Phase 6 tail), and the extraction service left the path too (task `00282`), so the Python on this
# route is gone rather than merely moved.
#
# A PDF therefore needs the Pdfium library bound: `DATA_CRUNCHER_PDFIUM` names it, and a run with
# nothing bound stops and says so rather than answering through the reference.
#
# `DATA_CRUNCHER_BIN` names the binary explicitly, the same override `ui/src/pipeline.rs`
# honours; otherwise `target/release/crunch`, then `target/debug/crunch`.

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

# The binary every command runs.
resolve_crunch() {
    if [ -n "${DATA_CRUNCHER_BIN:-}" ]; then
        if [ -x "$DATA_CRUNCHER_BIN" ]; then
            echo "$DATA_CRUNCHER_BIN"
            return 0
        fi
        echo -e "${RED}Error: DATA_CRUNCHER_BIN is not executable: $DATA_CRUNCHER_BIN${NC}"
        exit 1
    fi
    for candidate in "$PROJECT_DIR/target/release/crunch" "$PROJECT_DIR/target/debug/crunch"; do
        if [ -x "$candidate" ]; then
            echo "$candidate"
            return 0
        fi
    done
    echo -e "${RED}Error: no crunch binary built${NC}"
    echo "Run: cargo build --release   (or cargo build for the debug one)"
    exit 1
}

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check if input file exists
check_input() {
    if [ ! -f "$1" ]; then
        echo -e "${RED}Error: File not found: $1${NC}"
        exit 1
    fi
}

usage() {
    echo -e "${BLUE}CRUNCHER — Document Processing Pipeline${NC}"
    echo ""
    echo "Usage: $0 <command> [options]"
    echo ""
    echo "Commands:"
    echo "  crunch <file>           Process a document (full pipeline)"
    echo "  chunk <file>            Chunk a document by TOC/headings"
    echo "  summarize <archive>     Generate summaries for archived doc"
    echo "  polished <archive>      Pass 1 editorial formatting -> _Polished.md"
    echo "  chat <doc> \"question\"   Chat with an archived document (grounded answer, cited sources)"
    echo "  list                    List all archived documents"
    echo "  verify <doc>            Verify archive integrity"
    echo "  inspect <doc>           Inspect archive map, quality, and sections"
    echo "  quality-report          Print aggregate archive quality report"
    echo "  process-dir <dir>       Process all documents in directory (--jobs N, --dry-run)"
    echo ""
    echo "Options:"
    echo "  --force                 Force re-processing"
    echo "  --verbose               Verbose output"
    echo "  --help                  Show this help"
    echo ""
    echo "Examples:"
    echo "  $0 crunch data/input/document.pdf"
    echo "  $0 chunk data/input/document.pdf"
    echo "  $0 summarize data/archive/document_name/"
    echo "  $0 chat document_name \"What is the main argument?\""
    echo "  $0 list"
    echo "  $0 verify document_name"
    echo "  $0 process-dir data/input/"
}

# Main command router
case "${1:-help}" in
    crunch)
        shift
        CRUNCH="$(resolve_crunch)"
        FILE="${1:-}"
        if [ -z "$FILE" ]; then
            echo -e "${RED}Error: No input file specified${NC}"
            usage
            exit 1
        fi
        check_input "$FILE"
        echo -e "${GREEN}Processing: $FILE${NC}"
        shift
        "$CRUNCH" "$FILE" "$@"
        ;;

    chunk)
        shift
        CRUNCH="$(resolve_crunch)"
        # `crunch --chunk <file>` is the ported command (task 00244, Phase 6 tail; task `00246`
        # step 2 decided the subcommand stays). The structure pass it runs is the pipeline's, not
        # `_python_scripts/chunking/toc_chunker.py`'s own — `crates/cli/tests/chunk_parity.rs` measures
        # the two over the library.
        # Consume arguments left to right (task 00111): the old loop shifted
        # inside `for arg in "$@"` and read `$2` positionally, and passed
        # $VERBOSE/$OUTPUT unquoted — all three broke on spaced paths and
        # on `--output` in any position but second.
        VERBOSE=()
        OUTPUT=""
        FILE=""
        while [ $# -gt 0 ]; do
            case "$1" in
                --verbose|-v)
                    VERBOSE+=(--verbose)
                    ;;
                --output|-o)
                    if [ $# -lt 2 ]; then
                        echo -e "${RED}Error: $1 requires a directory argument${NC}"
                        exit 1
                    fi
                    OUTPUT="$2"
                    shift
                    ;;
                --output=*)
                    OUTPUT="${1#--output=}"
                    ;;
                -*)
                    echo -e "${RED}Error: Unknown chunk option: $1${NC}"
                    exit 1
                    ;;
                *)
                    if [ -n "$FILE" ]; then
                        echo -e "${RED}Error: Multiple input files given: $FILE and $1${NC}"
                        exit 1
                    fi
                    FILE="$1"
                    ;;
            esac
            shift
        done
        if [ -z "$FILE" ]; then
            echo -e "${RED}Error: No input file specified${NC}"
            exit 1
        fi
        check_input "$FILE"
        echo -e "${GREEN}Chunking: $FILE${NC}"
        # `--chunk` carries the file, the way `--summarize-entry` carries an entry name: the
        # command line the binary parses, not a positional.
        CHUNK_ARGS=(--chunk "$FILE")
        if [ -n "$OUTPUT" ]; then
            CHUNK_ARGS+=(--output "$OUTPUT")
        fi
        CHUNK_ARGS+=("${VERBOSE[@]}")
        "$CRUNCH" "${CHUNK_ARGS[@]}"
        ;;

    summarize)
        shift
        CRUNCH="$(resolve_crunch)"
        # `crunch --summarize-entry` takes an entry *name*, the script took a path.
        TARGET="${1:-}"
        if [ -z "$TARGET" ]; then
            echo -e "${RED}Error: No archive entry specified${NC}"
            usage
            exit 1
        fi
        shift
        "$CRUNCH" --summarize-entry "$(basename "$TARGET")" "$@"
        ;;

    polished)
        shift
        CRUNCH="$(resolve_crunch)"
        # `crunch --polished-entry` takes an entry *name*, the script took a path.
        TARGET="${1:-}"
        if [ -z "$TARGET" ]; then
            echo -e "${RED}Error: No archive entry specified${NC}"
            usage
            exit 1
        fi
        shift
        "$CRUNCH" --polished-entry "$(basename "$TARGET")" "$@"
        ;;

    chat)
        shift
        CRUNCH="$(resolve_crunch)"
        "$CRUNCH" chat "$@"
        ;;

    list)
        CRUNCH="$(resolve_crunch)"
        "$CRUNCH" --list-archives
        ;;

    verify)
        shift
        CRUNCH="$(resolve_crunch)"
        "$CRUNCH" --verify-archive "$@"
        ;;

    inspect)
        shift
        CRUNCH="$(resolve_crunch)"
        "$CRUNCH" --inspect-archive "$@"
        ;;

    quality-report)
        CRUNCH="$(resolve_crunch)"
        "$CRUNCH" --quality-report
        ;;

    process-dir)
        shift
        CRUNCH="$(resolve_crunch)"
        "$CRUNCH" --process-dir "$@"
        ;;

    help|--help|-h)
        usage
        ;;

    *)
        echo -e "${RED}Unknown command: $1${NC}"
        usage
        exit 1
        ;;
esac
# (task 00111: the old trailing bootstrap hint referenced undefined
# $VENV_PY/$VENV, so it printed after every successful command. The hint
# lives in check_venv, where it fires only when the venv is missing.)
