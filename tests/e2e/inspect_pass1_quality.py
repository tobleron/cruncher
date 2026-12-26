#!/usr/bin/env python3
"""INTERACTIVE task 028 checkpoint inspector: show raw -> prompt -> LLM output -> polished -> summary."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(ROOT / "_python_scripts" / "processing"))

from e2e_helpers import TempProject, make_medium_epub, run_crunch, single_archive  # noqa: E402
from editorial import EditorialPolisher, EDITOR_SYSTEM_PROMPT  # noqa: E402

proj = TempProject()
try:
    sample = make_medium_epub(proj.dir / "data" / "input" / "m.epub", 3, 120)
    r = run_crunch(proj, sample, "--force", "--no-summarize")  # raw chunks only; no Pass 1 yet
    if r.returncode != 0:
        print("PIPELINE FAILED:", r.stdout[-2000:], r.stderr[-2000:]); raise SystemExit(1)
    a = single_archive(proj)
    raw_files = sorted((a / "chunks_adoc").glob("*.md"))
    chunks = []
    for f in raw_files:
        content = f.read_text(encoding="utf-8")
        title = next((ln[2:].strip() for ln in content.splitlines() if ln.startswith("# ")), f.stem)
        chunks.append({"name": f.name, "title": title, "content": content})
    raw0 = chunks[0]["content"]

    polisher = EditorialPolisher()
    prompts, responses = [], []
    orig_complete = polisher._complete

    def recording_complete(prompt):
        prompts.append(prompt)
        out = orig_complete(prompt)
        responses.append(out)
        return out

    polisher._complete = recording_complete
    polished = polisher.polish_document(chunks, doc_title="CHECKPOINT-DEMO")

    print("=" * 70, "\nCHECKPOINT 1 — RAW CHUNK (what extraction produced)")
    print(raw0[:900])
    print("=" * 70, "\nCHECKPOINT 2 — EXACT SYSTEM PROMPT SENT TO LLM")
    print(EDITOR_SYSTEM_PROMPT)
    print("=" * 70, "\nCHECKPOINT 3 — EXACT USER PROMPT SENT TO LLM (first chunk)")
    print(prompts[0][:1400])
    print("=" * 70, "\nCHECKPOINT 4 — RAW LLM RESPONSE (first chunk)")
    print(responses[0][:1400])
    print("=" * 70, "\nCHECKPOINT 5 — FINAL POLISHED DOCUMENT (first ~1200 chars)")
    print(polished[:1200])

    # quality diagnostics
    forbidden = re.findall(r"[\ufffd\x00-\x08\x0b\x0c\x0e-\x1f]", polished)
    exact_non_en = all(t.lower() in polished.lower() for t in ("schadenfreude", "umwelt"))
    verbatim = all(t in polished for t in ("schadenfreude", "umwelt"))
    print("=" * 70, "\nCHECKPOINT 6 — QUALITY DIAGNOSTICS")
    print("raw chars:", sum(len(c["content"]) for c in chunks), " polished chars:", len(polished))
    print("forbidden symbolic chars:", len(forbidden))
    print("non-English case-insensitive present:", exact_non_en, " VERBATIM (exact case):", verbatim)
    print("PROMPT MENTIONS PAGE NUMBERS:", bool(re.search(r"\b\d+\s*[-–]\s*\d+\b", prompts[0])))
    print("POLISHED has programmatic SOURCE PAGE RANGE:", "SOURCE PAGE RANGE (original)" in polished)
    print("LLM OUTPUT included provenance/title/fences:",
          any(x in responses[0].lower() for x in ("source page range", "# ", "```")))
finally:
    proj.cleanup()
