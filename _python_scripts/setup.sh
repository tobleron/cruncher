#!/usr/bin/env bash
# Fresh-clone bootstrap (task 089): create venv, install deps, verify imports.
#
# The pipeline is Rust (tasks 00244, 00249), so the venv is **not** what a run needs — it is the
# interpreter the reference implementation and the Python suites are reached by. What a run needs is
# the `crunch` binary and a bound Pdfium library, and `00282` is why the second is reported here:
# nothing falls into the Python service by accident any more, so a clone with no library is told
# which variable would have prevented it *before* it runs, rather than at the first PDF.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
VENV_DIR="${DATA_CRUNCHER_VENV:-$PROJECT_DIR/portable_tools/venv_data_cruncher}"

MIN_PYTHON="3.10"

py=python3
if command -v python3.12 >/dev/null 2>&1; then py=python3.12; fi
if command -v python3.14 >/dev/null 2>&1; then py=python3.14; fi

# Declare + verify a minimum Python version.
"$py" - <<PY
import sys
major, minor = sys.version_info[:2]
req = tuple(int(x) for x in "$MIN_PYTHON".split("."))
if (major, minor) < req:
    sys.exit(f"CRUNCHER requires Python >= $MIN_PYTHON; found {major}.{minor}")
print(f"Python {major}.{minor} OK (minimum $MIN_PYTHON)")
PY

echo "==> Creating virtualenv at $VENV_DIR"
"$py" -m venv "$VENV_DIR"
# shellcheck disable=SC1091
source "$VENV_DIR/bin/activate"

echo "==> Installing dependencies"
python -m pip install --upgrade pip
python -m pip install -r "$PROJECT_DIR/requirements.txt"

echo "==> Verifying key imports"
# The real direct-import list (task 00112): bs4/lxml were checked here
# while nothing imported bs4 and lxml only arrived transitively via
# python-docx. rich is optional (guarded fallback in utils.py), so it is
# reported separately and never fails the check.
python - <<'PY'
for mod in ("fitz", "pymupdf", "pymupdf.layout", "pymupdf4llm", "yaml", "docx", "numpy"):
    try:
        __import__(mod); print("ok", mod)
    except Exception as e: print("WARN missing", mod, e)
try:
    __import__("rich"); print("ok rich (optional progress bars)")
except Exception as e: print("note: rich absent — progress bars disabled, everything else works")
PY

# The Pdfium library, reported rather than fetched (task 00282, step 4).
#
# `pdfium-render` does not build Pdfium and `brew` carries no formula (measured 2026-12-14, task
# 00249 step 2), so the library is an unpacked release archive and nothing here downloads one — a
# download waits on the reader's approval. The obvious homes are looked for and the variable is
# exported when one is found; when none is, the run is told what would prevent the failure.
echo "==> Looking for the Pdfium library"
if [ -n "${DATA_CRUNCHER_PDFIUM:-}" ]; then
    echo "ok DATA_CRUNCHER_PDFIUM is already set to $DATA_CRUNCHER_PDFIUM"
else
    pdfium_found=""
    for candidate in \
        "$PROJECT_DIR/portable_tools/pdfium" \
        "$PROJECT_DIR/portable_tools/pdfium/lib" \
        "/opt/homebrew/lib/libpdfium.dylib" \
        "/usr/local/lib/libpdfium.dylib"; do
        if [ -d "$candidate" ]; then
            for name in libpdfium.dylib libpdfium.so libpdfium.dll; do
                if [ -f "$candidate/$name" ]; then pdfium_found="$candidate"; break 2; fi
            done
        elif [ -f "$candidate" ]; then
            pdfium_found="$candidate"; break
        fi
    done
    if [ -n "$pdfium_found" ]; then
        export DATA_CRUNCHER_PDFIUM="$pdfium_found"
        echo "ok DATA_CRUNCHER_PDFIUM=$DATA_CRUNCHER_PDFIUM"
    else
        echo "WARN no Pdfium library found — a PDF will not read until one is named"
        echo "     Unpack a release (bblanchon/pdfium-binaries) and set:"
        echo "       export DATA_CRUNCHER_PDFIUM=<the directory holding libpdfium.*>"
        echo "     DOCX, EPUB, TXT and HTML need no library; the reference implementation in"
        echo "     _python_scripts/ is reached only by DATA_CRUNCHER_EXTRACTION_ENGINE=python."
    fi
fi

echo "==> Ready. Next steps:"
echo "   cargo build --release                                              # the pipeline binary"
echo "   target/release/crunch data/input/document.pdf"
echo "   or: bash _python_scripts/crunche.sh crunch data/input/document.pdf"
echo "   web app (the product UI): cd $PROJECT_DIR/ui && cargo run --release"
echo "   the reference suite: source $VENV_DIR/bin/activate && cd $PROJECT_DIR"
