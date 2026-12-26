#!/usr/bin/env python3
"""The temporary end-to-end run over one hard book (task 00253).

One book per invocation, every stage it can drive, and a report that says which
stages have **no leg yet** rather than inventing one. The run is the vehicle the
finished book is measured on (`docs/Objectives.md` → *The objective* and *Needle in a
haystack*): it exists so the claim has something to be measured against.

    portable_tools/venv_data_cruncher/bin/python -I _python_scripts/run_book.py \\
        --book "data/input/The Deep Self - John Lilly.pdf" --work /tmp/run --report /tmp/run/report.json

Paths are arguments and nothing is read from the working directory, so the book —
untrusted data — is opened by name and every artefact is written under `--work`.
The driver is the **Rust binary**: `crates/cli`'s `crunch`, resolved the way
`_python_scripts/crunche.sh` resolves it, so a missing build fails loudly instead of falling
back to the retired `crunch.py`.

**What it measures, and what it does not.** The stages it drives are the ones that
exist: extraction, the structure pass, `map.yaml`, the chunks, and the OCR leg behind
them. **The seven stages this table named as absent on 2026-12-19 all have a leg**, so
they are marked present with the command that drives each and the task that still
stands named beside it: figures (`00287`, done), the assembled edition (`00293`, in
progress — `--assemble-entry`), the keypoint topics (`00294`, done), the estimate
(`00261`, done), the read-back (`00290`, **pending** — `--read-back-entry`), the vector
redraw (`00289`, done) and the routing rule (`00264`, done). The run is honest about
what is still open instead of papering over it.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from pathlib import Path

#: The lines the chunker prints, and the figures the report is built from.
MEASURED = re.compile(r"^\s*(Total pages|Outline entries|Map entries|Chunks created):\s*(\d+)")

#: The engine a run actually used. `00282` took the automatic fall into the Python service
#: out, so an unbound machine **stops** and names the variable that would have prevented it;
#: the reference is reached only by `DATA_CRUNCHER_EXTRACTION_ENGINE=python`. The report still
#: has to say which leg answered, because the same book runs at different seconds on each
#: (`00249`).
BOUND = re.compile(r"could not bind Pdfium")

#: The marker `crates/ocr` writes into a derived page (`00249`, step 6).
OCR_MARK = "OCR-derived text"

#: The stages the finished book needs, with the task that carries each. `present` is
#: the leg that exists today; `absent` is named so the report says what is missing.
STAGES = [
    ("extraction", "00249", True, "crates/extract — Pdfium, the default, the service as the reference"),
    ("structure and map.yaml", "00249", True, "crates/chunk — the outline pass, one chunk per map entry"),
    ("ocr", "00249", True, "crates/ocr — oar-ocr 0.11 over a rendered page, marked in the chunk; DATA_CRUNCHER_OCR_ENGINE=tesseract reaches the C++ binary (00284)"),
    ("editorial pass", "00285", True, "crates/editorial — pass 1, the preserved terms"),
    ("summaries", "00215", True, "crates/summarize — one request per chapter, no resume"),
    ("figures in the book", "00287", True, "--redraw-entry reads the page's pictures with vision and cites them in the chapter file"),
    ("the assembled edition", "00293", True, "--assemble-entry writes book.adoc and book.md at the entry root (00341); the task is still in progress"),
    ("keypoint topics", "00294", True, "--keypoints-entry generates the subjects the book turns on into keypoints.json"),
    ("the processing estimate", "00261", True, "--estimate calculates how long the book will take, before it runs"),
    ("vision verification", "00290", True, "--read-back-entry renders the hard pages and reads them back against the text; the task is still pending"),
    ("vector redraw", "00289", True, "--redraw-entry redraws a plot as vector graphics beside the picture it came from"),
    ("the routing rule", "00264", True, "--route-pages decides which leg reads which page, before anything is read"),
]


def resolve_crunch(override: str | None) -> Path:
    """The pipeline binary, resolved the way `_python_scripts/crunche.sh` resolves it."""
    if override:
        candidate = Path(override)
        if candidate.is_file():
            return candidate
        raise SystemExit(f"DATA_CRUNCHER_BIN is not a file: {override}")
    root = Path(__file__).resolve().parent.parent
    for profile in ("release", "debug"):
        candidate = root / "target" / profile / "crunch"
        if candidate.is_file():
            return candidate
    raise SystemExit("no crunch binary built — run: cargo build --release")


def measure(log: Path) -> dict[str, int]:
    """The chunker's own reported figures, read off its log."""
    found: dict[str, int] = {}
    if not log.is_file():
        return found
    for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
        match = MEASURED.match(line)
        if match:
            found.setdefault(match.group(1), int(match.group(2)))
    return found


def engine(log: Path) -> str:
    """Which leg answered the page: Pdfium, or the reference reached by
    `DATA_CRUNCHER_EXTRACTION_ENGINE=python` (`00282` took the automatic fall out)."""
    if not log.is_file():
        return "unknown"
    return "python (fallback)" if BOUND.search(log.read_text(encoding="utf-8", errors="replace")) else "pdfium"


def chunk_evidence(chunks: Path) -> dict:
    """What the chunks themselves show: the derived pages, and how much text arrived.

    It counts the **derived** edition (`*.md`), which is the default a run writes. A run with
    `DATA_CRUNCHER_CHUNK_EDITION=adoc` writes `.adoc` and this returns zero — the reader's
    canonical copy is the other directory, and the two carry the same words (`00341`).
    """
    if not chunks.is_dir():
        return {"ocr_pages": 0, "characters": 0}
    derived = 0
    characters = 0
    for chunk in sorted(chunks.glob("*.md")):
        text = chunk.read_text(encoding="utf-8", errors="replace")
        characters += len(text)
        derived += text.count(OCR_MARK)
    return {"ocr_pages": derived, "characters": characters}


def artefacts(work: Path, name: str) -> list[str]:
    """The files and folders the run left behind for this book."""
    return sorted(path.name for path in work.iterdir()
                   if path.name not in (f"{name}.log", "report.json"))


def run_book(crunch: Path, book: Path, work: Path, ocr: str, summarise: bool) -> dict:
    """One book, one run, one report row."""
    # One directory per book, so two books in one invocation do not overwrite each other's
    # artefacts and the report's columns stay the book's own.
    own = work / book.stem
    own.mkdir(parents=True, exist_ok=True)
    log = own / f"{book.stem}.log"
    started = time.time()
    command = [str(crunch), "--chunk", str(book), "--output", str(own)]
    if not summarise:
        command.append("--no-summarize")
    if ocr == "on":
        command.append("--ocr")
    elif ocr == "off":
        command.append("--no-ocr")
    with log.open("w", encoding="utf-8") as handle:
        completed = subprocess.run(command, stdout=handle, stderr=subprocess.STDOUT, timeout=7200)
    return {
        "book": book.name,
        "exit": completed.returncode,
        "seconds": round(time.time() - started),
        "engine": engine(log),
        "ocr_flag": ocr,
        "measured": measure(log),
        "chunks": chunk_evidence(own / "chunks_adoc"),
        "artefacts": artefacts(own, book.stem),
        "log": str(log),
    }


def report(rows: list[dict], stages: list[tuple]) -> dict:
    """The run's report: one row per book, and the stages beside it."""
    return {
        "books": rows,
        "stages": [{"stage": name, "task": task, "present": present, "note": note}
                   for name, task, present, note in stages],
        "missing": [name for name, _task, present, _note in stages if not present],
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="The temporary end-to-end run over a hard book (00253)")
    parser.add_argument("--book", action="append", default=[], dest="books",
                        help="book to run (repeatable)")
    parser.add_argument("--work", required=True, help="scratch directory for the run's artefacts")
    parser.add_argument("--report", help="write the report here as JSON")
    parser.add_argument("--crunch", help="the crunch binary (default: target/release, then target/debug)")
    parser.add_argument("--ocr", choices=("auto", "on", "off"), default="auto",
                        help="auto leaves the pipeline to decide (its own default), as a run should")
    parser.add_argument("--summarise", action="store_true", help="run the summarising leg (off by default)")
    arguments = parser.parse_args(argv)

    books = [Path(name) for name in arguments.books]
    if not books:
        parser.error("at least one --book is required")

    crunch = resolve_crunch(arguments.crunch)
    work = Path(arguments.work)
    work.mkdir(parents=True, exist_ok=True)

    rows = [run_book(crunch, book, work, arguments.ocr, arguments.summarise) for book in books]
    payload = report(rows, STAGES)

    for row in rows:
        measured = row["measured"]
        chunks = row["chunks"]
        print(f"  {row['book']}: exit {row['exit']}  {row['seconds']} s  engine={row['engine']}  "
              f"pages={measured.get('Total pages', '?')}  outline={measured.get('Outline entries', '?')}  "
              f"map={measured.get('Map entries', '?')}  chunks={measured.get('Chunks created', '?')}  "
              f"derived={chunks['ocr_pages']}  chars={chunks['characters']}")
    print(f"  stages present: {len(STAGES) - len(payload['missing'])} of {len(STAGES)}; "
          f"missing: {', '.join(payload['missing'])}")

    if arguments.report:
        Path(arguments.report).write_text(json.dumps(payload, ensure_ascii=False, indent=1) + "\n",
                                          encoding="utf-8")
        print(f"  report written to {arguments.report}")
    return 0


if __name__ == "__main__":
    sys.exit(main())